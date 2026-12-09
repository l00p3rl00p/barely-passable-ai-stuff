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

fn confirmed(a: &J, op: &str) -> Result<(), Fault> {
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

fn set_cleared(db: &Db, keys: &[String]) -> Result<(), Fault> {
    let v = value_list(encode(&json!(keys), None));
    db.q("MERGE (n:JConfig {id:$id}) SET n.value=$v", vec![("id", s(CLEARED)), ("v", v)]).map_err(native)?;
    Ok(())
}

/// Admitted source keys (admission receipts plus sources cleared by reset_all and not yet
/// rebuilt), split into local and remote.
fn admitted(db: &Db) -> Result<(Vec<String>, Vec<String>), Fault> {
    let mut keys: BTreeSet<String> = db.q("MATCH (r:JReceipt) RETURN r.sourceKey", vec![]).map_err(native)?
        .into_iter().filter_map(|r| r[0].as_str().map(str::to_string)).collect();
    keys.extend(cleared(db)?);
    Ok(keys.into_iter().partition(|k| !k.starts_with("remote/")))
}

/// The local source keys a `sources` selection names: "." or omitted = all; a relative or absolute
/// path under the root = that source or every admitted source below that folder.
fn select(db: &Db, a: &J, local: &[String]) -> Result<Vec<String>, Fault> {
    let Some(sel) = a["sources"].as_array() else { return Ok(local.to_vec()) };
    let root = root(db);
    let mut out = BTreeSet::new();
    for v in sel {
        let raw = v.as_str().unwrap_or("");
        if raw.starts_with("remote/") || (raw.contains("://") && !raw.starts_with("file://")) {
            return Err(crate::ops::unsupported(format!("{raw}: remote sources cannot be re-admitted by this runtime, so their knowledge is not reset")))
        }
        let p = raw.strip_prefix("file://").unwrap_or(raw);
        let rel = match (&root, std::path::Path::new(p).is_absolute()) {
            (Some(r), true) => std::path::Path::new(p).strip_prefix(r).map(|x| x.to_string_lossy().replace('\\', "/"))
                .map_err(|_| fault("invalid_scope", format!("{raw} is outside this database's source root {}", r.display())))?,
            _ => p.trim_end_matches('/').to_string(),
        };
        let hit: Vec<&String> = local.iter().filter(|k| rel == "." || rel.is_empty() || **k == rel || k.starts_with(&format!("{rel}/"))).collect();
        if hit.is_empty() { return Err(fault("invalid_input", format!("{raw} names no admitted source; native_list_sources_ladybug lists them; nothing changed"))) }
        out.extend(hit.into_iter().cloned());
    }
    Ok(out.into_iter().collect())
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

fn edge_json(e: &[J]) -> J {
    json!({"target": e[0], "edgeKey": e[1], "predicate": e[2], "origin": e[3], "qualification": e[4], "ordinal": e[5], "childKey": e[6], "sourceVersion": e[7],
        "data": if e[8].is_null() { J::Null } else { crate::values::decode(&e[8], None).unwrap_or(J::Null) }})
}

/// MERGE recorded relations (subject id + edge JSON) back, set-based. Callers check endpoints.
fn write_edges(tx: &crate::db::Tx, edges: &[(String, J)]) -> Result<(), Fault> {
    if edges.is_empty() { return Ok(()) }
    let ety = T::Struct { fields: vec![("a".into(), T::String), ("t".into(), T::String), ("k".into(), T::String), ("p".into(), T::String), ("o".into(), T::String), ("q".into(), T::String),
        ("n".into(), T::Int64), ("c".into(), T::String), ("v".into(), T::String), ("d".into(), value_list_type())] };
    let opt = |v: &J| v.as_str().map(s).unwrap_or(Value::Null(T::String));
    let rows: Vec<Value> = edges.iter().map(|(a, e)| Value::Struct(vec![("a".into(), s(a)), ("t".into(), opt(&e["target"])), ("k".into(), opt(&e["edgeKey"])), ("p".into(), opt(&e["predicate"])),
        ("o".into(), opt(&e["origin"])), ("q".into(), opt(&e["qualification"])), ("n".into(), e["ordinal"].as_i64().map(Value::Int64).unwrap_or(Value::Null(T::Int64))),
        ("c".into(), opt(&e["childKey"])), ("v".into(), opt(&e["sourceVersion"])),
        ("d".into(), if e["data"].is_null() { Value::Null(value_list_type()) } else { value_list(encode(&e["data"], None)) })])).collect();
    for part in rows.chunks(256) {
        tx.q("UNWIND $rows AS r MATCH (a:JItem {id:r.a}),(b:JItem {id:r.t}) MERGE (a)-[e:JEdge {edgeKey:r.k}]->(b) SET e.predicate=r.p, e.origin=r.o, e.qualification=r.q, e.ordinal=r.n, e.childKey=r.c, e.sourceVersion=r.v, e.data=r.d",
            vec![("rows", Value::List(ety.clone(), part.to_vec()))]).map_err(native)?;
    }
    Ok(())
}

/// Relations from positions outside the selection into it (another source's accepted discovery,
/// links_to, part_of). Removing the selection would detach them; they are captured first and
/// restored to identical re-admitted IDs afterwards.
fn boundary(db: &Db, keys: &[String]) -> Result<Vec<(String, J)>, Fault> {
    Ok(db.q(&format!("MATCH (a:JItem)-[e:JEdge]->(b:JItem) WHERE NOT a.sourceKey IN $k AND b.sourceKey IN $k RETURN a.id, {EDGE_COLS}"), vec![("k", str_list(keys))]).map_err(native)?
        .into_iter().map(|r| (r[0].as_str().unwrap_or("").to_string(), edge_json(&r[1..]))).collect())
}

fn restore_boundary(db: &Db, edges: Vec<(String, J)>) -> Result<J, Fault> {
    let targets: Vec<String> = edges.iter().filter_map(|(_, e)| e["target"].as_str().map(str::to_string)).collect();
    let present: BTreeSet<String> = db.q("MATCH (b:JItem) WHERE b.id IN $t RETURN b.id", vec![("t", str_list(&targets))]).map_err(native)?
        .into_iter().filter_map(|x| x[0].as_str().map(str::to_string)).collect();
    let (ok, lost): (Vec<_>, Vec<_>) = edges.into_iter().partition(|(_, e)| e["target"].as_str().is_some_and(|t| present.contains(t)));
    let tx = db.begin().map_err(native)?;
    write_edges(&tx, &ok)?;
    tx.commit().map_err(native)?;
    Ok(json!({"captured": ok.len() + lost.len(), "restored": ok.len(),
        "unresolved": lost.iter().map(|(a, e)| json!({"subject": a, "target": e["target"], "predicate": e["predicate"], "origin": e["origin"],
            "reason": "the target position was not re-admitted with the same ID (its original changed); the relation is not reattached"})).collect::<Vec<_>>()}))
}

/// Copy every accepted discovery of the selection (touch >= 2) into JRetainedFinding with
/// exactly what reattachment needs: record, touch, hashes and its own outgoing relations.
fn retain(db: &Db, keys: &[String]) -> Result<usize, Fault> {
    let items = db.q("MATCH (n:JItem) WHERE n.sourceKey IN $k AND n.touch >= 2 RETURN n.id, n.version, n.touch, n.record, n.machineHash, n.logicalHash, n.authorHash, n.deterministicAssessment",
        vec![("k", str_list(keys))]).map_err(native)?;
    if items.is_empty() { return Ok(0) }
    let mut rows = vec![];
    for r in &items {
        let id = r[0].as_str().unwrap_or("");
        let record = if r[3].is_null() { J::Null } else { crate::values::decode(&r[3], None).map_err(|e| fault("corrupt_record", format!("{id}: {e}")))? };
        let edges: Vec<J> = db.q(&format!("MATCH (a:JItem {{id:$id}})-[e:JEdge]->(b:JItem) RETURN {EDGE_COLS}"), vec![("id", s(id))]).map_err(native)?
            .iter().map(|e| edge_json(e)).collect();
        let finding = json!({"kind": "retained_accepted_discovery", "id": id, "version": r[1], "touch": r[2], "record": record, "machineHash": r[4],
            "logicalHash": r[5], "authorHash": r[6], "deterministicAssessment": r[7], "relations": edges});
        rows.push(Value::Struct(vec![("op".into(), s(&format!("{RETAINED}{id}"))), ("item".into(), s(id)), ("v".into(), s(r[1].as_str().unwrap_or(""))),
            ("f".into(), value_list(encode(&finding, None)))]));
    }
    let ty = T::Struct { fields: vec![("op".into(), T::String), ("item".into(), T::String), ("v".into(), T::String), ("f".into(), value_list_type())] };
    let tx = db.begin().map_err(native)?;
    for part in rows.chunks(64) {
        tx.q("UNWIND $rows AS r MERGE (f:JRetainedFinding {operationId:r.op}) SET f.item=r.item, f.version=r.v, f.finding=r.f", vec![("rows", Value::List(ty.clone(), part.to_vec()))]).map_err(native)?;
    }
    tx.commit().map_err(native)?;
    Ok(rows.len())
}

/// Remove the projection of the selected sources in one native transaction. Originals, JConfig
/// (scope, keys, request registry), JUse and JRetainedFinding are outside the destruction scope.
fn clear(db: &Db, keys: &[String]) -> Result<(), Fault> {
    let tx = db.begin().map_err(native)?;
    let k = || vec![("k", str_list(keys))];
    tx.q("MATCH (n:JItem) WHERE n.sourceKey IN $k DETACH DELETE n", k()).map_err(native)?;
    tx.q("MATCH (o:JNative),(c:JNativeChunk) WHERE o.sourceKey IN $k AND c.observationId = o.id DELETE c", k()).map_err(native)?;
    tx.q("MATCH (o:JNative) WHERE o.sourceKey IN $k DELETE o", k()).map_err(native)?;
    tx.q("MATCH (r:JReceipt) WHERE r.sourceKey IN $k DELETE r", k()).map_err(native)?;
    tx.commit().map_err(native)
}

/// Reattach retained discoveries whose identical canonical ID (same source version and unit) is
/// active again with the same author hash: record, touch and hashes are restored exactly, and
/// the discovery's own relations are restored where both endpoints exist. Anything else stays
/// retained and is reported unresolved; nothing is inferred.
fn relink(db: &Db) -> Result<(Vec<J>, Vec<J>), Fault> {
    let rows = db.q("MATCH (f:JRetainedFinding) WHERE f.operationId STARTS WITH $p RETURN f.operationId, f.item, f.finding", vec![("p", s(RETAINED))]).map_err(native)?;
    let (mut relinked, mut unresolved) = (vec![], vec![]);
    for r in rows {
        let (op, id) = (r[0].as_str().unwrap_or(""), r[1].as_str().unwrap_or(""));
        let f = crate::values::decode(&r[2], None).map_err(|e| fault("corrupt_record", format!("{op}: {e}")))?;
        let cur = db.q("MATCH (n:JItem {id:$id}) RETURN n.authorHash, n.touch", vec![("id", s(id))]).map_err(native)?;
        let Some(c) = cur.first() else { unresolved.push(json!({"id": id, "reason": "the identical canonical ID was not re-admitted (source changed or not rebuilt); the discovery stays retained"})); continue };
        if c[0] != f["authorHash"] { unresolved.push(json!({"id": id, "reason": "re-admitted position has a different author hash; not reattached"})); continue }
        let edges: Vec<&J> = f["relations"].as_array().into_iter().flatten().collect();
        let targets: Vec<String> = edges.iter().filter_map(|e| e["target"].as_str().map(str::to_string)).collect();
        let present: BTreeSet<String> = db.q("MATCH (b:JItem) WHERE b.id IN $t AND b.active=true RETURN b.id", vec![("t", str_list(&targets))]).map_err(native)?
            .into_iter().filter_map(|x| x[0].as_str().map(str::to_string)).collect();
        let missing: Vec<&str> = targets.iter().filter(|t| !present.contains(*t)).map(String::as_str).collect();
        if !missing.is_empty() { unresolved.push(json!({"id": id, "reason": "relation target(s) not re-admitted; not reattached", "targets": missing})); continue }
        let tx = db.begin().map_err(native)?;
        let rec = if f["record"].is_null() { Value::Null(value_list_type()) } else { value_list(encode(&f["record"], None)) };
        let det = f["deterministicAssessment"].as_str().map(s).unwrap_or(Value::Null(T::String));
        tx.q("MATCH (n:JItem {id:$id}) SET n.record=$r, n.touch=$t, n.machineHash=$m, n.logicalHash=$l, n.deterministicAssessment=$d",
            vec![("id", s(id)), ("r", rec), ("t", Value::Int32(f["touch"].as_i64().unwrap_or(0) as i32)), ("m", s(f["machineHash"].as_str().unwrap_or(""))),
                 ("l", s(f["logicalHash"].as_str().unwrap_or(""))), ("d", det)]).map_err(native)?;
        write_edges(&tx, &edges.iter().map(|e| (id.to_string(), (*e).clone())).collect::<Vec<_>>())?;
        tx.q("MATCH (f:JRetainedFinding {operationId:$op}) DELETE f", vec![("op", s(op))]).map_err(native)?;
        tx.commit().map_err(native)?;
        relinked.push(json!({"id": id, "touch": f["touch"], "relations": edges.len()}));
    }
    Ok((relinked, unresolved))
}

/// reset_knowledge: remove the selected sources' projection and rebuild it from the originals.
pub fn reset_knowledge(db: &Db, a: &J) -> Done {
    confirmed(a, "reset_knowledge")?;
    let (local, remote) = admitted(db)?;
    let keys = select(db, a, &local)?;
    // Nothing admitted yet: a rebuild of the whole root is just a scan.
    if keys.is_empty() && a["sources"].is_null() && remote.is_empty() {
        return Err(fault("invalid_input", "nothing admitted in this database; use scan_ladybug to admit sources; nothing changed"))
    }
    originals_present(db, &keys)?;
    writable(db, "reset_knowledge")?;
    let before = counts(db, Some(&keys))?;
    let retained = retain(db, &keys)?;
    let edges_in = boundary(db, &keys)?;
    clear(db, &keys)?;
    // Rebuild at touch 0 through the one admission path.
    let (scan_outcome, scan) = if keys.is_empty() { ("no_op", json!({})) } else { crate::admit::scan(db, &json!({"sources": keys}))? };
    // Sources rebuilt here are no longer pending from a reset_all.
    let pending: Vec<String> = cleared(db)?.into_iter().filter(|k| !keys.contains(k)).collect();
    set_cleared(db, &pending)?;
    let (relinked, unresolved) = relink(db)?;
    let inbound = restore_boundary(db, edges_in)?;
    let after = counts(db, Some(&keys))?;
    let failures = scan["receipt"]["failures"].as_array().cloned().unwrap_or_default();
    let lost_inbound = inbound["unresolved"].as_array().is_some_and(|x| !x.is_empty());
    let outcome = if !failures.is_empty() || !unresolved.is_empty() || lost_inbound || scan_outcome == "partial" { "partial" } else { "completed" };
    Ok((outcome, json!({"receipt": {"scope": a["scope"], "sources": keys, "before": before, "after": after,
        "removed": {"records": before["records"], "relations": before["relations"], "native_observations": before["native_observations"], "receipts": before["receipts"]},
        "rebuilt": {"sources": scan["receipt"]["sources_completed"], "records": scan["receipt"]["admitted"], "failures": failures, "touch": 0},
        "retained": {"originals": "unchanged (never written)", "accepted_discoveries": retained, "learned_use": "unchanged (resonance is a separate domain; resonance_reset selects it)",
            "remote_sources_not_reset": remote, "other_databases": "unchanged"},
        "relinked_findings": relinked, "unresolved_findings": unresolved, "inbound_relations": inbound,
        "next": "enrich_deterministic_ladybug re-derives touch-1 access for the rebuilt positions"}})))
}

/// reset_enrichment: remove derived (touch-1) enrichment and derived access; keep knowledge,
/// accepted discoveries (touch >= 2, untouched) and learned use.
pub fn reset_enrichment(db: &Db, a: &J) -> Done {
    confirmed(a, "reset_enrichment")?;
    let ids: Option<Vec<String>> = a["ids"].as_array().map(|x| x.iter().filter_map(|v| v.as_str().map(str::to_string)).collect());
    if let Some(ids) = &ids {
        let found: BTreeSet<String> = db.q("MATCH (n:JItem) WHERE n.id IN $i RETURN n.id", vec![("i", str_list(ids))]).map_err(native)?
            .into_iter().filter_map(|r| r[0].as_str().map(str::to_string)).collect();
        let unknown: Vec<&String> = ids.iter().filter(|i| !found.contains(*i)).collect();
        if !unknown.is_empty() { return Err(fault("invalid_identity", format!("unknown id(s) in this database: {}; nothing changed", unknown.iter().take(5).map(|s| s.as_str()).collect::<Vec<_>>().join(", ")))) }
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
    tx.commit().map_err(native)?;
    Ok(("completed", json!({"receipt": {"scope": a["scope"], "ids": ids,
        "removed_derived_state": {"records": before_derived, "touch1_records_returned_to_touch0": t1.len(), "deterministic_relations": det_edges,
            "fields": ["deterministicAssessment", "vec", "ngramVec", "semanticVec", "candidateInput", "semanticSpace", "touch-1 record extension"]},
        "retained": {"knowledge": "admitted records, native relations and observations unchanged", "accepted_discoveries": kept, "learned_use": "unchanged", "originals": "unchanged"},
        "resonance_effect": "none (learned use retained; resonance_reset is separate)",
        "next": "enrich_deterministic_ladybug re-derives touch-1 access"}})))
}

/// reset_all: clear the native projections of every local source; keep originals, source
/// registrations (scope, root, JConfig), accepted discoveries (retained) and learned use.
pub fn reset_all(db: &Db, a: &J) -> Done {
    confirmed(a, "reset_all")?;
    let (local, remote) = admitted(db)?;
    let projected = db.q("MATCH (r:JReceipt) WHERE NOT r.sourceKey STARTS WITH 'remote/' RETURN count(r)", vec![]).map_err(native)?
        .first().and_then(|r| r[0].as_i64()).unwrap_or(0);
    if projected == 0 {
        return Ok(("no_op", json!({"receipt": {"scope": a["scope"], "cleared": {"records": 0}, "remote_sources_not_reset": remote, "reason": "no local projection to clear"}})))
    }
    originals_present(db, &local)?;
    writable(db, "reset_all")?;
    let before = counts(db, None)?;
    let retained = retain(db, &local)?;
    set_cleared(db, &local)?;
    clear(db, &local)?;
    let after = counts(db, None)?;
    Ok(("completed", json!({"receipt": {"scope": a["scope"], "before": before, "after": after,
        "cleared": {"sources": local.len(), "records": before["records"].as_i64().unwrap_or(0) - after["records"].as_i64().unwrap_or(0),
            "relations": before["relations"].as_i64().unwrap_or(0) - after["relations"].as_i64().unwrap_or(0),
            "native_observations": before["native_observations"].as_i64().unwrap_or(0) - after["native_observations"].as_i64().unwrap_or(0),
            "receipts": before["receipts"].as_i64().unwrap_or(0) - after["receipts"].as_i64().unwrap_or(0)},
        "retained": {"originals": "unchanged (never written)", "source_root": root(db).map(|r| r.display().to_string()), "durable_findings": retained,
            "learned_use": "unchanged (resonance_reset selects it)", "configuration": "unchanged", "remote_sources_not_reset": remote, "other_databases": "unchanged"},
        "next": "reset_knowledge_ladybug {confirm:true} rebuilds from the originals and reattaches retained discoveries; scan_ladybug admits without reattaching"}})))
}
