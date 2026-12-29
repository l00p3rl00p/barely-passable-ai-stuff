//! Touch 1 (core/lifecycle.md, "Native deterministic enrichment"): records in, changed values out. There is one
//! Touch 1: it knows no store, query language or table. A record is a JSON object with the shared emit's field
//! names (record.rs). Values are computed by the emit's own functions, from the recorded text or the original's
//! exact span, the original's bytes checked against the recorded version.
//!
//! Nothing is skipped for its touch number. A value is computed again when it is blank, when the record holds
//! no result of the current rule and version, or when a verified original is at hand. Only values Touch 1 itself
//! derives are replaced; what the source supplied and accepted discoveries stay. A record that would not change
//! is not reported, so a repeat changes nothing.
use std::collections::{BTreeMap, HashMap};

use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};

use crate::{record::terms, vector_input};

pub const RULE: &str = "touch1-access-v1";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
const VECTOR: &str = "vector_model2vec_256";
/// Where a parser's recorded value holds its text.
const TEXT: [&str; 3] = ["/text", "/Text", "/Code"];

/// The values to store on one record (empty: nothing to write), and why something stays blank.
pub struct Delta { pub set: Map<String, Value>, pub blank: Vec<&'static str>, pub replaced: Vec<&'static str> }

/// What one run looked at and did.
#[derive(Default)]
pub struct Counts { pub looked_at: u64, pub changed: u64, pub set: BTreeMap<String, u64>, pub replaced: BTreeMap<&'static str, u64>, pub still_blank: BTreeMap<&'static str, u64> }

/// Touch 1 on `records`. `originals`: source version (bare digest) to bytes. `out` gets `{"id", "set"}` for each
/// record that changes; how that reaches a store is not Touch 1's business.
pub fn run(records: impl Iterator<Item = anyhow::Result<Value>>, originals: &HashMap<String, Vec<u8>>, space: &str,
           embed: &mut dyn FnMut(&str) -> anyhow::Result<Option<Vec<f32>>>, out: &mut dyn FnMut(Value) -> anyhow::Result<()>) -> anyhow::Result<Counts> {
    let mut counts = Counts::default();
    for record in records {
        let record = record?;
        let id = record["id"].as_str().ok_or_else(|| anyhow::anyhow!("a record without an id"))?;
        let version = record["source_version_sha256"].as_str().unwrap_or("").trim_start_matches("sha256:");
        let d = delta(&record, originals.get(version).map(Vec::as_slice), space, embed)?;
        counts.looked_at += 1;
        for why in d.blank { *counts.still_blank.entry(why).or_insert(0) += 1 }
        for name in d.replaced { *counts.replaced.entry(name).or_insert(0) += 1 }
        if d.set.is_empty() { continue }
        counts.changed += 1;
        for name in d.set.keys() { *counts.set.entry(name.clone()).or_insert(0) += 1 }
        out(json!({"id": id, "set": d.set}))?;
    }
    Ok(counts)
}

/// Sets `name` to `value` if the record holds something else; a different value already there counts as replaced.
fn put(set: &mut Map<String, Value>, replaced: &mut Vec<&'static str>, record: &Value, name: &'static str, value: Value) {
    if record[name] == value { return }
    if !record[name].is_null() { replaced.push(name) }
    set.insert(name.to_string(), value);
}

