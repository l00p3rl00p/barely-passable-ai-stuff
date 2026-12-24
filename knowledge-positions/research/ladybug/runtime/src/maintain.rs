//! Target KP maintainer: verify / maintain / status audit (SDF core/lifecycle.md §11 "Native
//! maintenance"; contracts/public-operations.md verify(ids)).
//!
//! The SDF, not the previous Python runtime, defines correct behaviour:
//! * Health check, diagnosis and repair are distinct. Audit (`maintain` without apply, `status`
//!   audit mode, `verify`) performs NO writes; repair runs only on an explicit `apply:true`.
//! * Repair restores or removes derived access with established ownership only. It never performs
//!   first-time deterministic enrichment and never advances a touch. Missing new access is reported
//!   for the separate `enrich_deterministic` operation.
//! * Every finding states expected, observed, method, evidence and discrepancy, and is classified
//!   `missing`, `conflict` or `unsupported`. An isolated node or approximate match is not a defect.
//! * Status audit reruns the checks on the live store; nothing here returns a historical receipt.
//!
//! Native Cypher first (user requirement): every check and every repair is one set-based statement
//! executed by the engine, including the canonical identity recompute (`sha256` and JSON string
//! escaping via `replace`). Rust only orchestrates, and does what Cypher cannot:
//!   1. identity recompute for the rare rows whose fields hold control characters other than
//!      \n \r \t \b \f (JSON \u00XX escaping), counted and reported;
//!   2. decode of the recorded value crosswalk (`record`) to check its round trip;
//!   3. acquiring originals over HTTPS in `verify(ids)` (explicit, bounded scope) and hashing them.
use lbug::{LogicalType, Value};
use serde_json::{json, Map, Value as J};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use crate::db::Db;
use crate::ops::{fault, Done, Fault};

const SAMPLE: i64 = 20;
const MAX_VERIFY_IDS: usize = 200;
/// Distinct originals `verify` may acquire per call; the rest is reported as unchecked coverage.
const MAX_ORIGINALS: usize = 8;
/// Accepted squared-norm window for stored unit vectors (float32 storage).
const UNIT_LO: f64 = 0.999;
const UNIT_HI: f64 = 1.001;

fn s(v: &str) -> Value { Value::String(v.to_string()) }
fn native(e: String) -> Fault { fault("native_failure", e) }
fn now_unix() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0) }

/// Parameters for the native identity expression (JSON string escaping as Python json.dumps,
/// ensure_ascii=False, compact separators).
fn identity_params(db: &Db) -> Vec<(&'static str, Value)> {
    vec![
        ("auth_json", s(&serde_json::to_string(&db.authority).unwrap())),
        ("dq", s("\"")), ("bs", s("\\")), ("bsbs", s("\\\\")), ("bsq", s("\\\"")),
        ("nl", s("\n")), ("bsn", s("\\n")), ("cr", s("\r")), ("bsr", s("\\r")), ("tab", s("\t")), ("bst", s("\\t")),
        ("bk", s("\u{8}")), ("bsb", s("\\b")), ("ff", s("\u{c}")), ("bsf", s("\\f")),
        // Characters JSON escapes as \u00XX: not expressible with replace(); such rows go to Rust.
        ("ctl", s("[\\x00-\\x07\\x0b\\x0e-\\x1f]")),
    ]
}

/// JSON-encode one string column natively (null stays JSON null).
fn json_field(f: &str) -> String {
    let esc = format!("replace(replace(replace(replace(replace(replace(replace({f},$bs,$bsbs),$dq,$bsq),$nl,$bsn),$cr,$bsr),$tab,$bst),$bk,$bsb),$ff,$bsf)");
    format!("CASE WHEN {f} IS NULL THEN 'null' ELSE concat($dq,{esc},$dq) END")
}

/// Canonical identity recomputed by the engine: ukc:v1: + sha256(["ukc/1",authority,key,version,kind,unit]).
fn native_identity(n: &str) -> String {
    format!("concat('ukc:v1:',sha256(concat('[\"ukc/1\",',$auth_json,',',{},',',{},',',{},',',{},']')))",
        json_field(&format!("{n}.sourceKey")), json_field(&format!("{n}.version")), json_field(&format!("{n}.kind")), json_field(&format!("{n}.unitKey")))
}

/// Rows whose identity the engine cannot encode (control characters needing \u00XX).
fn needs_rust_identity(n: &str) -> String {
    ["sourceKey", "version", "kind", "unitKey"].iter().map(|f| format!("coalesce(regexp_matches({n}.{f},$ctl),false)")).collect::<Vec<_>>().join(" OR ")
}

/// One native check: a WHERE over the active store, a sample id expression, optional repair.
struct Check {
    name: &'static str,
    classification: &'static str,
    method: &'static str,
    expected: &'static str,
    /// MATCH ... WHERE ... (no RETURN); `id` names the sample identity expression.
    pattern: String,
    id: &'static str,
    /// SET clause applied to the same pattern on explicit apply; derived access only.
    repair: Option<(&'static str, &'static str)>,
    identity_params: bool,
}

/// Derived proximity profile cleared together: enrichment re-derives it (candidateInput NULL = pending).
const CLEAR_PROFILE: (&str, &str) = ("SET n.ngramVec=NULL, n.semanticVec=NULL, n.candidateInput=NULL",
    "removed the invalid derived proximity profile; the position is pending for enrich_deterministic (no touch advanced)");

fn unit(col: &str) -> String {
    format!("n.{col} IS NOT NULL AND NOT (array_inner_product(n.{col},n.{col}) > {UNIT_LO} AND array_inner_product(n.{col},n.{col}) < {UNIT_HI})")
}

