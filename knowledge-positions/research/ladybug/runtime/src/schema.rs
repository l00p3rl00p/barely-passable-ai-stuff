//! The store schema, in one place. Used by create_database (and by admission tests) so a
//! newly created database has exactly the tables, columns, types and primary keys of the
//! established store. `tests::matches_reference_store` proves that against a real store copy.
//! Architectural decision (2026-12-27): Native is the JITK-designated stored retrieval location
//! for ingested information; reference reads the original or referenced location. KPs retain
//! identical original identity, provenance and coordinates in either mode. JNative/JNativeChunk
//! implement this custody role here, not a mandatory duplicate dataset or storage medium.
//! JItem.id identifies the KP; sourceKey/version identify the original source/version;
//! JItem.nativeId resolves the associated JNative observation (and its retained chunks when
//! ingested). It is not the KP's own id. Source coordinates locate the relevant evidence.
//! Reference resolves the original/referenced location; ingestion resolves JITK's stored location.
use lbug::{Connection, Value};
use serde_json::json;

use crate::admit::{encode, value_list};

/// Layout tag recorded in the scope config; readers use it to decode native payloads.
pub const NATIVE_LAYOUT: &str = "universal-0.23.1-typed-v3";

const VALUE_DDL: &str = "STRUCT(parent INT64, field STRING, tag STRING, owner INT64, text STRING, integer INT64, real DOUBLE, flag BOOL)[]";
const TREE_STR: &[&str] = &["kind", "grammar_name", "field"];
const TREE_U64: &[&str] = &["kind_id", "grammar_id", "native_id", "parse_state", "next_parse_state", "start_byte", "end_byte", "parent", "ordinal", "child_count", "named_child_count", "descendant_count"];
const TREE_BOOL: &[&str] = &["named", "extra", "missing", "error", "has_error", "has_changes"];
const TREE_PTS: &[&str] = &["start_point", "end_point"];

/// Every DDL statement, in order. The ALTERs reproduce the column order of the established store
/// (those columns were added after the original tables).
pub(crate) fn ddl() -> Vec<String> {
    let tree = format!("STRUCT({})[]", TREE_STR.iter().map(|n| format!("{n} STRING")).chain(TREE_U64.iter().map(|n| format!("{n} UINT64")))
        .chain(TREE_BOOL.iter().map(|n| format!("{n} BOOL"))).chain(TREE_PTS.iter().map(|n| format!("{n} UINT64[]"))).collect::<Vec<_>>().join(","));
    let item = "id STRING PRIMARY KEY,sourceKey STRING,version STRING,active BOOL,kind STRING,unitKey STRING,startByte INT64,endByte INT64,startChar INT64,endChar INT64,nameFromSpan BOOL,locationUnit STRING,name STRING,lexical STRING,nativeId STRING,spanHash STRING,authorHash STRING,machineHash STRING,logicalHash STRING,touch INT32,hasLink BOOL";
    vec![
        format!("CREATE NODE TABLE JNative(id STRING PRIMARY KEY, sourceKey STRING, version STRING, payload {VALUE_DDL}, sourceText STRING)"),
        format!("CREATE NODE TABLE JNativeChunk(id STRING PRIMARY KEY, observationId STRING, ordinal INT64, payload {VALUE_DDL}, treeOrdinal INT64, treeNodes {tree})"),
        format!("CREATE NODE TABLE JItem({item},record {VALUE_DDL},searchable STRING, vec FLOAT[512])"),
        format!("CREATE REL TABLE JEdge(FROM JItem TO JItem,edgeKey STRING,predicate STRING,origin STRING,qualification STRING,ordinal INT64,childKey STRING,sourceVersion STRING,data {VALUE_DDL})"),
        "CREATE NODE TABLE JReceipt(sourceKey STRING PRIMARY KEY, version STRING, count INT64)".into(),
        format!("CREATE NODE TABLE JUse(id STRING PRIMARY KEY, item STRING, cue STRING, day STRING, anchor {VALUE_DDL})"),
        format!("CREATE NODE TABLE JRetainedFinding(operationId STRING PRIMARY KEY, item STRING, version STRING, finding {VALUE_DDL})"),
        format!("CREATE NODE TABLE JConfig(id STRING PRIMARY KEY, value {VALUE_DDL})"),
        "ALTER TABLE JItem ADD deterministicAssessment STRING".into(),
        "ALTER TABLE JItem ADD ngramVec FLOAT[512]".into(),
        "ALTER TABLE JItem ADD semanticVec FLOAT[256]".into(),
        "ALTER TABLE JItem ADD candidateInput STRING".into(),
        "ALTER TABLE JItem ADD semanticSpace STRING".into(),
    ]
}

