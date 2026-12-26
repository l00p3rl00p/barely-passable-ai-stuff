//! Public operations over admitted native knowledge.
//! SDF Public operations §8 / Retrieval §9: Get, Neighbors, Search and Answer read the
//! admitted database only. No operation here reads an original source; original
//! evidence is the separate, explicit Resolve operation (spec §3.2–§3.5).
use lbug::{LogicalType, Value};
use serde_json::{json, Map, Value as J};

use crate::db::Db;
use crate::values::decode;

pub const DEST: &str = "ladybug";

/// Typed operation failure: code, message, outcome (SDF typed read failures).
#[derive(Debug)]
pub struct Fault { pub code: &'static str, pub message: String, pub outcome: &'static str }
pub fn fault(code: &'static str, message: impl Into<String>) -> Fault { Fault { code, message: message.into(), outcome: "failed" } }
pub fn unsupported(message: impl Into<String>) -> Fault { Fault { code: "unsupported_operation", message: message.into(), outcome: "unsupported" } }
fn native(e: String) -> Fault { fault("native_failure", e) }

pub type Done = Result<(&'static str, J), Fault>;

const ID_RE_LEN: usize = 7 + 64;
fn valid_id(id: &str) -> bool { id.len() == ID_RE_LEN && id.starts_with("ukc:v1:") && id[7..].bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) }
fn s(v: &str) -> Value { Value::String(v.to_string()) }
fn i(v: i64) -> Value { Value::Int64(v) }
fn str_list(xs: &[String]) -> Value { Value::List(LogicalType::String, xs.iter().map(|x| s(x)).collect()) }

/// Physical JItem columns read for a record (compact_record.NAMES without vectors).
const ITEM: &str = "n.id,n.sourceKey,n.version,n.active,n.kind,n.unitKey,n.startByte,n.endByte,n.startChar,n.endChar,n.nameFromSpan,n.locationUnit,n.name,n.lexical,n.nativeId,n.spanHash,n.authorHash,n.machineHash,n.logicalHash,n.touch,n.hasLink,n.record";
const EDGE: &str = "a.id,b.id,e.edgeKey,e.predicate,e.origin,e.qualification,e.ordinal,e.childKey,e.sourceVersion,e.data";

/// Source registration metadata (JConfig remote:<key>), never fetched.
fn remote_meta(db: &Db, key: &str) -> Option<J> { db.config(&format!("remote:{key}")).ok().flatten() }

/// Build the recorded common record (ukc/1) from stored values only.
/// Values that were never recorded are reported as such, never invented or re-derived
/// from the original (SDF common record §3.1, spec §3.1/§3.2).
fn record(db: &Db, row: &[J]) -> Result<J, Fault> {
    let (id, key, version) = (row[0].as_str().unwrap_or(""), row[1].as_str().unwrap_or(""), row[2].as_str().unwrap_or(""));
    let span = if row[6].is_null() { J::Null } else { json!([row[6], row[7]]) };
    let native_id = row[14].as_str().unwrap_or("");
    let extra = if row[21].is_null() { json!({"proximity":{"status":"unknown"},"findings":[]}) } else { decode(&row[21], None).map_err(|e| fault("corrupt_record", e))? };
    // Recorded native observation metadata (no original read): parser and storage mode.
    let meta = db.q("MATCH (s:JNative {id:$id}) RETURN s.payload, s.sourceText IS NOT NULL", vec![("id", s(native_id))]).map_err(native)?;
    let (parser, storage, has_text) = match meta.first() {
        Some(r) => { let m = decode(&r[0], None).unwrap_or(J::Null); (m["parser"].clone(), m["storage"].clone(), r[1].as_bool().unwrap_or(false)) }
        None => (J::Null, J::Null, false),
    };
    // Lexical value: stored column, or the recorded native text span (ingest mode).
    let mut lexical = row[13].clone();
    let mut name = row[12].clone();
    let mut value_status = "recorded";
    if lexical.is_null() && !row[8].is_null() && has_text {
        // Code-point span cut in Rust (crate::text::cp_slice; Cypher substring counts graphemes).
        let texts = crate::text::native_texts(db, &[native_id.to_string()]).map_err(native)?;
        lexical = texts.get(native_id).map(|t| J::String(crate::text::cp_slice(t, row[8].as_i64().unwrap_or(0), row[9].as_i64().unwrap_or(0)))).unwrap_or(J::Null);
        if row[10].as_bool().unwrap_or(false) { name = lexical.clone() }
    } else if lexical.is_null() && !row[8].is_null() {
        value_status = "not_recorded";
    } else if lexical.is_null() && storage == "external-reference-v1" {
        value_status = "not_recorded";
    }
    let relations = db.q(&format!("MATCH (a:JItem)-[e:JEdge]->(b:JItem) WHERE a.id=$id RETURN {EDGE} ORDER BY e.ordinal,e.edgeKey LIMIT 501"), vec![("id", s(id))]).map_err(native)?;
    let truncated = relations.len() > 500;
    let relations: Vec<J> = relations.iter().take(500).map(|r| edge(r)).collect::<Result<_, _>>()?;
    let findings = extra["findings"].clone();
    Ok(json!({
        "schema": "ukc/1", "id": id,
        "source": {"authority": db.authority, "key": key, "version": version},
        "kind": row[4], "unit_key": row[5], "normalization": "ladybug-universal-v1",
        "location": {"status": if span.is_null() {"unknown"} else {"known"}, "unit": row[11], "span": span},
        "relations": relations, "relations_truncated": truncated,
        "proximity": extra["proximity"],
        "values": {"name": name, "lexical": lexical},
        "values_status": value_status,
        "native": {"parser": parser, "observation_id": native_id, "storage": storage,
                   "value": J::Null, "value_status": "recorded_observation_not_expanded; use native_observation_ladybug"},
        "evidence": {"source_sha256": version.trim_start_matches("sha256:"), "span_sha256": row[15]},
        "lifecycle": {"touch": row[19]},
        "findings": findings,
        "evolution": {"profile": "ladybug-logical-v1", "author_sha256": row[16], "machine_sha256": row[17], "logical_sha256": row[18]},
    }))
}

/// Recorded JEdge row -> SDF relation (compact_record.unpack_edge, without re-derivation).
/// JEdge row -> SDF relation (shared with graph.rs).
pub(crate) fn edge(r: &[J]) -> Result<J, Fault> {
    let mut e = Map::new();
    e.insert("subject".into(), r[0].clone());
    e.insert("target".into(), r[1].clone());
    e.insert("predicate".into(), r[3].clone());
    e.insert("origin".into(), r[4].clone());
    e.insert("qualification".into(), r[5].clone());
    if r[9].is_null() {
        e.insert("order".into(), r[6].clone());
        e.insert("evidence".into(), json!({"child_key": r[7], "source_version": r[8]}));
    } else {
        let d = decode(&r[9], None).map_err(|x| fault("corrupt_record", x))?;
        if d.get("subject").is_some() { return Ok(d) }
        let mut ev = d["evidence"].as_object().cloned().unwrap_or_default();
        if !r[8].is_null() { ev.insert("source_version".into(), r[8].clone()); }
        if !r[7].is_null() { ev.insert("child_key".into(), r[7].clone()); }
        if d.get("references_from_finding").is_some() { ev.insert("references".into(), json!({"status":"recorded_in_finding","operation_id": ev.get("operation_id").cloned().unwrap_or(J::Null)})); }
        e.insert("evidence".into(), J::Object(ev));
        if let Some(x) = d["extra"].as_object() { for (k, v) in x { e.insert(k.clone(), v.clone()); } }
        if !r[6].is_null() { e.insert("order".into(), r[6].clone()); }
    }
    Ok(J::Object(e))
}

fn item_row(db: &Db, id: &str) -> Result<Vec<J>, Fault> {
    if !valid_id(id) { return Err(fault("invalid_identity", "malformed canonical id")) }
    let rows = db.q(&format!("MATCH (n:JItem {{id:$id}}) RETURN {ITEM}"), vec![("id", s(id))]).map_err(native)?;
    rows.into_iter().next().ok_or_else(|| fault("invalid_identity", "unknown_id"))
}

/// Get: the recorded record, independent of the original (spec §3.2).
pub fn get(db: &Db, a: &J) -> Done {
    let row = item_row(db, a["id"].as_str().unwrap_or(""))?;
    let active = row[3].as_bool().unwrap_or(false);
    let rec = record(db, &row)?;
    let key = row[1].as_str().unwrap_or("").to_string();
    let mode = remote_meta(db, &key).and_then(|m| m["mode"].as_str().map(str::to_string)).unwrap_or_else(|| "ingest".into());
    let mut out = json!({"record": rec, "active": active,
        "source_status": "not_checked",
        "source_access": {"mode": mode, "read": false, "meaning": "record returned from admitted knowledge; use resolve_ladybug to verify the original"}});
    // Req-11/40 vector clause: the stored vector values of each profile, read-only, exactly as
    // the store records them (common-record proximity; no encoder runs here).
    if a["options"]["include_vectors"] == true { out["vectors"] = crate::okf::vectors(db, a["id"].as_str().unwrap_or(""))?; }
    if a["options"]["okf"] == true { out["okf"] = json!(crate::okf::representation(db, a["id"].as_str().unwrap_or(""), &out["record"], out["active"] == true)?); }
    Ok(("completed", out))
}

/// Neighbors: native recorded relations only (spec §3.4); bounded traversal via `filters`.
pub fn neighbors(db: &Db, a: &J) -> Done {
    let id = a["id"].as_str().unwrap_or("");
    let row = item_row(db, id)?;
    let _ = row;
    let f = &a["filters"];
    // Advertised graph algorithms (filters.algorithm / filters.target, MCP-09) run on the bounded
    // recorded view graph::traverse builds; before, these filters were accepted by the schema but
    // ignored. No cursor: the algorithm answers over one bounded view, and a gap (no path within
    // the view, a cycle for topological order) is reported as incomplete coverage (partial).
    if f.get("algorithm").is_some() || f.get("target").is_some() {
        if f.get("cursor").is_some() { return Err(fault("invalid_input", "filters.cursor does not apply to filters.algorithm; raise filters.limit/node_limit or traverse from returned ids")) }
        let view = crate::graph::traverse(db, id, f)?;
        let outcome = if view["coverage"]["complete"] == json!(true) { "completed" } else { "partial" };
        return Ok((outcome, view));
    }
    let direction = f["direction"].as_str().unwrap_or("both");
    let page = f["limit"].as_i64().unwrap_or(20).clamp(1, 100);
    // Stateless continuation (MCP-04): the cursor carries only the edge offset into this exact
    // deterministic traversal (edges ordered by edgeKey per frontier node), bound to the id, the
    // other filters and the database. It holds no server state, so it never expires; a cursor
    // presented with a different request is refused, never reinterpreted (mcp-operations.md:106).
    let mut sel = f.as_object().cloned().unwrap_or_default();
    sel.remove("cursor"); sel.remove("limit");
    let bind = crate::text::sha_hex(serde_json::to_string(&json!([id, sel, db.binding])).unwrap_or_default().as_bytes())[..16].to_string();
    let offset: i64 = match f["cursor"].as_str() {
        None => 0,
        Some(c) => {
            let parsed = base64::Engine::decode(&base64::engine::general_purpose::URL_SAFE_NO_PAD, c).ok()
                .and_then(|b| serde_json::from_slice::<J>(&b).ok());
            match parsed {
                Some(v) if v["b"].as_str() == Some(bind.as_str()) && v["o"].as_i64().is_some_and(|o| o > 0) => v["o"].as_i64().unwrap(),
                Some(v) if v["o"].is_i64() => return Err(fault("retrieval_cursor_scope_mismatch", "this cursor belongs to a different neighbors request; repeat the same id, scope and filters (filters.limit may change)")),
                _ => return Err(fault("invalid_input", "filters.cursor is not a cursor returned by neighbors_ladybug")),
            }
        }
    };
    // Traversal cost is bounded: a page may start at most 10 000 edges in.
    if offset > 10_000 { return Err(fault("invalid_input", "filters.cursor is beyond the 10000-edge traversal bound; narrow with relation_types, direction or hops")) }
    let limit = offset + page;
    let kinds: Vec<String> = f["relation_types"].as_array().map(|x| x.iter().filter_map(|v| v.as_str().map(str::to_string)).collect()).unwrap_or_default();
    let hops = f["hops"].as_i64().unwrap_or(1).clamp(1, 3);
    let node_limit = f["node_limit"].as_i64().unwrap_or(100).clamp(1, 100) as usize;
    let mut seen = vec![id.to_string()];
    let mut frontier = vec![id.to_string()];
    let mut edges: Vec<J> = vec![];
    let mut keys = std::collections::HashSet::new();
    let mut truncated = false;
    for _ in 0..hops {
        let mut next = vec![];
        for u in &frontier {
            let pred = match direction { "incoming" => "b.id=$id", "outgoing" => "a.id=$id", _ => "(a.id=$id OR b.id=$id)" };
            let mut q = format!("MATCH (a:JItem)-[e:JEdge]->(b:JItem) WHERE {pred} AND a.active=true AND b.active=true");
            let mut p = vec![("id", s(u)), ("limit", i(limit + 1))];
            if !kinds.is_empty() { q.push_str(" AND e.predicate IN $kinds"); p.push(("kinds", str_list(&kinds))); }
            q.push_str(&format!(" RETURN {EDGE} ORDER BY e.edgeKey LIMIT $limit"));
            let rows = db.q(&q, p).map_err(native)?;
            if rows.len() as i64 > limit { truncated = true }
            for r in rows.iter().take(limit as usize) {
                let k = r[2].as_str().unwrap_or("").to_string();
                if edges.len() as i64 >= limit && !keys.contains(&k) { truncated = true; continue }
                let v = if r[0].as_str() == Some(u.as_str()) { r[1].as_str() } else { r[0].as_str() }.unwrap_or("").to_string();
                if !seen.contains(&v) {
                    if seen.len() >= node_limit { truncated = true; continue }
                    seen.push(v.clone()); next.push(v);
                }
                if keys.insert(k) { edges.push(edge(r)?) }
            }
        }
        frontier = next;
        if frontier.is_empty() { break }
    }
    // The caller's edge/node limits are page bounds, not incomplete coverage (mcp-operations.md:105):
    // truncation is reported in pagination with a usable next_cursor; coverage stays about the
    // relations searched.
    let edges: Vec<J> = edges.into_iter().skip(offset as usize).collect();
    let more_edges = truncated && (edges.len() as i64) >= page;
    let next = more_edges.then(|| base64::Engine::encode(&base64::engine::general_purpose::URL_SAFE_NO_PAD,
        serde_json::to_vec(&json!({"o": offset + page, "b": bind})).unwrap_or_default()));
    let continuation = if next.is_some() { "pass pagination.next_cursor as filters.cursor with the same id, scope and filters" }
        else if truncated { "node_limit reached: raise filters.node_limit (max 100) or traverse from returned ids" } else { "exhausted" };
    Ok(("completed", json!({"edges": edges, "ids": seen,
        "pagination": {"edge_limit": page, "offset": offset, "node_limit": node_limit, "returned_edges": edges.len(), "has_more": truncated, "next_cursor": next,
                       "continuation": continuation},
        "coverage": {"complete": true, "limitations": [], "hops": hops, "node_limit": node_limit, "edge_limit": page,
                     "basis": "recorded native relations; originals not read"}})))
}

pub fn list_projects(db: &Db) -> Done { Ok(("completed", json!({"projects": [{"project": db.authority}]}))) }

/// Registered sources from native receipts and registrations; no source is read.
pub fn list_sources(db: &Db) -> Done {
    let mut out: std::collections::BTreeMap<String, J> = Default::default();
    for r in db.q("MATCH (r:JReceipt) RETURN r.sourceKey,r.version,r.count", vec![]).map_err(native)? {
        let k = r[0].as_str().unwrap_or("").to_string();
        out.insert(k.clone(), json!({"key": k, "locator": k, "mode": "ingest", "kind": "file", "version": r[1], "count": r[2], "state": "admitted"}));
    }
    for r in db.q("MATCH (c:JConfig) WHERE c.id STARTS WITH 'remote:' RETURN c.id,c.value", vec![]).map_err(native)? {
        let k = r[0].as_str().unwrap_or("")["remote:".len()..].to_string();
        let m = decode(&r[1], None).unwrap_or(J::Null);
        let url = m["url"].as_str().unwrap_or("");
        let kind = crate::resolve::scheme(url).unwrap_or("https");
        let e = out.entry(k.clone()).or_insert_with(|| json!({"key": k, "version": null, "count": 0, "state": "registered_pending"}));
        e["locator"] = json!(url); e["mode"] = m["mode"].clone(); e["kind"] = json!(kind);
        if let Some(h) = m.get("parser_hint") { e["parser_hint"] = h.clone(); }
    }
    Ok(("completed", json!({"sources": out.into_values().collect::<Vec<_>>()})))
}

/// The source inventory as JSONL: one reference per line, to select from and admit with scan
/// (`source` goes in `sources`, `source_mode` in `source_mode`). No positions, vectors or payloads.
pub fn export_sources(db: &Db) -> Done {
    let (outcome, data) = list_sources(db)?;
    let mut lines = String::new();
    for row in data["sources"].as_array().into_iter().flatten() {
        let mut line = json!({"source": row["locator"], "source_mode": row["mode"], "key": row["key"], "version": row["version"]});
        if let Some(h) = row.get("parser_hint") { line["parser_hint"] = h.clone(); }
        lines.push_str(&crate::admit::dump(&line));
        lines.push('\n');
    }
    Ok((outcome, json!({"format": "jsonl", "sources": data["sources"].as_array().map_or(0, Vec::len), "inventory": lines})))
}

/// Status summary: native counts only; no audit, no source access (spec §5).
pub fn status(db: &Db, a: &J) -> Done {
    let mode = a["mode"].as_str().unwrap_or("summary");
    if mode != "summary" { return Err(unsupported("status audit mode is not yet available in the Rust runtime; use mode:summary")) }
    let one = |q: &str| db.q(q, vec![]).map(|r| r.first().map(|x| x[0].clone()).unwrap_or(J::Null)).map_err(native);
    let mut by_touch = Map::new();
    for r in db.q("MATCH (n:JItem) WHERE n.active=true RETURN n.touch, count(*)", vec![]).map_err(native)? {
        by_touch.insert(r[0].to_string(), r[1].clone());
    }
    let size = std::fs::metadata(&db.path).map(|m| m.len()).unwrap_or(0);
    let wal = std::fs::metadata(format!("{}.wal", db.path.display())).map(|m| m.len()).unwrap_or(0);
    Ok(("completed", json!({"status": {"mode": "summary", "health": "not_audited", "service": "available",
        "records": {"total": one("MATCH (n:JItem) RETURN count(*)")?, "active": one("MATCH (n:JItem) WHERE n.active=true RETURN count(*)")?, "by_touch": by_touch},
        "relations": one("MATCH ()-[e:JEdge]->() RETURN count(*)")?,
        "sources": one("MATCH (r:JReceipt) RETURN count(*)")?,
        "storage": {"database_bytes": size, "wal_bytes": wal},
        "meaning": "service availability and native counts; integrity is a separate audit, source accessibility is not checked"}})))
}

/// Answer count/list from recorded values for the selector actually asked (spec §3.5):
/// no admission audit, no source reads; returned-count never presented as total.
/// Recorded admission state for answer coverage (spec §3.5): read from JReceipt / JConfig only,
/// never by opening, hashing or fetching any original. Returns limitations.
fn admission_state(db: &Db) -> Result<Vec<String>, Fault> {
    let mut out = vec![];
    // Registered remote sources that have no admission receipt are not in the counted knowledge.
    let r = db.q("MATCH (c:JConfig) WHERE c.id STARTS WITH 'remote:' WITH substring(c.id,8,size(c.id)) AS k OPTIONAL MATCH (r:JReceipt {sourceKey:k}) WITH k,r WHERE r IS NULL RETURN count(k)", vec![]).map_err(native)?;
    let pending = r.first().and_then(|x| x[0].as_i64()).unwrap_or(0);
    if pending > 0 { out.push(format!("Project admission incomplete: {pending} registered source(s) without an admission receipt")) }
    // An unfinished administrative rebuild means recorded knowledge is mid-replacement.
    if let Some(plan) = db.config("source-rebuild").map_err(native)? {
        if plan.get("complete").and_then(|x| x.as_bool()) != Some(true) { out.push("Project admission incomplete: source rebuild pending".into()) }
    }
    Ok(out)
}

pub fn answer(db: &Db, a: &J) -> Done {
    let q = &a["question"];
    let kind = q["kind"].as_str().unwrap_or("");
    let query = q["query"].as_str().unwrap_or("");
    let method = q["method"].as_str().unwrap_or("lexical");
    match kind {
        "count" => {
            let pred = match method {
                "structural" => "n.sourceKey=$q",
                "exact" => "(n.id=$q OR n.sourceKey=$q OR n.name=$q)",
                "lexical" => "(lower(n.sourceKey) CONTAINS lower($q) OR lower(coalesce(n.name,'')) CONTAINS lower($q) OR lower(coalesce(n.lexical,'')) CONTAINS lower($q))",
                _ => return Err(unsupported(format!("count by {method} is not yet available in the Rust runtime"))),
            };
            let rows = db.q(&format!("MATCH (n:JItem),(s:JNative) WHERE s.id=n.nativeId AND n.active=true AND {pred} RETURN count(n)"), vec![("q", s(query))]).map_err(native)?;
            let mut value = rows.first().map(|r| r[0].clone()).unwrap_or(json!(0));
            if method == "lexical" {
                // Ingest-mode spans (no lexical column): narrowed by the source text in Cypher, then
                // the code-point span is checked exactly in Rust.
                let cand = db.q("MATCH (n:JItem),(s:JNative) WHERE s.id=n.nativeId AND n.active=true AND n.lexical IS NULL AND n.startChar IS NOT NULL
                    AND lower(s.sourceText) CONTAINS lower($q) AND NOT (lower(n.sourceKey) CONTAINS lower($q) OR lower(coalesce(n.name,'')) CONTAINS lower($q))
                    RETURN n.id, n.nativeId, n.startChar, n.endChar", vec![("q", s(query))]).map_err(native)?;
                let ql = query.to_lowercase();
                let extra = crate::text::span_filter(db, cand, &|t| t.to_lowercase().contains(&ql)).map_err(native)?.len() as i64;
                value = json!(value.as_i64().unwrap_or(0) + extra);
            }
            let mut limitations: Vec<String> = admission_state(db)?;
            if method == "lexical" {
                if crate::search::untexted_sources(db, "")? > 0 { limitations.push("reference-only sources without recorded text are not lexically counted; total over original text unknown".into()) }
            }
            let complete = limitations.is_empty();
            // An incomplete count still names what was found, as leads to verify (register row 34).
            let leads = if complete { json!([]) } else { crate::search::search(db, &json!({"query": query, "method": method, "scope": a["scope"], "options": {"limit": 10}}))?.1["results"].clone() };
            Ok((if complete { "completed" } else { "partial" }, json!({"answer": {"kind": kind, "value": if complete { value.clone() } else { J::Null }},
                "evidence": [{"method": method, "query": query, "admitted_matches": value}], "leads": leads,
                "coverage": {"complete": complete, "limitations": limitations, "basis": "count over admitted native knowledge for this selector",
                    "original_freshness": {"status": "not_checked", "meaning": "originals were not read; currency against current sources is established only by resolve or an explicit maintenance audit"}}})))
        }
        "list" => {
            let limit = q["options"]["limit"].as_i64().unwrap_or(50);
            // List is a composition of search, so preserve the caller's supported selectors.
            let (_, d) = crate::search::search(db, &json!({"query": query, "method": method, "scope": a["scope"], "options": q["options"]}))?;
            let ids: Vec<J> = d["results"].as_array().unwrap().iter().map(|h| h["id"].clone()).collect();
            let mut limitations: Vec<J> = d["coverage"]["limitations"].as_array().cloned().unwrap_or_default();
            limitations.extend(admission_state(db)?.into_iter().map(J::from));
            // A list answer is the population, not a page: a truncated page cannot be complete
            // (mcp-operations.md deterministic answer: never treat a top-k result as the population).
            if d["pagination"]["has_more"] == json!(true) {
                limitations.push(json!(format!("list bounded at {limit} of {} matching; raise options.limit (max 200)", d["pagination"]["matching"])));
            }
            let complete = limitations.is_empty();
            Ok((if complete { "completed" } else { "partial" }, json!({"answer": {"kind": kind, "value": ids}, "evidence": d["results"], "leads": [],
                "coverage": {"complete": complete, "limitations": limitations, "limit": limit,
                    "original_freshness": {"status": "not_checked", "meaning": "originals were not read; resolve verifies currency"}}})))
        }
        // get / resolve / neighbors compose the existing primitives (mcp-operations.md:63: "may
        // compose existing supported read operations"); same scope, same authorization, same result.
        "get" | "resolve" | "neighbors" => {
            let id = q["id"].clone();
            let (outcome, d) = match kind {
                "get" => get(db, &json!({"id": id})),
                "resolve" => crate::resolve::resolve(db, &json!({"id": id})),
                _ => neighbors(db, &json!({"id": id, "filters": q.get("filters").cloned().unwrap_or(J::Null)})),
            }?;
            let (value, mut limitations) = match kind {
                "get" => (d["record"].clone(), vec![]),
                "resolve" => (d["source"].clone(), vec![]),
                _ => (d["edges"].clone(), vec![]),
            };
            if kind == "neighbors" && d["pagination"]["has_more"] == json!(true) {
                // A bounded edge list declares its bound (:65); the next page is neighbors_ladybug's cursor.
                limitations.push(format!("edges bounded at {} per page; more exist: call neighbors_ladybug with filters.cursor = {}",
                    d["pagination"]["edge_limit"], d["pagination"]["next_cursor"]));
            }
            let complete = limitations.is_empty();
            let mut evidence = vec![json!({"operation": kind, "id": id})];
            if let Some(r) = d.get("retrieval_receipt") { evidence[0]["retrieval_receipt"] = r.clone() }
            Ok((if complete { outcome } else { "partial" }, json!({"answer": {"kind": kind, "value": value}, "evidence": evidence, "leads": [],
                "coverage": {"complete": complete, "limitations": limitations,
                    "basis": match kind { "resolve" => "verified original span (resolve)", "get" => "recorded knowledge (get); originals not read", _ => "recorded native relations (neighbors); originals not read" }}})))
        }
        _ => Err(unsupported(format!("answer kind {kind:?} is not available; supported kinds: {}", ANSWER_KINDS.join(", ")))),
    }
}

/// Deterministic answer kinds this runtime serves (mcp-operations.md:55-61), named in capabilities.
pub const ANSWER_KINDS: &[&str] = &["count", "list", "get", "resolve", "neighbors"];

/// Wire-level fault injection for conformance evidence (R-6.1 rollback, scan truthfulness).
/// Compiled only with the cargo feature `fault-injection`; the release binary has no such path.
/// In that build, JITK_LADYBUG_FAULT is a comma list of step names that fail when reached.
#[cfg(feature = "fault-injection")]
pub fn injected(step: &str) -> Result<(), String> {
    let on = std::env::var("JITK_LADYBUG_FAULT").unwrap_or_default();
    if on.split(',').any(|x| x.trim() == step) { Err(format!("injected fault at {step} (fault-injection build)")) } else { Ok(()) }
}
#[cfg(not(feature = "fault-injection"))]
#[inline(always)]
pub fn injected(_step: &str) -> Result<(), String> { Ok(()) }

/// Map a native write error to its Fault: an unacknowledged commit (crate::db::UNKNOWN_OUTCOME)
/// is outcome `unknown` with code `unknown_outcome` (mcp-operations.md:75); any other error is
/// the ordinary `native_failure` with `context` prefixed.
pub fn write_fault(context: &str, e: String) -> Fault {
    if crate::db::is_uncertain(&e) { Fault { code: "unknown_outcome", message: format!("{context}: {e}"), outcome: "unknown" } }
    else { fault("native_failure", if context.is_empty() { e } else { format!("{context}: {e}") }) }
}
