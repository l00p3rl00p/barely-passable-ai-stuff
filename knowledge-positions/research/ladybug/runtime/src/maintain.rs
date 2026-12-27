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
/// `sel`: an extra condition on the position `a`, with its parameter.
fn altered_accepted_edges(db: &Db, sel: Option<(&str, &'static str, Value)>) -> Result<Vec<(String, J)>, Fault> {
    let (sel, params) = match sel { Some((c, name, v)) => (format!(" AND {c}"), vec![(name, v)]), None => (String::new(), vec![]) };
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

/// Adds them: an older store gets them when the next source is written, which needs them.
pub(crate) fn add_columns(db: &Db) -> Result<(), String> {
    for c in absent_columns(db).map_err(|f| f.message)? {
        for q in crate::schema::ddl().iter().filter(|q| q.starts_with(&format!("ALTER TABLE JItem ADD {c} "))) { db.q(q, vec![])?; }
    }
    Ok(())
}

fn source_list(keys: &[String]) -> Value { Value::List(LogicalType::String, keys.iter().map(|k| s(k)).collect()) }

/// The same check over the selected sources only (Focus Scan): its first WHERE also selects the
/// source. A relation belongs to the selection when either endpoint does.
fn scoped(pattern: &str) -> String {
    let sel = if pattern.starts_with("MATCH (a:") { "(a.sourceKey IN $sources OR b.sourceKey IN $sources)" } else { "n.sourceKey IN $sources" };
    pattern.replacen(" WHERE ", &format!(" WHERE {sel} AND "), 1)
}

/// Run every native check; return findings plus per-check counts. No writes.
/// `sources`: only positions of these sources (None = the whole database).
fn run_checks(db: &Db, sources: Option<&[String]>) -> Result<(Vec<J>, Map<String, J>), Fault> {
    let only = |mut p: Vec<(&'static str, Value)>| { if let Some(k) = sources { p.push(("sources", source_list(k))) } p };
    let sel = if sources.is_some() { " AND n.sourceKey IN $sources" } else { "" };
    let mut findings = vec![];
    let mut counts = Map::new();
    let absent = absent_columns(db)?;
    for mut c in checks() {
        if sources.is_some() { c.pattern = scoped(&c.pattern) }
        // A store created before a column existed holds nothing to check there.
        if absent.iter().any(|col| c.pattern.contains(col)) { counts.insert(c.name.into(), json!("unsupported: column absent in this store")); continue }
        let p = || only(if c.identity_params { identity_params(db) } else { vec![] });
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
    let altered = altered_accepted_edges(db, sources.map(|k| ("a.sourceKey IN $sources", "sources", source_list(k))))?;
    counts.insert("accepted_edge_altered".into(), json!(altered.len()));
    if !altered.is_empty() {
        findings.push(json!({"check": "accepted_edge_altered", "classification": "conflict", "method": "rust sha256 recompute from edge, details and finding",
            "expected": "an accepted relation hashes to its recorded key", "observed": {"count": altered.len()},
            "evidence": {"sample_ids": altered.iter().take(SAMPLE as usize).map(|x| &x.0).collect::<Vec<_>>(), "sample_limit": SAMPLE},
            "discrepancy": "an accepted relation or its evidence was altered after acceptance", "repairable": false, "repair": null}));
    }
    let left = uncarried(db, sources, false).map_err(native)?;
    counts.insert("accepted_discovery_not_current".into(), json!(left.len()));
    if !left.is_empty() {
        findings.push(json!({"check": "accepted_discovery_not_current", "classification": "missing", "method": "rust compare of recorded findings on retired and current positions",
            "expected": "an accepted discovery of an unchanged source is held by a current position", "observed": {"count": left.len()},
            "evidence": {"sample_ids": left.iter().take(SAMPLE as usize).map(|r| r[0].clone()).collect::<Vec<_>>(), "sample_limit": SAMPLE},
            "discrepancy": "accepted discoveries that search no longer finds; each is still readable by its id", "repairable": true,
            "repair": "maintain with apply:true, a scan or a Focus Scan carries each to the position that now holds its text"}));
    }
    // Rust-side identity recompute for rows the engine cannot JSON-encode (rule 1 in module docs).
    let rows = db.q(&format!("MATCH (n:JItem) WHERE n.active=true{sel} AND ({}) RETURN n.id,n.sourceKey,n.version,n.kind,n.unitKey", needs_rust_identity("n")), only(identity_params(db))).map_err(native)?;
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
        let rows = db.q(&format!("MATCH (n:JItem) WHERE n.active=true AND n.record IS NOT NULL{sel} RETURN n.id,n.record ORDER BY n.id SKIP $s LIMIT 2000"), only(vec![("s", Value::Int64(skip))])).map_err(native)?;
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
    let earlier = uncarried(db, None, true).map_err(native)?;
    Ok(json!({"discoveries_on_earlier_versions": {"count": earlier.len(), "sample_ids": earlier.iter().take(SAMPLE as usize).map(|r| r[0].clone()).collect::<Vec<_>>(),
            "meaning": "accepted for text its source no longer has, has in more places than one, or that was never recorded; kept as history, readable by id. Submit one again with enrich if it still holds"},
        "active_positions": one("MATCH (n:JItem) WHERE n.active=true RETURN count(*)")?,
        "relations": one("MATCH ()-[e:JEdge]->() RETURN count(e)")?,
        "admitted_sources": one("MATCH (r:JReceipt) RETURN count(r)")?,
        "touch": touch_distribution(db)?,
        "profiles": {"bound_current_input": current, "bound_previous_input_awaiting_backfill": previous, "unassessed_pending_enrichment": pending,
                     "meaning": "coverage, not defects: first derivation is enrich_deterministic; maintain apply only restores profiles an assessed position lost"},
        "original_freshness": {"status": "not_checked", "meaning": "audit reads no originals; verify(ids) checks originals for an explicit bounded set"}}))
}

/// Live health audit (status audit mode and maintain without apply). Performs no writes.
pub fn audit(db: &Db, scope: &J) -> Result<J, Fault> { audit_sources(db, scope, None) }

fn audit_sources(db: &Db, scope: &J, sources: Option<&[String]>) -> Result<J, Fault> {
    let t = Instant::now();
    let (findings, counts) = run_checks(db, sources)?;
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
pub fn maintain(db: &Db, a: &J) -> Done { maintain_sources(db, a, None) }

/// `maintain`, over the selected sources only when `sources` is given (Focus Scan): nothing outside
/// them is read as a defect or written, except relations that pointed at a version they replaced.
pub(crate) fn maintain_sources(db: &Db, a: &J, sources: Option<&[String]>) -> Done {
    let scope = a["scope"].clone();
    let apply = a["apply"].as_bool().unwrap_or(false);
    let before = audit_sources(db, &scope, sources)?;
    let mut repairs = vec![];
    let mut verification = json!({"performed": false, "meaning": "audit only; pass apply:true to repair derived access"});
    if apply {
        let touch_before = touch_distribution(db)?;
        let lifecycle = { let tx = db.begin().map_err(native)?; let r = reconcile_versions(&tx, sources).map_err(native)?;
            if !r.is_empty() { tx.commit().map_err(|e| crate::ops::write_fault("maintain source lifecycle", e))?; } r };
        if !lifecycle.is_empty() { repairs.push(json!({"check":"source_lifecycle","sources":lifecycle})); }
        let carried = carry_all(db, sources).map_err(|e| crate::ops::write_fault("maintain accepted discoveries", e))?;
        if !carried.is_empty() { repairs.push(json!({"check": "accepted_discovery_not_current", "applied": carried.len(), "carried": carried, "meaning": "accepted discoveries put back on the positions that now hold their text"})); }
        // Reuse existing link reconciler; do not duplicate it in maintenance.
        if let Ok(root) = crate::admit::bound_root(db) {
            let keys: Vec<String> = db.q("MATCH (r:JReceipt) RETURN r.sourceKey", vec![]).map_err(native)?.into_iter().filter_map(|r| r[0].as_str().map(str::to_string)).collect();
            let relinked = crate::admit::link_admitted(db, &root, sources.unwrap_or(&keys), sources.is_some()).map_err(|e| crate::ops::write_fault("maintain observed links", e))?;
            if relinked > 0 { repairs.push(json!({"check": "observed_links", "applied": relinked, "meaning": "links the originals state between admitted sources, written or renewed"})); }
        }
        let planned: Vec<Check> = checks().into_iter().filter(|c| c.repair.is_some() && before["health"]["checks"][c.name].as_i64().unwrap_or(0) > 0).collect();
        if !planned.is_empty() {
            let conn = db.connection().map_err(native)?;
            conn.query("BEGIN TRANSACTION").map_err(|e| native(e.to_string()))?;
            for c in &planned {
                let (set, meaning) = c.repair.unwrap();
                let mut params = if c.identity_params { identity_params(db) } else { vec![] };
                let pattern = match sources { Some(k) => { params.push(("sources", source_list(k))); scoped(&c.pattern) } None => c.pattern.clone() };
                let q = format!("{pattern} {set} RETURN count(*)");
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
            let (sel, p) = match sources { Some(k) => (" AND n.sourceKey IN $sources", vec![("sources", source_list(k))]), None => ("", vec![]) };
            db.q(&format!("MATCH (n:JItem) WHERE n.active=true AND n.candidateInput IS NULL AND (n.touch>0 OR n.deterministicAssessment IS NOT NULL){sel} RETURN n.id"), p)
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
        let after = audit_sources(db, &scope, sources)?;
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
    verify_ids(db, &ids)
}

/// `verify` without the public call's bound on ids: Focus Scan passes all positions of one source,
/// so its original is read and parsed once.
pub(crate) fn verify_ids(db: &Db, ids: &[String]) -> Done {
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
    for (id, key) in altered_accepted_edges(db, Some(("a.id IN $ids", "ids", list)))? { add(&id, "accepted_edge_altered", "conflict", "rust sha256 recompute", "an accepted relation hashes to its recorded key", json!({"edge_key": key})) }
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
        // They are recomputed from the stored observation, whose own digest is checked.
        match crate::enrich::author_mismatches(db, key, version, ids)? {
            Ok(bad) => for id in bad { add(&id, "projection_mismatch", "conflict", "stored parser output vs recorded name and hashes", "name and author hash are what the recorded observation gives", json!({"source": key})) },
            Err(code) => for (id, ..) in spans.iter().take(1) { add(id, "native_observation_invalid", "conflict", "stored parser output vs its recorded digest", "the recorded observation is intact", json!({"source": key, "code": code})) },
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

// Lifecycle transfer from the preserved writer. Existing audit checks are reused (SKIPPED:
// identity, inactive endpoint, stale version, profile integrity); they detect but do not rebind.
use crate::db::Tx;
use crate::admit::{dump, encode, value_list, Reader};
use std::collections::{HashMap, HashSet};
fn lifecycle_sha(s: &str) -> String { sha(s.as_bytes()) }
struct LifecycleItem { id:String, kind:String, unit:String, span:Option<(usize,usize)>, span_hash:Option<String>, name:Option<String>, name_ref:bool }
/// What a position must share across two versions of its source to be the same logical unit: exact
/// bytes, kind, name form and the same chain of enclosing units (the whole-source root excluded).
/// Kind, span hash, name, name flag, and for a Markdown event its place among events of the same
/// span (which separates a block's Start from its End without depending on byte positions).
type Unit5 = (String, String, Option<String>, bool, usize);

/// (child id -> enclosing block id, id -> place among events of the same span).
type Blocks = (HashMap<String, String>, HashMap<String, usize>);

/// Markdown events carry no native parent: their enclosing blocks are the strictly larger event
/// spans around them (a Start event spans its whole block). Takes (start, end, sequence, id) and
/// returns child -> parent and id -> place among equal spans.
fn blocks(mut spans: Vec<(u64, u64, u64, String)>) -> Blocks {
    spans.sort_by(|a, b| a.0.cmp(&b.0).then(b.1.cmp(&a.1)).then(a.2.cmp(&b.2)));
    let mut open: Vec<(u64, u64, String)> = vec![];
    let (mut parents, mut ranks) = Blocks::default();
    let mut last = (u64::MAX, u64::MAX, 0usize);
    for (a, b, _, id) in spans {
        while open.last().is_some_and(|(x, y, _)| !(*x <= a && b <= *y)) { open.pop(); }
        last = if (last.0, last.1) == (a, b) { (a, b, last.2 + 1) } else { (a, b, 0) };
        ranks.insert(id.clone(), last.2);
        if let Some((_, _, parent)) = open.iter().rev().find(|(x, y, _)| (*x, *y) != (a, b)) { parents.insert(id.clone(), parent.clone()); }
        if last.2 == 0 { open.push((a, b, id)); }
    }
    (parents, ranks)
}

fn sequence(unit_key: &str) -> u64 { unit_key.split('/').next().and_then(|x| x.parse().ok()).unwrap_or(0) }

fn identities(units: &HashMap<String, Unit5>, parent: &HashMap<String, String>, root: &str) -> HashMap<String, Vec<String>> {
    let mut out: HashMap<String, Vec<String>> = HashMap::new();
    // The source position is the whole file: a changed version never has an exact counterpart of it.
    for id in units.keys().filter(|x| x.as_str() != root) {
        let (mut chain, mut at) = (vec![], Some(id));
        // Nor is a parser's document node directly under the root: any edit changes its bytes. A
        // Markdown event directly under the root is a real block (a top-level list) and stays.
        while let Some(x) = at.filter(|x| x.as_str() != root && (*x == id || units.get(*x).is_some_and(|u| u.0 == "markdown_event") || parent.get(*x).map(String::as_str) != Some(root))) {
            let Some(u) = units.get(x) else { break };
            // The unit itself keeps its name; an enclosing unit is identified by kind and bytes.
            chain.push(if x == id { serde_json::to_string(u).expect("json") } else { format!("{}:{}", u.0, u.1) });
            at = parent.get(x);
        }
        out.entry(chain.join("/")).or_default().push(id.clone());
    }
    out
}

/// lifecycle.md:130: accepted findings follow their position to the new version only where the unit
/// is independently verified (one exact counterpart on each side, and every cited position current or
/// rebound the same way). Everything else stays on the retained history and is reported unresolved.
fn rebind_findings(tx: &Tx, key: &str, items: &[LifecycleItem], edges: &[J], superseded: Vec<J>) -> Result<(Vec<J>, Vec<J>), String> {
    // Positions of other sources whose findings cite a position of this source that is now inactive.
    let citing = tx.q("MATCH (a:JItem)-[e:JEdge]->(b:JItem) WHERE e.origin='accepted-discovery' AND a.active=true AND b.active=false AND b.sourceKey=$k AND a.sourceKey<>$k RETURN DISTINCT a.id, b.version", vec![("k", s(key))])?;
    if superseded.is_empty() && citing.is_empty() { return Ok((superseded, vec![])) }
    let (new_blocks, new_ranks) = blocks(items.iter().filter(|i| i.kind == "markdown_event")
        .filter_map(|i| i.span.filter(|(a, b)| b > a).map(|(a, b)| (a as u64, b as u64, sequence(&i.unit), i.id.clone()))).collect());
    let new_units: HashMap<String, Unit5> = items.iter().filter(|i| i.span.is_some_and(|(a, b)| b > a))
        .filter_map(|i| Some((i.id.clone(), (i.kind.clone(), i.span_hash.clone()?, i.name.clone(), i.name_ref, new_ranks.get(&i.id).copied().unwrap_or(0))))).collect();
    let parent_of = |e: &J| (e["target"].as_str().unwrap_or("").to_string(), e["subject"].as_str().unwrap_or("").to_string());
    let mut new_parent: HashMap<String, String> = edges.iter().map(parent_of).collect();
    new_parent.extend(new_blocks);
    let root = |items: &[LifecycleItem]| items.iter().find(|i| i.kind == "source" && i.unit == "source").map(|i| i.id.clone()).unwrap_or_default();
    let new_ids = identities(&new_units, &new_parent, &root(items));

    // Where each position of every superseded version now lives, if exactly one counterpart exists.
    let mut moved: HashMap<String, String> = HashMap::new();
    let mut versions: Vec<&str> = superseded.iter().filter_map(|x| x["superseded_version"].as_str()).chain(citing.iter().filter_map(|r| r[1].as_str())).collect();
    versions.sort();
    versions.dedup();
    for old_version in versions {
        let p = || vec![("k", s(key)), ("v", s(old_version))];
        let rows = tx.q("MATCH (n:JItem) WHERE n.sourceKey=$k AND n.version=$v RETURN n.id,n.kind,n.spanHash,n.name,n.nameFromSpan,n.startByte,n.endByte,n.unitKey", p())?;
        let old_root = rows.iter().find(|r| r[1] == "source" && r[7] == "source").and_then(|r| r[0].as_str()).unwrap_or("").to_string();
        let (old_blocks, old_ranks) = blocks(rows.iter().filter(|r| r[1] == "markdown_event" && r[6].as_u64() > r[5].as_u64())
            .filter_map(|r| Some((r[5].as_u64()?, r[6].as_u64()?, sequence(r[7].as_str()?), r[0].as_str()?.to_string()))).collect());
        let old_units: HashMap<String, Unit5> = rows.iter().filter(|r| r[6].as_u64() > r[5].as_u64())
            .filter_map(|r| Some((r[0].as_str()?.to_string(), (r[1].as_str()?.to_string(), r[2].as_str()?.to_string(), r[3].as_str().map(str::to_string), r[4].as_bool() == Some(true), old_ranks.get(r[0].as_str()?).copied().unwrap_or(0))))).collect();
        let mut old_parent: HashMap<String, String> = tx.q("MATCH (a:JItem)-[e:JEdge]->(b:JItem) WHERE b.sourceKey=$k AND b.version=$v AND e.origin='native-parser' AND e.predicate='contains' RETURN b.id,a.id", p())?
            .into_iter().filter_map(|r| Some((r[0].as_str()?.to_string(), r[1].as_str()?.to_string()))).collect();
        old_parent.extend(old_blocks);
        for (identity_key, old) in identities(&old_units, &old_parent, &old_root) {
            if let (1, Some([new])) = (old.len(), new_ids.get(&identity_key).map(Vec::as_slice)) { moved.insert(old[0].clone(), new.clone()); }
        }
    }

    let (mut kept, mut rebound) = (vec![], vec![]);
    for note in superseded {
        let old_id = note["id"].as_str().unwrap_or("").to_string();
        let Some(new_id) = moved.get(&old_id) else { kept.push(note); continue };
        match rebind_one(tx, &old_id, new_id, &moved, None)? {
            Some(n) => rebound.push(n),
            None => kept.push(note),
        }
    }
    let holders: std::collections::BTreeSet<&str> = citing.iter().filter_map(|r| r[0].as_str()).collect();
    for holder in holders {
        rebound.extend(rebind_one(tx, holder, holder, &moved, None)?);
    }
    Ok((kept, rebound))
}

/// Records the hashes a finding is bound to. The bundle leaves them to touch 1, which computes the same
/// (`enrich::derive`): a position's kind, name and text, and for the whole source its parser.
pub(crate) fn seal(tx: &Tx, id: &str) -> Result<(), String> {
    let rows = tx.q("MATCH (n:JItem {id:$id}),(o:JNative) WHERE o.id=n.nativeId RETURN n.kind,n.unitKey,n.name,n.lexical,n.startByte,n.endByte,n.startChar,n.record,o.sourceText,o.payload", vec![("id", s(id))])?;
    let r = rows.first().ok_or("corrupt_record: position without an observation")?;
    let cut = r[8].as_str().filter(|_| !r[6].is_null()).and_then(|t| t.get(r[4].as_u64()? as usize..r[5].as_u64()? as usize));
    let native = if r[1] == "source" { json!({"parser": crate::values::decode(&r[9], None)?["parser"]}) } else { J::Null };
    let author = lifecycle_sha(&dump(&json!({"kind": r[0], "values": {"name": r[2], "lexical": cut.map_or(r[3].clone(), |t| json!(t))}, "native": native})));
    let machine = crate::enrich::recorded_machine_hash(&r[7]);
    let logical = lifecycle_sha(&dump(&json!([author, machine])));
    tx.q("MATCH (n:JItem {id:$id}) SET n.authorHash=$a, n.machineHash=$m, n.logicalHash=$l", vec![("id", s(id)), ("a", s(&author)), ("m", s(&machine)), ("l", s(&logical))])?;
    Ok(())
}

/// Moves the findings of `old_id` onto `new_id`, rewriting cited ids through `moved`. With
/// `old_id == new_id` the position itself did not move: only findings citing a moved position are
/// rewritten, and their superseded accepted edges are replaced (the old ids stay in binding_history).
///
/// `carry`: the source did not change, only its reading did. The findings join those the new position has
/// (without `carry.0`, held already), `carry.1` records where they were accepted, and cited positions are
/// looked up the same way; one of a source that did change stays cited as it was.
fn rebind_one(tx: &Tx, old_id: &str, new_id: &str, moved: &HashMap<String, String>, carry: Option<(&HashSet<String>, &J)>) -> Result<Option<J>, String> {
    let in_place = old_id == new_id;
    if tx.q("MATCH (n:JItem {id:$id}) RETURN n.authorHash IS NULL", vec![("id", s(new_id))])?.first().is_some_and(|r| r[0] == true) { seal(tx, new_id)? }
    let old = tx.q("MATCH (n:JItem {id:$id}) RETURN n.record,n.touch,n.version", vec![("id", s(old_id))])?;
    let new = tx.q("MATCH (n:JItem {id:$id}) WHERE n.active=true RETURN n.record,n.authorHash,n.version,n.touch", vec![("id", s(new_id))])?;
    let (Some(old), Some(new)) = (old.first(), new.first()) else { return Ok(None) };
    if old[0].is_null() { return Ok(None) }
    let record = crate::values::decode(&old[0], None).map_err(str::to_string)?;
    let target_record = if new[0].is_null() { None } else { Some(crate::values::decode(&new[0], None).map_err(str::to_string)?) };
    // A returning version already carries its findings: never record a contribution twice.
    let own = target_record.as_ref().filter(|_| !in_place).and_then(|r| r["findings"].as_array().cloned()).unwrap_or_default();
    if carry.is_none() && !own.is_empty() { return Ok(None) }
    let version = new[2].as_str().unwrap_or("");
    let mut findings = record["findings"].as_array().cloned().unwrap_or_default();
    if let Some((held, _)) = carry { findings.retain(|f| in_place || !is_held(held, f)) }
    if findings.is_empty() { return Ok(None) }

    let (mut accepted, mut replaced, mut rewritten) = (vec![], std::collections::BTreeSet::new(), 0usize);
    let mut held_back = HashSet::new();
    'each: for (at, f) in findings.iter_mut().enumerate() {
        let refs = f["evidence_refs"].as_array().cloned().unwrap_or_else(|| vec![json!({"id": f["evidence_id"], "qualification": f["qualification"], "quote": f["evidence_quote"]})]);
        let cited_moved: Vec<String> = refs.iter().filter_map(|r| r["id"].as_str()).filter(|id| moved.contains_key(*id)).map(str::to_string).collect();
        if in_place && cited_moved.is_empty() { continue }
        replaced.insert(f["operation_id"].to_string());
        rewritten += 1;
        // Every cited position must be current: moved with its source, or untouched in another. Carried within one
        // unchanged source it always is; when that source changed, evidence that cannot be placed holds back the
        // finding that rests on it, and no other.
        let mut bound = HashMap::new();
        for r in &refs {
            let cited = r["id"].as_str().unwrap_or("");
            let found = if carry.is_some() && !moved.contains_key(cited) { counterpart(tx, cited)?.map(|(to, _)| to) } else { None };
            let now = moved.get(cited).or(found.as_ref()).map(String::as_str).unwrap_or(cited);
            let row = tx.q("MATCH (n:JItem {id:$id}) RETURN n.version,n.active", vec![("id", s(now))])?;
            let stays = carry.is_some() && (in_place || old[2] == new[2] || row.first().is_some_and(|r| r[0] != old[2]));
            let Some(v) = row.first().filter(|r| r[1] == true || stays).and_then(|r| r[0].as_str()) else {
                if carry.is_none() { return Ok(None) }
                held_back.insert(at);
                rewritten -= 1;
                continue 'each;
            };
            bound.insert(cited.to_string(), (now.to_string(), v.to_string()));
        }
        let new_refs: Vec<J> = refs.iter().map(|r| { let mut r = r.clone(); r["id"] = json!(bound[r["id"].as_str().unwrap_or("")].0); r }).collect();
        let mut relations = f["structured_delta"]["relationships"].as_array().cloned().unwrap_or_default();
        for r in &mut relations {
            let Some((target, _)) = r["target"].as_str().and_then(|x| bound.get(x)) else { return Ok(None) };
            r["target"] = json!(target);
            r["subject"] = json!(new_id);
        }
        let mut history = json!({"id": old_id, "version": old[2], "evidence": refs.iter().map(|r| r["id"].clone()).collect::<Vec<_>>()});
        if let Some((_, place)) = carry.filter(|_| !in_place) { history["accepted_at"] = place.clone() }
        f["evidence_id"] = new_refs[0]["id"].clone();
        if f.get("evidence_refs").is_some() { f["evidence_refs"] = json!(new_refs) }
        if !relations.is_empty() { f["structured_delta"]["relationships"] = json!(relations) }
        let mut past = f["binding_history"].as_array().cloned().unwrap_or_default();
        past.push(history);
        f["binding_history"] = json!(past);
        let op = f["operation_id"].clone();
        let versions: HashMap<&str, &str> = bound.values().map(|(id, v)| (id.as_str(), v.as_str())).collect();
        accepted.extend(new_refs.iter().map(|r| json!({"subject": new_id, "target": r["id"], "predicate": "derived_from", "origin": "accepted-discovery",
            "qualification": r["qualification"], "evidence": {"source_version": version, "reference_version": versions[r["id"].as_str().unwrap_or("")], "operation_id": op}})));
        accepted.extend(relations.iter().map(|r| json!({"subject": new_id, "target": r["target"], "predicate": r["predicate"], "origin": "accepted-discovery",
            "qualification": r["qualification"], "evidence": {"source_version": version, "reference_version": versions[r["target"].as_str().unwrap_or("")], "operation_id": op, "references": new_refs}})));
    }
    if rewritten == 0 { return Ok(None) }
    let mut at = 0;
    findings.retain(|_| { at += 1; !held_back.contains(&(at - 1)) });
    let mut keys: Vec<J> = target_record.as_ref().and_then(|r| r["relation_keys"].as_array().cloned()).unwrap_or_default();
    if in_place {
        // Every edge of a rewritten finding is replaced, including those to evidence that did not
        // move; edges of the position's other findings are left alone.
        let mut gone = vec![];
        for row in tx.q("MATCH (a:JItem {id:$id})-[e:JEdge]->(:JItem) WHERE e.origin='accepted-discovery' RETURN e.edgeKey,e.data", vec![("id", s(new_id))])? {
            let data = crate::values::decode(&row[1], None).map_err(str::to_string)?;
            if replaced.contains(&data["evidence"]["operation_id"].to_string()) { gone.push(row[0].clone()); }
        }
        let old = Value::List(LogicalType::String, gone.iter().filter_map(J::as_str).map(s).collect());
        tx.q("MATCH (a:JItem {id:$id})-[e:JEdge]->(:JItem) WHERE e.edgeKey IN $k DELETE e", vec![("id", s(new_id)), ("k", old)])?;
        keys.retain(|k| !gone.contains(k));
    }
    for k in accepted.iter().map(|e| json!(lifecycle_sha(&dump(e)))) { if !keys.contains(&k) { keys.push(k) } }
    let proximity = target_record.as_ref().filter(|_| in_place).map_or_else(|| json!({"status": "unknown"}), |r| r["proximity"].clone());
    let record = json!({"proximity": proximity, "findings": own.into_iter().chain(findings).collect::<Vec<_>>(), "relation_keys": keys});
    let machine = crate::tools::machine_hash(&record["findings"]);
    let logical = lifecycle_sha(&dump(&json!([new[1], machine])));
    tx.q("MATCH (n:JItem {id:$id}) SET n.record=$r, n.machineHash=$m, n.logicalHash=$l, n.touch=$t",
        vec![("id", s(new_id)), ("r", value_list(encode(&record))), ("m", s(&machine)), ("l", s(&logical)), ("t", Value::Int32(old[1].as_i64().unwrap_or(2).max(new[3].as_i64().unwrap_or(0)) as i32))])?;
    // Only cited ids changed, not the content a proximity profile was derived from: keep it bound.
    // Stores created before the profile columns existed have nothing to keep bound.
    if tx.q("CALL table_info('JItem') RETURN name", vec![])?.iter().any(|r| r[0] == "candidateInput") {
        // Findings that joined an assessed position are new content: Touch 1 makes its profile again.
        let set = if carry.is_some() && !in_place { CLEAR_PROFILE.0 } else { "SET n.candidateInput=concat('pi2:', n.logicalHash)" };
        tx.q(&format!("MATCH (n:JItem {{id:$id}}) WHERE n.candidateInput STARTS WITH 'pi2:' {set}"), vec![("id", s(new_id))])?;
    }
    crate::tools::write_accepted(tx, &accepted)?;
    Ok(Some(json!({"from": old_id, "to": new_id, "findings": rewritten})))
}

/// What makes a finding the same contribution: its operation, or its words about the same quotes.
fn contribution(f: &J) -> [String; 2] {
    let quotes: Vec<&J> = f["evidence_refs"].as_array().map_or_else(|| vec![&f["evidence_quote"]], |r| r.iter().map(|x| &x["quote"]).collect());
    [f["operation_id"].to_string(), json!([f["explanation"], quotes]).to_string()]
}
fn is_held(held: &HashSet<String>, f: &J) -> bool { contribution(f).iter().any(|k| held.contains(k)) }

/// What the current positions of a source hold, for `is_held`.
fn held_findings(tx: &impl Reader, key: &str) -> Result<HashSet<String>, String> {
    let mut held = HashSet::new();
    for r in tx.rq("MATCH (n:JItem) WHERE n.sourceKey=$k AND n.active=true AND n.touch>=2 AND n.record IS NOT NULL RETURN n.record", vec![("k", s(key))])? {
        let record = crate::values::decode(&r[0], None).map_err(str::to_string)?;
        held.extend(record["findings"].as_array().into_iter().flatten().flat_map(contribution));
    }
    Ok(held)
}

/// Where a position now is that another reading of the same bytes retired, and how the two compare.
/// One answer for one database: the position of the same span, else the smallest that contains it; without
/// a span, the only one with this text, else the only one containing it; else the source itself.
/// A source that has other bytes now as well: the same choice, from where `unchanged_text` finds the position's
/// own text. `None`: the position is current, or that text cannot be placed.
fn counterpart(tx: &Tx, id: &str) -> Result<Option<(String, J)>, String> {
    let rows = tx.q("MATCH (o:JItem {id:$id}),(r:JReceipt) WHERE r.sourceKey=o.sourceKey AND o.active=false
        RETURN o.sourceKey,r.version,o.kind,o.unitKey,o.startByte,o.endByte,o.lexical,o.name,o.locationUnit,o.version,o.spanHash", vec![("id", s(id))])?;
    let Some(o) = rows.first() else { return Ok(None) };
    let span = o[4].as_i64().zip(o[5].as_i64()).filter(|(a, b)| a < b);
    let changed = o[1] != o[9];
    if changed && o[2] == "source" { return Ok(None) } // the whole source is other text now
    let texts = if changed { let Some(x) = other_reading(tx, o)? else { return Ok(None) }; Some(x) } else { None };
    // `group` is a stretch of text for vectors; the position proper is the document's own node.
    let new = tx.q("MATCH (n:JItem) WHERE n.sourceKey=$k AND n.version=$v AND n.active=true AND n.kind<>'group' RETURN n.id,n.kind,n.unitKey,n.startByte,n.endByte,n.lexical",
        vec![("k", s(o[0].as_str().unwrap_or(""))), ("v", s(o[1].as_str().unwrap_or("")))])?;
    let Some(source) = new.iter().find(|n| n[1] == "source") else { return Ok(None) };
    let units = || new.iter().filter(|n| n[1] != "source");
    let own = texts.as_ref().and_then(|t| t.0.as_ref()).zip(span).and_then(|(t, (a, b))| t.get(a as usize..b as usize)).filter(|t| t.len() <= 400);
    let mut place = json!({"kind": o[2], "unit": o[3], "span": span.map(|(a, b)| json!([a, b])), "span_unit": o[8], "text": o[6].as_str().or(own), "name": o[7]});
    let mut to = |n: &Vec<J>, same: bool| {
        place["now"] = json!(if same { "the same text" } else if n[1] == "source" { "the whole source: wider than what the finding was accepted for" }
            else { "a wider passage that contains what the finding was accepted for" });
        Ok(Some((n[0].as_str().unwrap_or("").to_string(), place.clone())))
    };
    let found = match &texts {
        // Spans count in the text only where it is the source's own bytes.
        Some((Some(old), Some(new))) if source[4] == json!(new.len()) && span.is_none_or(|(a, b)| old.get(a as usize..b as usize).is_some_and(|t| o[10] == lifecycle_sha(t))) => {
            let x = unchanged_text(old, new, span, o[6].as_str());
            if x.is_none() && span.is_some() { return Ok(None) }
            x.map(|x| (x, new))
        }
        _ => None,
    };
    if let Some((a, b)) = if changed { found.as_ref().map(|f| (f.0.now.0 as i64, f.0.now.1 as i64)) } else { span } {
        // Of equal spans, the same kind, then the innermost: document nodes are numbered from the outside in.
        let order = |n: &&Vec<J>| (n[4].as_i64().unwrap_or(0) - n[3].as_i64().unwrap_or(0), n[1] != o[2],
            std::cmp::Reverse(n[2].as_str().unwrap_or("").split('/').map(|x| x.parse::<u64>().unwrap_or(0)).collect::<Vec<_>>()));
        let around = units().filter(|n| n[3].as_i64().is_some_and(|x| x <= a) && n[4].as_i64().is_some_and(|x| x >= b)).min_by_key(order);
        // The parser gives some positions no span, only their text: the one with exactly this text comes before a wider one.
        if !around.is_some_and(|n| n[3] == a && n[4] == b) {
            if let Some(text) = found.as_ref().and_then(|(_, new)| new.get(a as usize..b as usize)).or(o[6].as_str()).map(str::trim).filter(|t| !t.is_empty()) {
                let mut same = units().filter(|n| n[3].is_null() && n[5].as_str().is_some_and(|t| t.trim() == text));
                if let (Some(n), None) = (same.next(), same.next()) { return to(n, true) }
            }
        }
        let Some(n) = around else { return if found.is_some_and(|(x, new)| !x.stands(new, 0, new.len())) { Ok(None) } else { to(source, o[2] == "source") } };
        let (from, till) = (n[3].as_i64().unwrap_or(0), n[4].as_i64().unwrap_or(0));
        if found.is_some_and(|(x, new)| !x.stands(new, from as usize, till as usize)) { return Ok(None) }
        return to(n, (from, till) == (a, b));
    }
    if changed {
        // Not in such a text as recorded (a PDF, or words with formatting between them): the position's recorded text, one time before and one time now.
        let Some(text) = o[6].as_str().map(str::trim).filter(|t| !t.is_empty()) else { return Ok(None) };
        let before = tx.q("MATCH (n:JItem) WHERE n.sourceKey=$k AND n.version=$v RETURN n.lexical", vec![("k", s(o[0].as_str().unwrap_or(""))), ("v", s(o[9].as_str().unwrap_or("")))])?;
        if before.iter().filter(|n| n[0].as_str().is_some_and(|t| t.trim() == text)).count() != 1 { return Ok(None) }
        let mut same = units().filter(|n| n[5].as_str().is_some_and(|t| t.trim() == text));
        return match (same.next(), same.next()) { (Some(n), None) => to(n, true), _ => Ok(None) };
    }
    if let Some(text) = o[6].as_str().map(str::trim).filter(|t| !t.is_empty()) {
        let only = |ok: &dyn Fn(&str) -> bool| { let mut x = units().filter(|n| n[5].as_str().is_some_and(ok)); x.next().filter(|_| x.next().is_none()) };
        if let Some(n) = only(&|t| t.trim() == text) { return to(n, true) }
        if let Some(n) = only(&|t| t.contains(text)) { return to(n, false) }
    }
    to(source, false)
}

/// The source's text as the position's version had it and as it is now, where the parser recorded one. `None`:
/// the same parser read both under the same settings, so `rebind_findings` has already judged its positions.
fn other_reading(tx: &Tx, o: &[J]) -> Result<Option<(Option<String>, Option<String>)>, String> {
    let read = |v: &J| -> Result<Option<(J, Option<String>)>, String> {
        let rows = tx.q("MATCH (n:JNative) WHERE n.sourceKey=$k AND n.version=$v RETURN n.payload,n.sourceText", vec![("k", s(o[0].as_str().unwrap_or(""))), ("v", s(v.as_str().unwrap_or("")))])?;
        let Some(r) = rows.first() else { return Ok(None) };
        Ok(Some((crate::values::decode(&r[0], None)?["extractor"].clone(), r[1].as_str().map(str::to_string))))
    };
    Ok(match (read(&o[9])?, read(&o[1])?) { (Some(old), Some(new)) if old.0 != new.0 => Some((old.1, new.1)), _ => None })
}

/// Where an earlier version's text stands now, and what stood directly before and after it then.
struct Place { now: (usize, usize), sides: [(char, bool); 2] }

/// The character next to a text and, for a line end, whether an empty line follows: text that goes on is not
/// the same text, although its beginning is ("5" and "50", or a paragraph with a line added).
fn sides(text: &str, a: usize, b: usize) -> [(char, bool); 2] {
    fn side(mut c: impl Iterator<Item = char>) -> (char, bool) { let x = c.next().unwrap_or('\n'); (x, x == '\n' && c.next().unwrap_or('\n') == '\n') }
    [side(text[..a].chars().rev().filter(|c| *c != '\r')), side(text[b..].chars().filter(|c| *c != '\r'))]
}

impl Place {
    /// The passage `from..till` holds the text as it stood: where the passage goes on, so did it before.
    fn stands(&self, new: &str, from: usize, till: usize) -> bool {
        let now = sides(new, self.now.0, self.now.1);
        (from == self.now.0 || now[0] == self.sides[0]) && (till == self.now.1 || now[1] == self.sides[1])
    }
}

/// The place of an earlier version's text in the current one: known when it lies before or after everything that
/// changed, or when the text occurs once in both. Otherwise `None`: gone, or more than one place it could be.
fn unchanged_text(old: &str, new: &str, span: Option<(i64, i64)>, lexical: Option<&str>) -> Option<Place> {
    let once = |all: &str, text: &str| { let mut x = all.match_indices(text); x.next().filter(|_| x.next().is_none()).map(|x| x.0) };
    let (a, b) = match span {
        Some((a, b)) => (a as usize, b as usize),
        None => { let text = lexical?.trim(); let a = once(old, text).filter(|_| !text.is_empty())?; (a, a + text.len()) }
    };
    let text = old.get(a..b).filter(|t| !t.trim().is_empty())?;
    let least = old.len().min(new.len());
    let head = old.bytes().zip(new.bytes()).take_while(|(x, y)| x == y).count();
    let tail = old.bytes().rev().zip(new.bytes().rev()).take(least - head).take_while(|(x, y)| x == y).count();
    let at = if b <= head { a } else if old.len() - a <= tail { new.len() - (old.len() - a) } else { once(old, text)?; once(new, text)? };
    Some(Place { now: (at, at + text.len()), sides: sides(old, a, b) })
}

/// Accepted discoveries of unchanged sources that no current position holds: another parser or other
/// settings divided the source differently. With `changed`, those of sources that have other bytes now, whose
/// text no current position repeats exactly once. (id, source key)
pub(crate) fn uncarried(tx: &impl Reader, only: Option<&[String]>, changed: bool) -> Result<Vec<Vec<J>>, String> {
    let (sel, p) = match only { Some(k) => (" AND n.sourceKey IN $sources", vec![("sources", source_list(k))]), None => ("", vec![]) };
    let mut held: HashMap<String, HashSet<String>> = HashMap::new();
    let mut left = vec![];
    let version = if changed { "<>" } else { "=" };
    for r in tx.rq(&format!("MATCH (n:JItem),(r:JReceipt) WHERE n.sourceKey=r.sourceKey AND n.version{version}r.version AND n.active=false AND n.touch>=2
        AND n.record IS NOT NULL{sel} RETURN n.id,n.sourceKey,n.record ORDER BY n.id"), p)? {
        let key = r[1].as_str().unwrap_or("").to_string();
        if !held.contains_key(&key) { held.insert(key.clone(), held_findings(tx, &key)?); }
        let record = crate::values::decode(&r[2], None).map_err(str::to_string)?;
        if record["findings"].as_array().into_iter().flatten().any(|f| !is_held(&held[&key], f)) { left.push(r[..2].to_vec()) }
    }
    Ok(left)
}

/// Current findings that cite a retired position of an unchanged source; with `changed`, of one that has other bytes now. (holder, cited)
fn citing_retired(tx: &impl Reader, only: Option<&[String]>, changed: bool) -> Result<Vec<Vec<J>>, String> {
    let (sel, p) = match only { Some(k) => (" AND b.sourceKey IN $sources", vec![("sources", source_list(k))]), None => ("", vec![]) };
    let version = if changed { "<>" } else { "=" };
    tx.rq(&format!("MATCH (a:JItem)-[e:JEdge]->(b:JItem),(r:JReceipt) WHERE e.origin='accepted-discovery' AND a.active=true AND b.active=false
        AND r.sourceKey=b.sourceKey AND r.version{version}b.version{sel} RETURN DISTINCT a.id,b.id"), p)
}

/// Keeps accepted discoveries findable when a source did not change and its reading did (lifecycle.md: a
/// projection is disposable, an accepted discovery is not). Each joins its `counterpart`; findings that cite
/// a retired position cite its counterpart. Repeating it writes nothing. With `changed`, for a source whose bytes
/// and reading both changed: what cannot be placed stays where it was accepted, and maintenance names it.
pub(crate) fn carry(tx: &Tx, only: Option<&[String]>, changed: bool) -> Result<Vec<J>, String> {
    let mut done = vec![];
    for r in uncarried(tx, only, changed)? {
        let (id, key) = (r[0].as_str().unwrap_or(""), r[1].as_str().unwrap_or(""));
        let Some((to, place)) = counterpart(tx, id)? else { continue };
        let moved = HashMap::from([(id.to_string(), to.clone())]);
        let Some(mut row) = rebind_one(tx, id, &to, &moved, Some((&held_findings(tx, key)?, &place)))? else { continue };
        // The finding's relations go on from its new position; its first ones stay named in its history.
        tx.q("MATCH (a:JItem {id:$id})-[e:JEdge]->(b:JItem) WHERE e.origin='accepted-discovery' AND b.active=true DELETE e", vec![("id", s(id))])?;
        row["now"] = place["now"].clone();
        done.push(row);
    }
    let citing = citing_retired(tx, only, changed)?;
    let mut holders: std::collections::BTreeMap<&str, HashMap<String, String>> = Default::default();
    for r in &citing {
        let (Some(a), Some(b)) = (r[0].as_str(), r[1].as_str()) else { continue };
        if let Some((to, _)) = counterpart(tx, b)? { holders.entry(a).or_default().insert(b.into(), to); }
    }
    for (id, moved) in holders { done.extend(rebind_one(tx, id, id, &moved, Some((&HashSet::new(), &J::Null)))?) }
    Ok(done)
}

/// `carry` in its own transaction, opened only when there is something to do.
pub(crate) fn carry_all(db: &Db, only: Option<&[String]>) -> Result<Vec<J>, String> {
    if uncarried(db, only, false)?.is_empty() && citing_retired(db, only, false)?.is_empty() { return Ok(vec![]) }
    let tx = db.begin()?;
    let done = carry(&tx, only, false)?;
    if !done.is_empty() { tx.commit()? }
    Ok(done)
}

/// Retire positions of versions a source no longer has, and move their findings where the unit is
/// verifiably the same. Retain old endpoints for lifecycle triage. Runs in the caller's transaction:
/// admission calls it with its own source, so an acknowledged version is the only current one
/// (lifecycle.md, "New source version successfully admitted"); maintenance covers the rest.
pub(crate) fn reconcile_versions(tx:&Tx, only:Option<&[String]>) -> Result<Vec<J>,String> {
    let (sel,p)=match only { Some(k)=>(" AND r.sourceKey IN $sources",vec![("sources",source_list(k))]), None=>("",vec![]) };
    let sources=tx.q(&format!("MATCH (n:JItem),(r:JReceipt) WHERE n.sourceKey=r.sourceKey AND n.active=true AND n.version<>r.version{sel} RETURN DISTINCT r.sourceKey,r.version"),p)?;
    let mut results=vec![];
    for row in sources {
        let key=row[0].as_str().unwrap_or(""); let version=row[1].as_str().unwrap_or("");
        let p=|| vec![("k",s(key)),("v",s(version))];
        let prior=tx.q("MATCH (n:JItem) WHERE n.sourceKey=$k AND n.version<>$v AND n.active=true RETURN n.id,n.version,n.touch",p())?;
        let superseded=prior.iter().filter(|r|r[2].as_i64().is_some_and(|t|t>=2)).map(|r|json!({"id":r[0],"source_key":key,"superseded_version":r[1],"touch":r[2]})).collect();
        tx.q("MATCH (n:JItem) WHERE n.sourceKey=$k AND n.version<>$v SET n.active=false",p())?;
        let rows=tx.q("MATCH (n:JItem) WHERE n.sourceKey=$k AND n.version=$v RETURN n.id,n.kind,n.unitKey,n.startByte,n.endByte,n.spanHash,n.name,n.nameFromSpan",p())?;
        let items:Vec<LifecycleItem>=rows.iter().map(|r|LifecycleItem{id:r[0].as_str().unwrap_or("").into(),kind:r[1].as_str().unwrap_or("").into(),unit:r[2].as_str().unwrap_or("").into(),span:r[3].as_u64().zip(r[4].as_u64()).map(|(a,b)|(a as usize,b as usize)),span_hash:r[5].as_str().map(str::to_string),name:r[6].as_str().map(str::to_string),name_ref:r[7].as_bool()==Some(true)}).collect();
        let edges:Vec<J>=tx.q("MATCH (a:JItem)-[e:JEdge]->(b:JItem) WHERE b.sourceKey=$k AND b.version=$v AND e.origin='native-parser' AND e.predicate='contains' RETURN a.id,b.id",p())?.into_iter().map(|r|json!({"subject":r[0],"target":r[1]})).collect();
        let (unresolved,rebound)=rebind_findings(tx,key,&items,&edges,superseded)?;
        // GA1: derived and observed relations that now join a current position to a retired one are
        // retired with it (lifecycle.md:124-130). Accepted discoveries are history and stay. A link
        // from another source also stays: maintenance finds it by its retired target and renews it.
        tx.q("MATCH (a:JItem)-[e:JEdge]->(b:JItem) WHERE (a.sourceKey=$k OR b.sourceKey=$k) AND a.active<>b.active AND e.origin IN ['native-parser','deterministic-enrichment'] AND NOT (e.predicate='links_to' AND a.active=true) DELETE e",vec![("k",s(key))])?;
        results.push(json!({"source":key,"retired":prior.len(),"unresolved":unresolved,"rebound":rebound}));
    }
    Ok(results)
}
