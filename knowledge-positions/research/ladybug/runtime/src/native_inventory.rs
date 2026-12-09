//! Native capability inventory (SDF-NATIVE-01, conformance/requirements.md:100-108) and the
//! algorithm inventory (MCP-06, mcp-operational-checklist.md:13), served by capabilities.
//!
//! Everything about the engine is discovered from the running lbug engine through its own
//! discovery calls (DB_VERSION, SHOW_FUNCTIONS, SHOW_LOADED_EXTENSIONS, SHOW_OFFICIAL_EXTENSIONS,
//! SHOW_INDEXES, CURRENT_SETTING), never from a hand-kept list. "What the kit uses" is computed
//! by intersecting the offered function names with the identifiers called inside the Cypher
//! text compiled into this binary (the runtime's own source), so the comparison cannot drift
//! from the code. Implementation-imposed restrictions are listed with their purpose and the
//! knob or contract that governs them.
use serde_json::{json, Value as J};
use std::collections::BTreeSet;

use crate::db::Db;

/// The runtime's own source, compiled in, scanned for the Cypher it sends to the engine.
const SOURCES: &[(&str, &str)] = &[
    ("admit.rs", include_str!("admit.rs")), ("db.rs", include_str!("db.rs")), ("enrich.rs", include_str!("enrich.rs")),
    ("export.rs", include_str!("export.rs")), ("graph.rs", include_str!("graph.rs")), ("import.rs", include_str!("import.rs")),
    ("maintain.rs", include_str!("maintain.rs")), ("mcp.rs", include_str!("mcp.rs")), ("obs_stream.rs", include_str!("obs_stream.rs")),
    ("ops.rs", include_str!("ops.rs")), ("ranked.rs", include_str!("ranked.rs")), ("remote.rs", include_str!("remote.rs")),
    ("reset.rs", include_str!("reset.rs")), ("resolve.rs", include_str!("resolve.rs")), ("resonance.rs", include_str!("resonance.rs")),
    ("schema.rs", include_str!("schema.rs")), ("search.rs", include_str!("search.rs")), ("similarity.rs", include_str!("similarity.rs")),
    ("text.rs", include_str!("text.rs")), ("tools.rs", include_str!("tools.rs")), ("touch1.rs", include_str!("touch1.rs")),
    ("workspace.rs", include_str!("workspace.rs")),
];

/// Rust string literals in `src` that are Cypher statements (contain a Cypher clause keyword).
fn cypher_literals(src: &str) -> Vec<String> {
    literals(src).into_iter().filter(|lit| ["MATCH ", "RETURN ", "UNWIND ", "CREATE ", "MERGE ", "CALL "].iter().any(|k| lit.contains(k))).collect()
}

/// Every Rust string literal in `src`.
fn literals(src: &str) -> Vec<String> {
    let b = src.as_bytes();
    let (mut out, mut i) = (vec![], 0);
    while i < b.len() {
        // Skip char literals such as '"' so they do not open a string.
        if b[i] == b'\'' && i + 2 < b.len() && b[i + 2] == b'\'' { i += 3; continue }
        if b[i] == b'"' {
            let start = i + 1;
            i += 1;
            while i < b.len() && b[i] != b'"' { if b[i] == b'\\' { i += 1 } i += 1 }
            let lit = &src[start..i.min(src.len())];
            out.push(lit.to_string());
        }
        i += 1;
    }
    out
}

/// Lower-cased identifiers immediately followed by "(" in a Cypher text.
fn called(text: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let mut word = String::new();
    for c in text.chars() {
        if c.is_ascii_alphanumeric() || c == '_' { word.push(c); continue }
        if c == '(' && !word.is_empty() && !word.starts_with(|d: char| d.is_ascii_digit()) { out.insert(word.to_lowercase()); }
        word.clear();
    }
    out
}

/// One discovery call; its rows, or the engine's own error text (recorded, not hidden).
fn call(db: &Db, q: &str) -> Result<Vec<Vec<J>>, String> { db.q(q, vec![]) }

