//! Canonical destructive resets: `reset_knowledge`, `reset_enrichment`, `reset_all`
//! (SDF contracts/mcp-operations.md:29-31, class R).
//!
//! Contract applied here, clause by clause:
//! - `confirm` must be true, and confirmation never replaces authorization (:49). The tools are
//!   offered only by an owner started with the operator's write grant (workspace mode), like scan.
//! - Scope is exactly the routed database (`scope.project`); no other database is opened.
//! - Originals are never touched. Accepted discoveries (touch >= 2 findings) are "separately
//!   durable" (:49): before any projection is removed they are copied, with their hashes, touch and
//!   their own relations, into the established `JRetainedFinding` table, and reattached only to the
//!   identical canonical ID with the identical author hash (lifecycle.md:112 "never silently rewrite
//!   accepted knowledge"). What cannot be reattached stays retained and is reported unresolved.
//! - Resets do not advance touches; re-admission starts at touch 0 (lifecycle.md:122).
//! - Learned use (resonance, `JUse`) is an independent domain and is retained (lifecycle.md:112);
//!   `resonance_reset` is the separate operation that selects it.
//! - Missing originals are not permission to erase knowledge (spec §4, §6 "missing sources cannot
//!   publish a destructive partial rebuild"): a reset whose selection includes a missing local
//!   original is refused before anything changes. Remote sources cannot be re-admitted by this
//!   runtime, so they are never cleared; they are reported as retained.
//! - Every native write is set-based Cypher (`UNWIND $rows` / `WHERE … IN $keys`); one native
//!   transaction removes a selection.
use lbug::{LogicalType as T, Value};
use serde_json::{json, Value as J};
use std::collections::BTreeSet;
use std::path::PathBuf;

use crate::admit::{encode, value_list};
use crate::db::Db;
use crate::ops::{fault, Done, Fault};

fn s(v: &str) -> Value { Value::String(v.to_string()) }
fn str_list(xs: &[String]) -> Value { Value::List(T::String, xs.iter().map(|x| s(x)).collect()) }
fn native(e: String) -> Fault { fault("native_failure", e) }
fn value_list_type() -> T { match value_list(vec![]) { Value::List(child, _) => T::List { child_type: Box::new(child) }, _ => unreachable!() } }
/// Prefix of the retained-discovery rows this runtime writes (one row per knowledge position).
const RETAINED: &str = "retained:";

pub(crate) fn confirmed(a: &J, op: &str) -> Result<(), Fault> {
    if a["confirm"] == json!(true) { return Ok(()) }
    Err(fault("confirmation_required", format!("{op} is destructive: set confirm:true to proceed; nothing changed. native_guide_ladybug {{intent:\"reset\"}} compares the reset choices and what each preserves")))
}

fn writable(db: &Db, op: &str) -> Result<(), Fault> {
    let probe = db.begin().map_err(native)?;
    probe.q("MATCH (n:JItem) WHERE n.id = '' SET n.touch = n.touch", vec![])
        .map_err(|e| fault("read_only", format!("{op} requires a writable database: {e}")))?;
    Ok(())
}

fn root(db: &Db) -> Option<PathBuf> { db.config("scope").ok().flatten().and_then(|s| s["root"].as_str().map(PathBuf::from)) }

/// JConfig row naming the local sources whose projection reset_all cleared: the registration
/// that lets reset_knowledge rebuild exactly those sources (":31 retained sources").
const CLEARED: &str = "reset:cleared_sources";

fn cleared(db: &Db) -> Result<Vec<String>, Fault> {
    Ok(db.config(CLEARED).map_err(native)?.and_then(|v| v.as_array().cloned()).unwrap_or_default()
        .into_iter().filter_map(|v| v.as_str().map(str::to_string)).collect())
}


/// Admitted source keys (admission receipts plus sources cleared by reset_all and not yet
/// rebuilt), split into local and remote.
fn admitted(db: &Db) -> Result<(Vec<String>, Vec<String>), Fault> {
    let mut keys: BTreeSet<String> = db.q("MATCH (r:JReceipt) RETURN r.sourceKey", vec![]).map_err(native)?
        .into_iter().filter_map(|r| r[0].as_str().map(str::to_string)).collect();
    keys.extend(cleared(db)?);
    Ok(keys.into_iter().partition(|k| !k.starts_with("remote/")))
}

