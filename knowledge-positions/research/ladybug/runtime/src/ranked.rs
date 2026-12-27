//! Ranked search (retrieval.ranked + ranked_pages), ported.
//!
//! Ranked is the one search method that reads originals, and only when explicitly selected
//! (spec §3.3): every scored passage comes from an original fetched through
//! `crate::resolve::fetch` (the established remote safety rules) whose whole-source sha256
//! equals the recorded version. A changed or inaccessible original is skipped with a stated
//! limitation and is never scored. No persistent index or second store: a verified result
//! snapshot lives in owner memory for at most TTL_SECONDS and pages are cursors into it.
//!
//! Local originals are read from the admitted root through `crate::resolve::read_original` (the
//! same root containment and byte cap resolve uses). UTF-8 originals are scored as exact byte
//! spans. Originals that are not UTF-8 text (Office XML, PDF, transcoded UTF-16, rendered DOM)
//! are scored over their admitted native text positions (`crate::native_text`), read from the
//! verified stored observation after the original itself is verified (LESSONS-LEARNED-AND-APPLIED.md:139).
use lbug::{LogicalType, Value};
use serde_json::{json, Map, Value as J};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::io::Read;
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crate::db::Db;
use crate::ops::{fault, Fault};

/// Web originals read at once (retrieval.REMOTE_READERS).
const REMOTE_READERS: usize = 8;
const POSITION_MAP_LIMIT: usize = 8;
pub const DEFAULT_ROWS: usize = 50;
pub const PAGE_ROWS: usize = 200;
const PAGE_BYTES: usize = 2 * 1024 * 1024;
const SNAPSHOT_ROWS: usize = 4096;
const SNAPSHOT_BYTES: usize = 8 * 1024 * 1024;
const MAX_SNAPSHOTS: usize = 4;
pub const TTL_SECONDS: u64 = 900;
/// Kinds whose text the parser states itself (crate::native_text), besides the whole source.
const NATIVE_KINDS: &[&str] = &["source", "office_xml_node", "pdf_page_text", "text", "rendered_dom", "title", "section_header", "list_item", "table", "code", "formula", "caption", "group"];
const STOP: &[&str] = &["what", "why", "how", "when", "where", "does", "do", "did", "is", "are", "was", "were", "the", "a", "an", "to", "of", "in", "and", "or", "for", "from", "on", "with", "it", "its", "can", "could", "should", "we", "our", "you", "your", "this", "that", "be", "been", "have", "has", "had", "about", "which", "same", "never", "really", "thing", "learn"];
/// Explicit, deterministic query expansion; expanded terms are leads, never assertions.
const EXPANSIONS: &[(&str, &[&str])] = &[
    ("shrink", &["reclaim", "compact", "reusable", "vacuum", "physical", "size"]),
    ("twice", &["duplicate", "duplication", "repeat", "redundant", "copy"]),
    ("eras", &["blank", "lost", "loss", "remove", "discard"]),
    ("stor", &["persist", "payload", "representation"]),
];

/// retrieval.stem
pub fn stem(w: &str) -> String {
    for suffix in ["ation", "ing", "ed", "es", "s"] {
        if w.ends_with(suffix) && w.chars().count() - suffix.len() >= 4 { return w[..w.len() - suffix.len()].to_string() }
    }
    w.to_string()
}

/// retrieval.tokens: `[a-z0-9]+` over Python `str.lower()`, stop words removed, stemmed.
/// Rust `to_lowercase` follows the same Unicode mapping (e.g. KELVIN SIGN -> 'k').
pub fn tokens(text: &str) -> Vec<String> {
    let lower = text.to_lowercase();
    let mut out = vec![];
    let mut cur = String::new();
    for c in lower.chars().chain(std::iter::once(' ')) {
        if c.is_ascii_lowercase() || c.is_ascii_digit() { cur.push(c) }
        else if !cur.is_empty() {
            if !STOP.contains(&cur.as_str()) { out.push(stem(&cur)) }
            cur.clear();
        }
    }
    out
}

fn counter(ts: Vec<String>) -> BTreeMap<String, f64> {
    let mut c = BTreeMap::new();
    for t in ts { *c.entry(t).or_insert(0.0) += 1.0 }
    c
}

/// Python `str.splitlines(keepends=True)` boundaries.
fn split_lines(s: &str) -> Vec<&str> {
    let mut out = vec![];
    let (mut start, b) = (0, s.as_bytes());
    let mut it = s.char_indices().peekable();
    while let Some((i, c)) = it.next() {
        let end = match c {
            '\r' => { if b.get(i + 1) == Some(&b'\n') { it.next(); i + 2 } else { i + 1 } }
            '\n' | '\x0b' | '\x0c' | '\x1c' | '\x1d' | '\x1e' | '\u{85}' | '\u{2028}' | '\u{2029}' => i + c.len_utf8(),
            _ => continue,
        };
        out.push(&s[start..end]);
        start = end;
    }
    if start < s.len() { out.push(&s[start..]) }
    out
}

/// One scored passage window: (byte offset in the original, text, matched counts, matched terms, token count).
struct Passage { offset: usize, text: String, counts: BTreeMap<String, f64>, matched: BTreeSet<String>, token_count: f64 }