/// The inventory served under capabilities.native_inventory and capabilities.algorithms.
pub fn inventory(db: &Db, search_methods: &J, graph_algorithms: &J) -> (J, J) {
    let version = call(db, "CALL db_version() RETURN *").map(|r| r.first().and_then(|x| x.first()).cloned().unwrap_or(J::Null));
    let functions = call(db, "CALL show_functions() RETURN *");
    let mut offered: BTreeSet<String> = BTreeSet::new();
    let mut by_type: std::collections::BTreeMap<String, usize> = Default::default();
    if let Ok(rows) = &functions {
        for r in rows {
            if let Some(n) = r.first().and_then(|v| v.as_str()) { offered.insert(n.to_lowercase()); }
            *by_type.entry(r.get(1).and_then(|v| v.as_str()).unwrap_or("unknown").to_string()).or_default() += 1;
        }
    }
    // The kit's Cypher, scanned from the compiled-in source.
    let mut statements = 0usize;
    let mut kit_called: BTreeSet<String> = BTreeSet::new();
    let mut named: BTreeSet<String> = BTreeSet::new();
    for (_, src) in SOURCES {
        for lit in cypher_literals(src) { statements += 1; kit_called.extend(called(&lit)); }
        // Function names chosen at run time and spliced into Cypher (e.g. the vector metric):
        // a whole literal that is an offered multi-word function name.
        for lit in literals(src) { let l = lit.to_lowercase(); if l.contains('_') && offered.contains(&l) { named.insert(l); } }
    }
    // Table names are called like functions in DDL (CREATE NODE TABLE JItem(...)); not functions.
    let tables: BTreeSet<String> = call(db, "CALL show_tables() RETURN *").unwrap_or_default().into_iter()
        .filter_map(|r| r.get(1).and_then(|v| v.as_str()).map(str::to_lowercase)).collect();
    let used: Vec<&String> = kit_called.iter().chain(named.iter()).collect::<BTreeSet<_>>().into_iter().filter(|n| offered.contains(*n)).collect();
    let not_native: Vec<&String> = kit_called.iter().filter(|n| !offered.contains(*n) && !tables.contains(*n)).collect();
    let rows = |q: &str| call(db, q).map(|r| J::from(r.into_iter().map(J::from).collect::<Vec<_>>())).unwrap_or_else(|e| json!({"error": e}));
    let settings: serde_json::Map<String, J> = ["threads", "timeout", "var_length_extend_max_depth", "enable_semi_mask", "checkpoint_threshold", "spill_to_disk"]
        .iter().map(|s| (s.to_string(), call(db, &format!("CALL current_setting('{s}') RETURN *")).map(|r| r.first().and_then(|x| x.first()).cloned().unwrap_or(J::Null))
            .unwrap_or_else(|e| json!({"error": e})))).collect();
    let loaded = rows("CALL show_loaded_extensions() RETURN *");
    let official = rows("CALL show_official_extensions() RETURN *");
    let algo_loaded = loaded.to_string().to_lowercase().contains("algo");
    let native = json!({
        "engine": {"crate": "lbug", "crate_version": "0.23.1", "db_version": version.unwrap_or_else(|e| json!({"error": e})),
                   "buffer_pool_mb": std::env::var("JITK_LADYBUG_BUFFER_MB").ok(), "settings": settings},
        "discovery": "native calls DB_VERSION, SHOW_FUNCTIONS, SHOW_LOADED_EXTENSIONS, SHOW_OFFICIAL_EXTENSIONS, SHOW_INDEXES, CURRENT_SETTING on this database",
        "functions": {"offered": offered.len(), "by_type": by_type, "error": functions.as_ref().err()},
        "extensions": {"loaded": loaded, "official": official},
        "indexes": rows("CALL show_indexes() RETURN *"),
        "kit_use": {"basis": "identifiers called inside the Cypher literals compiled into this binary, intersected with SHOW_FUNCTIONS",
                    "cypher_statements": statements, "native_functions_used": used, "named_for_dynamic_cypher": named, "used_count": used.len(),
                    "called_but_not_offered": not_native},
        // Implementation-imposed restrictions on native capability, each with its purpose and governing knob.
        "restrictions": [
            {"restriction": "no raw Cypher from clients; only typed operations", "purpose": "authorization, scope isolation and the UKC record contract (mcp-operations.md:13-17)", "mechanism": "tool dispatch with JSON-schema validation", "alternative_considered": "a read-only Cypher tool: rejected, it would bypass project scope and identity checks"},
            {"restriction": "one native owner per database file", "purpose": "integrity: one writer (lbug is single-writer per file)", "mechanism": "exclusive flock on <db>.lock", "knob": null},
            {"restriction": "native query timeout", "purpose": "bounded latency for shared owners", "mechanism": "Connection::set_query_timeout", "knob": "JITK_LADYBUG_QUERY_TIMEOUT_MS (default 60000)"},
            {"restriction": "buffer pool size", "purpose": "bounded memory", "mechanism": "SystemConfig::buffer_pool_size", "knob": "JITK_LADYBUG_BUFFER_MB (engine default when unset)"},
            {"restriction": "search page at most 200, default 50", "purpose": "response bound (SDF 1.6.0 retrieval contract)", "mechanism": "input schema", "continuation": "options.cursor / pagination"},
            {"restriction": "traversal at most 3 hops, 100 nodes, 100 edges per page", "purpose": "bounded traversal (MCP-07 default of three hops)", "mechanism": "input schema", "continuation": "filters.cursor"},
            {"restriction": "per-source positioned bytes", "purpose": "bounded admission memory for pathological nesting", "mechanism": "admit::parse bound", "knob": "JITK_LADYBUG_MAX_POSITIONED_BYTES (default 256 MiB)"},
            {"restriction": "native extensions are not installed or loaded by the runtime", "purpose": "no network at admission or query time (UKC-05)", "mechanism": "no INSTALL/LOAD issued", "alternative_considered": "loading the official algo extension: would need a network install; graph algorithms run in-kit on bounded recorded edges instead"},
        ],
    });
    let algorithms = json!({
        "search_methods": search_methods,
        "graph_algorithms": {"names": graph_algorithms, "tool": "neighbors_ladybug filters.algorithm (+ filters.target for shortest_path/reachable)",
            "execution": "in-kit Rust over the bounded recorded JEdge view returned by native reads (no persisted second graph); networkx parity tested by graph::tests::networkx_parity",
            "bounds": {"hops": 3, "node_limit": 100, "edge_limit": 100}},
        "native_graph_algorithms": {"algo_extension_loaded": algo_loaded,
            "note": "the engine's official algo extension is listed under native_inventory.extensions.official; it is not loaded (see restrictions)"},
        "vector_metrics": {"native_functions": ["array_cosine_similarity", "array_distance", "array_dot_product", "array_inner_product"]},
    });
    (native, algorithms)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scans_cypher_calls_only() {
        let src = r#"let a = x.max(3); db.q("MATCH (n) RETURN count(n), array_cosine_similarity(n.v, $v)", vec![]); let c = '"'; let s = "not cypher size(x)";"#;
        let lits = cypher_literals(src);
        assert_eq!(lits.len(), 1);
        let c = called(&lits[0]);
        assert!(c.contains("count") && c.contains("array_cosine_similarity") && !c.contains("max") && !c.contains("size"), "{c:?}");
    }
}