/// The source keys a `sources` selection names: "." or omitted = all (local and remote); a relative
/// or absolute path under the root = that source or every admitted source below that folder; a
/// remote source by its key (remote/...) or its registered locator.
fn select(db: &Db, a: &J, local: &[String]) -> Result<Vec<String>, Fault> {
    let Some(sel) = a["sources"].as_array() else { return Ok(local.to_vec()) };
    let root = root(db);
    let mut out = BTreeSet::new();
    for v in sel {
        let raw = v.as_str().unwrap_or("");
        if raw.starts_with("remote/") || (raw.contains("://") && !raw.starts_with("file://")) {
            let key = if raw.starts_with("remote/") { raw.to_string() } else { crate::text::remote_key(raw).unwrap_or_default() };
            if !local.contains(&key) { return Err(fault("invalid_input", format!("{raw} names no admitted source; native_list_sources_ladybug lists them; nothing changed"))) }
            out.insert(key);
            continue;
        }
        let p = raw.strip_prefix("file://").unwrap_or(raw);
        let rel = match (&root, std::path::Path::new(p).is_absolute()) {
            (Some(r), true) => std::path::Path::new(p).strip_prefix(r).map(|x| x.to_string_lossy().replace('\\', "/"))
                .map_err(|_| fault("invalid_scope", format!("{raw} is outside this database's source root {}", r.display())))?,
            _ => p.trim_end_matches('/').to_string(),
        };
        let hit: Vec<&String> = local.iter().filter(|k| rel == "." || rel.is_empty() || **k == rel || (!k.starts_with("remote/") && k.starts_with(&format!("{rel}/")))).collect();
        if hit.is_empty() { return Err(fault("invalid_input", format!("{raw} names no admitted source; native_list_sources_ladybug lists them; nothing changed"))) }
        out.extend(hit.into_iter().cloned());
    }
    Ok(out.into_iter().collect())
}

/// Every selected original read once, before anything changes: local bytes from the root, remote
/// bytes from the registered locator, with the registered mode (Some(url) = reference mode). Any
/// original that cannot be read refuses the whole reset with nothing changed (a reset must never
/// erase knowledge it cannot rebuild); one that needs a login carries the login hand-off.
pub(crate) type Original = (String, Vec<u8>, Option<String>);
fn originals(db: &Db, keys: &[String]) -> Result<Vec<Original>, Fault> {
    let local: Vec<String> = keys.iter().filter(|k| !k.starts_with("remote/")).cloned().collect();
    if !local.is_empty() { originals_present(db, &local)? }
    let mut out = vec![];
    for k in keys {
        if !k.starts_with("remote/") {
            let r = root(db).ok_or_else(|| fault("invalid_scope", "database has no source root; nothing changed"))?;
            out.push((k.clone(), std::fs::read(r.join(k)).map_err(|e| fault("source_inaccessible", format!("{k}: {e}; nothing changed")))?, None));
            continue;
        }
        let meta = db.config(&format!("remote:{k}")).map_err(native)?.ok_or_else(|| fault("source_inaccessible", format!("{k}: remote source has no registered locator; nothing changed")))?;
        let (raw, url) = crate::resolve::read_original(db, k).map_err(|d| match d.get("login") {
            Some(l) => fault("login_required", format!("{k} needs a login before it can be re-read ({}); nothing changed. Sign in at {} and repeat, or exclude it with sources", l["provider"].as_str().unwrap_or("?"), l["sign_in"].as_str().unwrap_or("?"))),
            None => fault("source_inaccessible", format!("{k}: remote original could not be re-read ({}); a reset would erase knowledge that cannot be rebuilt; nothing changed. Exclude it with sources", d["reason"].as_str().unwrap_or("unknown"))),
        })?;
        out.push((k.clone(), raw, (meta["mode"] == "reference").then_some(url)));
    }
    Ok(out)
}

/// Refuse before any change when a selected original is gone (spec §4/§6).
fn originals_present(db: &Db, keys: &[String]) -> Result<(), Fault> {
    let Some(r) = root(db) else { return Err(fault("invalid_scope", "database has no source root; nothing changed")) };
    let missing: Vec<&String> = keys.iter().filter(|k| !r.join(k.as_str()).is_file()).collect();
    if missing.is_empty() { return Ok(()) }
    Err(fault("source_inaccessible", format!("{} selected original(s) are missing under {}: {}. A reset would erase knowledge that cannot be rebuilt; nothing changed. Restore them, or narrow the selection with sources",
        missing.len(), r.display(), missing.iter().take(10).map(|k| k.as_str()).collect::<Vec<_>>().join(", "))))
}

/// Native counts of one selection (or of the whole database when `keys` is None).
fn counts(db: &Db, keys: Option<&[String]>) -> Result<J, Fault> {
    let (w, p) = match keys { Some(k) => (" WHERE n.sourceKey IN $k", vec![("k", str_list(k))]), None => ("", vec![]) };
    let one = |q: String, p: Vec<(&str, Value)>| -> Result<i64, Fault> { Ok(db.q(&q, p).map_err(native)?.first().and_then(|r| r[0].as_i64()).unwrap_or(0)) };
    Ok(json!({
        "records": one(format!("MATCH (n:JItem){w} RETURN count(n)"), p.clone())?,
        "relations": one(format!("MATCH (n:JItem)-[e:JEdge]->(){w} RETURN count(e)"), p.clone())?,
        "native_observations": one(format!("MATCH (n:JNative){w} RETURN count(n)"), p.clone())?,
        "receipts": one(format!("MATCH (n:JReceipt){w} RETURN count(n)"), p)?,
        "learned_use": one("MATCH (u:JUse) RETURN count(u)".into(), vec![])?,
        "retained_findings": one("MATCH (f:JRetainedFinding) RETURN count(f)".into(), vec![])?,
    }))
}