/// retrieval.ranked.passages with byte offsets: 6-line windows stepping 3 lines; windows over
/// 1400 characters are split every 1000 characters into 1400-character slices.
fn passages(body: &str, title: &BTreeMap<String, f64>, q: &BTreeMap<String, f64>) -> (Vec<Passage>, BTreeSet<String>) {
    let lines = split_lines(body);
    let mut seen: BTreeSet<String> = title.keys().cloned().collect();
    let mut scored = vec![];
    let mut byte_start = 0usize;
    let mut n = 0;
    while n < lines.len() {
        let passage: String = lines[n..(n + 6).min(lines.len())].concat();
        let step_bytes: usize = lines[n..(n + 3).min(lines.len())].iter().map(|l| l.len()).sum();
        let byte_offset = byte_start;
        byte_start += step_bytes;
        let chars: Vec<(usize, char)> = passage.char_indices().collect();
        let windows: Vec<(usize, &str)> = if chars.len() > 1400 {
            (0..chars.len()).step_by(1000).map(|j| {
                let a = chars[j].0;
                let b = chars.get(j + 1400).map(|x| x.0).unwrap_or(passage.len());
                (a, &passage[a..b])
            }).collect()
        } else { vec![(0, passage.as_str())] };
        for (byte_in_passage, text) in windows {
            let counts = counter(tokens(text));
            seen.extend(counts.keys().cloned());
            let matched: BTreeSet<String> = q.keys().filter(|w| counts.contains_key(*w) || title.contains_key(*w)).cloned().collect();
            if !matched.is_empty() {
                let token_count = counts.values().sum();
                let mc = matched.iter().map(|w| (w.clone(), counts.get(w).copied().unwrap_or(0.0))).collect();
                scored.push(Passage { offset: byte_offset + byte_in_passage, text: text.to_string(), counts: mc, matched, token_count });
            }
        }
        n += 3;
    }
    (scored, seen)
}

/// The ranked passage score (retrieval.ranked), terms iterated in sorted order.
fn score(p: &Passage, q: &BTreeMap<String, f64>, idf: &BTreeMap<String, f64>, title: &BTreeMap<String, f64>, original: &BTreeSet<String>, query_fold: &str) -> f64 {
    let mut s: f64 = p.matched.iter().map(|w| {
        let c = p.counts[w];
        q[w] * idf[w] * (c / (c + 0.8 + p.token_count / 180.0) + if title.get(w).copied().unwrap_or(0.0) > 0.0 { 1.5 } else { 0.0 })
    }).sum();
    s *= p.matched.iter().map(|w| q[w]).sum::<f64>() / q.values().sum::<f64>();
    if crate::text::casefold(&p.text).contains(query_fold) { s += idf.values().sum::<f64>() }
    if original.intersection(&p.matched).count() >= 2 { s *= 1.25 }
    s
}

fn sha(b: &[u8]) -> String { hex::encode(Sha256::digest(b)) }
fn s(v: &str) -> Value { Value::String(v.to_string()) }
fn native(e: String) -> Fault { fault("native_error", e) }
fn size(row: &J) -> usize { serde_json::to_vec(row).map(|v| v.len()).unwrap_or(0) }

