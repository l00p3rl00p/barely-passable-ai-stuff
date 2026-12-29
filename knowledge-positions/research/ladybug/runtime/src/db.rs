//! One native owner per database file: the existing advisory lock, one lbug Database,
//! a fresh Connection per call. No second store, no copies.
use lbug::{Connection, Database, SystemConfig, Value};
use serde_json::Value as J;
use std::{collections::BTreeMap, fs::File, os::fd::AsRawFd, path::{Path, PathBuf}, sync::{Arc, Mutex, Weak}, time::{Duration, Instant}};

use crate::values::{decode, to_json};

pub struct Db {
    pub path: PathBuf,
    pub authority: String,
    pub binding: String,
    db: Database,
    _lock: Option<File>,
    /// (device, inode) of the file opened; a different file at this path must not be written past.
    file: Option<(u64, u64)>,
}

fn file_identity(path: &Path) -> Option<(u64, u64)> {
    use std::os::unix::fs::MetadataExt;
    std::fs::metadata(path).ok().map(|m| (m.dev(), m.ino()))
}

/// The query budget: 1..=300000 ms, else the default. Zero would disable the native timeout.
pub(crate) fn query_timeout_ms() -> u64 {
    std::env::var("JITK_LADYBUG_QUERY_TIMEOUT_MS").ok().and_then(|v| v.parse().ok()).filter(|v| (1..=300_000).contains(v)).unwrap_or(60_000)
}

/// The read-write handles this process has open, by resolved path. The lock on a database is per open
/// file, so a second open inside one process is refused like a stranger's: calls, the enrichment worker
/// and the daily refresh therefore share one handle. The last user closes it; nothing is held while idle.
static OPEN: Mutex<BTreeMap<PathBuf, Weak<Db>>> = Mutex::new(BTreeMap::new());

fn resolved(path: &Path) -> PathBuf { path.canonicalize().unwrap_or_else(|_| path.to_path_buf()) }

/// sha256 of the resolved database path bytes (shared_service.database_binding).
pub fn database_binding(path: &Path) -> String {
    let p = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    crate::text::sha_hex(p.as_os_str().as_encoded_bytes())
}

impl Db {
    /// This process's handle on a database, when it has one open and the file is still the same.
    pub fn held(path: &Path) -> Option<Arc<Db>> {
        let open = OPEN.lock().unwrap_or_else(|e| e.into_inner());
        open.get(&resolved(path)).and_then(Weak::upgrade).filter(|db| db.file == file_identity(&db.path))
    }

    /// The shared read-write owner handle, opened when nobody in this process has it. The last user may
    /// still be closing: that is waited for briefly, then the lock is reported.
    pub fn shared(path: &Path) -> Result<Arc<Db>, String> {
        let mut open = OPEN.lock().unwrap_or_else(|e| e.into_inner());
        let key = resolved(path);
        if let Some(db) = open.get(&key).and_then(Weak::upgrade).filter(|db| db.file == file_identity(&db.path)) { return Ok(db) }
        let end = Instant::now() + Duration::from_secs(2);
        let db = loop {
            match Db::open(path, true, false) {
                Err(e) if e.starts_with("database_locked") && Instant::now() < end => std::thread::sleep(Duration::from_millis(50)),
                other => break other,
            }
        }?;
        let db = Arc::new(db);
        open.insert(key, Arc::downgrade(&db));
        Ok(db)
    }