const EDGE_COLS: &str = "b.id, e.edgeKey, e.predicate, e.origin, e.qualification, e.ordinal, e.childKey, e.sourceVersion, e.data";

/// One query function for every staged step, so they can all run inside one native transaction.
use crate::admit::TxQuery as Q;

fn edge_json(e: &[J]) -> J {
    json!({"target": e[0], "edgeKey": e[1], "predicate": e[2], "origin": e[3], "qualification": e[4], "ordinal": e[5], "childKey": e[6], "sourceVersion": e[7],
        "data": if e[8].is_null() { J::Null } else { crate::values::decode(&e[8], None).unwrap_or(J::Null) }})
}

/// MERGE recorded relations (subject id + edge JSON) back, set-based. Callers check endpoints.
fn write_edges(q: Q, edges: &[(String, J)]) -> Result<(), String> {
    if edges.is_empty() { return Ok(()) }
    let ety = T::Struct { fields: vec![("a".into(), T::String), ("t".into(), T::String), ("k".into(), T::String), ("p".into(), T::String), ("o".into(), T::String), ("q".into(), T::String),
        ("n".into(), T::Int64), ("c".into(), T::String), ("v".into(), T::String), ("d".into(), value_list_type())] };
    let opt = |v: &J| v.as_str().map(s).unwrap_or(Value::Null(T::String));
    let rows: Vec<Value> = edges.iter().map(|(a, e)| Value::Struct(vec![("a".into(), s(a)), ("t".into(), opt(&e["target"])), ("k".into(), opt(&e["edgeKey"])), ("p".into(), opt(&e["predicate"])),
        ("o".into(), opt(&e["origin"])), ("q".into(), opt(&e["qualification"])), ("n".into(), e["ordinal"].as_i64().map(Value::Int64).unwrap_or(Value::Null(T::Int64))),
        ("c".into(), opt(&e["childKey"])), ("v".into(), opt(&e["sourceVersion"])),
        ("d".into(), if e["data"].is_null() { Value::Null(value_list_type()) } else { value_list(encode(&e["data"], None)) })])).collect();
    for part in rows.chunks(256) {
        q("UNWIND $rows AS r MATCH (a:JItem {id:r.a}),(b:JItem {id:r.t}) MERGE (a)-[e:JEdge {edgeKey:r.k}]->(b) SET e.predicate=r.p, e.origin=r.o, e.qualification=r.q, e.ordinal=r.n, e.childKey=r.c, e.sourceVersion=r.v, e.data=r.d",
            vec![("rows", Value::List(ety.clone(), part.to_vec()))])?;
    }
    Ok(())
}

fn ids_of(rows: Vec<Vec<J>>) -> BTreeSet<String> { rows.into_iter().filter_map(|x| x[0].as_str().map(str::to_string)).collect() }

/// Relations from positions outside the selection into it (another source's accepted discovery,
/// links_to, part_of). Removing the selection would detach them; they are captured first (one
/// read) and restored to identical re-admitted IDs afterwards.
fn boundary(q: Q, keys: &[String]) -> Result<Vec<(String, J)>, String> {
    Ok(q(&format!("MATCH (a:JItem)-[e:JEdge]->(b:JItem) WHERE NOT a.sourceKey IN $k AND b.sourceKey IN $k RETURN a.id, {EDGE_COLS}"), vec![("k", str_list(keys))])?
        .into_iter().map(|r| (r[0].as_str().unwrap_or("").to_string(), edge_json(&r[1..]))).collect())
}

fn restore_boundary(q: Q, edges: Vec<(String, J)>) -> Result<J, String> {
    let targets: Vec<String> = edges.iter().filter_map(|(_, e)| e["target"].as_str().map(str::to_string)).collect();
    let present = ids_of(q("MATCH (b:JItem) WHERE b.id IN $t RETURN b.id", vec![("t", str_list(&targets))])?);
    let (ok, lost): (Vec<_>, Vec<_>) = edges.into_iter().partition(|(_, e)| e["target"].as_str().is_some_and(|t| present.contains(t)));
    write_edges(q, &ok)?;
    Ok(json!({"captured": ok.len() + lost.len(), "restored": ok.len(),
        "unresolved": lost.iter().map(|(a, e)| json!({"subject": a, "target": e["target"], "predicate": e["predicate"], "origin": e["origin"],
            "reason": "the target position was not re-admitted with the same ID (its original changed); the relation is not reattached"})).collect::<Vec<_>>()}))
}

