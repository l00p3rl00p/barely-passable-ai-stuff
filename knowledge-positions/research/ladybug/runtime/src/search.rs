//! Search over admitted knowledge (retrieval.search, ported).
//!
//! Spec §3.3 / Retrieval §9: ordinary discovery never reads originals. Every method here
//! answers from recorded native values, with the established candidate vocabulary
//! (`verification: candidate`, `currency: unverified`) — leads with recorded identities,
//! to be resolved explicitly when evidence is needed. The hybrid default is the established
//! default minus `ranked`; ranked (original-content) search is a separate, explicitly
//! selected capability.
use lbug::{LogicalType, Value};
use serde_json::{json, Map, Value as J};
use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Instant, Duration};

use crate::db::Db;
use crate::ops::{fault, Done, Fault};
use crate::text;

pub const METHODS: &[&str] = &["exact", "structural", "vector", "ngram_vector", "semantic_vector", "fuzzy", "token_overlap", "resonance", "graph", "hybrid", "lexical", "ranked"];
const VECTOR_METHODS: &[&str] = &["vector", "ngram_vector", "semantic_vector"];
/// Hybrid default: the established default minus ranked, which reads originals (spec §3.3).
pub const DEFAULT_HYBRID: &[&str] = &["structural", "ngram_vector", "semantic_vector", "resonance"];
const PROFILE_INPUT: &str = "ladybug-profile-input-v2-without-source-key";
const PREVIOUS_PROFILE_INPUT: &str = "ladybug-profile-input-v1-with-source-key";
const DEFERRED: &str = "deferred";

fn s(v: &str) -> Value { Value::String(v.to_string()) }
fn native(e: String) -> Fault { fault("native_failure", e) }

