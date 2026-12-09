//! Public operations over admitted native knowledge.
//! SDF Public operations §8 / Retrieval §9: Get, Neighbors, Search and Answer read the
//! admitted database only. No operation here reads an original source; original
//! evidence is the separate, explicit Resolve operation (spec §3.2–§3.5).
use lbug::{LogicalType, Value};
use serde_json::{json, Map, Value as J};

use crate::db::Db;
use crate::text;
use crate::values::decode;

pub const DEST: &str = "ladybug";

/// Typed operation failure: code, message, outcome (SDF typed read failures).
#[derive(Debug)]
pub struct Fault { pub code: &'static str, pub message: String, pub outcome: &'static str }
pub fn fault(code: &'static str, message: impl Into<String>) -> Fault { Fault { code, message: message.into(), outcome: "failed" } }
pub fn unsupported(message: impl Into<String>) -> Fault { Fault { code: "unsupported_operation", message: message.into(), outcome: "unsupported" } }
fn native(e: String) -> Fault { fault("native_error", e) }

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
        let t = db.q("MATCH (s:JNative {id:$id}) RETURN substring(s.sourceText,$a+1,$n)", vec![("id", s(native_id)), ("a", i(row[8].as_i64().unwrap_or(0))), ("n", i(row[9].as_i64().unwrap_or(0) - row[8].as_i64().unwrap_or(0)))]).map_err(native)?;
        lexical = t.first().map(|r| r[0].clone()).unwrap_or(J::Null);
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
fn edge(r: &[J]) -> Result<J, Fault> {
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
    e.insert("edge_key".into(), r[2].clone());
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
    Ok(("completed", json!({"record": rec, "active": active,
        "source_status": "not_checked",
        "source_access": {"mode": mode, "read": false, "meaning": "record returned from admitted knowledge; use resolve_ladybug to verify the original"}})))
}

/// Neighbors: native recorded relations only (spec §3.4); bounded traversal via `filters`.
pub fn neighbors(db: &Db, a: &J) -> Done {
    let id = a["id"].as_str().unwrap_or("");
    let row = item_row(db, id)?;
    let _ = row;
    let f = &a["filters"];
    let direction = f["direction"].as_str().unwrap_or("both");
    let limit = f["limit"].as_i64().unwrap_or(20).clamp(1, 100);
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
    let limitations: Vec<&str> = if truncated { vec!["node or edge budget reached"] } else { vec![] };
    Ok(("completed", json!({"edges": edges, "ids": seen,
        "coverage": {"complete": !truncated, "limitations": limitations, "hops": hops, "node_limit": node_limit, "edge_limit": limit,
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
        let kind = if url.starts_with("dropbox://") { "dropbox" } else { "https" };
        let e = out.entry(k.clone()).or_insert_with(|| json!({"key": k, "version": null, "count": 0, "state": "registered_pending"}));
        e["locator"] = json!(url); e["mode"] = m["mode"].clone(); e["kind"] = json!(kind);
        if let Some(h) = m.get("parser_hint") { e["parser_hint"] = h.clone(); }
    }
    Ok(("completed", json!({"sources": out.into_values().collect::<Vec<_>>()})))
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

fn hit(db: &Db, id: &J, method: &str, score: Option<f64>) -> J {
    let mut h = json!({"id": id, "method": method, "currency": "admitted", "verification": "recorded"});
    if let Some(x) = score { h["score"] = json!(x); }
    let _ = db;
    h
}

/// Search over admitted values only (spec §3.3). Ranked (original-content) search is an
/// explicit independent capability and is never implied by another method.
pub fn search(db: &Db, a: &J) -> Done {
    let query = a["query"].as_str().unwrap_or("");
    let method = a["method"].as_str().unwrap_or("");
    let o = &a["options"];
    let limit = o["limit"].as_i64().unwrap_or(50);
    if !(1..=200).contains(&limit) { return Err(fault("invalid_input", "limit must be 1..200")) }
    let prefix = o["source_prefix"].as_str().unwrap_or("").to_string();
    let kind = o["kind"].as_str().map(str::to_string);
    let filters = format!(" AND n.sourceKey STARTS WITH $prefix{}", if kind.is_some() { " AND n.kind=$kind" } else { "" });
    let base = |extra: Vec<(&'static str, Value)>| { let mut p = vec![("prefix", s(&prefix)), ("l", i(limit))]; if let Some(k) = &kind { p.push(("kind", s(k))) } p.extend(extra); p };
    let mut limitations: Vec<String> = vec![];
    let results: Vec<J> = match method {
        "exact" => db.q(&format!("MATCH (n:JItem),(s:JNative) WHERE s.id=n.nativeId AND n.active=true AND (n.id=$q OR n.sourceKey=$q OR n.name=$q OR (n.nameFromSpan=true AND substring(s.sourceText,n.startChar+1,n.endChar-n.startChar)=$q)){filters} RETURN n.id ORDER BY n.sourceKey,CASE WHEN n.kind='source' THEN 0 ELSE 1 END,n.id LIMIT $l"), base(vec![("q", s(query))])).map_err(native)?
            .iter().map(|r| hit(db, &r[0], method, None)).collect(),
        "structural" => db.q(&format!("MATCH (n:JItem) WHERE n.active=true AND (n.sourceKey=$q OR lower(n.sourceKey) CONTAINS lower($q) OR lower(coalesce(n.unitKey,'')) CONTAINS lower($q)){filters} RETURN n.id ORDER BY CASE WHEN n.sourceKey=$q THEN 0 ELSE 1 END,CASE WHEN n.kind='source' THEN 0 ELSE 1 END,n.id LIMIT $l"), base(vec![("q", s(query))])).map_err(native)?
            .iter().map(|r| hit(db, &r[0], method, None)).collect(),
        "lexical" => {
            // Literal indexed values: stored names/lexical, recorded native text (ingest), accepted findings.
            let rows = db.q(&format!("MATCH (n:JItem),(s:JNative) WHERE s.id=n.nativeId AND n.active=true AND (lower(n.sourceKey) CONTAINS lower($q) OR lower(coalesce(n.name,'')) CONTAINS lower($q) OR lower(coalesce(n.lexical,substring(s.sourceText,n.startChar+1,n.endChar-n.startChar),'')) CONTAINS lower($q)){filters} RETURN n.id ORDER BY CASE WHEN n.kind='source' THEN 0 ELSE 1 END,n.id LIMIT $l"), base(vec![("q", s(query))])).map_err(native)?;
            let unindexed = db.q("MATCH (n:JItem),(s:JNative) WHERE s.id=n.nativeId AND n.active=true AND n.kind='source' AND s.sourceText IS NULL AND n.lexical IS NULL RETURN count(n)", vec![]).map_err(native)?;
            if unindexed.first().and_then(|r| r[0].as_i64()).unwrap_or(0) > 0 { limitations.push("reference-only sources without recorded text are not lexically indexed; zero hits are not proof of absence".into()) }
            rows.iter().map(|r| hit(db, &r[0], method, None)).collect()
        }
        "vector" | "ngram_vector" => {
            let (col, v) = if method == "vector" { ("vec", text::lexical_vector(query)) } else { ("ngramVec", text::ngram_vector(query)) };
            let Some(v) = v else { return Ok(("completed", json!({"results": [], "coverage": {"complete": true, "limitations": ["query has no indexable tokens"]}}))) };
            let metric = o["vector_metric"].as_str().unwrap_or("cosine");
            let f = match metric { "cosine" => "array_cosine_similarity", "distance" => "array_distance", "dot_product" => "array_dot_product", "inner_product" => "array_inner_product", _ => return Err(fault("invalid_input", "unsupported_vector_metric")) };
            let order = if metric == "distance" { "ASC" } else { "DESC" };
            // n-gram profiles are valid only for the current profile-input binding (pi2:).
            let bound = if method == "ngram_vector" { " AND n.candidateInput=concat($marker,n.logicalHash)" } else { "" };
            let vec = Value::Array(LogicalType::Float, v.iter().map(|x| Value::Float(*x as f32)).collect());
            let mut p = base(vec![("v", vec)]);
            if method == "ngram_vector" { p.push(("marker", s(text::PROFILE_MARKER))) }
            let rows = db.q(&format!("MATCH (n:JItem) WHERE n.active=true AND n.{col} IS NOT NULL{bound}{filters} RETURN n.id,{f}(n.{col},$v) AS raw ORDER BY raw {order},n.id LIMIT $l"), p).map_err(native)?;
            let covered = db.q(&format!("MATCH (n:JItem) WHERE n.active=true RETURN count(n), count(n.{col})"), vec![]).map_err(native)?;
            if let Some(c) = covered.first() { if c[0] != c[1] { limitations.push(format!("{} of {} active positions have a {} profile; unprofiled positions cannot match", c[1], c[0], method)) } }
            rows.iter().filter_map(|r| {
                let raw = r[1].as_f64()?;
                let score = (if metric == "distance" { 1.0 - raw / 2.0 } else { raw }).clamp(0.0, 1.0);
                (score > 0.0).then(|| { let mut h = hit(db, &r[0], method, Some(score)); h["raw_score"] = json!(raw); h["vector_metric"] = json!(metric); h })
            }).collect()
        }
        "ranked" => return Err(unsupported("ranked original-content search is not yet available in the Rust runtime")),
        "hybrid" => return hybrid(db, a),
        "semantic_vector" | "fuzzy" | "token_overlap" | "resonance" | "graph" => return Err(unsupported(format!("{method} is not yet available in the Rust runtime"))),
        _ => return Err(fault("unsupported_method", format!("unknown method {method}"))),
    };
    let complete = limitations.is_empty() && (results.len() as i64) < limit;
    let mut lim = limitations.clone();
    if results.len() as i64 >= limit { lim.push(format!("returned count is bounded by limit {limit}; not a total")) }
    Ok(("completed", json!({"results": results, "coverage": {"complete": complete, "limitations": lim, "basis": "admitted native knowledge; originals not read"},
        "verification": {"mode": "recorded", "originals_read": false, "meaning": "recorded identities and values; resolve an ID to verify its original"}})))
}

/// Hybrid: union of explicitly selected (or default non-ranked) admitted-value methods with
/// reciprocal-rank fusion. Ranked is included only when explicitly selected.
fn hybrid(db: &Db, a: &J) -> Done {
    let default = ["exact", "structural", "lexical", "ngram_vector"];
    let methods: Vec<String> = a["options"]["methods"].as_array().map(|x| x.iter().filter_map(|v| v.as_str().map(str::to_string)).collect()).unwrap_or_else(|| default.iter().map(|x| x.to_string()).collect());
    let mut fused: Map<String, J> = Map::new();
    let mut hits_by = Map::new();
    let mut limitations: Vec<J> = vec![];
    for m in &methods {
        let mut sub = a.clone();
        sub["method"] = json!(m);
        if let Some(o) = sub["options"].as_object_mut() { o.remove("methods"); o.remove("verification"); }
        match search(db, &sub) {
            Ok((_, d)) => {
                let rs = d["results"].as_array().cloned().unwrap_or_default();
                hits_by.insert(m.clone(), json!(rs.len()));
                for l in d["coverage"]["limitations"].as_array().into_iter().flatten() { limitations.push(json!(format!("{m}: {}", l.as_str().unwrap_or("")))) }
                for (rank, h) in rs.iter().enumerate() {
                    let id = h["id"].as_str().unwrap_or("").to_string();
                    let e = fused.entry(id.clone()).or_insert_with(|| json!({"id": id, "method": "hybrid", "currency": "admitted", "verification": "recorded", "score": 0.0, "matched_methods": [], "signals": {}}));
                    let c = 1.0 / (60.0 + rank as f64 + 1.0);
                    e["score"] = json!(e["score"].as_f64().unwrap_or(0.0) + c);
                    e["matched_methods"].as_array_mut().unwrap().push(json!(m));
                    e["signals"][m] = json!({"score": h.get("score"), "rank": rank + 1, "fusion_contribution": c});
                }
            }
            Err(f) => { hits_by.insert(m.clone(), J::Null); limitations.push(json!(format!("{m}: {} ({})", f.message, f.code))) }
        }
    }
    let mut res: Vec<J> = fused.into_iter().map(|(_, v)| v).collect();
    res.sort_by(|x, y| y["score"].as_f64().partial_cmp(&x["score"].as_f64()).unwrap().then(x["id"].as_str().cmp(&y["id"].as_str())));
    let limit = a["options"]["limit"].as_i64().unwrap_or(50) as usize;
    res.truncate(limit);
    let outcome = if limitations.is_empty() { "completed" } else { "partial" };
    Ok((outcome, json!({"results": res, "coverage": {"complete": limitations.is_empty(), "limitations": limitations, "basis": "admitted native knowledge; originals not read"},
        "context": {"methods": methods, "method_hits": hits_by, "interpretation": "Matching signals are investigation leads, not independent factual corroboration"},
        "verification": {"mode": "recorded", "originals_read": false}})))
}

/// Answer count/list from recorded values for the selector actually asked (spec §3.5):
/// no admission audit, no source reads; returned-count never presented as total.
pub fn answer(db: &Db, a: &J) -> Done {
    let q = &a["question"];
    let kind = q["kind"].as_str().unwrap_or("");
    let query = q["query"].as_str().unwrap_or("");
    let method = q["method"].as_str().unwrap_or("lexical");
    match kind {
        "count" => {
            let pred = match method {
                "structural" => "(n.sourceKey=$q OR lower(n.sourceKey) CONTAINS lower($q) OR lower(coalesce(n.unitKey,'')) CONTAINS lower($q))",
                "exact" => "(n.id=$q OR n.sourceKey=$q OR n.name=$q)",
                "lexical" => "(lower(n.sourceKey) CONTAINS lower($q) OR lower(coalesce(n.name,'')) CONTAINS lower($q) OR lower(coalesce(n.lexical,substring(s.sourceText,n.startChar+1,n.endChar-n.startChar),'')) CONTAINS lower($q))",
                _ => return Err(unsupported(format!("count by {method} is not yet available in the Rust runtime"))),
            };
            let rows = db.q(&format!("MATCH (n:JItem),(s:JNative) WHERE s.id=n.nativeId AND n.active=true AND {pred} RETURN count(n)"), vec![("q", s(query))]).map_err(native)?;
            let value = rows.first().map(|r| r[0].clone()).unwrap_or(json!(0));
            let mut limitations = vec![];
            if method == "lexical" {
                let u = db.q("MATCH (n:JItem),(s:JNative) WHERE s.id=n.nativeId AND n.active=true AND n.kind='source' AND s.sourceText IS NULL AND n.lexical IS NULL RETURN count(n)", vec![]).map_err(native)?;
                if u.first().and_then(|r| r[0].as_i64()).unwrap_or(0) > 0 { limitations.push("reference-only sources without recorded text are not lexically counted; total over original text unknown") }
            }
            let complete = limitations.is_empty();
            Ok((if complete { "completed" } else { "partial" }, json!({"answer": {"kind": kind, "value": if complete { value.clone() } else { J::Null }},
                "evidence": [{"method": method, "query": query, "admitted_matches": value}], "leads": [],
                "coverage": {"complete": complete, "limitations": limitations, "basis": "count over admitted native knowledge for this selector; source freshness not audited"}})))
        }
        "list" => {
            let limit = q["options"]["limit"].as_i64().unwrap_or(50);
            let (_, d) = search(db, &json!({"query": query, "method": method, "options": {"limit": limit}}))?;
            let ids: Vec<J> = d["results"].as_array().unwrap().iter().map(|h| h["id"].clone()).collect();
            let complete = d["coverage"]["complete"].as_bool().unwrap_or(false);
            Ok((if complete { "completed" } else { "partial" }, json!({"answer": {"kind": kind, "value": ids}, "evidence": d["results"], "leads": [],
                "coverage": {"complete": complete, "limitations": d["coverage"]["limitations"], "limit": limit}})))
        }
        _ => Err(unsupported(format!("answer kind {kind} is not yet available in the Rust runtime"))),
    }
}