/// retrieval.ranked, verification against originals; `collect` bounds a snapshot.
pub fn ranked(db: &Db, query: &str, options: &J, collect: Option<(usize, usize)>) -> Result<J, Fault> {
    let started = Instant::now();
    let mut timings: BTreeMap<&str, f64> = BTreeMap::new();
    let original: BTreeSet<String> = tokens(query).into_iter().collect();
    let mut q: BTreeMap<String, f64> = original.iter().map(|w| (w.clone(), 1.0)).collect();
    for w in &original {
        if let Some((_, syn)) = EXPANSIONS.iter().find(|(k, _)| k == w) { for x in *syn { q.entry(stem(x)).or_insert(0.35); } }
    }
    let kind = options["kind"].as_str();
    if kind.is_some_and(|k| !NATIVE_KINDS.contains(&k)) { return Err(fault("invalid_input", "ranked supports source roots and native text positions")) }
    if options.get("threshold").is_some() { return Err(fault("invalid_input", "ranked scores are not normalized; threshold not applicable")) }
    if q.is_empty() { return Ok(json!({"results": [], "coverage": {"complete": false, "limitations": ["No discriminating query terms"]}, "graph": null})) }
    let limit = collect.map(|c| c.0).unwrap_or(options["limit"].as_u64().unwrap_or(DEFAULT_ROWS as u64) as usize);
    let cap = options["candidate_limit"].as_u64().map(|x| x as usize);
    let batch_size = match options.get("batch_size") { None => 20, Some(b) => match b.as_u64() { Some(x) if x >= 1 => x as usize, _ => return Err(fault("invalid_input", "invalid batch size")) } };
    let remote_budget = options["remote_limit"].as_u64().map(|x| x as usize);
    let prefix = options["source_prefix"].as_str().unwrap_or("");
    let mut limitations: Vec<String> = vec![];
    let (mut considered, mut searched, mut remote_attempts) = (0usize, 0usize, 0usize);
    let mut df: BTreeMap<String, f64> = BTreeMap::new();
    /// `unit`: a native text position (id, kind, location, evidence digests); None = a byte-addressable original.
    struct Doc { root: String, path: String, version: String, title: BTreeMap<String, f64>, scored: Vec<Passage>, size: usize, unit: Option<(String, String, J, J)> }
    let mut docs: Vec<Doc> = vec![];
    let mut metadata: HashMap<String, J> = HashMap::new();
    // Source roots in stable order, batch by batch, within the candidate budget.
    let mut skip = 0usize;
    let mut text_roots: HashSet<String> = HashSet::new();
    'batches: loop {
        let batch = match cap { None => batch_size, Some(c) => batch_size.min(c + 1 - skip) };
        let t = Instant::now();
        let rows = db.q("MATCH (n:JItem),(s:JNative) WHERE s.id=n.nativeId AND n.active=true AND n.kind='source' AND n.sourceKey STARTS WITH $p RETURN n.id,n.sourceKey,n.version,s.id,(n.lexical IS NOT NULL OR n.startChar IS NOT NULL) ORDER BY n.sourceKey,n.id SKIP $skip LIMIT $batch",
            vec![("p", s(prefix)), ("skip", Value::Int64(skip as i64)), ("batch", Value::Int64(batch as i64))]).map_err(native)?;
        *timings.entry("source_query_seconds").or_default() += t.elapsed().as_secs_f64();
        let n_rows = rows.len();
        let mut selected = vec![];
        for r in rows {
            if cap.is_some_and(|c| skip >= c) { limitations.push("Source candidate budget reached".into()); break }
            skip += 1;
            selected.push(r);
        }
        // Read up to REMOTE_READERS originals at once; native queries and budgets stay here.
        for chunk in selected.chunks(REMOTE_READERS) {
            let mut jobs: Vec<(usize, String)> = vec![];
            let mut plan: Vec<(String, String, String, String, Option<J>, Option<usize>)> = vec![];
            for r in chunk {
                let (root, path, version) = (r[0].as_str().unwrap_or("").to_string(), r[1].as_str().unwrap_or("").to_string(), r[2].as_str().unwrap_or("").to_string());
                let native_id = r[3].as_str().unwrap_or("").to_string();
                // Admission's own decision (the observation had a native text output kind:
                // tree_sitter, markdown, text, rendered_dom) is recorded as the source unit's text.
                if r[4].as_bool() == Some(true) { text_roots.insert(root.clone()); }
                let meta = if path.starts_with("remote/") { db.config(&format!("remote:{path}")).map_err(native)? } else { None };
                let mut job = None;
                if let Some(m) = &meta {
                    let url = m["url"].as_str().unwrap_or("");
                    if url.starts_with("https://") && remote_budget.is_none_or(|b| remote_attempts + jobs.len() < b) {
                        job = Some(jobs.len()); jobs.push((plan.len(), url.to_string()));
                    }
                }
                plan.push((root, path, version, native_id, meta, job));
            }
            let t = Instant::now();
            let fetched: Vec<Result<Vec<u8>, J>> = std::thread::scope(|sc| {
                let hs: Vec<_> = jobs.iter().map(|(_, u)| sc.spawn(move || crate::resolve::fetch(u))).collect();
                hs.into_iter().map(|h| h.join().unwrap_or_else(|_| Err(json!({"reason": "source_network_error"})))).collect()
            });
            *timings.entry("source_read_seconds").or_default() += t.elapsed().as_secs_f64();
            for (root, path, version, native_id, meta, job) in plan {
                considered += 1;
                let local: Vec<u8>;
                let raw: &Vec<u8> = match &meta {
                    Some(m) => {
                        metadata.insert(path.clone(), m.clone());
                        if remote_budget.is_some_and(|b| remote_attempts >= b) { limitations.push("Remote candidate fetch budget reached".into()); continue }
                        remote_attempts += 1;
                        match job.map(|j| &fetched[j]) { Some(Ok(raw)) => raw, _ => { limitations.push("source_inaccessible".into()); continue } }
                    }
                    // Local original: the admitted root, with resolve's containment and byte cap.
                    None => {
                        let t = Instant::now();
                        let read = crate::resolve::read_original(db, &path);
                        *timings.entry("source_read_seconds").or_default() += t.elapsed().as_secs_f64();
                        match read { Ok((raw, _)) => { local = raw; &local } Err(_) => { limitations.push("source_inaccessible".into()); continue } }
                    }
                };
                // Never score stale text: the original must be exactly the recorded version.
                if format!("sha256:{}", sha(raw)) != version { limitations.push("source_changed".into()); continue }
                let title = counter(tokens(&path));
                // Raw bytes are scored as text only for a source whose native observation was text
                // and only when they are exact UTF-8; every other source (Office, PDF, images,
                // opaque, transcoded UTF-16) is scored through its native text positions.
                let body = if text_roots.contains(&root) { std::str::from_utf8(raw).ok() } else { None };
                let t = Instant::now();
                let Some(body) = body else {
                    // Native text positions from the verified observation (never the compressed bytes).
                    // Streamed one native row at a time (crate::obs_stream), digest verified at the end.
                    let mut found = vec![];
                    let streamed = crate::obs_stream::rows(db, &native_id, &path, &version, Some(raw), &mut |p, r| { found.extend(crate::native_text::row_units(p, r, None)?); Ok(()) });
                    let units = match streamed.map(|_| found) {
                        Ok(u) => u,
                        Err(code) => { limitations.push(code.to_string()); continue }
                    };
                    if units.is_empty() { limitations.push("native_output_has_no_searchable_text".into()); continue }
                    searched += 1;
                    let mut seen_all: BTreeSet<String> = BTreeSet::new();
                    let mut eligible = false;
                    for u in units {
                        if kind.is_some_and(|k| k != u.kind) { continue }
                        eligible = true;
                        let (scored, seen) = passages(&u.text, &BTreeMap::new(), &q);
                        seen_all.extend(seen);
                        if scored.is_empty() { continue }
                        let id = crate::text::identity(&db.authority, &path, &version, &u.kind, &u.unit_key);
                        let ev = crate::native_text::evidence(&u, &version);
                        docs.push(Doc { root: id.clone(), path: path.clone(), version: version.clone(), title: BTreeMap::new(), scored, size: u.text.len(), unit: Some((id, u.kind, u.location, ev)) });
                    }
                    if !eligible && kind == Some("source") { limitations.push("native_text_positions_excluded_by_kind".into()) }
                    for w in seen_all.iter().filter(|w| q.contains_key(*w)) { *df.entry(w.clone()).or_default() += 1.0 }
                    *timings.entry("projection_seconds").or_default() += t.elapsed().as_secs_f64();
                    continue;
                };
                searched += 1;
                if kind.is_some_and(|k| k != "source") { continue }
                let (scored, seen) = passages(body, &title, &q);
                *timings.entry("projection_seconds").or_default() += t.elapsed().as_secs_f64();
                for w in seen.iter().filter(|w| q.contains_key(*w)) { *df.entry(w.clone()).or_default() += 1.0 }
                if !scored.is_empty() { docs.push(Doc { root, path, version, title, scored, size: raw.len(), unit: None }) }
            }
        }
        if n_rows < batch || limitations.iter().any(|l| l == "Source candidate budget reached") { break 'batches }
    }
    // A native text hit names an admitted position: unit ids are checked against active records.
    let unit_ids: Vec<String> = docs.iter().filter_map(|d| d.unit.as_ref().map(|u| u.0.clone())).collect();
    if !unit_ids.is_empty() {
        let found = admitted(db, &unit_ids)?;
        let before = docs.len();
        docs.retain(|d| d.unit.as_ref().is_none_or(|u| found.get(&u.0).is_some_and(|(k, sk, v)| k == u.1.as_str() && sk == d.path.as_str() && v == d.version.as_str())));
        if docs.len() < before { limitations.push("native_position_not_admitted".into()) }
    }
    let t = Instant::now();
    let idf: BTreeMap<String, f64> = q.keys().map(|w| { let d = df.get(w).copied().unwrap_or(0.0); (w.clone(), (1.0 + (searched as f64 - d + 0.5) / (d + 0.5)).ln()) }).collect();
    let query_fold = crate::text::casefold(query);
    // Best passage per document (first maximum wins, as in Python).
    let mut hits: Vec<(f64, &Doc, &Passage)> = docs.iter().map(|d| {
        let mut best: Option<(f64, &Passage)> = None;
        for p in &d.scored { let sc = score(p, &q, &idf, &d.title, &original, &query_fold); if best.is_none_or(|b| sc > b.0) { best = Some((sc, p)) } }
        let (sc, p) = best.unwrap();
        (sc, d, p)
    }).collect();
    hits.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal).then(a.1.path.cmp(&b.1.path)).then(a.1.root.cmp(&b.1.root)));
    timings.insert("rank_seconds", t.elapsed().as_secs_f64());
    let t = Instant::now();
    let mut results: Vec<J> = vec![];
    let (mut result_bytes, mut snapshot_bound) = (0usize, false);
    for (sc, d, p) in &hits {
        if results.len() >= limit { break }
        // The original was fetched, hash-verified and strictly decoded before scoring.
        let b = p.text.as_bytes();
        let excerpt: BTreeSet<String> = tokens(&p.text).into_iter().filter(|w| q.contains_key(w)).collect();
        let mut src = json!({"authority": db.authority, "key": d.path, "version": d.version});
        if let Some(m) = metadata.get(&d.path) { src["url"] = m["url"].clone(); src["mode"] = m["mode"].clone() }
        // Byte-addressable originals carry a source byte span; native text units carry the
        // parser's own coordinates (XML part range or native output text) and no source byte span.
        let evidence = match &d.unit {
            None => json!({"text": p.text, "byte_span": [p.offset, p.offset + b.len()],
                "extent": if p.offset == 0 && b.len() == d.size { "whole_original" } else { "source_span" }, "span_sha256": sha(b)}),
            Some((_, _, location, digests)) => {
                let mut e = json!({"text": p.text, "extent": if p.offset == 0 && b.len() == d.size { "native_text_unit" } else { "native_text_passage" },
                    "unit_text_byte_span": [p.offset, p.offset + b.len()], "location": location});
                for (k, v) in digests.as_object().into_iter().flatten() { e[k] = v.clone() }
                e
            }
        };
        let hit = json!({"id": d.root, "source": src, "kind": d.unit.as_ref().map(|u| u.1.as_str()).unwrap_or("source"), "method": "ranked", "matched_methods": ["ranked"], "score": sc, "currency": "exact",
            "matched_terms": p.matched, "excerpt_matches": excerpt,
            "title_matches": d.title.keys().filter(|w| q.contains_key(*w)).collect::<Vec<_>>(),
            "expanded_terms": q.keys().filter(|w| !original.contains(*w)).collect::<Vec<_>>(),
            "evidence": evidence});
        if let Some((_, max_bytes)) = collect {
            let n = size(&hit);
            if result_bytes + n > max_bytes { snapshot_bound = true; break }
            result_bytes += n;
        }
        results.push(hit);
    }
    timings.insert("evidence_seconds", t.elapsed().as_secs_f64());
    let t = Instant::now();
    map_positions(db, &mut results)?;
    timings.insert("position_map_seconds", t.elapsed().as_secs_f64());
    if let Some((_, max_bytes)) = collect {
        // Positions are part of each stored row: keep the snapshot within its byte bound.
        let mut total: usize = results.iter().map(size).sum();
        while total > max_bytes { if let Some(r) = results.pop() { total -= size(&r); snapshot_bound = true } else { break } }
    }
    timings.insert("total_seconds", started.elapsed().as_secs_f64());
    limitations.sort(); limitations.dedup();
    let matching_sources: BTreeSet<&str> = hits.iter().map(|h| h.1.path.as_str()).collect();
    Ok(json!({"results": results,
        "timings": timings.into_iter().map(|(k, v)| (k.to_string(), json!((v * 1e6).round() / 1e6))).collect::<Map<String, J>>(),
        "coverage": {"complete": limitations.is_empty(), "limitations": limitations, "sources_considered": considered, "batch_size": batch_size,
            "sources_searched": searched, "remote_attempted": remote_attempts, "matching_sources": matching_sources.len(),
            "matching_positions": hits.len(), "returned_results": results.len(), "results_truncated": hits.len() > limit || snapshot_bound},
        "rejected_leads": [], "graph": null}))
}

