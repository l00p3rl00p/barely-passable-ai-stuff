//! Canonical identity and deterministic access profiles.
//! Bit-exact with the established Python definitions (jitk_ladybug.identity/vector,
//! proximity_candidates.lexical_ngram); verified by tests/parity.rs against the live Python.
use blake2::{digest::{Update, VariableOutput}, Blake2bVar};
use sha2::{Digest, Sha256};
use std::collections::HashMap;

use crate::pyuni;

pub const LEXICAL_SPACE: &str = "ladybug-lexical-sha256-512-v1";
pub const NGRAM_SPACE: &str = "ladybug-lexical-ngram-blake2b-512-v1";
pub const PROFILE_MARKER: &str = "pi2:";

pub fn sha_hex(b: &[u8]) -> String { hex::encode(Sha256::digest(b)) }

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
        let mut h = Blake2bVar::new(8).expect("blake2b");
        h.update(k.as_bytes());
        let mut o = [0u8; 8];
        h.finalize_variable(&mut o).expect("blake2b");
        let weight = match k.as_bytes()[0] { b'w' => 1.0, b'b' => 0.5, _ => 0.25 };
        v[u32::from_le_bytes([o[0], o[1], o[2], o[3]]) as usize % 512] += weight * count[k] * if o[4] & 1 == 1 { 1.0 } else { -1.0 };
    }
    normalize(v)
}
