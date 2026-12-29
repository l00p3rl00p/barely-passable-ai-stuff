//! Admission: universal parser -> native emitter -> touch-0 KP writer, in-process.
//!
//! The existing `jitk-extractor` crate parses and the existing `jitk-native-serialization`
//! crate serializes, linked directly (no adapter subprocess). This module only *emits*
//! the native observation and *writes* touch-0 Knowledge Positions into the established
//! native layout (`universal-0.23.1-typed-v3`): JNative / JNativeChunk / JItem / JEdge /
//! JReceipt. Touch-1 deterministic enrichment (assessment, profiles, vectors, derived
//! edges) is a separate step and is not written here.
//!
//! Spec §3.1: the writer records every available lexical value and name once. Unlike the
//! previous runtime it never blanks `lexical` or Markdown `name` for reference storage.
use lbug::{LogicalType as T, Value};
#[cfg(test)]
use lbug::Database;
use serde_json::{json, Map, Value as J};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};

use crate::db::Db;
use crate::ops::{fault, Done, Fault};
use crate::text::{identity, sha_hex};

/// Parser identity recorded in every observation (unchanged extractor source pin).
pub const PARSER: &str = "jitk-extractor-0.1.0@cf670206e1a99cd830a27d649f2d9fcd03f92c47";
const TEXT_OUTPUT_KINDS: &[&str] = &["tree_sitter", "markdown", "text", "rendered_dom"];
pub(crate) fn docling_text(key: &str) -> bool { matches!(Path::new(key).extension().and_then(|e| e.to_str()).map(str::to_ascii_lowercase).as_deref(), Some("md" | "markdown" | "txt")) }
pub(crate) fn is_text_output(kind: &str, docling_text: bool) -> bool {
    TEXT_OUTPUT_KINDS.contains(&kind) || (kind == "docling" && docling_text)
}
const BATCH: usize = 2048;
// ---------------------------------------------------------------- canonical JSON

/// Recursively sort object keys (code-point order, as Python `sort_keys` and the
/// standalone adapter's BTreeMap serialization produce).
fn sorted(v: &J) -> J {
    match v {
        J::Object(m) => {
            let b: BTreeMap<&String, J> = m.iter().map(|(k, x)| (k, sorted(x))).collect();
            J::Object(b.into_iter().map(|(k, x)| (k.clone(), x)).collect())
        }
        J::Array(a) => J::Array(a.iter().map(sorted).collect()),
        x => x.clone(),
    }
}
/// `json.dumps(x, ensure_ascii=False, sort_keys=True, separators=(',',':'))`.
pub fn dump(v: &J) -> String { serde_json::to_string(&sorted(v)).expect("json") }
fn sha(s: &str) -> String { sha_hex(s.as_bytes()) }

// ---------------------------------------------------------------- native value crosswalk

fn value_type() -> T {
    T::Struct { fields: vec![("parent".into(), T::Int64), ("field".into(), T::String), ("tag".into(), T::String), ("owner".into(), T::Int64),
        ("text".into(), T::String), ("integer".into(), T::Int64), ("real".into(), T::Double), ("flag".into(), T::Bool)] }
}

/// native_values.encode: preorder typed rows.
pub(crate) fn encode(v: &J) -> Vec<Value> {
    let mut rows: Vec<[Value; 8]> = vec![];
    fn visit(v: &J, parent: i64, field: &str, path: &[String], owner: i64, rows: &mut Vec<[Value; 8]>) {
        let i = rows.len() as i64;
        let (tag, mut text, mut integer, mut real, mut flag);
        text = String::new(); integer = 0i64; real = 0f64; flag = false;
        match v {
            J::Null => tag = "null",
            J::Bool(b) => { tag = "bool"; flag = *b }
            J::Number(n) => {
                if let Some(x) = n.as_i64() { tag = "int"; integer = x }
                else if let Some(x) = n.as_u64() { tag = "bigint"; text = x.to_string() }
                else { tag = "real"; real = n.as_f64().unwrap_or(0.0) }
            }
            J::String(s) => { tag = "string"; text = s.clone() }
            J::Object(_) => tag = "object",
            J::Array(_) => tag = "list",
        }
        rows.push([Value::Int64(parent), Value::String(field.into()), Value::String(tag.into()), Value::Int64(owner),
            Value::String(text), Value::Int64(integer), Value::Double(real), Value::Bool(flag)]);
        match v {
            J::Object(m) => for (k, x) in m {
                let mut p = path.to_vec(); p.push(k.clone());
                let o = if path.len() == 2 && path[0] == "findings" && (k == "explanation" || k == "structured_delta") { i } else { owner };
                visit(x, i, k, &p, o, rows)
            },
            J::Array(a) => for (j, x) in a.iter().enumerate() {
                let mut p = path.to_vec(); p.push(j.to_string());
                visit(x, i, "", &p, owner, rows)
            },
            _ => {}
        }
    }
    visit(v, -1, "", &[], -1, &mut rows);
    let names = ["parent", "field", "tag", "owner", "text", "integer", "real", "flag"];
    rows.into_iter().map(|r| Value::Struct(names.iter().map(|n| n.to_string()).zip(r).collect())).collect()
}
pub(crate) fn value_list(rows: Vec<Value>) -> Value { Value::List(value_type(), rows) }

/// The name the parser selects a format by. An extensionless remote route that was served as HTML
/// is parsed as HTML; its key and every identity stay as they are. The hint is recorded once, at
/// registration, so a source admitted without one keeps the parser it was admitted with.
pub(crate) fn parser_key(db: &Db, key: &str) -> Result<String, String> {
    if key.starts_with("remote/") && Path::new(key).extension().is_none()
        && db.config(&format!("remote:{key}"))?.is_some_and(|m| m["parser_hint"] == "html") { return Ok(format!("{key}.html")) }
    Ok(key.into())
}

// ---------------------------------------------------------------- writer units and records

// ---------------------------------------------------------------- native writes

fn s(v: &str) -> Value { Value::String(v.into()) }
/// The shared native write transaction (crate::db::Tx): one commit classification for every
/// write path (native-ingestion.md:48), and no ROLLBACK after an acknowledged commit.
use crate::db::Tx;

/// Reads through either the database or an open transaction (which sees its own uncommitted writes).
pub(crate) trait Reader { fn rq(&self, query: &str, params: Vec<(&str, Value)>) -> Result<Vec<Vec<J>>, String>; }
impl Reader for Db { fn rq(&self, query: &str, params: Vec<(&str, Value)>) -> Result<Vec<Vec<J>>, String> { self.q(query, params) } }
impl Reader for Tx<'_> { fn rq(&self, query: &str, params: Vec<(&str, Value)>) -> Result<Vec<Vec<J>>, String> { self.q(query, params) } }

/// Admission without writes: parse and extract one local original exactly as admit_one would
/// (same parser, same record builder) and report whether it would admit. Used by reset_knowledge
/// to refuse before clearing anything when a selected source would fail (watchdog #18).
pub(crate) fn preflight(db: &Db, key: &str, raw: &[u8]) -> Result<usize, String> {
    Ok(crate::bundle::source(&db.authority, key, &parser_key(db, key)?, raw, false)?.position.num_rows())
}

fn unchanged_row(key: &str, count: i64, restored: usize) -> J {
    let mut row = json!({"key": key, "status": "unchanged", "count": count});
    if restored > 0 { row["repaired_relations"] = json!(restored) }
    row
}