    /// Open an existing database. `owner` takes the established exclusive flock on `<db>.lock`
    /// (the same lock the Python owner used), so two owners can never write one file.
    pub fn open(path: &Path, owner: bool, read_only: bool) -> Result<Db, String> {
        if !path.is_file() { return Err("Database does not exist; create it explicitly with: jitk-ladybug create-database NAME".into()) }
        let lock = if owner {
            let lp = PathBuf::from(format!("{}.lock", path.display()));
            let f = std::fs::OpenOptions::new().create(true).append(true).open(&lp).map_err(|e| e.to_string())?;
            if unsafe { libc::flock(f.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } != 0 {
                return Err("database_locked: another native owner holds this database".into());
            }
            // A lock file replaced between open and flock would leave two owners each "holding" it.
            let same = |m: std::io::Result<std::fs::Metadata>| m.ok().map(|m| (std::os::unix::fs::MetadataExt::dev(&m), std::os::unix::fs::MetadataExt::ino(&m)));
            if same(f.metadata()) != same(std::fs::metadata(&lp)) { return Err("database_locked: the database lock was replaced while acquiring it".into()) }
            Some(f)
        } else { None };
        let mut cfg = SystemConfig::default().read_only(read_only);
        if let Ok(mb) = std::env::var("JITK_LADYBUG_BUFFER_MB") {
            if let Ok(mb) = mb.parse::<u64>() { cfg = cfg.buffer_pool_size(mb * 1024 * 1024) }
        }
        let db = Database::new(path, cfg).map_err(|e| e.to_string())?;
        let mut me = Db { path: path.to_path_buf(), authority: String::new(), binding: database_binding(path), db, _lock: lock, file: file_identity(path) };
        // Fail closed: a file without this writer's scope record, or laid out differently, is never
        // read or written as one of its databases (the previous writer refused the same cases).
        let scope = me.config("scope").map_err(|e| format!("unrecognized database layout; rebuild it into a fresh database ({e})"))?
            .ok_or("database lacks a native scope record; explicit initialization required")?;
        if scope["native_layout"].as_str() != Some(crate::schema::NATIVE_LAYOUT) {
            return Err(format!("native_layout_upgrade_required: this database is laid out as {}; rebuild it into a fresh database", scope["native_layout"]));
        }
        me.authority = scope["authority"].as_str().filter(|a| !a.is_empty()).ok_or("database scope record names no authority")?.to_string();
        Ok(me)
    }

    pub fn name(&self) -> String { self.path.file_name().unwrap_or_default().to_string_lossy().into_owned() }

    /// Parameterized read. Rows as JSON arrays.
    pub fn q(&self, query: &str, params: Vec<(&str, Value)>) -> Result<Vec<Vec<J>>, String> {
        let conn = Connection::new(&self.db).map_err(|e| e.to_string())?;
        conn.set_query_timeout(crate::touch1::remaining_ms(query_timeout_ms()));
        crate::touch1::read(&conn, query, || {
            let rows = if params.is_empty() {
                conn.query(query).map_err(|e| e.to_string())?
            } else {
                let mut p = conn.prepare(query).map_err(|e| e.to_string())?;
                conn.execute(&mut p, params).map_err(|e| e.to_string())?
            };
            rows.map(|r| r.map(|r| r.iter().map(to_json).collect::<Vec<J>>()).map_err(|e| e.to_string())).collect()
        })
    }

    /// One native connection, for a multi-statement write transaction (admission).
    pub fn connection(&self) -> Result<Connection<'_>, String> {
        // The engine keeps the originally opened file: after a replace or delete, a write would be
        // acknowledged into a file nobody can read again.
        if file_identity(&self.path) != self.file {
            return Err("database_replaced: the database file changed on disk while open; nothing was written, reconnect".into());
        }
        let conn = Connection::new(&self.db).map_err(|e| e.to_string())?;
        conn.set_query_timeout(query_timeout_ms());
        Ok(conn)
    }

    /// One native write transaction on a single connection (BEGIN TRANSACTION ... COMMIT).
    /// A transaction dropped without a successful commit is rolled back.
    pub fn begin(&self) -> Result<Tx<'_>, String> {
        let c = self.connection()?;
        c.query("BEGIN TRANSACTION").map_err(|e| e.to_string())?;
        Ok(Tx { c, open: true })
    }

    /// Decoded JConfig value by id.
    pub fn config(&self, id: &str) -> Result<Option<J>, String> {
        let rows = self.q("MATCH (c:JConfig {id:$id}) RETURN c.value", vec![("id", Value::String(id.into()))])?;
        match rows.first() {
            Some(r) if !r[0].is_null() => decode(&r[0], None).map(Some).map_err(str::to_string),
            _ => Ok(None),
        }
    }
}

