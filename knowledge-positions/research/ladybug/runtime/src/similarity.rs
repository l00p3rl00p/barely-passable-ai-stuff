//! fuzzy / token_overlap (difflib.SequenceMatcher parity), resonance activation over JUse,
//! and semantic_vector query encoding (model2vec-rs 0.5.1, pinned local artifact).
//! All three read admitted knowledge or the local model only; no original is read.
use lbug::Value;
use serde_json::Value as J;
use sha2::{Digest, Sha256};
use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use crate::db::Db;
use crate::ops::{fault, Fault};
use crate::text::{identity, words};

// ---------------------------------------------------------------- difflib

/// Total matched length of difflib.SequenceMatcher(None, a, b, autojunk=False).
/// Same recursion as get_matching_blocks: the longest match splits the problem into
/// independent left/right halves, so the matched total does not depend on queue order.
fn matched(a: &[char], b: &[char]) -> usize {
    // __chain_b without junk or popular elements: b2j[c] = ascending indices of c in b.
    let mut b2j: HashMap<char, Vec<usize>> = HashMap::new();
    for (j, c) in b.iter().enumerate() { b2j.entry(*c).or_default().push(j) }
    let mut total = 0;
    let mut queue = vec![(0usize, a.len(), 0usize, b.len())];
    while let Some((alo, ahi, blo, bhi)) = queue.pop() {
        let (i, j, k) = longest(a, b, &b2j, alo, ahi, blo, bhi);
        if k > 0 {
            total += k;
            if alo < i && blo < j { queue.push((alo, i, blo, j)) }
            if i + k < ahi && j + k < bhi { queue.push((i + k, ahi, j + k, bhi)) }
        }
    }
    total
}

/// difflib.SequenceMatcher.find_longest_match with no junk: earliest-in-a, then
/// earliest-in-b longest block (ties keep the first found, exactly as Python's `k > bestsize`).
#[allow(clippy::needless_range_loop, clippy::too_many_arguments)] // index-for-index with CPython
fn longest(a: &[char], b: &[char], b2j: &HashMap<char, Vec<usize>>, alo: usize, ahi: usize, blo: usize, bhi: usize) -> (usize, usize, usize) {
    let (mut besti, mut bestj, mut bestsize) = (alo, blo, 0usize);
    let mut j2len: HashMap<usize, usize> = HashMap::new();
    for i in alo..ahi {
        let mut newj2len: HashMap<usize, usize> = HashMap::new();
        if let Some(js) = b2j.get(&a[i]) {
            for &j in js {
                if j < blo { continue }
                if j >= bhi { break }
                let k = j.checked_sub(1).and_then(|p| j2len.get(&p)).copied().unwrap_or(0) + 1;
                newj2len.insert(j, k);
                if k > bestsize { besti = i + 1 - k; bestj = j + 1 - k; bestsize = k }
            }
        }
        j2len = newj2len;
    }
    // Non-junk extension loops (no-ops for a maximal block, kept for exact parity).
    while besti > alo && bestj > blo && a[besti - 1] == b[bestj - 1] { besti -= 1; bestj -= 1; bestsize += 1 }
    while besti + bestsize < ahi && bestj + bestsize < bhi && a[besti + bestsize] == b[bestj + bestsize] { bestsize += 1 }
    (besti, bestj, bestsize)
}

/// difflib.SequenceMatcher(None, a, b, autojunk=False).ratio() over code points.
fn ratio(a: &[char], b: &[char]) -> f64 {
    let length = a.len() + b.len();
    if length == 0 { return 1.0 }
    2.0 * matched(a, b) as f64 / length as f64
}

/// CPython >= 3.12 builtin sum() over floats: Neumaier compensated summation (exact parity).
fn pysum(xs: impl IntoIterator<Item = f64>) -> f64 {
    let (mut f, mut c) = (0.0f64, 0.0f64);
    for x in xs {
        let t = f + x;
        if f.abs() >= x.abs() { c += (f - t) + x } else { c += (x - t) + f }
        f = t;
    }
    if c != 0.0 && c.is_finite() { f += c }
    f
}