/// One source: emit its observation and write its touch-0 KPs in one native transaction.
pub(crate) fn admit_one(db: &Db, key: &str, raw: &[u8], reference: Option<&str>) -> Result<J, String> {
    let version = format!("sha256:{}", sha_hex(raw));
    let native_id = identity(&db.authority,key,&version,"native","source");
    let parser = crate::bundle::check()?;
    let parse_as = parser_key(db, key)?;
    if let Some(storage) = crate::bundle::elsewhere() {
        let Some(write) = crate::bundle::location_write(&storage)? else {
            return crate::bundle::to_storage(&storage, &crate::bundle::source(&db.authority, key, &parse_as, raw, reference.is_some())?)
        };
        // The storage's own tool reads the original: it gets where it is, not what was read here.
        let remote = db.config(&format!("remote:{key}"))?.and_then(|m| m["url"].as_str().map(str::to_string));
        let address = match remote.filter(|_| key.starts_with("remote/")) {
            Some(url) => url,
            None => bound_root(db).map_err(|f| f.message)?.join(key).to_str().ok_or("the path is not UTF-8")?.to_string(),
        };
        return crate::bundle::send_location(&storage, &db.binding, write, key, &address)
    }
    // The receipt commits with the rows it describes, so a receipt for these bytes and a complete
    // observation by this parser under these settings mean the work is done. Damage is maintenance's to find.
    let receipt = db.q("MATCH (r:JReceipt {sourceKey:$k}) RETURN r.version,r.count", vec![("k", s(key))])?;
    let held = db.q("MATCH (n:JNative {id:$id}) RETURN n.payload", vec![("id", s(&native_id))])?;
    if let (Some(r), Some(h)) = (receipt.first().filter(|r| r[0].as_str() == Some(version.as_str())), held.first()) {
        let meta = crate::values::decode(&h[0], None).map_err(str::to_string)?;
        if meta["extractor"] == parser.as_str() && meta["completion"] == "complete" { return Ok(unchanged_row(key, r[1].as_i64().unwrap_or(0), 0)) }
    }
    let source = crate::bundle::source(&db.authority, key, &parse_as, raw, reference.is_some())?;
    let n = source.position.num_rows();
    crate::maintain::add_columns(db)?;
    // The observation, its KPs and the retirement of what they replace share one transaction.
    let tx=db.begin()?;
    let live = live_accepted(&tx, key)?;
    let kept = replace(&tx, key, &version, &native_id)?;
    tx.insert(std::slice::from_ref(&source), &kept)?;
    restore(&tx, &source, &kept)?;
    // A changed source: its earlier version stops being current in this same transaction.
    let mut retired = if receipt.first().is_some_and(|r| r[0].as_str() != Some(version.as_str())) {
        crate::maintain::reconcile_versions(&tx, Some(std::slice::from_ref(&key.to_string())))?.pop()
    } else { None };
    // Then the discoveries that another parser or other settings left without a current position.
    let mut carried = crate::maintain::carry(&tx, Some(std::slice::from_ref(&source.key)), false)?;
    if let Some(r) = &mut retired {
        carried.extend(crate::maintain::carry(&tx, Some(std::slice::from_ref(&source.key)), true)?);
        let still = crate::maintain::uncarried(&tx, Some(std::slice::from_ref(&source.key)), true)?;
        if let Some(left) = r["unresolved"].as_array_mut() { left.retain(|x| still.iter().any(|s| s[0] == x["id"]) || !carried.iter().any(|c| c["from"] == x["id"])) }
    }
    let still = live_accepted(&tx, key)?;
    // source_key is the finding position's own source (as in rescan's unresolved_findings); the
    // re-admitted source that retired the endpoint is named in the reason.
    let moved = |id: &J| kept.contains_key(id.as_str().unwrap_or("")) || carried.iter().chain(retired.iter().flat_map(|r| r["rebound"].as_array().into_iter().flatten())).any(|m| m["from"] == *id);
    let notes: Vec<J> = live.into_iter().filter(|e| !still.contains(e) && !moved(&e[0])).map(|e| json!({"id": e[0], "source_key": e[3],
        "relation": {"predicate": e[2], "target": e[1]}, "status": "endpoint_inactive",
        "reason": format!("accepted relation endpoint retired by re-admission of changed source {key}; the finding and its relation stay recorded (history), not reattached"),
        "action": "Re-submit the finding against the new position through enrich_ladybug after verifying it still holds."})).collect();
    { let _span=tracing::info_span!("kp_commit",source=key).entered(); tx.commit()?; }
    let mut row = json!({"key":key,"status":"admitted","count":n,"removed":0});
    if !notes.is_empty() { row["unresolved_findings"] = json!(notes) }
    if !carried.is_empty() { row["carried_findings"] = json!(carried) }
    if let Some(r) = retired {
        row["removed"] = r["retired"].clone();
        for (to, from) in [("superseded_findings", "unresolved"), ("rebound_findings", "rebound")] {
            if r[from].as_array().is_some_and(|x| !x.is_empty()) { row[to] = r[from].clone() }
        }
    }
    Ok(row)
}

/// Clears what the database holds of these exact bytes (another parser or other settings), as disposable:
/// touch 0 and 1 are made again. Positions carrying an accepted discovery stay, inactive, and are returned.
fn replace(tx: &Tx, key: &str, version: &str, native_id: &str) -> Result<jitk_ladybug_writer::Kept, String> {
    let p = || vec![("k", s(key)), ("v", s(version))];
    tx.q("MATCH (c:JNativeChunk) WHERE c.observationId=$id DELETE c", vec![("id", s(native_id))])?;
    tx.q("MATCH (n:JNative {id:$id}) DELETE n", vec![("id", s(native_id))])?;
    tx.q("MATCH (r:JReceipt {sourceKey:$k}) DELETE r", vec![("k", s(key))])?;
    tx.q("MATCH (n:JItem) WHERE n.sourceKey=$k AND n.version=$v SET n.active=false", p())?;
    tx.q("MATCH (n:JItem) WHERE n.sourceKey=$k AND n.version=$v AND n.touch<2 AND NOT EXISTS { MATCH (n)-[e:JEdge]-() WHERE e.origin='accepted-discovery' } DETACH DELETE n", p())?;
    // Between kept positions only: every other edge went with its position.
    tx.q("MATCH (n:JItem)-[e:JEdge]->(m:JItem) WHERE n.sourceKey=$k AND n.version=$v AND m.sourceKey=$k AND e.origin IN ['native-parser','deterministic-enrichment'] DELETE e", p())?;
    let text = |v: &J| v.as_str().map(str::to_string);
    Ok(tx.q("MATCH (n:JItem) WHERE n.sourceKey=$k AND n.version=$v RETURN n.id,n.spanHash,n.lexical", p())?.iter()
        .filter_map(|r| Some((text(&r[0])?, (text(&r[1]), text(&r[2]))))).collect())
}

/// Kept positions the parser made again are current again; `maintain::carry` sees to the discoveries on the others.
fn restore(tx: &Tx, source: &jitk_knowledge_writer::Source, kept: &jitk_ladybug_writer::Kept) -> Result<(), String> {
    for id in source.ids().filter(|id| kept.contains_key(*id)) {
        tx.q("MATCH (n:JItem {id:$id}) SET n.active=true", vec![("id", s(id))])?;
        crate::maintain::seal(tx, id)?;
    }
    Ok(())
}

/// A source row for an admission error: an unacknowledged commit is "unknown" (the write may
/// have applied; reconcile before retry), every other error is a known failure.
pub(crate) fn error_row(key: &str, e: String) -> J {
    json!({"key": key, "status": if crate::db::is_uncertain(&e) { "unknown" } else { "failed" }, "error": e})
}

