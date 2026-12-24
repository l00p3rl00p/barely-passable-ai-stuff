//! export_okf_ladybug: portable OKF v0.3 assets for recorded knowledge positions.
//!
//! Contract: SDF contracts/common-record.md §3.2 (pinned OKF v0.3 SPEC.md at 527e81a, nonempty
//! `type`, YAML mapping without duplicate keys, producer `x-ukc` extension), contracts/
//! public-operations.md export_okf(ids) ("portable OKF assets with complete x-ukc records and
//! included/verifiable native payloads"), conformance UKC-03/UKC-04.
//!
//! Read-only. Every value comes from the store; nothing is fetched, inferred or defaulted.
//! Unknown stays explicitly unknown (UKC-04): an optional OKF key is omitted rather than invented
//! (OKF §5.5 "Do not invent one"), and the x-ukc record says why a value is absent.
//!
//! Frontmatter is canonical JSON (sorted keys, one line). JSON is a YAML 1.2 core-schema flow
//! mapping, serde maps cannot hold duplicate keys, and JSON escapes newlines, so the block can
//! never contain a bare `---` line (OKF §4 frontmatter syntax).
use std::collections::{BTreeMap, HashMap};

use lbug::Value;
use serde_json::{json, Map, Value as J};

use crate::admit::dump;
use crate::db::Db;
use crate::ops::{fault, Done, Fault};
use crate::text::{sha_hex, LEXICAL_SPACE, NGRAM_SPACE};

/// Upstream pin (SDF contracts/common-record.md §3.2).
pub const OKF_VERSION: &str = "0.3";
pub const OKF_SPEC: &str = "https://github.com/open-knowledge-format/open-knowledge-format/blob/527e81aff55992be21507e97004286789126f88c/SPEC.md";
/// Bounds: ids per call, relations per direction, and total inline native payload bytes.
const MAX_IDS: usize = 50;
const MAX_RELATIONS: usize = 500;
const MAX_PAYLOAD_BYTES: usize = 32 * 1024 * 1024;
const EDGE: &str = "a.id,b.id,e.edgeKey,e.predicate,e.origin,e.qualification,e.ordinal,e.childKey,e.sourceVersion,e.data";

fn native(e: String) -> Fault { fault("native_error", e) }
fn s(v: &str) -> Value { Value::String(v.to_string()) }

/// A recorded native observation, loaded and checked against its recorded digest.
/// `Ok(None)` = reference-only storage: nothing stored to include (the original is resolvable).
fn observation(db: &Db, id: &str) -> Result<(J, Option<J>), Fault> {
    let meta = db.q("MATCH (n:JNative {id:$id}) RETURN n.payload, n.sourceText", vec![("id", s(id))]).map_err(native)?;
    let Some(row) = meta.first() else { return Err(fault("incomplete_native_payload", "native observation not recorded")) };
    let m = crate::values::decode(&row[0], None).map_err(|e| fault("corrupt_record", e))?;
    match m["storage"].as_str() {
        Some("native-typed-v1") => {
            // Same reconstruction as the touch-1 reader: ordered chunks, tree nodes re-attached.
            let parts = db.q("MATCH (c:JNativeChunk) WHERE c.observationId=$id RETURN c.ordinal, c.payload, c.treeOrdinal, c.treeNodes ORDER BY c.ordinal", vec![("id", s(id))]).map_err(native)?;
            let count = m["count"].as_i64().ok_or_else(|| fault("corrupt_record", "observation chunk count missing"))?;
            if parts.len() as i64 != count || parts.iter().enumerate().any(|(i, p)| p[0].as_i64() != Some(i as i64)) {
                return Err(fault("incomplete_native_payload", "observation chunks incomplete"));
            }
            let rows: Vec<J> = parts.iter().filter_map(|p| p[1].as_array()).flatten().cloned().collect();
            let mut obs = crate::values::decode(&J::Array(rows), row[1].as_str()).map_err(|e| fault("corrupt_record", e))?;
            for p in &parts {
                if let (Some(ord), Some(nodes)) = (p[2].as_u64(), p[3].as_array()) {
                    obs["payload"][ord as usize]["payload"]["nodes"].as_array_mut().ok_or_else(|| fault("corrupt_record", "tree chunk target"))?.extend(nodes.iter().cloned());
                }
            }
            // Verifiable: the exported payload must hash to the digest recorded at admission.
            if sha_hex(dump(&obs).as_bytes()) != m["sha256"].as_str().unwrap_or("") { return Err(fault("corrupt_record", "native observation digest mismatch")) }
            Ok((m, Some(obs)))
        }
        Some("external-reference-v1") => Ok((m, None)),
        _ => Err(fault("corrupt_record", "unknown native storage")),
    }
}