/// retrieval.map_positions: attach existing active fine-grained KPs that contain (finest first)
/// or overlap each verified byte span; recorded IDs only, one bounded native query per page.
pub(crate) fn map_positions(db: &Db, hits: &mut [J]) -> Result<(), Fault> {
    let ty = LogicalType::Struct { fields: vec![("i".into(), LogicalType::Int64), ("key".into(), LogicalType::String), ("v".into(), LogicalType::String), ("a".into(), LogicalType::Int64), ("b".into(), LogicalType::Int64)] };
    let spans: Vec<Value> = hits.iter().enumerate().filter_map(|(n, h)| {
        let bs = h["evidence"]["byte_span"].as_array()?;
        Some(Value::Struct(vec![("i".into(), Value::Int64(n as i64)), ("key".into(), s(h["source"]["key"].as_str()?)), ("v".into(), s(h["source"]["version"].as_str()?)),
            ("a".into(), Value::Int64(bs[0].as_i64()?)), ("b".into(), Value::Int64(bs[1].as_i64()?))]))
    }).collect();
    if spans.is_empty() { return Ok(()) }
    let rows = db.q("UNWIND $spans AS s MATCH (n:JItem) WHERE n.active=true AND n.sourceKey=s.key AND n.version=s.v AND n.kind<>'source' AND n.startByte IS NOT NULL AND n.startByte<s.b AND n.endByte>s.a RETURN s.i,s.a,s.b,n.id,n.kind,n.startByte,n.endByte",
        vec![("spans", Value::List(ty, spans))]).map_err(native)?;
    let mut found: BTreeMap<usize, Vec<((i64, i64, i64), String, J, i64, i64, bool)>> = BTreeMap::new();
    for r in rows {
        let (n, a0, b0, a, b) = (r[0].as_i64().unwrap_or(0) as usize, r[1].as_i64().unwrap_or(0), r[2].as_i64().unwrap_or(0), r[5].as_i64().unwrap_or(0), r[6].as_i64().unwrap_or(0));
        let contains = a <= a0 && b >= b0;
        let key = if contains { (0, b - a, a) } else { (1, a, b - a) };
        found.entry(n).or_default().push((key, r[3].as_str().unwrap_or("").to_string(), r[4].clone(), a, b, contains));
    }
    for (n, mut c) in found {
        c.sort_by(|x, y| x.0.cmp(&y.0).then(x.1.cmp(&y.1)));
        hits[n]["positions"] = c.into_iter().take(POSITION_MAP_LIMIT).map(|(_, i, kind, a, b, contains)|
            json!({"id": i, "kind": kind, "byte_span": [a, b], "relation": if contains { "contains_evidence" } else { "overlaps_evidence" }})).collect();
    }
    Ok(())
}

