//! Touch-1 deterministic enrichment writer: `enrich_deterministic_ladybug`.
//!
//! Ladybug Cypher selects bounded batches, checks record integrity (`machineHash`/`logicalHash`
//! via native `sha256`), extracts recorded text (code-point spans of `JNative.sourceText`, cut in Rust), resolves
//! group targets by `unitKey`, computes edge keys (`sha256` over the canonical edge JSON) and
//! performs every write as a set-based `UNWIND $rows` statement. All statements of one batch run
//! in one native transaction (`Db::begin`): a failure rolls the whole batch back and its items
//! stay pending. Rust orchestrates and computes what Cypher cannot (marked `RUST-ONLY:`).
//!
//! Evidence (SDF core/lifecycle.md, "Native deterministic enrichment" / "Deterministic change
//! decision"): ingested sources (`native-typed-v1`) carry their observation and text, so no
//! original is read. Reference-only sources (`external-reference-v1`) carry neither; their
//! original is acquired through the registered locator (`resolve::fetch`, bounded per call),
//! verified against the recorded whole-source version, re-parsed by the admission extractor and
//! verified against the recorded stable observation digest. Any mismatch fails closed
//! (`source_changed` / `corrupt_record`) and the source stays pending.
use lbug::{LogicalType, Value};
use serde_json::{json, Value as J};
use std::collections::{BTreeMap, HashMap, HashSet};

use crate::admit::dump;
use crate::db::Db;
use crate::ops::{fault, Done, Fault};
use crate::text;

/// Established assessment marker and reset deferral (deterministic_enrichment.RULE/DEFERRED).
pub const RULE: &str = "native-touch1-v1";
const DEFERRED: &str = "explicit-reset";
/// Bounded native transaction size and per-call bound (16384 KPs); more work is reported.
pub(crate) const BATCH: i64 = 256;
const MAX_BATCHES: usize = 64;
/// Bounded original acquisition per call (each fetch is capped by JITK_LADYBUG_REMOTE_MAX_BYTES).
const MAX_FETCHES: usize = 8;
/// No vector for oversized spans (MAX_VECTOR_BYTES) or oversized profile input.
const MAX_VECTOR_BYTES: i64 = 8192;
const MAX_PROFILE_BYTES: usize = 32768;
const LEGACY_ENCODER: &str = "sha256 signed counts; Unicode casefold word runs; L2; float32 storage";
const RESULT_CAP: usize = 200;
const VALUE_DDL: &str = "STRUCT(parent INT64, field STRING, tag STRING, owner INT64, text STRING, integer INT64, real DOUBLE, flag BOOL)[]";

fn s(v: &str) -> Value { Value::String(v.to_string()) }
fn native(e: String) -> Fault { fault("native_error", e) }
fn str_list(xs: &[String]) -> Value { Value::List(LogicalType::String, xs.iter().map(|x| s(x)).collect()) }
fn f64_list(v: &Option<Vec<f64>>) -> Value { Value::List(LogicalType::Double, v.iter().flatten().map(|x| Value::Double(*x)).collect()) }
fn lossy(b: &[u8]) -> String { String::from_utf8_lossy(b).into_owned() }

/// One crosswalk row literal with constant/scalar fields (Cypher expressions).
fn cw(parent: i64, field: &str, tag: &str, text: &str, integer: &str) -> String {
    format!("{{parent:{parent},field:'{field}',tag:'{tag}',owner:-1,text:CAST({text} AS STRING),integer:CAST({integer} AS INT64),real:CAST(0.0 AS DOUBLE),flag:false}}")
}

// Test-only fault injection: fail the Nth write statement of a run (counts down; -1 = off).
// Thread-local so a test that arms it cannot fail another test's run in parallel.
#[cfg(test)]
thread_local! { static FAIL_AFTER: std::cell::Cell<i64> = const { std::cell::Cell::new(-1) }; }
fn checkpoint(label: &str) -> Result<(), Fault> {
    #[cfg(test)]
    if FAIL_AFTER.with(|f| { let n = f.get(); f.set(n - 1); n == 0 }) { return Err(native(format!("{label}: forced test failure"))) }
    let _ = label;
    Ok(())
}

/// A verified observation and, for reference-only storage, the verified original bytes.
struct Loaded { obs: J, raw: Option<Vec<u8>> }

/// RUST-ONLY (1): Kit.read_observation. Ok(None) = reference source deferred by the fetch bound.
fn load(db: &Db, id: &str, key: &str, version: &str, fetches: &mut usize) -> Result<Option<Loaded>, &'static str> {
    let meta = db.q("MATCH (n:JNative {id:$id}) RETURN n.payload", vec![("id", s(id))]).map_err(|_| "incomplete_native_payload")?;
    let Some(row) = meta.first() else { return Err("incomplete_native_payload") };
    let m = crate::values::decode(&row[0], None).map_err(|_| "corrupt_record")?;
    let raw = match m["storage"].as_str() {
        Some("external-reference-v1") => {
            if *fetches >= MAX_FETCHES { return Ok(None) }
            *fetches += 1;
            let cfg = db.config(&format!("remote:{key}")).map_err(|_| "corrupt_record")?.ok_or("source_inaccessible")?;
            let url = cfg["url"].as_str().unwrap_or("");
            if !url.starts_with("https://") { return Err("source_inaccessible") }
            let raw = crate::resolve::fetch(url).map_err(|_| "source_inaccessible")?;
            if format!("sha256:{}", text::sha_hex(&raw)) != version { return Err("source_changed") }
            Some(raw)
        }
        _ => None,
    };
    let obs = observation(db, id, key, version, raw.as_deref())?;
    Ok(Some(Loaded { obs, raw }))
}

/// One verified, complete native observation (Kit.read_observation), shared by touch 1, ranked
/// and resolve. Ingested storage (`native-typed-v1`) decodes the stored chunks and checks the
/// recorded digest; reference storage (`external-reference-v1`) re-parses `raw` (the caller has
/// already verified it against the recorded version) with the admission extractor and checks the
/// recorded locator and stable observation digest. Any mismatch fails closed.
pub(crate) fn observation(db: &Db, id: &str, key: &str, version: &str, raw: Option<&[u8]>) -> Result<J, &'static str> {
    // The same streamed, digest-verified rows (crate::obs_stream), collected for touch 1.
    let mut rows = vec![];
    let parser = crate::obs_stream::rows(db, id, key, version, raw, &mut |_, r| { rows.push(r.clone()); Ok(()) })?;
    Ok(json!({"parser": parser, "payload": rows, "completion": "complete", "diagnostic": null}))
}

/// Per-source derived context: unit native values and names (admission units), Markdown
/// groups, text-output flag and, for reference storage, the verified original.
struct Ctx { units: HashMap<String, J>, names: HashMap<String, String>, groups: HashMap<String, String>,
    /// The parser's own text of its text items (crate::native_text::docling_items).
    texts: HashMap<String, String>,
    /// Office block grouping (crate::native_text::office_groups): member unit -> (block unit, evidence).
    office: HashMap<String, (String, J)>,
    /// Transcoded text output (`text` row), for the whole-source lexical of a non-UTF-8 text source.
    transcoded: Option<String>,
    text_output: bool, raw: Option<Vec<u8>> }

/// Existing matched native Markdown grouping, shared with initial admission.
pub(crate) fn markdown_groups(obs: &J) -> HashMap<String, String> {
    context(obs, None, false).groups
}