/// Copy every accepted discovery of the selection (touch >= 2) into JRetainedFinding with
/// exactly what reattachment needs: record, touch, hashes and its own outgoing relations.
/// Set-based: one read of the items, one read of all their relations, one UNWIND write.
fn retain(q: Q, keys: &[String]) -> Result<usize, String> {
    let items = q("MATCH (n:JItem) WHERE n.sourceKey IN $k AND n.touch >= 2 RETURN n.id, n.version, n.touch, n.record, n.machineHash, n.logicalHash, n.authorHash, n.deterministicAssessment",
        vec![("k", str_list(keys))])?;
    if items.is_empty() { return Ok(0) }
    let ids: Vec<String> = items.iter().filter_map(|r| r[0].as_str().map(str::to_string)).collect();
    let mut rels: std::collections::HashMap<String, Vec<J>> = std::collections::HashMap::new();
    for e in q(&format!("MATCH (a:JItem)-[e:JEdge]->(b:JItem) WHERE a.id IN $ids RETURN a.id, {EDGE_COLS}"), vec![("ids", str_list(&ids))])? {
        rels.entry(e[0].as_str().unwrap_or("").to_string()).or_default().push(edge_json(&e[1..]));
    }
    let mut rows = vec![];
    for r in &items {
        let id = r[0].as_str().unwrap_or("");
        let record = if r[3].is_null() { J::Null } else { crate::values::decode(&r[3], None).map_err(|e| format!("corrupt_record {id}: {e}"))? };
        let finding = json!({"kind": "retained_accepted_discovery", "id": id, "version": r[1], "touch": r[2], "record": record, "machineHash": r[4],
            "logicalHash": r[5], "authorHash": r[6], "deterministicAssessment": r[7], "relations": rels.remove(id).unwrap_or_default()});
        rows.push(Value::Struct(vec![("op".into(), s(&format!("{RETAINED}{id}"))), ("item".into(), s(id)), ("v".into(), s(r[1].as_str().unwrap_or(""))),
            ("f".into(), value_list(encode(&finding, None)))]));
    }
    let ty = T::Struct { fields: vec![("op".into(), T::String), ("item".into(), T::String), ("v".into(), T::String), ("f".into(), value_list_type())] };
    for part in rows.chunks(64) {
        q("UNWIND $rows AS r MERGE (f:JRetainedFinding {operationId:r.op}) SET f.item=r.item, f.version=r.v, f.finding=r.f", vec![("rows", Value::List(ty.clone(), part.to_vec()))])?;
    }
    Ok(rows.len())
}

/// Remove the projection of the selected sources. Originals, JConfig (scope, keys, request
/// registry), JUse and JRetainedFinding are outside the destruction scope.
fn clear(q: Q, keys: &[String]) -> Result<(), String> {
    let k = || vec![("k", str_list(keys))];
    q("MATCH (n:JItem) WHERE n.sourceKey IN $k DETACH DELETE n", k())?;
    q("MATCH (o:JNative),(c:JNativeChunk) WHERE o.sourceKey IN $k AND c.observationId = o.id DELETE c", k())?;
    q("MATCH (o:JNative) WHERE o.sourceKey IN $k DELETE o", k())?;
    q("MATCH (r:JReceipt) WHERE r.sourceKey IN $k DELETE r", k())?;
    Ok(())
}

