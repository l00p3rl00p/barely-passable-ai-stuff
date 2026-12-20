//! Canonical identity and deterministic access profiles.
//! Bit-exact with the established Python definitions (jitk_ladybug.identity/vector,
//! proximity_candidates.lexical_ngram); verified by tests/parity.rs against the live Python.
// BLAKE2b with an 8-byte digest length parameter (blake2 0.11: fixed-size type, same digest as the
// former Blake2bVar::new(8); pinned by the ngram_hash_is_blake2b_8 test).
use blake2::{digest::consts::U8, Blake2b};
use sha2::{Digest, Sha256};
use std::collections::HashMap;

use crate::pyuni;

pub const LEXICAL_SPACE: &str = "ladybug-lexical-sha256-512-v1";
pub const NGRAM_SPACE: &str = "ladybug-lexical-ngram-blake2b-512-v1";
pub const PROFILE_MARKER: &str = "pi2:";

pub fn sha_hex(b: &[u8]) -> String { hex::encode(Sha256::digest(b)) }

/// Slice recorded text by Unicode code points. Admission records startChar/endChar as code-point
/// offsets; Ladybug's `substring`/`size` count grapheme clusters (proven: "e\u{301}" is one), so
/// spans over JNative.sourceText are cut here, never in Cypher.
pub fn cp_slice(t: &str, a: i64, b: i64) -> String {
    let (a, b) = (a.max(0) as usize, b.max(0) as usize);
    t.chars().skip(a).take(b.saturating_sub(a)).collect()
}

/// Recorded native text for each distinct JNative id, in one query (absent text omitted).
pub fn native_texts(db: &crate::db::Db, ids: &[String]) -> Result<HashMap<String, String>, String> {
    let mut u: Vec<String> = ids.to_vec(); u.sort(); u.dedup();
    if u.is_empty() { return Ok(HashMap::new()) }
    let list = lbug::Value::List(lbug::LogicalType::String, u.into_iter().map(lbug::Value::String).collect());
    let rows = db.q("MATCH (s:JNative) WHERE list_contains($ids, s.id) AND s.sourceText IS NOT NULL RETURN s.id, s.sourceText", vec![("ids", list)])?;
    Ok(rows.into_iter().filter_map(|r| Some((r[0].as_str()?.to_string(), r[1].as_str()?.to_string()))).collect())
}

/// Span candidates (id, nativeId, startChar, endChar, extra...) whose code-point span satisfies
/// `keep`. The Cypher side only narrows to a superset; this is the exact check.
pub fn span_filter(db: &crate::db::Db, rows: Vec<Vec<serde_json::Value>>, keep: &dyn Fn(&str) -> bool) -> Result<Vec<Vec<serde_json::Value>>, String> {
    let natives: Vec<String> = rows.iter().filter_map(|r| r[1].as_str().map(str::to_string)).collect();
    let texts = native_texts(db, &natives)?;
    Ok(rows.into_iter().filter(|r| {
        let (Some(t), Some(a), Some(b)) = (r[1].as_str().and_then(|n| texts.get(n)), r[2].as_i64(), r[3].as_i64()) else { return false };
        keep(&cp_slice(t, a, b))
    }).collect())
}

/// `ukc:v1:` + sha256 of the compact JSON array ["ukc/1",authority,key,version,kind,unit].
pub fn identity(authority: &str, key: &str, version: &str, kind: &str, unit: &str) -> String {
    let raw = serde_json::to_string(&serde_json::json!(["ukc/1", authority, key, version, kind, unit])).expect("json");
    format!("ukc:v1:{}", sha_hex(raw.as_bytes()))
}

/// Python `str.casefold()` using a table generated from the pinned runtime's Unicode data.
pub fn casefold(t: &str) -> String {
    let mut o = String::with_capacity(t.len());
    for c in t.chars() {
        match pyuni::FOLD.binary_search_by_key(&(c as u32), |&(k, _)| k) {
            Ok(i) => o.push_str(pyuni::FOLD[i].1),
            Err(_) => o.push(c),
        }
    }
    o
}

