//! The OKF v0.3 representation of one knowledge position (SDF contracts/common-record.md §3.2,
//! UKC-03): get_ladybug `options.okf` returns it. There is no KP export or import: a lost database
//! is rebuilt from its originals by ordinary ingestion (export_sources lists them).
//!
//! Frontmatter is canonical JSON (sorted keys, one line). JSON is a YAML 1.2 core-schema flow
//! mapping, serde maps cannot hold duplicate keys, and JSON escapes newlines, so the block can
//! never contain a bare `---` line (OKF §4 frontmatter syntax).
use lbug::Value;
use serde_json::{json, Map, Value as J};

use crate::admit::dump;
use crate::db::Db;
use crate::ops::{fault, Fault};
use crate::text::{sha_hex, LEXICAL_SPACE, NGRAM_SPACE};

/// Relations per direction.
const MAX_RELATIONS: usize = 500;
const EDGE: &str = "a.id,b.id,e.edgeKey,e.predicate,e.origin,e.qualification,e.ordinal,e.childKey,e.sourceVersion,e.data";

fn native(e: String) -> Fault { fault("native_error", e) }
fn s(v: &str) -> Value { Value::String(v.to_string()) }

/// Recorded relations in one direction, via the shared JEdge decoder (bounded).
fn relations(db: &Db, id: &str, incoming: bool) -> Result<(Vec<J>, bool), Fault> {
    let pat = if incoming { "b.id=$id" } else { "a.id=$id" };
    let rows = db.q(&format!("MATCH (a:JItem)-[e:JEdge]->(b:JItem) WHERE {pat} RETURN {EDGE} ORDER BY e.ordinal,e.edgeKey LIMIT {}", MAX_RELATIONS + 1), vec![("id", s(id))]).map_err(native)?;
    let truncated = rows.len() > MAX_RELATIONS;
    let out = rows.iter().take(MAX_RELATIONS).map(|r| crate::ops::edge(r)).collect::<Result<_, _>>()?;
    Ok((out, truncated))
}

/// Recorded vector descriptors: which spaces have values, their dimensions and input binding,
/// the stored values and their digest, for get_ladybug
/// options.include_vectors (derived access, rebuildable from originals).
pub(crate) fn vectors(db: &Db, id: &str) -> Result<J, Fault> {
    let r = db.q("MATCH (n:JItem {id:$id}) RETURN n.vec, n.ngramVec, n.semanticVec, n.semanticSpace, n.candidateInput, n.deterministicAssessment", vec![("id", s(id))]).map_err(native)?;
    let r = r.into_iter().next().ok_or_else(|| fault("invalid_identity", "unknown_id"))?;
    let d = |v: &J, space: J, method: &str| match v.as_array() {
        Some(a) => json!({"method": method, "space": space, "status": "recorded", "dimensions": a.len(), "values_sha256": sha_hex(dump(v).as_bytes()), "values": v}),
        None => json!({"method": method, "space": space, "status": "absent", "dimensions": null, "values_sha256": null}),
    };
    Ok(json!({
        "profiles": [d(&r[0], json!(LEXICAL_SPACE), "vector"), d(&r[1], json!(NGRAM_SPACE), "ngram_vector"), d(&r[2], r[3].clone(), "semantic_vector")],
        "candidate_input": r[4], "deterministic_assessment": r[5],
    }))
}

/// Frontmatter + body. The body is plain OKF Markdown: a heading and one link per recorded
/// outgoing relation (OKF §6.1 links; broken links are valid).
fn concept(front: &J, kind: &str, id: &str, out: &[J]) -> String {
    let mut body = format!("# {} `{}`\n", kind.replace(['\n', '\r', '`'], " "), id);
    if !out.is_empty() {
        body.push_str("\n# Relations\n\n");
        for e in out {
            let (Some(t), Some(p)) = (e["target"].as_str(), e["predicate"].as_str()) else { continue };
            body.push_str(&format!("* {} [{}]({}.md)\n", p.replace(['\n', '\r', '[', ']'], " "), t, t.trim_start_matches("ukc:v1:")));
        }
    }
    format!("---\n{}\n---\n\n{body}", dump(front))
}

/// The concept document for a record `ops::get` returned: every value is from the store; an
/// optional OKF key is omitted rather than invented (UKC-04).
pub(crate) fn representation(db: &Db, id: &str, record: &J, active: bool) -> Result<String, Fault> {
    let mut rec = record.clone();
    let (out, out_cut) = relations(db, id, false)?;
    let (inc, inc_cut) = relations(db, id, true)?;
    rec["relations"] = json!(out);
    rec["relations_truncated"] = json!(out_cut);
    rec["relations_incoming"] = json!(inc);
    rec["relations_incoming_truncated"] = json!(inc_cut);
    let key = rec["source"]["key"].as_str().unwrap_or("").to_string();
    let url = db.config(&format!("remote:{key}")).map_err(native)?.and_then(|m| m["url"].as_str().map(str::to_string));
    let kind = rec["kind"].as_str().unwrap_or("").to_string();
    let mut front = Map::new();
    front.insert("type".into(), json!("SourceUnit"));
    if let Some(n) = rec["values"]["name"].as_str().filter(|n| !n.trim().is_empty()) { front.insert("title".into(), json!(n)); }
    // Current -> stable, superseded -> deprecated (§3.2). No original is read, so no staleness is claimed.
    front.insert("status".into(), json!(if active { "stable" } else { "deprecated" }));
    if let Some(u) = url { front.insert("sources".into(), json!([{"id": "original", "resource": u, "title": key}])); }
    front.insert("x-ukc".into(), rec);
    let front = J::Object(front);
    let md = concept(&front, &kind, id, &out);
    // Self-check: the frontmatter round-trips to the same mapping with a nonempty type.
    let fm = md.split("\n---\n").next().and_then(|x| x.strip_prefix("---\n")).ok_or_else(|| fault("corrupt_record", "frontmatter framing"))?;
    let back: J = serde_json::from_str(fm).map_err(|e| fault("corrupt_record", e.to_string()))?;
    if back != front || back["type"].as_str().is_none_or(str::is_empty) { return Err(fault("corrupt_record", "frontmatter does not round-trip")) }
    Ok(md)
}