/// Reattach retained discoveries whose identical canonical ID is present again with the same
/// author hash: record, touch and hashes restored exactly, and the discovery's own relations
/// where every target exists. Anything else stays retained and is reported unresolved; nothing is
/// inferred. Set-based: three reads, one UNWIND SET, one edge batch, one DELETE.
fn relink(q: Q) -> Result<(Vec<J>, Vec<J>), String> {
    let rows = q("MATCH (f:JRetainedFinding) WHERE f.operationId STARTS WITH $p RETURN f.operationId, f.item, f.finding", vec![("p", s(RETAINED))])?;
    let found: Vec<(String, String, J)> = rows.into_iter().map(|r| {
        let op = r[0].as_str().unwrap_or("").to_string();
        crate::values::decode(&r[2], None).map(|f| (op.clone(), r[1].as_str().unwrap_or("").to_string(), f)).map_err(|e| format!("corrupt_record {op}: {e}"))
    }).collect::<Result<_, _>>()?;
    if found.is_empty() { return Ok((vec![], vec![])) }
    let ids: Vec<String> = found.iter().map(|x| x.1.clone()).collect();
    let authors: std::collections::HashMap<String, J> = q("MATCH (n:JItem) WHERE n.id IN $i RETURN n.id, n.authorHash", vec![("i", str_list(&ids))])?
        .into_iter().filter_map(|r| Some((r[0].as_str()?.to_string(), r[1].clone()))).collect();
    let targets: Vec<String> = found.iter().flat_map(|x| x.2["relations"].as_array().into_iter().flatten().filter_map(|e| e["target"].as_str().map(str::to_string))).collect();
    let present = ids_of(q("MATCH (b:JItem) WHERE b.id IN $t AND b.active=true RETURN b.id", vec![("t", str_list(&targets))])?);
    let (mut relinked, mut unresolved, mut sets, mut edges, mut done) = (vec![], vec![], vec![], vec![], vec![]);
    for (op, id, f) in &found {
        let Some(author) = authors.get(id) else { unresolved.push(json!({"id": id, "reason": "the identical canonical ID was not re-admitted (source changed or not rebuilt); the discovery stays retained"})); continue };
        if *author != f["authorHash"] { unresolved.push(json!({"id": id, "reason": "re-admitted position has a different author hash; not reattached"})); continue }
        let rel: Vec<&J> = f["relations"].as_array().into_iter().flatten().collect();
        let missing: Vec<&str> = rel.iter().filter_map(|e| e["target"].as_str()).filter(|t| !present.contains(*t)).collect();
        if !missing.is_empty() { unresolved.push(json!({"id": id, "reason": "relation target(s) not re-admitted; not reattached", "targets": missing})); continue }
        sets.push(Value::Struct(vec![("id".into(), s(id)),
            ("r".into(), if f["record"].is_null() { Value::Null(value_list_type()) } else { value_list(encode(&f["record"], None)) }),
            ("t".into(), Value::Int32(f["touch"].as_i64().unwrap_or(0) as i32)), ("m".into(), s(f["machineHash"].as_str().unwrap_or(""))),
            ("l".into(), s(f["logicalHash"].as_str().unwrap_or(""))), ("d".into(), f["deterministicAssessment"].as_str().map(s).unwrap_or(Value::Null(T::String)))]));
        edges.extend(rel.iter().map(|e| (id.clone(), (*e).clone())));
        done.push(op.clone());
        relinked.push(json!({"id": id, "touch": f["touch"], "relations": rel.len()}));
    }
    let st = T::Struct { fields: vec![("id".into(), T::String), ("r".into(), value_list_type()), ("t".into(), T::Int32), ("m".into(), T::String), ("l".into(), T::String), ("d".into(), T::String)] };
    for part in sets.chunks(256) {
        q("UNWIND $rows AS x MATCH (n:JItem {id:x.id}) SET n.record=x.r, n.touch=x.t, n.machineHash=x.m, n.logicalHash=x.l, n.deterministicAssessment=x.d", vec![("rows", Value::List(st.clone(), part.to_vec()))])?;
    }
    write_edges(q, &edges)?;
    if !done.is_empty() { q("MATCH (f:JRetainedFinding) WHERE f.operationId IN $o DELETE f", vec![("o", str_list(&done))])?; }
    Ok((relinked, unresolved))
}

