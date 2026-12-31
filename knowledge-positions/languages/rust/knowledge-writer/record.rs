//! The one record of an emitted `Source`: every value it holds, under the universal schema's names, built
//! once and handed to every storage alike. A storage only writes these names its own way; one that has no
//! place for a name must refuse the write and say which.
use std::collections::BTreeSet;

use anyhow::{ensure, Context, Result};
use arrow_array::{cast::AsArray, temporal_conversions::timestamp_ms_to_datetime, types::Int64Type, Array};
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};

use crate::Source;

pub struct Position { pub id: String, pub is_source: bool, pub fields: Map<String, Value> }
/// One observed containment edge.
pub struct Edge { pub from: String, pub to: String, pub data: Value }
pub struct Record { pub positions: Vec<Position>, pub edges: Vec<Edge> }

/// The words of one position's own text, for full-text search: lower case, each once.
fn terms(text: &str) -> Option<String> {
    let words: BTreeSet<String> = text.split(|c: char| !c.is_alphanumeric() && c != '_').filter(|w| !w.is_empty()).map(str::to_lowercase).collect();
    (!words.is_empty()).then(|| words.into_iter().collect::<Vec<_>>().join(" "))
}

/// The source's own text, when the writer kept it (observation ordinal -1).
pub fn source_text(s: &Source) -> Option<&str> {
    let ordinals = s.observation.column_by_name("ordinal")?.as_primitive::<Int64Type>();
    let at = ordinals.values().iter().position(|n| *n == -1)?;
    std::str::from_utf8(s.observation.column_by_name("payload")?.as_binary::<i64>().value(at)).ok()
}