/// Accepted intelligence relations (origin accepted-discovery) touching this source whose two
/// endpoints are both active, as [subject, target, predicate, subject source key]. admit_one reads this before and
/// after a re-admission: a relation that drops out had an endpoint retired. Such relations are
/// history and are never removed (GA1 retires only native-parser and deterministic-enrichment
/// edges); the scan reports each in the `unresolved_findings` shape rescan already uses.
fn live_accepted(tx: &Tx, key: &str) -> Result<Vec<J>, String> {
    let rows = tx.q("MATCH (a:JItem)-[e:JEdge]->(b:JItem) WHERE e.origin='accepted-discovery' AND (a.sourceKey=$k OR b.sourceKey=$k) AND a.active=true AND b.active=true \
        RETURN a.id, b.id, e.predicate, a.sourceKey", vec![("k", s(key))])?;
    Ok(rows.into_iter().map(|r| json!(r)).collect())
}

/// The retired-endpoint notes admit_one put on each source row, collected for the scan receipt.
pub(crate) fn retired_notes(rows: &[J]) -> Vec<J> {
    rows.iter().flat_map(|r| r["unresolved_findings"].as_array().cloned().unwrap_or_default()).collect()
}

// ---------------------------------------------------------------- observed cross-source links

/// Kit.observed_link: a relative Markdown link to an admitted local source.
/// The key of the source a link names. A web address, and a link inside a web document (`address`: its
/// own), name the key that address is registered under; other links name a file below the root.
fn link_target(root: &Path, key: &str, address: Option<&str>, href: &str) -> Option<String> {
    if href.is_empty() || href.starts_with('#') { return None }
    if href.contains("://") { return crate::text::remote_key(href.split('#').next()?) }
    if key.starts_with("remote/") { return crate::text::remote_key(url::Url::parse(address?).ok()?.join(href.split('#').next()?).ok()?.as_str()) }
    let rel = Path::new(key).parent().unwrap_or(Path::new("")).join(href.split('#').next().unwrap_or(""));
    let p = normalize(&root.join(rel));
    p.strip_prefix(root).ok().map(|x| x.to_string_lossy().replace('\\', "/"))
}
fn normalize(p: &Path) -> PathBuf {
    let p = p.canonicalize().unwrap_or_else(|_| p.to_path_buf());
    let mut out = PathBuf::new();
    for c in p.components() { match c { std::path::Component::ParentDir => { out.pop(); } std::path::Component::CurDir => {} x => out.push(x) } }
    out
}

/// Kit.link_sources restricted to the sources admitted by this request; targets are resolved
/// against recorded receipts (no re-reading or hashing of unrelated originals, spec §3.5).
/// `scoped`: only links from `keys`, plus links other sources had to a version of `keys` that was
/// replaced; the whole-database state record is neither used nor written. Returns the links written.
pub(crate) fn link_admitted(db: &Db, root: &Path, keys: &[String], scoped: bool) -> Result<usize, String> {
    crate::ops::injected("observed_links")?;
    if keys.is_empty() { return Ok(0) }
    const STALE: &str = "MATCH (a:JItem)-[e:JEdge]->(b:JItem) WHERE e.origin='native-parser' AND e.predicate='links_to' AND a.active<>b.active";
    let live = |tx: &Tx| tx.q("MATCH (a:JItem)-[e:JEdge]->(b:JItem) WHERE e.origin='native-parser' AND e.predicate='links_to' AND e.qualification='observed' AND a.active=true AND b.active=true RETURN e.edgeKey", vec![])
        .map(|rows| rows.into_iter().filter_map(|r| r[0].as_str().map(str::to_string)).collect::<HashSet<_>>());
    if scoped {
        let list = |k: &[String]| Value::List(T::String, k.iter().map(|x| s(x)).collect());
        let tx = db.begin()?;
        let mut from = keys.to_vec();
        from.extend(tx.q(&format!("{STALE} AND a.active=true AND b.sourceKey IN $k AND NOT a.sourceKey IN $k RETURN DISTINCT a.sourceKey"), vec![("k", list(keys))])?
            .into_iter().filter_map(|r| r[0].as_str().map(str::to_string)));
        let stale = tx.q(&format!("{STALE} AND (a.sourceKey IN $k OR b.sourceKey IN $k) RETURN count(e)"), vec![("k", list(keys))])?[0][0].as_i64().unwrap_or(0);
        if stale > 0 { tx.q(&format!("{STALE} AND (a.sourceKey IN $k OR b.sourceKey IN $k) DELETE e"), vec![("k", list(keys))])?; }
        let had = live(&tx)?;
        let (updates, mut edges) = link_plan(&tx, &db.authority, root, &from, true)?;
        edges.retain(|e| !had.contains(&sha(&dump(e))));
        // Nothing to write: a repeat over an unchanged selection leaves the store as it is.
        if edges.is_empty() && stale == 0 { return Ok(0) }
        link_write(&tx, &updates, &edges)?;
        tx.commit()?;
        return Ok(edges.len())
    }
    // Planning decodes every linking source's observation. When everything it reads and writes is as
    // the last completed pass left it, that pass's result still holds.
    let before = link_state(db, root)?;
    let stored = db.rq("MATCH (n:JConfig {id:'links'}) RETURN n.value", vec![])?.first().and_then(|r| crate::values::decode(&r[0], None).ok());
    if stored.is_some_and(|s| s["state"] == json!(before)) { return Ok(0) }
    let tx = db.begin()?;
    let had = live(&tx)?;
    tx.q(&format!("{STALE} DELETE e"), vec![])?;
    let (updates, edges) = link_plan(&tx, &db.authority, root, keys, false)?;
    link_write(&tx, &updates, &edges)?;
    // Read inside the transaction, so the state recorded is the one this pass commits.
    let state = link_state(&tx, root)?;
    tx.q("MERGE (n:JConfig {id:'links'}) SET n.value=$v", vec![("v", value_list(encode(&json!({"state": state, "edges": edges.len()}))))])?;
    tx.commit()?;
    Ok(edges.iter().filter(|e| !had.contains(&sha(&dump(e)))).count())
}

/// Fingerprint of what link planning reads (parser pin, root, admitted versions, linking positions)
/// and writes (their records and the observed link edges).
fn link_state(db: &impl Reader, root: &Path) -> Result<String, String> {
    let mut parts = vec![PARSER.to_string(), root.display().to_string()];
    for q in ["MATCH (r:JReceipt) RETURN r.sourceKey,r.version",
              "MATCH (n:JItem) WHERE n.active=true AND n.hasLink=true RETURN n.id,n.version,n.unitKey,n.nativeId,n.record",
              "MATCH (a:JItem)-[e:JEdge]->(b:JItem) WHERE e.origin='native-parser' AND e.predicate='links_to' RETURN a.id,b.id,e.edgeKey,e.qualification,e.sourceVersion,e.data"] {
        let mut rows: Vec<String> = db.rq(q, vec![])?.into_iter().map(|r| serde_json::to_string(&r).expect("json")).collect();
        rows.sort();
        parts.push(rows.len().to_string());
        parts.extend(rows);
    }
    Ok(sha(&parts.join("\n")))
}

type LinkPlan = (Vec<(String, J)>, Vec<J>);

