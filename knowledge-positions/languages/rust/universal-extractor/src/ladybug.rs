//! Ladybug: the existing writer's destination, in the JITK schema (`JItem`, `JEdge`, `JNative`, ...).
//! Nothing is mapped or created here. The writer puts the parser's vectors on their KPs; touch 1 makes
//! the missing ones.
use anyhow::{ensure, Result};
use jitk_ladybug_writer::Ladybug;
use jitk_knowledge_writer::Source;
use jitk_universal_extractor::setting;
use lbug::{Database, SystemConfig};

pub fn write(source: &Source) -> Result<&'static str> {
    let path = setting("JITK_LADYBUG_DATABASE")?;
    // Opening a path that does not exist would create an empty database without the schema.
    ensure!(std::path::Path::new(&path).exists(), "{path} does not exist; create it with native_create_database_ladybug");
    let db = Database::new(&path, SystemConfig::default())?;
    let mut store = Ladybug::open(&db, format!("{path}.staging").into())?;
    let (authority, _) = store.scope()?;
    ensure!(authority == source.authority, "the database belongs to {authority}, JITK_AUTHORITY is {}", source.authority);
    crate::publish(&mut store, source)
}