/// reset_knowledge: remove the selected sources' projection and rebuild it from the originals.
pub fn reset_knowledge(db: &Db, a: &J) -> Done {
    confirmed(a, "reset_knowledge")?;
    let (local, remote) = admitted(db)?;
    let all: Vec<String> = local.iter().chain(remote.iter()).cloned().collect();
    let keys = select(db, a, &all)?;
    // Nothing admitted yet: a rebuild of the whole root is just a scan.
    if keys.is_empty() && a["sources"].is_null() {
        return Err(fault("invalid_input", "nothing admitted in this database; use scan_ladybug to admit sources; nothing changed"))
    }
    let originals = originals(db, &keys)?;
    writable(db, "reset_knowledge")?;
    // Stage the rebuild first: parse and extract every selected original in memory through the
    // admission path, with no writes. If any would fail, nothing is cleared (watchdog #18: a
    // failure after the clear would publish a destructive partial rebuild).
    let root = root(db);
    if root.is_none() && keys.iter().any(|k| !k.starts_with("remote/")) { return Err(fault("invalid_scope", "database has no source root; nothing changed")) }
    let mut failing = vec![];
    for (k, raw, _) in &originals {
        if let Err(e) = crate::admit::preflight(db, k, raw) { failing.push(json!({"source": k, "error": e})) }
    }
    if !failing.is_empty() {
        return Err(fault("invalid_input", format!("{} selected source(s) would not re-admit, so nothing was cleared: {}. Fix or exclude them with sources",
            failing.len(), failing.iter().map(|f| format!("{} ({})", f["source"].as_str().unwrap_or(""), f["error"].as_str().unwrap_or(""))).collect::<Vec<_>>().join("; "))));
    }
    let before = counts(db, Some(&keys))?;
    // One native transaction: capture accepted discoveries and inbound relations, clear,
    // re-admit, link and reattach. Any failure rolls all of it back (watchdog #19).
    let edges_in = std::cell::RefCell::new(vec![]);
    let out = std::cell::RefCell::new(None);
    // Sources rebuilt here are no longer pending from a reset_all. The pending list is written in
    // the same transaction (no write after the native acknowledgement, native-ingestion.md:48).
    let was_cleared = cleared(db)?;
    let pending: Vec<String> = was_cleared.iter().filter(|k| !keys.contains(k)).cloned().collect();
    let mut pre = |q: Q| -> Result<J, String> { let n = retain(q, &keys)?; *edges_in.borrow_mut() = boundary(q, &keys)?; clear(q, &keys)?; Ok(json!(n)) };
    let mut post = |q: Q| -> Result<J, String> {
        // After the clear and re-admission, inside the one transaction (R-6.1 evidence point).
        crate::ops::injected("rebuild_after_clear")?;
        let r = relink(q)?;
        let b = restore_boundary(q, std::mem::take(&mut *edges_in.borrow_mut()))?;
        if pending != was_cleared { q("MERGE (n:JConfig {id:$id}) SET n.value=$v", vec![("id", s(CLEARED)), ("v", value_list(encode(&json!(pending), None)))])?; }
        *out.borrow_mut() = Some((r, b));
        Ok(J::Null)
    };
    let (retained, scan, _) = if keys.is_empty() { (json!(0), json!({"sources_completed": 0, "admitted": 0, "failures": []}), J::Null) } else {
        // An unacknowledged COMMIT is not "rolled back": its outcome is unknown (crate::db::Tx::commit).
        crate::admit::rebuild(db, root.as_deref(), &originals, &mut pre, &mut post).map_err(|e| if crate::db::is_uncertain(&e) { crate::ops::write_fault("reset_knowledge", e) }
            else { fault("native_failure", format!("reset_knowledge rolled back in full; nothing changed: {e}")) })?
    };
    let ((relinked, unresolved), inbound) = out.into_inner().unwrap_or(((vec![], vec![]), json!({"captured": 0, "restored": 0, "unresolved": []})));
    let scan = json!({"receipt": scan});
    let failures = scan["receipt"]["failures"].as_array().cloned().unwrap_or_default();
    let lost_inbound = inbound["unresolved"].as_array().is_some_and(|x| !x.is_empty());
    let outcome = if !failures.is_empty() || !unresolved.is_empty() || lost_inbound { "partial" } else { "completed" };
    Ok((outcome, json!({"receipt": {"scope": a["scope"], "sources": keys, "before": before,
        "removed": {"records": before["records"], "relations": before["relations"], "native_observations": before["native_observations"], "receipts": before["receipts"]},
        "rebuilt": {"sources": scan["receipt"]["sources_completed"], "records": scan["receipt"]["admitted"], "observed_links": scan["receipt"]["observed_links"], "failures": failures, "touch": 0,
            "transaction": scan["receipt"]["transaction"]},
        "retained": {"originals": "unchanged (never written)", "accepted_discoveries": retained, "learned_use": "unchanged (resonance is a separate domain; resonance_reset selects it)",
            "other_databases": "unchanged"},
        "remote_sources": keys.iter().filter(|k| k.starts_with("remote/")).collect::<Vec<_>>(),
        "relinked_findings": relinked, "unresolved_findings": unresolved, "inbound_relations": inbound,
        "next": "enrich_deterministic_ladybug re-derives touch-1 access for the rebuilt positions"}})))
}

