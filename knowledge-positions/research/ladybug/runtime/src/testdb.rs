//! Test-only: a fresh disposable database built from the in-repo originals
//! (tests/fixtures/write-originals: guide.md, tool.py, lib.rs, ...). Replaces the env-var
//! database copies the formerly ignored tests needed; nothing here reads ~/jitk or a secret.
use std::path::PathBuf;

use serde_json::json;

use crate::db::Db;

/// Create, scan and (optionally) deterministically enrich a new database under the temp dir.
/// Returns its path; the caller opens it as it needs (read-write, read-only, owner).
pub fn fresh(tag: &str, enrich: bool) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("jitk-testdb-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let root = dir.join("originals");
    std::fs::create_dir_all(&root).unwrap();
    let src = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/write-originals");
    for e in std::fs::read_dir(&src).unwrap() {
        let e = e.unwrap();
        if e.file_type().unwrap().is_file() { std::fs::copy(e.path(), root.join(e.file_name())).unwrap(); }
    }
    let path = dir.join(format!("kp-{tag}.lbdb"));
    {
        let d = lbug::Database::new(&path, lbug::SystemConfig::default()).unwrap();
        crate::schema::create(&lbug::Connection::new(&d).unwrap(), &format!("kp-{tag}"), root.canonicalize().unwrap().to_str().unwrap()).unwrap();
    }
    let db = Db::open(&path, false, false).unwrap();
    let (o, d) = crate::admit::scan(&db, &json!({})).map_err(|f| f.message).unwrap();
    assert_eq!(o, "completed", "{d}");
    if enrich {
        let (o, d) = crate::enrich::enrich_deterministic(&db, &json!({"scope": {"project": db.authority}})).map_err(|f| f.message).unwrap();
        assert_eq!(o, "completed", "{d}");
    }
    path
}