/// Python `re` `\w` (isalnum or '_').
pub fn is_word(c: char) -> bool {
    let c = c as u32;
    pyuni::WORD
        .binary_search_by(|&(a, b)| if b < c { std::cmp::Ordering::Less } else if a > c { std::cmp::Ordering::Greater } else { std::cmp::Ordering::Equal })
        .is_ok()
}

/// `re.findall(r'\w+', text.casefold())`
pub fn words(t: &str) -> Vec<String> {
    let mut out = vec![];
    let mut cur = String::new();
    for c in casefold(t).chars() {
        if is_word(c) { cur.push(c) } else if !cur.is_empty() { out.push(std::mem::take(&mut cur)) }
    }
    if !cur.is_empty() { out.push(cur) }
    out
}

fn normalize(v: Vec<f64>) -> Option<Vec<f64>> {
    let n = v.iter().map(|x| x * x).sum::<f64>().sqrt();
    if n == 0.0 { None } else { Some(v.into_iter().map(|x| x / n).collect()) }
}

/// Legacy lexical-hash profile (`vec`, FLOAT[512]).
pub fn lexical_vector(t: &str) -> Option<Vec<f64>> {
    let mut v = vec![0.0; 512];
    for w in words(t) {
        let h = Sha256::digest(w.as_bytes());
        v[u32::from_be_bytes([h[0], h[1], h[2], h[3]]) as usize % 512] += if h[4] & 1 == 1 { 1.0 } else { -1.0 };
    }
    normalize(v)
}

/// Signed word/bigram/boundary-trigram n-gram profile (`ngramVec`, FLOAT[512]).
/// Feature order follows Python Counter insertion order so float sums match exactly.
pub fn ngram_vector(t: &str) -> Option<Vec<f64>> {
    let ws = words(t);
    let mut order: Vec<String> = vec![];
    let mut count: HashMap<String, f64> = HashMap::new();
    let mut add = |k: String| {
        if !count.contains_key(&k) { order.push(k.clone()) }
        *count.entry(k).or_insert(0.0) += 1.0;
    };
    for w in &ws { add(format!("w:{w}")) }
    for p in ws.windows(2) { add(format!("b:{} {}", p[0], p[1])) }
    for w in &ws {
        let tk: Vec<char> = format!("^{w}$").chars().collect();
        for i in 0..tk.len().saturating_sub(2) { add(format!("c:{}", tk[i..i + 3].iter().collect::<String>())) }
    }
    let mut v = vec![0.0; 512];
    for k in &order {
        let o = Blake2b::<U8>::digest(k.as_bytes());
        let weight = match k.as_bytes()[0] { b'w' => 1.0, b'b' => 0.5, _ => 0.25 };
        v[u32::from_le_bytes([o[0], o[1], o[2], o[3]]) as usize % 512] += weight * count[k] * if o[4] & 1 == 1 { 1.0 } else { -1.0 };
    }
    normalize(v)
}

/// remote_sources.locator: the recorded source key of an HTTPS locator,
/// `remote/<sha256(url)>/<sanitized last path segment>` (shared by scan and enrich selection).
pub fn remote_key(url: &str) -> Option<String> {
    let rest = url.strip_prefix("https://").or_else(|| url.strip_prefix("dropbox://")).or_else(|| url.strip_prefix("gdrive://"))?;
    if url.contains(['?', '#', '\\']) || rest.is_empty() { return None }
    let path = rest.split_once('/').map(|x| x.1).unwrap_or("");
    let mut name: String = path.rsplit('/').next().unwrap_or("").chars().map(|c| if c.is_ascii_alphanumeric() || "._-".contains(c) { c } else { '_' }).collect();
    if name.is_empty() || name == "." || name == ".." { name = "index.html".into() }
    Some(format!("remote/{}/{}", sha_hex(url.as_bytes()), name))
}

#[cfg(test)]
mod ngram_hash_tests {
    use super::*;
    /// The n-gram vector space is keyed by BLAKE2b with an 8-byte digest length. The reference
    /// value is Python's hashlib.blake2b(b"w:hello", digest_size=8), the same parameter set the
    /// stored vectors were built with; a crate upgrade that changed it would silently re-key them.
    #[test]
    fn ngram_hash_is_blake2b_8() {
        assert_eq!(hex::encode(Blake2b::<U8>::digest(b"w:hello")), "89baa78f012f696e");
    }
}
