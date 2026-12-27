//! Admission: universal parser -> native emitter -> touch-0 KP writer, in-process.
//!
//! The existing `jitk-extractor` crate parses and the existing `jitk-native-serialization`
//! crate serializes, linked directly (no adapter subprocess). This module only *emits*
//! the native observation and *writes* touch-0 Knowledge Positions into the established
//! native layout (`universal-0.23.1-typed-v3`): JNative / JNativeChunk / JItem / JEdge /
//! JReceipt. Touch-1 deterministic enrichment (assessment, profiles, vectors, derived
//! edges) is a separate step and is not written here.
//!
//! Spec §3.1: the writer records every available lexical value and name once. Unlike the
//! previous runtime it never blanks `lexical` or Markdown `name` for reference storage.
use lbug::{LogicalType as T, Value};
#[cfg(test)]
use lbug::Database;
use serde_json::{json, Map, Value as J};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};

use crate::db::Db;
use crate::ops::{fault, Done, Fault};
use crate::text::{identity, sha_hex};

/// Parser identity recorded in every observation (unchanged extractor source pin).
pub const PARSER: &str = "jitk-extractor-0.1.0@cf670206e1a99cd830a27d649f2d9fcd03f92c47";
/// Bump when the code that writes observations or KPs changes: held sources are then re-admitted.
pub const WRITER: &str = "2";
const TEXT_OUTPUT_KINDS: &[&str] = &["tree_sitter", "markdown", "text", "rendered_dom"];
pub(crate) fn docling_text(key: &str) -> bool { matches!(Path::new(key).extension().and_then(|e| e.to_str()).map(str::to_ascii_lowercase).as_deref(), Some("md" | "markdown" | "txt")) }
pub(crate) fn is_text_output(kind: &str, docling_text: bool) -> bool {
    TEXT_OUTPUT_KINDS.contains(&kind) || (kind == "docling" && docling_text)
}
const CHUNK_ROWS: usize = 2048;
const BATCH: usize = 2048;
/// Large parameters per statement: every number of a vector and every typed value of an observation is a
/// native value object of some hundred bytes, held several times while the statement runs. At 2048
/// vectors or 64 chunks a 36 KB Word file took 9 GB.
const VECTOR_ROWS: usize = 256;
const PAYLOAD_CHUNKS: usize = 2;

// ---------------------------------------------------------------- canonical JSON

/// Recursively sort object keys (code-point order, as Python `sort_keys` and the
/// standalone adapter's BTreeMap serialization produce).
fn sorted(v: &J) -> J {
    match v {
        J::Object(m) => {
            let b: BTreeMap<&String, J> = m.iter().map(|(k, x)| (k, sorted(x))).collect();
            J::Object(b.into_iter().map(|(k, x)| (k.clone(), x)).collect())
        }
        J::Array(a) => J::Array(a.iter().map(sorted).collect()),
        x => x.clone(),
    }
}
/// `json.dumps(x, ensure_ascii=False, sort_keys=True, separators=(',',':'))`.
pub fn dump(v: &J) -> String { serde_json::to_string(&sorted(v)).expect("json") }
fn sha(s: &str) -> String { sha_hex(s.as_bytes()) }

// ---------------------------------------------------------------- native value crosswalk

fn value_type() -> T {
    T::Struct { fields: vec![("parent".into(), T::Int64), ("field".into(), T::String), ("tag".into(), T::String), ("owner".into(), T::Int64),
        ("text".into(), T::String), ("integer".into(), T::Int64), ("real".into(), T::Double), ("flag".into(), T::Bool)] }
}

/// Source text index for `source_span` references (Python `str.find`, code-point offsets).
pub(crate) struct SourceText { text: String, ascii: bool, char_at: Vec<u32> }
impl SourceText {
    fn new(text: String) -> Self {
        let ascii = text.is_ascii();
        let char_at = if ascii { vec![] } else {
            let mut m = vec![0u32; text.len() + 1];
            let mut c = 0u32;
            for (b, ch) in text.char_indices() { for k in b..b + ch.len_utf8() { m[k] = c } c += 1 }
            m[text.len()] = c; m
        };
        SourceText { text, ascii, char_at }
    }
    /// First occurrence, as a character offset.
    fn find(&self, v: &str) -> Option<usize> {
        self.text.find(v).map(|b| if self.ascii { b } else { self.char_at[b] as usize })
    }
}

/// native_values.encode: preorder typed rows.
pub(crate) fn encode(v: &J, src: Option<&SourceText>) -> Vec<Value> {
    let mut rows: Vec<[Value; 8]> = vec![];
    fn visit(v: &J, parent: i64, field: &str, path: &[String], owner: i64, src: Option<&SourceText>, rows: &mut Vec<[Value; 8]>) {
        let i = rows.len() as i64;
        let (tag, mut text, mut integer, mut real, mut flag);
        text = String::new(); integer = 0i64; real = 0f64; flag = false;
        match v {
            J::Null => tag = "null",
            J::Bool(b) => { tag = "bool"; flag = *b }
            J::Number(n) => {
                if let Some(x) = n.as_i64() { tag = "int"; integer = x }
                else if let Some(x) = n.as_u64() { tag = "bigint"; text = x.to_string() }
                else { tag = "real"; real = n.as_f64().unwrap_or(0.0) }
            }
            J::String(s) => {
                let literal_field = matches!(field, "Text" | "text" | "Code" | "Html" | "InlineHtml" | "payload" | "dest_url" | "title");
                let offset = match src { Some(t) if !s.is_empty() && (s.chars().count() >= 16 || literal_field) => t.find(s), _ => None };
                match offset {
                    Some(o) => { tag = "source_span"; integer = o as i64; real = s.chars().count() as f64 }
                    None => { tag = "string"; text = s.clone() }
                }
            }
            J::Object(_) => tag = "object",
            J::Array(_) => tag = "list",
        }
        rows.push([Value::Int64(parent), Value::String(field.into()), Value::String(tag.into()), Value::Int64(owner),
            Value::String(text), Value::Int64(integer), Value::Double(real), Value::Bool(flag)]);
        match v {
            J::Object(m) => for (k, x) in m {
                let mut p = path.to_vec(); p.push(k.clone());
                let o = if path.len() == 2 && path[0] == "findings" && (k == "explanation" || k == "structured_delta") { i } else { owner };
                visit(x, i, k, &p, o, src, rows)
            },
            J::Array(a) => for (j, x) in a.iter().enumerate() {
                let mut p = path.to_vec(); p.push(j.to_string());
                visit(x, i, "", &p, owner, src, rows)
            },
            _ => {}
        }
    }
    visit(v, -1, "", &[], -1, src, &mut rows);
    let names = ["parent", "field", "tag", "owner", "text", "integer", "real", "flag"];
    rows.into_iter().map(|r| Value::Struct(names.iter().map(|n| n.to_string()).zip(r).collect())).collect()
}
pub(crate) fn value_list(rows: Vec<Value>) -> Value { Value::List(value_type(), rows) }

// ---------------------------------------------------------------- Tree-sitter node columns

const TREE_STR: &[&str] = &["kind", "grammar_name", "field"];
const TREE_U64: &[&str] = &["kind_id", "grammar_id", "native_id", "parse_state", "next_parse_state", "start_byte", "end_byte", "parent", "ordinal", "child_count", "named_child_count", "descendant_count"];
const TREE_BOOL: &[&str] = &["named", "extra", "missing", "error", "has_error", "has_changes"];
const TREE_PTS: &[&str] = &["start_point", "end_point"];
fn tree_fields() -> Vec<(String, T)> {
    TREE_STR.iter().map(|n| (n.to_string(), T::String))
        .chain(TREE_U64.iter().map(|n| (n.to_string(), T::UInt64)))
        .chain(TREE_BOOL.iter().map(|n| (n.to_string(), T::Bool)))
        .chain(TREE_PTS.iter().map(|n| (n.to_string(), T::List { child_type: Box::new(T::UInt64) })))
        .collect()
}
fn tree_keys() -> HashSet<&'static str> { TREE_STR.iter().chain(TREE_U64).chain(TREE_BOOL).chain(TREE_PTS).copied().collect() }
/// One node as the typed TREE struct (field order of native_bulk.TREE_FIELDS).
fn tree_struct(n: &J) -> Result<Value, String> {
    let mut f = vec![];
    for k in TREE_STR { f.push((k.to_string(), n[*k].as_str().map(|s| Value::String(s.into())).unwrap_or(Value::Null(T::String)))) }
    for k in TREE_U64 { f.push((k.to_string(), match &n[*k] { J::Null => Value::Null(T::UInt64), x => Value::UInt64(x.as_u64().ok_or("tree field not u64")?) })) }
    for k in TREE_BOOL { f.push((k.to_string(), match &n[*k] { J::Null => Value::Null(T::Bool), x => Value::Bool(x.as_bool().ok_or("tree field not bool")?) })) }
    for k in TREE_PTS {
        let pts = n[*k].as_array().ok_or("tree point")?.iter().map(|x| x.as_u64().map(Value::UInt64).ok_or("tree point u64")).collect::<Result<Vec<_>, _>>()?;
        f.push((k.to_string(), Value::List(T::UInt64, pts)));
    }
    Ok(Value::Struct(f))
}

// ---------------------------------------------------------------- parse (in-process extractor)