fn checks() -> Vec<Check> {
    vec![
        Check { name: "edge_endpoint_inactive", classification: "missing", method: "native cypher: recorded JEdge endpoints",
            expected: "a relation between current knowledge connects two active positions",
            pattern: "MATCH (a:JItem)-[e:JEdge]->(b:JItem) WHERE a.active <> b.active".into(), id: "CASE WHEN a.active THEN a.id ELSE b.id END", repair: None, identity_params: false },
        Check { name: "containment_missing", classification: "missing", method: "native cypher: incoming native-parser contains edge per active position",
            expected: "every active non-source position is contained by one active position (a rescan of the unchanged source restores it)",
            pattern: "MATCH (n:JItem) WHERE n.active=true AND NOT (n.kind='source' AND n.unitKey='source') OPTIONAL MATCH (p:JItem)-[e:JEdge]->(n) WHERE p.active=true AND e.origin='native-parser' AND e.predicate='contains' WITH n, count(e) AS parents WHERE parents=0".into(),
            id: "n.id", repair: None, identity_params: false },
        Check { name: "edge_version_stale", classification: "conflict", method: "native cypher: JEdge.sourceVersion vs endpoint versions",
            expected: "a recorded relation's evidence version equals the current version of one of its endpoints",
            pattern: "MATCH (a:JItem)-[e:JEdge]->(b:JItem) WHERE a.active=true AND b.active=true AND e.sourceVersion IS NOT NULL AND e.sourceVersion <> a.version AND e.sourceVersion <> b.version".into(),
            id: "a.id", repair: None, identity_params: false },
        Check { name: "identity_malformed", classification: "conflict", method: "native cypher: identity format",
            expected: "id is ukc:v1: followed by 64 lowercase hex digits",
            pattern: "MATCH (n:JItem) WHERE n.active=true AND NOT regexp_matches(n.id,'^ukc:v1:[0-9a-f]{64}$')".into(), id: "n.id", repair: None, identity_params: false },
        Check { name: "identity_mismatch", classification: "conflict", method: "native cypher: sha256 recompute of [ukc/1,authority,key,version,kind,unit]",
            expected: "stored id equals the canonical identity of its recorded coordinates (corrupt_record otherwise)",
            pattern: format!("MATCH (n:JItem) WHERE n.active=true AND NOT ({}) AND n.id <> {}", needs_rust_identity("n"), native_identity("n")),
            id: "n.id", repair: None, identity_params: true },
        Check { name: "receipt_missing", classification: "missing", method: "native cypher: JReceipt per active source",
            expected: "every active source has an admission receipt",
            pattern: "MATCH (n:JItem) WHERE n.active=true OPTIONAL MATCH (r:JReceipt {sourceKey:n.sourceKey}) WITH n,r WHERE r IS NULL".into(), id: "n.id", repair: None, identity_params: false },
        Check { name: "receipt_version_conflict", classification: "conflict", method: "native cypher: JItem.version vs JReceipt.version",
            expected: "active positions carry the admitted source version",
            pattern: "MATCH (n:JItem),(r:JReceipt) WHERE n.active=true AND r.sourceKey=n.sourceKey AND r.version <> n.version".into(), id: "n.id", repair: None, identity_params: false },
        Check { name: "native_missing", classification: "missing", method: "native cypher: JNative per active position",
            expected: "every active position references its recorded native observation",
            pattern: "MATCH (n:JItem) WHERE n.active=true OPTIONAL MATCH (s:JNative {id:n.nativeId}) WITH n,s WHERE s IS NULL".into(), id: "n.id", repair: None, identity_params: false },
        Check { name: "native_version_conflict", classification: "conflict", method: "native cypher: JNative source/version vs position",
            expected: "the native observation belongs to the same source and version",
            pattern: "MATCH (n:JItem),(s:JNative) WHERE n.active=true AND s.id=n.nativeId AND (s.version <> n.version OR s.sourceKey <> n.sourceKey)".into(), id: "n.id", repair: None, identity_params: false },
        Check { name: "touch_record_missing", classification: "missing", method: "native cypher: touch vs recorded values",
            expected: "a touched position (touch >= 1) carries its recorded value crosswalk",
            pattern: "MATCH (n:JItem) WHERE n.active=true AND n.touch >= 1 AND n.record IS NULL".into(), id: "n.id", repair: None, identity_params: false },
        Check { name: "profile_unbound", classification: "conflict", method: "native cypher: candidateInput vs logicalHash",
            expected: "a proximity profile is bound to its record's logical digest (pi2:+logicalHash, or the previous-version cohort logicalHash)",
            pattern: "MATCH (n:JItem) WHERE n.active=true AND n.candidateInput IS NOT NULL AND n.candidateInput <> concat('pi2:',n.logicalHash) AND n.candidateInput <> n.logicalHash".into(),
            id: "n.id", repair: Some(CLEAR_PROFILE), identity_params: false },
        Check { name: "profile_without_binding", classification: "conflict", method: "native cypher: vectors without candidateInput",
            expected: "stored ngram/semantic vectors carry the binding that says what they were derived from",
            pattern: "MATCH (n:JItem) WHERE n.active=true AND n.candidateInput IS NULL AND (n.ngramVec IS NOT NULL OR n.semanticVec IS NOT NULL)".into(),
            id: "n.id", repair: Some(CLEAR_PROFILE), identity_params: false },
        Check { name: "semantic_space_missing", classification: "conflict", method: "native cypher: semanticVec vs semanticSpace",
            expected: "a semantic vector declares its model space",
            pattern: "MATCH (n:JItem) WHERE n.active=true AND n.semanticVec IS NOT NULL AND n.semanticSpace IS NULL".into(),
            id: "n.id", repair: Some(CLEAR_PROFILE), identity_params: false },
        Check { name: "profile_vector_not_unit", classification: "conflict", method: "native cypher: array_inner_product squared norm",
            expected: "stored ngram/semantic vectors are finite and L2-normalized",
            pattern: format!("MATCH (n:JItem) WHERE n.active=true AND (({}) OR ({}))", unit("ngramVec"), unit("semanticVec")),
            id: "n.id", repair: Some(CLEAR_PROFILE), identity_params: false },
        Check { name: "legacy_vector_not_unit", classification: "conflict", method: "native cypher: array_inner_product squared norm",
            expected: "the legacy lexical vector is finite and L2-normalized",
            pattern: format!("MATCH (n:JItem) WHERE n.active=true AND ({})", unit("vec")),
            id: "n.id", repair: Some(("SET n.vec=NULL", "removed the invalid legacy lexical vector (derived access; re-derivable)")), identity_params: false },
    ]
}