/// Observed links of the given sources, read through `r` (the database or an open transaction).
/// `only`: links from `keys` alone; otherwise links from every admitted source.
fn link_plan(r: &impl Reader, authority: &str, root: &Path, keys: &[String], only: bool) -> Result<LinkPlan, String> {
    if keys.is_empty() { return Ok((vec![], vec![])) }
    let db = r;
    let roots: HashMap<String, String> = db.rq("MATCH (r:JReceipt) RETURN r.sourceKey,r.version", vec![])?.into_iter()
        .filter_map(|r| Some((r[0].as_str()?.to_string(), r[1].as_str()?.to_string())))
        .map(|(k, v)| { let id = identity(authority, &k, &v, "source", "source"); (k, id) }).collect();
    let addresses: HashMap<String, String> = db.rq("MATCH (c:JConfig) WHERE c.id STARTS WITH 'remote:' RETURN c.id,c.value", vec![])?.into_iter()
        .filter_map(|r| Some((r[0].as_str()?.strip_prefix("remote:")?.to_string(), crate::values::decode(&r[1], None).ok()?["url"].as_str()?.to_string()))).collect();
    // Linked events only (ids and coordinates): the source text is not repeated per row. Before,
    // every row carried its whole source text, which filled the native buffer pool on a
    // 146-file Markdown corpus at 256 MB (LESSONS:51-52: bound transient allocation).
    let rows = db.rq("MATCH (n:JItem) WHERE n.active=true AND n.hasLink=true RETURN n.id,n.sourceKey,n.version,n.unitKey,n.nativeId,n.record ORDER BY n.sourceKey,n.version", vec![])?;
    let rows: Vec<Vec<J>> = if only { rows.into_iter().filter(|r| r[1].as_str().is_some_and(|k| keys.iter().any(|x| x == k))).collect() } else { rows };
    // Keys that still have an edge. A re-admitted link target retires the old edge; its key must
    // not stay on the record (the previous writer removed obsolete link relations).
    let linked: Vec<Value> = rows.iter().filter_map(|r| r[0].as_str()).map(s).collect();
    let live: HashSet<(String, String)> = if linked.is_empty() { HashSet::new() } else {
        db.rq("MATCH (a:JItem)-[e:JEdge]->() WHERE a.id IN $ids RETURN a.id,e.edgeKey", vec![("ids", Value::List(T::String, linked))])?.into_iter()
            .filter_map(|r| Some((r[0].as_str()?.to_string(), r[1].as_str()?.to_string()))).collect()
    };
    let mut edges = vec![]; let mut updates = vec![];
    // Rows are ordered by source. Observations are loaded for a few sources at a time, decoded on as
    // many threads, then dropped before the next group (bounded memory, as before, times the group).
    let groups: Vec<&[Vec<J>]> = rows.chunk_by(|a, b| a[1] == b[1] && a[2] == b[2]).collect();
    let width = std::thread::available_parallelism().map_or(1, |n| n.get()).min(4);
    for batch in groups.chunks(width) {
        let mut loaded = vec![];
        for g in batch {
            let (key, version, native) = (g[0][1].as_str().unwrap_or(""), g[0][2].as_str().unwrap_or(""), g[0][4].as_str().unwrap_or(""));
            let text = db.rq("MATCH (s:JNative {id:$id}) RETURN s.sourceText", vec![("id", s(native))])?
                .first().and_then(|t| t[0].as_str().map(str::to_string));
            loaded.push((observation_parts(db, authority, key, version)?, text));
        }
        let decoded: Vec<Result<J, String>> = std::thread::scope(|scope| {
            let jobs: Vec<_> = loaded.into_iter().map(|(parts, text)| scope.spawn(move ||
                crate::values::decode(&J::Array(parts), text.as_deref()).map_err(str::to_string))).collect();
            jobs.into_iter().map(|j| j.join().unwrap_or_else(|_| Err("observation decode failed".into()))).collect()
        });
        for (g, obs) in batch.iter().zip(decoded) {
            let obs = obs?;
            for r in *g {
                let (id, key, version, unit) = (r[0].as_str().unwrap_or(""), r[1].as_str().unwrap_or(""), r[2].as_str().unwrap_or(""), r[3].as_str().unwrap_or(""));
                // The event's native dest_url, read from the recorded observation chunk rows.
                // A Docling item states its own link; a node of the universal bundle's document can state several.
                let at = |seq: usize, path: String| obs["payload"][seq]["payload"].pointer(&path);
                let hrefs: Vec<&str> = if let Some(i) = unit.strip_prefix("node/") {
                    at(0, format!("/document/nodes/{i}/annotations")).and_then(J::as_array).into_iter().flatten().filter_map(|a| a["kind"]["url"].as_str()).collect()
                } else {
                    let Some(seq) = unit.split('/').next().and_then(|x| x.parse().ok()) else { continue };
                    at(seq, unit.split_once("/docling/").map_or("/event/Start/Link/dest_url".into(), |(_, i)| format!("/document/{i}/hyperlink"))).and_then(J::as_str).into_iter().collect()
                };
                let mut keys: Vec<String> = vec![];
                for href in hrefs {
                    let Some(target) = link_target(root, key, addresses.get(key).map(String::as_str), href).and_then(|t| roots.get(&t)) else { continue };
                    let e = json!({"subject": id, "target": target, "predicate": "links_to", "origin": "native-parser", "qualification": "observed",
                        "evidence": {"href": href, "source_version": version}});
                    let k = sha(&dump(&e));
                    if !keys.contains(&k) { keys.push(k); edges.push(e); }
                }
                if keys.is_empty() { continue }
                // Preserve existing findings and proximity when an earlier identity is reactivated.
                let mut ext = if r[5].is_null() { json!({"proximity": {"status": "unknown"}, "findings": [], "relation_keys": []}) } else { crate::values::decode(&r[5], None).map_err(str::to_string)? };
                let relation_keys = ext["relation_keys"].as_array_mut().ok_or("invalid relation_keys in existing record")?;
                relation_keys.retain(|v| v.as_str().is_some_and(|v| keys.iter().any(|k| k == v) || live.contains(&(id.to_string(), v.to_string()))));
                for k in keys { if !relation_keys.iter().any(|v| v.as_str() == Some(k.as_str())) { relation_keys.push(json!(k)); } }
                updates.push((id.to_string(), ext));
            }
        }
    }
    Ok((updates, edges))
}

fn link_write(tx: &Tx, updates: &[(String, J)], edges: &[J]) -> Result<(), String> {
    if edges.is_empty() { return Ok(()) }
    let ut = T::Struct { fields: vec![("id".into(), T::String), ("r".into(), T::List { child_type: Box::new(value_type()) })] };
    let urows: Vec<Value> = updates.iter().map(|(id, ext)| Value::Struct(vec![("id".into(), s(id)), ("r".into(), value_list(encode(ext)))])).collect();
    for part in urows.chunks(BATCH) { tx.q("UNWIND $rows AS x MATCH (n:JItem {id:x.id}) SET n.record=x.r", vec![("rows", Value::List(ut.clone(), part.to_vec()))])?; }
    let et = T::Struct { fields: vec![("s".into(), T::String), ("t".into(), T::String), ("k".into(), T::String), ("v".into(), T::String), ("d".into(), T::List { child_type: Box::new(value_type()) })] };
    let erows: Vec<Value> = edges.iter().map(|e| Value::Struct(vec![("s".into(), s(e["subject"].as_str().unwrap())), ("t".into(), s(e["target"].as_str().unwrap())),
        ("k".into(), s(&sha(&dump(e)))), ("v".into(), s(e["evidence"]["source_version"].as_str().unwrap())),
        ("d".into(), value_list(encode(&json!({"evidence": {"href": e["evidence"]["href"]}}))))])).collect();
    for part in erows.chunks(BATCH) {
        tx.q("UNWIND $rows AS x MATCH (a:JItem {id:x.s}),(b:JItem {id:x.t}) MERGE (a)-[e:JEdge {edgeKey:x.k}]->(b) SET e.predicate='links_to',e.origin='native-parser',e.qualification='observed',e.sourceVersion=x.v,e.data=x.d",
            vec![("rows", Value::List(et.clone(), part.to_vec()))])?;
    }
    Ok(())
}