/// reset_enrichment: remove derived (touch-1) enrichment and derived access; keep knowledge,
/// accepted discoveries (touch >= 2, untouched) and learned use.
pub fn reset_enrichment(db: &Db, a: &J) -> Done {
    confirmed(a, "reset_enrichment")?;
    let ids: Option<Vec<String>> = a["ids"].as_array().map(|x| x.iter().filter_map(|v| v.as_str().map(str::to_string)).collect());
    if let Some(ids) = &ids {
        let found: BTreeSet<String> = db.q("MATCH (n:JItem) WHERE n.id IN $i AND n.active=true RETURN n.id", vec![("i", str_list(ids))]).map_err(native)?
            .into_iter().filter_map(|r| r[0].as_str().map(str::to_string)).collect();
        let unknown: Vec<&String> = ids.iter().filter(|i| !found.contains(*i)).collect();
        if !unknown.is_empty() { return Err(fault("invalid_identity", format!("unknown or no longer current id(s) in this database: {}; nothing changed", unknown.iter().take(5).map(|s| s.as_str()).collect::<Vec<_>>().join(", ")))) }
    }
    writable(db, "reset_enrichment")?;
    let (sel, mut p) = match &ids { Some(i) => (" AND n.id IN $i", vec![("i", str_list(i))]), None => ("", vec![]) };
    // Touch-1 records: rebuild the touch-0 record (native relations only) in Rust, write set-based.
    let t1 = db.q(&format!("MATCH (n:JItem) WHERE n.active=true AND n.touch=1{sel} RETURN n.id"), p.clone()).map_err(native)?;
    let t1: Vec<String> = t1.into_iter().filter_map(|r| r[0].as_str().map(str::to_string)).collect();
    let mut recs = vec![];
    for chunk in t1.chunks(256) {
        let native_keys = db.q("MATCH (a:JItem)-[e:JEdge]->() WHERE a.id IN $i AND e.origin='native-parser' RETURN a.id, collect(e.edgeKey)", vec![("i", str_list(chunk))]).map_err(native)?;
        let map: std::collections::HashMap<String, J> = native_keys.into_iter().filter_map(|r| Some((r[0].as_str()?.to_string(), r[1].clone()))).collect();
        for id in chunk {
            let rec = match map.get(id) { Some(k) if k.as_array().is_some_and(|x| !x.is_empty()) => value_list(encode(&json!({"proximity": {"status": "unknown"}, "findings": [], "relation_keys": k}), None)),
                _ => Value::Null(value_list_type()) };
            recs.push(Value::Struct(vec![("id".into(), s(id)), ("r".into(), rec)]));
        }
    }
    let before_derived = db.q(&format!("MATCH (n:JItem) WHERE n.active=true AND n.touch <= 1{sel} AND (n.touch=1 OR n.deterministicAssessment IS NOT NULL OR n.vec IS NOT NULL OR n.ngramVec IS NOT NULL OR n.semanticVec IS NOT NULL OR n.candidateInput IS NOT NULL) RETURN count(n)"), p.clone()).map_err(native)?
        .first().and_then(|r| r[0].as_i64()).unwrap_or(0);
    let det_edges = db.q(&format!("MATCH (n:JItem)-[e:JEdge]->() WHERE n.touch <= 1 AND e.origin='deterministic-enrichment'{sel} RETURN count(e)"), p.clone()).map_err(native)?
        .first().and_then(|r| r[0].as_i64()).unwrap_or(0);
    let kept = db.q(&format!("MATCH (n:JItem) WHERE n.active=true AND n.touch >= 2{sel} RETURN count(n)"), p.clone()).map_err(native)?
        .first().and_then(|r| r[0].as_i64()).unwrap_or(0);
    if before_derived == 0 && det_edges == 0 {
        return Ok(("no_op", json!({"receipt": {"scope": a["scope"], "removed_derived_state": {"records": 0, "deterministic_relations": 0},
            "retained": {"knowledge": "unchanged", "accepted_discoveries": kept, "learned_use": "unchanged"}, "resonance_effect": "none", "reason": "no derived enrichment in the selection"}})))
    }
    let tx = db.begin().map_err(native)?;
    tx.q(&format!("MATCH (n:JItem)-[e:JEdge]->() WHERE n.touch <= 1 AND e.origin='deterministic-enrichment'{sel} DELETE e"), p.clone()).map_err(native)?;
    let ty = T::Struct { fields: vec![("id".into(), T::String), ("r".into(), value_list_type())] };
    for part in recs.chunks(256) {
        tx.q("UNWIND $rows AS x MATCH (n:JItem {id:x.id}) WHERE n.touch=1 SET n.record=x.r, n.touch=0", vec![("rows", Value::List(ty.clone(), part.to_vec()))]).map_err(native)?;
    }
    p.push(("z", Value::Null(T::String)));
    tx.q(&format!("MATCH (n:JItem) WHERE n.touch <= 1{sel} SET n.deterministicAssessment=$z, n.vec=NULL, n.ngramVec=NULL, n.semanticVec=NULL, n.candidateInput=$z, n.semanticSpace=$z"), p).map_err(native)?;
    tx.commit().map_err(|e| crate::ops::write_fault("commit", e))?;
    Ok(("completed", json!({"receipt": {"scope": a["scope"], "ids": ids,
        "removed_derived_state": {"records": before_derived, "touch1_records_returned_to_touch0": t1.len(), "deterministic_relations": det_edges,
            "fields": ["deterministicAssessment", "vec", "ngramVec", "semanticVec", "candidateInput", "semanticSpace", "touch-1 record extension"]},
        "retained": {"knowledge": "admitted records, native relations and observations unchanged", "accepted_discoveries": kept, "learned_use": "unchanged", "originals": "unchanged"},
        "resonance_effect": "none (learned use retained; resonance_reset is separate)",
        "next": "enrich_deterministic_ladybug re-derives touch-1 access"}})))
}

