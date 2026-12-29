//! Managed databases: discovery, explicit creation and explicit per-call routing.
//!
//! Layout (the established installer/runtime layout; read here, never rewritten):
//!   $JITK_HOME (default ~/jitk/jit-ladybug)
//!     default-database              path of the operator's default database (never changed here)
//!     databases/<name>/<name>.lbdb  one managed database per directory; `<name>.lbdb.lock` is its owner lock
//!     databases/<name>/sources/     default originals root for a database created without `root`
//! The native authority (the project name in every KP ID) is recorded inside each database
//! (JConfig `scope`), so routing checks the recorded authority, never just the file name.
//!
//! Routing: the owner's own database (the anchor) is always open. In workspace mode
//! `scope.project` may name another managed database; it is opened with the same exclusive owner
//! lock, at most one besides the anchor at a time. A database owned by another process answers
//! `database_busy`; nothing is ever searched across projects implicitly.
use serde_json::{json, Value as J};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use crate::db::Db;
use crate::ops::{fault, Done, Fault};

pub fn home() -> PathBuf {
    std::env::var("JITK_HOME").map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(std::env::var("HOME").unwrap_or_default()).join("jitk/jit-ladybug"))
}

/// A managed database name: a single plain path segment (letters, digits, '-' and '_'), so it can
/// never traverse, hide, or collide with the `.lbdb`/`.lock` suffixes.
pub fn valid_name(n: &str) -> bool {
    let b = n.as_bytes();
    !b.is_empty() && b.len() <= 64 && b[0].is_ascii_alphanumeric() && b.iter().all(|c| c.is_ascii_alphanumeric() || *c == b'-' || *c == b'_')
}

pub struct Workspace {
    dir: PathBuf,
    /// None only for the `create-database` command, which runs before any database exists.
    anchor: Option<Arc<Db>>,
    /// The one non-anchor database currently open (routing replaces it; calls in flight keep theirs alive).
    other: Mutex<Option<Arc<Db>>>,
}

/// A delete prepared for human approval: which file (by device and inode), and what to tell the human.
/// `key` is a digest of the database's own random signing key (JConfig mcp_receipt_key; the key itself
/// is never kept or returned): a re-created database has a new key even where a filesystem reuses a
/// freed inode number.
pub struct DeletePlan { pub name: String, pub path: PathBuf, id: (u64, u64), key: Option<String>, pub warning: J, pub export: J }

/// Digest of a database's own signing key, the second half of the approved file's identity.
fn key_digest(d: &Db) -> Option<String> {
    d.config("mcp_receipt_key").ok().flatten().map(|v| crate::text::sha_hex(v.to_string().as_bytes()))
}

pub(crate) fn same_file(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) { (Ok(x), Ok(y)) => x == y, _ => false }
}

impl Workspace {
    pub fn new(anchor: Arc<Db>) -> Workspace { Workspace { dir: home().join("databases"), anchor: Some(anchor), other: Mutex::new(None) } }

    /// Tests route managed databases under their own directory, never the operator's JITK_HOME.
    #[cfg(test)]
    pub fn at(dir: PathBuf, anchor: Arc<Db>) -> Workspace { Workspace { dir, anchor: Some(anchor), other: Mutex::new(None) } }

    /// The managed area before a first database exists: it can create, and nothing is open.
    pub fn unopened() -> Workspace { Workspace { dir: home().join("databases"), anchor: None, other: Mutex::new(None) } }

    pub fn anchor(&self) -> &Arc<Db> { self.anchor.as_ref().expect("a serving owner has its database open") }

    fn is_anchor(&self, p: &Path) -> bool { self.anchor.as_ref().is_some_and(|d| same_file(p, &d.path)) }

    /// The managed file for a valid project name (no existence or ownership check).
    pub fn managed_path(&self, name: &str) -> Option<PathBuf> { valid_name(name).then(|| self.path(name)) }

    fn path(&self, name: &str) -> PathBuf { self.dir.join(name).join(format!("{name}.lbdb")) }