/// Recorded relations in one direction, via the shared JEdge decoder (bounded).
fn relations(db: &Db, id: &str, incoming: bool) -> Result<(Vec<J>, bool), Fault> {
    let pat = if incoming { "b.id=$id" } else { "a.id=$id" };
    let rows = db.q(&format!("MATCH (a:JItem)-[e:JEdge]->(b:JItem) WHERE {pat} RETURN {EDGE} ORDER BY e.ordinal,e.edgeKey LIMIT {}", MAX_RELATIONS + 1), vec![("id", s(id))]).map_err(native)?;
    let truncated = rows.len() > MAX_RELATIONS;
    let out = rows.iter().take(MAX_RELATIONS).map(|r| crate::ops::edge(r)).collect::<Result<_, _>>()?;
    Ok((out, truncated))
}

/// Recorded vector descriptors: which spaces have values, their dimensions and input binding,
/// the stored values and their digest, so import_okf can restore them and verify each one
/// (values remain derived access, rebuildable from originals; SDF lifecycle "Native maintenance").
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

/// Relative in-bundle path of a concept, keyed by the identity digest (stable across exports).
fn concept_path(id: &str) -> String { format!("concepts/{}.md", id.trim_start_matches("ukc:v1:")) }

/// Frontmatter + body. The body is plain OKF Markdown: a heading and one link per recorded
/// outgoing relation (OKF §6.1 links; broken links are valid when the target is not exported).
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