/// The stored observation of one source version, decoded from its chunk rows (link_plan reads
/// each source once and looks up every Link Start event's dest_url in it).
fn observation_parts(db: &impl Reader, authority: &str, key: &str, version: &str) -> Result<Vec<J>, String> {
    let oid = identity(authority, key, version, "native", "source");
    let parts = db.rq("MATCH (c:JNativeChunk) WHERE c.observationId=$o AND c.payload IS NOT NULL RETURN c.payload ORDER BY c.ordinal", vec![("o", s(&oid))])?;
    Ok(parts.into_iter().flat_map(|r| r[0].as_array().cloned().unwrap_or_default()).collect())
}

/// Query function bound to one open transaction (lets a caller's own staged reads and writes join it).
pub(crate) type TxQuery<'a> = &'a dyn Fn(&str, Vec<(&str, Value)>) -> Result<Vec<Vec<J>>, String>;

/// reset_knowledge's destructive part in ONE native transaction (watchdog #19): `pre` (the
/// caller's capture and clear), re-admission of every selected local original (ingest mode,
/// exactly as scan admits local sources: `admit_one(.., None)`), the observed links, then `post`
/// (the caller's reattachment). Any failure (read, parse, extraction, write, link, reattach)
/// returns Err and the dropped transaction rolls everything back, the clear included: no
/// destructive partial rebuild is ever published.
pub(crate) fn rebuild(db: &Db, root: Option<&Path>, originals: &[crate::reset::Original], pre: &mut dyn FnMut(TxQuery) -> Result<J, String>,
                      post: &mut dyn FnMut(TxQuery) -> Result<J, String>) -> Result<(J, J, J), String> {
    crate::maintain::add_columns(db)?;
    let tx = db.begin()?;
    let q = |query: &str, params: Vec<(&str, Value)>| tx.q(query, params);
    let before = pre(&q)?;
    let mut sources = vec![]; let mut admitted = 0usize;
    // Originals were read before the transaction (reset::originals).
    crate::bundle::check()?;
    if crate::bundle::elsewhere().is_some() { return Err("unsupported_operation: reset rebuilds this Ladybug database, and JITK_STORAGE sends scans elsewhere".into()) }
    let (mut made, mut kept) = (vec![], jitk_ladybug_writer::Kept::new());
    for (key, raw, reference) in originals {
        let version = format!("sha256:{}", sha_hex(raw));
        made.push(crate::bundle::source(&db.authority, key, &parser_key(db, key)?, raw, reference.is_some()).map_err(|e| format!("{key}: {e}"))?);
        kept.extend(replace(&tx, key, &version, &identity(&db.authority, key, &version, "native", "source"))?);
    }
    // All sources in one write: Ladybug 0.23.1 leaves a table's key index broken, also after a restart,
    // when a transaction that loaded the same table twice is rolled back.
    tx.insert(&made, &kept)?;
    for source in &made {
        restore(&tx, source, &kept)?;
        let n = source.position.num_rows();
        admitted += n;
        sources.push(json!({"key": source.key, "status": "admitted", "count": n}));
    }
    // A retained discovery is reattached by its position's author hash, which the bundle leaves to touch 1.
    for r in tx.q("MATCH (f:JRetainedFinding),(n:JItem) WHERE n.id=f.item AND n.authorHash IS NULL RETURN DISTINCT n.id", vec![])? {
        crate::maintain::seal(&tx, r[0].as_str().unwrap_or(""))?;
    }
    // Observed links are materialized for local sources (remote cross-document links are not, as in scan).
    let local: Vec<String> = originals.iter().map(|o| o.0.clone()).filter(|k| !k.starts_with("remote/")).collect();
    let (updates, edges) = match root { Some(r) => link_plan(&tx, &db.authority, r, &local, false)?, None => (vec![], vec![]) };
    link_write(&tx, &updates, &edges)?;
    let after = post(&q)?;
    tx.commit()?;
    Ok((before, json!({"sources": sources, "sources_completed": originals.len(), "admitted": admitted, "observed_links": edges.len(), "failures": [],
        "transaction": "one native transaction: capture, clear, re-admission, links and reattachment"}), after))
}

// ---------------------------------------------------------------- public operation

/// Whether a source was handed to another storage's tool, which reports no position count here.
pub(crate) fn handed_over(rows: &[J]) -> bool { rows.iter().any(|r| r["status"] == "admitted" && r["written_to"].is_string()) }

pub(crate) fn bound_root(db: &Db) -> Result<PathBuf, Fault> {
    let scope = db.config("scope").map_err(|e| fault("native_error", e))?.ok_or_else(|| fault("invalid_scope", "Database has no native scope binding"))?;
    PathBuf::from(scope["root"].as_str().ok_or_else(|| fault("invalid_scope", "Scope binding lacks a root"))?).canonicalize().map_err(|_| fault("source_inaccessible", "Bound source root is unavailable"))
}

/// Where each explicit local selection points now; an alias can be retargeted while a scan waits.
pub(crate) fn selected_targets(db: &Db, a: &J) -> Vec<Option<PathBuf>> {
    let Ok(root) = bound_root(db) else { return vec![] };
    a["sources"].as_array().into_iter().flatten().filter_map(J::as_str).filter(|s| !crate::resolve::is_remote(s))
        .map(|s| s.strip_prefix("file://").unwrap_or(s))
        .map(|s| if Path::new(s).is_absolute() { PathBuf::from(s) } else { root.join(s) }.canonicalize().ok()).collect()
}

/// Kit.files: regular files below a selection, sorted, no symlinks, no .git.
fn files(root: &Path, p: &Path) -> Vec<PathBuf> {
    if p.is_file() { return vec![p.to_path_buf()] }
    let mut out = vec![];
    let mut stack = vec![p.to_path_buf()];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
            let path = e.path();
            let Ok(ft) = e.file_type() else { continue };
            if ft.is_symlink() { continue }
            if path.strip_prefix(root).map_or(true, |r| r.components().any(|c| c.as_os_str() == ".git")) { continue }
            if ft.is_dir() { stack.push(path) } else if ft.is_file() { out.push(path) }
        }
    }
    out.sort();
    out
}