    /// The database for an explicit project. `workspace` false: only the anchor's project.
    pub fn route(&self, project: &str, workspace: bool) -> Result<Arc<Db>, Fault> {
        let bad = || fault("invalid_scope", "Project is absent, unavailable or ambiguous; select an exact managed database");
        if project == self.anchor().authority { return Ok(self.anchor().clone()) }
        if !workspace || !valid_name(project) { return Err(bad()) }
        let p = self.path(project);
        if !p.is_file() || self.is_anchor(&p) { return Err(bad()) }
        let mut slot = self.other.lock().unwrap();
        if let Some(d) = slot.as_ref() { if d.path == p { return Ok(d.clone()) } }
        *slot = None; // release our handle on the previous database before opening another
        let d = Db::shared(&p).map_err(|e| if e.starts_with("database_locked") {
            fault("database_busy", format!("{project} is owned by another process or still in use; retry shortly"))
        } else { fault("native_failure", e) })?;
        if d.authority != project {
            return Err(fault("invalid_scope", format!("database file {project} records authority {}; select that project", d.authority)));
        }
        *slot = Some(d.clone());
        Ok(d)
    }

    /// One inventory row, read without disturbing any other owner: a database whose owner lock is
    /// held elsewhere is reported busy and its authority is not read.
    fn entry(&self, name: &str, p: &Path, default: Option<&PathBuf>) -> J {
        let mut e = json!({"name": name, "database": format!("{name}.lbdb"), "default": default.is_some_and(|d| same_file(d, p))});
        let open = if self.is_anchor(p) { Some((self.anchor().clone(), "anchor")) }
            else { self.other.lock().unwrap().as_ref().filter(|d| d.path == p).map(|d| (d.clone(), "open")) };
        match open {
            Some((d, role)) => { e["authority"] = json!(d.authority); e["availability"] = json!("available"); e["role"] = json!(role); }
            None => match Db::held(p).map_or_else(|| Db::open(p, true, true).map(Arc::new), Ok) {
                Ok(d) => { e["authority"] = json!(d.authority); e["availability"] = json!("available"); }
                Err(x) if x.starts_with("database_locked") => { e["authority"] = J::Null; e["availability"] = json!("busy"); e["reason"] = json!("owned by another process; authority not read"); }
                Err(x) => { e["authority"] = J::Null; e["availability"] = json!("unavailable"); e["reason"] = json!(x); }
            },
        }
        e
    }

