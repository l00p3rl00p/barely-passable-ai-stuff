//! One native owner per database file: the existing advisory lock, one lbug Database,
//! a fresh Connection per call. No second store, no copies.
use lbug::{Connection, Database, SystemConfig, Value};
use serde_json::Value as J;
use std::{fs::File, os::fd::AsRawFd, path::{Path, PathBuf}};

use crate::values::{decode, to_json};

pub struct Db {
    pub path: PathBuf,
    pub authority: String,
    pub binding: String,
    db: Database,
    _lock: Option<File>,
}

/// sha256 of the resolved database path bytes (shared_service.database_binding).
pub fn database_binding(path: &Path) -> String {
    let p = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    crate::text::sha_hex(p.as_os_str().as_encoded_bytes())
}

impl Db {
    /// Open an existing database. `owner` takes the established exclusive flock on `<db>.lock`
    /// (the same lock the Python owner used), so two owners can never write one file.
    pub fn open(path: &Path, owner: bool, read_only: bool) -> Result<Db, String> {
        if !path.is_file() { return Err("Database does not exist; create it explicitly before connecting".into()) }
        let lock = if owner {
            let lp = PathBuf::from(format!("{}.lock", path.display()));
            let f = std::fs::OpenOptions::new().create(true).append(true).open(&lp).map_err(|e| e.to_string())?;
            if unsafe { libc::flock(f.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } != 0 {
                return Err("database_locked: another native owner holds this database".into());
            }
            Some(f)
        } else { None };
        let mut cfg = SystemConfig::default().read_only(read_only);
        if let Ok(mb) = std::env::var("JITK_LADYBUG_BUFFER_MB") {
            if let Ok(mb) = mb.parse::<u64>() { cfg = cfg.buffer_pool_size(mb * 1024 * 1024) }
        }
        let db = Database::new(path, cfg).map_err(|e| e.to_string())?;
        let mut me = Db { path: path.to_path_buf(), authority: String::new(), binding: database_binding(path), db, _lock: lock };
        me.authority = me.config("scope").ok().flatten()
            .and_then(|v| v["authority"].as_str().map(str::to_string))
            .unwrap_or_else(|| path.file_stem().unwrap_or_default().to_string_lossy().into_owned());
        Ok(me)
    }

    pub fn name(&self) -> String { self.path.file_name().unwrap_or_default().to_string_lossy().into_owned() }

    /// Parameterized read. Rows as JSON arrays.
    pub fn q(&self, query: &str, params: Vec<(&str, Value)>) -> Result<Vec<Vec<J>>, String> {
        let conn = Connection::new(&self.db).map_err(|e| e.to_string())?;
        let timeout = std::env::var("JITK_LADYBUG_QUERY_TIMEOUT_MS").ok().and_then(|v| v.parse().ok()).unwrap_or(60_000);
        conn.set_query_timeout(timeout);
        let rows = if params.is_empty() {
            conn.query(query).map_err(|e| e.to_string())?
        } else {
            let mut p = conn.prepare(query).map_err(|e| e.to_string())?;
            conn.execute(&mut p, params).map_err(|e| e.to_string())?
        };
        rows.map(|r| r.map(|r| r.iter().map(to_json).collect::<Vec<J>>()).map_err(|e| e.to_string())).collect()
    }

    /// One native connection, for a multi-statement write transaction (admission).
    pub fn connection(&self) -> Result<Connection<'_>, String> {
        let conn = Connection::new(&self.db).map_err(|e| e.to_string())?;
        conn.set_query_timeout(std::env::var("JITK_LADYBUG_QUERY_TIMEOUT_MS").ok().and_then(|v| v.parse().ok()).unwrap_or(60_000));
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
    /// Commit; only a successful commit stops the rollback on drop.
    pub fn commit(mut self) -> Result<(), String> {
        let r = self.c.query("COMMIT").map(|_| ()).map_err(|e| e.to_string());
        if r.is_ok() { self.open = false }
        r
    }
}

impl Drop for Tx<'_> { fn drop(&mut self) { if self.open { let _ = self.c.query("ROLLBACK"); } } }