/// scan_ladybug for local sources (Touch 0 admission).
pub fn scan(db: &Db, a: &J) -> Done {
    let selections: Vec<String> = a["sources"].as_array().map(|x| x.iter().filter_map(|v| v.as_str().map(str::to_string)).collect()).unwrap_or_else(|| vec![".".into()]);
    // Explicit remote sources (ingest or reference mode): crate::remote, same admission writer.
    // Any other scheme goes the same way and gets the generic login hand-off.
    if selections.iter().any(|x| crate::resolve::is_remote(x)) { return crate::remote::scan(db, a, &selections) }
    if a["source_mode"] == "reference" { return Err(fault("invalid_input", "Reference mode requires explicit remote sources")) }
    let root = bound_root(db)?;
    let (mut keys, mut dirs) = (vec![], vec![]);
    for sel in &selections {
        let sel = sel.strip_prefix("file://").unwrap_or(sel);
        let p = if Path::new(sel).is_absolute() { PathBuf::from(sel) } else { root.join(sel) };
        let p = p.canonicalize().map_err(|_| fault("source_inaccessible", "Selected source is absent"))?;
        let rel = p.strip_prefix(&root).map_err(|_| fault("invalid_scope", format!("Source escapes bound project: {} is outside this database's source root {}. Place the file under that root, or create a database for its folder with native_create_database_ladybug {{name, root: <folder>, confirm: true}}", p.display(), root.display())))?;
        let key = if rel.as_os_str().is_empty() { ".".to_string() } else { rel.to_string_lossy().replace('\\', "/") };
        if keys.contains(&key) { return Err(fault("invalid_input", "Duplicate source locator")) }
        if p.is_dir() && key != "." { dirs.push(key.clone()) }
        keys.push(key);
    }
    if keys.iter().any(|k| dirs.iter().any(|d| d != k && (k.starts_with(&format!("{d}/")) || d == "."))) || (keys.len() > 1 && keys.iter().any(|k| k == ".")) {
        return Err(fault("invalid_input", "Overlapping source selections"));
    }
    let mut rows = vec![];
    let mut admitted_keys = vec![];
    for key in &keys {
        let sel = if key == "." { root.clone() } else { root.join(key) };
        // The store's own files are never sources, even when the source root contains the database.
        let own = db.path.canonicalize().unwrap_or_else(|_| db.path.clone()).into_os_string();
        // Exactly the database and the engine's sidecars (lock, wal, shadow, tmp); a sibling source that
        // merely shares the prefix is still a source.
        let is_own = |p: &Path| p.as_os_str().as_encoded_bytes().strip_prefix(own.as_encoded_bytes()).is_some_and(|rest| rest.is_empty()
            || [".lock", ".wal", ".shadow", ".tmp"].iter().any(|s| rest.strip_prefix(s.as_bytes()).is_some_and(|more| more.is_empty() || more[0] == b'.')));
        for p in files(&root, &sel).into_iter().filter(|p| !is_own(p)) {
            let k = p.strip_prefix(&root).unwrap().to_string_lossy().replace('\\', "/");
            let r = match std::fs::read(&p) {
                // Stopped by the caller or by shutdown: sources already admitted stay, the rest is named.
                _ if crate::touch1::stopping() => json!({"key": k, "status": "failed", "error": "cancelled: a stop was requested before this source was admitted"}),
                // A local file whose key is a registered remote source would replace that source.
                _ if k.starts_with("remote/") && db.config(&format!("remote:{k}")).map_err(|e| fault("native_error", e))?.is_some() =>
                    json!({"key": k, "status": "failed", "error": "version_conflict: this key is a registered remote source; a local file never replaces it"}),
                Ok(raw) => admit_one(db, &k, &raw, None).unwrap_or_else(|e| error_row(&k, e)),
                Err(e) => json!({"key": k, "status": "failed", "error": e.to_string()}),
            };
            if r["status"] == "admitted" || r["status"] == "unchanged" { admitted_keys.push(k.clone()) }
            rows.push(r);
        }
    }
    // Sources are committed one by one above. A failure in a later step must not turn the run
    // into `failed` with no receipt: the receipt reports what was committed, and the failed step
    // is a failure entry that makes the outcome partial (never report failed after work committed).
    // A source an earlier release scanned after its upgrade is unchanged now, and its discoveries may still wait.
    let carried = crate::maintain::carry_all(db, Some(&admitted_keys));
    let step_failures: Vec<J> = carried.as_ref().err().map(|e| error_row("accepted discoveries", e.clone())).into_iter().collect();
    let carried = carried.unwrap_or_default();
    // Observed cross-source link reconciliation is owned by maintenance.
    let links = 0usize;
    // `removed` comes from each admission's own transaction (Admitted.removed): no count is read
    // back after the commits (native-ingestion.md:48).
    let mut failures: Vec<J> = rows.iter().filter(|r| r["status"] == "failed" || r["status"] == "unknown").cloned().collect();
    failures.extend(step_failures);
    let unknown = failures.iter().any(|f| f["status"] == "unknown");
    let admitted: i64 = rows.iter().filter(|r| r["status"] == "admitted").map(|r| r["count"].as_i64().unwrap_or(0)).sum();
    let emitted = rows.iter().filter(|r| r["status"] == "admitted").count();
    let removed: i64 = rows.iter().filter(|r| r["status"] == "admitted").map(|r| r["removed"].as_i64().unwrap_or(0)).sum();
    let handed = handed_over(&rows);
    let mut receipt = Map::new();
    for (k, v) in [("emitted", json!(emitted)), ("admitted", json!(admitted)), ("sources_completed", json!(rows.iter().filter(|r| r["status"] != "failed" && r["status"] != "unknown").count())),
        ("failures", json!(failures)), ("sources", json!(rows)), ("changed", json!(emitted)),
        ("unchanged", json!(rows.iter().filter(|r| r["status"] == "unchanged").count())), ("removed", json!(removed)),
        ("completion", json!(failures.is_empty())), ("observed_links", json!(links))] { receipt.insert(k.into(), v); }
    if !carried.is_empty() { receipt.insert("carried_findings".into(), json!(carried)); }
    // Accepted findings whose endpoint this scan retired (admit_one notes them per source).
    let retired = retired_notes(&rows);
    let unresolved = !retired.is_empty();
    if unresolved { receipt.insert("unresolved_findings".into(), json!(retired)); }
    // Outcome rule shared by scan, remote scan and rescan: a non-empty `unresolved_findings` makes a
    // run that would be completed/no_op `partial`. Unreconciled accepted findings are unfinished
    // source-change work (docs/operational-mcp-template.md:77-78 "Reconcile accepted findings on
    // verified evidence" / "Do not label partially completed work successful"; contracts/
    // mcp-operations.md:75 "Return explicit partial/unknown state, never fabricate successful data").
    // An unacknowledged write makes the whole result unknown (mcp-operations.md:13 "An uncertain
    // mutation requires reconciliation before retry"; :75 `unknown_outcome`); the receipt still
    // reports every acknowledged source.
    let outcome = if unknown { "unknown" } else if !failures.is_empty() || unresolved { "partial" } else if admitted == 0 && removed == 0 && carried.is_empty() && !handed {
        "no_op" } else { "completed" };
    Ok((outcome, json!({"receipt": receipt})))
}

#[cfg(test)]
#[path = "writer_acceptance.rs"]
mod acceptance;