struct Scope { prefix: String, kind: Option<String> }
impl Scope {
    fn filter(&self) -> String { format!(" AND n.sourceKey STARTS WITH $prefix{}", if self.kind.is_some() { " AND n.kind=$kind" } else { "" }) }
    fn params(&self, mut extra: Vec<(&'static str, Value)>) -> Vec<(&'static str, Value)> {
        extra.push(("prefix", s(&self.prefix)));
        if let Some(k) = &self.kind { extra.push(("kind", s(k))) }
        extra
    }
}

/// Kit.search for exact / location (structural) / lexical, verify=False (no original reads).
fn basic(db: &Db, query: &str, method: &str, cap: i64, sc: &Scope) -> Result<Vec<(String, f64)>, Fault> {
    let f = sc.filter();
    let q = match method {
        "exact" => format!("MATCH (n:JItem) WHERE n.active=true AND (n.id=$q OR n.sourceKey=$q OR n.name=$q){f} RETURN n.id, n.sourceKey, n.kind ORDER BY n.sourceKey,CASE WHEN n.kind='source' THEN 0 ELSE 1 END,n.id LIMIT $l"),
        "structural" => format!("MATCH (n:JItem) WHERE n.active=true AND n.sourceKey=$q{f} RETURN n.id ORDER BY CASE WHEN n.kind='source' THEN 0 ELSE 1 END,n.id LIMIT $l"),
        // compact_record.LEXICAL including accepted typed finding values; unresolved findings excluded.
        _ => format!("MATCH (n:JItem),(s:JNative) WHERE s.id=n.nativeId WITH n,s,lower($q) AS qj,list_transform(list_filter(n.record,x -> struct_extract(x,'field')='status' AND struct_extract(x,'text')='unresolved'),x -> struct_extract(x,'parent')) AS excluded WHERE n.active=true AND (lower(n.sourceKey) CONTAINS lower($q) OR lower(coalesce(n.name,'')) CONTAINS lower($q) OR lower(coalesce(n.lexical,'')) CONTAINS lower($q) OR ANY(x IN n.record WHERE struct_extract(x,'owner')>=0 AND (lower(struct_extract(x,'text')) CONTAINS qj OR lower(struct_extract(x,'field')) CONTAINS qj) AND NOT list_contains(excluded,struct_extract(x,'owner')))){f} RETURN n.id, n.sourceKey, n.kind ORDER BY CASE WHEN n.kind='source' THEN 0 ELSE 1 END,n.id LIMIT $l"),
    };
    let mut rows = db.q(&q, sc.params(vec![("q", s(query)), ("l", Value::Int64(cap))])).map_err(native)?;
    // Recorded text spans (ingest mode) are cut by code point in Rust (text::cp_slice): Cypher
    // narrows to items whose source text contains the query, Rust checks the span exactly. The
    // union is re-ordered with the same keys as the Cypher ORDER BY and cut to the same cap.
    let span = match method {
        "exact" => Some(("n.nameFromSpan=true AND s.sourceText CONTAINS $q AND NOT (n.id=$q OR n.sourceKey=$q OR coalesce(n.name,'')=$q)", false)),
        "structural" => None,
        _ => Some(("n.lexical IS NULL AND n.startChar IS NOT NULL AND lower(s.sourceText) CONTAINS lower($q)", true)),
    };
    if let Some((pred, lexical)) = span {
        let cand = db.q(&format!("MATCH (n:JItem),(s:JNative) WHERE s.id=n.nativeId AND n.active=true AND {pred}{f} RETURN n.id, n.nativeId, n.startChar, n.endChar, n.sourceKey, n.kind"),
            sc.params(vec![("q", s(query))])).map_err(native)?;
        let ql = query.to_lowercase();
        let keep = |t: &str| if lexical { t.to_lowercase().contains(&ql) } else { t == query };
        let seen: std::collections::HashSet<String> = rows.iter().filter_map(|r| r[0].as_str().map(str::to_string)).collect();
        for r in text::span_filter(db, cand, &keep).map_err(native)? {
            if !seen.contains(r[0].as_str().unwrap_or("")) { rows.push(vec![r[0].clone(), r[4].clone(), r[5].clone()]) }
        }
        let key = |r: &Vec<J>| (if method == "exact" { r[1].as_str().unwrap_or("").to_string() } else { String::new() }, r[2].as_str() != Some("source"), r[0].as_str().unwrap_or("").to_string());
        rows.sort_by_key(key);
        rows.truncate(cap.max(0) as usize);
    }
    Ok(rows.iter().filter_map(|r| r[0].as_str().map(|i| (i.to_string(), 1.0))).collect())
}

/// Kit.search for vector methods (verify=False), with migration cohorts and reciprocal-rank
/// fusion across profile-input versions (spec §6: keep qualified previous-compatible profiles).
fn vector(db: &Db, query: &str, method: &str, cap: i64, metric: &str, sc: &Scope, diag: &mut Map<String, J>) -> Result<Vec<(String, f64, J)>, Fault> {
    let f = match metric { "cosine" => "array_cosine_similarity", "distance" => "array_distance", "dot_product" => "array_dot_product", "inner_product" => "array_inner_product", _ => return Err(fault("invalid_input", "unsupported_vector_metric")) };
    let (col, dim, space, v): (&str, usize, Option<String>, Option<Vec<f32>>) = match method {
        "vector" => ("vec", 512, Some(text::LEXICAL_SPACE.into()), text::lexical_vector(query).map(|v| v.iter().map(|x| *x as f32).collect())),
        "ngram_vector" => ("ngramVec", 512, Some(text::NGRAM_SPACE.into()), text::ngram_vector(query).map(|v| v.iter().map(|x| *x as f32).collect())),
        _ => match crate::similarity::semantic_query(query) {
            Ok(Some((sp, v))) => ("semanticVec", 256, Some(sp), Some(v)),
            Ok(None) => ("semanticVec", 256, Some(String::new()), None),
            Err(_) => { diag.insert("unavailable".into(), json!(true)); ("semanticVec", 256, None, None) }
        },
    };
    let Some(v) = v else { return Ok(vec![]) };
    let order = if metric == "distance" { "ASC" } else { "DESC" };
    let budget = cap.max(200).max(cap * 8);
    let vecv = Value::Array(LogicalType::Float, v.iter().map(|x| Value::Float(*x)).collect());
    let mut scope = String::new();
    let mut extra: Vec<(&'static str, Value)> = vec![("v", vecv), ("budget", Value::Int64(budget + 1))];
    if method == "semantic_vector" { scope.push_str(" AND n.semanticSpace=$space"); extra.push(("space", s(space.as_deref().unwrap_or("")))) }
    let cohorts: Vec<(Option<&str>, &str)> = if method == "vector" { vec![(None, "")] } else {
        vec![(Some(PROFILE_INPUT), " AND n.candidateInput=concat($profile_marker,n.logicalHash)"), (Some(PREVIOUS_PROFILE_INPUT), " AND n.candidateInput=n.logicalHash")]
    };
    let (mut ranked, mut invalid, mut bounded): (Vec<Vec<(String, f64, f64, Option<&str>)>>, i64, bool) = (vec![], 0, false);
    for (version, binding) in &cohorts {
        let mut p = sc.params(extra.iter().map(|(k, v)| (*k, v.clone())).collect());
        if version.is_some() { p.push(("profile_marker", s(text::PROFILE_MARKER))) }
        let rows = db.q(&format!("MATCH (n:JItem) WHERE n.active=true AND n.{col} IS NOT NULL{scope}{binding}{} RETURN n.id,{f}(n.{col},CAST($v AS FLOAT[{dim}])) AS raw ORDER BY raw {order},n.id LIMIT $budget", sc.filter()), p).map_err(native)?;
        bounded |= rows.len() as i64 > budget;
        let mut items = vec![];
        for r in rows.iter().take(budget as usize) {
            let Some(raw) = r[1].as_f64().filter(|x| x.is_finite()) else { invalid += 1; continue };
            let score = (if metric == "distance" { 1.0 - raw / 2.0 } else { raw }).clamp(0.0, 1.0);
            if score <= 0.0 { continue }
            items.push((r[0].as_str().unwrap_or("").to_string(), score, raw, *version));
        }
        if !items.is_empty() { ranked.push(items) }
    }
    let mixed = ranked.len() > 1;
    let mut out: Vec<(String, f64, J)> = vec![];
    if mixed {
        // Tie-aware reciprocal-rank share within each cohort, then merge.
        let mut all = vec![];
        for items in &ranked {
            let mut start = 0;
            while start < items.len() {
                let mut end = start + 1;
                while end < items.len() && items[end].1 == items[start].1 { end += 1 }
                let share = (start..end).map(|r| 1.0 / (r as f64 + 1.0)).sum::<f64>() / (end - start) as f64;
                for it in &items[start..end] { all.push((share, it.clone())) }
                start = end;
            }
        }
        all.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap().then((a.1 .3 != Some(PROFILE_INPUT)).cmp(&(b.1 .3 != Some(PROFILE_INPUT)))).then(a.1 .0.cmp(&b.1 .0)));
        for (share, (id, score, raw, ver)) in all { out.push((id, share, json!({"vector_metric": metric, "native_raw_score": raw, "profile_input": ver, "migration_rank_score": share, "native_normalized_score": score}))) }
    } else if let Some(items) = ranked.into_iter().next() {
        for (id, score, raw, ver) in items { let mut sig = json!({"vector_metric": metric, "native_raw_score": raw}); if let Some(v) = ver { sig["profile_input"] = json!(v) } out.push((id, score, sig)) }
    }
    out.truncate(cap as usize);
    diag.insert("invalid_excluded".into(), json!(invalid));
    diag.insert("candidate_bound_reached".into(), json!(bounded));
    diag.insert("metric".into(), json!(metric));
    if mixed { diag.insert("migration_rank_fusion".into(), json!(true)); }
    Ok(out)
}

/// proximity_candidates.profile_coverage (native counts only). A position that touch 1 has not assessed is
/// pending for a profile it lacks, also when it was written with a vector of another profile.
fn profile_coverage(db: &Db, method: &str, sc: &Scope, space: &str) -> Result<J, Fault> {
    let col = if method == "semantic_vector" { "semanticVec" } else { "ngramVec" };
    let rows = db.q(&format!("MATCH (n:JItem) WHERE n.active=true{} RETURN n.deterministicAssessment=$deferred,n.candidateInput IS NULL OR (n.touch=0 AND n.deterministicAssessment IS NULL AND n.{col} IS NULL),n.candidateInput=concat($profile_marker,n.logicalHash),n.candidateInput=n.logicalHash,n.semanticSpace=$space,n.{col} IS NOT NULL,count(n)", sc.filter()),
        sc.params(vec![("deferred", s(DEFERRED)), ("space", s(space)), ("profile_marker", s(text::PROFILE_MARKER))])).map_err(native)?;
    let mut c: HashMap<&str, i64> = ["available", "assessed_no_vector", "pending", "deferred", "unavailable", "stale_profiles"].iter().map(|k| (*k, 0)).collect();
    let (mut previous, mut legacy_available) = (0, 0);
    let model = method != "semantic_vector" || !space.is_empty();
    let t = |v: &J| v.as_bool() == Some(true);
    for r in rows {
        let n = r[6].as_i64().unwrap_or(0);
        let bucket = if t(&r[0]) { "deferred" } else if !model { "unavailable" } else if t(&r[1]) { "pending" } else if !t(&r[2]) {
            if t(&r[3]) { previous += n; if t(&r[5]) && (method != "semantic_vector" || t(&r[4])) { legacy_available += n } }
            "stale_profiles"
        } else if method == "semantic_vector" && !t(&r[4]) { "pending" } else if t(&r[5]) { "available" } else { "assessed_no_vector" };
        *c.get_mut(bucket).unwrap() += n;
    }
    let mut lim = vec![];
    if c["unavailable"] > 0 || !model { lim.push("semantic model unavailable; configure pinned local artifact".to_string()) }
    for b in ["pending", "deferred", "stale_profiles"] { if c[b] > 0 { lim.push(format!("{} active scoped positions {b} for {method}", c[b])) } }
    if previous > 0 { lim.push(format!("{previous} active scoped positions bound to a previous profile input for {method}; {legacy_available} have usable previous-version vectors, ranked separately until backfill re-derives them as {PROFILE_INPUT}")) }
    let mut o: Map<String, J> = c.into_iter().map(|(k, v)| (k.to_string(), json!(v))).collect();
    o.insert("stale_input_version".into(), json!(previous));
    o.insert("legacy_available".into(), json!(legacy_available));
    o.insert("profile_input".into(), json!(PROFILE_INPUT));
    o.insert("limitations".into(), json!(lim));
    Ok(J::Object(o))
}

/// Recorded position metadata for result rows (Kit.source_position without originals).
fn positions(db: &Db, ids: &[String]) -> Result<HashMap<String, J>, Fault> {
    let mut out = HashMap::new();
    for chunk in ids.chunks(256) {
        let rows = db.q("UNWIND $ids AS i MATCH (n:JItem {id:i}) RETURN n.id,n.sourceKey,n.version,n.kind,n.startByte,n.endByte,n.locationUnit",
            vec![("ids", Value::List(LogicalType::String, chunk.iter().map(|x| s(x)).collect()))]).map_err(native)?;
        for r in rows {
            let span = if r[4].is_null() { J::Null } else { json!([r[4], r[5]]) };
            out.insert(r[0].as_str().unwrap_or("").to_string(), json!({"source": {"authority": db.authority, "key": r[1], "version": r[2]}, "kind": r[3],
                "location": {"status": if span.is_null() {"unknown"} else {"known"}, "unit": r[6], "span": span}}));
        }
    }
    Ok(out)
}

/// Fused candidate set in first-seen order (retrieval.search `accept`).
struct Fuse { candidates: Vec<(String, J)>, index: HashMap<String, usize>, method: String }
impl Fuse {
    fn accept(&mut self, i: &str, score: f64, m: &str, raw: Option<f64>, sig: Option<&J>) {
        let at = match self.index.get(i) { Some(x) => *x, None => {
            self.candidates.push((i.to_string(), json!({"id": i, "method": self.method, "currency": "unverified", "verification": "candidate", "score": 0.0, "matched_methods": [], "signals": {}})));
            self.index.insert(i.to_string(), self.candidates.len() - 1); self.candidates.len() - 1 } };
        let c = &mut self.candidates[at].1;
        if c["matched_methods"].as_array().unwrap().iter().any(|x| x == m) { return }
        c["matched_methods"].as_array_mut().unwrap().push(json!(m));
        c["score"] = json!(c["score"].as_f64().unwrap() + score);
        let mut sg = json!({"score": raw.unwrap_or(score), "fusion_contribution": score});
        if let Some(J::Object(x)) = sig { for (k, v) in x { sg[k] = v.clone() } }
        c["signals"][m] = sg;
    }
}

/// Enumerable methods (exact, structural, lexical) page with a stateless cursor: the native order
/// is total (kind, id), so page N is rows [offset, offset+limit) of the same ordered enumeration.
/// The cursor binds the request (method, query, scope and every option except cursor) and the
/// database state it enumerated (admitted source versions and the record count/touch sum), so a
/// cursor from another request or from before a change is refused, never silently re-based.
const ENUMERABLE: &[&str] = &["exact", "structural", "lexical"];
fn page_binding(db: &Db, a: &J) -> Result<String, Fault> {
    let mut req = a.clone();
    if let Some(o) = req["options"].as_object_mut() { o.remove("cursor"); }
    let state = db.q("MATCH (r:JReceipt) RETURN r.sourceKey, r.version ORDER BY r.sourceKey", vec![]).map_err(native)?;
    let items = db.q("MATCH (n:JItem) RETURN count(n), sum(n.touch)", vec![]).map_err(native)?;
    let body = crate::admit::dump(&json!([req["method"], req["query"], req["scope"], req["options"], state, items]));
    Ok(text::sha_hex(body.as_bytes())[..32].to_string())
}
fn page_cursor(binding: &str, offset: usize) -> String { format!("e1.{offset}.{binding}") }
fn page_offset(cursor: &str, binding: &str) -> Result<usize, Fault> {
    let mut p = cursor.splitn(3, '.');
    match (p.next(), p.next().and_then(|o| o.parse::<usize>().ok()), p.next()) {
        (Some("e1"), Some(off), Some(b)) if b == binding => Ok(off),
        (Some("e1"), Some(_), Some(_)) => Err(fault("retrieval_cursor_scope_mismatch", "This cursor belongs to another search, scope or options, or the database changed since; repeat the identical search from the first page.")),
        _ => Err(fault("retrieval_cursor_expired", "Unknown search cursor; start a new search")),
    }
}

// Bounded owner-local continuation of the already fused candidate set, as in Python.
struct FusedPage {
    binding: String, request: String, created: Instant, rows: Vec<J>,
    limitations: Vec<String>, ranked: J, graph: J, hits: Map<String,J>,
    profiles: Map<String,J>, vectors: Map<String,J>,
}
static FUSED_PAGES: Mutex<Vec<(String,FusedPage)>> = Mutex::new(Vec::new());
fn fused_request(db: &Db, a: &J) -> String {
    let mut req = a.clone();
    if !req["options"].is_object(){req["options"]=json!({});}
    if let Some(o) = req["options"].as_object_mut() { o.remove("cursor"); o.remove("limit"); }
    text::sha_hex(crate::admit::dump(&json!([db.authority, db.binding, req])).as_bytes())
}
fn fused_nonce() -> Result<String, Fault> {
    use std::io::Read;
    let mut bytes = [0u8;16];
    std::fs::File::open("/dev/urandom").and_then(|mut f|f.read_exact(&mut bytes))
        .map_err(|e| native(e.to_string()))?;
    Ok(hex::encode(bytes))
}
fn fused_page(db: &Db, a: &J, key: &str, offset: usize, limit: usize, verify: bool) -> Done {
    let binding = page_binding(db, &{
        let mut a = a.clone();
        if !a["options"].is_object(){a["options"]=json!({});}
        if let Some(o) = a["options"].as_object_mut() { o.remove("limit"); }
        a
    })?;
    let mut all = FUSED_PAGES.lock().unwrap_or_else(|e|e.into_inner());
    all.retain(|(_,p)|p.created.elapsed() < Duration::from_secs(900));
    let p = all.iter().find(|(id,_)|id == key).map(|(_,p)|p)
        .ok_or_else(||fault("retrieval_cursor_expired","Fused retrieval snapshot expired; start a new search"))?;
    if p.request != fused_request(db,a) || p.binding != binding {
        return Err(fault("retrieval_cursor_scope_mismatch","Search scope, options or admitted knowledge changed; start a new search"))
    }
    if offset > p.rows.len() { return Err(fault("invalid_input","Invalid continuation offset")) }
    let mut bytes = 0usize;
    let mut rows = Vec::new();
    for row in p.rows.iter().skip(offset).take(limit) {
        let n = row.to_string().len();
        if n > 1024*1024 { return Err(fault("retrieval_page_item_too_large","A result exceeds the page byte bound")) }
        if bytes+n > 1024*1024 { break }
        bytes+=n; rows.push(row.clone());
    }
    let end=offset+rows.len(); let more=end<p.rows.len();
    let pagination=json!({"limit":limit,"offset":offset,"returned":rows.len(),"matching":p.rows.len(),
        "matching_basis":"fused candidates within the stated candidate bounds","has_more":more,"remaining":p.rows.len()-end,
        "next_cursor":if more {json!(format!("f1.{key}.{end}"))} else {J::Null},
        "continuation":if more {"repeat the same search with options.cursor"} else {"exhausted"}});
    let (l,r,g,h,pc,v)=(p.limitations.clone(),p.ranked.clone(),p.graph.clone(),p.hits.clone(),p.profiles.clone(),p.vectors.clone());
    drop(all);
    finish(db,verify,rows,pagination,l,r,g,h,pc,v)
}

/// Sources whose text no active position holds in its columns: a literal search cannot prove absence
/// there. A source is covered when any of its positions, not only its root, has recorded text.
pub fn untexted_sources(db: &Db, prefix: &str) -> Result<i64, Fault> {
    let rows = db.q("MATCH (n:JItem),(s:JNative) WHERE s.id=n.nativeId AND n.active=true AND n.sourceKey STARTS WITH $p AND s.sourceText IS NULL
        WITH n.sourceKey AS k, count(n.lexical) AS held WHERE held=0 RETURN count(k)", vec![("p", s(prefix))]).map_err(native)?;
    Ok(rows.first().and_then(|r| r[0].as_i64()).unwrap_or(0))
}

/// retrieval.search. Ranked reads and verifies originals (crate::ranked) and pages with
/// options.cursor; every other method answers from admitted knowledge without reading originals.
pub fn search(db: &Db, a: &J) -> Done {
    let query = a["query"].as_str().unwrap_or("");
    let method = a["method"].as_str().unwrap_or("");
    let o = a["options"].as_object().cloned().unwrap_or_default();
    let oj = J::Object(o.clone());
    let limit = oj["limit"].as_i64().unwrap_or(50);
    if !(1..=200).contains(&limit) { return Err(fault("invalid_input", "invalid limit")) }
    // Ranked alone: verified original passages, paged from a bounded snapshot.
    if method == "ranked" {
        if oj["verification"] == "candidate" { return Err(fault("invalid_input", "candidate verification excludes ranked, which reads originals")) }
        let d = crate::ranked::ranked_page(db, query, &oj)?;
        let complete = d["coverage"]["complete"].as_bool().unwrap_or(false);
        return Ok((if complete { "completed" } else { "partial" }, d));
    }
    if !METHODS.contains(&method) { return Err(fault("unsupported_method", "Unsupported retrieval method")) }
    let enumerable = ENUMERABLE.contains(&method);
    // Default is verified evidence for the returned page; verification:"candidate" returns leads only.
    let verify = oj["verification"] != "candidate";
    if let Some(cursor) = oj["cursor"].as_str().filter(|_| !enumerable) {
        let parts: Vec<&str> = cursor.split('.').collect();
        if parts.len()!=3 || parts[0]!="f1" { return Err(fault("retrieval_cursor_expired","Unknown fused retrieval cursor")) }
        let offset=parts[2].parse::<usize>().map_err(|_|fault("invalid_input","Invalid continuation offset"))?;
        return fused_page(db,a,parts[1],offset,limit as usize,verify);
    }
    let binding = if enumerable { Some(page_binding(db, a)?) } else { None };
    let offset = match (oj["cursor"].as_str(), &binding) { (Some(c), Some(b)) => page_offset(c, b)?, _ => 0 };
    let sc = Scope { prefix: oj["source_prefix"].as_str().unwrap_or("").into(), kind: oj["kind"].as_str().map(str::to_string) };
    let metric = oj["vector_metric"].as_str().unwrap_or("cosine");
    let mut limitations: Vec<String> = vec![];
    let mut methods: Vec<String> = if method == "hybrid" {
        oj["methods"].as_array().map(|x| x.iter().filter_map(|v| v.as_str().map(str::to_string)).collect()).unwrap_or_else(|| DEFAULT_HYBRID.iter().map(|x| x.to_string()).collect())
    } else { vec![method.to_string()] };
    // Ranked joins hybrid only when chosen explicitly (never in the default, §3.3) and not in candidate mode.
    if methods.iter().any(|m| m == "ranked") && oj["verification"] == "candidate" {
        methods.retain(|m| m != "ranked");
        limitations.push("ranked excluded: candidate verification reads no originals".into());
    }
    let mut ranked_rows: HashMap<String, J> = HashMap::new();
    let mut ranked_cov = J::Null;
    if oj.get("vector_metric").is_some() && !methods.iter().any(|m| VECTOR_METHODS.contains(&m.as_str())) { return Err(fault("invalid_input", "vector_metric requires a vector retrieval method")) }
    let mut fuse = Fuse { candidates: vec![], index: HashMap::new(), method: method.to_string() };
    let mut method_hits = Map::new();
    let mut profile_cov = Map::new();
    let mut vector_diag = Map::new();
    let mut graph_view = J::Null;
    if method == "graph" {
        let mut f = o.clone(); f.insert("limit".into(), oj.get("edge_limit").cloned().unwrap_or(json!(100))); f.insert("hops".into(), oj.get("hops").cloned().unwrap_or(json!(3)));
        let view = crate::graph::traverse(db, query, &J::Object(f))?;
        for i in view["ids"].as_array().into_iter().flatten() { fuse.accept(i.as_str().unwrap_or(""), 1.0, "graph", None, None) }
        for l in view["coverage"]["limitations"].as_array().into_iter().flatten() { limitations.push(l.as_str().unwrap_or("").into()) }
        graph_view = view;
    } else {
        for m in &methods {
            if matches!(m.as_str(), "lexical" | "fuzzy" | "token_overlap") {
                if untexted_sources(db, &sc.prefix)? > 0 { limitations.push(format!("{m} native text not present in columns for reference-only sources; zero hits are not proof of absence")) }
            }
            // Enumerable alone: enumerate exactly through this page plus one row (has_more).
            let cap = if enumerable { offset as i64 + limit + 1 } else { oj["candidate_limit"].as_i64().unwrap_or((limit * 3).max(10)).min(200) };
            let attempt: Result<Vec<(String, f64, Option<J>)>, Fault> = (|| Ok(match m.as_str() {
                "exact" | "structural" | "lexical" => basic(db, query, m, cap, &sc)?.into_iter().map(|(i, x)| (i, x, None)).collect(),
                "ranked" => {
                    let d = crate::ranked::ranked(db, query, &oj, None)?;
                    for l in d["coverage"]["limitations"].as_array().into_iter().flatten() { limitations.push(l.as_str().unwrap_or("").into()) }
                    ranked_cov = d["coverage"].clone();
                    d["results"].as_array().into_iter().flatten().filter_map(|r| {
                        let i = r["id"].as_str()?.to_string(); let x = r["score"].as_f64()?;
                        ranked_rows.insert(i.clone(), r.clone()); Some((i, x, None)) }).collect()
                }
                "fuzzy" | "token_overlap" => { let (h, l) = crate::similarity::similarity_hits(db, query, m, &oj, limit as usize)?; limitations.extend(l); h.into_iter().map(|(i, x)| (i, x, None)).collect() }
                "resonance" => { let (h, l) = crate::similarity::resonance_hits(db, query, oj["candidate_limit"].as_i64().unwrap_or(limit) as usize)?; limitations.extend(l); h.into_iter().map(|(i, x)| (i, x, None)).collect() }
                v if VECTOR_METHODS.contains(&v) => {
                    let mut d = Map::new();
                    let rows = vector(db, query, v, cap, metric, &sc, &mut d)?;
                    if d.get("unavailable").is_some() { limitations.push(format!("{v} encoder unavailable")) }
                    if d.get("candidate_bound_reached") == Some(&json!(true)) { limitations.push(format!("{v} native candidate verification bound reached")) }
                    if let Some(n) = d.get("invalid_excluded").and_then(|x| x.as_i64()).filter(|n| *n > 0) { limitations.push(format!("{v}: {n} invalid native scores excluded")) }
                    if v == "vector" {
                        // Not assessed yet (or deferred by a reset) is missing coverage. Assessed without a
                        // vector is a finished answer, a position with no text to compare: shown, not a gap.
                        let rows = db.q(&format!("MATCH (n:JItem) WHERE n.active=true AND n.vec IS NULL{} RETURN n.deterministicAssessment=$deferred OR (n.touch=0 AND n.deterministicAssessment IS NULL),count(n)", sc.filter()), sc.params(vec![("deferred", s(DEFERRED))])).map_err(native)?;
                        for r in rows {
                            if r[0].as_bool() == Some(false) { d.insert("assessed_no_vector".into(), r[1].clone()); }
                            else { limitations.push(format!("{} unenriched scoped records lack legacy vectors", r[1])) }
                        }
                    } else {
                        let space = if v == "semantic_vector" { crate::similarity::semantic_space().unwrap_or_default().to_string() } else { text::NGRAM_SPACE.to_string() };
                        let pc = profile_coverage(db, v, &sc, &space)?;
                        for l in pc["limitations"].as_array().into_iter().flatten() { limitations.push(l.as_str().unwrap_or("").into()) }
                        profile_cov.insert(v.into(), pc);
                    }
                    vector_diag.insert(v.into(), J::Object(d));
                    let thr = oj.get("threshold").and_then(|x| x.as_f64());
                    rows.into_iter().filter(|r| thr.map_or(true, |t| r.2.get("native_normalized_score").and_then(|x| x.as_f64()).unwrap_or(r.1) >= t)).map(|(i, x, sig)| (i, x, Some(sig))).collect()
                }
                _ => return Err(fault("unsupported_method", "Unsupported retrieval method")),
            }))();
            // In hybrid an unavailable method is a stated limitation; alone it is the answer.
            let hits = match attempt {
                Ok(h) => h,
                Err(e) if method == "hybrid" => { limitations.push(format!("{m} unavailable: {}", e.message)); method_hits.insert(m.clone(), J::Null); continue }
                Err(e) => return Err(e),
            };
            if !enumerable && !matches!(m.as_str(), "fuzzy" | "token_overlap" | "resonance") && hits.len() as i64 >= cap { limitations.push(format!("{m} candidate result bound reached")) }
            method_hits.insert(m.clone(), json!(hits.len()));
            // Tie-aware reciprocal-rank weights for hybrid; raw scores otherwise.
            let mut w = vec![0.0; hits.len()];
            let mut st = 0;
            while st < hits.len() {
                let mut en = st;
                while en + 1 < hits.len() && hits[en + 1].1 == hits[st].1 { en += 1 }
                let share = (st..=en).map(|r| 1.0 / (r as f64 + 1.0)).sum::<f64>() / (en - st + 1) as f64;
                for x in w.iter_mut().take(en + 1).skip(st) { *x = share }
                st = en + 1;
            }
            for (rank, (i, x, sig)) in hits.iter().enumerate() { fuse.accept(i, if method == "hybrid" { w[rank] } else { *x }, m, Some(*x), sig.as_ref()) }
        }
        let hops = oj["hops"].as_i64().unwrap_or(0);
        if hops > 0 {
            let mut seed: Vec<(String, f64)> = fuse.candidates.iter().map(|(i, c)| (i.clone(), c["score"].as_f64().unwrap())).collect();
            seed.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap().then(a.0.cmp(&b.0)));
            let mut views = vec![];
            for (i, _) in seed.into_iter().take((limit as usize).min(5)) {
                let mut f = o.clone(); f.insert("limit".into(), oj.get("edge_limit").cloned().unwrap_or(json!(100)));
                let g = crate::graph::traverse(db, &i, &J::Object(f))?;
                for l in g["coverage"]["limitations"].as_array().into_iter().flatten() { limitations.push(l.as_str().unwrap_or("").into()) }
                for x in g["ids"].as_array().into_iter().flatten().skip(1) { fuse.accept(x.as_str().unwrap_or(""), 0.1, "graph", None, None) }
                views.push(g);
            }
            graph_view = J::Array(views);
        }
    }
    // Attach recorded position metadata; apply scope filters on every method's hits.
    let ids: Vec<String> = fuse.candidates.iter().map(|(i, _)| i.clone()).collect();
    let pos = positions(db, &ids)?;
    let mut results: Vec<J> = fuse.candidates.into_iter().filter_map(|(i, mut c)| {
        let p = pos.get(&i)?;
        if !p["source"]["key"].as_str().unwrap_or("").starts_with(&sc.prefix) { return None }
        if let Some(k) = &sc.kind { if p["kind"].as_str() != Some(k) { return None } }
        c["source"] = p["source"].clone(); c["kind"] = p["kind"].clone(); c["location"] = p["location"].clone();
        // A ranked hit carries verified original evidence: copy it and mark the currency exact.
        if let Some(r) = ranked_rows.get(&i) {
            for k in ["evidence", "matched_terms", "positions"] { if let Some(v) = r.get(k) { c[k] = v.clone() } }
            c["currency"] = json!("exact");
        }
        Some(c)
    }).collect();
    // Enumerable: keep the native enumeration order (equal scores; the order pages rely on).
    if !enumerable { results.sort_by(|a, b| b["score"].as_f64().partial_cmp(&a["score"].as_f64()).unwrap().then(a["id"].as_str().cmp(&b["id"].as_str()))); }
    if let Some(b) = &binding {
        let seen = results.len();
        let page: Vec<J> = results.into_iter().skip(offset).take(limit as usize).collect();
        let more = seen > offset + page.len();
        let pagination = json!({"limit": limit, "offset": offset, "returned": page.len(), "has_more": more,
            "matching": if more { J::Null } else { json!(offset + page.len()) },
            "matching_basis": if more { "enumerated in native order through this page; more exist (the total is known on the last page)" } else { "complete enumeration" },
            "next_cursor": if more { json!(page_cursor(b, offset + page.len())) } else { J::Null },
            "continuation": if more { "repeat the identical search with options.cursor = next_cursor" } else { "exhausted" }});
        results = page;
        return finish(db, verify, results, pagination, limitations, ranked_cov, graph_view, method_hits, profile_cov, vector_diag);
    }
    // Store the bounded fused result, never rerun fusion on continuation.
    let key=fused_nonce()?;
    let binding=page_binding(db,&{
        let mut a=a.clone();
        if !a["options"].is_object(){a["options"]=json!({});}
        if let Some(o)=a["options"].as_object_mut(){o.remove("limit");}
        a
    })?;
    let mut bytes=0usize;
    let before=results.len();
    results=results.into_iter().take_while(|r|{bytes+=r.to_string().len();bytes<=8*1024*1024}).collect();
    if results.len()<before {limitations.push("fused snapshot byte budget reached".into());}
    {
        let mut all=FUSED_PAGES.lock().unwrap_or_else(|e|e.into_inner());
        all.retain(|(_,p)|p.created.elapsed()<Duration::from_secs(900));
        while all.len()>=16 {all.remove(0);}
        all.push((key.clone(),FusedPage{binding,request:fused_request(db,a),created:Instant::now(),rows:results,limitations,ranked:ranked_cov,graph:graph_view,hits:method_hits,profiles:profile_cov,vectors:vector_diag}));
    }
    fused_page(db,a,&key,0,limit as usize,verify)
}

/// Source groups, coverage and verification for a result page (shared by both pagination styles).
#[allow(clippy::too_many_arguments)]
fn finish(db: &Db, verify: bool, mut results: Vec<J>, pagination: J, mut limitations: Vec<String>, ranked_cov: J, graph_view: J, method_hits: Map<String, J>, profile_cov: Map<String, J>, vector_diag: Map<String, J>) -> Done {
    let verified = if verify { crate::resolve::attach_evidence(db, &mut results)? } else { 0 };
    if verify && results.iter().any(|r|r["currency"]!="exact"){limitations.push("Some selected contextual evidence unavailable or changed".into());}
    // Candidate retrieval exposes original locators without acquiring originals.
    let mut locators=HashMap::new();
    for hit in &mut results {
        if hit.get("locator").is_some(){continue;}
        let key=hit["source"]["key"].as_str().unwrap_or("").to_string();
        if !locators.contains_key(&key){
            let meta=if key.starts_with("remote/"){db.config(&format!("remote:{key}")).map_err(native)?}else{None};
            locators.insert(key.clone(),meta);
        }
        if let Some(Some(meta))=locators.get(&key){
            hit["locator"]=meta["url"].clone();hit["mode"]=meta["mode"].clone();
        }
    }
    let mut groups: Vec<J> = vec![];
    for r in &results {
        let key = r["source"]["key"].clone();
        if let Some(g) = groups.iter_mut().find(|g| g["source"]["key"] == key) {
            g["ids"].as_array_mut().unwrap().push(r["id"].clone());
            let mut ms: Vec<String> = g["methods"].as_array().unwrap().iter().chain(r["matched_methods"].as_array().unwrap()).filter_map(|x| x.as_str().map(str::to_string)).collect();
            ms.sort(); ms.dedup(); g["methods"] = json!(ms);
        } else {
            let mut ms: Vec<String> = r["matched_methods"].as_array().unwrap().iter().filter_map(|x| x.as_str().map(str::to_string)).collect(); ms.sort();
            groups.push(json!({"source": r["source"], "ids": [r["id"]], "methods": ms}));
        }
    }
    limitations.sort(); limitations.dedup();
    let complete = limitations.is_empty();
    let read = !ranked_cov.is_null() || verified > 0;
    Ok((if complete { "completed" } else { "partial" }, json!({"results": results, "pagination": pagination,
        "coverage": {"complete": complete, "limitations": limitations, "basis": if read { "admitted native knowledge; ranked hits verified against originals" } else { "admitted native knowledge; originals not read" }},
        "graph": graph_view,
        "context": {"ranked_coverage": ranked_cov, "method_hits": method_hits, "profile_coverage": profile_cov, "vector_diagnostics": vector_diag, "source_groups": groups,
                    "interpretation": "Matching signals are investigation leads, not independent factual corroboration; compare source provenance, exact evidence and graph relations."},
        "verification": if read { json!({"mode": "mixed", "originals_read": true, "meaning": "ranked hits carry verified original evidence (currency exact); other hits are candidate leads; resolve an ID to verify its original"}) } else { json!({"mode": "candidate", "originals_read": false, "meaning": "recorded identities, scores, metadata and locators; resolve an ID to verify its original"}) }})))
}
