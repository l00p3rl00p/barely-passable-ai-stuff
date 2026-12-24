//! import_okf_ladybug: recreate knowledge positions from portable OKF assets (export_okf output).
//!
//! Contract: SDF contracts/public-operations.md import_okf(assets) ("Recreate same identities,
//! fields, positions, relations, vector descriptors and source-backed payloads with no
//! inference"), contracts/mcp-operations.md (C/A: privileged; receipt with admitted identities,
//! preservation checks and conflicts), conformance UKC-03 (literal preservation across
//! export→import), UKC-04 (honest unknown) and common-record §3.2 (pinned OKF v0.3).
//!
//! Guarantees:
//! - Everything is validated before anything is written; one native transaction then writes all
//!   of it (set-based `UNWIND $rows` Cypher) or nothing.
//! - Identities are recomputed from the recorded identity tuple, never assigned; an asset from
//!   another authority is refused (canonical IDs are authority-scoped).
//! - Native payloads must hash to their recorded digests; vector values (when carried) to theirs.
//! - Every relation endpoint must be in the bundle or already in this database.
//! - Existing knowledge is never overwritten: identical content is reported as preserved,
//!   different content is a `duplicate_conflict` and nothing is imported.
//! - Recorded touch state is kept as exported. No touch is advanced, no enrichment runs, no
//!   original is read, and a value the asset does not carry stays unknown.
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use lbug::{LogicalType as T, Value};
use serde::de::{self, DeserializeSeed, Deserializer, MapAccess, SeqAccess, Visitor};
use serde_json::{json, Value as J};

use crate::admit::{dump, encode, value_list};
use crate::db::{Db, Tx};
use crate::ops::{fault, Done, Fault};
use crate::text::{identity, sha_hex};

/// Bounds: assets per call and total serialized input. Larger bundles are refused whole (never
/// truncated): split the export and import the parts.
const MAX_ASSETS: usize = 500;
const MAX_INPUT_BYTES: usize = 64 * 1024 * 1024;
/// Native observation rows per JNativeChunk, and rows per UNWIND statement.
const CHUNK_ROWS: usize = 2048;
const BATCH: usize = 1024;
/// Recorded vector columns: (export profile method, column, dimensions).
const VECTORS: [(&str, &str, usize); 3] = [("vector", "vec", 512), ("ngram_vector", "ngramVec", 512), ("semantic_vector", "semanticVec", 256)];

fn native(e: String) -> Fault {
    if e.to_ascii_lowercase().contains("read-only") || e.to_ascii_lowercase().contains("read only") {
        return fault("read_only", "this database is open read-only; import needs the writable owner");
    }
    fault("native_failure", e)
}
fn s(v: &str) -> Value { Value::String(v.to_string()) }
fn opt_s(v: &J) -> Value { v.as_str().map(s).unwrap_or(Value::Null(T::String)) }
fn opt_i(v: &J) -> Value { v.as_i64().map(Value::Int64).unwrap_or(Value::Null(T::Int64)) }
fn str_list(xs: &[String]) -> Value { Value::List(T::String, xs.iter().map(|x| s(x)).collect()) }
/// Type of a stored VALUE list column (JItem.record, JEdge.data, JNative.payload, JConfig.value).
fn value_list_type() -> T { match value_list(vec![]) { Value::List(child, _) => T::List { child_type: Box::new(child) }, _ => unreachable!() } }
fn opt_values(v: Option<&J>) -> Value { v.map(|x| value_list(encode(x, None))).unwrap_or_else(|| Value::Null(value_list_type())) }

// ---------------------------------------------------------------- strict frontmatter

/// Walks a JSON document and rejects any mapping with a repeated key (serde_json alone keeps the
/// last one silently). The frontmatter export_okf writes is canonical JSON, which is YAML 1.2.
struct Strict;
impl<'de> DeserializeSeed<'de> for Strict {
    type Value = ();
    fn deserialize<D: Deserializer<'de>>(self, d: D) -> Result<(), D::Error> { d.deserialize_any(StrictVisitor) }
}
struct StrictVisitor;
impl<'de> Visitor<'de> for StrictVisitor {
    type Value = ();
    fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { f.write_str("a JSON value") }
    fn visit_bool<E>(self, _: bool) -> Result<(), E> { Ok(()) }
    fn visit_i64<E>(self, _: i64) -> Result<(), E> { Ok(()) }
    fn visit_u64<E>(self, _: u64) -> Result<(), E> { Ok(()) }
    fn visit_f64<E>(self, _: f64) -> Result<(), E> { Ok(()) }
    fn visit_str<E>(self, _: &str) -> Result<(), E> { Ok(()) }
    fn visit_unit<E>(self) -> Result<(), E> { Ok(()) }
    fn visit_none<E>(self) -> Result<(), E> { Ok(()) }
    fn visit_seq<A: SeqAccess<'de>>(self, mut a: A) -> Result<(), A::Error> { while a.next_element_seed(Strict)?.is_some() {} Ok(()) }
    fn visit_map<A: MapAccess<'de>>(self, mut m: A) -> Result<(), A::Error> {
        let mut seen = HashSet::new();
        while let Some(k) = m.next_key::<String>()? {
            if !seen.insert(k.clone()) { return Err(de::Error::custom(format!("duplicate key {k:?}"))) }
            m.next_value_seed(Strict)?;
        }
        Ok(())
    }
}
fn no_duplicate_keys(text: &str) -> Result<(), String> {
    let mut d = serde_json::Deserializer::from_str(text);
    Strict.deserialize(&mut d).map_err(|e| e.to_string())?;
    d.end().map_err(|e| e.to_string())
}

/// Frontmatter mapping of one OKF concept document (`---\n<mapping>\n---\n...`).
fn frontmatter(content: &str) -> Result<J, String> {
    let rest = content.strip_prefix("---\n").ok_or("concept must start with a `---` frontmatter line")?;
    let end = rest.find("\n---\n").ok_or("frontmatter is not closed by a `---` line")?;
    let text = &rest[..end];
    no_duplicate_keys(text).map_err(|e| format!("frontmatter must be the canonical JSON (YAML 1.2) mapping export_okf writes: {e}"))?;
    let v: J = serde_json::from_str(text).map_err(|e| e.to_string())?;
    if !v.is_object() { return Err("frontmatter is not a mapping".into()) }
    if v["type"].as_str().is_none_or(|t| t.trim().is_empty()) { return Err("OKF `type` is missing or empty".into()) }
    if !v["x-ukc"].is_object() { return Err("x-ukc record is missing".into()) }
    Ok(v)
}

