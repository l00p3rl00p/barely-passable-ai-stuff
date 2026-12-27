//! Ladybug: the existing writer's destination, in the JITK schema (`JItem`, `JEdge`, `JNative`, ...).
//! Nothing is mapped or created here. The writer puts the parser's vectors on their KPs; touch 1 makes
//! the missing ones.
//!
//! A source gets the key JITK's own scan gives it, so resolve, verify and rescan find the original and
//! one source is never recorded twice: a file its path below the database's source root, a web address
//! `remote/<hash>/<name>` with the address recorded beside it.
use anyhow::{bail, ensure, Context, Result};
use jitk_knowledge_writer::{source_key::remote_key, Source};
use jitk_ladybug_writer::Ladybug;
use jitk_universal_extractor::{local, setting, Original};
use lbug::{Database, SystemConfig};
use std::fs::{File, OpenOptions, TryLockError};
use std::path::{Path, PathBuf};

/// The database, and the lock that JITK's own runtime takes on it: one owner at a time. Both are
/// released when this is dropped, the database first.
pub struct Owned { db: Database, staging: PathBuf, root: String, _lock: File }

impl Owned {
    pub fn open() -> Result<Self> {
        let path = setting("JITK_LADYBUG_DATABASE")?;
        // Opening a path that does not exist would create an empty database without the schema.
        ensure!(Path::new(&path).exists(), "{path} does not exist; create it with: jitk-ladybug create-database NAME");
        let lock = lock(&path)?;
        let (db, staging) = (Database::new(&path, SystemConfig::default())?, PathBuf::from(format!("{path}.staging")));
        let (authority, root) = Ladybug::open(&db, staging.clone())?.scope()?;
        let ours = setting("JITK_AUTHORITY")?;
        ensure!(authority == ours, "the database belongs to {authority}, JITK_AUTHORITY is {ours}");
        Ok(Owned { db, staging, root, _lock: lock })
    }

    pub fn key(&self, address: &str) -> Result<String> { key(Path::new(&self.root), address) }

    pub fn write(&self, source: &Source, address: &str, original: &Original) -> Result<&'static str> {
        let mut store = Ladybug::open(&self.db, self.staging.clone())?;
        if address.starts_with("https://") {
            // Resolve and verify follow no redirect: they would not get these bytes back.
            if let Some(to) = &original.redirected { bail!("{address} leads to {to}; give that address") }
            // As JITK's scan does: a page whose address has no suffix is recorded as HTML.
            let html = Path::new(&source.key).extension().is_none() && matches!(original.media.as_deref(), Some("text/html" | "application/xhtml+xml"));
            store.register(&source.key, address, html)?;
        }
        jitk_universal_extractor::publish(&mut store, source)
    }
}

fn lock(path: &str) -> Result<File> {
    let lock = OpenOptions::new().create(true).append(true).open(format!("{path}.lock"))?;
    match lock.try_lock() {
        Ok(()) => Ok(lock),
        Err(TryLockError::WouldBlock) => bail!("{path} is in use by the JITK MCP server or another writer; stop it, then run this again"),
        Err(TryLockError::Error(e)) => Err(e.into()),
    }
}

fn key(root: &Path, address: &str) -> Result<String> {
    if address.contains("://") && !address.starts_with("file://") {
        return remote_key(address).filter(|_| address.starts_with("https://")).with_context(|| format!("{address} cannot be read back later: give an https address without query, fragment or backslash"));
    }
    let root = root.canonicalize().with_context(|| format!("the database's source root {}", root.display()))?;
    let path = Path::new(local(address)).canonicalize().with_context(|| address.to_string())?;
    let Ok(below) = path.strip_prefix(&root) else {
        bail!("{} is outside this database's source root {}: place the file under that root, or write to the database whose root holds it", path.display(), root.display())
    };
    ensure!(path.is_file(), "{address} is not a file");
    Ok(below.to_str().context("the path is not UTF-8")?.replace('\\', "/"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("jitk-bundle-{name}-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("root/a")).unwrap();
        dir
    }

    #[test]
    fn a_source_gets_the_key_that_scan_gives_it() {
        let dir = folder("key");
        let root = dir.join("root");
        std::fs::write(root.join("a/b.md"), "x").unwrap();
        std::fs::write(dir.join("outside.md"), "x").unwrap();
        let file = root.join("a/b.md").display().to_string();
        assert_eq!(key(&root, &file).unwrap(), "a/b.md");
        assert_eq!(key(&root, &format!("file://{file}")).unwrap(), "a/b.md");
        assert_eq!(key(&root, &root.join("a/../a/b.md").display().to_string()).unwrap(), "a/b.md");
        assert!(key(&root, &dir.join("outside.md").display().to_string()).unwrap_err().to_string().contains("outside this database's source root"));
        assert!(key(&root, &root.join("a").display().to_string()).is_err());
        let url = "https://example.org/docs/b.md";
        assert_eq!(key(&root, url).unwrap(), remote_key(url).unwrap());
        for bad in ["http://example.org/b.md", "https://example.org/b.md?x=1", "elsewhere://bucket/b.md"] { assert!(key(&root, bad).is_err(), "{bad}") }
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn one_owner_at_a_time() {
        let dir = folder("lock");
        let path = dir.join("k.lbdb").display().to_string();
        let held = lock(&path).unwrap();
        assert!(lock(&path).unwrap_err().to_string().contains("in use"));
        drop(held);
        lock(&path).unwrap();
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// The address is recorded once, and never changes silently.
    #[test]
    fn a_web_source_is_registered_once() {
        let dir = folder("register");
        let db = Database::new(dir.join("k.lbdb"), SystemConfig::default()).unwrap();
        let store = {
            let c = lbug::Connection::new(&db).unwrap();
            let value = "STRUCT(parent INT64, field STRING, tag STRING, owner INT64, text STRING, integer INT64, real DOUBLE, flag BOOL)[]";
            c.query("CREATE NODE TABLE JReceipt(sourceKey STRING PRIMARY KEY, version STRING, count INT64)").unwrap();
            c.query(&format!("CREATE NODE TABLE JNative(id STRING PRIMARY KEY, sourceKey STRING, version STRING, payload {value}, sourceText STRING)")).unwrap();
            c.query(&format!("CREATE NODE TABLE JConfig(id STRING PRIMARY KEY, value {value})")).unwrap();
            Ladybug::open(&db, dir.join("staging")).unwrap()
        };
        let url = "https://example.org/page";
        let key = remote_key(url).unwrap();
        store.register(&key, url, true).unwrap();
        store.register(&key, url, true).unwrap();
        let held = store.run("MATCH (c:JConfig) RETURN c.id, c.value", vec![]).unwrap();
        assert_eq!(held.len(), 1);
        assert_eq!(held[0][0].to_string(), format!("remote:{key}"));
        let value = held[0][1].to_string();
        for part in [url, "ingest", "parser_hint", "html"] { assert!(value.contains(part), "{value}") }
        assert!(store.register(&key, "https://example.org/other", false).is_err());
        drop(store);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