/// retrieval.terms: set of `\w+` over casefold.
fn terms(s: &str) -> BTreeSet<String> { words(s).into_iter().collect() }

/// retrieval.similarity. Fuzzy sums per-term maxima in sorted term order; Python sums in
/// hash-randomized set order, so Python's own last bit varies between processes.
pub fn similarity(query: &str, candidate: &str, method: &str) -> f64 {
    let (q, c) = (terms(query), terms(candidate));
    if q.is_empty() || c.is_empty() { return 0.0 }
    if method == "token_overlap" {
        return q.intersection(&c).count() as f64 / q.union(&c).count() as f64;
    }
    let cs: Vec<Vec<char>> = c.iter().map(|x| x.chars().collect()).collect();
    let sum = pysum(q.iter().map(|a| {
        let ac: Vec<char> = a.chars().collect();
        cs.iter().map(|bc| ratio(&ac, bc)).fold(f64::NEG_INFINITY, f64::max)
    }));
    sum / q.len() as f64
}

/// Candidate (id, score) list and limitations for method "fuzzy" | "token_overlap".
/// Port of retrieval.search base(m) for these methods, including its native text coverage check.
pub fn similarity_hits(db: &Db, query: &str, method: &str, options: &J, limit: usize) -> Result<(Vec<(String, f64)>, Vec<String>), Fault> {
    if method != "fuzzy" && method != "token_overlap" { return Err(fault("unsupported_method", format!("not a similarity method: {method}"))) }
    let prefix = options["source_prefix"].as_str().unwrap_or("").to_string();
    let kind = options["kind"].as_str();
    let cap = options["candidate_limit"].as_u64().unwrap_or(5000) as usize;
    let floor = options["threshold"].as_f64().unwrap_or(if method == "fuzzy" { 0.72 } else { 0.1 });
    let native = |e: String| fault("native_error", e);
    let mut limitations: Vec<String> = vec![];
    // Text the columns do not hold is reported by the caller (search::untexted_sources).
    // Every position with text is a candidate; sources and named units come first, so the budget
    // never drops them in favour of unnamed text.
    let mut p = vec![("p", Value::String(prefix)), ("cap", Value::Int64(cap as i64 + 1))];
    let of_kind = match kind { Some(k) => { p.push(("kind", Value::String(k.into()))); " AND n.kind=$kind" } None => "" };
    let rows = db.q(&format!("MATCH (n:JItem),(s:JNative) WHERE s.id=n.nativeId AND n.active=true AND (n.kind='source' OR n.name IS NOT NULL OR n.nameFromSpan=true OR n.lexical IS NOT NULL OR n.startChar IS NOT NULL){of_kind} AND n.sourceKey STARTS WITH $p
        RETURN n.id,n.sourceKey,n.name,n.lexical,n.kind,n.nativeId,n.startChar,n.endChar,n.nameFromSpan=true,
        CASE WHEN n.kind='source' OR n.name IS NOT NULL OR n.nameFromSpan=true THEN 0 ELSE 1 END AS unnamed ORDER BY unnamed,n.sourceKey,n.id LIMIT $cap"), p).map_err(native)?;
    // Recorded spans are cut by code point in Rust (text::cp_slice; Ladybug substring counts
    // grapheme clusters): name falls back to the span when nameFromSpan, lexical when absent.
    let wanted: Vec<String> = rows.iter().take(cap).filter(|r| r[6].is_i64() && (r[3].is_null() || (r[2].is_null() && r[8].as_bool() == Some(true))))
        .filter_map(|r| r[5].as_str().map(str::to_string)).collect();
    let texts = crate::text::native_texts(db, &wanted).map_err(native)?;
    let mut rows = rows;
    for r in rows.iter_mut().take(cap) {
        let span = match (r[5].as_str().and_then(|n| texts.get(n)), r[6].as_i64(), r[7].as_i64()) {
            (Some(t), Some(a), Some(b)) => J::String(crate::text::cp_slice(t, a, b)), _ => J::Null };
        if r[2].is_null() && r[8].as_bool() == Some(true) { r[2] = span.clone() }
        if r[3].is_null() { r[3] = span }
    }
    if rows.len() > cap { limitations.push("similarity candidate budget reached".into()) }
    let mut scored: Vec<(f64, String)> = vec![];
    for r in rows.iter().take(cap) {
        // ' '.join(x for x in (p,name,lex) if x)
        let text = [&r[1], &r[2], &r[3]].iter().filter_map(|x| x.as_str()).filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" ");
        let mut tokens: Vec<String> = terms(&text).into_iter().collect(); // BTreeSet order == Python sorted()
        if tokens.len() > 2000 {
            tokens.truncate(2000);
            let l = "similarity text token budget reached".to_string();
            if !limitations.contains(&l) { limitations.push(l) }
        }
        let score = similarity(query, &tokens.join(" "), method);
        if score >= floor { scored.push((score, r[0].as_str().unwrap_or("").to_string())) }
    }
    scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap().then_with(|| a.1.cmp(&b.1)));
    Ok((scored.into_iter().take(limit).map(|(s, i)| (i, s)).collect(), limitations))
}