    /// Managed database names (files present), sorted.
    pub fn names(&self) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(&self.dir).map(|rd| rd.filter_map(|e| e.ok())
            .filter_map(|e| e.file_name().to_str().map(str::to_string)).filter(|n| valid_name(n) && self.path(n).is_file()).collect()).unwrap_or_default();
        names.sort();
        names
    }

    /// Whether `name` is the database already routed to (someone else is using it).
    pub fn holds(&self, name: &str) -> bool { self.other.lock().unwrap().as_ref().is_some_and(|d| d.path == self.path(name)) }

    /// Close the routed database `db` if nothing else holds it, so its lock is not kept.
    pub fn release(&self, db: &Arc<Db>) {
        let mut slot = self.other.lock().unwrap();
        // Two references: the slot and the caller.
        if slot.as_ref().is_some_and(|d| Arc::ptr_eq(d, db) && Arc::strong_count(db) == 2) { *slot = None; }
    }

    /// list_databases: every managed database, its recorded authority and availability.
    pub fn list(&self) -> Done {
        let default = std::fs::read_to_string(home().join("default-database")).ok().map(|s| PathBuf::from(s.trim()));
        let mut rows: Vec<J> = self.names().iter().map(|n| self.entry(n, &self.path(n), default.as_ref())).collect();
        // The anchor may live outside the managed directory (explicit JITK_DB binding).
        if let (Some(d), false) = (&self.anchor, rows.iter().any(|r| r["role"] == "anchor")) {
            let n = d.path.file_stem().unwrap_or_default().to_string_lossy().into_owned();
            rows.push(self.entry(&n, &d.path, default.as_ref()));
        }
        // Two files claiming one authority: the file named after the authority keeps routing; copies are ambiguous.
        let auths: Vec<J> = rows.iter().map(|r| r["authority"].clone()).collect();
        for r in rows.iter_mut() {
            if !r["authority"].is_null() && auths.iter().filter(|a| **a == r["authority"]).count() > 1 && r["authority"] != r["name"] {
                r["availability"] = json!("ambiguous_project");
            }
        }
        Ok(("completed", json!({"receipt": {"databases": rows, "routing": "scope.project selects one database explicitly; no implicit cross-project search"}})))
    }

    /// A copied store keeps its original's authority. Connecting a client to it would give one
    /// authority two connections, so it is refused while the original exists.
    pub fn refuse_copy(&self, name: &str) -> Result<(), Fault> {
        let listed = self.list()?.1;
        if listed["receipt"]["databases"].as_array().into_iter().flatten().any(|r| r["name"] == name && r["availability"] == "ambiguous_project") {
            return Err(fault("duplicate_conflict", format!("{name} is a copy of another managed database's authority; not registered")));
        }
        Ok(())
    }

    /// create_database: one new, empty, independently named database. Never overwrites, never
    /// changes the default or any active binding.
    /// The existing managed directory a requested name collides with, as it is spelled on disk.
    fn existing_name(&self, name: &str) -> String {
        std::fs::read_dir(&self.dir).ok().and_then(|rd| rd.filter_map(|e| e.ok()).filter_map(|e| e.file_name().to_str().map(str::to_string))
            .find(|n| n.eq_ignore_ascii_case(name))).unwrap_or_else(|| name.to_string())
    }

    /// File identity of a database store: device and inode. A database deleted and created again
    /// at the same path gets a new inode, so an approval given for one file never deletes another.
    fn file_id(path: &Path) -> Option<(u64, u64)> {
        use std::os::unix::fs::MetadataExt;
        std::fs::symlink_metadata(path).ok().filter(|m| m.is_file()).map(|m| (m.dev(), m.ino()))
    }

    /// native_delete_database, step 1 of 2 (no effect): validate the name, refuse what may never be
    /// deleted, prove nobody holds the database, and prepare the human approval text.
    /// User decisions (2026-12-09): "Delete database can be built but it requires explicit human
    /// approval to execute. It should warn that there is no database backup to be made and ask if
    /// they want the sources exported. It should explain that per jitk it's the regular normal mode
    /// .. the database is replaceable." Approval reaches the server only as the client's own human
    /// approval prompt (MCP elicitation); nothing returned to the caller can complete a delete.
    pub fn delete_plan(&self, a: &J) -> Result<DeletePlan, Fault> {
        let name = a["name"].as_str().unwrap_or("");
        // valid_name is a single plain path segment: '..', '/', '.' and hidden names are refused here.
        if !valid_name(name) { return Err(fault("invalid_input", "name must be 1-64 letters, digits, '-' or '_', starting with a letter or digit; nothing changed")) }
        let path = self.path(name);
        if !path.is_file() {
            let names: Vec<String> = self.list().ok().map(|(_, d)| d["receipt"]["databases"].as_array().into_iter().flatten()
                .filter_map(|r| r["name"].as_str().map(str::to_string)).collect()).unwrap_or_default();
            return Err(fault("invalid_input", format!("no managed database named {name:?}; available: {}; nothing changed", names.join(", "))));
        }
        let default = std::fs::read_to_string(home().join("default-database")).ok().map(|s| PathBuf::from(s.trim()));
        if self.is_anchor(&path) || default.as_ref().is_some_and(|d| same_file(d, &path)) {
            return Err(fault("invalid_scope", format!("{name} is this owner's own (anchor) or the default database; it cannot be deleted while it serves. Nothing changed")));
        }
        // Release our own routed handle, then open with the owner lock: a database another process
        // holds answers database_busy before any human is asked.
        { let mut slot = self.other.lock().unwrap(); if slot.as_ref().is_some_and(|d| d.path == path) { *slot = None } }
        let d = Db::open(&path, true, true).map_err(|e| if e.starts_with("database_locked") { fault("database_busy", format!("{name} is open in another process or still in use; nothing changed; retry when it is closed")) } else { fault("native_failure", e) })?;
        // What a delete loses that sources cannot give back: accepted discoveries (touch 2+).
        let count = |q: &str| d.q(q, vec![]).map(|r| r.first().and_then(|x| x[0].as_i64()).unwrap_or(0)).map_err(|e| fault("native_failure", e));
        let accepted = count("MATCH (n:JItem) WHERE n.active=true AND n.touch >= 2 RETURN count(n)")?;
        let sources = count("MATCH (r:JReceipt) RETURN count(r)")?;
        let root = d.config("scope").ok().flatten().and_then(|s| s["root"].as_str().map(str::to_string));
        let authority = d.authority.clone();
        let key = key_digest(&d);
        drop(d);
        let id = Self::file_id(&path).ok_or_else(|| fault("native_failure", format!("{name} could not be identified on disk; nothing changed")))?;
        let call = json!({"tool": "export_sources_ladybug", "arguments": {"scope": {"project": authority}}});
        let lost = if accepted > 0 { format!(" The {accepted} accepted discovery record(s) (touch 2+) are not in that list and will be lost with the database.") } else { String::new() };
        let warning = json!({
            "no_backup": format!("No backup of {name} is made, and the deletion cannot be undone."),
            "export_first": format!("Do you want the list of its {sources} source(s) saved first? Choose \"export first\" and nothing is deleted; the agent then runs export_sources_ladybug {}.{lost}", call["arguments"]),
            "normal_mode": "Per JITK this is the regular, normal mode: the database is derived and replaceable. It can be rebuilt from its original sources by creating a database (native_create_database_ladybug) and scanning them (scan_ladybug).",
            "kept": format!("Original source files are kept: they are never deleted{}.", root.as_ref().map(|r| format!(" (source root {r})")).unwrap_or_default())});
        Ok(DeletePlan { name: name.to_string(), path, id, key, warning, export: json!({"calls": [call], "sources": sources, "accepted_not_listed": accepted}) })
    }

    /// native_delete_database, step 2 of 2: only after the human approved `plan` in the client's
    /// approval prompt. Deletes `<name>.lbdb` and its wal/lock/token files only; originals and the
    /// sources folder are never deleted. Refuses if the file is no longer the one that was approved.
    pub fn delete_execute(&self, plan: &DeletePlan) -> Done {
        let name = plan.name.as_str();
        if Self::file_id(&plan.path) != Some(plan.id) {
            return Err(fault("approval_declined", format!("{name} changed on disk after the approval was asked (deleted, replaced or re-created); the approval does not apply to the new file and nothing was deleted")));
        }
        let mut slot = self.other.lock().unwrap();
        if slot.as_ref().is_some_and(|d| d.path == plan.path) { *slot = None }
        let busy = || fault("database_busy", format!("{name} is open in another process or still in use; nothing was deleted"));
        let base = plan.path.display().to_string();
        // Hold the JITK owner lock (flock on <name>.lbdb.lock, the one every owner takes) from the
        // checks through the last removal: no owner can open the database in between.
        let owner_lock = std::fs::OpenOptions::new().create(true).append(true).open(format!("{base}.lock")).map_err(|e| fault("native_failure", e.to_string()))?;
        {
            use std::os::fd::AsRawFd;
            if unsafe { libc::flock(owner_lock.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } != 0 { return Err(busy()) }
        }
        // Prove again that the engine can open it and that it is the approved database (the
        // owner flock is already ours, so the probe does not take it again).
        let probe = Db::open(&plan.path, false, true).map_err(|e| if e.starts_with("database_locked") { busy() } else { fault("native_failure", e) })?;
        if key_digest(&probe) != plan.key {
            return Err(fault("approval_declined", format!("{name} changed on disk after the approval was asked (it is a different database now); the approval does not apply to it and nothing was deleted")));
        }
        // The engine's own file handles must close before its files are removed.
        drop(probe);
        let mut removed = vec![];
        for f in [base.clone(), format!("{base}.wal"), format!("{base}.mcp-token"), format!("{base}.mcp-endpoint"), format!("{base}.lock")] {
            let fp = PathBuf::from(&f);
            // Re-check immediately before every removal: the database file must still be the
            // approved one (dev, ino) before it is removed, and must stay gone while its side
            // files go. A swap before the first removal removes nothing.
            let main_ok = if removed.is_empty() { Self::file_id(&plan.path) == Some(plan.id) } else { !plan.path.exists() };
            if !main_ok {
                return Err(fault("approval_declined", format!("{name} changed on disk during the deletion; the approval does not apply to the new file; stopped, removed so far: {removed:?}")));
            }
            if fp.exists() {
                std::fs::remove_file(&fp).map_err(|e| fault("native_failure", format!("could not remove {f}: {e}; removed so far: {removed:?}")))?;
                removed.push(fp.file_name().unwrap_or_default().to_string_lossy().into_owned());
            }
        }
        drop(owner_lock);
        drop(slot);
        // The directory goes only if nothing else (for example a sources/ folder) is in it.
        let dir = self.dir.join(name);
        let dir_removed = std::fs::read_dir(&dir).map(|mut r| r.next().is_none()).unwrap_or(false) && std::fs::remove_dir(&dir).is_ok();
        Ok(("completed", json!({"receipt": {"deleted": true, "database": name, "removed_files": removed, "directory_removed": dir_removed,
            "kept": if dir_removed { "originals (never deleted)" } else { "originals (never deleted) and the database directory, which still holds other files such as sources/" },
            "backup": "none was made", "approval": "human approved in the client's approval prompt",
            "rebuild": "create a database and scan the original sources"}})))
    }

    pub fn create(&self, a: &J) -> Done {
        if a["confirm"] != json!(true) { return Err(fault("confirmation_required", "create_database requires confirm:true")) }
        let name = a["name"].as_str().unwrap_or("");
        if !valid_name(name) { return Err(fault("invalid_input", "name must be 1-64 letters, digits, '-' or '_', starting with a letter or digit")) }
        let request = a["request_id"].as_str();
        // The request payload a request_id is bound to (mcp-test-personas.md:51: a replay may not
        // apply twice, and a conflicting payload under the same operation ID is rejected).
        let payload = json!({"name": name, "root": a["root"]});
        let dir = self.dir.join(name);
        let path = self.path(name);
        // A deleted database leaves its default sources/ folder (originals are never deleted); the
        // same name may then be created again over those retained originals, with no root given.
        let reuse = !path.exists() && a["root"].is_null() && dir.join("sources").is_dir()
            && std::fs::read_dir(&dir).map(|r| r.filter_map(|e| e.ok()).all(|e| e.file_name() == "sources")).unwrap_or(false);
        if dir.exists() && !reuse {
            // Idempotent retry: the same request_id that created this database gets its receipt back.
            if let (Some(rq), true) = (request, path.is_file()) {
                // Use the handle this owner already holds (anchor or routed database); reopening a
                // database we own would fail on our own lock and misreport the replay as a name clash.
                let held = if self.is_anchor(&path) { self.anchor.clone() }
                    else { self.other.lock().unwrap().as_ref().filter(|d| d.path == path).cloned() };
                if let Some(d) = held.or_else(|| Db::held(&path)).or_else(|| Db::open(&path, true, true).ok().map(Arc::new)) {
                    let rec = d.config("create_request").ok().flatten();
                    if rec.as_ref().and_then(|v| v["request_id"].as_str()) == Some(rq) {
                        if rec.as_ref().map(|v| &v["payload"]) != Some(&payload) {
                            return Err(fault("operation_conflict", "request_id was already used for a different create_database payload; nothing changed"));
                        }
                        return Ok(("no_op", json!({"receipt": {"created": false, "name": name, "authority": d.authority, "request_id": rq, "reason": "already created by this request"}})));
                    }
                }
            }
            return Err(fault("duplicate_conflict", format!("a managed database named {} already exists (names match case-insensitively on this filesystem); nothing changed. Select it with scope.project, or choose another name", self.existing_name(name))));
        }
        if let Ok((_, l)) = self.list() {
            if l["receipt"]["databases"].as_array().into_iter().flatten().any(|r| r["authority"] == name) { return Err(fault("duplicate_conflict", "another managed database already records this authority; nothing changed")) }
        }
        let root = match a["root"].as_str() {
            Some(r) => {
                let p = PathBuf::from(r);
                if !p.is_absolute() { return Err(fault("invalid_input", "root must be an absolute path to an existing directory")) }
                let p = p.canonicalize().map_err(|e| fault("invalid_input", format!("root unavailable: {e}")))?;
                if !p.is_dir() { return Err(fault("invalid_input", "root must be an existing directory")) }
                // A root may not sit inside the managed-database area: it would bind another
                // database's store files as originals.
                // Nor may it contain that area: scans would admit the stores as originals.
                let area = self.dir.ancestors().find_map(|a| Some(a.canonicalize().ok()?.join(self.dir.strip_prefix(a).ok()?))).unwrap_or_else(|| self.dir.clone());
                if p.starts_with(&area) { return Err(fault("invalid_input", "root must be outside the managed databases directory")) }
                if area.starts_with(&p) { return Err(fault("invalid_input", "database must be outside source scope: the root contains the managed databases directory")) }
                p
            }
            None => dir.join("sources"),
        };
        std::fs::create_dir_all(&self.dir).map_err(|e| fault("native_failure", e.to_string()))?;
        // create_dir (not _all) is the atomic claim on the name: it fails if anyone created it first.
        if !reuse {
            std::fs::create_dir(&dir).map_err(|e| if e.kind() == std::io::ErrorKind::AlreadyExists { fault("duplicate_conflict", "a managed database with this name already exists; nothing changed") } else { fault("native_failure", e.to_string()) })?;
        }
        let made = (|| -> Result<(), String> {
            if a["root"].is_null() && !reuse { std::fs::create_dir(&root).map_err(|e| e.to_string())?; }
            let db = lbug::Database::new(&path, lbug::SystemConfig::default()).map_err(|e| e.to_string())?;
            let c = lbug::Connection::new(&db).map_err(|e| e.to_string())?;
            crate::schema::create(&c, name, &root.to_string_lossy())?;
            // Native operational signing key for retrieval receipts (resolve::receipt), stored as
            // existing databases store it: JConfig mcp_receipt_key = encode(64 hex chars) from the
            // OS random source. Never logged and never returned.
            let mut k = [0u8; 32];
            std::io::Read::read_exact(&mut std::fs::File::open("/dev/urandom").map_err(|e| e.to_string())?, &mut k).map_err(|e| e.to_string())?;
            let mut p = c.prepare("CREATE (n:JConfig {id:'mcp_receipt_key', value:$v})").map_err(|e| e.to_string())?;
            c.execute(&mut p, vec![("v", crate::admit::value_list(crate::admit::encode(&json!(hex::encode(k)))))]).map_err(|e| e.to_string())?;
            if let Some(rq) = request {
                let mut p = c.prepare("CREATE (n:JConfig {id:'create_request', value:$v})").map_err(|e| e.to_string())?;
                c.execute(&mut p, vec![("v", crate::admit::value_list(crate::admit::encode(&json!({"request_id": rq, "payload": payload}))))]).map_err(|e| e.to_string())?;
            }
            Ok(())
        })();
        if let Err(e) = made {
            // Only the directory this call just claimed is removed; nothing pre-existing is touched.
            // When reusing retained originals, only the store files this call made are removed.
            if reuse { for f in ["", ".wal", ".lock"] { let _ = std::fs::remove_file(format!("{}{f}", path.display())); } } else { let _ = std::fs::remove_dir_all(&dir); }
            return Err(fault("native_failure", format!("database not created: {e}")));
        }
        Ok(("completed", json!({"receipt": {"created": true, "name": name, "authority": name, "database": format!("{name}.lbdb"),
            "root": root.to_string_lossy(), "request_id": request, "default_changed": false, "reused_retained_sources": reuse,
            "next": "select it with scope.project; admit sources with scan"}})))
    }
}