// ---------------------------------------------------------------------------------------------
// Ranked pages (ranked_pages.RankedPages): a short-lived verified snapshot in owner memory.
// A cursor enumerates that snapshot; it never starts a new retrieval.

struct Snapshot {
    binding: (String, u64, u64, String),
    fingerprint: (String, String),
    registry: String,
    prefix: String,
    rows: Vec<J>,
    result: J,
    rejected_count: usize,
    at: String,
    expires: Instant,
    cursors: Vec<(String, usize)>,
}

static SNAPSHOTS: Mutex<Vec<(String, Snapshot)>> = Mutex::new(Vec::new());

fn token_hex() -> String {
    let mut b = [0u8; 16];
    let _ = std::fs::File::open("/dev/urandom").and_then(|mut f| f.read_exact(&mut b));
    hex::encode(b)
}

/// JSON with object keys sorted (Python sort_keys=True), for an exact options fingerprint.
fn canonical(v: &J) -> J {
    match v {
        J::Object(m) => J::Object(m.iter().collect::<BTreeMap<_, _>>().into_iter().map(|(k, v)| (k.clone(), canonical(v))).collect()),
        J::Array(a) => J::Array(a.iter().map(canonical).collect()),
        x => x.clone(),
    }
}

fn fingerprint(query: &str, options: &J) -> (String, String) {
    let mut o = options.as_object().cloned().unwrap_or_default();
    o.remove("limit"); o.remove("cursor");
    (query.to_string(), canonical(&J::Object(o)).to_string())
}