// ---------------------------------------------------------------- resonance

/// Days since 1970-01-01 for an ISO date "YYYY-MM-DD" (proleptic Gregorian).
fn days(iso: &str) -> Option<i64> {
    let mut p = iso.splitn(3, '-');
    let (y, m, d): (i64, i64, i64) = (p.next()?.parse().ok()?, p.next()?.parse().ok()?, p.next()?.parse().ok()?);
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) { return None }
    let y2 = if m <= 2 { y - 1 } else { y };
    let era = y2.div_euclid(400);
    let yoe = y2 - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some(era * 146097 + doe - 719468)
}

/// Resonance activation (Kit.activation with verify=False): recorded learned use only.
/// Score = max over matching cues of log(sum n/sqrt(1+elapsed_days)) + log(cosine(cue, query)).
pub fn resonance_hits(db: &Db, query: &str, limit: usize) -> Result<(Vec<(String, f64)>, Vec<String>), Fault> {
    if query.trim().is_empty() { return Err(fault("invalid_input", "invalid activation")) }
    let mut limitations = vec![];
    if limit > 100 { limitations.push("resonance candidate retrieval limited to 100 observations".to_string()) }
    let limit = limit.clamp(1, 100);
    let today = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64 / 86400).unwrap_or(0);
    let native = |e: String| fault("native_error", e);
    let count = |s: &str| { let mut m: HashMap<String, i64> = HashMap::new(); for w in words(s) { *m.entry(w).or_insert(0) += 1 } m };
    let q = count(query);
    let qn: i64 = q.values().map(|n| n * n).sum();
    // Python dict preserves first-seen order of ids and cues; mass sums follow row order.
    let mut order: Vec<String> = vec![];
    let mut scores: HashMap<String, (Vec<String>, HashMap<String, Vec<(i64, i64)>>)> = HashMap::new();
    for r in db.q("MATCH (u:JUse),(i:JItem) WHERE u.item=i.id AND i.active=true RETURN u.item,u.cue,u.day,count(u)", vec![]).map_err(native)? {
        let (id, c, d, n) = (r[0].as_str().unwrap_or("").to_string(), r[1].as_str().unwrap_or("").to_string(), r[2].as_str().unwrap_or(""), r[3].as_i64().unwrap_or(0));
        let elapsed = today - days(d).ok_or_else(|| fault("corrupt_record", "invalid observation day"))?;
        if elapsed < 0 { return Err(fault("corrupt_record", "future observation")) }
        let e = scores.entry(id.clone()).or_insert_with(|| { order.push(id.clone()); (vec![], HashMap::new()) });
        if !e.1.contains_key(&c) { e.0.push(c.clone()) }
        e.1.entry(c).or_default().push((elapsed, n));
    }
    let mut out: Vec<(f64, String)> = vec![];
    for id in &order {
        let (cue_order, cues) = &scores[id];
        let mut best: Option<(f64, &String, i64)> = None;
        for c in cue_order {
            let cv = count(c);
            let dot: i64 = q.iter().map(|(t, n)| n * cv.get(t).copied().unwrap_or(0)).sum();
            if dot == 0 { continue }
            let cn: i64 = cv.values().map(|n| n * n).sum();
            let sim = dot as f64 / ((qn * cn) as f64).sqrt();
            let obs = &cues[c];
            let mass = pysum(obs.iter().map(|(d, n)| *n as f64 / ((1 + d) as f64).sqrt()));
            let cand = (mass.ln() + sim.ln(), c, obs.iter().map(|(_, n)| n).sum::<i64>());
            // Python max() over tuples (score, cue, count).
            let better = match &best { None => true, Some(b) => cand.0 > b.0 || (cand.0 == b.0 && (cand.1 > b.1 || (cand.1 == b.1 && cand.2 > b.2))) };
            if better { best = Some(cand) }
        }
        if let Some((score, _, _)) = best {
            // source_position: recorded position with identity check, never get().
            let pos = db.q("MATCH (n:JItem {id:$id}) WHERE n.touch IS NOT NULL RETURN n.sourceKey,n.version,n.kind,n.unitKey", vec![("id", Value::String(id.clone()))]).map_err(native)?;
            if let Some(p) = pos.first() {
                let s = |i: usize| p[i].as_str().unwrap_or("").to_string();
                if identity(&db.authority, &s(0), &s(1), &s(2), &s(3)) != *id { return Err(fault("corrupt_record", "identity mismatch")) }
                out.push((score, id.clone()));
            }
        }
    }
    out.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap().then_with(|| a.1.cmp(&b.1)));
    out.truncate(limit);
    if out.is_empty() { limitations.push("No matching learned-use observations; resonance cannot corroborate".into()) }
    Ok((out.into_iter().map(|(s, i)| (i, s)).collect(), limitations))
}