/// export_okf_ladybug.
pub fn export_okf(db: &Db, a: &J) -> Done {
    let ids: Vec<String> = a["ids"].as_array().map(|x| x.iter().filter_map(|v| v.as_str().map(str::to_string)).collect()).unwrap_or_default();
    if ids.is_empty() { return Err(fault("invalid_input", "ids required")) }
    // Paging (defect 5): 50 is this runtime's page size, not an SDF/OKF limit (mcp-operations.md:38
    // takes ids as an array without a bound). A page exports MAX_IDS ids; the cursor names the
    // next offset and is bound to a digest of the exact id list, so it cannot be replayed with others.
    let all = ids;
    let digest = &sha_hex(dump(&json!(all)).as_bytes())[..16];
    let offset = match a["options"]["cursor"].as_str() {
        None => 0,
        Some(c) => match c.strip_prefix("export:").and_then(|r| r.split_once(':')) {
            Some((d, o)) if d == digest => o.parse::<usize>().ok().filter(|o| *o > 0 && *o < all.len())
                .ok_or_else(|| fault("invalid_input", "options.cursor is not a page of this id list"))?,
            _ => return Err(fault("invalid_input", "options.cursor does not belong to these ids; pass the same ids as the call that returned it")),
        },
    };
    let end = (offset + MAX_IDS).min(all.len());
    let ids: Vec<String> = all[offset..end].to_vec();
    let next = (end < all.len()).then(|| format!("export:{digest}:{end}"));
    let mut assets = vec![];
    let mut files: BTreeMap<String, String> = BTreeMap::new();
    let mut payloads: HashMap<String, (String, usize)> = HashMap::new(); // observation id -> (path, bytes)
    let mut budget = MAX_PAYLOAD_BYTES;
    let mut limitations: Vec<String> = vec![];
    let mut index = String::from("# Knowledge positions\n\n");
    for id in &ids {
        // The recorded common record, exactly as get_ladybug returns it (unknown ids fail here).
        let (_, got) = crate::ops::get(db, &json!({"id": id}))?;
        let mut rec = got["record"].clone();
        let active = got["active"].as_bool().unwrap_or(false);
        let key = rec["source"]["key"].as_str().unwrap_or("").to_string();
        let version = rec["source"]["version"].as_str().unwrap_or("").to_string();
        let kind = rec["kind"].as_str().unwrap_or("").to_string();
        let (out, out_trunc) = relations(db, id, false)?;
        let (inc, inc_trunc) = relations(db, id, true)?;
        rec["relations"] = json!(out);
        rec["relations_truncated"] = json!(out_trunc);
        rec["relations_incoming"] = json!(inc);
        rec["relations_incoming_truncated"] = json!(inc_trunc);
        if out_trunc || inc_trunc { limitations.push(format!("{id}: relations truncated at {MAX_RELATIONS} per direction")) }
        rec["vectors"] = vectors(db, id)?;
        rec["active"] = json!(active);
        let remote = db.config(&format!("remote:{key}")).map_err(native)?;
        let url = remote.as_ref().and_then(|m| m["url"].as_str().map(str::to_string));
        rec["source"]["locator"] = match &url { Some(u) => json!({"url": u, "mode": remote.as_ref().unwrap()["mode"]}), None => json!({"status": "local_original", "url": null}) };
        if let Some(hint) = remote.as_ref().and_then(|m| m.get("parser_hint")) { rec["source"]["locator"]["parser_hint"] = hint.clone(); }

        // Native payload: included and digest-verified when stored; reference-only otherwise.
        let obs_id = rec["native"]["observation_id"].as_str().unwrap_or("").to_string();
        let (meta, obs) = observation(db, &obs_id)?;
        let mut sources = vec![];
        let native_payload = match obs {
            Some(obs) => {
                let digest = meta["sha256"].as_str().unwrap_or("").to_string();
                let path = format!("references/native/{digest}.json");
                let body = dump(&obs);
                let included = if let Some((p, _)) = payloads.get(&obs_id) { Some(p.clone()) }
                    else if body.len() <= budget { budget -= body.len(); files.insert(path.clone(), body.clone()); payloads.insert(obs_id.clone(), (path.clone(), body.len())); Some(path.clone()) }
                    else { limitations.push(format!("{id}: native payload {} bytes exceeds the export payload bound; digest given, fetch with native_observation", body.len())); None };
                rec["native"]["value_status"] = json!(if included.is_some() { "included_as_bundle_asset" } else { "omitted_size_bound" });
                rec["native"]["payload_asset"] = json!(included.as_ref().map(|p| format!("/{p}")));
                rec["native"]["payload_sha256"] = json!(digest);
                if let Some(p) = &included { sources.push(json!({"id": "native-observation", "resource": format!("/{p}"), "title": format!("Recorded native observation of {key}")})) }
                json!({"storage": "native-typed-v1", "observation_id": obs_id, "sha256": digest, "stable_sha256": meta["stable_sha256"],
                       "asset": included, "observation": if included.is_some() { obs } else { J::Null }})
            }
            None => {
                rec["native"]["value_status"] = json!("not_stored_reference_only");
                rec["native"]["payload_asset"] = J::Null;
                json!({"storage": "external-reference-v1", "observation_id": obs_id, "sha256": null, "stable_sha256": meta["stable_sha256"],
                       "asset": null, "observation": null, "locator": meta["url"], "source_version": version})
            }
        };
        if let Some(u) = &url { sources.push(json!({"id": "original", "resource": u, "title": key})) }

        // OKF frontmatter: required `type`; optional keys only when actually recorded.
        let mut front = Map::new();
        front.insert("type".into(), json!("SourceUnit"));
        if let Some(n) = rec["values"]["name"].as_str().filter(|n| !n.trim().is_empty()) { front.insert("title".into(), json!(n)); }
        // Internal current -> stable; a superseded (inactive) record is not current -> deprecated
        // (SDF §3.2 lifecycle mapping). No stale_after: export reads no original, so no change
        // was detected and none is invented.
        front.insert("status".into(), json!(if active { "stable" } else { "deprecated" }));
        if !sources.is_empty() { front.insert("sources".into(), json!(sources)); }
        front.insert("x-ukc".into(), rec.clone());
        let front = J::Object(front);
        let path = concept_path(id);
        let md = concept(&front, &kind, id, &out);
        // Self-check: the frontmatter round-trips to the same mapping with a nonempty type.
        let fm = md.split("\n---\n").next().and_then(|x| x.strip_prefix("---\n")).ok_or_else(|| fault("corrupt_record", "frontmatter framing"))?;
        let back: J = serde_json::from_str(fm).map_err(|e| fault("corrupt_record", e.to_string()))?;
        if back != front || back["type"].as_str().is_none_or(str::is_empty) { return Err(fault("corrupt_record", "frontmatter does not round-trip")) }
        files.insert(path.clone(), md.clone());
        index.push_str(&format!("* [{}]({}) - {} in {}\n", id, path, kind.replace(['\n', '[', ']'], " "), key.replace(['\n', '[', ']'], " ")));
        assets.push(json!({"id": id, "format": format!("OKF {OKF_VERSION}"), "concept": path, "content": md,
            "native_payload": native_payload, "source": rec["source"],
            "integrity": {"source_sha256": rec["evidence"]["source_sha256"], "span_sha256": rec["evidence"]["span_sha256"], "native_sha256": rec["native"]["payload_sha256"]}}));
    }
    files.insert("index.md".into(), format!("---\n{}\n---\n\n{index}", dump(&json!({"okf_version": OKF_VERSION, "title": format!("{} knowledge positions", db.authority)}))));
    limitations.sort(); limitations.dedup();
    let complete = limitations.is_empty();
    // A page with more ids to come is partial: the request asked for all of them.
    let outcome = if complete && next.is_none() { "completed" } else { "partial" };
    Ok((outcome, json!({
        "pagination": {"page_size": MAX_IDS, "offset": offset, "returned": end - offset, "total_ids": all.len(), "has_more": next.is_some(), "next_cursor": next,
            "continuation": "pass pagination.next_cursor as options.cursor with the same ids"},
        "assets": assets,
        "bundle": {"root": "index.md", "okf_version": OKF_VERSION, "spec": OKF_SPEC, "files": files},
        "coverage": {"complete": complete, "limitations": limitations, "basis": "recorded knowledge; originals not read (resolve_ladybug verifies an original)"},
    })))
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Every page of an export of `ids` (following pagination.next_cursor), joined.
    fn export_all(db: &Db, ids: &[J]) -> Vec<J> {
        let (mut assets, mut cursor) = (vec![], None::<String>);
        loop {
            let mut a = json!({"ids": ids});
            if let Some(c) = &cursor { a["options"] = json!({"cursor": c}) }
            let (_, d) = export_okf(db, &a).map_err(|e| e.message).unwrap();
            assets.extend(d["assets"].as_array().unwrap().iter().cloned());
            match d["pagination"]["next_cursor"].as_str() { Some(c) => cursor = Some(c.to_string()), None => return assets }
        }
    }

    /// UKC-03 byte round trip on a fresh in-repo database (crate::testdb; formerly an ignored
    /// generator over an env-var copy): export every active position (paged), clear the local
    /// projection (reset_all), import the bundle, export again: the canonical bytes are identical.
    #[test]
    fn export_import_byte_round_trip() {
        let db = Db::open(&crate::testdb::fresh("export-rt", true), true, false).unwrap();
        let ids: Vec<J> = db.q("MATCH (n:JItem) WHERE n.active=true RETURN n.id ORDER BY n.id", vec![]).unwrap().into_iter().map(|r| r[0].clone()).collect();
        assert!(ids.len() > MAX_IDS, "the corpus must span more than one page ({} ids)", ids.len());
        let before = export_all(&db, &ids);
        assert_eq!(before.len(), ids.len());
        let scope = json!({"project": db.authority});
        let (o, _) = crate::reset::reset_all(&db, &json!({"scope": scope, "confirm": true})).map_err(|e| e.message).unwrap();
        assert_eq!(o, "completed");
        assert!(export_okf(&db, &json!({"ids": [ids[0]]})).is_err(), "cleared before import");
        let (o, d) = crate::import::import_okf(&db, &json!({"scope": scope, "assets": before})).map_err(|e| e.message).unwrap();
        assert_eq!(o, "completed", "{d}");
        let after = export_all(&db, &ids);
        assert_eq!(dump(&json!(after)), dump(&json!(before)), "export -> import -> export must be byte-identical");
        let bad = export_okf(&db, &json!({"ids": ["ukc:v1:0000000000000000000000000000000000000000000000000000000000000000"]}));
        assert_eq!(bad.err().map(|e| e.code), Some("invalid_identity"));
    }
}