/// Exact database file, identity and authority the snapshot belongs to.
fn binding(db: &Db) -> (String, u64, u64, String) {
    use std::os::unix::fs::MetadataExt;
    let m = std::fs::metadata(&db.path).ok();
    (db.binding.clone(), m.as_ref().map(|m| m.dev()).unwrap_or(0), m.as_ref().map(|m| m.ino()).unwrap_or(0), db.authority.clone())
}

/// Digest of the admitted source registry in scope: any admission change invalidates pages.
fn registry(db: &Db, prefix: &str) -> Result<String, Fault> {
    let rows = db.q("MATCH (r:JReceipt) WHERE r.sourceKey STARTS WITH $p RETURN r.sourceKey,r.version,r.count ORDER BY r.sourceKey", vec![("p", s(prefix))]).map_err(native)?;
    Ok(sha(serde_json::to_string(&rows).unwrap_or_default().as_bytes()))
}

fn utc_now() -> String {
    let d = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or(Duration::ZERO);
    let (secs, micros) = (d.as_secs() as i64, d.subsec_micros());
    let (days, rem) = (secs.div_euclid(86400), secs.rem_euclid(86400));
    // Civil date from days since 1970-01-01 (Howard Hinnant's algorithm).
    let z = days + 719468; let era = z.div_euclid(146097); let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153; let day = doy - (153 * mp + 2) / 5 + 1; let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}.{micros:06}+00:00", rem / 3600, rem % 3600 / 60, rem % 60)
}

fn expire(snaps: &mut Vec<(String, Snapshot)>) { let now = Instant::now(); snaps.retain(|(_, s)| s.expires > now) }

/// Exact admitted (kind, sourceKey, version) for active ids (retrieval.admitted_positions).
fn admitted(db: &Db, ids: &[String]) -> Result<HashMap<String, (J, J, J)>, Fault> {
    let mut out = HashMap::new();
    for chunk in ids.chunks(256) {
        let rows = db.q("UNWIND $ids AS i MATCH (n:JItem {id:i}) WHERE n.active=true RETURN n.id,n.kind,n.sourceKey,n.version",
            vec![("ids", Value::List(LogicalType::String, chunk.iter().map(|x| s(x)).collect()))]).map_err(native)?;
        for r in rows { out.insert(r[0].as_str().unwrap_or("").to_string(), (r[1].clone(), r[2].clone(), r[3].clone())); }
    }
    Ok(out)
}

/// search(method=ranked): start a verified snapshot, or page an existing one with options.cursor.
pub fn ranked_page(db: &Db, query: &str, options: &J) -> Result<J, Fault> {
    if let Some(cursor) = options.get("cursor") {
        let cursor = cursor.as_str().unwrap_or("");
        let mut snaps = SNAPSHOTS.lock().unwrap();
        expire(&mut snaps);
        let Some((key, offset)) = snaps.iter().find_map(|(k, s)| s.cursors.iter().find(|(c, _)| c == cursor).map(|(_, o)| (k.clone(), *o)))
            else { return Err(fault("retrieval_cursor_expired", "Ranked page cursor expired or unknown; start a new search")) };
        drop(snaps);
        return page(db, query, options, &key, offset, false);
    }
    let selected = binding(db);
    let prefix = options["source_prefix"].as_str().unwrap_or("").to_string();
    let receipt = registry(db, &prefix)?;
    let mut result = ranked(db, query, options, Some((SNAPSHOT_ROWS, SNAPSHOT_BYTES)))?;
    // Only bounded result rows, metadata and exact excerpts survive; originals are not kept.
    let rows = result.as_object_mut().and_then(|o| o.remove("results")).and_then(|r| if let J::Array(a) = r { Some(a) } else { None }).unwrap_or_default();
    let rejected = result.as_object_mut().and_then(|o| o.remove("rejected_leads")).and_then(|r| r.as_array().map(|a| a.len())).unwrap_or(0);
    let key = token_hex();
    {
        let mut snaps = SNAPSHOTS.lock().unwrap();
        expire(&mut snaps);
        snaps.push((key.clone(), Snapshot { binding: selected, fingerprint: fingerprint(query, options), registry: receipt, prefix, rows, result, rejected_count: rejected,
            at: utc_now(), expires: Instant::now() + Duration::from_secs(TTL_SECONDS), cursors: vec![] }));
        while snaps.len() > MAX_SNAPSHOTS { snaps.remove(0); }
    }
    page(db, query, options, &key, 0, true)
}