// ---------------------------------------------------------------- semantic

/// Stored semanticSpace values name the Python library release that produced them;
/// model2vec-rs 0.5.1 is that release's own encoder (float32-identical), so the space is unchanged.
const LIBRARY_VERSION: &str = "0.11.0";

struct Semantic { space: String, model: model2vec_rs::model::StaticModel }

/// proximity_candidates.StaticSemantic digest: sorted recursive regular files (no dot parts),
/// each as 8-byte big-endian path length + relative POSIX path + sha256(file bytes).
fn artifact_digest(root: &Path) -> std::io::Result<String> {
    fn walk(dir: &Path, rel: &mut Vec<String>, out: &mut Vec<Vec<String>>) -> std::io::Result<()> {
        for e in std::fs::read_dir(dir)? {
            let e = e?;
            rel.push(e.file_name().to_string_lossy().into_owned());
            let ft = e.file_type()?;
            if ft.is_dir() { walk(&e.path(), rel, out)? } else if std::fs::metadata(e.path()).map(|m| m.is_file()).unwrap_or(false) { out.push(rel.clone()) }
            rel.pop();
        }
        Ok(())
    }
    let mut files = vec![];
    walk(root, &mut vec![], &mut files)?;
    files.sort(); // PurePath ordering compares path parts
    let mut h = Sha256::new();
    for parts in files.iter().filter(|p| !p.iter().any(|x| x.starts_with('.'))) {
        let rel = parts.join("/");
        h.update((rel.len() as u64).to_be_bytes());
        h.update(rel.as_bytes());
        h.update(Sha256::digest(std::fs::read(root.join(&rel))?));
    }
    Ok(hex::encode(h.finalize()))
}