/// Touch 1 on one record. `original`: the bytes of its recorded version, if at hand.
pub fn delta(record: &Value, original: Option<&[u8]>, space: &str,
             embed: &mut dyn FnMut(&str) -> anyhow::Result<Option<Vec<f32>>>) -> anyhow::Result<Delta> {
    let (mut set, mut blank, mut replaced) = (Map::new(), vec![], vec![]);
    if record["kind"] == "knowledge_note" { return Ok(Delta { set, blank: vec!["accepted discovery: left as it is"], replaced }) }
    let stored: Value = serde_json::from_str(record["x_ukc_record_json"].as_str().unwrap_or("{}"))?;
    let mut common = stored.clone();
    let assessment = &stored["lifecycle"]["deterministic_assessment"];
    let current = assessment["rule"] == RULE && assessment["version"] == VERSION;
    // A whole-source record has its name only, as the emit writes it.
    let whole = record["kind"] == "source";
    let parsed: Value = record["values_json"].as_str().and_then(|t| serde_json::from_str(t).ok()).unwrap_or(Value::Null);
    let recorded = TEXT.iter().find_map(|p| parsed.pointer(p).and_then(Value::as_str)).filter(|_| !whole);
    let bytes = original.zip(record["start_byte"].as_u64().zip(record["end_byte"].as_u64())).and_then(|(raw, (a, b))| raw.get(a as usize..b as usize));
    let span = bytes.and_then(|b| std::str::from_utf8(b).ok()).filter(|_| !whole);
    let name = record["heading"].as_str();
    // Under the current rule and without the original, what is there may come from it: only blanks are filled.
    let renew = bytes.is_some() || !current;
    if !whole && recorded.or(span).is_none() { blank.push("no text: none is recorded and no original with the recorded bytes was given") }

    match recorded.or(span).or(name).and_then(terms) {
        // A heading alone never replaces words that came from the text.
        Some(t) if record["terms"].is_null() || (renew && recorded.or(span).is_some()) => {
            if record["terms"] != json!(t) && !common["deterministic_lexical"].is_null() { common["deterministic_lexical"] = json!({"profile": RULE, "terms": t}) }
            put(&mut set, &mut replaced, record, "terms", json!(t));
        }
        None if record["terms"].is_null() => blank.push("no words"),
        _ => {}
    }

    match vector_input(record["kind"].as_str().unwrap_or(""), name, recorded, span).filter(|_| !whole) {
        Some(input) => {
            let digest = hex::encode(Sha256::digest(&input));
            let known = record["vector_model2vec_256_status"] == "known";
            // Older records hold a list of spaces, the emit's an object with `profiles`.
            let proximity = &common["proximity"];
            let profiles = proximity.as_array().or_else(|| proximity["profiles"].as_array());
            let same = profiles.into_iter().flatten().any(|p| p["field"] == VECTOR && p["space"] == space && p["input_sha256"] == digest.as_str());
            if !known || (renew && !same) {
                match embed(&input)? {
                    Some(v) => {
                        // The shortest decimal of each 32-bit number: the same stored value in half the bytes.
                        let v: Vec<f64> = v.iter().map(|x| x.to_string().parse()).collect::<Result<_, _>>()?;
                        put(&mut set, &mut replaced, record, VECTOR, json!(v));
                        put(&mut set, &mut replaced, record, "vector_model2vec_256_status", json!("known"));
                        let profile = json!({"space": space, "status": "recorded", "field": VECTOR, "input_sha256": digest});
                        let proximity = &mut common["proximity"];
                        if !proximity.is_array() {
                            proximity["status"] = json!("recorded");
                            if proximity["profiles"].is_null() { proximity["profiles"] = json!([]) }
                        }
                        let at = if proximity.is_array() { proximity } else { &mut proximity["profiles"] };
                        if let Some(list) = at.as_array_mut() {
                            list.retain(|p| p["field"] != VECTOR);
                            list.push(profile);
                        }
                    }
                    None => blank.push("no vector: the encoder knows none of the words"),
                }
            }
        }
        None if record[VECTOR].is_null() && record["vector_model2vec_256_status"] != "known" && !whole => blank.push("no vector: no words, or over the emit's size limit"),
        None => {}
    }

    if let Some(b) = bytes {
        let hash = hex::encode(Sha256::digest(b));
        common["evidence"]["span_sha256"] = json!(hash);
        put(&mut set, &mut replaced, record, "span_sha256", json!(hash));
    }

    // Touch 0 is spent only on a useful change; replacing a derived value spends none.
    if !set.is_empty() || common != stored || !current {
        let result = if set.is_empty() { "no-op" } else { "applied" };
        common["lifecycle"]["deterministic_assessment"] = json!({"rule": RULE, "version": VERSION, "result": result});
        if record["enrichment_touches"] == 0 && !set.is_empty() {
            common["lifecycle"]["touch"] = json!(1);
            if !common["lifecycle"]["enrichment_touches"].is_null() { common["lifecycle"]["enrichment_touches"] = json!(1) }
            set.insert("enrichment_touches".into(), json!(1));
        }
        set.insert("x_ukc_record_json".into(), json!(common.to_string()));
    }
    Ok(Delta { set, blank, replaced })
}