#[cfg(test)]
mod tests {
    use super::*;
    use lbug::Connection;
    #[test]
    // Exercise real parser, native storage and writer stages with a unique source marker.
    // Verify native digest and active KP linkage in an isolated database. This is not
    // a public MCP retrieval test or proof of every individual position field.
    fn breadcrumb_docling_to_native_to_kp() {
        let _ = tracing_subscriber::fmt().with_env_filter(tracing_subscriber::EnvFilter::from_default_env()).with_test_writer().with_span_events(tracing_subscriber::fmt::format::FmtSpan::NEW | tracing_subscriber::fmt::format::FmtSpan::CLOSE).try_init();
        let dir = std::env::temp_dir().join(format!("jitk-breadcrumb-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("breadcrumb.lbdb");
        { let d = Database::new(&path, lbug::SystemConfig::default()).unwrap(); let conn = Connection::new(&d).unwrap(); create_schema(&conn, "breadcrumb", dir.to_str().unwrap()); }
        let db = Db::open(&path, false, false).unwrap();
        let raw = b"# Breadcrumb\n\nUnique breadcrumb 94721.";
        let key = "breadcrumb.md";
        let version = format!("sha256:{}", sha_hex(raw));
        // ORT: invoke the actual admission entry point, not individually assembled stages.
        let receipt = admit_one(&db, key, raw, None).unwrap();
        tracing::info!(receipt = %receipt, "ORT admission receipt");
        let counts = || db.q("MATCH (n:JItem) WHERE n.sourceKey=$k RETURN count(n)", vec![("k",s(key))]).unwrap()[0][0].clone();
        let edge_counts = || db.q("MATCH (a:JItem)-[e:JEdge]->(b:JItem) WHERE a.sourceKey=$k AND b.sourceKey=$k RETURN count(e)", vec![("k",s(key))]).unwrap()[0][0].clone();
        let initial = (counts(), edge_counts());
        for _ in 0..3 {
            admit_one(&db,key,raw,None).unwrap();
            assert_eq!((counts(),edge_counts()),initial,"duplicate admission changed position or edge count");
        }
        tracing::info!(positions=%initial.0,edges=%initial.1,"ORT four admissions without duplicates");
        let native_id = identity(&db.authority, key, &version, "native", "source");
        crate::enrich::observation(&db, &native_id).unwrap(); // decodes, and its digest is right
        let rows = db.q("MATCH (n:JItem) WHERE n.sourceKey=$k AND n.touch=0 AND n.active=true RETURN n.id,n.nativeId,n.startByte,n.endByte,n.lexical,n.semanticVec,n.kind,n.startChar,n.endChar", vec![("k", s(key))]).unwrap();
        assert!(!rows.is_empty());
        assert!(rows.iter().all(|r| r[1].as_str() == Some(native_id.as_str())));
        let root = rows.iter().find(|r| r[6].as_str() == Some("source")).expect("source KP missing");
        let source = db.q("MATCH (n:JNative {id:$id}) RETURN n.sourceText", vec![("id", s(&native_id))]).unwrap();
        assert_eq!(source[0][0].as_str(), std::str::from_utf8(raw).ok());
        assert_eq!(root[7].as_i64(), Some(0));
        assert_eq!(root[8].as_i64(), Some(raw.len() as i64));
        assert_eq!(root[2].as_i64(), Some(0));
        assert_eq!(root[3].as_i64(), Some(raw.len() as i64));
        let meta = db.q("MATCH (n:JNative {id:$id}) RETURN n.payload", vec![("id", s(&native_id))]).unwrap();
        let metadata = crate::values::decode(&meta[0][0], None).unwrap();
        assert!(metadata["x-temporal"].as_array().is_some_and(|a| !a.is_empty() && a.iter().all(|v| v["native_time"].as_str().is_some())), "temporal evidence missing");
        let edges = db.q("MATCH (a:JItem)-[:JEdge]->(b:JItem) WHERE a.sourceKey=$k AND b.sourceKey=$k RETURN count(*)", vec![("k", s(key))]).unwrap();
        assert!(edges[0][0].as_i64().unwrap_or(0) > 0, "graph position missing");
        tracing::info!(count = rows.len(), "ORT location, lexical, native temporal and graph readback");
        assert!(rows.iter().any(|r| r[5].as_array().map(Vec::len) == Some(256)), "Touch 0 vector missing");
        let uses = db.q("MATCH (u:JUse) WHERE u.item=$id RETURN count(*)", vec![("id", s(root[0].as_str().unwrap()))]).unwrap();
        assert_eq!(uses[0][0].as_i64(), Some(0), "new KP must not invent resonance");
        drop(db);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn dump_matches_python_canonical_json() {
        // json.dumps({"b":1,"a":["é","\n"]}, ensure_ascii=False, sort_keys=True, separators=(',',':'))
        assert_eq!(dump(&json!({"b": 1, "a": ["é", "\n"]})), "{\"a\":[\"é\",\"\\n\"],\"b\":1}");
    }

    /// Test databases use the one store schema (crate::schema).
    fn create_schema(c: &Connection, authority: &str, root: &str) { crate::schema::create(c, authority, root).unwrap() }

    /// Dropping the actual native transaction before COMMIT rolls it back.  This exercises the
    /// production transaction owner and engine, proving an interrupted pre-commit writer does not
    /// leave a receipt that a later admission could mistake for success.
    #[test]
    fn interrupted_admission_transaction_rolls_back() {
        let dir = std::env::temp_dir().join(format!("jitk-writer-rollback-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("writer.lbdb");
        {
            let d = Database::new(&path, lbug::SystemConfig::default()).unwrap();
            create_schema(&Connection::new(&d).unwrap(), "rollback-test", dir.to_str().unwrap());
        }
        let db = Db::open(&path, false, false).unwrap();
        {
            let tx = db.begin().unwrap();
            tx.q("CREATE (r:JReceipt {sourceKey:'interrupted.md',version:'sha256:deadbeef',count:99})", vec![]).unwrap();
        }
        assert_eq!(db.q("MATCH (r:JReceipt {sourceKey:'interrupted.md'}) RETURN count(r)", vec![]).unwrap()[0][0], json!(0));
    }

    /// Unchanged bytes are skipped only while the recorded observation is current.
    #[test]
    fn stale_admit_observation_is_not_skipped() {
        let dir = std::env::temp_dir().join(format!("jitk-admit-stale-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("stale.lbdb");
        { let d = Database::new(&path, lbug::SystemConfig::default()).unwrap(); create_schema(&Connection::new(&d).unwrap(), "stale-test", dir.to_str().unwrap()); }
        let db = Db::open(&path, false, false).unwrap();
        let raw = b"# Stale\n";
        let status = || admit_one(&db, "a.md", raw, None).unwrap()["status"].as_str().unwrap().to_string();
        assert_eq!(status(), "admitted");
        assert_eq!(status(), "unchanged");
        // An observation by another parser, or under other settings, is not current.
        let id = identity(&db.authority, "a.md", &format!("sha256:{}", sha_hex(raw)), "native", "source");
        let mut meta = crate::values::decode(&db.q("MATCH (n:JNative {id:$id}) RETURN n.payload", vec![("id", s(&id))]).unwrap()[0][0], None).unwrap();
        meta["extractor"] = json!("jitk-extractor-0.1.0");
        db.q("MATCH (n:JNative {id:$id}) SET n.payload=$p", vec![("id", s(&id)), ("p", value_list(encode(&meta)))]).unwrap();
        assert_eq!(status(), "admitted");
        assert_eq!(status(), "unchanged");
        drop(db);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Real admission into a fresh disposable database. Run with JITK_ADMIT_TEST_DIR=<empty dir>;
    /// the database is left at <dir>/db/admit.lbdb for the MCP wire check.
    #[test]
    fn admit_local_fixtures() {
        let Ok(dir) = std::env::var("JITK_ADMIT_TEST_DIR") else { eprintln!("JITK_ADMIT_TEST_DIR unset: admission run not requested"); return };
        let dir = PathBuf::from(dir);
        let root = dir.join("originals"); std::fs::create_dir_all(&root).unwrap();
        std::fs::create_dir_all(dir.join("db")).unwrap();
        std::fs::write(root.join("guide.md"), "# Résumé guide\n\nSee [the tool](tool.py) and `code`.\n\n## Retrieval\n\nTemporal retrieval keeps names.\n").unwrap();
        std::fs::write(root.join("tool.py"), "def temporal_window(days):\n    \"\"\"Return a window.\"\"\"\n    return days * 2\n\nclass Ranker:\n    pass\n").unwrap();
        std::fs::write(root.join("lib.rs"), "/// Adds.\npub fn add_numbers(a: i32, b: i32) -> i32 { a + b }\n").unwrap();
        std::fs::write(root.join("config.json"), "{\"name\": \"jitk\", \"limits\": [1, 2, 3]}\n").unwrap();
        let path = dir.join("db/admit.lbdb");
        {
            let d = Database::new(&path, lbug::SystemConfig::default()).unwrap();
            let c = Connection::new(&d).unwrap();
            create_schema(&c, "admit-test", root.canonicalize().unwrap().to_str().unwrap());
        }
        let db = Db::open(&path, false, false).unwrap();
        let t = std::time::Instant::now();
        let (outcome, data) = scan(&db, &json!({"scope": {"project": "admit-test"}})).unwrap();
        println!("SCAN {outcome} in {:?}: {}", t.elapsed(), serde_json::to_string(&data["receipt"]).unwrap());
        assert_eq!(outcome, "completed");
        let (again, d2) = scan(&db, &json!({"scope": {"project": "admit-test"}})).unwrap();
        println!("RESCAN {again}: unchanged={}", d2["receipt"]["unchanged"]);
        assert_eq!(again, "no_op");
        for q in ["MATCH (n:JItem) RETURN n.sourceKey, count(n), sum(CASE WHEN n.name IS NOT NULL OR n.nameFromSpan THEN 1 ELSE 0 END), sum(CASE WHEN n.lexical IS NOT NULL OR n.startChar IS NOT NULL THEN 1 ELSE 0 END) ORDER BY n.sourceKey",
                  "MATCH (n:JItem) WHERE NOT n.id =~ 'ukc:v1:[0-9a-f]{64}' RETURN count(n)",
                  "MATCH (r:JReceipt) RETURN r.sourceKey, r.version, r.count ORDER BY r.sourceKey",
                  "MATCH (n:JNative) RETURN n.sourceKey, size(n.sourceText) ORDER BY n.sourceKey",
                  "MATCH ()-[e:JEdge]->() RETURN e.predicate, count(e)",
                  "MATCH (a:JItem)-[e:JEdge {predicate:'links_to'}]->(b:JItem) RETURN a.sourceKey, b.sourceKey, b.kind",
                  "MATCH (n:JItem) WHERE n.name IS NOT NULL OR n.nameFromSpan RETURN n.sourceKey, n.kind, coalesce(n.name, '<span>') LIMIT 12"] {
            println!("Q {q}\n  {:?}", db.q(q, vec![]).unwrap());
        }
        // Integrity: stored observation decodes to the supplied digest (Kit.read_observation check).
        for r in db.q("MATCH (n:JNative) RETURN n.id, n.payload, n.sourceText, n.sourceKey", vec![]).unwrap() {
            let meta = crate::values::decode(&r[1], None).unwrap();
            let parts = db.q("MATCH (c:JNativeChunk) WHERE c.observationId=$id RETURN c.ordinal,c.payload,c.treeOrdinal,c.treeNodes ORDER BY c.ordinal", vec![("id", s(r[0].as_str().unwrap()))]).unwrap();
            assert_eq!(parts.len() as u64, meta["count"].as_u64().unwrap());
            let rows: Vec<J> = parts.iter().filter(|p| !p[1].is_null()).flat_map(|p| p[1].as_array().unwrap().clone()).collect();
            let mut sup = crate::values::decode(&J::Array(rows), r[2].as_str()).unwrap();
            for p in parts.iter().filter(|p| !p[2].is_null()) {
                sup["payload"][p[2].as_u64().unwrap() as usize]["payload"]["nodes"].as_array_mut().unwrap().extend(p[3].as_array().unwrap().iter().cloned());
            }
            assert_eq!(sha(&dump(&sup)), meta["sha256"].as_str().unwrap(), "observation roundtrip {}", r[3]);
        }
        println!("ROUNDTRIP ok: every stored observation decodes to its recorded sha256");
    }

    /// Storage measurement for one database (review F3): stored text bytes per source, literal
    /// lexical/name bytes on positions, and file sizes. Read-only. Run explicitly:
    /// JITK_MEASURE_DB=/path/x.lbdb cargo test --release storage_measure -- --ignored --nocapture
    #[test]
    #[ignore]
    fn storage_measure() {
        let Ok(p) = std::env::var("JITK_MEASURE_DB") else { return };
        let path = PathBuf::from(&p);
        let db = Db::open(&path, false, true).unwrap();
        let one = |q: &str| db.q(q, vec![]).unwrap();
        let file = |x: &str| std::fs::metadata(x).map(|m| m.len()).unwrap_or(0);
        let out = json!({
            "database": p,
            "file_bytes": {"lbdb": file(&p), "wal": file(&format!("{p}.wal"))},
            "per_source": one("MATCH (n:JItem) WITH n.sourceKey AS k, count(n) AS c, sum(size(coalesce(n.lexical,''))) AS lex, sum(size(coalesce(n.name,''))) AS nm, sum(CASE WHEN n.startChar IS NOT NULL THEN 1 ELSE 0 END) AS spans RETURN k, c, lex, nm, spans ORDER BY k"),
            "stored_text": one("MATCH (s:JNative) RETURN s.sourceKey, size(coalesce(s.sourceText,'')) ORDER BY s.sourceKey"),
        });
        println!("MEASURE {}", serde_json::to_string(&out).unwrap());
    }


    /// Touch-1 consistency of one database (review F5), read-only: every active position is either
    /// pending (touch 0, no assessment, no profile binding) or complete (assessment and binding),
    /// never half-written. JITK_MEASURE_DB=/path/x.lbdb cargo test --release touch1_consistency -- --ignored --nocapture
    #[test]
    #[ignore]
    fn touch1_consistency() {
        let Ok(p) = std::env::var("JITK_MEASURE_DB") else { return };
        let db = Db::open(Path::new(&p), false, true).unwrap();
        let one = |q: &str| db.q(q, vec![]).unwrap().first().and_then(|r| r[0].as_i64()).unwrap_or(-1);
        let out = json!({
            "active": one("MATCH (n:JItem) WHERE n.active=true RETURN count(n)"),
            "pending": one("MATCH (n:JItem) WHERE n.active=true AND n.touch=0 AND n.deterministicAssessment IS NULL AND n.candidateInput IS NULL RETURN count(n)"),
            "complete": one("MATCH (n:JItem) WHERE n.active=true AND n.deterministicAssessment IS NOT NULL AND n.candidateInput IS NOT NULL RETURN count(n)"),
            "half_written": one("MATCH (n:JItem) WHERE n.active=true AND ((n.deterministicAssessment IS NULL) <> (n.candidateInput IS NULL) OR (n.touch=1 AND n.deterministicAssessment IS NULL)) RETURN count(n)"),
            "batch_size": crate::enrich::BATCH,
            "derived_edges": one("MATCH (a:JItem)-[e:JEdge]->() WHERE e.origin='deterministic-enrichment' RETURN count(e)"),
            "derived_edges_on_pending": one("MATCH (a:JItem)-[e:JEdge]->() WHERE e.origin='deterministic-enrichment' AND a.deterministicAssessment IS NULL RETURN count(e)"),
        });
        println!("CONSISTENCY {}", serde_json::to_string(&out).unwrap());
    }

}