fn load() -> Result<Semantic, String> {
    // Same configuration contract as Python configured_model(): both values explicit, no default
    // location and no fallback; absent means the method is unavailable.
    let (Ok(path), Ok(expected)) = (std::env::var("JITK_LADYBUG_MODEL_PATH"), std::env::var("JITK_LADYBUG_MODEL_DIGEST")) else {
        return Err("semantic model not configured (JITK_LADYBUG_MODEL_PATH and JITK_LADYBUG_MODEL_DIGEST)".into())
    };
    let path = PathBuf::from(path);
    let path = path.canonicalize().map_err(|e| format!("model artifact unavailable: {e}"))?;
    if !path.is_dir() { return Err("expected a local model directory".into()) }
    let digest = artifact_digest(&path).map_err(|e| e.to_string())?;
    if digest != expected { return Err("model artifact digest mismatch".into()) }
    let read = |f: &str| std::fs::read(path.join(f)).map_err(|e| format!("{f}: {e}"));
    // Local bytes only; the crate is built without its hub downloader.
    let model = model2vec_rs::model::StaticModel::from_bytes(read("tokenizer.json")?, read("model.safetensors")?, read("config.json")?, Some(false)).map_err(|e| e.to_string())?;
    let me = Semantic { space: format!("ladybug-model2vec-{LIBRARY_VERSION}-{digest}"), model };
    // Same dimensional validation probe as proximity_candidates._model.
    let probe = me.model.encode_with_args(&["semantic model dimensional validation".to_string()], None, 1, Some(false));
    if probe.first().map(|v| v.len()) != Some(256) { return Err("unsupported Model2Vec dimensions".into()) }
    Ok(me)
}

fn model() -> Result<&'static Semantic, Fault> {
    static M: OnceLock<Result<Semantic, String>> = OnceLock::new();
    M.get_or_init(load).as_ref().map_err(|e| Fault { code: "encoder_unavailable", message: format!("semantic_vector encoder unavailable: {e}"), outcome: "unsupported" })
}

/// The loaded model's vector space, or None without a model (loading validates it once).
pub fn semantic_space() -> Option<&'static str> { model().ok().map(|m| m.space.as_str()) }