fn context(obs: &J, raw: Option<Vec<u8>>, docling_text: bool) -> Ctx {
    let parser = obs["parser"].as_str().unwrap_or("");
    let mut units = HashMap::from([("source".to_string(), json!({"parser": parser}))]);
    let (mut names, mut texts): (HashMap<String, String>, HashMap<String, String>) = Default::default();
    // RUST-ONLY (2): native_observations.markdown_group — nearest matched enclosing Start.
    let tag = |v: &J| -> J { match v { J::Object(m) => m.keys().next().map(|k| J::String(k.clone())).unwrap_or(J::Null), x => x.clone() } };
    let (mut stack, mut groups, mut matched): (Vec<(i64, J)>, HashMap<i64, i64>, HashSet<i64>) = (vec![], HashMap::new(), HashSet::new());
    let mut has_text = false;
    for row in obs["payload"].as_array().into_iter().flatten() {
        let (kind, seq, value) = (row["kind"].as_str().unwrap_or(""), row["ordinal"].as_i64().unwrap_or(-1), &row["payload"]);
        has_text |= crate::admit::is_text_output(kind, docling_text);
        match kind {
            "tree_sitter" => for (i, node) in value["nodes"].as_array().into_iter().flatten().enumerate() {
                units.insert(format!("{seq}/node/{i}"), node.clone());
                // admit.units: a child with native field 'name' names its parent (source bytes).
                if let (Some(raw), Some("name"), Some(p)) = (&raw, node["field"].as_str(), node["parent"].as_u64()) {
                    let (a, b) = (node["start_byte"].as_u64().unwrap_or(0) as usize, node["end_byte"].as_u64().unwrap_or(0) as usize);
                    if a <= b && b <= raw.len() { names.insert(format!("{seq}/node/{p}"), lossy(&raw[a..b])); }
                }
            },
            "office_xml" => for node in value["nodes"].as_array().into_iter().flatten() {
                let k = format!("{seq}/xml/{}", node["id"]);
                if let Some(t) = node["tag"].as_str().filter(|t| !t.is_empty()) { names.insert(k.clone(), t.to_string()); }
                units.insert(k, node.clone());
            },
            "markdown" => {
                units.insert(format!("{seq}/event"), value.clone());
                let ev = &value["event"];
                if let Some(t) = ev.get("Text").and_then(|t| t.as_str()) { names.insert(format!("{seq}/event"), t.to_string()); }
                if let Some(st) = ev.get("Start") {
                    if let Some(top) = stack.last() { groups.insert(seq, top.0); }
                    stack.push((seq, tag(st)));
                } else if let Some(en) = ev.get("End") {
                    if stack.last().map(|t| t.1 == tag(en)).unwrap_or(false) { groups.insert(seq, stack.last().unwrap().0); matched.insert(stack.pop().unwrap().0); } else { stack.clear(); }
                } else if let Some(top) = stack.last() { groups.insert(seq, top.0); }
            }
            "docling" => {
                units.insert(format!("{seq}/output"), value.clone());
                for i in crate::native_text::docling_items(&value["document"]) {
                    let k = crate::native_text::docling_unit(seq, i.at);
                    if let Some(n) = crate::native_text::docling_name(&i) { names.insert(k.clone(), n); }
                    units.insert(k.clone(), i.native.clone());
                    texts.insert(k, i.text);
                }
            }
            _ => { units.insert(format!("{seq}/output"), value.clone()); }
        }
    }
    let groups = groups.into_iter().filter(|(_, p)| matched.contains(p)).map(|(m, p)| (format!("{m}/event"), format!("{p}/event"))).collect();
    Ctx { units, names, groups, texts, office: crate::native_text::office_groups(obs),
        transcoded: obs["payload"].as_array().into_iter().flatten().find(|r| r["kind"] == "text").and_then(|r| r["payload"].as_str()).map(str::to_string),
        text_output: has_text && parser != "opaque", raw }
}

/// deterministic_enrichment.vector_candidate over recorded values.
fn candidate(kind: &str, span: Option<i64>, native: &J, name: Option<&str>, lexical: &str, text_output: bool) -> bool {
    if !text_output || !matches!(span, Some(n) if n > 0 && n <= MAX_VECTOR_BYTES) { return false }
    let eligible = match kind {
        "source" => true,
        "markdown_event" => native["event"].get("Start").is_some(),
        _ => native.get("native_id").is_some() && native.get("named").map(|x| x.as_bool().unwrap_or(false)).unwrap_or(false) && name.map(|n| !n.is_empty()).unwrap_or(false),
    };
    // RUST-ONLY (3): Python `re.findall(r'\w+', casefold)` token rule; Cypher regex `\w` is ASCII.
    eligible && text::words(lexical).iter().any(|t| !t.trim_matches('_').is_empty())
}

/// Selected item as returned by the native batch query.
struct Item { id: String, kind: String, unit: String, key: String, version: String, native_id: String, touch: i64,
    span: Option<i64>, name: Option<String>, lexical: Option<String>, intact: bool, fresh: bool, digest: String,
    start: Option<u64>, end: Option<u64>, span_hash: Option<String>, author_hash: String,
    /// Observed relation keys admission recorded at touch 0 (e.g. a Markdown links_to); kept at touch 1.
    prior_keys: Vec<String>,
    /// The profile binding already matches the record (current or previous cohort).
    bound: bool,
    /// None of the three evolution hashes is recorded: the knowledge writer leaves them to touch 1
    /// (`Delta::seal`), except on positions it gives a vector.
    unsealed: bool,
    /// The space of a Model2Vec vector that is bound to this record. Supplied at touch 0, or made earlier.
    semantic: Option<String>,
    /// Recorded findings; accepted ones are searchable content.
    findings: Vec<J> }