/// Every field export_okf writes into `x-ukc`; anything else would be silently dropped here.
const RECORD_FIELDS: [&str; 22] = ["schema", "id", "source", "kind", "unit_key", "normalization", "location", "relations", "relations_truncated",
    "relations_incoming", "relations_incoming_truncated", "proximity", "values", "values_status", "native", "evidence", "lifecycle", "findings",
    "evolution", "vectors", "active", "limitations"];

/// Export leaves a parser record over its size bound out of the bundle. Where the local original is
/// still the described version, parse it again; check_originals then holds every position, name,
/// span and author hash against it. Process-local parser ids differ between parses, so the record
/// is stored under its own digest, with the exported one kept for comparison with later parts.
fn rebuild_omitted(db: &Db, observations: &mut BTreeMap<String, Observation>) -> Result<(), Fault> {
    for o in observations.values_mut() {
        if o.meta["storage"] != "native-typed-v1" || o.obs.is_some() || db.config(&format!("remote:{}", o.key)).map_err(native)?.is_some() { continue }
        let Ok((raw, _)) = crate::resolve::read_original(db, &o.key) else { continue };
        if format!("sha256:{}", sha_hex(&raw)) != o.version { continue }
        let Some(body) = crate::admit::observation_of(&o.key, &raw).map_err(|e| fault("corrupt_record", e))? else { continue };
        o.meta["exported_sha256"] = o.meta["sha256"].clone();
        o.meta["sha256"] = json!(sha_hex(dump(&body).as_bytes()));
        o.obs = Some(body);
    }
    Ok(())
}

/// Where a local original is still the version a bundle describes, the bundle must agree with it:
/// every position is one the parser derives from those bytes, with its name, author hash and span.
/// An absent or changed original is counted, not refused, so a restore without originals works.
fn check_originals(db: &Db, units: &[Unit], checks: &mut J) -> Result<(), Fault> {
    let mut sources: BTreeMap<(&str, &str), Vec<&Unit>> = BTreeMap::new();
    for u in units.iter().filter(|u| u.x["active"] == true) {
        sources.entry((u.x["source"]["key"].as_str().unwrap_or(""), u.x["source"]["version"].as_str().unwrap_or(""))).or_default().push(u);
    }
    let (mut checked, mut unchecked) = (0, 0);
    for ((key, version), units) in sources {
        // Import never goes to the network.
        let raw = if db.config(&format!("remote:{key}")).map_err(native)?.is_some() { None } else { crate::resolve::read_original(db, key).ok().map(|x| x.0) };
        let Some(raw) = raw.filter(|r| format!("sha256:{}", sha_hex(r)) == version) else { unchecked += 1; continue };
        let parsed = crate::admit::parsed_ids(&db.authority, key, key, version, &raw).map_err(|e| fault("corrupt_record", e))?;
        let Some(parsed) = parsed else { unchecked += 1; continue };
        let mut rows = vec![];
        for u in units {
            let x = &u.x;
            if !parsed.contains(&u.id) { return Err(bad("corrupt_record", &u.id, "the parser derives no such position from the original")) }
            let span = &x["location"]["span"];
            if let (Some(a), Some(b), Some(h)) = (span[0].as_u64(), span[1].as_u64(), x["evidence"]["span_sha256"].as_str()) {
                if raw.get(a as usize..b as usize).map(sha_hex).as_deref() != Some(h) { return Err(bad("corrupt_record", &u.id, "span digest differs from the original")) }
            }
            rows.push((u.id.clone(), x["values"]["name"].as_str().map(str::to_string), false, x["evolution"]["author_sha256"].as_str().map(str::to_string)));
        }
        let differing = crate::admit::projection_mismatches(&db.authority, key, key, version, &raw, &rows).map_err(|e| fault("corrupt_record", e))?.unwrap_or_default();
        if let Some(id) = differing.first() { return Err(bad("corrupt_record", id, "name or author hash differs from what the parser derives from the original")) }
        checked += 1;
    }
    checks["sources_checked_against_originals"] = json!(checked);
    checks["sources_not_checked_against_originals"] = json!(unchecked);
    Ok(())
}

// ---------------------------------------------------------------- validated plan

/// One validated asset, ready to write.
struct Unit { id: String, x: J, vectors: Vec<(usize, Vec<f64>)> }
/// One native observation to recreate: id, source key, version, stored meta, observation (typed only).
struct Observation { id: String, key: String, version: String, meta: J, obs: Option<J> }

