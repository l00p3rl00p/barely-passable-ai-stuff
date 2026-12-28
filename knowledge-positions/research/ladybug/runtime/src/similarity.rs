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

// Normalized Indel: Unicode scalar iterators, no byte-level matching or implicit cutoff.
// RapidFuzz owns the matching algorithm; the caller retains the existing token policy.
fn ratio(a: &[char], b: &[char]) -> f64 {
    rapidfuzz::distance::indel::normalized_similarity(a.iter().copied(), b.iter().copied())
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
        return jitk_universal_extractor::resonance_capabilities::jaccard(&q,&c);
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

pub fn resonance_hits(db: &Db, query: &str, limit: usize) -> Result<(Vec<(String, f64)>, Vec<String>), Fault> {
    let (_,data)=crate::resonance::capability(db,"resonance_lucid_core",&serde_json::json!({"capability":"jitk.resonance.lucid_core","question":query,"limit":limit}))?;
    let hits=data["results"].as_array().into_iter().flatten().filter_map(|r|Some((r["id"].as_str()?.into(),r["score"].as_f64()?))).collect();
    let limitations=data["coverage"]["limitations"].as_array().into_iter().flatten().filter_map(J::as_str).map(str::to_owned).collect();
    Ok((hits,limitations))
}

// ---------------------------------------------------------------- semantic

pub use jitk_universal_extractor::semantic::semantic_space;
pub fn semantic_query(query: &str) -> Result<Option<(String, Vec<f32>)>, Fault> {
    jitk_universal_extractor::semantic::semantic_query(query).map_err(|e| fault("encoder_unavailable", &e))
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
        assert!(semantic_space().is_some(), "set JITK_LADYBUG_MODEL_PATH and JITK_LADYBUG_MODEL_DIGEST to run semantic parity");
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