fn select(db: &Db, sel: &str, extra: Vec<(&'static str, Value)>) -> Result<Vec<Item>, Fault> {
    // Native selection and integrity in one statement (spans cut in Rust below); ordered by source so a
    // batch touches few sources (and few original acquisitions).
    let q = format!("MATCH (n:JItem),(s:JNative) WHERE s.id=n.nativeId AND n.active=true AND {sel}
        WITH n, s, s.sourceText IS NOT NULL AND n.startChar IS NOT NULL AS spanned
        RETURN n.id, n.kind, n.unitKey, n.sourceKey, n.version, n.nativeId, n.touch, n.endByte-n.startByte,
               n.name, CASE WHEN spanned THEN NULL ELSE n.lexical END,
               n.logicalHash=sha256(concat('[\"',n.authorHash,'\",\"',n.machineHash,'\"]')),
               n.authorHash IS NULL AND n.machineHash IS NULL AND n.logicalHash IS NULL, n.logicalHash, n.startByte, n.endByte, n.spanHash, n.authorHash, n.record, n.machineHash, n.startChar, n.endChar, spanned, n.name IS NULL AND n.nameFromSpan=true AND spanned,
               coalesce(n.candidateInput=concat($bm,n.logicalHash) OR n.candidateInput=n.logicalHash, false),
               CASE WHEN n.semanticVec IS NOT NULL AND n.candidateInput=concat($bm,n.logicalHash) THEN n.semanticSpace ELSE NULL END
        ORDER BY n.sourceKey, n.id LIMIT $batch");
    let mut p = extra; p.push(("batch", Value::Int64(BATCH))); p.push(("bm", s(text::PROFILE_MARKER)));
    let mut rows = db.q(&q, p).map_err(|e| native(format!("select: {e}")))?;
    // Recorded spans (marked above) are cut by code point in Rust: Ladybug's substring counts
    // grapheme clusters, admission offsets are code points (crate::text::cp_slice).
    let spanned = |r: &Vec<J>| r[21].as_bool() == Some(true);
    let natives: Vec<String> = rows.iter().filter(|r| spanned(r)).filter_map(|r| r[5].as_str().map(str::to_string)).collect();
    let texts = text::native_texts(db, &natives).map_err(|e| native(format!("select text: {e}")))?;
    for r in rows.iter_mut() {
        if !spanned(r) { continue }
        let cut = r[5].as_str().and_then(|n| texts.get(n)).map(|t| J::String(text::cp_slice(t, r[19].as_i64().unwrap_or(0), r[20].as_i64().unwrap_or(0)))).unwrap_or(J::Null);
        if r[22].as_bool() == Some(true) { r[8] = cut.clone() }
        r[9] = cut;
    }
    let st = |v: &J| v.as_str().unwrap_or("").to_string();
    Ok(rows.into_iter().map(|r| { let (fresh_record, prior_keys) = admitted_record(&r[17]); Item {
        id: st(&r[0]), kind: st(&r[1]), unit: st(&r[2]), key: st(&r[3]), version: st(&r[4]), native_id: st(&r[5]),
        touch: r[6].as_i64().unwrap_or(-1), span: r[7].as_i64(), name: r[8].as_str().map(str::to_string), lexical: r[9].as_str().map(str::to_string),
        // Integrity: Cypher checks logicalHash = sha256([authorHash, machineHash]); Rust checks
        // machineHash against the findings actually recorded (none at touch 0, so sha256('[]');
        // enrich-accepted findings at touch 2/3). A tampered hash on either side fails closed.
        intact: r[10].as_bool() == Some(true) && r[18].as_str() == Some(recorded_machine_hash(&r[17]).as_str()), fresh: fresh_record, digest: st(&r[12]),
        start: r[13].as_u64(), end: r[14].as_u64(), span_hash: r[15].as_str().map(str::to_string), author_hash: st(&r[16]), prior_keys, bound: r[23].as_bool() == Some(true), unsealed: r[11].as_bool() == Some(true), semantic: r[24].as_str().map(str::to_string), findings: if r[17].is_null() { vec![] } else { crate::values::decode(&r[17], None).ok().and_then(|d| d["findings"].as_array().cloned()).unwrap_or_default() } } }).collect())
}

/// Machine hash the recorded findings imply: absent record or no findings is sha256('[]').
/// An undecodable record yields an impossible hash, so the integrity check fails closed.
pub(crate) fn recorded_machine_hash(v: &J) -> String {
    if v.is_null() { return crate::tools::machine_hash(&json!([])) }
    match crate::values::decode(v, None) {
        Ok(d) => crate::tools::machine_hash(if d["findings"].is_array() { &d["findings"] } else { &J::Null }),
        Err(_) => String::new(),
    }
}

/// A vector does not count: touch 0 may already hold one.
/// A touch-0 record is fresh when it is absent, or holds exactly what admission records for an
/// observed relation: {proximity:{status:unknown}, findings:[], relation_keys:[...]}. Anything
/// else (known proximity, findings) means enrichment state already exists: not fresh.
fn admitted_record(v: &J) -> (bool, Vec<String>) {
    if v.is_null() { return (true, vec![]) }
    let Ok(d) = crate::values::decode(v, None) else { return (false, vec![]) };
    let keys: Option<Vec<String>> = d["relation_keys"].as_array().map(|a| a.iter().filter_map(|k| k.as_str().map(str::to_string)).collect());
    let shape = d.as_object().is_some_and(|o| o.len() == 3) && d["proximity"] == json!({"status": "unknown"}) && d["findings"] == json!([]);
    match keys { Some(k) if shape && k.len() == d["relation_keys"].as_array().map_or(0, |a| a.len()) => (true, k), _ => (false, vec![]) }
}

/// Admission completeness for one native observation (Worker.prepare): the active positions must
/// be as many as the receipt recorded when this version was written. How many positions a parser output
/// gives is the writer's choice, so only an import, which has no receipt, is counted against `units`.
fn complete(db: &Db, item: &Item, units: usize) -> Result<bool, Fault> {
    let n = db.q("MATCH (n:JItem) WHERE n.active=true AND n.nativeId=$ref RETURN count(n)", vec![("ref", s(&item.native_id))])
        .map_err(|e| native(format!("complete: {e}")))?;
    let active = n.first().and_then(|r| r[0].as_i64());
    let r = db.q("MATCH (r:JReceipt {sourceKey:$k}) RETURN r.version, r.count", vec![("k", s(&item.key))]).map_err(|e| native(format!("complete: {e}")))?;
    match r.len() {
        // Scanned: the source receipt confirms this version was admitted completely.
        1 => Ok(r[0][0].as_str() == Some(&item.version) && active.is_some() && r[0][1].as_i64() == active),
        // Imported (import_okf carries no source receipt by design): the import validated the
        // observation's digest and recomputed every identity in one transaction; completeness
        // is the recorded observation at this version with all its units present (checked above).
        0 => Ok(active == Some(units as i64) && db.q("MATCH (o:JNative {id:$ref}) RETURN o.version", vec![("ref", s(&item.native_id))]).map_err(|e| native(format!("complete: {e}")))?
                .first().and_then(|r| r[0].as_str().map(str::to_string)).as_deref() == Some(item.version.as_str())),
        _ => Ok(false),
    }
}

/// Value-crosswalk row type (VALUE_DDL element) as an lbug logical type.
fn row_type() -> LogicalType {
    LogicalType::Struct { fields: vec![("parent".into(), LogicalType::Int64), ("field".into(), LogicalType::String), ("tag".into(), LogicalType::String),
        ("owner".into(), LogicalType::Int64), ("text".into(), LogicalType::String), ("integer".into(), LogicalType::Int64), ("real".into(), LogicalType::Double), ("flag".into(), LogicalType::Bool)] }
}
fn record_type() -> LogicalType { LogicalType::List { child_type: Box::new(row_type()) } }

/// RUST-ONLY (5): the touch-1 record extension encoded as the native value crosswalk
/// (native_values.encode of {proximity, findings:[], relation_keys}). Ladybug rejects
/// struct-list literals whose fields reference UNWIND row values (engine `std::exception`,
/// reproduced on a disposable copy), so the typed list is built here and written by UNWIND SET.
fn record(known: bool, input_sha: &str, prior: &[String], edge_key: Option<&str>) -> Value {
    let r = |parent: i64, field: &str, tag: &str, text: &str, integer: i64| Value::Struct(vec![
        ("parent".into(), Value::Int64(parent)), ("field".into(), s(field)), ("tag".into(), s(tag)), ("owner".into(), Value::Int64(-1)),
        ("text".into(), s(text)), ("integer".into(), Value::Int64(integer)), ("real".into(), Value::Double(0.0)), ("flag".into(), Value::Bool(false))]);
    let mut rows = vec![r(-1, "", "object", "", 0), r(0, "proximity", "object", "", 0)];
    if known {
        rows.extend([r(1, "status", "string", "known", 0), r(1, "space", "string", text::LEXICAL_SPACE, 0), r(1, "dimensions", "int", "", 512),
            r(1, "encoder", "string", LEGACY_ENCODER, 0), r(1, "input_sha256", "string", input_sha, 0)]);
    } else { rows.push(r(1, "status", "string", "unknown", 0)) }
    let keys = rows.len() as i64 + 1;
    rows.extend([r(0, "findings", "list", "", 0), r(0, "relation_keys", "list", "", 0)]);
    for k in prior.iter().map(String::as_str).chain(edge_key) { rows.push(r(keys, "", "string", k, 0)) }
    Value::List(row_type(), rows)
}

/// Derived per-item delta (computed values only; all writes are native statements).
struct Delta { id: String, digest: String, prior: Vec<String>, touch: i64, group: Option<(String, i64, i64)>, vec: Option<Vec<f64>>, ki_sha: String,
    ngram: Option<Vec<f64>>, sem: Option<Vec<f64>>,
    /// The position already holds this model's vector of this text: it is not made again.
    kept: bool,
    /// Office block part_of: (target id, edge key = sha256 of the canonical edge JSON, evidence).
    office: Option<(String, String, J)>,
    /// The author hash to record, for a position whose hashes were left to touch 1.
    seal: Option<String> }

/// logicalHash = sha256(["author","machine"]), as `select` checks it.
fn logical_hash(author: &str, machine: &str) -> String { text::sha_hex(format!("[\"{author}\",\"{machine}\"]").as_bytes()) }

/// Native writes for one batch, all in one transaction: commit or roll back together.
fn write(db: &Db, deltas: &[Delta], model_space: &Option<String>) -> Result<HashMap<String, String>, Fault> {
    let tx = db.begin().map_err(|e| native(format!("begin: {e}")))?;
    // First the hashes left to touch 1: every statement below selects by `logicalHash`.
    let seals: Vec<Value> = deltas.iter().filter_map(|d| d.seal.as_ref().map(|a| Value::Struct(vec![("id".into(), s(&d.id)), ("author".into(), s(a)), ("logical".into(), s(&d.digest))]))).collect();
    if !seals.is_empty() {
        checkpoint("seal")?;
        let ty = LogicalType::Struct { fields: vec![("id".into(), LogicalType::String), ("author".into(), LogicalType::String), ("logical".into(), LogicalType::String)] };
        tx.q("UNWIND $rows AS row MATCH (n:JItem {id:row.id}) WHERE n.active=true AND n.touch=0 AND n.logicalHash IS NULL SET n.authorHash=row.author, n.machineHash=$machine, n.logicalHash=row.logical",
            vec![("rows", Value::List(ty, seals)), ("machine", s(&crate::tools::machine_hash(&json!([]))))]).map_err(|e| native(format!("seal: {e}")))?;
    }
    // subject id -> natively computed edgeKey (returned by the MERGE statement).
    let mut edged: HashMap<String, String> = HashMap::new();
    // Group edges: target looked up by its id (a match on unitKey joins every subject to the whole
    // table and fills the buffer pool); edgeKey = sha256(canonical edge JSON).
    let edges: Vec<Value> = deltas.iter().filter_map(|d| d.group.as_ref().map(|(p, st, mb)| Value::Struct(vec![
        ("subject".into(), s(&d.id)), ("parent".into(), s(p)), ("start".into(), Value::Int64(*st)), ("member".into(), Value::Int64(*mb))]))).collect();
    if !edges.is_empty() {
        checkpoint("edges")?;
        let ty = LogicalType::Struct { fields: vec![("subject".into(), LogicalType::String), ("parent".into(), LogicalType::String), ("start".into(), LogicalType::Int64), ("member".into(), LogicalType::Int64)] };
        let data = format!("CAST([{},{},{},{}] AS {VALUE_DDL})", cw(-1, "", "object", "''", "0"), cw(0, "evidence", "object", "''", "0"),
            cw(1, "start_event", "int", "''", "row.start"), cw(1, "member_event", "int", "''", "row.member"));
        let rows = tx.q(&format!("UNWIND $rows AS row
            MATCH (a:JItem {{id:row.subject}}), (b:JItem {{id:row.parent}})
            WHERE a.active=true AND b.active=true AND b.sourceKey=a.sourceKey AND b.version=a.version AND b.kind='markdown_event' AND b.id<>a.id
            WITH a, b, row, sha256(concat('{{\"evidence\":{{\"member_event\":', CAST(row.member AS STRING), ',\"source_version\":\"', a.version,
                 '\",\"start_event\":', CAST(row.start AS STRING), '}},\"origin\":\"deterministic-enrichment\",\"predicate\":\"part_of\",\"qualification\":\"derived\",\"subject\":\"',
                 a.id, '\",\"target\":\"', b.id, '\"}}')) AS k
            MERGE (a)-[e:JEdge {{edgeKey:k}}]->(b)
            SET e.predicate='part_of', e.origin='deterministic-enrichment', e.qualification='derived', e.ordinal=CAST(NULL AS INT64),
                e.childKey=CAST(NULL AS STRING), e.sourceVersion=a.version, e.data={data}
            RETURN a.id, k"), vec![("rows", Value::List(ty, edges.clone()))]).map_err(|e| native(format!("edges: {e}")))?;
        edged = rows.iter().filter_map(|r| Some((r[0].as_str()?.to_string(), r[1].as_str()?.to_string()))).collect();
        if edged.len() != edges.len() { return Err(fault("unresolved_group_target", "a recorded group target is not an active position of the same source version")) }
    }
    // Office block groups (native_text::office_groups): target id and edge key computed in Rust
    // from the canonical edge JSON (the part name is free text); one set-based MERGE per batch.
    let office: Vec<Value> = deltas.iter().filter_map(|d| d.office.as_ref().map(|(t, k, ev)| Value::Struct(vec![
        ("subject".into(), s(&d.id)), ("target".into(), s(t)), ("k".into(), s(k)),
        ("d".into(), crate::admit::value_list(crate::admit::encode(&json!({"evidence": ev}), None)))]))).collect();
    if !office.is_empty() {
        checkpoint("office_edges")?;
        let ty = LogicalType::Struct { fields: vec![("subject".into(), LogicalType::String), ("target".into(), LogicalType::String), ("k".into(), LogicalType::String), ("d".into(), record_type())] };
        let rows = tx.q("UNWIND $rows AS row
            MATCH (a:JItem {id:row.subject}), (b:JItem {id:row.target})
            WHERE a.active=true AND b.active=true AND b.sourceKey=a.sourceKey AND b.version=a.version AND b.kind='office_xml_node' AND b.id<>a.id
            MERGE (a)-[e:JEdge {edgeKey:row.k}]->(b)
            SET e.predicate='part_of', e.origin='deterministic-enrichment', e.qualification='derived', e.ordinal=CAST(NULL AS INT64),
                e.childKey=CAST(NULL AS STRING), e.sourceVersion=a.version, e.data=row.d
            RETURN a.id, row.k", vec![("rows", Value::List(ty, office.clone()))]).map_err(|e| native(format!("office_edges: {e}")))?;
        if rows.len() != office.len() { return Err(fault("unresolved_group_target", "a recorded Office block target is not an active position of the same source version")) }
        edged.extend(rows.iter().filter_map(|r| Some((r[0].as_str()?.to_string(), r[1].as_str()?.to_string()))));
    }
    // Vectors (legacy lexical, n-gram, semantic): one UNWIND each for rows that have one.
    for (col, dim, pick) in [("vec", 512, 0usize), ("ngramVec", 512, 1), ("semanticVec", 256, 2)] {
        let rows: Vec<Value> = deltas.iter().filter_map(|d| { let v = [&d.vec, &d.ngram, &d.sem][pick]; v.as_ref().map(|_| Value::Struct(vec![("id".into(), s(&d.id)), ("digest".into(), s(&d.digest)), ("v".into(), f64_list(v))])) }).collect();
        if rows.is_empty() { continue }
        checkpoint(col)?;
        let ty = LogicalType::Struct { fields: vec![("id".into(), LogicalType::String), ("digest".into(), LogicalType::String), ("v".into(), LogicalType::List { child_type: Box::new(LogicalType::Double) })] };
        tx.q(&format!("UNWIND $rows AS row MATCH (n:JItem {{id:row.id}}) WHERE n.active=true AND n.logicalHash=row.digest SET n.{col}=CAST(row.v AS FLOAT[{dim}])"),
            vec![("rows", Value::List(ty, rows))]).map_err(|e| native(format!("{col}: {e}")))?;
    }
    // Item marks. Ladybug throws (`std::exception`, reproduced on the copy) on
    // `SET n.x = CASE WHEN row.<field> ...` after UNWIND, so each condition is a separate
    // set-based UNWIND with a plain SET; Rust only partitions the rows.
    let ty = LogicalType::Struct { fields: vec![("id".into(), LogicalType::String), ("digest".into(), LogicalType::String), ("rec".into(), record_type())] };
    let rows_of = |pick: &dyn Fn(&Delta) -> bool| -> Vec<Value> { deltas.iter().filter(|d| pick(d)).map(|d| {
        let edge = edged.get(&d.id).map(String::as_str);
        Value::Struct(vec![("id".into(), s(&d.id)), ("digest".into(), s(&d.digest)), ("rec".into(), record(d.vec.is_some(), &d.ki_sha, &d.prior, edge))]) }).collect() };
    let run = |label: &str, rows: Vec<Value>, set: &str, extra: Vec<(&'static str, Value)>| -> Result<(), Fault> {
        if rows.is_empty() { return Ok(()) }
        checkpoint(label)?;
        let mut p = extra; p.push(("rows", Value::List(ty.clone(), rows)));
        tx.q(&format!("UNWIND $rows AS row MATCH (n:JItem {{id:row.id}}) WHERE n.active=true AND n.logicalHash=row.digest {set}"), p)
            .map(|_| ()).map_err(|e| native(format!("{label}: {e}")))
    };
    let marker = || vec![("marker", s(text::PROFILE_MARKER))];
    run("ngram_clear", rows_of(&|d| d.ngram.is_none()), "SET n.ngramVec = NULL", vec![])?;
    if let Some(space) = model_space {
        run("semantic_clear", rows_of(&|d| d.sem.is_none() && !d.kept), "SET n.semanticVec = NULL", vec![])?;
        run("semantic_space", rows_of(&|_| true), "SET n.semanticSpace = $space", vec![("space", s(space))])?;
    } else {
        // No model: a semantic vector bound to another input is stale; one bound to this input stays.
        run("semantic_stale", rows_of(&|_| true), "AND (n.candidateInput IS NULL OR n.candidateInput <> concat($marker, n.logicalHash)) SET n.semanticVec = NULL, n.semanticSpace = NULL", marker())?;
    }
    run("profile_binding", rows_of(&|_| true), "SET n.candidateInput = concat($marker, n.logicalHash)", marker())?;
    let changed = |d: &Delta| d.touch == 0 && (edged.contains_key(&d.id) || d.vec.is_some());
    run("touch_1", rows_of(&|d| changed(d)), "AND n.touch = 0 SET n.record = row.rec, n.touch = 1, n.deterministicAssessment = $rule", vec![("rule", s(RULE))])?;
    run("no_useful_delta", rows_of(&|d| d.touch == 0 && !changed(d)), "AND n.touch = 0 SET n.deterministicAssessment = $rule", vec![("rule", s(RULE))])?;
    tx.commit().map_err(|e| crate::ops::write_fault("commit", e))?;
    Ok(edged)
}

/// `sources` selector: exact recorded source keys, or HTTPS locators (remote_sources.locator).
fn source_keys(a: &J) -> Result<Option<Vec<String>>, Fault> {
    let Some(list) = a["sources"].as_array() else { return Ok(None) };
    let mut out = vec![];
    for x in list {
        let v = x.as_str().unwrap_or("");
        let key = if v.starts_with("https://") {
            text::remote_key(v).ok_or_else(|| fault("invalid_scope", "invalid source locator"))?
        } else if v.contains("://") { return Err(fault("unsupported_adapter", "Only recorded source keys and HTTPS locators are selectable")) }
        else { v.trim_start_matches("./").to_string() };
        if out.contains(&key) { return Err(fault("invalid_input", "Duplicate source locator")) }
        out.push(key);
    }
    Ok(Some(out))
}

/// Python jitk_ladybug.knowledge_input: accepted findings are searchable content.
fn knowledge_input(key: &str, name: &str, lexical: &str, findings: &[J]) -> String {
    let mut input = format!("{key} {name} {lexical}");
    for f in findings.iter().filter(|f| f["status"] != "unresolved") {
        input.push(' ');
        input.push_str(f["explanation"].as_str().unwrap_or(""));
        if let Some(delta) = f.get("structured_delta") {
            input.push(' ');
            input.push_str(&dump(delta));
        }
    }
    input
}

#[cfg(test)]
#[test]
fn accepted_findings_contribute_to_profile_input() {
    let findings = vec![json!({"explanation":"Cargo incremental compilation","structured_delta":{"fact":"reuse artifacts"}}),
                        json!({"status":"unresolved","explanation":"excluded hypothesis"})];
    let input = knowledge_input("src/a.rs", "a", "C", &findings);
    assert!(input.contains("Cargo incremental compilation"));
    assert!(input.contains("reuse artifacts"));
    assert!(!input.contains("excluded hypothesis"));
    assert_ne!(text::ngram_vector(&input["src/a.rs ".len()..]), text::ngram_vector("a C"));
}

/// Derive one source's deltas, validating every item against the verified observation
/// (Worker.step): span digest, recorded author evidence, integrity. Err = whole source withheld.
fn derive(authority: &str, c: &Ctx, items: &[&Item], model_space: &Option<String>, statuses: &mut Vec<(String, &'static str, &'static str)>) -> Result<Vec<Delta>, &'static str> {
    let mut out = vec![];
    for it in items {
        // A writer-made record without hashes is accepted on its spanHash where it has a span.
        // Damage to a span-less one before touch 1 cannot be noticed.
        let sealing = it.unsealed && it.touch == 0;
        if !(it.intact || sealing) || (it.touch == 0 && !it.fresh) { return Err("corrupt_record") }
        // A position that is no unit of the parser output has no native value, only its own recorded text.
        // An admitted record cannot pass as one: its author hash covers the native value.
        let own = !c.units.contains_key(&it.unit);
        let nat = c.units.get(&it.unit).unwrap_or(&J::Null);
        // Values exactly as admission recorded them: name from the native unit, lexical from the
        // verified original span (reference storage) or the recorded text (ingested storage).
        let (name, lexical) = match &c.raw {
            Some(raw) => {
                let body = match (it.start, it.end) {
                    (Some(a), Some(b)) if a <= b && (b as usize) <= raw.len() => Some(&raw[a as usize..b as usize]),
                    (None, None) => None,
                    _ => return Err("corrupt_record"),
                };
                if it.span_hash.as_deref() != body.map(text::sha_hex).as_deref() { return Err("corrupt_record") }
                // The whole source of a transcoded text source records the transcoded text (admit::source_text).
                let whole = it.kind == "source" && std::str::from_utf8(raw).is_err() && c.transcoded.is_some();
                (c.names.get(&it.unit).cloned(), if body.is_none() { c.texts.get(&it.unit).cloned() } else if !c.text_output { None } else if whole { Some(crate::admit::source_text(raw, c.transcoded.as_deref())) } else { body.map(lossy) })
            }
            // Ingested storage: the lexical value exactly as recorded. An absent value (NULL, e.g. a
            // unit with no text span) is hashed as absent, the way admission recorded it; never as "".
            None => (c.names.get(&it.unit).cloned().or_else(|| it.name.clone()), it.lexical.clone()),
        };
        // RUST-ONLY (1): recorded author evidence over the canonical JSON of the derived values.
        let stable = match nat { J::Object(m) if m.contains_key("native_id") => { let mut m = m.clone(); m.remove("native_id"); J::Object(m) } x => x.clone() };
        let author = text::sha_hex(dump(&json!({"kind": it.kind, "values": {"name": name, "lexical": lexical}, "native": stable})).as_bytes());
        if sealing {
            // Nothing recorded to compare with yet, except the hash of the text at the position.
            if let (Some(_), Some(text), Some(hash)) = (it.span, &lexical, &it.span_hash) { if text::sha_hex(text.as_bytes()) != *hash { return Err("corrupt_record") } }
        } else if author != it.author_hash { return Err("corrupt_record") }
        let digest = if sealing { logical_hash(&author, &crate::tools::machine_hash(&json!([]))) } else { it.digest.clone() };
        // Candidate text for profiles: recorded text when the source produces text, else none.
        let own = own || c.texts.contains_key(&it.unit);
        let lexical = if c.text_output || own { lexical.unwrap_or_default() } else { String::new() };
        // Touch 3 freezes the payload, not derived access: a stale profile binding (the finding that
        // froze it changed logicalHash) is still refreshed, with no touch (lifecycle.md:81).
        if it.touch >= 3 && it.bound { statuses.push((it.id.clone(), "unchanged", "frozen")); continue }
        let cand = if own { lexical.len() as i64 <= MAX_VECTOR_BYTES && text::words(&lexical).iter().any(|t| !t.trim_matches('_').is_empty()) }
            else { candidate(&it.kind, it.span, nat, name.as_deref(), &lexical, c.text_output) };
        // RUST-ONLY (4): hashed vectors and the static encoder.
        let ki = knowledge_input(&it.key, name.as_deref().unwrap_or(""), &lexical, &it.findings);
        let profile_input = &ki[it.key.len() + 1..];
        let group = if it.touch == 0 && it.kind == "markdown_event" {
            c.groups.get(&it.unit).map(|p| (text::identity(authority, &it.key, &it.version, "markdown_event", p), p.split('/').next().unwrap_or("0").parse().unwrap_or(0), it.unit.split('/').next().unwrap_or("0").parse().unwrap_or(0)))
        } else { None };
        // Office block grouping (lifecycle.md Block grouping): the nearest enclosing native block.
        let office = if it.touch == 0 && it.kind == "office_xml_node" {
            c.office.get(&it.unit).map(|(block, ev)| {
                let target = text::identity(authority, &it.key, &it.version, "office_xml_node", block);
                let mut ev = ev.clone();
                ev["source_version"] = json!(it.version);
                let edge = json!({"evidence": ev, "origin": "deterministic-enrichment", "predicate": "part_of", "qualification": "derived", "subject": it.id, "target": target});
                (target, text::sha_hex(dump(&edge).as_bytes()), ev)
            })
        } else { None };
        let vec = if it.touch == 0 && cand { text::lexical_vector(&ki) } else { None };
        let kept = model_space.is_some() && it.semantic == *model_space;
        let (ngram, sem) = if cand && profile_input.len() <= MAX_PROFILE_BYTES {
            (text::ngram_vector(profile_input), if model_space.is_some() && !kept { crate::similarity::semantic_query(profile_input).ok().flatten().map(|x| x.1.iter().map(|v| *v as f64).collect()) } else { None })
        } else { (None, None) };
        out.push(Delta { id: it.id.clone(), digest, prior: it.prior_keys.clone(), touch: it.touch, group, vec, ki_sha: text::sha_hex(ki.as_bytes()), ngram, sem, kept, office, seal: sealing.then_some(author) });
    }
    Ok(out)
}

/// Positions of one source, among `ids`, whose recorded name or author hash is not what the stored,
/// digest-checked observation gives: the check `derive` makes before every touch 1, without writing.
/// Err = the observation itself is missing, altered or unreadable.
pub(crate) fn author_mismatches(db: &Db, key: &str, version: &str, ids: &[String]) -> Result<Result<Vec<String>, &'static str>, Fault> {
    let native_id = text::identity(&db.authority, key, version, "native", "source");
    let c = match load(db, &native_id, key, version, &mut 0) {
        Ok(Some(l)) => context(&l.obs, l.raw, crate::admit::docling_text(key)),
        Ok(None) => return Ok(Err("source_inaccessible")),
        Err(code) => return Ok(Err(code)),
    };
    let mut bad = vec![];
    for part in ids.chunks(BATCH as usize) {
        for it in select(db, "n.id IN $ids AND n.sourceKey=$one", vec![("ids", str_list(part)), ("one", s(key))])? {
            if derive(&db.authority, &c, &[&it], &None, &mut vec![]).is_err() { bad.push(it.id) }
        }
    }
    Ok(Ok(bad))
}

/// enrich_deterministic_ladybug: bounded native batches over pending touch-0 positions (and
/// stale profile bindings of touched positions), or over explicitly selected IDs.
pub fn enrich_deterministic(db: &Db, a: &J) -> Done {
    let ids: Option<Vec<String>> = a["ids"].as_array().map(|x| x.iter().filter_map(|v| v.as_str().map(str::to_string)).collect());
    let sources = source_keys(a)?;
    if let Some(ids) = &ids {
        let found = db.q("MATCH (n:JItem) WHERE n.active=true AND n.id IN $ids RETURN count(n)", vec![("ids", str_list(ids))]).map_err(native)?;
        if found.first().and_then(|r| r[0].as_i64()) != Some(ids.len() as i64) { return Err(fault("invalid_identity", "unknown_id")) }
    }
    // Touch 1 is a write operation: refuse a database not opened for writing with a typed error
    // before selecting anything, so a read-only open can never report a fabricated no_op.
    // Ladybug accepts BEGIN TRANSACTION on a read-only open but refuses any write statement
    // (verified on a copy), so probe with a write that matches no row; the probe transaction
    // is never committed (dropped = rolled back) and changes nothing.
    let probe = db.begin().map_err(|e| native(format!("begin: {e}")))?;
    probe.q("MATCH (n:JItem) WHERE n.id = '' SET n.touch = n.touch", vec![])
        .map_err(|e| fault("read_only", format!("enrich_deterministic requires a writable database: {e}")))?;
    drop(probe);
    let model_space = crate::similarity::semantic_space().map(str::to_string);
    let (mut results, mut failures, mut limitations): (Vec<J>, Vec<J>, Vec<String>) = (vec![], vec![], vec![]);
    let (mut affected, mut no_op, mut seen, mut fetches, mut deferred) = (0usize, 0usize, 0usize, 0usize, 0usize);
    let mut skip: Vec<String> = vec![];
    let mut ctxs: HashMap<String, Result<Ctx, &'static str>> = HashMap::new();
    let mut office = false;
    let id_chunks: Vec<Vec<String>> = ids.as_ref().map(|v| v.chunks(BATCH as usize).map(|c| c.to_vec()).collect()).unwrap_or_default();
    let mut more = false;
    for round in 0.. {
        // Owner shutdown: stop at this batch boundary (every committed batch is complete; the
        // rest stays pending and is selected again after restart).
        if round > 0 && crate::touch1::stopping() { more = true; break }
        if ids.is_some() && round >= id_chunks.len() { break }
        if ids.is_none() && round >= MAX_BATCHES { more = true; break }
        let src = if sources.is_some() { " AND n.sourceKey IN $sources" } else { "" };
        let mut p: Vec<(&'static str, Value)> = vec![("skip", str_list(&skip))];
        if let Some(x) = &sources { p.push(("sources", str_list(x))) }
        let batch = if let Some(chunk) = id_chunks.get(round) {
            p.push(("ids", str_list(chunk)));
            select(db, &format!("n.id IN $ids AND NOT n.sourceKey IN $skip{src}"), p)?
        } else {
            p.extend([("rule", s(RULE)), ("deferred", s(DEFERRED)), ("marker", s(text::PROFILE_MARKER))]);
            let pending = format!("NOT n.sourceKey IN $skip{src} AND ((n.touch=0 AND (n.deterministicAssessment IS NULL OR (n.deterministicAssessment<>$rule AND n.deterministicAssessment<>$deferred)))
                OR (n.touch IN [1,2] AND (n.candidateInput IS NULL OR n.candidateInput<>concat($marker,n.logicalHash)))
                OR (n.touch>=3 AND (n.candidateInput IS NULL OR (n.candidateInput<>concat($marker,n.logicalHash) AND n.candidateInput<>n.logicalHash))))");
            // Choose one pending source first (unordered LIMIT 1), then select and order only that
            // source's positions, so one batch never orders every pending position of the database.
            // The observation is joined here as in `select`: a source without one is not chosen for ever.
            let one = db.q(&format!("MATCH (n:JItem),(s:JNative) WHERE s.id=n.nativeId AND n.active=true AND {pending} RETURN n.sourceKey, n.version LIMIT 1"), p.clone()).map_err(|e| native(format!("select source: {e}")))?;
            let Some((key, ver)) = one.first().and_then(|r| Some((r[0].as_str()?.to_string(), r[1].as_str()?.to_string()))) else { break };
            p.extend([("one", s(&key)), ("ver", s(&ver))]);
            select(db, &format!("n.sourceKey=$one AND n.version=$ver AND {pending}"), p)?
        };
        if batch.is_empty() { if ids.is_some() { continue } else { break } }
        seen += batch.len();
        // Per-source evaluation: one failure withholds that source's whole batch (Worker semantics).
        let mut by_source: BTreeMap<String, Vec<&Item>> = BTreeMap::new();
        for it in &batch { by_source.entry(it.native_id.clone()).or_default().push(it) }
        let mut deltas: Vec<Delta> = vec![];
        let mut statuses: Vec<(String, &'static str, &'static str)> = vec![];
        for (native_id, items) in by_source {
            let key = items[0].key.clone();
            if !ctxs.contains_key(&native_id) {
                match load(db, &native_id, &key, &items[0].version, &mut fetches) {
                    Ok(None) => { if !skip.contains(&key) { skip.push(key.clone()) } deferred += items.len(); more = true; continue }
                    Ok(Some(l)) => { ctxs.insert(native_id.clone(), Ok(context(&l.obs, l.raw, crate::admit::docling_text(&key)))); }
                    Err(code) => { ctxs.insert(native_id.clone(), Err(code)); }
                }
            }
            let derived = match &ctxs[&native_id] {
                Err(code) => Err(*code),
                Ok(c) => if !complete(db, items[0], c.units.len())? { Err("incomplete_admission") } else {
                    office |= items.iter().any(|i| i.kind == "office_xml_node");
                    derive(&db.authority, c, &items, &model_space, &mut statuses)
                },
            };
            match derived {
                Ok(d) => deltas.extend(d),
                Err(code) => {
                    if !skip.contains(&key) { skip.push(key.clone()) }
                    failures.push(json!({"source_key": key, "code": code, "positions": items.len()}));
                }
            }
        }
        if !deltas.is_empty() {
            let edged = match write(db, &deltas, &model_space) {
                Ok(e) => e,
                Err(f) if f.code == "unresolved_group_target" => {
                    // The batch rolled back; items stay pending. Withhold these sources.
                    for d in &deltas { if let Some(it) = batch.iter().find(|i| i.id == d.id) { if !skip.contains(&it.key) { skip.push(it.key.clone()); failures.push(json!({"source_key": it.key, "code": "unresolved_group_target"})) } } }
                    continue;
                }
                Err(f) => return Err(f),
            };
            for d in &deltas {
                let changed = d.touch == 0 && (edged.contains_key(&d.id) || d.vec.is_some());
                statuses.push((d.id.clone(), if changed { "complete" } else { "unchanged" }, if changed { "touch_1" } else if d.touch == 0 { "no_useful_delta" } else { "profile_binding_refreshed" }));
            }
        }
        for (id, st, why) in statuses {
            if st == "complete" { affected += 1 } else { no_op += 1 }
            if results.len() < RESULT_CAP { results.push(json!({"id": id, "status": st, "reason": why})) }
        }
    }
    let failed_positions: usize = failures.iter().map(|f| f["positions"].as_u64().unwrap_or(0) as usize).sum();
    if deferred > 0 { limitations.push(format!("original acquisition bound ({MAX_FETCHES} per call) reached; {deferred} selected positions of further reference sources deferred, call again")) }
    if more && deferred == 0 { limitations.push(format!("bounded call: {MAX_BATCHES} batches of {BATCH}; pending positions remain, call again")) }
    if office { limitations.push("office XML: native contains edges reused; part_of shortcuts to the nearest paragraph/string, cell, row, table, sheet or slide block (rule office-block-v1); other parts are not grouped".into()) }
    if model_space.is_none() { limitations.push("semantic model unavailable; semantic profiles not derived (configure pinned local artifact)".into()) }
    if affected + no_op > results.len() { limitations.push(format!("results listed for the first {RESULT_CAP} positions only")) }
    let outcome = if !failures.is_empty() || more { "partial" } else if affected > 0 { "completed" } else { "no_op" };
    Ok((outcome, json!({"receipt": {"affected": affected, "access_coverage": affected + no_op, "no_op": no_op, "failures": failures,
        "failed_positions": failed_positions, "deferred_positions": deferred, "selected": seen, "originals_read": fetches,
        "results": results, "rule": RULE, "llm_calls": 0,
        "evidence": "recorded native observation; reference-only originals read through the registered locator and verified against the recorded version and observation digest",
        "limitations": limitations}})))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Markdown grouping on a hand-built observation: nested Start/End, unmatched End resets.
    /// A profile computed from a record that has since changed, or for a superseded position, is
    /// not published (Python proximity_candidates.publish_rows).
    #[test]
    fn profiles_are_published_only_for_the_record_they_were_derived_from() {
        let dir = std::env::temp_dir().join(format!("jitk-enrich-guard-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("g.lbdb");
        {
            let d = lbug::Database::new(&path, lbug::SystemConfig::default()).unwrap();
            crate::schema::create(&lbug::Connection::new(&d).unwrap(), "guard-test", dir.to_str().unwrap()).unwrap();
        }
        let db = Db::open(&path, false, false).unwrap();
        for (id, active) in [("current", true), ("superseded", false)] {
            db.q("CREATE (n:JItem {id:$id, active:$a, touch:2, logicalHash:'new'})", vec![("id", s(id)), ("a", Value::Bool(active))]).unwrap();
        }
        let delta = |id: &str, digest: &str| Delta { id: id.into(), digest: digest.into(), prior: vec![], touch: 2, group: None, vec: None,
            ki_sha: String::new(), ngram: Some(vec![1.0 / 512f64.sqrt(); 512]), sem: None, kept: false, office: None, seal: None };
        let bound = || db.q("MATCH (n:JItem) WHERE n.candidateInput IS NOT NULL OR n.ngramVec IS NOT NULL RETURN n.id", vec![]).unwrap();
        write(&db, &[delta("current", "old"), delta("superseded", "new")], &None).unwrap();
        assert!(bound().is_empty(), "{:?}", bound());
        write(&db, &[delta("current", "new")], &None).unwrap();
        assert_eq!(bound().len(), 1);
        drop(db);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn markdown_groups_match_enclosing_start() {
        let ev = |i: i64, e: J| json!({"kind": "markdown", "ordinal": i, "payload": {"event": e}});
        let obs = json!({"parser": "md", "payload": [
            ev(0, json!({"Start": {"Heading": {}}})), ev(1, json!({"Text": "a"})), ev(2, json!({"End": {"Heading": {}}})),
            ev(3, json!({"Start": "Paragraph"})), ev(4, json!({"Start": "Emphasis"})), ev(5, json!({"Text": "b"})), ev(6, json!({"End": "Emphasis"})), ev(7, json!({"End": "Paragraph"})),
            ev(8, json!({"Start": "List"})), ev(9, json!({"End": "Item"})), ev(10, json!({"Text": "c"}))]});
        let c = context(&obs, None, false);
        let g = |m: &str| c.groups.get(m).cloned();
        assert_eq!(g("1/event").as_deref(), Some("0/event"));
        assert_eq!(g("2/event").as_deref(), Some("0/event"));
        assert_eq!(g("4/event").as_deref(), Some("3/event"));
        assert_eq!(g("5/event").as_deref(), Some("4/event"));
        assert_eq!(g("7/event").as_deref(), Some("3/event"));
        assert_eq!(g("9/event"), None); // mismatched End clears the stack; List never matched
        assert_eq!(g("3/event"), None);
    }

    /// A fresh scanned (not yet enriched) database from the in-repo originals (crate::testdb).
    fn open_copy_tag(tag: &str) -> Db { Db::open(&crate::testdb::fresh(tag, false), true, false).expect("open fresh read-write") }
    fn scope(db: &Db) -> J {
        let mut a = json!({"scope": {"project": db.authority}});
        if let Ok(src) = std::env::var("JITK_ENRICH_SOURCES") { a["sources"] = json!(src.split(',').collect::<Vec<_>>()) }
        a
    }

    /// Real run on a fresh in-repo database: a rerun changes nothing.
    #[test]
    fn enrich_on_copy() {
        let db = open_copy_tag("enrich-on-copy");
        let first = enrich_deterministic(&db, &scope(&db)).expect("first run");
        println!("FIRST {} {}", first.0, serde_json::to_string(&first.1["receipt"]).unwrap());
        let second = enrich_deterministic(&db, &scope(&db)).expect("second run");
        println!("SECOND {} {}", second.0, serde_json::to_string(&second.1["receipt"]).unwrap());
        assert_eq!(second.1["receipt"]["affected"], 0, "rerun must change nothing");
    }

    /// Strict integrity: a touch-0 position whose machineHash was rewritten (and logicalHash made
    /// consistent with it, so only the Rust findings check can notice) is refused as corrupt and
    /// left untouched; the rest of its source is not enriched either (source stays pending).
    #[test]
    fn tampered_machine_hash_refused() {
        let db = open_copy_tag("tampered-machine-hash-refused");
        let r = db.q("MATCH (n:JItem) WHERE n.active=true AND n.touch=0 AND n.kind<>'source' RETURN n.id, n.authorHash, n.sourceKey ORDER BY n.id LIMIT 1", vec![]).unwrap();
        let (id, author, key) = (r[0][0].as_str().unwrap().to_string(), r[0][1].as_str().unwrap().to_string(), r[0][2].as_str().unwrap().to_string());
        let forged = text::sha_hex(b"[\"forged\"]");
        let logical = text::sha_hex(dump(&json!([author, forged])).as_bytes());
        db.q("MATCH (n:JItem {id:$i}) SET n.machineHash=$m, n.logicalHash=$l", vec![("i", Value::String(id.clone())), ("m", Value::String(forged)), ("l", Value::String(logical))]).unwrap();
        let (o, d) = enrich_deterministic(&db, &scope(&db)).expect("run");
        println!("TAMPER {o} {}", serde_json::to_string(&d["receipt"]).unwrap());
        let after = db.q("MATCH (n:JItem {id:$i}) RETURN n.touch", vec![("i", Value::String(id))]).unwrap();
        assert_eq!(after[0][0], json!(0), "tampered position must not be enriched");
        assert!(serde_json::to_string(&d).unwrap().contains("corrupt_record"), "corrupt_record must be reported for {key}");
    }

    /// The knowledge writer leaves the evolution hashes to touch 1: it records exactly the ones
    /// admission would have, and a text that does not match its recorded span hash is refused.
    #[test]
    fn hashes_left_to_touch_1_are_recorded() {
        let db = open_copy_tag("hashes-left-to-touch-1");
        let hashes = |db: &Db| db.q("MATCH (n:JItem) RETURN n.id, n.authorHash, n.machineHash, n.logicalHash ORDER BY n.id", vec![]).unwrap();
        let admitted = hashes(&db);
        db.q("MATCH (n:JItem) SET n.authorHash=NULL, n.machineHash=NULL, n.logicalHash=NULL", vec![]).unwrap();
        let bad = db.q("MATCH (n:JItem) WHERE n.startChar IS NOT NULL AND n.kind<>'source' RETURN n.sourceKey, n.id, n.spanHash ORDER BY n.id LIMIT 1", vec![]).unwrap();
        let (key, id, span) = (bad[0][0].clone(), s(bad[0][1].as_str().unwrap()), s(bad[0][2].as_str().unwrap()));
        db.q("MATCH (n:JItem {id:$i}) SET n.spanHash='wrong'", vec![("i", id.clone())]).unwrap();
        let (_, d) = enrich_deterministic(&db, &scope(&db)).expect("run");
        assert_eq!(d["receipt"]["failures"][0]["code"], "corrupt_record");
        assert_eq!(d["receipt"]["failures"][0]["source_key"], key);
        db.q("MATCH (n:JItem {id:$i}) SET n.spanHash=$h", vec![("i", id), ("h", span)]).unwrap();
        let (_, d) = enrich_deterministic(&db, &scope(&db)).expect("run");
        assert_eq!(d["receipt"]["failures"], json!([]));
        assert_eq!(hashes(&db), admitted);
    }

    /// A read-only open must fail with a typed error, never report no_op.
    #[test]
    fn read_only_refused() {
        let db = Db::open(&crate::testdb::fresh("read-only", false), false, true).expect("open fresh read-only");
        let r = enrich_deterministic(&db, &scope(&db));
        println!("READ_ONLY {:?}", r.as_ref().map(|x| x.0).map_err(|f| (f.code, f.message.clone())));
        assert_eq!(r.err().map(|f| f.code), Some("read_only"));
    }

    /// Forced failure partway through a batch rolls the batch back; a rerun then completes.
    #[test]
    fn rollback_on_copy() {
        let db = open_copy_tag("rollback-on-copy");
        let state = |db: &Db| db.q("MATCH (n:JItem) RETURN sum(n.touch), count(n.deterministicAssessment), count(n.vec), count(n.ngramVec), count(n.candidateInput), count(n.record)", vec![]).unwrap();
        let edges = |db: &Db| db.q("MATCH ()-[e:JEdge]->() WHERE e.origin='deterministic-enrichment' RETURN count(e)", vec![]).unwrap();
        let before = (state(&db), edges(&db));
        println!("BEFORE {before:?}");
        FAIL_AFTER.with(|f| f.set(3)); // edges, vec, ngramVec succeed; 4th statement fails
        let failed = enrich_deterministic(&db, &scope(&db));
        FAIL_AFTER.with(|f| f.set(-1));
        println!("FORCED {:?}", failed.as_ref().err().map(|f| (&f.code, &f.message)));
        assert!(failed.is_err());
        let after = (state(&db), edges(&db));
        println!("AFTER_ROLLBACK {after:?}");
        assert_eq!(before, after, "batch must roll back completely");
        let rerun = enrich_deterministic(&db, &scope(&db)).expect("rerun");
        println!("RERUN {} affected={} no_op={} failures={}", rerun.0, rerun.1["receipt"]["affected"], rerun.1["receipt"]["no_op"], rerun.1["receipt"]["failures"]);
        assert_eq!(rerun.0, "completed");
        println!("FINAL {:?}", (state(&db), edges(&db)));
    }
}