fn bad(code: &'static str, at: &str, msg: impl std::fmt::Display) -> Fault { fault(code, format!("asset {at}: {msg}; nothing was imported")) }

/// The recorded byte span of each position, and each native-parser `contains` relation, must be
/// what the carried observation says. No original is read.
fn check_places(units: &[Unit], observations: &BTreeMap<String, Observation>) -> Result<(), Fault> {
    let mut places: HashMap<&str, HashMap<String, crate::admit::Place>> = HashMap::new();
    for u in units {
        let x = &u.x;
        let (kind, unit) = (x["kind"].as_str().unwrap_or(""), x["unit_key"].as_str().unwrap_or(""));
        if kind == "source" && unit == "source" { continue }
        let obs_id = x["native"]["observation_id"].as_str().unwrap_or("");
        let Some((id, Some(o))) = observations.get_key_value(obs_id).map(|(k, v)| (k, v.obs.as_ref())) else { continue };
        let known = places.entry(id.as_str()).or_insert_with(|| crate::admit::unit_places(o));
        let Some((_, span, parent)) = known.get(unit) else { return Err(bad("corrupt_record", &u.id, "the carried observation holds no such unit")) };
        let recorded = &x["location"]["span"];
        if let (Some((a, b)), Some(ra), Some(rb)) = (span, recorded[0].as_u64(), recorded[1].as_u64()) {
            if (ra as usize, rb as usize) != (*a, *b) { return Err(bad("corrupt_record", &u.id, "recorded span differs from the carried observation")) }
        }
        let source = &x["source"];
        let (authority, key, version) = (source["authority"].as_str().unwrap_or(""), source["key"].as_str().unwrap_or(""), source["version"].as_str().unwrap_or(""));
        let parent_kind = known.get(parent).map_or("source", |p| p.0.as_str());
        let expected = identity(authority, key, version, parent_kind, parent);
        for r in x["relations_incoming"].as_array().into_iter().chain(x["relations"].as_array()).flatten() {
            if r["origin"] == "native-parser" && r["target"].as_str() == Some(u.id.as_str()) && r["subject"].as_str() != Some(expected.as_str()) {
                return Err(bad("unqualified_relation", &u.id, "native containment differs from the carried observation"));
            }
        }
    }
    Ok(())
}

/// Accepted findings on current positions need an operation, quoted and qualified evidence that
/// exists, and every accepted relation must belong to a carried finding. Evidence that is no
/// longer current stays (core/lifecycle.md:130 retains and flags it) and is reported.
fn check_findings(db: &Db, units: &[Unit], relations: &BTreeMap<String, J>, limitations: &mut BTreeSet<String>) -> Result<(), Fault> {
    let by_id: HashMap<&str, &Unit> = units.iter().map(|u| (u.id.as_str(), u)).collect();
    let refs_of = |f: &J| -> Vec<J> { f["evidence_refs"].as_array().cloned()
        .unwrap_or_else(|| vec![json!({"id": f["evidence_id"], "qualification": f["qualification"], "quote": f["evidence_quote"]})]) };
    for u in units.iter().filter(|u| u.x["active"] == true) {
        for f in u.x["findings"].as_array().into_iter().flatten() {
            if f["operation_id"].as_str().is_none_or(str::is_empty) { return Err(bad("unqualified_relation", &u.id, "accepted finding without an operation id")) }
            for r in refs_of(f) {
                let (cited, quote) = (r["id"].as_str().unwrap_or(""), r["quote"].as_str().unwrap_or(""));
                if quote.trim().is_empty() || r["qualification"].as_str().is_none_or(|q| q.trim().is_empty()) {
                    return Err(bad("unqualified_relation", &u.id, "accepted evidence needs a quote and a qualification"));
                }
                let (active, kind, lexical) = match by_id.get(cited) {
                    Some(c) => (c.x["active"] == true, c.x["kind"].as_str().unwrap_or("").to_string(), c.x["values"]["lexical"].as_str().map(str::to_string)),
                    None => {
                        let row = db.q("MATCH (n:JItem {id:$id}) RETURN n.active,n.kind,n.lexical", vec![("id", Value::String(cited.into()))]).map_err(native)?;
                        let Some(row) = row.first() else { return Err(bad("unqualified_relation", &u.id, format!("cited evidence {cited} is neither in this bundle nor in this database"))) };
                        (row[0].as_bool() == Some(true), row[1].as_str().unwrap_or("").to_string(), row[2].as_str().map(str::to_string))
                    }
                };
                if !active { limitations.insert(format!("{}: evidence {cited} is not current", u.id)); continue }
                // An Office node's text is its decoded content, not its XML bytes: nothing to compare.
                if kind != "office_xml_node" && lexical.is_some_and(|text| !text.contains('\u{FFFD}') && !text.contains(quote)) {
                    return Err(bad("unqualified_relation", &u.id, "the quote does not occur in the cited position"));
                }
            }
        }
    }
    for r in relations.values().filter(|r| r["origin"] == "accepted-discovery") {
        let (subject, target, predicate) = (r["subject"].as_str().unwrap_or(""), r["target"].as_str().unwrap_or(""), &r["predicate"]);
        let Some(u) = by_id.get(subject) else { continue };
        let backed = u.x["findings"].as_array().into_iter().flatten().any(|f| f["operation_id"] == r["evidence"]["operation_id"]
            && (predicate == "derived_from" && refs_of(f).iter().any(|e| e["id"] == target)
                || f["structured_delta"]["relationships"].as_array().into_iter().flatten().any(|x| x["target"] == target && x["predicate"] == *predicate)));
        if !backed { return Err(bad("unqualified_relation", subject, "accepted relation that no carried finding supports")) }
    }
    Ok(())
}

/// Relation as stored: (key, subject, target, columns). Admission's plain form (data NULL) when the
/// relation has exactly that shape; otherwise the relation itself is stored as self-describing
/// data, which the shared decoder (ops::edge) returns unchanged. Either way get/neighbors/export
/// return the relation exactly as it was exported.
fn edge_row(r: &J) -> Value {
    let o = r.as_object().unwrap();
    let ev = r["evidence"].as_object();
    let plain = o.len() == 7 && ["subject", "target", "predicate", "origin", "qualification", "order", "evidence"].iter().all(|k| o.contains_key(*k))
        && ev.is_some_and(|e| e.len() == 2 && e.contains_key("child_key") && e.contains_key("source_version"))
        && (r["order"].is_null() || r["order"].is_i64());
    let f = |n: &str, v: Value| (n.to_string(), v);
    Value::Struct(vec![f("s", opt_s(&r["subject"])), f("t", opt_s(&r["target"])), f("k", s(&sha_hex(dump(r).as_bytes()))),
        f("p", opt_s(&r["predicate"])), f("o", opt_s(&r["origin"])), f("q", opt_s(&r["qualification"])),
        f("n", opt_i(&r["order"])), f("c", opt_s(&r["evidence"]["child_key"])), f("v", opt_s(&r["evidence"]["source_version"])),
        f("d", if plain { opt_values(None) } else { opt_values(Some(r)) })])
}
fn edge_type() -> T {
    T::Struct { fields: ["s", "t", "k", "p", "o", "q"].iter().map(|n| (n.to_string(), T::String))
        .chain([("n".into(), T::Int64), ("c".into(), T::String), ("v".into(), T::String), ("d".into(), value_list_type())]).collect() }
}

/// JItem row from a validated x-ukc record (only values the record carries).
fn item_row(x: &J) -> Value {
    let span = &x["location"]["span"];
    // JItem.record holds the recorded proximity and findings; the empty default stays NULL.
    let extra = json!({"proximity": x["proximity"], "findings": x["findings"]});
    let default = x["proximity"] == json!({"status": "unknown"}) && x["findings"].as_array().is_some_and(|f| f.is_empty());
    let f = |n: &str, v: Value| (n.to_string(), v);
    let b = |v: &J| v.as_bool().map(Value::Bool).unwrap_or(Value::Null(T::Bool));
    Value::Struct(vec![
        f("id", opt_s(&x["id"])), f("sourceKey", opt_s(&x["source"]["key"])), f("version", opt_s(&x["source"]["version"])), f("active", b(&x["active"])),
        f("kind", opt_s(&x["kind"])), f("unitKey", opt_s(&x["unit_key"])), f("startByte", opt_i(&span[0])), f("endByte", opt_i(&span[1])),
        // Values are stored literally (the asset carries them, not the original text they came
        // from), so no character span into a stored source text is recorded.
        f("startChar", Value::Null(T::Int64)), f("endChar", Value::Null(T::Int64)), f("nameFromSpan", Value::Bool(false)),
        f("locationUnit", opt_s(&x["location"]["unit"])), f("name", opt_s(&x["values"]["name"])), f("lexical", opt_s(&x["values"]["lexical"])),
        f("nativeId", opt_s(&x["native"]["observation_id"])), f("spanHash", opt_s(&x["evidence"]["span_sha256"])),
        f("authorHash", opt_s(&x["evolution"]["author_sha256"])), f("machineHash", opt_s(&x["evolution"]["machine_sha256"])),
        f("logicalHash", opt_s(&x["evolution"]["logical_sha256"])),
        f("touch", x["lifecycle"]["touch"].as_i64().map(|t| Value::Int32(t as i32)).unwrap_or(Value::Null(T::Int32))),
        // hasLink is admission-time parser state the record does not carry: unknown, not false.
        f("hasLink", Value::Null(T::Bool)),
        f("record", if default { opt_values(None) } else { opt_values(Some(&extra)) }),
        f("candidateInput", opt_s(&x["vectors"]["candidate_input"])), f("deterministicAssessment", opt_s(&x["vectors"]["deterministic_assessment"])),
        f("semanticSpace", opt_s(&x["vectors"]["profiles"][2]["space"])),
    ])
}
fn item_type() -> T {
    let st = |n: &str| (n.to_string(), T::String);
    let it = |n: &str| (n.to_string(), T::Int64);
    let bt = |n: &str| (n.to_string(), T::Bool);
    T::Struct { fields: vec![st("id"), st("sourceKey"), st("version"), bt("active"), st("kind"), st("unitKey"), it("startByte"), it("endByte"),
        it("startChar"), it("endChar"), bt("nameFromSpan"), st("locationUnit"), st("name"), st("lexical"), st("nativeId"), st("spanHash"),
        st("authorHash"), st("machineHash"), st("logicalHash"), ("touch".into(), T::Int32), bt("hasLink"), ("record".into(), value_list_type()),
        st("candidateInput"), st("deterministicAssessment"), st("semanticSpace")] }
}
const ITEM_FIELDS: &str = "id,sourceKey,version,active,kind,unitKey,startByte,endByte,startChar,endChar,nameFromSpan,locationUnit,name,lexical,nativeId,spanHash,authorHash,machineHash,logicalHash,touch,hasLink,record,candidateInput,deterministicAssessment,semanticSpace";

/// The comparable part of a recorded position: its export record minus the relation lists
/// (relations are compared and admitted individually, by key).
fn comparable(x: &J) -> J {
    let mut x = x.clone();
    for k in ["relations", "relations_truncated", "relations_incoming", "relations_incoming_truncated"] { x.as_object_mut().map(|o| o.remove(k)); }
    x
}

/// import_okf_ladybug.
pub fn import_okf(db: &Db, a: &J) -> Done {
    let assets = a["assets"].as_array().ok_or_else(|| fault("invalid_input", "assets (array of export_okf assets) required"))?;
    if assets.is_empty() { return Err(fault("invalid_input", "assets is empty")) }
    if assets.len() > MAX_ASSETS { return Err(fault("invalid_input", format!("at most {MAX_ASSETS} assets per import; split the bundle (nothing was imported)"))) }
    let size = serde_json::to_string(&a["assets"]).map(|t| t.len()).unwrap_or(usize::MAX);
    if size > MAX_INPUT_BYTES { return Err(fault("invalid_input", format!("assets are {size} bytes; at most {MAX_INPUT_BYTES} per import; split the bundle (nothing was imported)"))) }

    // ---- 1. Validate every asset (no writes).
    let mut units: Vec<Unit> = vec![];
    let mut observations: BTreeMap<String, Observation> = BTreeMap::new();
    let mut remotes: BTreeMap<String, J> = BTreeMap::new();
    let mut relations: BTreeMap<String, J> = BTreeMap::new();
    let mut limitations: BTreeSet<String> = BTreeSet::new();
    let mut checks = json!({"frontmatter": 0, "identity": 0, "native_payload": 0, "vector_values": 0, "relation_endpoints": 0});
    let mut seen_ids = HashSet::new();
    for (n, asset) in assets.iter().enumerate() {
        let at = asset["id"].as_str().map(str::to_string).unwrap_or_else(|| format!("#{n}"));
        let content = asset["content"].as_str().ok_or_else(|| bad("invalid_input", &at, "content (OKF concept document) missing"))?;
        let front = frontmatter(content).map_err(|e| bad("corrupt_record", &at, e))?;
        checks["frontmatter"] = json!(checks["frontmatter"].as_i64().unwrap() + 1);
        let x = front["x-ukc"].clone();
        // Identity: recomputed from the recorded tuple, under this database's authority.
        let id = x["id"].as_str().unwrap_or("").to_string();
        if asset["id"].as_str().is_some_and(|i| i != id) { return Err(bad("invalid_identity", &at, "asset id differs from its x-ukc id")) }
        if x["schema"] != "ukc/1" { return Err(bad("corrupt_record", &at, "x-ukc schema is not ukc/1")) }
        if let Some(extra) = x.as_object().into_iter().flatten().map(|f| f.0).find(|f| !RECORD_FIELDS.contains(&f.as_str())) {
            return Err(bad("corrupt_record", &at, format!("x-ukc carries the unmapped field {extra:?}")));
        }
        if x["findings"].as_array().is_some_and(|f| f.iter().any(|f| f["status"] == "unresolved")) {
            return Err(bad("unqualified_relation", &at, "an unresolved finding cannot be imported as accepted knowledge"));
        }
        let src = &x["source"];
        let (authority, key, version) = (src["authority"].as_str().unwrap_or(""), src["key"].as_str().unwrap_or(""), src["version"].as_str().unwrap_or(""));
        let (kind, unit) = (x["kind"].as_str().unwrap_or(""), x["unit_key"].as_str().unwrap_or(""));
        if identity(authority, key, version, kind, unit) != id { return Err(bad("invalid_identity", &at, "id does not recompute from (authority, source key, version, kind, unit key)")) }
        if authority != db.authority {
            return Err(bad("invalid_identity", &at, format!("asset authority {authority:?} differs from this database's authority {:?}; canonical identities are authority-scoped, import into a database of that authority", db.authority)));
        }
        if !seen_ids.insert(id.clone()) { return Err(bad("invalid_input", &at, "the same id appears twice in this import")) }
        if !crate::resolve::contained_key(key) { return Err(bad("invalid_scope", &at, "asset source key is not a relative path inside the root")) }
        checks["identity"] = json!(checks["identity"].as_i64().unwrap() + 1);
        // Recorded values against the record's own evidence. A lexical value recorded for a byte span
        // is that span's text, so its bytes must hash to the recorded span digest. The one exception
        // is an original that was not valid UTF-8: its text carries U+FFFD replacements and cannot be
        // compared byte for byte, so it is counted as unchecked rather than guessed. The logical hash
        // must recompute from the author and machine hashes.
        let span = &x["location"]["span"];
        if let (Some(lex), Some(_), Some(_), Some(h)) = (x["values"]["lexical"].as_str(), span[0].as_u64(), span[1].as_u64(), x["evidence"]["span_sha256"].as_str()) {
            if lex.contains('\u{FFFD}') {
                checks["value_unchecked_lossy_text"] = json!(checks["value_unchecked_lossy_text"].as_i64().unwrap_or(0) + 1);
            } else {
                if sha_hex(lex.as_bytes()) != h { return Err(bad("corrupt_record", &at, "lexical value does not match its recorded span digest")) }
                checks["value_digest"] = json!(checks["value_digest"].as_i64().unwrap_or(0) + 1);
            }
        }
        let ev = &x["evolution"];
        if let (Some(au), Some(ma), Some(lo)) = (ev["author_sha256"].as_str(), ev["machine_sha256"].as_str(), ev["logical_sha256"].as_str()) {
            if sha_hex(dump(&json!([au, ma])).as_bytes()) != lo { return Err(bad("corrupt_record", &at, "logical hash does not recompute from the author and machine hashes")) }
            checks["logical_hash"] = json!(checks["logical_hash"].as_i64().unwrap_or(0) + 1);
        }

        // The machine hash is what the carried findings imply, and findings exist only as far as the
        // touch state allows (one per intelligence touch, none before touch 2).
        if let (Some(ma), Some(findings)) = (ev["machine_sha256"].as_str(), x["findings"].as_array()) {
            if crate::tools::machine_hash(&x["findings"]) != ma { return Err(bad("corrupt_record", &at, "machine hash does not recompute from the recorded findings")) }
            let touch = x["lifecycle"]["touch"].as_i64();
            if touch.is_some_and(|t| !(0..=3).contains(&t) || findings.len() as i64 > (t - 1).max(0)) {
                return Err(bad("corrupt_record", &at, "touch state does not permit the recorded findings"));
            }
        }

        // Native observation: typed payloads must hash to the recorded digest; reference-only
        // observations need their resolvable locator.
        let np = &asset["native_payload"];
        let obs_id = x["native"]["observation_id"].as_str().unwrap_or("").to_string();
        if obs_id.is_empty() || np["observation_id"].as_str() != Some(obs_id.as_str()) { return Err(bad("incomplete_native_payload", &at, "native observation id missing or inconsistent")) }
        if obs_id != identity(authority, key, version, "native", "source") { return Err(bad("invalid_identity", &at, "native observation id does not recompute")) }
        let storage = np["storage"].as_str().unwrap_or("");
        if x["native"]["storage"].as_str() != Some(storage) { return Err(bad("corrupt_record", &at, "native storage differs between record and payload")) }
        // The concept's own links name the same native asset and original as its record.
        let linked = |id: &str| front["sources"].as_array().into_iter().flatten().find(|s| s["id"] == id).map(|s| s["resource"].clone()).unwrap_or(J::Null);
        let carried = np["asset"].as_str().map(|p| json!(format!("/{p}"))).unwrap_or(J::Null);
        if x["native"]["payload_asset"] != carried || linked("native-observation") != carried || linked("original") != x["source"]["locator"]["url"] {
            return Err(bad("corrupt_record", &at, "the concept's source links do not match its native payload and original"));
        }
        let mut meta = match storage {
            "native-typed-v1" => {
                let digest = np["sha256"].as_str().unwrap_or("");
                if x["native"]["payload_sha256"].as_str() != Some(digest) { return Err(bad("corrupt_record", &at, "native payload digest differs between record and payload")) }
                json!({"storage": storage, "sha256": digest})
            }
            "external-reference-v1" => {
                let Some(url) = np["locator"].as_str().filter(|u| !u.is_empty()) else { return Err(bad("incomplete_native_payload", &at, "reference-only observation without a locator")) };
                json!({"storage": storage, "url": url})
            }
            _ => return Err(bad("corrupt_record", &at, format!("unknown native storage {storage:?}"))),
        };
        if !x["native"]["parser"].is_null() { meta["parser"] = x["native"]["parser"].clone() }
        if !np["stable_sha256"].is_null() { meta["stable_sha256"] = np["stable_sha256"].clone() }
        let obs = if storage == "native-typed-v1" {
            let o = &np["observation"];
            if o.is_null() {
                None // omitted by the export size bound: only importable if this database already holds it (checked below)
            } else {
                if sha_hex(dump(o).as_bytes()) != meta["sha256"].as_str().unwrap_or("") { return Err(bad("corrupt_record", &at, "native payload does not hash to its recorded digest")) }
                Some(o.clone())
            }
        } else { None };
        checks["native_payload"] = json!(checks["native_payload"].as_i64().unwrap() + 1);
        match observations.get(&obs_id) {
            Some(prev) if prev.meta != meta => return Err(bad("corrupt_record", &at, "assets disagree about their shared native observation")),
            Some(prev) if prev.obs.is_none() && obs.is_some() => { observations.get_mut(&obs_id).unwrap().obs = obs; }
            Some(_) => {}
            None => { observations.insert(obs_id.clone(), Observation { id: obs_id.clone(), key: key.into(), version: version.into(), meta, obs }); }
        }

        // Source registration (remote locator) when the record has one.
        if let Some(url) = src["locator"]["url"].as_str() {
            let mut reg = json!({"url": url, "mode": src["locator"]["mode"]});
            if let Some(hint) = src["locator"].get("parser_hint") {
                if hint != "html" { return Err(bad("corrupt_record", &at, "unknown parser hint")) }
                reg["parser_hint"] = hint.clone();
            }
            if remotes.get(key).is_some_and(|r| *r != reg) { return Err(bad("corrupt_record", &at, "assets disagree about the source locator")) }
            remotes.insert(key.into(), reg);
        }

        // Vector values: imported only when carried, and only if they match their recorded digest.
        let mut vectors = vec![];
        for (i, (method, _, dims)) in VECTORS.iter().enumerate() {
            let p = &x["vectors"]["profiles"][i];
            if p["method"].as_str() != Some(method) { return Err(bad("corrupt_record", &at, format!("vector profile {i} is not {method}"))) }
            if p["status"] != "recorded" { continue }
            if p["dimensions"].as_u64() != Some(*dims as u64) { return Err(bad("vector_space_mismatch", &at, format!("{method} has {} dimensions, this store records {dims}", p["dimensions"]))) }
            match p["values"].as_array() {
                Some(v) => {
                    // The store holds FLOAT (f32) values; the digest is over their f64 widening.
                    // Rounding each parsed number to the nearest f32 recovers the stored value
                    // exactly, whatever float parser read the JSON, so the digest is checked on that.
                    let vals: Vec<f64> = v.iter().map(|x| x.as_f64().map(|f| f as f32 as f64).unwrap_or(f64::NAN)).collect();
                    if vals.len() != *dims || vals.iter().any(|f| !f.is_finite()) || sha_hex(dump(&json!(vals)).as_bytes()) != p["values_sha256"].as_str().unwrap_or("") { return Err(bad("corrupt_record", &at, format!("{method} values do not match their recorded digest"))) }
                    vectors.push((i, vals));
                    checks["vector_values"] = json!(checks["vector_values"].as_i64().unwrap() + 1);
                }
                None => { limitations.insert(format!("{method} values are recorded at the source but not carried by the asset; imported without them (rebuildable derived access)")); }
            }
        }

        for (field, trunc) in [("relations", "relations_truncated"), ("relations_incoming", "relations_incoming_truncated")] {
            if x[trunc] == json!(true) { limitations.insert(format!("{id}: exported {field} were truncated; only the carried relations are imported")); }
            for r in x[field].as_array().into_iter().flatten() {
                if !r.is_object() || r["subject"].as_str().is_none() || r["target"].as_str().is_none() || r["predicate"].as_str().is_none() {
                    return Err(bad("unqualified_relation", &at, "relation without subject, target or predicate"));
                }
                relations.insert(sha_hex(dump(r).as_bytes()), r.clone());
            }
        }
        units.push(Unit { id, x, vectors });
    }

    // The author hash covers kind, values and the position's parser node. Where the observation is
    // carried the node is derived from it, so no original is read. The source position also covers
    // the parser identity and is checked only when the asset records one.
    rebuild_omitted(db, &mut observations)?;
    let mut natives: HashMap<&str, HashMap<String, J>> = HashMap::new();
    for u in &units {
        let x = &u.x;
        let Some(author) = x["evolution"]["author_sha256"].as_str() else { continue };
        let obs_id = x["native"]["observation_id"].as_str().unwrap_or("");
        let (kind, unit) = (x["kind"].as_str().unwrap_or(""), x["unit_key"].as_str().unwrap_or(""));
        let native = if kind == "source" && unit == "source" {
            match x["native"]["parser"].as_str() { Some(p) => json!({"parser": p}), None => continue }
        } else {
            let Some((id, Some(o))) = observations.get_key_value(obs_id).map(|(k, v)| (k, v.obs.as_ref())) else { continue };
            match natives.entry(id.as_str()).or_insert_with(|| crate::admit::native_units(o)).get(unit) {
                Some(n) => n.clone(),
                None => return Err(bad("corrupt_record", &u.id, "the carried observation holds no such unit")),
            }
        };
        if sha_hex(dump(&json!({"kind": kind, "values": x["values"], "native": native})).as_bytes()) != author {
            return Err(bad("corrupt_record", &u.id, "author hash does not recompute from kind, values and the parser node"));
        }
        checks["author_hash"] = json!(checks["author_hash"].as_i64().unwrap_or(0) + 1);
    }

    // Positions, containment and accepted findings must agree with what the bundle itself carries.
    check_places(&units, &observations)?;
    check_findings(db, &units, &relations, &mut limitations)?;
    check_originals(db, &units, &mut checks)?;

    // ---- 2. Compare with what this database already holds (never overwrite).
    // A source has one current version: neither the bundle nor the store may gain a second one.
    let mut current: BTreeMap<String, String> = BTreeMap::new();
    for u in units.iter().filter(|u| u.x["active"] == true) {
        let (key, version) = (u.x["source"]["key"].as_str().unwrap_or(""), u.x["source"]["version"].as_str().unwrap_or(""));
        if current.insert(key.into(), version.into()).is_some_and(|other| other != version) {
            return Err(fault("duplicate_conflict", format!("the bundle holds two current versions of {key}; nothing was imported")));
        }
    }
    let keys: Vec<String> = current.keys().cloned().collect();
    for part in keys.chunks(BATCH) {
        for r in db.q("MATCH (n:JItem) WHERE n.active=true AND n.sourceKey IN $k RETURN DISTINCT n.sourceKey,n.version", vec![("k", str_list(part))]).map_err(native)? {
            let key = r[0].as_str().unwrap_or("");
            if current.get(key).map(String::as_str) != r[1].as_str() {
                return Err(fault("duplicate_conflict", format!("{key} already has a different current version here; existing knowledge is never overwritten, nothing was imported")));
            }
        }
    }
    let ids: Vec<String> = units.iter().map(|u| u.id.clone()).collect();
    let existing: HashSet<String> = db.q("MATCH (n:JItem) WHERE n.id IN $ids RETURN n.id", vec![("ids", str_list(&ids))]).map_err(native)?
        .into_iter().filter_map(|r| r[0].as_str().map(str::to_string)).collect();
    let mut preserved = vec![];
    let mut conflicts = vec![];
    let present: Vec<String> = ids.iter().filter(|i| existing.contains(*i)).cloned().collect();
    for part in present.chunks(50) {
        // The same function that produced the asset describes the stored position.
        let (_, d) = crate::export::export_okf(db, &json!({"ids": part}))?;
        for got in d["assets"].as_array().into_iter().flatten() {
            let id = got["id"].as_str().unwrap_or("");
            let here = frontmatter(got["content"].as_str().unwrap_or("")).map_err(|e| fault("corrupt_record", e))?;
            let unit = units.iter().find(|u| u.id == id).unwrap();
            let (mut here, mut incoming) = (comparable(&here["x-ukc"]), comparable(&unit.x));
            // Inline vector values are compared through their recorded digest, not number by number.
            // A profile recorded at the source but not carried (no values) cannot differ from what a
            // previous import of the same asset stored (nothing): compare the rest.
            for i in 0..VECTORS.len() {
                if let Some(o) = here["vectors"]["profiles"][i].as_object_mut() { o.remove("values"); }
                let p = &mut incoming["vectors"]["profiles"][i];
                let carried = p.get("values").is_some();
                if let Some(o) = p.as_object_mut() { o.remove("values"); }
                if !carried && p["status"] == "recorded" && here["vectors"]["profiles"][i]["status"] == "absent" {
                    here["vectors"]["profiles"][i] = p.clone();
                }
            }
            // A record the bundle left out may be stored rebuilt, under its own digest; the
            // observation check below holds the two to the exported one.
            let oid = unit.x["native"]["observation_id"].as_str().unwrap_or("");
            if observations.get(oid).is_some_and(|o| o.obs.is_none() || !o.meta["exported_sha256"].is_null()) {
                for side in [&mut here, &mut incoming] { if let Some(n) = side["native"].as_object_mut() { n.remove("payload_sha256"); } }
            }
            if here == incoming { preserved.push(id.to_string()) } else { conflicts.push(id.to_string()) }
        }
    }
    // Batched reads (no per-item round trip): every carried observation id and every source
    // registration is looked up once, in BATCH-sized IN lists, and reused below by the write plan.
    let oids: Vec<String> = observations.keys().cloned().collect();
    let mut stored_payloads: HashMap<String, J> = HashMap::new();
    for part in oids.chunks(BATCH) {
        for r in db.q("MATCH (n:JNative) WHERE n.id IN $ids RETURN n.id,n.payload", vec![("ids", str_list(part))]).map_err(native)? {
            if let Some(i) = r[0].as_str() { stored_payloads.insert(i.into(), r[1].clone()); }
        }
    }
    let cids: Vec<String> = remotes.keys().map(|k| format!("remote:{k}")).collect();
    let mut stored_regs: HashMap<String, J> = HashMap::new();
    for part in cids.chunks(BATCH) {
        for r in db.q("MATCH (c:JConfig) WHERE c.id IN $ids RETURN c.id,c.value", vec![("ids", str_list(part))]).map_err(native)? {
            if let (Some(i), false) = (r[0].as_str(), r[1].is_null()) {
                stored_regs.insert(i.into(), crate::values::decode(&r[1], None).map_err(|e| fault("corrupt_record", e))?);
            }
        }
    }
    for (oid, o) in &observations {
        match stored_payloads.get(oid) {
            Some(payload) => {
                let m = crate::values::decode(payload, None).map_err(|e| fault("corrupt_record", e))?;
                let same = m["storage"] == o.meta["storage"] && match o.meta["storage"].as_str() {
                    // A record rebuilt from the original (here or by an earlier part) is known by
                    // the digest the export gave for it.
                    Some("native-typed-v1") => {
                        let known = |v: &J| [&v["sha256"], &v["exported_sha256"]].into_iter().filter(|d| !d.is_null()).cloned().collect::<Vec<_>>();
                        known(&m).iter().any(|d| known(&o.meta).contains(d))
                    }
                    _ => m["url"] == o.meta["url"] && m["stable_sha256"] == o.meta["stable_sha256"],
                };
                if !same { conflicts.push(format!("native observation {oid}")) }
            }
            None if o.meta["storage"] == "native-typed-v1" && o.obs.is_none() => {
                return Err(fault("incomplete_native_payload", format!("native observation {oid} was not carried (export size bound) and is not in this database; nothing was imported")));
            }
            None => {}
        }
    }
    for (key, reg) in &remotes {
        if let Some(m) = stored_regs.get(&format!("remote:{key}")) {
            if m["url"] != reg["url"] || m["mode"] != reg["mode"] || m["parser_hint"] != reg["parser_hint"] { conflicts.push(format!("source registration {key}")) }
        }
    }
    if !conflicts.is_empty() {
        conflicts.sort();
        let shown: Vec<&str> = conflicts.iter().take(10).map(String::as_str).collect();
        return Err(fault("duplicate_conflict", format!("{} recorded position(s) already exist here with different content: {}{}; existing knowledge is never overwritten, nothing was imported",
            conflicts.len(), shown.join(", "), if conflicts.len() > 10 { ", ..." } else { "" })));
    }

    // Relation endpoints: in the bundle or already here.
    let bundle: HashSet<&str> = ids.iter().map(String::as_str).collect();
    let outside: Vec<String> = relations.values().flat_map(|r| [r["subject"].as_str().unwrap(), r["target"].as_str().unwrap()])
        .filter(|e| !bundle.contains(e)).map(str::to_string).collect::<BTreeSet<_>>().into_iter().collect();
    let mut found: HashSet<String> = HashSet::new();
    for part in outside.chunks(BATCH) {
        for r in db.q("MATCH (n:JItem) WHERE n.id IN $ids RETURN n.id", vec![("ids", str_list(part))]).map_err(native)? { if let Some(i) = r[0].as_str() { found.insert(i.into()); } }
    }
    // A source larger than one call is imported in parts: an endpoint that is another position of
    // a carried observation is not dangling, it has not arrived yet. Its relation is left out here
    // counted as deferred, and written when this part is sent again after the others. (The other
    // part cannot be relied on to carry it: export lists at most 500 relations per direction.)
    let mut siblings: HashSet<String> = HashSet::new();
    let mut listed: HashSet<&str> = HashSet::new();
    for u in &units {
        let oid = u.x["native"]["observation_id"].as_str().unwrap_or("");
        let Some(o) = observations.get(oid).and_then(|o| o.obs.as_ref()) else { continue };
        if !listed.insert(oid) { continue }
        let src = &u.x["source"];
        let (authority, key, version) = (src["authority"].as_str().unwrap_or(""), src["key"].as_str().unwrap_or(""), src["version"].as_str().unwrap_or(""));
        siblings.insert(identity(authority, key, version, "source", "source"));
        siblings.extend(crate::admit::unit_places(o).iter().map(|(unit, p)| identity(authority, key, version, &p.0, unit)));
    }
    let (pending, dangling): (Vec<&String>, Vec<&String>) = outside.iter().filter(|e| !found.contains(*e)).partition(|e| siblings.contains(*e));
    let pending: HashSet<&str> = pending.into_iter().map(String::as_str).collect();
    if !dangling.is_empty() {
        return Err(fault("unqualified_relation", format!("{} relation endpoint(s) are neither in this bundle nor in this database (e.g. {}); export them too, or import into a database that holds them; nothing was imported",
            dangling.len(), dangling.iter().take(3).map(|x| x.as_str()).collect::<Vec<_>>().join(", "))));
    }
    checks["relation_endpoints"] = json!(relations.len());
    let keys: Vec<String> = relations.keys().cloned().collect();
    let mut stored_keys: HashSet<String> = HashSet::new();
    for part in keys.chunks(BATCH) {
        for r in db.q("MATCH ()-[e:JEdge]->() WHERE e.edgeKey IN $k RETURN e.edgeKey", vec![("k", str_list(part))]).map_err(native)? { if let Some(k) = r[0].as_str() { stored_keys.insert(k.into()); } }
    }

    // ---- 3. Write everything in one transaction.
    let new_units: Vec<&Unit> = units.iter().filter(|u| !existing.contains(&u.id)).collect();
    let new_obs: Vec<&Observation> = observations.values().filter(|o| !stored_payloads.contains_key(&o.id)).collect();
    let new_remotes: Vec<(String, J)> = remotes.iter().filter(|(k, _)| !stored_regs.contains_key(&format!("remote:{k}"))).map(|(k, reg)| (k.clone(), reg.clone())).collect();
    let new_edges: Vec<&J> = relations.iter().filter(|(k, r)| !stored_keys.contains(*k) && !pending.contains(r["subject"].as_str().unwrap()) && !pending.contains(r["target"].as_str().unwrap())).map(|(_, r)| r).collect();
    let deferred = relations.iter().filter(|(k, r)| !stored_keys.contains(*k) && (pending.contains(r["subject"].as_str().unwrap()) || pending.contains(r["target"].as_str().unwrap()))).count();
    let nothing = new_units.is_empty() && new_obs.is_empty() && new_remotes.is_empty() && new_edges.is_empty();
    if !nothing {
        let tx = db.begin().map_err(native)?;
        write(&tx, &new_remotes, &new_obs, &new_units, &new_edges)?;
        tx.commit().map_err(|e| crate::ops::write_fault("commit", e))?;
    }

    let admitted: Vec<&str> = new_units.iter().map(|u| u.id.as_str()).collect();
    if deferred > 0 { limitations.insert(format!("{deferred} relation(s) wait for {} position(s) not imported yet; after the other parts, import this part again", pending.len())); }
    let limitations: Vec<String> = limitations.into_iter().collect();
    let outcome = if nothing { "no_op" } else if limitations.is_empty() { "completed" } else { "partial" };
    Ok((outcome, json!({"receipt": {
        "admitted": admitted, "preserved": preserved, "conflicts": [],
        "relations": {"admitted": new_edges.len(), "preserved": relations.keys().filter(|k| stored_keys.contains(*k)).count()},
        "positions_pending": pending.len(),
        "relations_deferred": deferred,
        "native_observations": {"admitted": new_obs.len(), "preserved": observations.len() - new_obs.len()},
        "sources_registered": new_remotes.iter().map(|(k, _)| k.clone()).collect::<Vec<_>>(),
        "checks": checks, "limitations": limitations,
        "not_carried": ["source receipts (JReceipt): a later scan/rescan of the original re-admits and confirms the source",
                        "admission parser state hasLink and character spans: values are stored literally",
                        "derived records beyond proximity and findings (enrichment crosswalk); touch state is kept as exported"],
        "guarantees": "validated before writing; one transaction; identities recomputed; digests verified; never overwrites; no touch advanced; no original read",
    }})))
}

/// All native writes for one import, inside the caller's transaction (set-based UNWIND batches).
fn write(tx: &Tx, remotes: &[(String, J)], obs: &[&Observation], units: &[&Unit], edges: &[&J]) -> Result<(), Fault> {
    let q = |query: &str, p: Vec<(&str, Value)>| tx.q(query, p).map_err(native);
    // Source registrations.
    if !remotes.is_empty() {
        let ty = T::Struct { fields: vec![("id".into(), T::String), ("v".into(), value_list_type())] };
        let rows = remotes.iter().map(|(k, reg)| Value::Struct(vec![("id".into(), s(&format!("remote:{k}"))), ("v".into(), opt_values(Some(reg)))])).collect();
        q("UNWIND $rows AS r CREATE (c:JConfig {id:r.id, value:r.v})", vec![("rows", Value::List(ty, rows))])?;
    }
    // Native observations: typed payload values in ordered chunks (the stored digest is the
    // payload's own), or the reference-only locator record.
    let ct = T::Struct { fields: vec![("id".into(), T::String), ("o".into(), T::String), ("n".into(), T::Int64), ("p".into(), value_list_type())] };
    let nt = T::Struct { fields: vec![("id".into(), T::String), ("k".into(), T::String), ("v".into(), T::String), ("p".into(), value_list_type())] };
    let mut chunks = vec![];
    let mut natives = vec![];
    for o in obs {
        let mut meta = o.meta.clone();
        if let Some(body) = &o.obs {
            let values = encode(body, None);
            let parts: Vec<&[Value]> = values.chunks(CHUNK_ROWS).collect();
            meta["count"] = json!(parts.len());
            for (n, part) in parts.iter().enumerate() {
                chunks.push(Value::Struct(vec![("id".into(), s(&format!("{}:{n}", o.id))), ("o".into(), s(&o.id)), ("n".into(), Value::Int64(n as i64)), ("p".into(), value_list(part.to_vec()))]));
            }
        }
        natives.push(Value::Struct(vec![("id".into(), s(&o.id)), ("k".into(), s(&o.key)), ("v".into(), s(&o.version)), ("p".into(), opt_values(Some(&meta)))]));
    }
    for part in chunks.chunks(64) { q("UNWIND $rows AS r CREATE (c:JNativeChunk {id:r.id, observationId:r.o, ordinal:r.n, payload:r.p})", vec![("rows", Value::List(ct.clone(), part.to_vec()))])?; }
    for part in natives.chunks(BATCH) { q("UNWIND $rows AS r CREATE (n:JNative {id:r.id, sourceKey:r.k, version:r.v, payload:r.p})", vec![("rows", Value::List(nt.clone(), part.to_vec()))])?; }
    // Recorded positions.
    let create = format!("UNWIND $rows AS r CREATE (n:JItem {{{}}})", ITEM_FIELDS.split(',').map(|f| format!("{f}:r.{f}")).collect::<Vec<_>>().join(","));
    let rows: Vec<Value> = units.iter().map(|u| item_row(&u.x)).collect();
    for part in rows.chunks(BATCH) { q(&create, vec![("rows", Value::List(item_type(), part.to_vec()))])?; }
    // Carried vector values, one statement per column.
    for (i, (_, col, dims)) in VECTORS.iter().enumerate() {
        let vt = T::Struct { fields: vec![("id".into(), T::String), ("v".into(), T::List { child_type: Box::new(T::Double) })] };
        let rows: Vec<Value> = units.iter().flat_map(|u| u.vectors.iter().filter(|(k, _)| *k == i).map(|(_, v)| Value::Struct(vec![
            ("id".into(), s(&u.id)), ("v".into(), Value::List(T::Double, v.iter().map(|x| Value::Double(*x)).collect()))]))).collect();
        for part in rows.chunks(BATCH) { q(&format!("UNWIND $rows AS r MATCH (n:JItem {{id:r.id}}) SET n.{col}=CAST(r.v AS FLOAT[{dims}])"), vec![("rows", Value::List(vt.clone(), part.to_vec()))])?; }
    }
    // Relations, keyed by the hash of the relation as recorded.
    let rows: Vec<Value> = edges.iter().map(|r| edge_row(r)).collect();
    for part in rows.chunks(BATCH) {
        let n = q("UNWIND $rows AS r MATCH (a:JItem {id:r.s}),(b:JItem {id:r.t}) CREATE (a)-[:JEdge {edgeKey:r.k,predicate:r.p,origin:r.o,qualification:r.q,ordinal:r.n,childKey:r.c,sourceVersion:r.v,data:r.d}]->(b) RETURN count(*)",
            vec![("rows", Value::List(edge_type(), part.to_vec()))])?;
        let made = n.first().and_then(|r| r[0].as_i64()).unwrap_or(0);
        if made != part.len() as i64 { return Err(fault("unqualified_relation", format!("{} of {} relations found no endpoint pair; nothing was imported", part.len() as i64 - made, part.len()))) }
    }
    Ok(())
}