/// Create the full schema plus the scope record (authority and originals root) in one transaction
/// on a brand-new, empty database. Fails rather than altering an existing schema.
pub fn create(c: &Connection, authority: &str, root: &str) -> Result<(), String> {
    // Every canonical identity is scoped by the authority: an empty one would scope nothing.
    if authority.trim().is_empty() { return Err("invalid_input: authority must be nonempty".into()) }
    c.query("BEGIN TRANSACTION").map_err(|e| e.to_string())?;
    let run = || -> Result<(), String> {
        for q in ddl() { c.query(&q).map_err(|e| format!("{q}: {e}"))?; }
        let mut p = c.prepare("CREATE (n:JConfig {id:'scope', value:$v})").map_err(|e| e.to_string())?;
        let v: Value = value_list(encode(&json!({"authority": authority, "root": root, "native_layout": NATIVE_LAYOUT})));
        c.execute(&mut p, vec![("v", v)]).map_err(|e| e.to_string())?;
        Ok(())
    };
    match run() {
        Ok(()) => c.query("COMMIT").map(|_| ()).map_err(|e| e.to_string()),
        Err(e) => { let _ = c.query("ROLLBACK"); Err(e) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::Db;

    /// (table, type, every table_info row in full: property id, name, type, default, primary key ...)
    /// for every table, via the engine's own catalog.
    fn catalog(db: &Db) -> Vec<(String, String, Vec<String>)> {
        let mut out: Vec<_> = db.q("CALL show_tables() RETURN name, type", vec![]).unwrap().into_iter().map(|r| {
            let name = r[0].as_str().unwrap().to_string();
            let cols = db.q(&format!("CALL table_info('{name}') RETURN *"), vec![]).unwrap().into_iter()
                .map(|c| serde_json::to_string(&c).unwrap()).collect();
            (name, r[1].as_str().unwrap().to_string(), cols)
        }).collect();
        out.sort();
        out
    }

    /// Compare a freshly created database with a real store copy. Run with
    /// JITK_SCHEMA_REF=<copy of a real store .lbdb> and JITK_SCHEMA_DIR=<empty scratch dir>.
    #[test]
    fn matches_reference_store() {
        let (Ok(reference), Ok(dir)) = (std::env::var("JITK_SCHEMA_REF"), std::env::var("JITK_SCHEMA_DIR")) else { eprintln!("JITK_SCHEMA_REF/JITK_SCHEMA_DIR unset: comparison not requested"); return };
        let fresh = std::path::Path::new(&dir).join("fresh.lbdb");
        {
            let db = lbug::Database::new(&fresh, lbug::SystemConfig::default()).unwrap();
            create(&Connection::new(&db).unwrap(), "fresh", &dir).unwrap();
        }
        let r = catalog(&Db::open(std::path::Path::new(&reference), false, true).unwrap());
        let f = catalog(&Db::open(&fresh, false, true).unwrap());
        for (a, b) in r.iter().zip(f.iter()) { if a != b { eprintln!("DIFF\n ref:   {a:?}\n fresh: {b:?}") } }
        eprintln!("reference tables: {}", r.iter().map(|t| format!("{}({} cols)", t.0, t.2.len())).collect::<Vec<_>>().join(", "));
        assert_eq!(r, f, "schema differs from the reference store");
        let scope = Db::open(std::path::Path::new(&reference), false, true).unwrap().config("scope").unwrap().unwrap();
        eprintln!("reference scope keys: {:?}", scope.as_object().map(|o| o.keys().collect::<Vec<_>>()));
        assert_eq!(scope["native_layout"], json!(NATIVE_LAYOUT), "native layout tag differs");
    }
}
