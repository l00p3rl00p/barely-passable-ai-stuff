//! Touch 1 (core/lifecycle.md, "Native deterministic enrichment") on one stored position: its blanks, computed
//! from the recorded text or the verified original span by the emit's own functions. Only blanks are filled.
//! The stored position is a JSON object with neutral names; the storage list says which column is which.
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};

use crate::{record::terms, vector_input};

const RULE: &str = "touch1-access-v1";
/// One position's words that no request could carry are left blank, and counted.
const TERMS_BYTES: usize = 40_000;

/// What to write (empty: nothing, so that a repeat writes nothing), and why something stays blank.
pub struct Delta { pub fields: Map<String, Value>, pub blank: Vec<&'static str> }

pub fn delta(row: &Value, pointers: &[String], original: Option<&[u8]>, space: &str,
             embed: &mut dyn FnMut(&str) -> anyhow::Result<Option<Vec<f32>>>) -> anyhow::Result<Delta> {
    let text = |name: &str| row[name].as_str();
    let parsed = text("text").and_then(|t| serde_json::from_str::<Value>(t).ok()).unwrap_or(Value::Null);
    let recorded = pointers.iter().find_map(|p| parsed.pointer(p).and_then(Value::as_str));
    let bytes = original.zip(row["start"].as_u64().zip(row["end"].as_u64())).and_then(|(raw, (a, b))| raw.get(a as usize..b as usize));
    let span = bytes.and_then(|b| std::str::from_utf8(b).ok());
    let (kind, name) = (text("kind").unwrap_or(""), text("heading"));
    let mut record: Value = serde_json::from_str(text("record").unwrap_or("{}"))?;
    let (mut fields, mut blank) = (Map::new(), vec![]);
    if recorded.or(span).is_none() { blank.push("no text: the row records none and no original with the recorded bytes was given") }
    if row["terms"].is_null() {
        match recorded.or(span).or(name).and_then(terms) {
            Some(t) if t.len() <= TERMS_BYTES => { fields.insert("terms".into(), json!(t)); }
            Some(_) => blank.push("search terms too large for one request"),
            None => blank.push("no words"),
        }
    }
    if row["vector"].is_null() {
        match vector_input(kind, name, recorded, span) {
            Some(input) => match embed(&input)? {
                Some(v) => {
                    // The shortest decimal of each 32-bit number: the same stored value in half the bytes.
                    let v: Vec<f64> = v.iter().map(|x| x.to_string().parse()).collect::<Result<_, _>>()?;
                    fields.insert("vector_model2vec_256".into(), json!(v));
                    fields.insert("vector_model2vec_256_status".into(), json!("known"));
                    let profile = json!({"space": space, "status": "recorded", "field": "vector_model2vec_256",
                        "input_sha256": hex::encode(Sha256::digest(input))});
                    // Older records hold a list of spaces, this writer's an object with `profiles`.
                    let proximity = &mut record["proximity"];
                    if let Some(list) = proximity.as_array_mut() { list.push(profile) }
                    else {
                        proximity["status"] = json!("recorded");
                        match proximity["profiles"].as_array_mut() { Some(list) => list.push(profile), None => proximity["profiles"] = json!([profile]) }
                    }
                }
                None => blank.push("no vector: the encoder knows none of the words"),
            },
            None => blank.push("no vector: no words, or over the emit's size limit"),
        }
    }
    if let (true, Some(b)) = (row["span"].is_null(), bytes) {
        let hash = hex::encode(Sha256::digest(b));
        record["evidence"]["span_sha256"] = json!(hash);
        fields.insert("span_sha256".into(), json!(hash));
    }
    // Touch 0 is spent only on a useful change; an assessment that found none is recorded once.
    let first = row["touch"].as_u64() == Some(0);
    let assessed = !record["lifecycle"]["deterministic_assessment"].is_null();
    if !fields.is_empty() || (first && !assessed) {
        let result = if fields.is_empty() { "no-op" } else { "applied" };
        record["lifecycle"]["deterministic_assessment"] = json!({"rule": RULE, "version": env!("CARGO_PKG_VERSION"), "result": result});
        if first && !fields.is_empty() {
            record["lifecycle"]["touch"] = json!(1);
            if !record["lifecycle"]["enrichment_touches"].is_null() { record["lifecycle"]["enrichment_touches"] = json!(1) }
            fields.insert("enrichment_touches".into(), json!(1));
        }
        fields.insert("x_ukc_record_json".into(), json!(record.to_string()));
    }
    Ok(Delta { fields, blank })
}