fn first_i64(rows: &[Vec<J>]) -> i64 { rows.first().and_then(|r| r[0].as_i64()).unwrap_or(0) }

/// Accepted relations (from all positions, or only `ids`) that are no longer what was accepted: the
/// edge rebuilt from its columns, details and the finding that carries it must hash to its stored
/// key, and the position's record must list that key. Returns (position id, edge key).
fn altered_accepted_edges(db: &Db, ids: Option<Value>) -> Result<Vec<(String, J)>, Fault> {
    let (sel, params) = match ids { Some(i) => (" AND a.id IN $ids", vec![("ids", i)]), None => ("", vec![]) };
    let rows = db.q(&format!("MATCH (a:JItem)-[e:JEdge]->(b:JItem) WHERE a.active=true AND e.origin='accepted-discovery'{sel}
        RETURN a.id,b.id,e.edgeKey,e.predicate,e.origin,e.qualification,e.sourceVersion,e.data,a.record"), params).map_err(native)?;
    Ok(rows.into_iter().filter_map(|r| {
        let id = r[0].as_str().unwrap_or("").to_string();
        let intact = || -> Option<bool> {
            let mut evidence = crate::values::decode(&r[7], None).ok()?;
            let from_finding = evidence.get("references_from_finding").is_some();
            let mut evidence = evidence.get_mut("evidence")?.take();
            let record = crate::values::decode(&r[8], None).ok()?;
            if !record["relation_keys"].as_array()?.contains(&r[2]) { return Some(false) }
            if let Some(v) = r[6].as_str() { evidence["source_version"] = json!(v) }
            if from_finding {
                let f = record["findings"].as_array()?.iter().find(|f| f["operation_id"] == evidence["operation_id"])?;
                evidence["references"] = f.get("evidence_refs").cloned()
                    .unwrap_or_else(|| json!([{"id": f["evidence_id"], "qualification": f["qualification"], "quote": f["evidence_quote"]}]));
            }
            let edge = json!({"subject": r[0], "target": r[1], "predicate": r[3], "origin": r[4], "qualification": r[5], "evidence": evidence});
            Some(r[2] == sha(crate::admit::dump(&edge).as_bytes()))
        };
        (intact() != Some(true)).then(|| (id, r[2].clone()))
    }).collect())
}

/// Derived-access columns later layouts added that this store does not have.
fn absent_columns(db: &Db) -> Result<Vec<&'static str>, Fault> {
    let have = db.q("CALL table_info('JItem') RETURN name", vec![]).map_err(native)?;
    Ok(["deterministicAssessment", "ngramVec", "semanticVec", "candidateInput", "semanticSpace"].into_iter().filter(|c| !have.iter().any(|r| r[0] == *c)).collect())
}

/// Run every native check; return findings plus per-check counts. No writes.
fn run_checks(db: &Db) -> Result<(Vec<J>, Map<String, J>), Fault> {
    let mut findings = vec![];
    let mut counts = Map::new();
    let absent = absent_columns(db)?;
    for c in checks() {
        // A store created before a column existed holds nothing to check there.
        if absent.iter().any(|col| c.pattern.contains(col)) { counts.insert(c.name.into(), json!("unsupported: column absent in this store")); continue }
        let p = || if c.identity_params { identity_params(db) } else { vec![] };
        let n = first_i64(&db.q(&format!("{} RETURN count(*)", c.pattern), p()).map_err(native)?);
        counts.insert(c.name.into(), json!(n));
        if n == 0 { continue }
        let mut sp = p(); sp.push(("k", Value::Int64(SAMPLE)));
        let sample: Vec<J> = db.q(&format!("{} RETURN DISTINCT {} AS i ORDER BY i LIMIT $k", c.pattern, c.id), sp).map_err(native)?.into_iter().map(|r| r[0].clone()).collect();
        findings.push(json!({"check": c.name, "classification": c.classification, "method": c.method, "expected": c.expected,
            "observed": {"count": n}, "evidence": {"sample_ids": sample, "sample_limit": SAMPLE},
            "discrepancy": format!("{n} active position(s)/relation(s) violate: {}", c.expected),
            "repairable": c.repair.is_some(), "repair": c.repair.map(|r| r.1)}));
    }
    let altered = altered_accepted_edges(db, None)?;
    counts.insert("accepted_edge_altered".into(), json!(altered.len()));
    if !altered.is_empty() {
        findings.push(json!({"check": "accepted_edge_altered", "classification": "conflict", "method": "rust sha256 recompute from edge, details and finding",
            "expected": "an accepted relation hashes to its recorded key", "observed": {"count": altered.len()},
            "evidence": {"sample_ids": altered.iter().take(SAMPLE as usize).map(|x| &x.0).collect::<Vec<_>>(), "sample_limit": SAMPLE},
            "discrepancy": "an accepted relation or its evidence was altered after acceptance", "repairable": false, "repair": null}));
    }
    // Rust-side identity recompute for rows the engine cannot JSON-encode (rule 1 in module docs).
    let rows = db.q(&format!("MATCH (n:JItem) WHERE n.active=true AND ({}) RETURN n.id,n.sourceKey,n.version,n.kind,n.unitKey", needs_rust_identity("n")), identity_params(db)).map_err(native)?;
    let bad: Vec<J> = rows.iter().filter(|r| crate::text::identity(&db.authority, r[1].as_str().unwrap_or(""), r[2].as_str().unwrap_or(""), r[3].as_str().unwrap_or(""), r[4].as_str().unwrap_or("")) != r[0].as_str().unwrap_or("")).map(|r| r[0].clone()).collect();
    counts.insert("identity_rust_recomputed".into(), json!(rows.len()));
    if !bad.is_empty() {
        findings.push(json!({"check": "identity_mismatch", "classification": "conflict", "method": "rust sha256 recompute (fields need JSON \\u00XX escaping)",
            "expected": "stored id equals the canonical identity of its recorded coordinates (corrupt_record otherwise)", "observed": {"count": bad.len()},
            "evidence": {"sample_ids": bad.iter().take(SAMPLE as usize).collect::<Vec<_>>()}, "discrepancy": "identity does not match recorded coordinates", "repairable": false, "repair": null}));
    }
    // Round trip of the recorded value crosswalk, in bounded batches (rule 2).
    let (mut decoded, mut undecodable, mut unresolved) = (0i64, vec![], vec![]);
    let mut skip = 0i64;
    loop {
        let rows = db.q("MATCH (n:JItem) WHERE n.active=true AND n.record IS NOT NULL RETURN n.id,n.record ORDER BY n.id SKIP $s LIMIT 2000", vec![("s", Value::Int64(skip))]).map_err(native)?;
        for r in &rows {
            decoded += 1;
            match crate::values::decode(&r[1], None) {
                Ok(v) if v.is_object() && v.get("findings").is_none_or(|f| f.is_array()) => {
                    if v["findings"].as_array().is_some_and(|f| f.iter().any(|x| x["status"] == "unresolved")) { unresolved.push(r[0].clone()) }
                }
                _ => undecodable.push(r[0].clone()),
            }
        }
        if rows.len() < 2000 { break }
        skip += 2000;
    }
    counts.insert("records_decoded".into(), json!(decoded));
    if !undecodable.is_empty() {
        findings.push(json!({"check": "record_decode_failed", "classification": "conflict", "method": "rust decode of the recorded value crosswalk",
            "expected": "the recorded value crosswalk decodes to an object with a findings list", "observed": {"count": undecodable.len()},
            "evidence": {"sample_ids": undecodable.iter().take(SAMPLE as usize).collect::<Vec<_>>()}, "discrepancy": "recorded values cannot be reconstructed (corrupt_record)", "repairable": false, "repair": null}));
    }
    if !unresolved.is_empty() {
        findings.push(json!({"check": "unresolved_discovery_evidence", "classification": "missing", "method": "rust decode of recorded findings",
            "expected": "retained discoveries resolve to their evidence", "observed": {"count": unresolved.len()},
            "evidence": {"sample_ids": unresolved.iter().take(SAMPLE as usize).collect::<Vec<_>>()}, "discrepancy": "recorded finding marked unresolved; never revalidated or inferred by maintenance", "repairable": false, "repair": null}));
    }
    Ok((findings, counts))
}

fn touch_distribution(db: &Db) -> Result<J, Fault> {
    let rows = db.q("MATCH (n:JItem) WHERE n.active=true RETURN n.touch, count(*) ORDER BY n.touch", vec![]).map_err(native)?;
    Ok(J::Object(rows.into_iter().map(|r| (r[0].to_string(), r[1].clone())).collect()))
}

/// Coverage of the live store (not defects): sizes and the profile cohorts awaiting enrichment.
fn coverage(db: &Db) -> Result<J, Fault> {
    let one = |q: &str| db.q(q, vec![]).map(|r| first_i64(&r)).map_err(native);
    let prof = if absent_columns(db)?.contains(&"candidateInput") { vec![] } else { db.q("MATCH (n:JItem) WHERE n.active=true RETURN n.candidateInput IS NULL, n.candidateInput=concat('pi2:',n.logicalHash), n.candidateInput=n.logicalHash, count(*)", vec![]).map_err(native)? };
    let (mut current, mut previous, mut pending) = (0, 0, 0);
    for r in prof {
        let n = r[3].as_i64().unwrap_or(0);
        if r[0].as_bool() == Some(true) { pending += n } else if r[1].as_bool() == Some(true) { current += n } else if r[2].as_bool() == Some(true) { previous += n }
    }
    Ok(json!({"active_positions": one("MATCH (n:JItem) WHERE n.active=true RETURN count(*)")?,
        "relations": one("MATCH ()-[e:JEdge]->() RETURN count(e)")?,
        "admitted_sources": one("MATCH (r:JReceipt) RETURN count(r)")?,
        "touch": touch_distribution(db)?,
        "profiles": {"bound_current_input": current, "bound_previous_input_awaiting_backfill": previous, "unassessed_pending_enrichment": pending,
                     "meaning": "coverage, not defects: first derivation is enrich_deterministic; maintain apply only restores profiles an assessed position lost"},
        "original_freshness": {"status": "not_checked", "meaning": "audit reads no originals; verify(ids) checks originals for an explicit bounded set"}}))
}

/// Live health audit (status audit mode and maintain without apply). Performs no writes.
pub fn audit(db: &Db, scope: &J) -> Result<J, Fault> {
    let t = Instant::now();
    let (findings, counts) = run_checks(db)?;
    let cov = coverage(db)?;
    let health = if findings.is_empty() { "healthy" } else { "defects_found" };
    Ok(json!({"health": {"status": health, "checked_at_unix": now_unix(), "elapsed_ms": t.elapsed().as_millis() as u64, "scope": scope,
            "mode": "live audit; no writes; no touches consumed", "checks": counts,
            "by_classification": {"missing": findings.iter().filter(|f| f["classification"] == "missing").count(),
                                  "conflict": findings.iter().filter(|f| f["classification"] == "conflict").count(),
                                  "unsupported": findings.iter().filter(|f| f["classification"] == "unsupported").count()}},
        "findings": findings, "coverage": cov}))
}

/// maintain_ladybug: audit; with apply:true, run set-based repairs of derived access in one native
/// transaction, then re-audit and prove no touch advanced.
pub fn maintain(db: &Db, a: &J) -> Done {
    let scope = a["scope"].clone();
    let apply = a["apply"].as_bool().unwrap_or(false);
    let before = audit(db, &scope)?;
    let mut repairs = vec![];
    let mut verification = json!({"performed": false, "meaning": "audit only; pass apply:true to repair derived access"});
    if apply {
        let touch_before = touch_distribution(db)?;
        let planned: Vec<Check> = checks().into_iter().filter(|c| c.repair.is_some() && before["health"]["checks"][c.name].as_i64().unwrap_or(0) > 0).collect();
        if !planned.is_empty() {
            let conn = db.connection().map_err(native)?;
            conn.query("BEGIN TRANSACTION").map_err(|e| native(e.to_string()))?;
            for c in &planned {
                let (set, meaning) = c.repair.unwrap();
                let params = if c.identity_params { identity_params(db) } else { vec![] };
                let q = format!("{} {set} RETURN count(*)", c.pattern);
                let res = if params.is_empty() { conn.query(&q).map(|r| r.collect::<Vec<_>>()) } else {
                    conn.prepare(&q).and_then(|mut p| conn.execute(&mut p, params).map(|r| r.collect::<Vec<_>>())) };
                match res {
                    Ok(rows) => {
                        let n = rows.first().and_then(|r| r.as_ref().ok()).and_then(|r| r.first()).map(crate::values::to_json).and_then(|v| v.as_i64()).unwrap_or(0);
                        repairs.push(json!({"check": c.name, "applied": n, "operation": set, "meaning": meaning, "method": "native cypher set-based update"}));
                    }
                    Err(e) => { let _ = conn.query("ROLLBACK"); return Err(native(format!("repair {} rolled back: {e}", c.name))) }
                }
            }
            // Same COMMIT classification as db::Tx::commit: only an engine-stated rollback is a
            // known no-effect failure; any other COMMIT error is unknown_outcome (native-ingestion.md:48).
            conn.query("COMMIT").map_err(|e| { let e = e.to_string(); if e.contains("was rolled back") { native(e) } else { crate::ops::write_fault("maintain apply", crate::db::uncertain(&e)) } })?;
            // Fault-injection build only: the repair landed and its acknowledgement is lost.
            crate::ops::injected("commit_ack").map_err(|e| crate::ops::write_fault("maintain apply", crate::db::uncertain(&e)))?;
        }
        // A repair restores access, it does not only remove the broken value: profiles cleared above
        // (or lost earlier) are recomputed for positions already assessed. Pending touch-0 positions
        // are not selected, so Refresh never advances touch.
        // A store created before search profiles has no such column: nothing to recompute there.
        let profiled = db.q("CALL table_info('JItem') RETURN name", vec![]).map_err(native)?.iter().any(|r| r[0] == "candidateInput");
        let lost: Vec<J> = if !profiled { vec![] } else {
            db.q("MATCH (n:JItem) WHERE n.active=true AND n.candidateInput IS NULL AND (n.touch>0 OR n.deterministicAssessment IS NOT NULL) RETURN n.id", vec![])
                .map_err(native)?.into_iter().map(|r| r[0].clone()).collect()
        };
        if !lost.is_empty() {
            let wanted = lost.len() as i64;
            crate::enrich::enrich_deterministic(db, &json!({"ids": &lost}))?;
            let ids = Value::List(LogicalType::String, lost.iter().filter_map(J::as_str).map(s).collect());
            let left = first_i64(&db.q("MATCH (n:JItem) WHERE n.id IN $ids AND n.candidateInput IS NULL RETURN count(n)", vec![("ids", ids)]).map_err(native)?);
            // Reported even when no other repair ran (e.g. resubmitting after a lost reply).
            if wanted > left { repairs.push(json!({"check": "profile_rebuild", "positions": wanted - left, "meaning": "recomputed search profiles an assessed position had lost"})); }
        }
        let after = audit(db, &scope)?;
        let touch_after = touch_distribution(db)?;
        let remaining_repairable = after["findings"].as_array().map_or(0, |f| f.iter().filter(|x| x["repairable"] == true).count());
        verification = json!({"performed": true, "reaudit": after["health"], "remaining_findings": after["findings"],
            "touch_before": touch_before, "touch_after": touch_after, "touch_unchanged": touch_before == touch_after,
            "repaired_checks_clean": remaining_repairable == 0});
    }
    let health = if apply { verification["reaudit"].clone() } else { before["health"].clone() };
    let findings = if apply { verification["remaining_findings"].clone() } else { before["findings"].clone() };
    let mut out = json!({"health": health, "findings": findings, "repairs": repairs, "verification": verification, "coverage": before["coverage"]});
    if let Some(r) = a.get("request_id") { out["request_id"] = r.clone() }
    // An applied run that found nothing to repair changed nothing: no_op, as for scan and
    // enrich re-runs (lifecycle.md:128). Audit-only runs complete with their findings.
    Ok((if apply && repairs.is_empty() { "no_op" } else { "completed" }, out))
}

fn sha(b: &[u8]) -> String { crate::text::sha_hex(b) }

/// verify_ladybug(ids): per-identity integrity, references, version, vector coherence and record
/// round trip from the store (native cypher), plus original digest and span checks for at most
/// MAX_ORIGINALS distinct sources (explicit, bounded scope). valid only when nothing is wrong and
/// nothing was left unchecked.
pub fn verify(db: &Db, a: &J) -> Done {
    let ids: Vec<String> = a["ids"].as_array().map(|x| x.iter().filter_map(|v| v.as_str().map(str::to_string)).collect()).unwrap_or_default();
    if ids.is_empty() || ids.len() > MAX_VERIFY_IDS { return Err(fault("invalid_input", format!("verify takes 1..={MAX_VERIFY_IDS} ids"))) }
    let list = Value::List(LogicalType::String, ids.iter().map(|x| s(x)).collect());
    let mut params = identity_params(db);
    params.push(("ids", list.clone()));
    let unitq = |c: &str| format!("CASE WHEN n.{c} IS NULL THEN NULL ELSE array_inner_product(n.{c},n.{c}) > {UNIT_LO} AND array_inner_product(n.{c},n.{c}) < {UNIT_HI} END");
    let rows = db.q(&format!("UNWIND $ids AS i OPTIONAL MATCH (n:JItem {{id:i}}) RETURN i, n.id IS NOT NULL, n.active, n.sourceKey, n.version, n.kind, n.unitKey, n.touch, n.record, n.startByte, n.endByte, n.spanHash,
        CASE WHEN n.id IS NULL OR {} THEN NULL ELSE n.id = {} END,
        n.candidateInput IS NULL OR n.candidateInput = concat('pi2:',n.logicalHash) OR n.candidateInput = n.logicalHash,
        NOT (n.candidateInput IS NULL AND (n.ngramVec IS NOT NULL OR n.semanticVec IS NOT NULL)),
        NOT (n.semanticVec IS NOT NULL AND n.semanticSpace IS NULL),
        {}, {}, {}", needs_rust_identity("n"), native_identity("n"), unitq("ngramVec"), unitq("semanticVec"), unitq("vec")), params).map_err(native)?;
    let refs = db.q("UNWIND $ids AS i MATCH (n:JItem {id:i}) OPTIONAL MATCH (s:JNative {id:n.nativeId}) OPTIONAL MATCH (r:JReceipt {sourceKey:n.sourceKey})
        RETURN i, s IS NOT NULL, s.version=n.version AND s.sourceKey=n.sourceKey, r IS NOT NULL, r.version=n.version", vec![("ids", list.clone())]).map_err(native)?;
    let edges = db.q("UNWIND $ids AS i MATCH (a:JItem)-[e:JEdge]-(b:JItem) WHERE a.id=i AND (a.active <> b.active OR (e.sourceVersion IS NOT NULL AND e.sourceVersion <> a.version AND e.sourceVersion <> b.version))
        RETURN i, e.edgeKey, a.active <> b.active", vec![("ids", list.clone())]).map_err(native)?;
    let mut findings: Vec<J> = vec![];
    let mut add = |id: &str, check: &str, class: &str, method: &str, expected: &str, observed: J| findings.push(json!({"id": id, "check": check, "classification": class, "method": method, "expected": expected, "observed": observed}));
    // (source key, recorded version, [(id, startByte, endByte, spanHash)])
    type Original = (String, String, Vec<(String, usize, usize, String)>);
    let mut originals: Vec<Original> = vec![];
    for r in &rows {
        let id = r[0].as_str().unwrap_or("");
        if r[1].as_bool() != Some(true) { add(id, "invalid_identity", "missing", "native cypher lookup", "the identity is recorded", json!("unknown_id")); continue }
        if r[2].as_bool() != Some(true) { add(id, "inactive_record", "conflict", "native cypher", "an active position", json!({"active": r[2]})) }
        let ident_ok = match r[12].as_bool() { Some(v) => v, None => crate::text::identity(&db.authority, r[3].as_str().unwrap_or(""), r[4].as_str().unwrap_or(""), r[5].as_str().unwrap_or(""), r[6].as_str().unwrap_or("")) == id };
        if !ident_ok { add(id, "identity_mismatch", "conflict", if r[12].is_null() { "rust sha256 recompute" } else { "native cypher sha256 recompute" }, "id equals the canonical identity of its coordinates", json!("corrupt_record")) }
        if r[13].as_bool() == Some(false) { add(id, "profile_unbound", "conflict", "native cypher", "profile bound to the record's logical digest", json!("binding does not match logicalHash")) }
        if r[14].as_bool() == Some(false) { add(id, "profile_without_binding", "conflict", "native cypher", "vectors carry a binding", json!("vector without candidateInput")) }
        if r[15].as_bool() == Some(false) { add(id, "semantic_space_missing", "conflict", "native cypher", "semantic vector declares its space", json!("semanticSpace null")) }
        for (k, name) in [(16, "ngramVec"), (17, "semanticVec"), (18, "vec")] {
            if r[k].as_bool() == Some(false) { add(id, "vector_not_unit", "conflict", "native cypher array_inner_product", "finite unit vector", json!({"column": name})) }
        }
        if r[7].as_i64().unwrap_or(0) >= 1 && r[8].is_null() { add(id, "touch_record_missing", "missing", "native cypher", "touched position carries recorded values", json!({"touch": r[7]})) }
        if !r[8].is_null() && crate::values::decode(&r[8], None).map(|v| !v.is_object()).unwrap_or(true) { add(id, "record_decode_failed", "conflict", "rust decode", "recorded values decode", json!("corrupt_record")) }
        if let (Some(key), Some(ver)) = (r[3].as_str(), r[4].as_str()) {
            let span = match (r[9].as_u64(), r[10].as_u64(), r[11].as_str()) { (Some(a), Some(b), Some(h)) => Some((id.to_string(), a as usize, b as usize, h.to_string())), _ => None };
            match originals.iter_mut().find(|o| o.0 == key) { Some(o) => o.2.extend(span), None => originals.push((key.into(), ver.into(), span.into_iter().collect())) }
        }
    }
    for r in &refs {
        let id = r[0].as_str().unwrap_or("");
        if r[1].as_bool() != Some(true) { add(id, "native_missing", "missing", "native cypher", "recorded native observation exists", json!(null)) }
        else if r[2].as_bool() != Some(true) { add(id, "native_version_conflict", "conflict", "native cypher", "native observation has the same source and version", json!(null)) }
        if r[3].as_bool() != Some(true) { add(id, "receipt_missing", "missing", "native cypher", "source has an admission receipt", json!(null)) }
        else if r[4].as_bool() != Some(true) { add(id, "receipt_version_conflict", "conflict", "native cypher", "position carries the admitted version", json!(null)) }
    }
    for r in &edges {
        let id = r[0].as_str().unwrap_or("");
        if r[2].as_bool() == Some(true) { add(id, "edge_endpoint_inactive", "missing", "native cypher", "relation endpoints are active", json!({"edge_key": r[1]})) }
        else { add(id, "edge_version_stale", "conflict", "native cypher", "relation evidence version equals an endpoint version", json!({"edge_key": r[1]})) }
    }
    for (id, key) in altered_accepted_edges(db, Some(list))? { add(&id, "accepted_edge_altered", "conflict", "rust sha256 recompute", "an accepted relation hashes to its recorded key", json!({"edge_key": key})) }
    // Originals: explicit and bounded (rule 3). Inaccessible originals are unchecked coverage, not defects.
    let mut limitations: Vec<String> = vec![];
    let (mut checked, mut spans_checked) = (0usize, 0usize);
    for (i, (key, version, spans)) in originals.iter().enumerate() {
        if i >= MAX_ORIGINALS { limitations.push(format!("{} source(s) beyond the {MAX_ORIGINALS}-original bound not checked against originals", originals.len() - MAX_ORIGINALS)); break }
        // Same reader as resolve: remote over hardened HTTPS, local from the admitted root.
        let raw = match crate::resolve::read_original(db, key) { Ok((b, _)) => b, Err(d) => { limitations.push(format!("{key}: original inaccessible ({}); not checked", d["reason"].as_str().unwrap_or("unknown"))); continue } };
        checked += 1;
        if format!("sha256:{}", sha(&raw)) != *version {
            for (id, ..) in spans { add(id, "source_changed", "conflict", "original sha256 vs recorded version", "the original still has the admitted version", json!({"source": key})) }
            if spans.is_empty() { limitations.push(format!("{key}: original changed since admission (source_changed)")) }
            continue;
        }
        // Name and author hash are parser outputs: span hashes cannot show that they changed.
        let ids = Value::List(lbug::LogicalType::String, spans.iter().map(|s| Value::String(s.0.clone())).collect());
        let projected: Vec<_> = db.q("MATCH (n:JItem) WHERE n.id IN $ids RETURN n.id,n.name,n.nameFromSpan,n.authorHash", vec![("ids", ids)]).map_err(native)?
            .into_iter().map(|r| (r[0].as_str().unwrap_or("").to_string(), r[1].as_str().map(str::to_string), r[2].as_bool() == Some(true), r[3].as_str().map(str::to_string))).collect();
        match crate::admit::projection_mismatches(&db.authority, key, &crate::admit::parser_key(db, key).map_err(|e| crate::ops::fault("native_error", e))?, version, &raw, &projected) {
            Ok(Some(bad)) => for id in bad { add(&id, "projection_mismatch", "conflict", "parser output vs recorded name and authorHash", "name and author hash are what the parser derives from the original", json!({"source": key})) },
            Ok(None) | Err(_) => limitations.push(format!("{key}: name and author hash not re-derived (the parser could not read the original)")),
        }
        for (id, a0, b0, h) in spans {
            spans_checked += 1;
            if !(a0 <= b0 && *b0 <= raw.len()) || sha(&raw[*a0..*b0]) != *h { add(id, "span_mismatch", "conflict", "original span sha256 vs recorded spanHash", "recorded span bytes hash to spanHash", json!("corrupt_record")) }
        }
    }
    let complete = limitations.is_empty();
    let valid = findings.is_empty() && complete;
    Ok((if findings.is_empty() && !complete { "partial" } else { "completed" }, json!({"valid": valid, "findings": findings,
        "coverage": {"complete": complete, "limitations": limitations, "ids": ids.len(), "originals_checked": checked, "spans_checked": spans_checked,
                     "meaning": "valid=true only when no defect was found and every requested check ran"}})))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    /// A fresh enriched database from the in-repo originals (crate::testdb); no env, no ~/jitk.
    fn copy_db(tag: &str) -> PathBuf { crate::testdb::fresh(&format!("maint-{tag}"), true) }

    #[test]
    fn audit_writes_nothing() {
        let p = copy_db("clean");
        let before = std::fs::read(&p).unwrap();
        {
            let db = Db::open(&p, false, true).unwrap();
            let a = audit(&db, &json!({"project": db.authority})).unwrap();
            println!("CLEAN AUDIT {}", serde_json::to_string(&a["health"]).unwrap());
            println!("CLEAN COVERAGE {}", serde_json::to_string(&a["coverage"]).unwrap());
            assert_eq!(a["health"]["status"], "healthy", "{}", a["findings"]);
        }
        assert!(std::fs::read(&p).unwrap() == before, "audit changed database bytes");
        let wal = PathBuf::from(format!("{}.wal", p.display()));
        assert!(!wal.exists() || std::fs::metadata(&wal).unwrap().len() == 0, "audit wrote a WAL");
        println!("BYTE-IDENTICAL after audit: {} bytes", before.len());
    }

    #[test]
    fn defects_detected_repaired_and_reaudited() {
        let p = copy_db("defects");
        let db = Db::open(&p, false, false).unwrap();
        // Pick three distinct active touch-1 positions with an ngram profile / edges.
        let ids: Vec<String> = db.q("MATCH (n:JItem)-[:JEdge]->(:JItem) WHERE n.active=true AND n.ngramVec IS NOT NULL RETURN DISTINCT n.id ORDER BY n.id LIMIT 2", vec![]).unwrap().into_iter().map(|r| r[0].as_str().unwrap().to_string()).collect();
        let (edge_src, prof) = (&ids[0], &ids[1]);
        let corrupt = db.q("MATCH (n:JItem) WHERE n.active=true AND n.touch=0 RETURN n.id ORDER BY n.id LIMIT 1", vec![]).unwrap()[0][0].as_str().unwrap().to_string();
        // 1. Dangling relation: an edge to a superseded (inactive) position.
        db.q("MATCH (a:JItem {id:$a}) CREATE (z:JItem {id:'ukc:v1:ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff', sourceKey:a.sourceKey, version:'sha256:00', active:false, kind:'superseded', touch:0}) CREATE (a)-[:JEdge {edgeKey:'injected-dangling', predicate:'references', origin:'injected-test', qualification:'derived', sourceVersion:a.version}]->(z)", vec![("a", s(edge_src))]).unwrap();
        // 2. Corrupted identity: coordinates no longer hash to the stored id.
        db.q("MATCH (n:JItem {id:$i}) SET n.unitKey = concat(coalesce(n.unitKey,''),'#corrupted')", vec![("i", s(&corrupt))]).unwrap();
        // 3. Stale profile binding: profile bound to another digest.
        db.q("MATCH (n:JItem {id:$i}) SET n.candidateInput = 'pi2:0000000000000000000000000000000000000000000000000000000000000000'", vec![("i", s(prof))]).unwrap();
        let a = audit(&db, &json!({"project": db.authority})).unwrap();
        println!("DEFECT AUDIT {}", serde_json::to_string(&a["findings"]).unwrap());
        let find = |name: &str| a["findings"].as_array().unwrap().iter().find(|f| f["check"] == name).cloned().unwrap_or(J::Null);
        assert_eq!(find("edge_endpoint_inactive")["classification"], "missing");
        assert!(find("edge_endpoint_inactive")["evidence"]["sample_ids"].as_array().unwrap().contains(&json!(edge_src)));
        assert_eq!(find("identity_mismatch")["classification"], "conflict");
        assert!(find("identity_mismatch")["evidence"]["sample_ids"].as_array().unwrap().contains(&json!(corrupt)));
        assert_eq!(find("profile_unbound")["classification"], "conflict");
        assert_eq!(find("profile_unbound")["repairable"], true);
        // verify(ids) reports the same defects per identity (originals bounded; network may be unavailable).
        let (_, v) = verify(&db, &json!({"ids": [edge_src, corrupt, prof], "scope": {"project": db.authority}})).unwrap();
        println!("VERIFY {}", serde_json::to_string(&v).unwrap());
        assert_eq!(v["valid"], false);
        let checks: Vec<&str> = v["findings"].as_array().unwrap().iter().map(|f| f["check"].as_str().unwrap()).collect();
        for c in ["edge_endpoint_inactive", "identity_mismatch", "profile_unbound"] { assert!(checks.contains(&c), "verify missed {c}: {checks:?}") }
        // Explicit repair: only the derived-access defect is repairable; touches unchanged.
        let (_, m) = maintain(&db, &json!({"apply": true, "scope": {"project": db.authority}})).unwrap();
        println!("REPAIRS {}", serde_json::to_string(&m["repairs"]).unwrap());
        println!("VERIFICATION {}", serde_json::to_string(&json!({"touch_before": m["verification"]["touch_before"], "touch_after": m["verification"]["touch_after"], "touch_unchanged": m["verification"]["touch_unchanged"], "repaired_checks_clean": m["verification"]["repaired_checks_clean"], "reaudit_checks": m["verification"]["reaudit"]["checks"]})).unwrap());
        assert_eq!(m["verification"]["touch_unchanged"], true);
        assert_eq!(m["verification"]["repaired_checks_clean"], true);
        assert_eq!(m["verification"]["reaudit"]["checks"]["profile_unbound"], 0);
        let remaining: Vec<&str> = m["findings"].as_array().unwrap().iter().map(|f| f["check"].as_str().unwrap()).collect();
        assert!(remaining.contains(&"edge_endpoint_inactive") && remaining.contains(&"identity_mismatch"), "non-repairable defects must remain reported: {remaining:?}");
        let pending = db.q("MATCH (n:JItem {id:$i}) RETURN n.candidateInput IS NULL, n.ngramVec IS NULL, n.touch", vec![("i", s(prof))]).unwrap();
        println!("REPAIRED POSITION candidateInput_null={} ngramVec_null={} touch={}", pending[0][0], pending[0][1], pending[0][2]);
        // After removing the non-repairable injections, the store is healthy again.
        db.q("MATCH (z:JItem {id:'ukc:v1:ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff'}) DETACH DELETE z", vec![]).unwrap();
        db.q("MATCH (n:JItem {id:$i}) SET n.unitKey = substring(n.unitKey, 1, size(n.unitKey) - 10)", vec![("i", s(&corrupt))]).unwrap();
        let fin = audit(&db, &json!({"project": db.authority})).unwrap();
        println!("FINAL AUDIT {}", serde_json::to_string(&fin["health"]).unwrap());
        assert_eq!(fin["health"]["status"], "healthy", "{}", fin["findings"]);
    }

    #[test]
    fn identity_expression_shape() {
        let e = native_identity("n");
        assert!(e.starts_with("concat('ukc:v1:',sha256(") && e.contains("$auth_json") && e.matches("CASE WHEN").count() == 4);
    }
}