/// One complete native observation: {parser, payload:[{ordinal,kind,payload}], completion, diagnostic},
/// payload values parsed from the serializer's exact wire text with alphabetical keys.
pub struct Observation { rows: Vec<(String, J)>, complete: Result<(), String>, parser: &'static str, temporal: Vec<J>, docling_text_source: bool, parser_key: String }

/// Parser identity of an opaque source: no content parser applies (UKC-19 "opaque binary needs
/// no content parser"); the observation is the extractor's own `unsupported` output.
pub const OPAQUE: &str = "opaque";

/// The extractor's own refusal of a format it has no parser for (not a decode or parse failure).
pub(crate) fn is_unsupported_format(e: &str) -> bool { e.contains("unsupported source format") || e.contains("unsupported extensionless source") }

/// N2: per-source work bound, so one hostile original (JSON nested 200000 arrays deep) cannot
/// hold the owner. Measured (scratch probe, depth 200000): Tree-sitter's own parse takes ~81 ms
/// and extraction+serialization ~1.5 s, so the parser's native bounds (Tree-sitter progress
/// callback / timeout, owned by the pinned extractor) would never fire. The cost is ours:
/// every node's lexical value is its own byte span, so nested spans make the text recorded and
/// hashed grow with depth x size (quadratic). This bound caps the summed span bytes of one
/// source before any record is built. Default 256 MiB; JITK_LADYBUG_MAX_POSITIONED_BYTES overrides.
fn max_positioned_bytes() -> u64 {
    std::env::var("JITK_LADYBUG_MAX_POSITIONED_BYTES").ok().and_then(|v| v.parse().ok()).unwrap_or(256 << 20)
}

/// The typed refusal prefix for a bounded source (scan reports it per source and continues).
pub const LIMIT: &str = "source_limit_exceeded";

/// Summed byte length of every positioned unit (Tree-sitter nodes, Markdown event ranges): the
/// amount of lexical text one admission would record and hash.
fn positioned_bytes(rows: &[(String, J)]) -> u64 {
    let len = |a: &J, b: &J| b.as_u64().unwrap_or(0).saturating_sub(a.as_u64().unwrap_or(0));
    rows.iter().map(|(k, v)| match k.as_str() {
        "tree_sitter" => v["nodes"].as_array().into_iter().flatten().map(|n| len(&n["start_byte"], &n["end_byte"])).sum(),
        "markdown" => v["range"].as_array().filter(|r| r.len() == 2).map_or(0, |r| len(&r[0], &r[1])),
        _ => 0,
    }).sum()
}

/// The name the parser selects a format by. An extensionless remote route that was served as HTML
/// is parsed as HTML; its key and every identity stay as they are. The hint is recorded once, at
/// registration, so a source admitted without one keeps the parser it was admitted with.
pub(crate) fn parser_key(db: &Db, key: &str) -> Result<String, String> {
    if key.starts_with("remote/") && Path::new(key).extension().is_none()
        && db.config(&format!("remote:{key}"))?.is_some_and(|m| m["parser_hint"] == "html") { return Ok(format!("{key}.html")) }
    Ok(key.into())
}

// Receive the extractor's native observations and completion status. Keep parser
// output separate from knowledge construction; tracing observes this boundary.
fn parse(key: &str, raw: &[u8]) -> Result<Observation, String> {
    let _span = tracing::info_span!("parse", source = key).entered();
    let max_bytes = max_positioned_bytes();
    let mut rows = vec![];
    let mut temporal = vec![];
    let docling_text_source = docling_text(key);
    let res = jitk_extractor::extract(Path::new(key), raw, |out| {
        // Bound the native Tree-sitter tree itself (its own node byte ranges, walked with its own
        // cursor) before it is serialized and materialized: stops at the first byte over the bound.
        if let jitk_extractor::NativeOutput::TreeSitter(tree) = &out {
            let (mut c, mut work) = (tree.walk(), 0u64);
            'walk: loop {
                let n = c.node();
                work += (n.end_byte() - n.start_byte()) as u64;
                if work > max_bytes {
                    return Err(std::io::Error::other(format!("{LIMIT}: more than {max_bytes} positioned bytes in the native Tree-sitter tree (deeply nested structure: every nested node records its own span); nothing admitted for this source")).into());
                }
                if c.goto_first_child() || c.goto_next_sibling() { continue }
                // Climb until a next sibling exists; the root ends the walk.
                loop {
                    if !c.goto_parent() { break 'walk }
                    if c.goto_next_sibling() { break }
                }
            }
        }
        let mut native = jitk_native_serialization::payload(&out)?;
        native.sort_all_objects();
        temporal.push(jitk_native_serialization::observed_time()?);
        rows.push((jitk_native_serialization::kind(&out).to_string(), native));
        Ok(())
    });
    let done = match res {
        Ok(d) => d,
        // UKC-17 (requirements.md:30): an unsupported or opaque binary still keeps one source
        // identity with exact position and digest. The extractor itself emits an `unsupported`
        // output before refusing the format; that emitted row is the complete observation, kept
        // exactly as delivered. No text, no invented structure.
        Err(e) if is_unsupported_format(&format!("{e:#}")) && !rows.is_empty() && rows.iter().all(|(k, _)| k == "unsupported") => {
            return Ok(Observation { rows, complete: Ok(()), parser: OPAQUE, temporal, docling_text_source, parser_key: key.into() })
        }
        Err(e) if format!("{e:#}").starts_with(LIMIT) => return Err(format!("{e:#}")),
        Err(e) => return Err(format!("universal extraction failed: {e:#}")),
    };
    // Markdown event ranges nest too (lists, block quotes): the same bound over their native ranges.
    let work = positioned_bytes(&rows);
    if work > max_bytes {
        return Err(format!("{LIMIT}: {work} positioned bytes exceed the per-source work bound of {max_bytes} (deeply nested structure: every nested unit records its own span); nothing admitted for this source"));
    }
    let complete = match done { jitk_extractor::Completion::Complete => Ok(()), jitk_extractor::Completion::Partial(r) => Err(format!("partial extraction: Partial({r:?})")) };
    Ok(Observation { rows, complete, parser: PARSER, temporal, docling_text_source, parser_key: key.into() })
}

/// Lexical text of a whole text source: its exact UTF-8, else the extractor's transcoded text
/// output (UTF-16 with BOM), else the lenient decode text sources always had. Shared by
/// admission and touch 1 so both record the same value.
pub(crate) fn source_text(raw: &[u8], transcoded: Option<&str>) -> String {
    match std::str::from_utf8(raw) { Ok(t) => t.to_string(), Err(_) => transcoded.map(str::to_string).unwrap_or_else(|| String::from_utf8_lossy(raw).into_owned()) }
}

impl Observation {
    /// The supplied observation exactly as the previous emitter persisted it (decoded payloads).
    /// Row keys keep the adapter transport order (kind, ordinal, payload).
    fn supplied(&self) -> J {
        json!({"parser": self.parser, "payload": self.rows.iter().enumerate().map(|(i, (k, p))| json!({"kind": k, "ordinal": i, "payload": p})).collect::<Vec<_>>(),
            "completion": if self.complete.is_ok() { "complete" } else { "partial_or_failed" }, "diagnostic": self.complete.as_ref().err()})
    }
    /// `sha(&dump(&self.supplied()))` without building either: the rows are already key-sorted
    /// (`parse`), so the canonical bytes are streamed into the hash.
    fn digest(&self) -> String {
        use sha2::{Digest, Sha256};
        struct Sink(Sha256);
        impl std::io::Write for Sink {
            fn write(&mut self, b: &[u8]) -> std::io::Result<usize> { self.0.update(b); Ok(b.len()) }
            fn flush(&mut self) -> std::io::Result<()> { Ok(()) }
        }
        let mut out = Sink(Sha256::new());
        let completion = if self.complete.is_ok() { "complete" } else { "partial_or_failed" };
        out.0.update(format!("{{\"completion\":\"{completion}\",\"diagnostic\":{},\"parser\":{},\"payload\":[", json!(self.complete.as_ref().err()), json!(self.parser)));
        for (i, (kind, payload)) in self.rows.iter().enumerate() {
            if i > 0 { out.0.update(b",") }
            out.0.update(format!("{{\"kind\":{},\"ordinal\":{i},\"payload\":", json!(kind)));
            serde_json::to_writer(&mut out, payload).expect("hashing does not fail");
            out.0.update(b"}");
        }
        out.0.update(b"]}");
        hex::encode(out.0.finalize())
    }
    fn has_text(&self) -> bool { self.rows.iter().any(|(k, _)| is_text_output(k, self.docling_text_source)) }
    /// The extractor's transcoded text output, when the original was not UTF-8 (`text` row).
    fn transcoded(&self) -> Option<&str> { self.rows.iter().find(|(k, _)| k == "text").and_then(|(_, v)| v.as_str()) }
    /// Stored/lexical text of the whole source (see `source_text`).
    fn text(&self, raw: &[u8]) -> String { source_text(raw, self.transcoded()) }
    /// native_observations.stable_observation_digest (reference storage).
    fn stable_digest(&self) -> String { self.stable_digest_as(self.parser) }
    /// The stable digest this parse would have had under the parser identity `parser`: admit_one
    /// compares a new pin's output with an observation recorded under an earlier pin, so the
    /// comparison is of native output only, not of the pin string.
    pub(crate) fn stable_digest_as(&self, parser: &str) -> String {
        let mut s = self.supplied();
        s["parser"] = json!(parser);
        for r in s["payload"].as_array_mut().unwrap() {
            if r["kind"] == "tree_sitter" { for n in r["payload"]["nodes"].as_array_mut().into_iter().flatten() { n.as_object_mut().map(|o| o.remove("native_id")); } }
        }
        sha(&dump(&s))
    }
}

// ---------------------------------------------------------------- writer units and records

/// `text`: the parser's own text of a unit whose place in the original may not be known.
struct Unit { key: String, kind: String, name: Option<String>, span: Option<(usize, usize)>, parent: Option<usize>, native: J, text: Option<String> }

/// native_observations.writer_units + Kit.admission_units (source unit first).
// Determine source-backed candidate units for Touch 0. This is writer-side grouping,
// not filtering of the native observation retained by the emitter.
fn units(obs: &Observation, raw: &[u8]) -> Vec<Unit> {
    let mut out = vec![Unit { key: "source".into(), kind: "source".into(), name: None, span: Some((0, raw.len())), parent: None, native: json!({"parser": obs.parser}), text: None }];
    let mut seen_text = false;
    for (seq, (kind, value)) in obs.rows.iter().enumerate() {
        let base = out.len() - 1; // index within writer units (source excluded)
        match kind.as_str() {
            "tree_sitter" => for (i, node) in value["nodes"].as_array().into_iter().flatten().enumerate() {
                out.push(Unit { key: format!("{seq}/node/{i}"), kind: node["kind"].as_str().unwrap_or("").into(), name: None,
                    span: Some((node["start_byte"].as_u64().unwrap_or(0) as usize, node["end_byte"].as_u64().unwrap_or(0) as usize)),
                    parent: node["parent"].as_u64().map(|p| base + p as usize), native: node.clone(), text: None });
            },
            "office_xml" => {
                let idx: HashMap<String, usize> = value["nodes"].as_array().into_iter().flatten().enumerate().map(|(i, n)| (n["id"].to_string(), base + i)).collect();
                for node in value["nodes"].as_array().into_iter().flatten() {
                    out.push(Unit { key: format!("{seq}/xml/{}", node["id"]), kind: "office_xml_node".into(),
                        name: node["tag"].as_str().filter(|s| !s.is_empty()).map(str::to_string), span: None,
                        parent: idx.get(&node["parent"].to_string()).copied(), native: node.clone(), text: None });
                }
            }
            "markdown" => {
                // Byte coordinates only while no transcoded text output precedes this event.
                let span = if seen_text { None } else { value["range"].as_array().map(|r| (r[0].as_u64().unwrap_or(0) as usize, r[1].as_u64().unwrap_or(0) as usize)) };
                let name = value["event"].as_object().and_then(|e| e.get("Text")).and_then(|t| t.as_str()).map(str::to_string);
                out.push(Unit { key: format!("{seq}/event"), kind: "markdown_event".into(), name, span, parent: None, native: value.clone(), text: None });
            }
            // The whole Docling document, then its items (crate::native_text::docling_items) under it.
            "docling" => {
                out.push(Unit { key: format!("{seq}/output"), kind: kind.clone(), name: None, span: None, parent: None, native: value.clone(), text: None });
                let items = crate::native_text::docling_items(&value["document"]);
                // A position is recorded only when the original proves it: the text occurs there exactly
                // once. The bundle's writer applies the same rule (knowledge-writer from_extracted).
                let original = std::str::from_utf8(raw).unwrap_or("");
                let once = |t: &str| { let mut m = original.match_indices(t); match (m.next(), m.next()) { (Some((a, _)), None) => Some((a, a + t.len())), _ => None } };
                let index: HashMap<&str, usize> = items.iter().enumerate().map(|(i, x)| (x.at, base + 1 + i)).collect();
                for x in &items {
                    out.push(Unit { key: crate::native_text::docling_unit(seq, x.at), kind: x.kind.into(), name: crate::native_text::docling_name(x), span: once(&x.text),
                        parent: Some(x.parent.and_then(|p| index.get(p).copied()).unwrap_or(base)), native: x.native.clone(), text: Some(x.text.clone()) });
                }
            }
            _ => out.push(Unit { key: format!("{seq}/output"), kind: kind.clone(), name: None, span: None, parent: None, native: value.clone(), text: None }),
        }
        if kind == "text" { seen_text = true }
    }
    // Native Tree-sitter field 'name' identifies the named node: read its source bytes.
    for i in 1..out.len() {
        if out[i].native.get("field").and_then(|f| f.as_str()) == Some("name") {
            if let (Some(p), Some((a, b))) = (out[i].parent, out[i].span) {
                if b <= raw.len() && a <= b { out[p + 1].name = Some(String::from_utf8_lossy(&raw[a..b]).into_owned()) }
            }
        }
    }
    // Native observations remain losslessly stored. Matched inline/end events
    // are evidence of their enclosing block, not independent knowledge items.
    // Retain Start units (including nested structures) and unmatched events.
    let has = |k: &str| obs.rows.iter().any(|(kind, _)| kind == k);
    let groups = if has("markdown") { crate::enrich::markdown_groups(&obs.supplied()) } else { HashMap::new() };
    let office_groups = if has("office_xml") { crate::native_text::office_groups(&obs.supplied()) } else { HashMap::new() };
    // Expand enclosing block spans from all matched native descendants before
    // dropping event-only units. Preserve native observations unchanged.
    let mut block_spans: HashMap<String, (usize, usize)> = HashMap::new();
    for u in &out {
        if u.kind != "markdown_event" { continue }
        if let Some((a, b)) = u.span {
            if a > b || b > raw.len() { continue }
            let mut key = u.key.as_str();
            loop {
                let span = block_spans.entry(key.to_string()).or_insert((a, b));
                span.0 = span.0.min(a);
                span.1 = span.1.max(b);
                match groups.get(key) {
                    Some(parent) if parent.as_str() != key => key = parent.as_str(),
                    _ => break,
                }
            }
        }
    }
    let mut remap = HashMap::new();
    let mut retained = Vec::new();
    for (old_index, mut u) in out.into_iter().enumerate() {
        // Native syntax tokens and Office formatting/run members remain in
        // the complete observation; publish structural units, not every token.
        let tree_token = u.native.get("named").and_then(J::as_bool) == Some(false)
            && u.native.get("parent").and_then(J::as_u64).is_some()
            && !["error", "missing", "has_error"].iter().any(|k| u.native[*k].as_bool() == Some(true));
        let office_member = u.kind == "office_xml_node"
            && office_groups.contains_key(&u.key)
            && crate::native_text::office_block(&u.native).is_none();
        let markdown_member = u.kind == "markdown_event"
            && u.native["event"].get("Start").is_none() && groups.contains_key(&u.key);
        if tree_token || office_member || markdown_member {
            // Descendants inherit the nearest retained native ancestor.
            if old_index != 0 {
                if let Some(parent) = u.parent.and_then(|p| remap.get(&format!("@{p}")).copied()) {
                    remap.insert(format!("@{}", old_index - 1), parent);
                }
            }
            continue;
        }
        if u.kind == "markdown_event" {
            u.parent = groups.get(&u.key).and_then(|p| remap.get(p).copied());
            if u.native["event"].get("Start").is_some() {
                if let Some(span) = block_spans.get(&u.key) { u.span = Some(*span); }
            }
        } else {
            u.parent = u.parent.and_then(|p| remap.get(&format!("@{p}")).copied());
        }
        if old_index != 0 {
            let new_index = retained.len() - 1;
            remap.insert(format!("@{}", old_index - 1), new_index);
            remap.insert(u.key.clone(), new_index);
        }
        retained.push(u);
    }
    retained
}

/// Byte -> character offsets for span boundaries (only safe boundaries are mapped).
fn char_map(raw: &[u8], boundaries: &HashSet<usize>) -> HashMap<usize, usize> {
    if raw.is_ascii() { return boundaries.iter().map(|b| (*b, *b)).collect() }
    let mut out = HashMap::new();
    if let Ok(s) = std::str::from_utf8(raw) {
        let mut sorted_b: Vec<usize> = boundaries.iter().copied().filter(|b| *b <= raw.len()).collect();
        sorted_b.sort();
        let (mut pos, mut chars) = (0usize, 0usize);
        for b in sorted_b {
            if !s.is_char_boundary(b) { continue }
            chars += s[pos..b].chars().count(); pos = b;
            out.insert(b, chars);
        }
    } else {
        // Malformed bytes: replacement-decoded prefix length; verified against the text below.
        for b in boundaries.iter().filter(|b| **b <= raw.len()) { out.insert(*b, String::from_utf8_lossy(&raw[..*b]).chars().count()); }
    }
    out
}

struct Item { id: String, kind: String, unit: String, span: Option<(usize, usize)>, chars: Option<(usize, usize)>, name: Option<String>, name_ref: bool,
    lexical: Option<String>, vector: Option<Vec<f64>>, span_hash: Option<String>, author: String, machine: String, logical: String, has_link: bool }

fn stable_unit(v: &J) -> J { match v { J::Object(m) if m.contains_key("native_id") => { let mut m = m.clone(); m.remove("native_id"); J::Object(m) } x => x.clone() } }

/// Kit.make_records + the touch-0 evolution hashes + pack() column mapping.
// Construct stable source/version-bound identities and deterministic relationships
// from candidate units. Do not invent unavailable semantic or proximity values.
fn records(authority: &str, key: &str, version: &str, raw: &[u8], obs: &Observation, reference: bool) -> (Vec<Item>, Vec<J>) {
    let us = units(obs, raw);
    let text_bytes = obs.has_text();
    let ids: Vec<String> = us.iter().map(|u| identity(authority, key, version, &u.kind, &u.key)).collect();
    let bounds: HashSet<usize> = us.iter().filter_map(|u| u.span).flat_map(|(a, b)| [a, b]).collect();
    let cmap = char_map(raw, &bounds);
    let full: Vec<char> = if text_bytes { obs.text(raw).chars().collect() } else { vec![] };
    // A transcoded source (UTF-16): its whole-source lexical is the transcoded text, recorded
    // once as the span (0, n) of the stored text rather than the replacement-decoded bytes.
    let transcoded = text_bytes && std::str::from_utf8(raw).is_err() && obs.transcoded().is_some();
    let machine = sha("[]");
    let mut items = vec![];
    for (i, u) in us.iter().enumerate() {
        let body = u.span.and_then(|(a, b)| raw.get(a..b));
        // SDF common-record: unknown values are never invented. No text output or no byte span
        // means lexical is absent (NULL); an empty span of text is genuinely empty text ("").
        let whole = transcoded && u.kind == "source";
        let lex: Option<String> = match body { Some(_) if whole => Some(full.iter().collect()), Some(b) if text_bytes => Some(String::from_utf8_lossy(b).into_owned()), None => u.text.clone(), _ => None };
        let author = sha(&dump(&json!({"kind": u.kind, "values": {"name": u.name, "lexical": lex}, "native": stable_unit(&u.native)})));
        let logical = sha(&dump(&json!([author, machine])));
        // Character span into the stored source text (sourceText kept once per source version), in
        // both storage modes (review F3, OR-02): reference mode no longer repeats overlapping parent
        // and child text literally on every position.
        let chars = if lex.as_deref().map_or(true, str::is_empty) { None } else if whole { Some((0, full.len())) } else {
            u.span.and_then(|(a, b)| Some((*cmap.get(&a)?, *cmap.get(&b)?)))
                .filter(|(a, b)| a <= b && *b <= full.len() && Some(full[*a..*b].iter().collect::<String>()) == lex)
        };
        let name_ref = chars.is_some() && u.name.is_some() && u.name == lex;
        let start = u.native.get("event").and_then(|e| e.get("Start"));
        items.push(Item { id: ids[i].clone(), kind: u.kind.clone(), unit: u.key.clone(), span: u.span, chars,
            name: if name_ref { None } else { u.name.clone() }, name_ref,
            // §3.1: the value is recorded once — as a span into stored text, or literally.
            vector: lex.as_deref().and_then(crate::text::lexical_vector),
            // Reference storage keeps no parser text; the author hash still covers it.
            lexical: if chars.is_some() || (reference && body.is_none()) { None } else { lex },
            span_hash: body.map(sha_hex), author, machine: machine.clone(), logical,
            has_link: start.map_or(false, |s| s.get("Link").is_some()) || (u.text.is_some() && u.native["hyperlink"].is_string()) });
    }
    let mut edges = vec![];
    for (i, u) in us.iter().enumerate().skip(1) {
        let p = u.parent.map_or(0, |x| x + 1);
        edges.push(json!({"subject": ids[p], "target": ids[i], "predicate": "contains", "origin": "native-parser", "qualification": "observed",
            "evidence": {"source_version": version, "child_key": u.key}, "order": i}));
    }
    (items, edges)
}

// ---------------------------------------------------------------- native writes

fn s(v: &str) -> Value { Value::String(v.into()) }
fn opt_s(v: Option<&str>) -> Value { v.map(s).unwrap_or(Value::Null(T::String)) }
fn opt_i(v: Option<usize>) -> Value { v.map(|x| Value::Int64(x as i64)).unwrap_or(Value::Null(T::Int64)) }

/// The shared native write transaction (crate::db::Tx): one commit classification for every
/// write path (native-ingestion.md:48), and no ROLLBACK after an acknowledged commit.
use crate::db::Tx;

/// Reads through either the database or an open transaction (which sees its own uncommitted writes).
trait Reader { fn rq(&self, query: &str, params: Vec<(&str, Value)>) -> Result<Vec<Vec<J>>, String>; }
impl Reader for Db { fn rq(&self, query: &str, params: Vec<(&str, Value)>) -> Result<Vec<Vec<J>>, String> { self.q(query, params) } }
impl Reader for Tx<'_> { fn rq(&self, query: &str, params: Vec<(&str, Value)>) -> Result<Vec<Vec<J>>, String> { self.q(query, params) } }

/// Kit.store_observations for one source. Both storage modes store the complete native parser
/// observation once, as typed chunks (native-typed-v1): contracts/native-ingestion.md:32 "If the
/// scanner supplies ten properties, all ten must reach storage" and "Do not substitute ... original
/// source copies for information lost". Reference mode differs only in what it records about the
/// original: its locator (`url`) and the stable observation digest, so resolve still reads and
/// verifies the original. Rows written before this change (external-reference-v1, no stored
/// observation) keep their reader branch.
// Write native observations using the caller's transaction. The caller acknowledges
// emission by committing before KP publication. The observation contains values
// delivered through OKF; native typed storage does not duplicate the Markdown document.
fn store_observation(tx: &Tx, id: &str, key: &str, version: &str, raw: &[u8], obs: &Observation, reference: Option<&str>) -> Result<(), String> {
    tx.q("MATCH (c:JNativeChunk) WHERE c.observationId=$id DELETE c", vec![("id", s(id))])?;
    tx.q("MATCH (n:JNative {id:$id}) DELETE n", vec![("id", s(id))])?;
    create_observation(tx, id, key, version, raw, obs, reference)
}
/// The insert alone, for an observation the store does not hold. The chunk delete above filters on
/// a column without an index, so it reads the whole chunk table: only a replacement should pay it.
fn create_observation(tx: &Tx, id: &str, key: &str, version: &str, raw: &[u8], obs: &Observation, reference: Option<&str>) -> Result<(), String> {
    let (meta, text) = {
        let text = if obs.has_text() { Some(obs.text(raw)) } else { None };
        let mut supplied = obs.supplied();
        let digest = obs.digest();
        // Tree-sitter nodes with the exact pinned field set move to typed chunk columns.
        let keys = tree_keys();
        let mut trees: Vec<(usize, Vec<J>)> = vec![];
        for r in supplied["payload"].as_array_mut().unwrap() {
            let ordinal = r["ordinal"].as_u64().unwrap() as usize;
            let is_tree = r["kind"] == "tree_sitter";
            let v = &mut r["payload"];
            let movable = is_tree && v.as_object().map_or(false, |o| o.len() == 2 && o.contains_key("nodes") && o.contains_key("ranges"))
                && v["nodes"].as_array().map_or(false, |ns| ns.iter().all(|n| n.as_object().map_or(false, |o| o.len() == keys.len() && o.keys().all(|k| keys.contains(k.as_str())))));
            if movable { trees.push((ordinal, std::mem::take(v["nodes"].as_array_mut().unwrap()))) }
        }
        let src = text.clone().map(SourceText::new);
        let values = encode(&supplied, src.as_ref());
        // Set-based native writes: one UNWIND per batch of chunk rows.
        let mut n = 0;
        let pt = T::Struct { fields: vec![("id".into(), T::String), ("n".into(), T::Int64), ("p".into(), T::List { child_type: Box::new(value_type()) })] };
        let mut values = values.into_iter();
        while values.len() > 0 {
            let mut rows = vec![];
            while values.len() > 0 && rows.len() < PAYLOAD_CHUNKS {
                rows.push(Value::Struct(vec![("id".into(), s(&format!("{id}:{n}"))), ("n".into(), Value::Int64(n as i64)), ("p".into(), value_list(values.by_ref().take(CHUNK_ROWS).collect()))]));
                n += 1;
            }
            tx.q("UNWIND $rows AS r CREATE (c:JNativeChunk {id:r.id, observationId:$o, ordinal:r.n, payload:r.p})", vec![("rows", Value::List(pt.clone(), rows)), ("o", s(id))])?;
        }
        let payload_parts = n;
        let mut tree_chunks = vec![];
        for (ordinal, nodes) in &trees {
            for part in nodes.chunks(CHUNK_ROWS) {
                let structs = part.iter().map(tree_struct).collect::<Result<Vec<_>, _>>()?;
                tree_chunks.push(Value::Struct(vec![("id".into(), s(&format!("{id}:{n}"))), ("n".into(), Value::Int64(n as i64)), ("t".into(), Value::Int64(*ordinal as i64)),
                    ("tn".into(), Value::List(T::Struct { fields: tree_fields() }, structs))]));
                n += 1;
            }
        }
        let tt = T::Struct { fields: vec![("id".into(), T::String), ("n".into(), T::Int64), ("t".into(), T::Int64), ("tn".into(), T::List { child_type: Box::new(T::Struct { fields: tree_fields() }) })] };
        for part in tree_chunks.chunks(PAYLOAD_CHUNKS) {
            tx.q("UNWIND $rows AS r CREATE (c:JNativeChunk {id:r.id, observationId:$o, ordinal:r.n, treeOrdinal:r.t, treeNodes:r.tn})", vec![("rows", Value::List(tt.clone(), part.to_vec())), ("o", s(id))])?;
        }
        let _ = payload_parts;
        // parser: this observation's parser identity (PARSER, or opaque when the extractor has no
        // parser for the format); extractor: the pinned extractor that produced it. A later
        // extractor pin re-admits the source (admit_one's unchanged check).
        let mut meta = json!({"storage": "native-typed-v1", "sha256": digest, "count": n, "parser": obs.parser, "extractor": PARSER,
            "writer": WRITER, "parser_key": obs.parser_key});
        meta["x-temporal"] = json!(obs.temporal);
        // Reference mode: the external locator and stable digest are recorded beside the stored
        // observation (metadata about the original, not a replacement for any supplied value).
        if let Some(url) = reference { meta["url"] = json!(url); meta["stable_sha256"] = json!(obs.stable_digest()); }
        (meta, text)
    };
    tx.q("CREATE (n:JNative {id:$id, sourceKey:$k, version:$v, payload:$p, sourceText:$t})",
        vec![("id", s(id)), ("k", s(key)), ("v", s(version)), ("p", value_list(encode(&meta, None))), ("t", opt_s(text.as_deref()))])?;
    Ok(())
}

fn item_type() -> T {
    let st = |n: &str| (n.to_string(), T::String);
    let i64t = |n: &str| (n.to_string(), T::Int64);
    let bt = |n: &str| (n.to_string(), T::Bool);
    T::Struct { fields: vec![st("id"), st("sourceKey"), st("version"), bt("active"), st("kind"), st("unitKey"), i64t("startByte"), i64t("endByte"),
        i64t("startChar"), i64t("endChar"), bt("nameFromSpan"), st("locationUnit"), st("name"), st("lexical"), st("nativeId"), st("spanHash"),
        st("authorHash"), st("machineHash"), st("logicalHash"), ("touch".into(), T::Int32), bt("hasLink")] }
}
fn item_value(r: &Item, key: &str, version: &str, native_id: &str) -> Value {
    let f = |n: &str, v: Value| (n.to_string(), v);
    Value::Struct(vec![f("id", s(&r.id)), f("sourceKey", s(key)), f("version", s(version)), f("active", Value::Bool(true)), f("kind", s(&r.kind)),
        f("unitKey", s(&r.unit)), f("startByte", opt_i(r.span.map(|x| x.0))), f("endByte", opt_i(r.span.map(|x| x.1))),
        f("startChar", opt_i(r.chars.map(|x| x.0))), f("endChar", opt_i(r.chars.map(|x| x.1))), f("nameFromSpan", Value::Bool(r.name_ref)),
        f("locationUnit", s("utf8-byte")), f("name", opt_s(r.name.as_deref())), f("lexical", opt_s(r.lexical.as_deref())), f("nativeId", s(native_id)),
        f("spanHash", opt_s(r.span_hash.as_deref())), f("authorHash", s(&r.author)), f("machineHash", s(&r.machine)), f("logicalHash", s(&r.logical)),
        f("touch", Value::Int32(0)), f("hasLink", Value::Bool(r.has_link))])
}
const ITEM_FIELDS: &str = "id,sourceKey,version,active,kind,unitKey,startByte,endByte,startChar,endChar,nameFromSpan,locationUnit,name,lexical,nativeId,spanHash,authorHash,machineHash,logicalHash,touch,hasLink";

/// compact_record.pack_edge column values for a native-parser edge.
fn edge_value(e: &J) -> Value {
    let f = |n: &str, v: Value| (n.to_string(), v);
    Value::Struct(vec![f("s", s(e["subject"].as_str().unwrap())), f("t", s(e["target"].as_str().unwrap())), f("k", s(&sha(&dump(e)))),
        f("p", s(e["predicate"].as_str().unwrap())), f("o", s(e["origin"].as_str().unwrap())), f("q", s(e["qualification"].as_str().unwrap())),
        f("n", e["order"].as_i64().map(Value::Int64).unwrap_or(Value::Null(T::Int64))),
        f("c", opt_s(e["evidence"]["child_key"].as_str())), f("v", opt_s(e["evidence"]["source_version"].as_str()))])
}
fn edge_type() -> T {
    T::Struct { fields: ["s", "t", "k", "p", "o", "q"].iter().map(|n| (n.to_string(), T::String))
        .chain([("n".to_string(), T::Int64), ("c".to_string(), T::String), ("v".to_string(), T::String)]).collect() }
}
fn write_edges(tx: &Tx, edges: &[J]) -> Result<(), String> {
    for part in edges.chunks(BATCH) {
        tx.q("UNWIND $rows AS r MATCH (a:JItem {id:r.s}),(b:JItem {id:r.t}) MERGE (a)-[e:JEdge {edgeKey:r.k}]->(b) ON CREATE SET e.predicate=r.p,e.origin=r.o,e.qualification=r.q,e.ordinal=r.n,e.childKey=r.c,e.sourceVersion=r.v",
            vec![("rows", Value::List(edge_type(), part.iter().map(edge_value).collect()))])?;
    }
    Ok(())
}

/// Admission without writes: parse and extract one local original exactly as admit_one would
/// (same parser, same record builder) and report whether it would admit. Used by reset_knowledge
/// to refuse before clearing anything when a selected source would fail (watchdog #18).
pub(crate) fn preflight(db: &Db, key: &str, raw: &[u8]) -> Result<usize, String> {
    let version = format!("sha256:{}", sha_hex(raw));
    let obs = parse(&parser_key(db, key)?, raw)?;
    if let Err(e) = &obs.complete { return Err(format!("universal extraction incomplete: {e}")) }
    let (items, _) = records(&db.authority, key, &version, raw, &obs, false);
    Ok(items.len())
}

/// The extractor identity recorded with a source version's observation (None when the record
/// predates the field, was imported, or is absent): an unchanged original whose observation came
/// from another extractor pin is re-admitted, so a parser change reaches every affected source.
fn recorded_extractor(db: &Db, key: &str, version: &str) -> Result<Option<String>, String> {
    let id = identity(&db.authority, key, version, "native", "source");
    let rows = db.q("MATCH (n:JNative {id:$id}) RETURN n.payload", vec![("id", s(&id))])?;
    let Some(r) = rows.first() else { return Ok(None) };
    let meta = crate::values::decode(&r[0], None).map_err(str::to_string)?;
    Ok(meta["extractor"].as_str().map(str::to_string))
}

/// Canonical JSON of one scanner containment edge (what `dump` yields for it), written directly:
/// the replay proof recomputes one per position.
fn edge_json(subject: &str, target: &str, child_key: &str, version: &str, order: i64) -> String {
    let q = |v: &str| serde_json::to_string(v).unwrap_or_default();
    format!("{{\"evidence\":{{\"child_key\":{},\"source_version\":{}}},\"order\":{order},\"origin\":\"native-parser\",\"predicate\":\"contains\",\"qualification\":\"observed\",\"subject\":{},\"target\":{}}}",
        q(child_key), q(version), q(subject), q(target))
}

/// Prove that the persisted state behind an unchanged receipt is still fit for retrieval.
///
/// A receipt and matching count are only an admission hint: neither proves that the rows, their
/// native observation, or their parser relationships survived intact. This reads only the selected
/// source, writes nothing, and fails `corrupt_record` on any defect that could not be restored
/// without overwriting a position. The one restorable defect (an absent observed containment edge)
/// is returned as the set of uncovered child ids for `replay` to restore from parser evidence.
///
/// Not proved here: the author projection of native parser fields and the stored observation
/// payload digest. Both need a full decode (verify_ladybug / native_observation_ladybug).
/// One source's stored positions and observed containment edges, as verify_unchanged reads them.
#[derive(Default)]
struct Proof { rows: Vec<Vec<J>>, edges: Vec<Vec<J>> }

/// One position's admission-owned columns, the unit of the per-source row digest. Touch, record,
/// machine/logical hashes and vectors are excluded: enrichment owns and rewrites them.
#[allow(clippy::too_many_arguments)]
fn row_line(id: &str, kind: &str, unit: &str, span: [Option<u64>; 2], chars: [Option<u64>; 2], name: Option<&str>, name_ref: bool,
            lexical: Option<&str>, native_id: &str, span_hash: Option<&str>, author: Option<&str>) -> String {
    serde_json::to_string(&(id, kind, unit, span, chars, name, name_ref, lexical, native_id, span_hash, author)).expect("json")
}

fn row_digest(mut lines: Vec<String>) -> String { lines.sort(); sha(&lines.join("\n")) }

fn digest_id(key: &str) -> String { format!("rows:{key}") }

/// The row digest recorded for this source version, if any.
fn stored_digest(db: &impl Reader, key: &str, version: &str) -> Result<Option<String>, String> {
    Ok(db.rq("MATCH (n:JConfig {id:$id}) RETURN n.value", vec![("id", s(&digest_id(key)))])?.first()
        .and_then(|r| crate::values::decode(&r[0], None).ok())
        .filter(|d| d["version"] == json!(version))
        .and_then(|d| d["digest"].as_str().map(str::to_string)))
}

fn proof_digest(rows: &[Vec<J>]) -> String {
    row_digest(rows.iter().map(|r| row_line(r[0].as_str().unwrap_or(""), r[2].as_str().unwrap_or(""), r[3].as_str().unwrap_or(""),
        [r[4].as_u64(), r[5].as_u64()], [r[12].as_u64(), r[13].as_u64()], r[16].as_str(), r[17].as_bool() == Some(true), r[14].as_str(),
        r[6].as_str().unwrap_or(""), r[7].as_str(), r[8].as_str())).collect())
}

fn write_digest(tx: &Tx, key: &str, version: &str, digest: &str) -> Result<(), String> {
    tx.q("MERGE (n:JConfig {id:$id}) SET n.value=$v", vec![("id", s(&digest_id(key))), ("v", value_list(encode(&json!({"version": version, "digest": digest}), None)))])?;
    Ok(())
}

/// The one earlier parser pin in this repository's history. Its identity is part of the source
/// position's author hash.
const PRIOR_PARSER: &str = "jitk-extractor-0.1.0@619967b9df02cf71a56c8697f4e3fab1eccbfaf0";

/// The two author hashes older writers recorded that differ from today's: the source position under
/// the prior parser pin, and a unit with no lexical value hashed as the empty string.
fn earlier_author(u: &Unit, obs: &Observation, raw: &[u8], author: &str) -> bool {
    let (lexical, native) = if u.kind == "source" && u.key == "source" {
        let full = if obs.has_text() && std::str::from_utf8(raw).is_err() && obs.transcoded().is_some() { obs.text(raw).to_string() }
            else { String::from_utf8_lossy(raw).into_owned() };
        (json!(full), json!({"parser": PRIOR_PARSER}))
    } else { (json!(""), stable_unit(&u.native)) };
    sha(&dump(&json!({"kind": u.kind, "values": {"name": u.name, "lexical": lexical}, "native": native}))) == author
}

/// Ids whose stored name or author hash differ from what the parser derives from the original.
/// None when the observation is not complete enough to say.
pub(crate) fn projection_mismatches(authority: &str, key: &str, parse_as: &str, version: &str, raw: &[u8],
                                    rows: &[(String, Option<String>, bool, Option<String>)]) -> Result<Option<Vec<String>>, String> {
    let obs = parse(parse_as, raw)?;
    if obs.complete.is_err() { return Ok(None) }
    let (items, _) = records(authority, key, version, raw, &obs, false);
    let by_id: HashMap<&str, &Item> = items.iter().map(|i| (i.id.as_str(), i)).collect();
    // A name equal to its span is stored as a flag by admission and literally by import_okf: compare
    // what a reader sees, not which of the two forms holds it.
    let full: Vec<char> = if obs.has_text() { obs.text(raw).chars().collect() } else { vec![] };
    let span_name = |i: &Item| i.chars.map(|(a, b)| full[a..b].iter().collect::<String>());
    let parsed_units: HashMap<String, Unit> = units(&obs, raw).into_iter().map(|u| (u.key.clone(), u)).collect();
    Ok(Some(rows.iter().filter(|(id, name, name_ref, author)| by_id.get(id.as_str()).is_some_and(|i| {
        let parsed = if i.name_ref { span_name(i) } else { i.name.clone() };
        let stored = if *name_ref { span_name(i) } else { name.clone() };
        parsed != stored || (*name_ref && !i.name_ref) || author.as_deref().is_some_and(|a| a != i.author && !parsed_units.get(&i.unit).is_some_and(|u| earlier_author(u, &obs, raw, a)))
    })).map(|r| r.0.clone()).collect()))
}

/// Reads the proof inputs for many sources in two queries. Each source-filtered query scans the whole
/// table, so one query per source made an unchanged scan cost sources x table size.
fn load_proofs(db: &impl Reader, keys: &[String]) -> Result<HashMap<String, Proof>, String> {
    let mut out: HashMap<String, Proof> = keys.iter().map(|k| (k.clone(), Proof::default())).collect();
    let param = || Value::List(T::String, keys.iter().map(|k| s(k)).collect());
    for mut row in db.rq("MATCH (n:JItem) WHERE n.active=true AND n.sourceKey IN $k RETURN n.sourceKey,n.id,n.version,n.kind,n.unitKey,n.startByte,n.endByte,n.nativeId,n.spanHash,n.authorHash,n.machineHash,n.logicalHash,n.touch,n.startChar,n.endChar,n.lexical,n.record,n.name,n.nameFromSpan",
        vec![("k", param())])? {
        let key = row.remove(0);
        if let Some(p) = key.as_str().and_then(|k| out.get_mut(k)) { p.rows.push(row) }
    }
    // Deterministic order for the first reported violation.
    for p in out.values_mut() { p.rows.sort_by(|a, b| a[0].as_str().cmp(&b[0].as_str())) }
    for mut edge in db.rq("MATCH (a:JItem)-[e:JEdge]->(b:JItem) WHERE a.active=true AND b.active=true AND e.origin='native-parser' AND e.predicate='contains' AND (a.sourceKey IN $k OR b.sourceKey IN $k) RETURN a.sourceKey,b.sourceKey,a.id,b.id,e.childKey,e.sourceVersion,e.qualification,e.ordinal,e.edgeKey,e.data IS NULL",
        vec![("k", param())])? {
        let ends: Vec<J> = edge.drain(..2).collect();
        // An edge crossing sources is checked (and refused) from both sides.
        if ends[0] != ends[1] { if let Some(p) = ends[1].as_str().and_then(|k| out.get_mut(k)) { p.edges.push(edge.clone()) } }
        if let Some(p) = ends[0].as_str().and_then(|k| out.get_mut(k)) { p.edges.push(edge) }
    }
    Ok(out)
}

/// Batched proof inputs for one scan: receipts give the sources and their sizes, so a batch holds a
/// bounded number of positions. Loading ahead is safe: admitting one source rewrites only its own
/// positions and containment edges, and the writer lock is held.
#[derive(Default)]
struct Proofs { sizes: std::collections::BTreeMap<String, i64>, loaded: HashMap<String, Proof>,
                /// Active positions per (source, version), read once per scan; None outside a scan.
                counts: Option<HashMap<(String, String), i64>> }

const PROOF_BATCH: i64 = 100_000;

impl Proofs {
    fn for_scan(db: &Db) -> Result<Proofs, String> {
        let sizes = db.q("MATCH (r:JReceipt) RETURN r.sourceKey,r.count", vec![])?.into_iter()
            .filter_map(|r| Some((r[0].as_str()?.to_string(), r[1].as_i64().unwrap_or(0)))).collect();
        let counts = db.q("MATCH (n:JItem) WHERE n.active=true RETURN n.sourceKey,n.version,count(n)", vec![])?.into_iter()
            .filter_map(|r| Some(((r[0].as_str()?.to_string(), r[1].as_str()?.to_string()), r[2].as_i64()?))).collect();
        Ok(Proofs { sizes, loaded: HashMap::new(), counts: Some(counts) })
    }
    fn take(&mut self, db: &Db, key: &str) -> Result<Proof, String> {
        if !self.loaded.contains_key(key) {
            let mut keys = vec![key.to_string()];
            let mut total = self.sizes.get(key).copied().unwrap_or(0);
            // Following sources in key order, which is the order a scan visits them.
            for (k, n) in self.sizes.range::<str, _>((std::ops::Bound::Excluded(key), std::ops::Bound::Unbounded)) {
                if total >= PROOF_BATCH || !self.sizes.contains_key(key) { break }
                keys.push(k.clone());
                total += n;
            }
            self.loaded = load_proofs(db, &keys)?;
        }
        Ok(self.loaded.remove(key).unwrap_or_default())
    }
}

fn verify_unchanged(db: &impl Reader, authority: &str, (key, parse_as): (&str, &str), version: &str, raw: &[u8], expected_count: i64,
                    proof: Option<Proof>) -> Result<(HashSet<String>, Option<String>), String> {
    let bad = |what: &str, id: &str| Err(format!("corrupt_record: unchanged {what} ({id})"));
    let native_id = identity(authority, key, version, "native", "source");
    let native = db.rq("MATCH (n:JNative {id:$id}) RETURN n.sourceKey,n.version,n.payload,n.sourceText", vec![("id", s(&native_id))])?;
    let Some(n) = native.first() else { return Err("corrupt_record: unchanged native observation is missing".into()) };
    if n[0].as_str() != Some(key) || n[1].as_str() != Some(version) {
        return Err("corrupt_record: unchanged native observation source/version mismatch".into());
    }
    let meta = crate::values::decode(&n[2], None).map_err(|_| "corrupt_record: unchanged native metadata does not decode")?;
    match meta["storage"].as_str() {
        Some("native-typed-v1") => {
            let count = meta["count"].as_u64().ok_or("corrupt_record: unchanged native chunk count is absent")? as usize;
            let chunks = db.rq("MATCH (c:JNativeChunk) WHERE c.observationId=$id RETURN c.ordinal ORDER BY c.ordinal", vec![("id", s(&native_id))])?;
            if chunks.len() != count || chunks.iter().enumerate().any(|(i, r)| r[0].as_u64() != Some(i as u64)) {
                return Err("corrupt_record: unchanged native chunks are incomplete or non-contiguous".into());
            }
        }
        // Legacy reference rows have no stored chunks. Their recorded stable digest is the
        // integrity boundary; deep verification re-acquires the original through verify/resolve.
        Some("external-reference-v1") if meta["stable_sha256"].as_str().is_some_and(|v| v.len() == 64) => {}
        _ => return Err("corrupt_record: unchanged native storage metadata is unsupported".into()),
    }
    // Stored source text is what character spans resolve against, so for a UTF-8 original it must
    // be the original. (A transcoded original has no byte-comparable text: not compared.)
    let utf8 = std::str::from_utf8(raw).ok();
    let stored_text = n[3].as_str();
    if let (Some(original), Some(stored)) = (utf8, stored_text) {
        if original != stored { return Err("corrupt_record: unchanged stored source text differs from the original".into()) }
    }
    let offsets: Vec<usize> = stored_text.map(|t| t.char_indices().map(|(i, _)| i).chain([t.len()]).collect()).unwrap_or_default();

    let Proof { rows, edges } = match proof {
        Some(p) => p,
        None => load_proofs(db, &[key.to_string()])?.remove(key).unwrap_or_default(),
    };
    if rows.len() as i64 != expected_count {
        return Err(format!("corrupt_record: unchanged receipt count {expected_count} but {} active positions exist", rows.len()));
    }
    // Unchanged admission-owned columns need no row-by-row rehash against the original.
    let computed = proof_digest(&rows);
    let stored = stored_digest(db, key, version)?;
    let proven = stored.as_deref() == Some(computed.as_str());
    // Most positions carry no record, so their expected machine hash is one constant.
    let empty_findings = sha("[]");
    let mut ids = HashSet::new();
    let mut units = HashMap::new();
    let mut sources = 0usize;
    for r in &rows {
        let id = r[0].as_str().unwrap_or("");
        let kind = r[2].as_str().unwrap_or("");
        let unit = r[3].as_str().unwrap_or("");
        if r[1].as_str() != Some(version) || (!proven && id != identity(authority, key, version, kind, unit)) {
            return bad("position identity/version mismatch", id);
        }
        if r[6].as_str() != Some(native_id.as_str()) || r[11].as_i64().is_none() {
            return bad("position lacks its native observation or touch boundary", id);
        }
        let body = if proven { None } else { match (r[4].as_i64(), r[5].as_i64()) {
            (Some(a), Some(b)) if 0 <= a && a <= b && (b as usize) <= raw.len() => {
                let body = &raw[a as usize..b as usize];
                if r[7].as_str() != Some(sha_hex(body).as_str()) { return bad("position span hash mismatch", id) }
                Some(body)
            }
            (None, None) if r[7].is_null() => None,
            _ => return bad("position has invalid span evidence", id),
        } };
        // Lexical values are what retrieval returns: each recorded form must still be its span.
        if let (Some(_), Some(body)) = (utf8, body) {
            let span_text = String::from_utf8_lossy(body);
            if r[14].as_str().is_some_and(|v| !v.is_empty() && v != span_text) { return bad("position lexical value differs from its span", id) }
            if let (Some(a), Some(b)) = (r[12].as_u64(), r[13].as_u64()) {
                let cut = stored_text.and_then(|t| t.get(*offsets.get(a as usize)?..*offsets.get(b as usize)?));
                if cut != Some(span_text.as_ref()) { return bad("position character span differs from its byte span", id) }
            } else if r[14].is_null() && !body.is_empty() && stored_text.is_some() && meta["extractor"] == json!(PARSER) {
                return bad("position lost its lexical value", id);
            }
        }
        // Ownership hashes: machine hash is what the recorded findings imply (enriched positions
        // keep theirs), logical composes author+machine. The profile is conditional: a record that
        // carries none of the three (imported without it) is not corrupt.
        if !(r[8].is_null() && r[9].is_null() && r[10].is_null()) {
            let author = r[8].as_str().filter(|v| v.len() == 64).ok_or_else(|| format!("corrupt_record: unchanged position lacks author hash ({id})"))?;
            let machine = r[9].as_str().unwrap_or("");
            let expected = if r[15].is_null() { None } else { Some(crate::enrich::recorded_machine_hash(&r[15])) };
            // Canonical JSON of two hex digests (the form enrich's Cypher check also uses).
            if machine != expected.as_deref().unwrap_or(&empty_findings) || r[10].as_str() != Some(sha(&format!("[\"{author}\",\"{machine}\"]")).as_str()) {
                return bad("position evolution hash chain mismatch", id);
            }
        }
        if kind == "source" && unit == "source" { sources += 1 }
        ids.insert(id.to_string());
        units.insert(id.to_string(), unit.to_string());
    }
    if sources != 1 { return Err(format!("corrupt_record: unchanged source has {sources} canonical source positions")) }

    let mut targets = HashSet::new();
    for e in &edges {
        let a = e[0].as_str().unwrap_or("");
        let b = e[1].as_str().unwrap_or("");
        let child = e[2].as_str().unwrap_or("");
        // A scanner edge carries no extra data, so its key recomputes from its own columns.
        let key_ok = e[7].as_bool() != Some(true) || match (e[3].as_str(), e[5].as_i64()) {
            (Some(v), Some(order)) => e[6].as_str() == Some(sha(&edge_json(a, b, child, v, order)).as_str()),
            _ => false,
        };
        if !ids.contains(a) || !ids.contains(b) || units.get(b).map(String::as_str) != Some(child)
            || e[3].as_str() != Some(version) || e[4].as_str() != Some("observed")
            || e[5].as_i64().is_none() || !key_ok || !targets.insert(b.to_string())
        {
            return Err("corrupt_record: unchanged native-parser relationship is duplicate, incomplete, or inconsistent".into());
        }
    }
    let missing = rows.iter().filter(|r| !(r[2] == "source" && r[3] == "source"))
        .filter_map(|r| r[0].as_str()).filter(|id| !targets.contains(*id)).map(str::to_string).collect();
    if proven { return Ok((missing, None)) }
    // No matching digest (older receipt, or a row differs): the parser decides, not the stored rows.
    let projected: Vec<_> = rows.iter().map(|r| (r[0].as_str().unwrap_or("").to_string(), r[16].as_str().map(str::to_string),
        r[17].as_bool() == Some(true), r[8].as_str().map(str::to_string))).collect();
    match projection_mismatches(authority, key, parse_as, version, raw, &projected)? {
        Some(bad_ids) if !bad_ids.is_empty() => bad("position name or author hash differs from the parsed original", &bad_ids[0]),
        Some(_) => Ok((missing, Some(computed))),
        None => Ok((missing, None)),
    }
}

/// The replay decision for an unchanged receipt: prove the stored state, and restore observed
/// containment edges that are absent (the previous writer's observed_edge_gaps /
/// repair_observed_edges outcome), deriving them only from this version's parser evidence, in one
/// transaction that is re-proved before COMMIT. Positions are never rewritten. Returns the number
/// of edges restored.
fn replay(db: &Db, key: &str, version: &str, raw: &[u8], count: i64, proof: Proof) -> Result<usize, String> {
    let (missing, digest) = verify_unchanged(db, &db.authority, (key, &parser_key(db, key)?), version, raw, count, Some(proof))?;
    if missing.is_empty() {
        if let Some(d) = digest { let tx = db.begin()?; write_digest(&tx, key, version, &d)?; tx.commit()?; }
        return Ok(0);
    }
    let obs = parse(&parser_key(db, key)?, raw)?;
    obs.complete.as_ref().map_err(|e| format!("corrupt_record: unchanged relationships are missing and cannot be re-derived ({e})"))?;
    let (_, edges) = records(&db.authority, key, version, raw, &obs, false);
    let restore: Vec<J> = edges.into_iter().filter(|e| e["target"].as_str().is_some_and(|t| missing.contains(t))).collect();
    let gap = || format!("corrupt_record: unchanged relationship coverage lacks {} edge(s) that parser evidence cannot restore", missing.len());
    if restore.len() != missing.len() { return Err(gap()) }
    let tx = db.begin()?;
    write_edges(&tx, &restore)?;
    let (left, digest) = verify_unchanged(&tx, &db.authority, (key, &parser_key(db, key)?), version, raw, count, None)?;
    if !left.is_empty() { return Err(gap()) }
    if let Some(d) = digest { write_digest(&tx, key, version, &d)?; }
    tx.commit()?;
    Ok(restore.len())
}
fn unchanged_row(key: &str, count: i64, restored: usize) -> J {
    let mut row = json!({"key": key, "status": "unchanged", "count": count});
    if restored > 0 { row["repaired_relations"] = json!(restored) }
    row
}

/// One source: emit its observation and write its touch-0 KPs in one native transaction.
pub(crate) fn admit_one(db: &Db, key: &str, raw: &[u8], reference: Option<&str>) -> Result<J, String> {
    admit_with(db, key, raw, reference, &mut Proofs::default())
}

/// The recorded extractor is not one of JITK's own pins.
fn another_parser(meta: &J) -> bool { meta["extractor"].as_str().is_some_and(|e| !e.starts_with("jitk-extractor-")) }
/// Whether this version of a source was recorded with a parser JITK's scan does not use.
pub(crate) fn foreign(db: &Db, key: &str, version: &str) -> Result<bool, String> {
    let held = db.q("MATCH (n:JNative {id:$id}) RETURN n.payload", vec![("id", s(&identity(&db.authority, key, version, "native", "source")))])?;
    Ok(match held.first() { Some(r) => another_parser(&crate::values::decode(&r[0], None).map_err(str::to_string)?), None => false })
}

/// admit_one with the proof inputs a scan loads in batches.
fn admit_with(db: &Db, key: &str, raw: &[u8], reference: Option<&str>, _proofs: &mut Proofs) -> Result<J, String> {
    let version = format!("sha256:{}", sha_hex(raw));
    let native_id = identity(&db.authority,key,&version,"native","source");
    if reference.is_some() { return Err("unsupported_operation: reference mode is not available; scan the source in ingest mode".into()) }
    let parser = crate::bundle::check()?;
    let parse_as = parser_key(db, key)?;
    if crate::bundle::omnigraph() { return crate::bundle::to_omnigraph(&crate::bundle::source(&db.authority, key, &parse_as, raw)?) }
    // The receipt commits with the rows it describes, so a receipt for these bytes and a complete
    // observation by this parser under these settings mean the work is done. Damage is maintenance's to find.
    let receipt = db.q("MATCH (r:JReceipt {sourceKey:$k}) RETURN r.version,r.count", vec![("k", s(key))])?;
    let held = db.q("MATCH (n:JNative {id:$id}) RETURN n.payload", vec![("id", s(&native_id))])?;
    if let (Some(r), Some(h)) = (receipt.first().filter(|r| r[0].as_str() == Some(version.as_str())), held.first()) {
        let meta = crate::values::decode(&h[0], None).map_err(str::to_string)?;
        if meta["extractor"] == parser.as_str() && meta["completion"] == "complete" { return Ok(unchanged_row(key, r[1].as_i64().unwrap_or(0), 0)) }
    }
    let source = crate::bundle::source(&db.authority, key, &parse_as, raw)?;
    let n = source.position.num_rows();
    // The observation, its KPs and the retirement of what they replace share one transaction.
    let tx=db.begin()?;
    let live = live_accepted(&tx, key)?;
    let kept = replace(&tx, key, &version, &native_id)?;
    tx.insert(&source, &kept)?;
    let (without_place, current) = restore(&tx, &source, &kept)?;
    // A changed source: its earlier version stops being current in this same transaction.
    let retired = if receipt.first().is_some_and(|r| r[0].as_str() != Some(version.as_str())) {
        crate::maintain::reconcile_versions(&tx, Some(std::slice::from_ref(&key.to_string())))?.pop()
    } else { None };
    let still = live_accepted(&tx, key)?;
    // source_key is the finding position's own source (as in rescan's unresolved_findings); the
    // re-admitted source that retired the endpoint is named in the reason.
    let moved = |id: &J| retired.as_ref().is_some_and(|r| r["rebound"].as_array().into_iter().flatten().any(|m| m["from"] == *id));
    let notes: Vec<J> = live.into_iter().filter(|e| !still.contains(e) && !moved(&e[0]) && !e[0].as_str().is_some_and(|id| current.contains(id))).map(|e| json!({"id": e[0], "source_key": e[3],
        "relation": {"predicate": e[2], "target": e[1]}, "status": "endpoint_inactive",
        "reason": format!("accepted relation endpoint retired by re-admission of changed source {key}; the finding and its relation stay recorded (history), not reattached"),
        "action": "Re-submit the finding against the new position through enrich_ladybug after verifying it still holds."})).collect();
    { let _span=tracing::info_span!("kp_commit",source=key).entered(); tx.commit()?; }
    let mut row = json!({"key":key,"status":"admitted","count":n,"removed":0});
    if !notes.is_empty() { row["unresolved_findings"] = json!(notes) }
    if !without_place.is_empty() { row["superseded_findings"] = json!(without_place) }
    if let Some(r) = retired {
        row["removed"] = r["retired"].clone();
        for (to, from) in [("superseded_findings", "unresolved"), ("rebound_findings", "rebound")] {
            if r[from].as_array().is_some_and(|x| !x.is_empty()) { row[to] = r[from].clone() }
        }
    }
    Ok(row)
}

/// Clears what the database holds of these exact bytes (another parser or other settings), as disposable:
/// touch 0 and 1 are made again. Positions carrying an accepted discovery stay, inactive, and are returned.
fn replace(tx: &Tx, key: &str, version: &str, native_id: &str) -> Result<jitk_ladybug_writer::Kept, String> {
    let p = || vec![("k", s(key)), ("v", s(version))];
    tx.q("MATCH (c:JNativeChunk) WHERE c.observationId=$id DELETE c", vec![("id", s(native_id))])?;
    tx.q("MATCH (n:JNative {id:$id}) DELETE n", vec![("id", s(native_id))])?;
    tx.q("MATCH (r:JReceipt {sourceKey:$k}) DELETE r", vec![("k", s(key))])?;
    tx.q("MATCH (n:JItem) WHERE n.sourceKey=$k AND n.version=$v SET n.active=false", p())?;
    tx.q("MATCH (n:JItem) WHERE n.sourceKey=$k AND n.version=$v AND n.touch<2 AND NOT EXISTS { MATCH (n)-[e:JEdge]-() WHERE e.origin='accepted-discovery' } DETACH DELETE n", p())?;
    // Between kept positions only: every other edge went with its position.
    tx.q("MATCH (n:JItem)-[e:JEdge]->(m:JItem) WHERE n.sourceKey=$k AND n.version=$v AND m.sourceKey=$k AND e.origin IN ['native-parser','deterministic-enrichment'] DELETE e", p())?;
    let text = |v: &J| v.as_str().map(str::to_string);
    Ok(tx.q("MATCH (n:JItem) WHERE n.sourceKey=$k AND n.version=$v RETURN n.id,n.spanHash,n.lexical", p())?.iter()
        .filter_map(|r| Some((text(&r[0])?, (text(&r[1]), text(&r[2]))))).collect())
}

/// Kept positions the parser made again are current again. A finding on any other follows its text, when
/// exactly one new position is that text; the rest stay as history and are returned, so the scan reports them.
/// Second value: the positions whose finding is current again or has moved.
fn restore(tx: &Tx, source: &jitk_knowledge_writer::Source, kept: &jitk_ladybug_writer::Kept) -> Result<(Vec<J>, HashSet<String>), String> {
    let new: HashSet<&str> = source.ids().collect();
    let (again, gone): (Vec<&String>, Vec<&String>) = kept.keys().partition(|id| new.contains(id.as_str()));
    let mut moved: HashMap<String, String> = HashMap::new();
    for id in again {
        tx.q("MATCH (n:JItem {id:$id}) SET n.active=true", vec![("id", s(id))])?;
        crate::maintain::seal(tx, id)?;
        moved.insert(id.clone(), id.clone());
    }
    for id in &gone {
        // `group` is a stretch of text for vectors; the position proper is the document's own node.
        let same = tx.q("MATCH (o:JItem {id:$id}),(n:JItem) WHERE n.sourceKey=o.sourceKey AND n.version=o.version AND n.active=true AND n.spanHash=o.spanHash AND NOT n.kind IN ['source','group'] RETURN n.id", vec![("id", s(id))])?;
        if let [one] = same.as_slice() { moved.insert((*id).clone(), one[0].as_str().unwrap_or("").into()); }
    }
    let (mut left, mut current) = (vec![], HashSet::new());
    for id in kept.keys() {
        let done = match moved.get(id) {
            // Nothing to move is also right when the new position carries the finding already.
            Some(to) => crate::maintain::rebind_one(tx, id, to, &moved)?.is_some() || to == id
                || tx.q("MATCH (n:JItem {id:$id}) RETURN n.touch>=2", vec![("id", s(to))])?.first().is_some_and(|r| r[0] == true),
            None => false,
        };
        if done { current.insert(id.clone()); continue }
        left.extend(tx.q("MATCH (n:JItem {id:$id}) WHERE n.touch>=2 RETURN n.id,n.version,n.touch", vec![("id", s(id))])?.iter()
            .map(|r| json!({"id": r[0], "source_key": source.key, "superseded_version": r[1], "touch": r[2], "reason": "no single position of this parser has the same text"})));
    }
    Ok((left, current))
}

/// A source row for an admission error: an unacknowledged commit is "unknown" (the write may
/// have applied; reconcile before retry), every other error is a known failure.
pub(crate) fn error_row(key: &str, e: String) -> J {
    json!({"key": key, "status": if crate::db::is_uncertain(&e) { "unknown" } else { "failed" }, "error": e})
}

/// Accepted intelligence relations (origin accepted-discovery) touching this source whose two
/// endpoints are both active, as [subject, target, predicate, subject source key]. admit_one reads this before and
/// after a re-admission: a relation that drops out had an endpoint retired. Such relations are
/// history and are never removed (GA1 retires only native-parser and deterministic-enrichment
/// edges); the scan reports each in the `unresolved_findings` shape rescan already uses.
fn live_accepted(tx: &Tx, key: &str) -> Result<Vec<J>, String> {
    let rows = tx.q("MATCH (a:JItem)-[e:JEdge]->(b:JItem) WHERE e.origin='accepted-discovery' AND (a.sourceKey=$k OR b.sourceKey=$k) AND a.active=true AND b.active=true \
        RETURN a.id, b.id, e.predicate, a.sourceKey", vec![("k", s(key))])?;
    Ok(rows.into_iter().map(|r| json!(r)).collect())
}

/// The retired-endpoint notes admit_one put on each source row, collected for the scan receipt.
pub(crate) fn retired_notes(rows: &[J]) -> Vec<J> {
    rows.iter().flat_map(|r| r["unresolved_findings"].as_array().cloned().unwrap_or_default()).collect()
}

/// The touch-0 KP writes of one parsed source, inside the caller's transaction. Returns the positions written.
#[allow(clippy::too_many_arguments)]
// Publish Touch 0 items and their relationships using the existing native schema.
// The caller owns transaction completion; later enrichment remains independent.
fn admit_items(tx: &Tx, authority: &str, key: &str, version: &str, raw: &[u8], obs: &Observation, reference: Option<&str>, native_id: &str) -> Result<usize, String> {
    let (items, edges) = { let _span = tracing::info_span!("kp_construct", source=key).entered(); records(authority, key, version, raw, obs, reference.is_some()) };
    let _span = tracing::info_span!("kp_native_write", source=key).entered();
    // Native identity upsert. Existing accepted discoveries are not overwritten.
    let ty = match item_type() {
        T::Struct { mut fields } => { fields.push(("v".into(), T::List { child_type: Box::new(T::Double) })); T::Struct { fields } },
        _ => unreachable!("item_type is a struct"),
    };
    // The vector is cast once per row, before MERGE: inside ON CREATE SET the engine casts the whole batch for each row.
    let create = format!("UNWIND $rows AS r WITH r, CAST(r.v AS FLOAT[512]) AS v MERGE (n:JItem {{id:r.id}}) ON CREATE SET {},n.vec=v ON MATCH SET n.active=true", ITEM_FIELDS.split(',').skip(1).map(|f| format!("n.{f}=r.{f}")).collect::<Vec<_>>().join(","));
    for part in items.chunks(VECTOR_ROWS) {
        let rows = part.iter().map(|r| {
            let Value::Struct(mut fields) = item_value(r,key,version,native_id) else { unreachable!("item_value is a struct") };
            let v = r.vector.as_ref().map(|v| Value::List(T::Double, v.iter().copied().map(Value::Double).collect()))
                .unwrap_or(Value::Null(T::List { child_type: Box::new(T::Double) }));
            fields.push(("v".into(), v));
            Value::Struct(fields)
        }).collect();
        tx.q(&create, vec![("rows", Value::List(ty.clone(), rows))])?;
    }

    write_edges(tx, &edges)?;
    // Current source inventory metadata, consumed by independent maintenance.
    tx.q("MERGE (r:JReceipt {sourceKey:$k}) SET r.version=$v,r.count=$n", vec![("k", s(key)), ("v", s(version)), ("n", Value::Int64(items.len() as i64))])?;
    Ok(items.len())
}

// ---------------------------------------------------------------- observed cross-source links

/// Kit.observed_link: a relative Markdown link to an admitted local source.
fn link_target(root: &Path, key: &str, href: &str) -> Option<String> {
    if href.is_empty() || href.contains("://") || href.starts_with('#') { return None }
    let rel = Path::new(key).parent().unwrap_or(Path::new("")).join(href.split('#').next().unwrap_or(""));
    let p = normalize(&root.join(rel));
    p.strip_prefix(root).ok().map(|x| x.to_string_lossy().replace('\\', "/"))
}
fn normalize(p: &Path) -> PathBuf {
    let p = p.canonicalize().unwrap_or_else(|_| p.to_path_buf());
    let mut out = PathBuf::new();
    for c in p.components() { match c { std::path::Component::ParentDir => { out.pop(); } std::path::Component::CurDir => {} x => out.push(x) } }
    out
}

/// Kit.link_sources restricted to the sources admitted by this request; targets are resolved
/// against recorded receipts (no re-reading or hashing of unrelated originals, spec §3.5).
/// `scoped`: only links from `keys`, plus links other sources had to a version of `keys` that was
/// replaced; the whole-database state record is neither used nor written. Returns the links written.
pub(crate) fn link_admitted(db: &Db, root: &Path, keys: &[String], scoped: bool) -> Result<usize, String> {
    crate::ops::injected("observed_links")?;
    if keys.is_empty() { return Ok(0) }
    const STALE: &str = "MATCH (a:JItem)-[e:JEdge]->(b:JItem) WHERE e.origin='native-parser' AND e.predicate='links_to' AND a.active<>b.active";
    let live = |tx: &Tx| tx.q("MATCH (a:JItem)-[e:JEdge]->(b:JItem) WHERE e.origin='native-parser' AND e.predicate='links_to' AND e.qualification='observed' AND a.active=true AND b.active=true RETURN e.edgeKey", vec![])
        .map(|rows| rows.into_iter().filter_map(|r| r[0].as_str().map(str::to_string)).collect::<HashSet<_>>());
    if scoped {
        let list = |k: &[String]| Value::List(T::String, k.iter().map(|x| s(x)).collect());
        let tx = db.begin()?;
        let mut from = keys.to_vec();
        from.extend(tx.q(&format!("{STALE} AND a.active=true AND b.sourceKey IN $k AND NOT a.sourceKey IN $k RETURN DISTINCT a.sourceKey"), vec![("k", list(keys))])?
            .into_iter().filter_map(|r| r[0].as_str().map(str::to_string)));
        let stale = tx.q(&format!("{STALE} AND (a.sourceKey IN $k OR b.sourceKey IN $k) RETURN count(e)"), vec![("k", list(keys))])?[0][0].as_i64().unwrap_or(0);
        if stale > 0 { tx.q(&format!("{STALE} AND (a.sourceKey IN $k OR b.sourceKey IN $k) DELETE e"), vec![("k", list(keys))])?; }
        let had = live(&tx)?;
        let (updates, mut edges) = link_plan(&tx, &db.authority, root, &from, true)?;
        edges.retain(|e| !had.contains(&sha(&dump(e))));
        // Nothing to write: a repeat over an unchanged selection leaves the store as it is.
        if edges.is_empty() && stale == 0 { return Ok(0) }
        link_write(&tx, &updates, &edges)?;
        tx.commit()?;
        return Ok(edges.len())
    }
    // Planning decodes every linking source's observation. When everything it reads and writes is as
    // the last completed pass left it, that pass's result still holds.
    let before = link_state(db, root)?;
    let stored = db.rq("MATCH (n:JConfig {id:'links'}) RETURN n.value", vec![])?.first().and_then(|r| crate::values::decode(&r[0], None).ok());
    if stored.is_some_and(|s| s["state"] == json!(before)) { return Ok(0) }
    let tx = db.begin()?;
    let had = live(&tx)?;
    tx.q(&format!("{STALE} DELETE e"), vec![])?;
    let (updates, edges) = link_plan(&tx, &db.authority, root, keys, false)?;
    link_write(&tx, &updates, &edges)?;
    // Read inside the transaction, so the state recorded is the one this pass commits.
    let state = link_state(&tx, root)?;
    tx.q("MERGE (n:JConfig {id:'links'}) SET n.value=$v", vec![("v", value_list(encode(&json!({"state": state, "edges": edges.len()}), None)))])?;
    tx.commit()?;
    Ok(edges.iter().filter(|e| !had.contains(&sha(&dump(e)))).count())
}

/// Fingerprint of what link planning reads (parser pin, root, admitted versions, linking positions)
/// and writes (their records and the observed link edges).
fn link_state(db: &impl Reader, root: &Path) -> Result<String, String> {
    let mut parts = vec![PARSER.to_string(), root.display().to_string()];
    for q in ["MATCH (r:JReceipt) RETURN r.sourceKey,r.version",
              "MATCH (n:JItem) WHERE n.active=true AND n.hasLink=true RETURN n.id,n.version,n.unitKey,n.nativeId,n.record",
              "MATCH (a:JItem)-[e:JEdge]->(b:JItem) WHERE e.origin='native-parser' AND e.predicate='links_to' RETURN a.id,b.id,e.edgeKey,e.qualification,e.sourceVersion,e.data"] {
        let mut rows: Vec<String> = db.rq(q, vec![])?.into_iter().map(|r| serde_json::to_string(&r).expect("json")).collect();
        rows.sort();
        parts.push(rows.len().to_string());
        parts.extend(rows);
    }
    Ok(sha(&parts.join("\n")))
}

type LinkPlan = (Vec<(String, J)>, Vec<J>);

/// Observed links of the given sources, read through `r` (the database or an open transaction).
/// `only`: links from `keys` alone; otherwise links from every admitted source.
fn link_plan(r: &impl Reader, authority: &str, root: &Path, keys: &[String], only: bool) -> Result<LinkPlan, String> {
    if keys.is_empty() { return Ok((vec![], vec![])) }
    let db = r;
    let roots: HashMap<String, String> = db.rq("MATCH (r:JReceipt) RETURN r.sourceKey,r.version", vec![])?.into_iter()
        .filter_map(|r| Some((r[0].as_str()?.to_string(), r[1].as_str()?.to_string())))
        .filter(|(k, _)| !k.starts_with("remote/"))
        .map(|(k, v)| { let id = identity(authority, &k, &v, "source", "source"); (k, id) }).collect();
    // Linked events only (ids and coordinates): the source text is not repeated per row. Before,
    // every row carried its whole source text, which filled the native buffer pool on a
    // 146-file Markdown corpus at 256 MB (LESSONS:51-52: bound transient allocation).
    let rows = db.rq("MATCH (n:JItem) WHERE n.active=true AND n.hasLink=true RETURN n.id,n.sourceKey,n.version,n.unitKey,n.nativeId,n.record ORDER BY n.sourceKey,n.version", vec![])?;
    let rows: Vec<Vec<J>> = if only { rows.into_iter().filter(|r| r[1].as_str().is_some_and(|k| keys.iter().any(|x| x == k))).collect() } else { rows };
    // Keys that still have an edge. A re-admitted link target retires the old edge; its key must
    // not stay on the record (the previous writer removed obsolete link relations).
    let linked: Vec<Value> = rows.iter().filter_map(|r| r[0].as_str()).map(s).collect();
    let live: HashSet<(String, String)> = if linked.is_empty() { HashSet::new() } else {
        db.rq("MATCH (a:JItem)-[e:JEdge]->() WHERE a.id IN $ids RETURN a.id,e.edgeKey", vec![("ids", Value::List(T::String, linked))])?.into_iter()
            .filter_map(|r| Some((r[0].as_str()?.to_string(), r[1].as_str()?.to_string()))).collect()
    };
    let mut edges = vec![]; let mut updates = vec![];
    // Rows are ordered by source. Observations are loaded for a few sources at a time, decoded on as
    // many threads, then dropped before the next group (bounded memory, as before, times the group).
    let groups: Vec<&[Vec<J>]> = rows.chunk_by(|a, b| a[1] == b[1] && a[2] == b[2]).collect();
    let width = std::thread::available_parallelism().map_or(1, |n| n.get()).min(4);
    for batch in groups.chunks(width) {
        let mut loaded = vec![];
        for g in batch {
            let (key, version, native) = (g[0][1].as_str().unwrap_or(""), g[0][2].as_str().unwrap_or(""), g[0][4].as_str().unwrap_or(""));
            let text = db.rq("MATCH (s:JNative {id:$id}) RETURN s.sourceText", vec![("id", s(native))])?
                .first().and_then(|t| t[0].as_str().map(str::to_string));
            loaded.push((observation_parts(db, authority, key, version)?, text));
        }
        let decoded: Vec<Result<J, String>> = std::thread::scope(|scope| {
            let jobs: Vec<_> = loaded.into_iter().map(|(parts, text)| scope.spawn(move ||
                crate::values::decode(&J::Array(parts), text.as_deref()).map_err(str::to_string))).collect();
            jobs.into_iter().map(|j| j.join().unwrap_or_else(|_| Err("observation decode failed".into()))).collect()
        });
        for (g, obs) in batch.iter().zip(decoded) {
            let obs = obs?;
            for r in *g {
                let (id, key, version, unit) = (r[0].as_str().unwrap_or(""), r[1].as_str().unwrap_or(""), r[2].as_str().unwrap_or(""), r[3].as_str().unwrap_or(""));
                // The event's native dest_url, read from the recorded observation chunk rows.
                // A Docling item states its own link; a node of the universal bundle's document can state several.
                let at = |seq: usize, path: String| obs["payload"][seq]["payload"].pointer(&path);
                let hrefs: Vec<&str> = if let Some(i) = unit.strip_prefix("node/") {
                    at(0, format!("/document/nodes/{i}/annotations")).and_then(J::as_array).into_iter().flatten().filter_map(|a| a["kind"]["url"].as_str()).collect()
                } else {
                    let Some(seq) = unit.split('/').next().and_then(|x| x.parse().ok()) else { continue };
                    at(seq, unit.split_once("/docling/").map_or("/event/Start/Link/dest_url".into(), |(_, i)| format!("/document/{i}/hyperlink"))).and_then(J::as_str).into_iter().collect()
                };
                let mut keys: Vec<String> = vec![];
                for href in hrefs {
                    let Some(target) = link_target(root, key, href).and_then(|t| roots.get(&t)) else { continue };
                    let e = json!({"subject": id, "target": target, "predicate": "links_to", "origin": "native-parser", "qualification": "observed",
                        "evidence": {"href": href, "source_version": version}});
                    let k = sha(&dump(&e));
                    if !keys.contains(&k) { keys.push(k); edges.push(e); }
                }
                if keys.is_empty() { continue }
                // Preserve existing findings and proximity when an earlier identity is reactivated.
                let mut ext = if r[5].is_null() { json!({"proximity": {"status": "unknown"}, "findings": [], "relation_keys": []}) } else { crate::values::decode(&r[5], None).map_err(str::to_string)? };
                let relation_keys = ext["relation_keys"].as_array_mut().ok_or("invalid relation_keys in existing record")?;
                relation_keys.retain(|v| v.as_str().is_some_and(|v| keys.iter().any(|k| k == v) || live.contains(&(id.to_string(), v.to_string()))));
                for k in keys { if !relation_keys.iter().any(|v| v.as_str() == Some(k.as_str())) { relation_keys.push(json!(k)); } }
                updates.push((id.to_string(), ext));
            }
        }
    }
    Ok((updates, edges))
}

fn link_write(tx: &Tx, updates: &[(String, J)], edges: &[J]) -> Result<(), String> {
    if edges.is_empty() { return Ok(()) }
    let ut = T::Struct { fields: vec![("id".into(), T::String), ("r".into(), T::List { child_type: Box::new(value_type()) })] };
    let urows: Vec<Value> = updates.iter().map(|(id, ext)| Value::Struct(vec![("id".into(), s(id)), ("r".into(), value_list(encode(ext, None)))])).collect();
    for part in urows.chunks(BATCH) { tx.q("UNWIND $rows AS x MATCH (n:JItem {id:x.id}) SET n.record=x.r", vec![("rows", Value::List(ut.clone(), part.to_vec()))])?; }
    let et = T::Struct { fields: vec![("s".into(), T::String), ("t".into(), T::String), ("k".into(), T::String), ("v".into(), T::String), ("d".into(), T::List { child_type: Box::new(value_type()) })] };
    let erows: Vec<Value> = edges.iter().map(|e| Value::Struct(vec![("s".into(), s(e["subject"].as_str().unwrap())), ("t".into(), s(e["target"].as_str().unwrap())),
        ("k".into(), s(&sha(&dump(e)))), ("v".into(), s(e["evidence"]["source_version"].as_str().unwrap())),
        ("d".into(), value_list(encode(&json!({"evidence": {"href": e["evidence"]["href"]}}), None)))])).collect();
    for part in erows.chunks(BATCH) {
        tx.q("UNWIND $rows AS x MATCH (a:JItem {id:x.s}),(b:JItem {id:x.t}) MERGE (a)-[e:JEdge {edgeKey:x.k}]->(b) SET e.predicate='links_to',e.origin='native-parser',e.qualification='observed',e.sourceVersion=x.v,e.data=x.d",
            vec![("rows", Value::List(et.clone(), part.to_vec()))])?;
    }
    Ok(())
}

/// The stored observation of one source version, decoded from its chunk rows (link_plan reads
/// each source once and looks up every Link Start event's dest_url in it).
fn observation_parts(db: &impl Reader, authority: &str, key: &str, version: &str) -> Result<Vec<J>, String> {
    let oid = identity(authority, key, version, "native", "source");
    let parts = db.rq("MATCH (c:JNativeChunk) WHERE c.observationId=$o AND c.payload IS NOT NULL RETURN c.payload ORDER BY c.ordinal", vec![("o", s(&oid))])?;
    Ok(parts.into_iter().flat_map(|r| r[0].as_array().cloned().unwrap_or_default()).collect())
}

/// Query function bound to one open transaction (lets a caller's own staged reads and writes join it).
pub(crate) type TxQuery<'a> = &'a dyn Fn(&str, Vec<(&str, Value)>) -> Result<Vec<Vec<J>>, String>;

/// reset_knowledge's destructive part in ONE native transaction (watchdog #19): `pre` (the
/// caller's capture and clear), re-admission of every selected local original (ingest mode,
/// exactly as scan admits local sources: `admit_one(.., None)`), the observed links, then `post`
/// (the caller's reattachment). Any failure (read, parse, extraction, write, link, reattach)
/// returns Err and the dropped transaction rolls everything back, the clear included: no
/// destructive partial rebuild is ever published.
pub(crate) fn rebuild(db: &Db, root: Option<&Path>, originals: &[crate::reset::Original], pre: &mut dyn FnMut(TxQuery) -> Result<J, String>,
                      post: &mut dyn FnMut(TxQuery) -> Result<J, String>) -> Result<(J, J, J), String> {
    let tx = db.begin()?;
    let q = |query: &str, params: Vec<(&str, Value)>| tx.q(query, params);
    let before = pre(&q)?;
    let mut sources = vec![]; let mut admitted = 0usize;
    // Originals were read before the transaction (reset::originals).
    crate::bundle::check()?;
    if crate::bundle::omnigraph() { return Err("unsupported_operation: reset rebuilds this Ladybug database, and JITK_STORAGE sends scans to OmniGraph".into()) }
    for (key, raw, reference) in originals {
        if reference.is_some() { return Err(format!("{key}: unsupported_operation: reference mode is not available")) }
        let version = format!("sha256:{}", sha_hex(raw));
        let source = crate::bundle::source(&db.authority, key, &parser_key(db, key)?, raw).map_err(|e| format!("{key}: {e}"))?;
        let kept = replace(&tx, key, &version, &identity(&db.authority, key, &version, "native", "source"))?;
        tx.insert(&source, &kept)?;
        restore(&tx, &source, &kept)?;
        let n = source.position.num_rows();
        admitted += n;
        sources.push(json!({"key": key, "status": "admitted", "count": n}));
    }
    // Observed links are materialized for local sources (remote cross-document links are not, as in scan).
    let local: Vec<String> = originals.iter().map(|o| o.0.clone()).filter(|k| !k.starts_with("remote/")).collect();
    let (updates, edges) = match root { Some(r) => link_plan(&tx, &db.authority, r, &local, false)?, None => (vec![], vec![]) };
    link_write(&tx, &updates, &edges)?;
    let after = post(&q)?;
    tx.commit()?;
    Ok((before, json!({"sources": sources, "sources_completed": originals.len(), "admitted": admitted, "observed_links": edges.len(), "failures": [],
        "transaction": "one native transaction: capture, clear, re-admission, links and reattachment"}), after))
}

// ---------------------------------------------------------------- public operation

pub(crate) fn bound_root(db: &Db) -> Result<PathBuf, Fault> {
    let scope = db.config("scope").map_err(|e| fault("native_error", e))?.ok_or_else(|| fault("invalid_scope", "Database has no native scope binding"))?;
    PathBuf::from(scope["root"].as_str().ok_or_else(|| fault("invalid_scope", "Scope binding lacks a root"))?).canonicalize().map_err(|_| fault("source_inaccessible", "Bound source root is unavailable"))
}

/// Where each explicit local selection points now; an alias can be retargeted while a scan waits.
pub(crate) fn selected_targets(db: &Db, a: &J) -> Vec<Option<PathBuf>> {
    let Ok(root) = bound_root(db) else { return vec![] };
    a["sources"].as_array().into_iter().flatten().filter_map(J::as_str).filter(|s| !crate::resolve::is_remote(s))
        .map(|s| s.strip_prefix("file://").unwrap_or(s))
        .map(|s| if Path::new(s).is_absolute() { PathBuf::from(s) } else { root.join(s) }.canonicalize().ok()).collect()
}

/// Kit.files: regular files below a selection, sorted, no symlinks, no .git.
fn files(root: &Path, p: &Path) -> Vec<PathBuf> {
    if p.is_file() { return vec![p.to_path_buf()] }
    let mut out = vec![];
    let mut stack = vec![p.to_path_buf()];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
            let path = e.path();
            let Ok(ft) = e.file_type() else { continue };
            if ft.is_symlink() { continue }
            if path.strip_prefix(root).map_or(true, |r| r.components().any(|c| c.as_os_str() == ".git")) { continue }
            if ft.is_dir() { stack.push(path) } else if ft.is_file() { out.push(path) }
        }
    }
    out.sort();
    out
}