/// Query embedding for semantic_vector: Some((space, l2-normalized vector)) or None if the
/// encoder yields a zero vector (no known tokens). Normalized in f64 then stored as f32,
/// as proximity_candidates._normalize does before float32 storage.
pub fn semantic_query(query: &str) -> Result<Option<(String, Vec<f32>)>, Fault> {
    let m = model()?;
    let raw = m.model.encode_with_args(&[query.to_string()], None, 1, Some(false)).into_iter().next().unwrap_or_default();
    if raw.len() != 256 { return Err(fault("encoder_unavailable", "unsupported Model2Vec dimensions")) }
    let norm = raw.iter().map(|v| (*v as f64) * (*v as f64)).sum::<f64>().sqrt();
    if norm == 0.0 { return Ok(None) }
    let v: Vec<f64> = raw.iter().map(|x| *x as f64 / norm).collect();
    if !v.iter().all(|x| x.is_finite()) { return Err(fault("encoder_unavailable", "nonfinite embedding")) }
    Ok(Some((m.space.clone(), v.into_iter().map(|x| x as f32).collect())))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Fixtures generated by the installed Python runtime (difflib / StaticSemantic);
    /// ratio/similarity expectations are exact IEEE-754 bit patterns (u64).
    /// Path: JITK_SIMILARITY_FIXTURE, else tests/fixtures/similarity-python.json.
    fn fixture() -> J {
        let p = std::env::var("JITK_SIMILARITY_FIXTURE").unwrap_or_else(|_| concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/similarity-python.json").into());
        serde_json::from_str(&std::fs::read_to_string(&p).expect("similarity fixture")).unwrap()
    }

    #[test]
    fn ratio_matches_python_difflib_exactly() {
        let f = fixture();
        let mut n = 0;
        for c in f["ratio"].as_array().unwrap() {
            let (a, b, want) = (c[0].as_str().unwrap(), c[1].as_str().unwrap(), c[2].as_u64().unwrap());
            assert_eq!(ratio(&a.chars().collect::<Vec<_>>(), &b.chars().collect::<Vec<_>>()).to_bits(), want, "ratio({a:?},{b:?})");
            n += 1;
        }
        assert!(n > 100);
    }

    #[test]
    fn similarity_matches_python_exactly() {
        let f = fixture();
        for c in f["similarity"].as_array().unwrap() {
            let (q, cand, m, want) = (c[0].as_str().unwrap(), c[1].as_str().unwrap(), c[2].as_str().unwrap(), c[3].as_u64().unwrap());
            assert_eq!(similarity(q, cand, m).to_bits(), want, "{m}({q:?},{cand:?})");
        }
    }

    #[test]
    fn semantic_query_matches_python_float32() {
        let f = fixture();
        let Some(cases) = f["semantic"].as_array() else { return };
        // No silent skip: parity is unproven without the pinned artifact.
        if let Err(e) = model() { panic!("set JITK_LADYBUG_MODEL_PATH and JITK_LADYBUG_MODEL_DIGEST to run semantic parity: {}", e.message) }
        for c in cases {
            let (q, space) = (c["query"].as_str().unwrap(), c["space"].as_str().unwrap());
            let got = semantic_query(q).unwrap();
            match (got, c["vector"].as_array()) {
                (None, None) => {}
                (Some((s, v)), Some(want)) => {
                    assert_eq!(s, space);
                    let want: Vec<f32> = want.iter().map(|x| x.as_f64().unwrap() as f32).collect();
                    assert_eq!(v, want, "semantic {q:?}");
                }
                (g, w) => panic!("presence mismatch for {q:?}: rust {} python {}", g.is_some(), w.is_some()),
            }
        }
    }
    /// Real-DB parity dump (disposable copy only): JITK_SIMILARITY_DB=copy JITK_SIMILARITY_OUT=out.json.
    /// Compared against the Python runtime by the scratch harness; skipped when unset.
    #[test]
    fn db_dump_for_python_parity() {
        let (Ok(path), Ok(out)) = (std::env::var("JITK_SIMILARITY_DB"), std::env::var("JITK_SIMILARITY_OUT")) else { return };
        let db = Db::open(Path::new(&path), false, true).unwrap();
        let mut res = serde_json::Map::new();
        for (q, m, opts, limit) in [
            ("ladybug retrieval", "fuzzy", serde_json::json!({}), 50usize),
            ("knolwedge positon", "fuzzy", serde_json::json!({"threshold": 0.6}), 50),
            ("agent gateway", "token_overlap", serde_json::json!({}), 50),
            ("SDF conformance", "token_overlap", serde_json::json!({"threshold": 0.05, "kind": "source"}), 20),
            ("chaos monkey", "fuzzy", serde_json::json!({"candidate_limit": 300}), 50),
            ("fetch full content path", "fuzzy", serde_json::json!({"threshold": 0.3}), 200),
            ("subprocess factorial repeat", "fuzzy", serde_json::json!({"threshold": 0.2, "candidate_limit": 120}), 200),
            ("reverse cwd content", "token_overlap", serde_json::json!({"threshold": 0.0}), 200),
            ("def keyword argument", "token_overlap", serde_json::json!({"threshold": 0.01, "kind": "keyword_argument"}), 30),
        ] {
            let (hits, lim) = similarity_hits(&db, q, m, &opts, limit).map_err(|f| f.message).unwrap();
            res.insert(format!("{m}|{q}|{opts}|{limit}"), serde_json::json!({"hits": hits.iter().map(|(i, s)| serde_json::json!([i, s.to_bits()])).collect::<Vec<_>>(), "limitations": lim}));
        }
        for (q, limit) in [("ladybug", 20usize), ("agent gateway search", 100), ("zzz no match", 5)] {
            let (hits, lim) = resonance_hits(&db, q, limit).map_err(|f| f.message).unwrap();
            res.insert(format!("resonance|{q}|{limit}"), serde_json::json!({"hits": hits.iter().map(|(i, s)| serde_json::json!([i, s.to_bits()])).collect::<Vec<_>>(), "limitations": lim}));
        }
        std::fs::write(out, serde_json::to_string(&res).unwrap()).unwrap();
    }
}