/// Single-connection write transaction from `Db::begin` (statements share one native transaction).
pub struct Tx<'a> { c: Connection<'a>, open: bool }

impl Tx<'_> {
    /// Same contract as `Db::q`, inside this transaction.
    pub fn q(&self, query: &str, params: Vec<(&str, Value)>) -> Result<Vec<Vec<J>>, String> {
        let rows = if params.is_empty() { self.c.query(query).map_err(|e| e.to_string())? } else {
            let mut p = self.c.prepare(query).map_err(|e| e.to_string())?;
            self.c.execute(&mut p, params).map_err(|e| e.to_string())?
        };
        rows.map(|r| r.map(|r| r.iter().map(to_json).collect::<Vec<J>>()).map_err(|e| e.to_string())).collect()
    }
    /// The bundle's rows of one source, inside this transaction (`jitk_ladybug_writer::Rows::insert`).
    pub fn insert(&self, sources: &[jitk_knowledge_writer::Source], kept: &jitk_ladybug_writer::Kept) -> Result<(), String> {
        let _span = tracing::info_span!("kp_native_write", sources = sources.len()).entered();
        jitk_ladybug_writer::Rows { conn: &self.c, staging: &crate::bundle::staging() }.insert(sources, kept).map_err(|e| format!("{e:#}"))
    }
    /// Commit; only a successful commit stops the rollback on drop.
    ///
    /// native-ingestion.md:48: the native acknowledgement ends the write (nothing is read back).
    /// A COMMIT that does not acknowledge is classified by what the engine itself establishes:
    /// lbug names a transaction it rolled back ("The transaction was rolled back; run it again"),
    /// so that error is an ordinary native failure that is safe to retry. Any other COMMIT error
    /// (WAL write, publish, post-commit checkpoint) does not establish that the write had no
    /// effect, so it is returned as UNKNOWN_OUTCOME and must not be blindly replayed.
    pub fn commit(mut self) -> Result<(), String> {
        let r = self.c.query("COMMIT").map(|_| ());
        match r {
            Ok(()) => {
                // Acknowledged: nothing to roll back, whatever happens to the reply afterwards.
                self.open = false;
                // Fault-injection build only: the native write landed, its acknowledgement is lost
                // (commit_ack), or the owner process dies right after it (abort_after_commit, a real
                // dropped connection for a routed or proxied caller).
                if crate::ops::injected("abort_after_commit").is_err() { std::process::abort() }
                crate::ops::injected("commit_ack").map_err(|e| uncertain(&e))
            }
            Err(e) => {
                let e = e.to_string();
                // Native rollback stated by the engine: known no effect. Mark the tx closed only
                // when the engine said so; otherwise Drop still issues ROLLBACK (harmless if gone).
                if e.contains("was rolled back") { Err(format!("native commit refused, transaction rolled back by the engine: {e}")) } else { Err(uncertain(&e)) }
            }
        }
    }
}

/// Prefix of every write error whose outcome is unknown (the write may or may not have applied).
pub const UNKNOWN_OUTCOME: &str = "unknown_outcome";

/// The uncertain-outcome error text: names the uncertainty, says not to replay blindly.
pub fn uncertain(e: &str) -> String {
    format!("{UNKNOWN_OUTCOME}: the native commit was submitted but not acknowledged ({e}); the write may or may not have applied. \
Nothing is retried automatically: reconcile first (status_ladybug or a read of the target), then repeat the call; a repeat of an applied write is a no-op")
}

/// The same for a write sent to another storage that was not answered.
pub fn unanswered(e: &str) -> String {
    format!("{UNKNOWN_OUTCOME}: the write was sent and not answered ({e}); it may or may not have applied. Nothing is retried automatically: reconcile first")
}

/// True when a write error carries an unknown outcome (see `Tx::commit`).
pub fn is_uncertain(e: &str) -> bool { e.contains(UNKNOWN_OUTCOME) }

impl Drop for Tx<'_> { fn drop(&mut self) { if self.open { let _ = self.c.query("ROLLBACK"); } } }