fn page(db: &Db, query: &str, options: &J, key: &str, offset: usize, first: bool) -> Result<J, Fault> {
    let t = Instant::now();
    let current_binding = binding(db);
    let current_registry = if first { None } else {
        let prefix = SNAPSHOTS.lock().unwrap().iter().find(|(k, _)| k == key).map(|(_, s)| s.prefix.clone());
        match prefix { Some(p) => Some(registry(db, &p)?), None => return Err(fault("retrieval_cursor_expired", "Ranked page cursor expired")) }
    };
    let mut snaps = SNAPSHOTS.lock().unwrap();
    expire(&mut snaps);
    let Some(at) = snaps.iter().position(|(k, _)| k == key) else { return Err(fault("retrieval_cursor_expired", "Ranked page cursor expired")) };
    if snaps[at].1.binding != current_binding || snaps[at].1.fingerprint != fingerprint(query, options) {
        return Err(fault("retrieval_cursor_scope_mismatch", "Poll the identical search, scope and options."))
    }
    if current_registry.is_some_and(|r| r != snaps[at].1.registry) { snaps.remove(at); return Err(fault("retrieval_snapshot_changed", "Admitted sources changed since the snapshot; start a new search")) }
    let requested = options["limit"].as_u64().map(|x| x as usize).unwrap_or(DEFAULT_ROWS);
    let limit = requested.min(PAGE_ROWS);
    let mut rows = vec![]; let mut nbytes = 0;
    for row in snaps[at].1.rows.iter().skip(offset).take(limit) {
        let n = size(row);
        if n > PAGE_BYTES { return Err(fault("retrieval_page_item_too_large", "A ranked result exceeds the page byte bound")) }
        if nbytes + n > PAGE_BYTES { break }
        rows.push(row.clone()); nbytes += n;
    }
    if !first {
        // Continuation re-checks admitted identities and versions, not provider access.
        let ids: Vec<String> = rows.iter().filter(|r| r["currency"] == "exact").filter_map(|r| r["id"].as_str().map(str::to_string)).collect();
        drop(snaps);
        let verified = admitted(db, &ids)?;
        snaps = SNAPSHOTS.lock().unwrap();
        let Some(at2) = snaps.iter().position(|(k, _)| k == key) else { return Err(fault("retrieval_cursor_expired", "Ranked page cursor expired")) };
        for r in rows.iter().filter(|r| r["currency"] == "exact") {
            let ok = verified.get(r["id"].as_str().unwrap_or("")).is_some_and(|(k, sk, v)| *k == r["kind"] && *sk == r["source"]["key"] && *v == r["source"]["version"]);
            if !ok { snaps.remove(at2); return Err(fault("retrieval_snapshot_changed", "Admitted positions changed since the snapshot; start a new search")) }
        }
        return finish(&mut snaps[at2].1, rows, offset, requested, limit, nbytes, first, t);
    }
    finish(&mut snaps[at].1, rows, offset, requested, limit, nbytes, first, t)
}