/// scan_ladybug for local sources (Touch 0 admission).
pub fn scan(db: &Db, a: &J) -> Done {
    let selections: Vec<String> = a["sources"].as_array().map(|x| x.iter().filter_map(|v| v.as_str().map(str::to_string)).collect()).unwrap_or_else(|| vec![".".into()]);
    // Explicit remote sources (ingest or reference mode): crate::remote, same admission writer.
    // Any other scheme goes the same way and gets the generic login hand-off.
    if selections.iter().any(|x| crate::resolve::is_remote(x)) { return crate::remote::scan(db, a, &selections) }
    if a["source_mode"] == "reference" { return Err(fault("invalid_input", "Reference mode requires explicit remote sources")) }
    let root = bound_root(db)?;
    let (mut keys, mut dirs) = (vec![], vec![]);
    for sel in &selections {
        let sel = sel.strip_prefix("file://").unwrap_or(sel);
        let p = if Path::new(sel).is_absolute() { PathBuf::from(sel) } else { root.join(sel) };
        let p = p.canonicalize().map_err(|_| fault("source_inaccessible", "Selected source is absent"))?;
        let rel = p.strip_prefix(&root).map_err(|_| fault("invalid_scope", format!("Source escapes bound project: {} is outside this database's source root {}. Place the file under that root, or create a database for its folder with native_create_database_ladybug {{name, root: <folder>, confirm: true}}", p.display(), root.display())))?;
        let key = if rel.as_os_str().is_empty() { ".".to_string() } else { rel.to_string_lossy().replace('\\', "/") };
        if keys.contains(&key) { return Err(fault("invalid_input", "Duplicate source locator")) }
        if p.is_dir() && key != "." { dirs.push(key.clone()) }
        keys.push(key);
    }
    if keys.iter().any(|k| dirs.iter().any(|d| d != k && (k.starts_with(&format!("{d}/")) || d == "."))) || (keys.len() > 1 && keys.iter().any(|k| k == ".")) {
        return Err(fault("invalid_input", "Overlapping source selections"));
    }
    let mut rows = vec![];
    let mut admitted_keys = vec![];
    let mut proofs = Proofs::default();
    for key in &keys {
        let sel = if key == "." { root.clone() } else { root.join(key) };
        // The store's own files are never sources, even when the source root contains the database.
        let own = db.path.canonicalize().unwrap_or_else(|_| db.path.clone()).into_os_string();
        // Exactly the database and the engine's sidecars (lock, wal, shadow, tmp); a sibling source that
        // merely shares the prefix is still a source.
        let is_own = |p: &Path| p.as_os_str().as_encoded_bytes().strip_prefix(own.as_encoded_bytes()).is_some_and(|rest| rest.is_empty()
            || [".lock", ".wal", ".shadow", ".tmp"].iter().any(|s| rest.strip_prefix(s.as_bytes()).is_some_and(|more| more.is_empty() || more[0] == b'.')));
        for p in files(&root, &sel).into_iter().filter(|p| !is_own(p)) {
            let k = p.strip_prefix(&root).unwrap().to_string_lossy().replace('\\', "/");
            let r = match std::fs::read(&p) {
                // Stopped by the caller or by shutdown: sources already admitted stay, the rest is named.
                _ if crate::touch1::stopping() => json!({"key": k, "status": "failed", "error": "cancelled: a stop was requested before this source was admitted"}),
                // A local file whose key is a registered remote source would replace that source.
                _ if k.starts_with("remote/") && db.config(&format!("remote:{k}")).map_err(|e| fault("native_error", e))?.is_some() =>
                    json!({"key": k, "status": "failed", "error": "version_conflict: this key is a registered remote source; a local file never replaces it"}),
                Ok(raw) => admit_with(db, &k, &raw, None, &mut proofs).unwrap_or_else(|e| error_row(&k, e)),
                Err(e) => json!({"key": k, "status": "failed", "error": e.to_string()}),
            };
            if r["status"] == "admitted" || r["status"] == "unchanged" { admitted_keys.push(k.clone()) }
            rows.push(r);
        }
    }
    // Sources are committed one by one above. A failure in a later step must not turn the run
    // into `failed` with no receipt: the receipt reports what was committed, and the failed step
    // is a failure entry that makes the outcome partial (never report failed after work committed).
    let step_failures: Vec<J> = vec![];
    // Observed cross-source link reconciliation is owned by maintenance.
    let links = 0usize;
    // `removed` comes from each admission's own transaction (Admitted.removed): no count is read
    // back after the commits (native-ingestion.md:48).
    let mut failures: Vec<J> = rows.iter().filter(|r| r["status"] == "failed" || r["status"] == "unknown").cloned().collect();
    failures.extend(step_failures);
    let unknown = failures.iter().any(|f| f["status"] == "unknown");
    let admitted: i64 = rows.iter().filter(|r| r["status"] == "admitted").map(|r| r["count"].as_i64().unwrap_or(0)).sum();
    let emitted = rows.iter().filter(|r| r["status"] == "admitted").count();
    let removed: i64 = rows.iter().filter(|r| r["status"] == "admitted").map(|r| r["removed"].as_i64().unwrap_or(0)).sum();
    let mut receipt = Map::new();
    for (k, v) in [("emitted", json!(emitted)), ("admitted", json!(admitted)), ("sources_completed", json!(rows.iter().filter(|r| r["status"] != "failed" && r["status"] != "unknown").count())),
        ("failures", json!(failures)), ("sources", json!(rows)), ("changed", json!(emitted)),
        ("unchanged", json!(rows.iter().filter(|r| r["status"] == "unchanged").count())), ("removed", json!(removed)),
        ("completion", json!(failures.is_empty())), ("observed_links", json!(links))] { receipt.insert(k.into(), v); }
    // Accepted findings whose endpoint this scan retired (admit_one notes them per source).
    let retired = retired_notes(&rows);
    let unresolved = !retired.is_empty();
    if unresolved { receipt.insert("unresolved_findings".into(), json!(retired)); }
    // Outcome rule shared by scan, remote scan and rescan: a non-empty `unresolved_findings` makes a
    // run that would be completed/no_op `partial`. Unreconciled accepted findings are unfinished
    // source-change work (docs/operational-mcp-template.md:77-78 "Reconcile accepted findings on
    // verified evidence" / "Do not label partially completed work successful"; contracts/
    // mcp-operations.md:75 "Return explicit partial/unknown state, never fabricate successful data").
    // An unacknowledged write makes the whole result unknown (mcp-operations.md:13 "An uncertain
    // mutation requires reconciliation before retry"; :75 `unknown_outcome`); the receipt still
    // reports every acknowledged source.
    let outcome = if unknown { "unknown" } else if !failures.is_empty() || unresolved { "partial" } else if admitted == 0 && removed == 0 { "no_op" } else { "completed" };
    Ok((outcome, json!({"receipt": receipt})))
}