/// reset_all: clear the native projections of every admitted source, local and remote (remote
/// originals must be re-readable first, as local ones must be present); keep originals, source
/// registrations (scope, root, JConfig), accepted discoveries (retained) and learned use.
pub fn reset_all(db: &Db, a: &J) -> Done {
    confirmed(a, "reset_all")?;
    writable(db, "reset_all")?;
    let (local, remote) = admitted(db)?;
    let projected = db.q("MATCH (r:JReceipt) RETURN count(r)", vec![]).map_err(native)?
        .first().and_then(|r| r[0].as_i64()).unwrap_or(0);
    if projected == 0 {
        return Ok(("no_op", json!({"receipt": {"scope": a["scope"], "cleared": {"records": 0}, "reason": "no projection to clear"}})))
    }
    let local: Vec<String> = local.into_iter().chain(remote.iter().cloned()).collect();
    // Proof that every original can be re-read (bytes discarded): reset_knowledge re-reads them.
    originals(db, &local)?;
    let before = counts(db, None)?;
    // What the clear removes, read before the transaction (the writer lock is held, so nothing
    // else writes in between): the selected sources' records, every relation touching them
    // (DETACH DELETE), observations and receipts. Nothing is re-counted after the native
    // acknowledgement (native-ingestion.md:48); status_ladybug reports the resulting counts.
    let cleared_counts = {
        let one = |q: &str| -> Result<i64, Fault> { Ok(db.q(q, vec![("k", str_list(&local))]).map_err(native)?.first().and_then(|r| r[0].as_i64()).unwrap_or(0)) };
        json!({"sources": local.len(), "records": one("MATCH (n:JItem) WHERE n.sourceKey IN $k RETURN count(n)")?,
            "relations": one("MATCH (a:JItem)-[e:JEdge]->(b:JItem) WHERE a.sourceKey IN $k OR b.sourceKey IN $k RETURN count(e)")?,
            "native_observations": one("MATCH (n:JNative) WHERE n.sourceKey IN $k RETURN count(n)")?,
            "receipts": one("MATCH (n:JReceipt) WHERE n.sourceKey IN $k RETURN count(n)")?})
    };
    // One native transaction: retain accepted discoveries, register the cleared sources, clear.
    let tx = db.begin().map_err(native)?;
    let q = |query: &str, p: Vec<(&str, Value)>| tx.q(query, p);
    let retained = retain(&q, &local).map_err(native)?;
    q("MERGE (n:JConfig {id:$id}) SET n.value=$v", vec![("id", s(CLEARED)), ("v", value_list(encode(&json!(local), None)))]).map_err(native)?;
    clear(&q, &local).map_err(native)?;
    tx.commit().map_err(|e| crate::ops::write_fault("commit", e))?;
    Ok(("completed", json!({"receipt": {"scope": a["scope"], "before": before,
        "cleared": cleared_counts,
        "retained": {"originals": "unchanged (never written)", "source_root": root(db).map(|r| r.display().to_string()), "durable_findings": retained,
            "learned_use": "unchanged (resonance_reset selects it)", "configuration": "unchanged (remote registrations kept)", "remote_sources": remote, "other_databases": "unchanged"},
        "next": "reset_knowledge_ladybug {confirm:true} rebuilds from the originals and reattaches retained discoveries; scan_ladybug admits without reattaching"}})))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Watchdog #19: a failure anywhere after the clear (here: an original that vanished after
    /// the preflight, and a failure injected after re-admission and links) rolls the whole
    /// transaction back in the real engine; the projection is exactly as before.
    #[test]
    fn rebuild_rolls_back_in_full() {
        let dir = std::env::temp_dir().join(format!("jitk-reset-tx-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let root = dir.join("originals"); std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("tool.py"), "def temporal_window(days):\n    return days * 2\n\nclass Ranker:\n    pass\n").unwrap();
        std::fs::write(root.join("guide.md"), "# Guide\n\nSee [the tool](tool.py).\n").unwrap();
        let path = dir.join("db.lbdb");
        {
            let d = lbug::Database::new(&path, lbug::SystemConfig::default()).unwrap();
            crate::schema::create(&lbug::Connection::new(&d).unwrap(), "reset-tx", root.canonicalize().unwrap().to_str().unwrap()).unwrap();
        }
        let db = Db::open(&path, false, false).unwrap();
        crate::admit::scan(&db, &json!({})).unwrap();
        let keys = vec!["guide.md".to_string(), "tool.py".to_string()];
        let before = counts(&db, None).unwrap();
        assert!(before["records"].as_i64().unwrap() > 0);
        let root = root.canonicalize().unwrap();
        let read = originals(&db, &keys).unwrap();
        // 1. Injected failure after clear, re-admission and links.
        let r = crate::admit::rebuild(&db, Some(&root), &read, &mut |q: Q| { clear(q, &keys)?; Ok(J::Null) }, &mut |_q: Q| Err("injected failure".into()));
        assert!(r.is_err());
        assert_eq!(counts(&db, None).unwrap(), before, "injected failure must roll back the clear");
        // 2. A missing original: every original is read before the transaction, so the reset is
        //    refused with nothing cleared (no read can fail after the clear any more).
        let gone = vec!["guide.md".to_string(), "tool.py".to_string(), "vanished.py".to_string()];
        let e = originals(&db, &gone).unwrap_err();
        assert!(e.message.contains("vanished.py"));
        assert_eq!(counts(&db, None).unwrap(), before, "a missing original must change nothing");
        // 3. Success path for contrast: same counts after a full rebuild.
        crate::admit::rebuild(&db, Some(&root), &read, &mut |q: Q| { clear(q, &keys)?; Ok(J::Null) }, &mut |_q: Q| Ok(J::Null)).unwrap();
        assert_eq!(counts(&db, None).unwrap()["records"], before["records"]);
        drop(db);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