#[allow(clippy::too_many_arguments)]
fn finish(s: &mut Snapshot, rows: Vec<J>, offset: usize, requested: usize, limit: usize, nbytes: usize, first: bool, t: Instant) -> Result<J, Fault> {
    let end = offset + rows.len();
    let more = end < s.rows.len();
    let cursor = if more {
        Some(match s.cursors.iter().find(|(_, i)| *i == end) { Some((c, _)) => c.clone(), None => { let c = token_hex(); s.cursors.push((c.clone(), end)); c } })
    } else { None };
    let mut data = s.result.clone();
    let total = data["coverage"]["matching_positions"].as_u64().unwrap_or(0) as usize;
    data["rejected_leads"] = J::Array(rows.iter().filter(|r| r["currency"] != "exact").cloned().collect());
    data["results"] = J::Array(rows.clone());
    data["coverage"]["returned_results"] = json!(rows.len());
    data["coverage"]["results_truncated"] = json!(end < total);
    data["coverage"]["rejected_positions"] = json!(s.rejected_count);
    data["pagination"] = json!({"state": "ready", "offset": offset, "requested_limit": requested, "page_limit": limit,
        "matching_positions": total, "available_positions": s.rows.len(), "page_result_bytes": nbytes,
        "remaining_positions": s.rows.len() - end, "has_more": more, "next_cursor": cursor,
        "snapshot_truncated": s.result["coverage"]["results_truncated"].as_bool().unwrap_or(false) || s.rows.len() < total,
        "snapshot_verified_at": s.at, "cursor_ttl_seconds": TTL_SECONDS,
        "currency_basis": "original verified at snapshot creation; continuation checks admitted source versions and identities, not renewed provider access"});
    if !first { data["timings"] = json!({"snapshot_search": s.result["timings"], "continuation_seconds": (t.elapsed().as_secs_f64() * 1e6).round() / 1e6}) }
    Ok(data)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stem_rules() {
        // Suffix removed only when at least 4 characters remain; first matching suffix wins.
        assert_eq!(stem("computation"), "comput");
        assert_eq!(stem("indexing"), "index");
        assert_eq!(stem("ring"), "ring");
        assert_eq!(stem("stored"), "stor");
        // "es" would leave 3 characters, so the later "s" rule applies (Python: "boxe").
        assert_eq!(stem("boxes"), "boxe");
        assert_eq!(stem("tests"), "test");
        assert_eq!(stem("bus"), "bus");
    }

    #[test]
    fn tokens_rules() {
        assert_eq!(tokens("What is the Temporal-Computation of 2 SDFs?"), vec!["temporal", "comput", "2", "sdfs"]);
        // Python str.lower(): KELVIN SIGN lowers to ASCII 'k'; other non-ASCII letters split tokens.
        assert_eq!(tokens("\u{212A}ilo caf\u{e9}s"), vec!["kilo", "caf", "s"]);
        assert!(tokens("the and of").is_empty());
    }

    #[test]
    fn splitlines_matches_python() {
        assert_eq!(split_lines("a\nb\r\nc\rd\u{2028}e"), vec!["a\n", "b\r\n", "c\r", "d\u{2028}", "e"]);
        assert_eq!(split_lines("x\n"), vec!["x\n"]);
        assert!(split_lines("").is_empty());
    }

    #[test]
    fn passage_offsets_and_scoring() {
        let body = "intro line\nsecond\nthird\nTemporal computation here\nfifth\nsixth\nseventh\n";
        let q: BTreeMap<String, f64> = tokens("temporal computation").into_iter().map(|w| (w, 1.0)).collect();
        let title = counter(tokens("remote/x/notes.md"));
        let (scored, seen) = passages(body, &title, &q);
        assert!(seen.contains("temporal"));
        // Windows start every 3 lines: offsets 0 and the byte offset of line 4.
        let offsets: Vec<usize> = scored.iter().map(|p| p.offset).collect();
        assert_eq!(offsets, vec![0, "intro line\nsecond\nthird\n".len()]);
        // Each window's text is the exact bytes at its offset in the original.
        for p in &scored { assert_eq!(&body.as_bytes()[p.offset..p.offset + p.text.len()], p.text.as_bytes()) }
        let original: BTreeSet<String> = q.keys().cloned().collect();
        let idf: BTreeMap<String, f64> = q.keys().map(|w| (w.clone(), (1.0f64 + 0.5 / 1.5).ln())).collect();
        let sc = score(&scored[0], &q, &idf, &title, &original, "temporal computation");
        // Both terms once in the first 6-line window (9 tokens, as Python tokens() gives):
        // per-term c/(c+0.8+9/180); full coverage; exact phrase adds sum(idf); 2 originals x1.25.
        let per = 1.0 / (1.0 + 0.8 + 9.0 / 180.0);
        let want = (2.0 * idf["temporal"] * per + idf.values().sum::<f64>()) * 1.25;
        assert!((sc - want).abs() < 1e-12, "{sc} vs {want}");
    }

    #[test]
    fn long_passage_windows_slice_characters() {
        let line = "é".repeat(1500) + "\n";
        let q: BTreeMap<String, f64> = [("x".to_string(), 1.0)].into();
        let body = format!("{line}x\n");
        let (scored, _) = passages(&body, &BTreeMap::new(), &q);
        // Windows at char 0 and 1000 of the 1502-char passage; offsets are byte offsets ("é" is 2 bytes).
        assert_eq!(scored.len(), 1);
        assert_eq!(scored[0].offset, 2000);
        assert_eq!(&body.as_bytes()[scored[0].offset..scored[0].offset + scored[0].text.len()], scored[0].text.as_bytes());
    }

    #[test]
    fn canonical_sorts_keys() {
        assert_eq!(canonical(&json!({"b": 1, "a": {"d": 2, "c": 3}})).to_string(), r#"{"a":{"c":3,"d":2},"b":1}"#);
    }

    #[test]
    fn utc_format() {
        let s = utc_now();
        assert_eq!(s.len(), "2026-12-09T01:16:53.190159+00:00".len());
        assert!(s.ends_with("+00:00") && s.as_bytes()[10] == b'T');
    }

    /// Real run on a disposable database copy (JITK_RANKED_DB); writes pages to JITK_RANKED_OUT.
    /// Returns early when unset: this is an evidence generator, not a parity claim.
    #[test]
    fn live_ranked_on_copy() {
        let (Ok(path), Ok(out)) = (std::env::var("JITK_RANKED_DB"), std::env::var("JITK_RANKED_OUT")) else { return };
        let db = Db::open(std::path::Path::new(&path), false, true).unwrap();
        let query = std::env::var("JITK_RANKED_QUERY").unwrap_or_else(|_| "temporal computation".into());
        let opts = json!({"limit": 3});
        let first = ranked_page(&db, &query, &opts).map_err(|f| f.message).unwrap();
        let cursor = first["pagination"]["next_cursor"].clone();
        let mut pages = vec![first];
        if let Some(c) = cursor.as_str() {
            pages.push(ranked_page(&db, &query, &json!({"limit": 3, "cursor": c})).map_err(|f| f.message).unwrap());
            // Changing the selection with a live cursor is refused, never a new search.
            let bad = ranked_page(&db, &query, &json!({"limit": 3, "cursor": c, "batch_size": 5}));
            pages.push(json!({"mismatch_refused": bad.err().map(|f| f.code)}));
        }
        pages.push(json!({"expired_cursor": ranked_page(&db, &query, &json!({"limit": 3, "cursor": "nope"})).err().map(|f| f.code)}));
        std::fs::write(out, serde_json::to_string_pretty(&pages).unwrap()).unwrap();
    }
}