#[cfg(test)]
#[path = "writer_acceptance.rs"]
mod acceptance;

#[cfg(test)]
mod tests {
    use super::*;
    use lbug::Connection;
    #[test]
    // Exercise real parser, native storage and writer stages with a unique source marker.
    // Verify native digest and active KP linkage in an isolated database. This is not
    // a public MCP retrieval test or proof of every individual position field.
    fn breadcrumb_docling_to_native_to_kp() {
        let _ = tracing_subscriber::fmt().with_env_filter(tracing_subscriber::EnvFilter::from_default_env()).with_test_writer().with_span_events(tracing_subscriber::fmt::format::FmtSpan::NEW | tracing_subscriber::fmt::format::FmtSpan::CLOSE).try_init();
        let dir = std::env::temp_dir().join(format!("jitk-breadcrumb-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("breadcrumb.lbdb");
        { let d = Database::new(&path, lbug::SystemConfig::default()).unwrap(); let conn = Connection::new(&d).unwrap(); create_schema(&conn, "breadcrumb", dir.to_str().unwrap()); }
        let db = Db::open(&path, false, false).unwrap();
        let raw = b"# Breadcrumb\n\nUnique breadcrumb 94721.";
        let key = "breadcrumb.md";
        let version = format!("sha256:{}", sha_hex(raw));
        // ORT: invoke the actual admission entry point, not individually assembled stages.
        let receipt = admit_one(&db, key, raw, None).unwrap();
        tracing::info!(receipt = %receipt, "ORT admission receipt");
        let counts = || db.q("MATCH (n:JItem) WHERE n.sourceKey=$k RETURN count(n)", vec![("k",s(key))]).unwrap()[0][0].clone();
        let edge_counts = || db.q("MATCH (a:JItem)-[e:JEdge]->(b:JItem) WHERE a.sourceKey=$k AND b.sourceKey=$k RETURN count(e)", vec![("k",s(key))]).unwrap()[0][0].clone();
        let initial = (counts(), edge_counts());
        for _ in 0..3 {
            admit_one(&db,key,raw,None).unwrap();
            assert_eq!((counts(),edge_counts()),initial,"duplicate admission changed position or edge count");
        }
        tracing::info!(positions=%initial.0,edges=%initial.1,"ORT four admissions without duplicates");
        let native_id = identity(&db.authority, key, &version, "native", "source");
        let (digest, _) = crate::obs_stream::stable_digest(&db, &native_id, key, &version).unwrap();
        assert!(!digest.is_empty());
        let rows = db.q("MATCH (n:JItem) WHERE n.sourceKey=$k AND n.touch=0 AND n.active=true RETURN n.id,n.nativeId,n.startByte,n.endByte,n.lexical,n.vec,n.kind,n.startChar,n.endChar", vec![("k", s(key))]).unwrap();
        assert!(!rows.is_empty());
        assert!(rows.iter().all(|r| r[1].as_str() == Some(native_id.as_str())));
        let root = rows.iter().find(|r| r[6].as_str() == Some("source")).expect("source KP missing");
        let source = db.q("MATCH (n:JNative {id:$id}) RETURN n.sourceText", vec![("id", s(&native_id))]).unwrap();
        assert_eq!(source[0][0].as_str(), std::str::from_utf8(raw).ok());
        assert_eq!(root[7].as_i64(), Some(0));
        assert_eq!(root[8].as_i64(), Some(raw.len() as i64));
        assert_eq!(root[2].as_i64(), Some(0));
        assert_eq!(root[3].as_i64(), Some(raw.len() as i64));
        let meta = db.q("MATCH (n:JNative {id:$id}) RETURN n.payload", vec![("id", s(&native_id))]).unwrap();
        let metadata = crate::values::decode(&meta[0][0], None).unwrap();
        assert!(metadata["x-temporal"].as_array().is_some_and(|a| !a.is_empty() && a.iter().all(|v| v["native_time"].as_str().is_some())), "temporal evidence missing");
        let edges = db.q("MATCH (a:JItem)-[:JEdge]->(b:JItem) WHERE a.sourceKey=$k AND b.sourceKey=$k RETURN count(*)", vec![("k", s(key))]).unwrap();
        assert!(edges[0][0].as_i64().unwrap_or(0) > 0, "graph position missing");
        tracing::info!(count = rows.len(), "ORT location, lexical, native temporal and graph readback");
        assert_eq!(root[5].as_array().map(Vec::len), Some(512), "Touch 0 vector position missing");
        let uses = db.q("MATCH (u:JUse) WHERE u.item=$id RETURN count(*)", vec![("id", s(root[0].as_str().unwrap()))]).unwrap();
        assert_eq!(uses[0][0].as_i64(), Some(0), "new KP must not invent resonance");
        drop(db);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn dump_matches_python_canonical_json() {
        // json.dumps({"b":1,"a":["é","\n"]}, ensure_ascii=False, sort_keys=True, separators=(',',':'))
        assert_eq!(dump(&json!({"b": 1, "a": ["é", "\n"]})), "{\"a\":[\"é\",\"\\n\"],\"b\":1}");
    }

    /// Test databases use the one store schema (crate::schema).
    fn create_schema(c: &Connection, authority: &str, root: &str) { crate::schema::create(c, authority, root).unwrap() }

    /// A parser change reaches unchanged originals: when the observation recorded for a source
    /// version names another extractor pin, the next scan re-admits it (it is not skipped as
    /// unchanged), and records the current pin. Real lbug database in a fresh temp directory.
    #[test]
    fn extractor_change_readmits_unchanged_source() {
        let dir = std::env::temp_dir().join(format!("jitk-extractor-change-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let root = dir.join("originals"); std::fs::create_dir_all(&root).unwrap(); std::fs::create_dir_all(dir.join("db")).unwrap();
        std::fs::write(root.join("a.md"), "# A\n\nText a.\n\n## Gone\n\nThis section disappears.\n").unwrap();
        std::fs::write(root.join("b.md"), "# B\n\nText b.\n").unwrap();
        let path = dir.join("db/x.lbdb");
        {
            let d = Database::new(&path, lbug::SystemConfig::default()).unwrap();
            let c = Connection::new(&d).unwrap();
            create_schema(&c, "x-test", root.canonicalize().unwrap().to_str().unwrap());
        }
        let db = Db::open(&path, false, false).unwrap();
        let sc = json!({"scope": {"project": "x-test"}});
        let status = |data: &J| -> HashMap<String, String> { data["receipt"]["sources"].as_array().unwrap().iter()
            .map(|r| (r["key"].as_str().unwrap().to_string(), r["status"].as_str().unwrap().to_string())).collect() };
        assert_eq!(scan(&db, &sc).unwrap().0, "completed");
        assert_eq!(scan(&db, &sc).unwrap().0, "no_op");
        let raw = std::fs::read(root.join("a.md")).unwrap();
        let version = format!("sha256:{}", sha_hex(&raw));
        assert_eq!(recorded_extractor(&db, "a.md", &version).unwrap().as_deref(), Some(PARSER));

        // Accepted knowledge on a.md: one position at touch 2 with a record, and an accepted
        // intelligence relation from the first heading to the section that later disappears.
        // The smallest active units holding each text: "Text a." stays, the "Gone" section text disappears.
        let raw0 = std::fs::read(root.join("a.md")).unwrap();
        let unit = |text: &str| { let o = raw0.windows(text.len()).position(|w| w == text.as_bytes()).unwrap() as i64;
            db.q("MATCH (n:JItem) WHERE n.sourceKey='a.md' AND n.active=true AND n.kind <> 'source' AND n.startByte <= $o AND n.endByte >= $e \
                RETURN n.id ORDER BY n.endByte - n.startByte LIMIT 1", vec![("o", Value::Int64(o)), ("e", Value::Int64(o + text.len() as i64))]).unwrap() };
        let (keep, gone) = (unit("Text a."), unit("This section disappears."));
        assert!(!keep.is_empty() && !gone.is_empty(), "units found");
        let (keep, gone) = (keep[0][0].as_str().unwrap().to_string(), gone[0][0].as_str().unwrap().to_string());
        // Written the way accepted enrichment writes it (tools.rs): record and hash chain together.
        let findings = json!([{"finding": "accepted in test"}]);
        let author = db.q("MATCH (n:JItem {id:$id}) RETURN n.authorHash", vec![("id", s(&keep))]).unwrap()[0][0].as_str().unwrap().to_string();
        let machine = crate::tools::machine_hash(&findings);
        let logical = sha(&format!("[\"{author}\",\"{machine}\"]"));
        db.q("MATCH (n:JItem {id:$id}) SET n.touch=2, n.record=$r, n.machineHash=$m, n.logicalHash=$l", vec![("id", s(&keep)),
            ("r", value_list(encode(&json!({"proximity": {"status": "unknown"}, "findings": findings, "relation_keys": []}), None))), ("m", s(&machine)), ("l", s(&logical))]).unwrap();
        let accepted = |db: &Db| db.q("MATCH (a:JItem {id:$a})-[e:JEdge]->(b:JItem {id:$b}) WHERE e.origin='accepted-discovery' RETURN count(e)", vec![("a", s(&keep)), ("b", s(&gone))]).unwrap()[0][0].as_i64().unwrap();
        db.q("MATCH (a:JItem {id:$a}),(b:JItem {id:$b}) CREATE (a)-[:JEdge {edgeKey:'test-accepted',predicate:'implemented_by',origin:'accepted-discovery',qualification:'test',ordinal:0}]->(b)",
            vec![("a", s(&keep)), ("b", s(&gone))]).unwrap();
        let positions = |db: &Db| db.q("MATCH (n:JItem) WHERE n.sourceKey='a.md' RETURN n.id, n.active, n.touch ORDER BY n.id", vec![]).unwrap();
        let before = positions(&db);

        // (a) A pin bump with identical native output: the observation is re-recorded exactly as a
        // database admitted under an older pin holds it (older parser identity, older extractor).
        let id = identity(&db.authority, "a.md", &version, "native", "source");
        let old = Observation { parser: "jitk-extractor-0.0.9@older-pin", ..parse("a.md", &raw).unwrap() };
        let tx = db.begin().unwrap();
        store_observation(&tx, &id, "a.md", &version, &raw, &old, None).unwrap();
        tx.commit().unwrap();
        let mut meta = crate::values::decode(&db.q("MATCH (n:JNative {id:$id}) RETURN n.payload", vec![("id", s(&id))]).unwrap()[0][0], None).unwrap();
        meta["extractor"] = json!("jitk-extractor-0.0.9@older-pin");
        db.q("MATCH (n:JNative {id:$id}) SET n.payload=$p", vec![("id", s(&id)), ("p", value_list(encode(&meta, None)))]).unwrap();
        let (outcome, data) = scan(&db, &sc).unwrap();
        assert_eq!(outcome, "no_op", "{data}");
        assert_eq!(status(&data)["a.md"], "unchanged", "same output under a new pin is not a change");
        let row = data["receipt"]["sources"].as_array().unwrap().iter().find(|r| r["key"] == "a.md").unwrap().clone();
        assert_eq!(row["extractor_updated"]["from"], "jitk-extractor-0.0.9@older-pin");
        assert_eq!(data["receipt"]["changed"], 0);
        assert_eq!(recorded_extractor(&db, "a.md", &version).unwrap().as_deref(), Some(PARSER));
        assert_eq!(positions(&db), before, "positions not rewritten");
        assert_eq!(accepted(&db), 1, "accepted relation survives the pin bump");
        assert_eq!(scan(&db, &sc).unwrap().0, "no_op");

        // (b) The original changes so the target section disappears: re-admitted, the accepted
        // relation and the touch-2 record stay, and the receipt names the retired endpoint.
        std::fs::write(root.join("a.md"), "# A\n\nText a.\n").unwrap();
        let (outcome, data) = scan(&db, &sc).unwrap();
        assert_eq!(outcome, "partial", "unresolved findings make the scan partial (same rule as rescan)");
        assert_eq!(status(&data)["a.md"], "admitted");
        let notes = data["receipt"]["unresolved_findings"].as_array().expect("note for the retired endpoint");
        assert_eq!(notes.len(), 1, "{notes:?}");
        assert_eq!(notes[0]["id"], json!(keep));
        assert_eq!(notes[0]["relation"]["target"], json!(gone));
        assert_eq!(notes[0]["status"], "endpoint_inactive");
        assert_eq!(notes[0]["source_key"], "a.md", "the finding position's own source");
        assert_eq!(accepted(&db), 1, "accepted relation is never removed by re-admission");
        let kept = db.q("MATCH (n:JItem {id:$id}) RETURN n.touch, n.record IS NOT NULL", vec![("id", s(&keep))]).unwrap();
        assert_eq!((kept[0][0].as_i64(), kept[0][1].as_bool()), (Some(2), Some(true)), "touch-2 record kept");
        let gone_active = db.q("MATCH (n:JItem {id:$id}) RETURN n.active", vec![("id", s(&gone))]).unwrap();
        assert_eq!(gone_active[0][0].as_bool(), Some(false));
        let (outcome, data) = scan(&db, &sc).unwrap();
        assert_eq!(outcome, "no_op");
        assert!(data["receipt"]["unresolved_findings"].is_null(), "the note is reported once, at the change");
        drop(db);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Dropping the actual native transaction before COMMIT rolls it back.  This exercises the
    /// production transaction owner and engine, proving an interrupted pre-commit writer does not
    /// leave a receipt that a later admission could mistake for success.
    #[test]
    fn interrupted_admission_transaction_rolls_back() {
        let dir = std::env::temp_dir().join(format!("jitk-writer-rollback-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("writer.lbdb");
        {
            let d = Database::new(&path, lbug::SystemConfig::default()).unwrap();
            create_schema(&Connection::new(&d).unwrap(), "rollback-test", dir.to_str().unwrap());
        }
        let db = Db::open(&path, false, false).unwrap();
        {
            let tx = db.begin().unwrap();
            tx.q("CREATE (r:JReceipt {sourceKey:'interrupted.md',version:'sha256:deadbeef',count:99})", vec![]).unwrap();
        }
        assert_eq!(db.q("MATCH (r:JReceipt {sourceKey:'interrupted.md'}) RETURN count(r)", vec![]).unwrap()[0][0], json!(0));
    }

    /// Unchanged bytes are skipped only while the recorded observation is current.
    #[test]
    fn stale_admit_observation_is_not_skipped() {
        let dir = std::env::temp_dir().join(format!("jitk-admit-stale-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("stale.lbdb");
        { let d = Database::new(&path, lbug::SystemConfig::default()).unwrap(); create_schema(&Connection::new(&d).unwrap(), "stale-test", dir.to_str().unwrap()); }
        let db = Db::open(&path, false, false).unwrap();
        let raw = b"# Stale\n";
        let status = |url: Option<&str>| admit_one(&db, "a.md", raw, url).unwrap()["status"].as_str().unwrap().to_string();
        assert_eq!(status(None), "admitted");
        assert_eq!(status(None), "unchanged");
        for url in ["https://one.example/a.md", "https://two.example/a.md"] {
            assert_eq!(status(Some(url)), "admitted");
            assert_eq!(status(Some(url)), "unchanged");
        }
        // Metadata written without the writer revision or parser key is not current.
        let id = identity(&db.authority, "a.md", &format!("sha256:{}", sha_hex(raw)), "native", "source");
        for field in ["writer", "parser_key"] {
            let mut meta = crate::values::decode(&db.q("MATCH (n:JNative {id:$id}) RETURN n.payload", vec![("id", s(&id))]).unwrap()[0][0], None).unwrap();
            meta.as_object_mut().unwrap().remove(field);
            db.q("MATCH (n:JNative {id:$id}) SET n.payload=$p", vec![("id", s(&id)), ("p", value_list(encode(&meta, None)))]).unwrap();
            assert_eq!(status(Some("https://two.example/a.md")), "admitted", "{field}");
            assert_eq!(status(Some("https://two.example/a.md")), "unchanged", "{field}");
        }
        drop(db);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Real admission into a fresh disposable database. Run with JITK_ADMIT_TEST_DIR=<empty dir>;
    /// the database is left at <dir>/db/admit.lbdb for the MCP wire check.
    #[test]
    fn admit_local_fixtures() {
        let Ok(dir) = std::env::var("JITK_ADMIT_TEST_DIR") else { eprintln!("JITK_ADMIT_TEST_DIR unset: admission run not requested"); return };
        let dir = PathBuf::from(dir);
        let root = dir.join("originals"); std::fs::create_dir_all(&root).unwrap();
        std::fs::create_dir_all(dir.join("db")).unwrap();
        std::fs::write(root.join("guide.md"), "# Résumé guide\n\nSee [the tool](tool.py) and `code`.\n\n## Retrieval\n\nTemporal retrieval keeps names.\n").unwrap();
        std::fs::write(root.join("tool.py"), "def temporal_window(days):\n    \"\"\"Return a window.\"\"\"\n    return days * 2\n\nclass Ranker:\n    pass\n").unwrap();
        std::fs::write(root.join("lib.rs"), "/// Adds.\npub fn add_numbers(a: i32, b: i32) -> i32 { a + b }\n").unwrap();
        std::fs::write(root.join("config.json"), "{\"name\": \"jitk\", \"limits\": [1, 2, 3]}\n").unwrap();
        let path = dir.join("db/admit.lbdb");
        {
            let d = Database::new(&path, lbug::SystemConfig::default()).unwrap();
            let c = Connection::new(&d).unwrap();
            create_schema(&c, "admit-test", root.canonicalize().unwrap().to_str().unwrap());
        }
        let db = Db::open(&path, false, false).unwrap();
        let t = std::time::Instant::now();
        let (outcome, data) = scan(&db, &json!({"scope": {"project": "admit-test"}})).unwrap();
        println!("SCAN {outcome} in {:?}: {}", t.elapsed(), serde_json::to_string(&data["receipt"]).unwrap());
        assert_eq!(outcome, "completed");
        let (again, d2) = scan(&db, &json!({"scope": {"project": "admit-test"}})).unwrap();
        println!("RESCAN {again}: unchanged={}", d2["receipt"]["unchanged"]);
        assert_eq!(again, "no_op");
        for q in ["MATCH (n:JItem) RETURN n.sourceKey, count(n), sum(CASE WHEN n.name IS NOT NULL OR n.nameFromSpan THEN 1 ELSE 0 END), sum(CASE WHEN n.lexical IS NOT NULL OR n.startChar IS NOT NULL THEN 1 ELSE 0 END) ORDER BY n.sourceKey",
                  "MATCH (n:JItem) WHERE NOT n.id =~ 'ukc:v1:[0-9a-f]{64}' RETURN count(n)",
                  "MATCH (r:JReceipt) RETURN r.sourceKey, r.version, r.count ORDER BY r.sourceKey",
                  "MATCH (n:JNative) RETURN n.sourceKey, size(n.sourceText) ORDER BY n.sourceKey",
                  "MATCH ()-[e:JEdge]->() RETURN e.predicate, count(e)",
                  "MATCH (a:JItem)-[e:JEdge {predicate:'links_to'}]->(b:JItem) RETURN a.sourceKey, b.sourceKey, b.kind",
                  "MATCH (n:JItem) WHERE n.name IS NOT NULL OR n.nameFromSpan RETURN n.sourceKey, n.kind, coalesce(n.name, '<span>') LIMIT 12"] {
            println!("Q {q}\n  {:?}", db.q(q, vec![]).unwrap());
        }
        // Integrity: stored observation decodes to the supplied digest (Kit.read_observation check).
        for r in db.q("MATCH (n:JNative) RETURN n.id, n.payload, n.sourceText, n.sourceKey", vec![]).unwrap() {
            let meta = crate::values::decode(&r[1], None).unwrap();
            let parts = db.q("MATCH (c:JNativeChunk) WHERE c.observationId=$id RETURN c.ordinal,c.payload,c.treeOrdinal,c.treeNodes ORDER BY c.ordinal", vec![("id", s(r[0].as_str().unwrap()))]).unwrap();
            assert_eq!(parts.len() as u64, meta["count"].as_u64().unwrap());
            let rows: Vec<J> = parts.iter().filter(|p| !p[1].is_null()).flat_map(|p| p[1].as_array().unwrap().clone()).collect();
            let mut sup = crate::values::decode(&J::Array(rows), r[2].as_str()).unwrap();
            for p in parts.iter().filter(|p| !p[2].is_null()) {
                sup["payload"][p[2].as_u64().unwrap() as usize]["payload"]["nodes"].as_array_mut().unwrap().extend(p[3].as_array().unwrap().iter().cloned());
            }
            assert_eq!(sha(&dump(&sup)), meta["sha256"].as_str().unwrap(), "observation roundtrip {}", r[3]);
        }
        println!("ROUNDTRIP ok: every stored observation decodes to its recorded sha256");
    }

    /// Storage measurement for one database (review F3): stored text bytes per source, literal
    /// lexical/name bytes on positions, and file sizes. Read-only. Run explicitly:
    /// JITK_MEASURE_DB=/path/x.lbdb cargo test --release storage_measure -- --ignored --nocapture
    #[test]
    #[ignore]
    fn storage_measure() {
        let Ok(p) = std::env::var("JITK_MEASURE_DB") else { return };
        let path = PathBuf::from(&p);
        let db = Db::open(&path, false, true).unwrap();
        let one = |q: &str| db.q(q, vec![]).unwrap();
        let file = |x: &str| std::fs::metadata(x).map(|m| m.len()).unwrap_or(0);
        let out = json!({
            "database": p,
            "file_bytes": {"lbdb": file(&p), "wal": file(&format!("{p}.wal"))},
            "per_source": one("MATCH (n:JItem) WITH n.sourceKey AS k, count(n) AS c, sum(size(coalesce(n.lexical,''))) AS lex, sum(size(coalesce(n.name,''))) AS nm, sum(CASE WHEN n.startChar IS NOT NULL THEN 1 ELSE 0 END) AS spans RETURN k, c, lex, nm, spans ORDER BY k"),
            "stored_text": one("MATCH (s:JNative) RETURN s.sourceKey, size(coalesce(s.sourceText,'')) ORDER BY s.sourceKey"),
        });
        println!("MEASURE {}", serde_json::to_string(&out).unwrap());
    }

    /// contracts/native-ingestion.md:32 evidence: the observation a reference-mode admission
    /// stored (as served over the wire by native_observation_ladybug, recorded in
    /// reference-observation-wire.json) equals the extractor's own output, by digest. The truth is
    /// an independent run of the same extractor over the same original in this test process,
    /// fetched again through the runtime's HTTPS acquisition and checked against the admitted
    /// version. Each check is served-vs-truth (evidence.sh check_steps). Run explicitly:
    /// JITK_ROBS_WIRE=wire.json JITK_ROBS_OUT=out.json cargo test --release reference_observation_digest -- --ignored
    #[test]
    #[ignore]
    fn reference_observation_digest() {
        let (Ok(wire), Ok(out)) = (std::env::var("JITK_ROBS_WIRE"), std::env::var("JITK_ROBS_OUT")) else { panic!("set JITK_ROBS_WIRE and JITK_ROBS_OUT") };
        let w: J = serde_json::from_str(&std::fs::read_to_string(&wire).unwrap()).unwrap();
        let url = w["calls"][1]["args"]["sources"][0].as_str().unwrap().to_string();
        let key = w["calls"][2]["args"]["query"].as_str().unwrap().to_string();
        let served = &w["calls"][3]["result"]["data"];
        let obs = &served["observation"];
        let raw = crate::resolve::fetch(&url).expect("original re-read");
        let independent = parse(&key, &raw).expect("independent extractor run");
        assert!(independent.complete.is_ok(), "independent extraction incomplete");
        let truth = independent.supplied();
        let full = |v: &J| sha(&dump(v));
        let tree_rows = |v: &J| v["payload"].as_array().map_or(0, |p| p.iter().filter(|r| r["kind"] == "tree_sitter").count());
        let check = |name: &str, s: J, t: J, basis: &str| json!({"check": name, "served": s, "truth": t, "truth_basis": basis, "ok": s == t && !t.is_null()});
        let checks = vec![
            check("original re-read is the admitted version", json!(format!("sha256:{}", sha_hex(&raw))), served["position"]["source"]["version"].clone(),
                  "native_observation_ladybug data.position.source.version (the version recorded at admission)"),
            check("served observation is the stored copy (no original read)", served["verification"]["original_read"].clone(), json!(false),
                  "reference mode must store the observation, not re-derive it from the original"),
            check("sha256 of the served observation == digest recorded at admission", json!(full(obs)), served["verification"]["sha256"].clone(),
                  "JNative meta sha256, computed from the extractor's output before it was written"),
            check("sha256 of the served observation == sha256 of an independent extractor run", json!(full(obs)), json!(full(&truth)),
                  "jitk_extractor over the re-read original in this test process, canonical JSON (admit::dump)"),
            check("payload rows: served == independent", json!(obs["payload"].as_array().map(Vec::len)), json!(truth["payload"].as_array().map(Vec::len)),
                  "row count of the independent extractor run"),
            check("no process-local tree_sitter native_id rows (so the full digest is comparable across processes)", json!(tree_rows(obs)), json!(0), "row kinds of the served observation"),
        ];
        let ev = json!({"check": "reference-mode stored observation equals the extractor's own output (native-ingestion.md:32)", "url": url, "key": key,
            "observation_rows": obs["payload"].as_array().map(Vec::len), "checks": checks});
        std::fs::write(&out, serde_json::to_string_pretty(&ev).unwrap()).unwrap();
        assert!(ev["checks"].as_array().unwrap().iter().all(|c| c["ok"] == true), "{ev}");
    }


    /// Touch-1 consistency of one database (review F5), read-only: every active position is either
    /// pending (touch 0, no assessment, no profile binding) or complete (assessment and binding),
    /// never half-written. JITK_MEASURE_DB=/path/x.lbdb cargo test --release touch1_consistency -- --ignored --nocapture
    #[test]
    #[ignore]
    fn touch1_consistency() {
        let Ok(p) = std::env::var("JITK_MEASURE_DB") else { return };
        let db = Db::open(Path::new(&p), false, true).unwrap();
        let one = |q: &str| db.q(q, vec![]).unwrap().first().and_then(|r| r[0].as_i64()).unwrap_or(-1);
        let out = json!({
            "active": one("MATCH (n:JItem) WHERE n.active=true RETURN count(n)"),
            "pending": one("MATCH (n:JItem) WHERE n.active=true AND n.touch=0 AND n.deterministicAssessment IS NULL AND n.candidateInput IS NULL RETURN count(n)"),
            "complete": one("MATCH (n:JItem) WHERE n.active=true AND n.deterministicAssessment IS NOT NULL AND n.candidateInput IS NOT NULL RETURN count(n)"),
            "half_written": one("MATCH (n:JItem) WHERE n.active=true AND ((n.deterministicAssessment IS NULL) <> (n.candidateInput IS NULL) OR (n.touch=1 AND n.deterministicAssessment IS NULL)) RETURN count(n)"),
            "batch_size": crate::enrich::BATCH,
            "derived_edges": one("MATCH (a:JItem)-[e:JEdge]->() WHERE e.origin='deterministic-enrichment' RETURN count(e)"),
            "derived_edges_on_pending": one("MATCH (a:JItem)-[e:JEdge]->() WHERE e.origin='deterministic-enrichment' AND a.deterministicAssessment IS NULL RETURN count(e)"),
        });
        println!("CONSISTENCY {}", serde_json::to_string(&out).unwrap());
    }

}