pub fn record(s: &Source) -> Result<Record> {
    // No `..`: a value added to `Source` does not compile until the record says where it goes.
    let Source { authority, key, source_id: native_reference, version, parser, extractor: _, completion: _, diagnostic: _,
        observed_unix_ns, observation: _, position, vectors, vector_space, linked } = s;
    // `extractor`, `completion`, `diagnostic` and `observation` describe the source, not a position: each
    // storage keeps them whole with the source position.
    ensure!(position.num_columns() == 10, "{key}: the record does not know all {} position columns", position.num_columns());
    let column = |name: &str| position.column_by_name(name).with_context(|| format!("column {name}"));
    let (ids, parents, kinds, units) = (column("id")?.as_string::<i32>(), column("parent_id")?.as_string::<i32>(), column("kind")?.as_string::<i32>(), column("unit")?.as_string::<i32>());
    let (starts, ends) = (column("start_byte")?.as_primitive::<Int64Type>(), column("end_byte")?.as_primitive::<Int64Type>());
    let (ordinals, names, lexical) = (column("ordinal")?.as_primitive::<Int64Type>(), column("name")?.as_string::<i64>(), column("lexical")?.as_string::<i64>());
    let observed = timestamp_ms_to_datetime(observed_unix_ns / 1_000_000).context("observed time")?.format("%Y-%m-%dT%H:%M:%S%.3fZ").to_string();
    let digest = version.strip_prefix("sha256:").context("version")?;
    let original = source_text(s);

    let space = vector_space.as_deref();
    let mut vector = vec![None; position.num_rows()];
    if !vectors.is_empty() {
        let space = space.with_context(|| format!("{key}: {} vectors were emitted and their space is not named (JITK_VECTOR_SPACE); nothing written", vectors.len()))?;
        ensure!(space.contains("model2vec"), "{key}: no place for vectors of space {space}; the schema holds potion-base-8M Model2Vec vectors");
        for (row, v) in vectors {
            ensure!(v.len() == 256 && v.iter().all(|x| x.is_finite()), "{key}: no place for a vector of {} numbers; the schema holds 256 finite ones", v.len());
            *vector.get_mut(*row).context("vector without a position")? = Some(v);
        }
    }
    let linked: BTreeSet<usize> = linked.iter().copied().collect();

    let (mut positions, mut edges) = (vec![], vec![]);
    for i in 0..position.num_rows() {
        let (id, kind, unit) = (ids.value(i), kinds.value(i), units.value(i));
        if parents.is_valid(i) {
            let evidence = json!({"child_key": unit, "source_version": version}).to_string();
            let edge_key = hex::encode(Sha256::digest(json!(["contains", evidence]).to_string()));
            edges.push(Edge { from: parents.value(i).into(), to: id.into(), data: json!({
                "relation": "contains", "evidence_key": edge_key, "evidence": evidence, "qualification": "observed", "status": "observed", "origin": "native-parser"}) });
        }
        let whole = unit == "source";
        let span = starts.is_valid(i) && ends.is_valid(i);
        let name = names.is_valid(i).then(|| names.value(i));
        let text = lexical.is_valid(i).then(|| lexical.value(i));
        let own = || if span { original?.get(starts.value(i) as usize..ends.value(i) as usize) } else { None };
        let span_sha256 = if whole { Some(digest.to_string()) } else { own().map(|t| hex::encode(Sha256::digest(t))) };
        let proximity = match (vector[i], space) {
            (Some(_), Some(space)) => json!({"status": "recorded", "profiles": [{"space": space, "field": "vector_model2vec_256"}]}),
            _ => json!({"status": "not_recorded", "profiles": []}),
        };
        // The common record (`contracts/common-record.md` 3.3), stating what is not recorded.
        let common = json!({
            "schema": "ukc/1", "id": id, "kind": kind, "unit_key": unit, "normalization": "literal",
            "source": {"authority": authority, "key": key, "version": version}, "has_link": linked.contains(&i),
            "location": if span { json!({"status": "known", "basis": "original-bytes", "unit": "utf8-byte", "span": [starts.value(i), ends.value(i)]}) } else { json!({"status": "unknown"}) },
            "relations": [], "relations_truncated": true, "proximity": proximity,
            "values": if let Some(name) = name { json!({"name": name}) } else { json!({}) },
            // The whole parser output is with the source position.
            "native": {"parser": parser, "storage": "verified_reference", "value_status": "recorded", "reference": native_reference},
            "evidence": {"source_sha256": digest, "span_sha256": span_sha256},
            "lifecycle": {"touch": 0}});
        let Value::Object(mut fields) = json!({
            "id": id, "ukc_schema": "ukc/1", "type": kind, "kind": kind,
            "generated_by": concat!("jitk-knowledge-writer/", env!("CARGO_PKG_VERSION")), "generated_at": observed,
            "x_ukc_record_json": common.to_string(), "sources_json": json!([{"id": "source", "resource": key}]).to_string(),
            "native_seq": ordinals.value(i), "native_parser": parser,
            "owner_namespace": authority, "source_id": key, "source_address": key, "source_version_sha256": version, "source_precision": "verified",
            "status": "stable", "enrichment_touches": 0, "enrichment_touch_limit": 3, "enrichment_frozen": false}) else { unreachable!("an object literal") };
        // The name first; a heading element without one is its own heading.
        if let Some(heading) = name.or(text.filter(|_| matches!(kind, "title" | "section_header"))) { fields.insert("heading".into(), json!(heading)); }
        // A syntax node repeats the text of the nodes in it, so only its name counts.
        // Use original source bytes whenever the position is proven. Parser-rendered text
        // is evidence of extraction, not a replacement for the original.
        let passage = if whole { original.or(text) } else if text.is_some() { own().or(text) }
            else if unit.contains("/node/") { None } else { own() };
        if let Some(terms) = passage.or(name).and_then(terms) { fields.insert("terms".into(), json!(terms)); }
        // The same text as it reads, so that one query answers with words and not only with an id.
        if let Some(passage) = passage { fields.insert("values_json".into(), json!(json!({"text": passage}).to_string())); }
        if let Some(hash) = span_sha256 { fields.insert("span_sha256".into(), json!(hash)); }
        if span {
            fields.insert("position_unit".into(), json!("utf8_byte"));
            fields.insert("start_byte".into(), json!(starts.value(i)));
            fields.insert("end_byte".into(), json!(ends.value(i)));
        }
        if let Some(v) = vector[i] {
            fields.insert("vector_model2vec_256".into(), json!(v));
            fields.insert("vector_model2vec_256_status".into(), json!("known"));
        }
        positions.push(Position { id: id.into(), is_source: whole, fields });
    }
    Ok(Record { positions, edges })
}