#[cfg(test)]
mod governance {
    use super::*;

    /// The root may not contain the stores, and a copied store is not registrable.
    #[test]
    fn roots_and_copies_are_refused() {
        let base = std::env::temp_dir().join(format!("jitk-ws-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(base.join("anchor")).unwrap();
        let path = base.join("anchor/a.lbdb");
        {
            let d = lbug::Database::new(&path, lbug::SystemConfig::default()).unwrap();
            crate::schema::create(&lbug::Connection::new(&d).unwrap(), "a", base.join("anchor").to_str().unwrap()).unwrap();
        }
        let ws = Workspace { dir: base.join("home/databases"), anchor: Some(Arc::new(Db::open(&path, false, false).unwrap())), other: Mutex::new(None) };
        std::fs::create_dir_all(base.join("home")).unwrap();
        let make = |name: &str, root: Option<PathBuf>| ws.create(&json!({"confirm": true, "name": name, "root": root}));
        for root in [base.clone(), base.join("home")] {
            let refused = make("inside", Some(root)).map(|_| ()).expect_err("root containing the stores");
            assert!(refused.message.contains("outside source scope"), "{}", refused.message);
        }
        assert!(!ws.path("inside").exists());
        make("real", None).map_err(|f| f.message).unwrap();
        std::fs::create_dir_all(ws.dir.join("copy")).unwrap();
        std::fs::copy(ws.path("real"), ws.path("copy")).unwrap();
        assert_eq!(ws.refuse_copy("copy").expect_err("a copy").code, "duplicate_conflict");
        ws.refuse_copy("real").map_err(|f| f.message).unwrap();
        drop(ws);
        std::fs::remove_dir_all(base).unwrap();
    }
}
