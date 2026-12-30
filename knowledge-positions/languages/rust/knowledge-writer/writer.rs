//! Destination-neutral touch-0 knowledge writer.
//!
//! Access it. Parse it. Emit it. Write KP. Done.
//!
//! Original -> native parser -> Arrow columns -> one publish per group of sources.
//!
//! * The caller supplies only the sources in scope. One current record per source.
//! * A source whose bytes and parser match that record is not parsed again, unless the record is
//!   partial.
//! * Each parser value is encoded once, inside the parser callback, from borrowed output.
//! * Text is stored once per source version; positions hold UTF-8 byte ranges into it.
//! * Parsing runs in parallel and overlaps the single writer. The writer commits whatever arrived
//!   during its previous commit, so transactions grow exactly when commits are the bottleneck.
//!
//! Vectors the parser already made are handed on with their positions (KP Writer Cookbook, section 7:
//! supplied values at touch 0). Not here on purpose: computing vectors, evolution hashes, grouping,
//! link resolution, pruning. They are derivable from what is stored and belong to touch-1 enrichment
//! or maintenance.
//!
//! Architecture decision (2026-12-29): succinct, whole Knowledge Positions.
//! Access, Parse and Emit produce the inputs to Write; OKF is a transient translation, not an
//! additional persisted representation. Persist only knowledge and the evidence needed to use it:
//! source authority/key/identity, version and available timestamps, the complete KP dimensions
//! (location, relationships, lexical proximity, vectors with their spaces, and resonance inputs),
//! and any information necessary to resolve the original or parsed content at its designated location.
//! Ingestion and reference differ only in that retrieval location. Diagnostic metadata, full parser
//! responses, intermediate payloads, warnings, and operational timing belong to optional diagnostic
//! trace events, not OKF or knowledge storage. Use the existing tracing library's default on/off,
//! filtering, formatting and destination configuration; do not invent per-component trace switches.
//! Algorithmic traversal and resonance are not diagnostic tracing: their durable relationship,
//! revision, time and learned-use evidence must be available with tracing disabled.
//!
//! Migration guard: the current Ladybug runtime still consumes JNative/sourceText and JNativeChunk
//! in resonance (text fallback), resolve (non-byte units), link planning, deterministic enrichment,
//! admission and maintenance. The current storage format is NOT yet this decision's implementation.
//! Project the necessary evidence into KPs or the designated retrievable source before removing
//! observations. Prove equivalent retrieval, graph traversal, resolution, resonance (including
//! recorded use dates), and maintenance with tracing off; trace-on must not change knowledge output.
//! The JSON write experiment (run 52622734319) exposed a 7,850-byte parser response and a duplicate
//! 256-dimensional vector for a 49-byte source. Do not preserve copies just because a parser emits them.
#![cfg_attr(not(feature = "reader"), allow(unused_imports, dead_code))]
pub mod source_key;

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{mpsc, Arc, LazyLock};
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{ensure, Result};
use arrow_array::builder::{LargeBinaryBuilder, LargeStringBuilder, StringBuilder};
use arrow_array::types::Int32Type;
use arrow_array::{ArrayRef, BooleanArray, DictionaryArray, Int64Array, RecordBatch, StringArray, UInt16Array, UInt32Array, UInt64Array};
use arrow_ipc::writer::StreamWriter;
use arrow_schema::{DataType, Field, Schema, SchemaRef};
#[cfg(feature = "reader")]
use jitk_extractor::{Completion, NativeOutput};
use serde_json::Value;
use sha2::{Digest, Sha256};

// ------------------------------------------------------------------ the emitted rows

fn schema(fields: &[(&str, DataType, bool)]) -> SchemaRef {
    Arc::new(Schema::new(fields.iter().map(|(n, t, null)| Field::new(*n, t.clone(), *null)).collect::<Vec<_>>()))
}
/// Every native parser output, whole, plus the source text.
pub static OBSERVATION_SCHEMA: LazyLock<SchemaRef> = LazyLock::new(|| schema(&[
    ("source_id", DataType::Utf8, false), ("ordinal", DataType::Int64, false), ("kind", DataType::Utf8, false),
    ("encoding", DataType::Utf8, false), ("payload", DataType::LargeBinary, true),
]));
/// The touch-0 Knowledge Positions. `parent_id` + `ordinal` is the observed containment edge; a
/// graph destination loads its relationships from these same columns.
pub static POSITION_SCHEMA: LazyLock<SchemaRef> = LazyLock::new(|| schema(&[
    ("id", DataType::Utf8, false), ("source_id", DataType::Utf8, false), ("parent_id", DataType::Utf8, true),
    ("ordinal", DataType::Int64, false), ("kind", DataType::Utf8, false), ("unit", DataType::Utf8, false),
    ("start_byte", DataType::Int64, true), ("end_byte", DataType::Int64, true),
    ("name", DataType::LargeUtf8, true), ("lexical", DataType::LargeUtf8, true),
]));

/// The observation rows' `encoding` column.
mod encoding {
    /// The original's own UTF-8 bytes (ordinal -1).
    pub const SOURCE_TEXT: &str = "source-text";
    /// The parser returned exactly the source text; payload is null.
    pub const SAME_AS_SOURCE: &str = "same-as-source";
    /// `jitk_native_serialization` JSON.
    pub const JSON: &str = "json";
    /// Arrow IPC stream, one row per native syntax node.
    pub const ARROW: &str = "arrow-ipc";
}

// ------------------------------------------------------------------ destination boundary

/// The recorded parser of a source no parser handled: identity and digest only (UKC-17). The same
/// marker as `OPAQUE` in the Ladybug runtime's `admit.rs`.
pub const OPAQUE: &str = "opaque";

/// How much of a source was extracted (the contract's completion vocabulary).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Completeness {
    Complete,
    /// What was parsed is kept. Never treated as unchanged.
    PartialOrFailed,
}
impl Completeness {
    pub fn as_str(self) -> &'static str {
        match self {
            Completeness::Complete => "complete",
            Completeness::PartialOrFailed => "partial_or_failed",
        }
    }
}

/// What the destination currently records for one source.
#[derive(Clone)]
pub struct Held { pub version: String, pub parser: String, pub extractor: String, pub completion: Completeness }

/// One source's current knowledge, as handed to the destination.
#[derive(Clone)]
pub struct Source {
    pub authority: String,
    pub key: String,
    pub source_id: String,
    pub version: String,
    /// The parser that handled it: the pinned extractor, or `OPAQUE`.
    pub parser: String,
    /// The pinned extractor that produced this record, also when the parser is `OPAQUE`.
    pub extractor: String,
    pub completion: Completeness,
    /// The reason, when the extraction is partial.
    pub diagnostic: Option<String>,
    pub observed_unix_ns: i64,
    /// `OBSERVATION_SCHEMA` rows.
    pub observation: RecordBatch,
    /// `POSITION_SCHEMA` rows.
    pub position: RecordBatch,
    /// Vectors the parser supplied, each with the `position` row whose text it stands for.
    pub vectors: Vec<(usize, Vec<f32>)>,
    /// The vector space they belong to. Unknown: a destination must not offer them for comparison.
    pub vector_space: Option<String>,
    /// `position` rows whose native output states a hyperlink, so that link resolution finds them.
    pub linked: Vec<usize>,
}

impl Source {
    /// The ids of its positions, in row order.
    pub fn ids(&self) -> impl Iterator<Item = &str> { self.position["id"].as_any().downcast_ref::<StringArray>().expect("POSITION_SCHEMA: id is text").iter().flatten() }
}

#[derive(Debug)]
pub enum PublishError {
    /// The destination established that nothing was applied.
    Failed(String),
    /// The commit was sent and not acknowledged. Never replayed here.
    Unknown(String),
}

/// One writer per destination: the host holds whatever lock enforces that.
pub trait Store {
    /// The current record of one source, found by authority and key together.
    fn held(&mut self, authority: &str, key: &str) -> Result<Option<Held>>;
    /// How the destination updates is its own business. The required outcome: once this returns
    /// `Ok`, each given source's current knowledge is usable, and publishing the same thing again
    /// creates no duplicates.
    fn publish(&mut self, sources: &[Source]) -> std::result::Result<(), PublishError>;
}

// ------------------------------------------------------------------ identity

struct HashSink<'a>(&'a mut Sha256);
impl std::io::Write for HashSink<'_> {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> { self.0.update(b); Ok(b.len()) }
    fn flush(&mut self) -> std::io::Result<()> { Ok(()) }
}
fn hash_json(h: &mut Sha256, s: &str) { serde_json::to_writer(HashSink(h), s).expect("hashing does not fail") }

/// UKC-ID-1. The first four of its six strings are constant within a source version, so their hash
/// state is computed once and cloned; the resulting ids are byte-identical to the contract's.
#[derive(Clone)]
struct Identity(Sha256);
impl Identity {
    fn new(authority: &str, key: &str, version: &str) -> Self {
        let mut h = Sha256::new();
        h.update(b"[\"ukc/1\"");
        for s in [authority, key, version] { h.update(b","); hash_json(&mut h, s) }
        Identity(h)
    }
    fn id(&self, kind: &str, unit: &str) -> [u8; 32] {
        let mut h = self.0.clone();
        for s in [kind, unit] { h.update(b","); hash_json(&mut h, s) }
        h.update(b"]");
        h.finalize().into()
    }
}
fn canonical(id: &[u8; 32]) -> String { format!("ukc:v1:{}", hex::encode(id)) }

// ------------------------------------------------------------------ positions

/// The position columns for one source version. Row 0 is the source itself.
struct Positions {
    identity: Identity,
    ids: Vec<[u8; 32]>,
    parents: Vec<Option<usize>>,
    ordinals: Vec<i64>,
    starts: Vec<Option<i64>>,
    ends: Vec<Option<i64>>,
    names: Vec<Option<String>>,
    kinds: StringBuilder,
    units: StringBuilder,
    lexical: LargeStringBuilder,
}
impl Positions {
    fn new(identity: Identity, len: usize, lexical: Option<&str>) -> Self {
        let mut p = Positions { identity, ids: vec![], parents: vec![], ordinals: vec![], starts: vec![], ends: vec![], names: vec![],
            kinds: StringBuilder::new(), units: StringBuilder::new(), lexical: LargeStringBuilder::new() };
        p.push("source", "source", None, 0, Some((0, len)), None, lexical);
        p
    }
    /// `lexical` records supplied native text for the position; unknown text stays null.
    #[allow(clippy::too_many_arguments)]
    fn push(&mut self, kind: &str, unit: &str, parent: Option<usize>, ordinal: i64, span: Option<(usize, usize)>, name: Option<&str>, lexical: Option<&str>) -> usize {
        self.ids.push(self.identity.id(kind, unit));
        self.parents.push(parent);
        self.ordinals.push(ordinal);
        self.starts.push(span.map(|s| s.0 as i64));
        self.ends.push(span.map(|s| s.1 as i64));
        self.names.push(name.map(str::to_string));
        self.kinds.append_value(kind);
        self.units.append_value(unit);
        self.lexical.append_option(lexical);
        self.ids.len() - 1
    }
    fn finish(mut self, source_id: &str) -> Result<RecordBatch> {
        let ids: Vec<String> = self.ids.iter().map(canonical).collect();
        let parents: StringArray = self.parents.iter().map(|p| p.map(|i| ids[i].as_str())).collect();
        let names: arrow_array::LargeStringArray = self.names.into_iter().collect();
        let columns: Vec<ArrayRef> = vec![
            Arc::new(StringArray::from_iter_values(&ids)),
            Arc::new(StringArray::from_iter_values(ids.iter().map(|_| source_id))),
            Arc::new(parents),
            Arc::new(Int64Array::from(self.ordinals)),
            Arc::new(self.kinds.finish()),
            Arc::new(self.units.finish()),
            Arc::new(Int64Array::from(self.starts)),
            Arc::new(Int64Array::from(self.ends)),
            Arc::new(names),
            Arc::new(self.lexical.finish()),
        ];
        Ok(RecordBatch::try_new(POSITION_SCHEMA.clone(), columns)?)
    }

    /// One walk of the native tree: publishes structural nodes and returns every node, tokens
    /// included, as an Arrow IPC stream.
    #[cfg(feature = "reader")]
    fn syntax(&mut self, seq: usize, tree: &tree_sitter::Tree, raw: &[u8]) -> Result<Vec<u8>> {
        struct Open { node: usize, next: i64, row: usize }
        let mut native = Syntax::default();
        let mut published: Vec<Option<usize>> = vec![]; // native node -> its row
        let mut open: Vec<Open> = vec![];
        let mut cursor = tree.walk();
        'walk: loop {
            let node = cursor.node();
            let field = cursor.field_name();
            let index = published.len();
            let (parent, ordinal, enclosing) = match open.last_mut() {
                Some(p) => { let n = p.next; p.next += 1; (Some(p.node), n, p.row) }
                None => (None, 0, 0),
            };
            // Anonymous tokens stay in the observation; their children belong to the nearest
            // published ancestor. Roots and anything carrying a parse error are always published.
            let publish = parent.is_none() || node.is_named() || node.is_error() || node.is_missing() || node.has_error();
            let row = if publish {
                self.push(node.kind(), &format!("{seq}/node/{index}"), Some(enclosing), ordinal, Some((node.start_byte(), node.end_byte())), None, None)
            } else { enclosing };
            published.push(publish.then_some(row));
            if field == Some("name") {
                if let Some(owner) = parent.and_then(|p| published[p]) {
                    self.names[owner] = raw.get(node.byte_range()).and_then(|b| std::str::from_utf8(b).ok()).map(str::to_string);
                }
            }
            native.push(&node, parent, field, ordinal);
            if cursor.goto_first_child() { open.push(Open { node: index, next: 0, row }); continue }
            while !cursor.goto_next_sibling() {
                if !cursor.goto_parent() { break 'walk }
                open.pop();
            }
        }
        native.finish(tree)
    }

    /// Docling items (texts, tables, pictures, groups, ...) with their own references, labels and
    /// hierarchy. Any top-level array of items carrying `self_ref` counts, so a new item family in
    /// a later Docling release is not lost.
    fn docling(&mut self, seq: usize, payload: &Value) {
        let Some(document) = payload["document"].as_object() else { return };
        let items: Vec<&Value> = document.values().filter_map(Value::as_array).flatten().filter(|i| i["self_ref"].is_string()).collect();
        // Reading order is the position in the container's `children`, not in the item array.
        let mut order: HashMap<&str, i64> = HashMap::new();
        for container in document.values().filter(|v| v.is_object()).chain(items.iter().copied()) {
            for (n, child) in container["children"].as_array().into_iter().flatten().enumerate() {
                if let Some(r) = child["$ref"].as_str() { order.insert(r, n as i64); }
            }
        }
        let mut rows: HashMap<&str, usize> = HashMap::new();
        for item in &items {
            let reference = item["self_ref"].as_str().unwrap_or_default();
            let row = self.push(item["label"].as_str().unwrap_or("docling_item"), &format!("{seq}/{reference}"), Some(0),
                order.get(reference).copied().unwrap_or(0), None, item["name"].as_str(), item["text"].as_str());
            rows.insert(reference, row);
        }
        // A parent can appear in a later array than its child. `#/body` is the source itself.
        for item in &items {
            let (Some(child), Some(parent)) = (item["self_ref"].as_str(), item["parent"]["$ref"].as_str()) else { continue };
            if let (Some(&c), Some(&p)) = (rows.get(child), rows.get(parent)) { self.parents[c] = Some(p) }
        }
    }
}

/// Every field Tree-sitter exposes for a node, as columns. `native_id` (`Node::id`) is only an
/// observation: it differs between runs, so identity and `parent` use the row number instead.
#[derive(Default)]
#[cfg(feature = "reader")]
struct Syntax<'t> {
    native_id: Vec<u64>, kind: Vec<&'t str>, grammar_name: Vec<&'t str>, field: Vec<Option<&'t str>>,
    small: [Vec<u16>; 4], wide: [Vec<u32>; 10], parent: Vec<Option<u32>>, flags: [Vec<bool>; 6],
}
#[cfg(feature = "reader")]
const SMALL: [&str; 4] = ["kind_id", "grammar_id", "parse_state", "next_parse_state"];
#[cfg(feature = "reader")]
const WIDE: [&str; 10] = ["start_byte", "end_byte", "start_row", "start_column", "end_row", "end_column", "ordinal", "child_count", "named_child_count", "descendant_count"];
#[cfg(feature = "reader")]
const FLAGS: [&str; 6] = ["named", "extra", "missing", "error", "has_error", "has_changes"];
#[cfg(feature = "reader")]
impl<'t> Syntax<'t> {
    fn push(&mut self, n: &tree_sitter::Node<'t>, parent: Option<usize>, field: Option<&'t str>, ordinal: i64) {
        self.native_id.push(n.id() as u64);
        self.kind.push(n.kind());
        self.grammar_name.push(n.grammar_name());
        self.field.push(field);
        self.parent.push(parent.map(|p| p as u32)); // Tree-sitter offsets and counts are u32 natively
        let (a, b) = (n.start_position(), n.end_position());
        for (c, v) in self.small.iter_mut().zip([n.kind_id(), n.grammar_id(), n.parse_state(), n.next_parse_state()]) { c.push(v) }
        for (c, v) in self.wide.iter_mut().zip([n.start_byte(), n.end_byte(), a.row, a.column, b.row, b.column, ordinal as usize,
            n.child_count() as usize, n.named_child_count(), n.descendant_count()]) { c.push(v as u32) }
        for (c, v) in self.flags.iter_mut().zip([n.is_named(), n.is_extra(), n.is_missing(), n.is_error(), n.has_error(), n.has_changes()]) { c.push(v) }
    }
    fn finish(self, tree: &tree_sitter::Tree) -> Result<Vec<u8>> {
        let kind: DictionaryArray<Int32Type> = self.kind.into_iter().collect();
        let grammar_name: DictionaryArray<Int32Type> = self.grammar_name.into_iter().collect();
        let field: DictionaryArray<Int32Type> = self.field.into_iter().collect();
        let mut columns: Vec<(&str, ArrayRef)> = vec![("kind", Arc::new(kind) as ArrayRef), ("grammar_name", Arc::new(grammar_name) as ArrayRef),
            ("field", Arc::new(field) as ArrayRef), ("parent", Arc::new(UInt32Array::from(self.parent)) as ArrayRef),
            ("native_id", Arc::new(UInt64Array::from(self.native_id)) as ArrayRef)];
        columns.extend(SMALL.into_iter().zip(self.small).map(|(n, c)| (n, Arc::new(UInt16Array::from(c)) as ArrayRef)));
        columns.extend(WIDE.into_iter().zip(self.wide).map(|(n, c)| (n, Arc::new(UInt32Array::from(c)) as ArrayRef)));
        columns.extend(FLAGS.into_iter().zip(self.flags).map(|(n, c)| (n, Arc::new(BooleanArray::from(c)) as ArrayRef)));
        let ranges: Vec<Value> = tree.included_ranges().iter().map(|r| serde_json::json!({
            "start_byte": r.start_byte, "end_byte": r.end_byte,
            "start_point": [r.start_point.row, r.start_point.column], "end_point": [r.end_point.row, r.end_point.column]})).collect();
        let fields: Vec<Field> = columns.iter().map(|(n, c)| Field::new(*n, c.data_type().clone(), true)).collect();
        let schema = Arc::new(Schema::new_with_metadata(fields, HashMap::from([("included_ranges".to_string(), Value::Array(ranges).to_string())])));
        let batch = RecordBatch::try_new(schema.clone(), columns.into_iter().map(|(_, c)| c).collect())?;
        let mut out = StreamWriter::try_new(Vec::new(), &schema)?;
        out.write(&batch)?;
        Ok(out.into_inner()?)
    }
}

// ------------------------------------------------------------------ one source

/// `parse_as` is the file name that selects the parser; it is usually the key.
pub struct Original { pub key: String, pub parse_as: PathBuf }

pub struct Config {
    pub authority: String,
    /// Pinned extractor identity. Changing it re-reads every source.
    pub parser: String,
    /// False for reference mode: positions and native values are kept, the source text is not.
    pub retain_text: bool,
    /// True: also a position for every named syntax node and Docling item, and the native values as
    /// observation rows. False: only the source and one position per parser output. The native values
    /// are then not delivered to the destination, which `contracts/native-ingestion.md` requires.
    pub structure: bool,
    pub workers: usize,
    /// Target size of one publish, in Arrow bytes. Not a maximum: the source that reaches it is
    /// included, however large.
    pub flush_bytes: usize,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Outcome {
    Admitted,
    Unchanged,
    Failed,
    Unknown,
    /// Not published because an earlier commit was not acknowledged.
    NotAttempted,
}
pub struct Receipt {
    pub key: String,
    pub outcome: Outcome,
    /// `None` when nothing is known about the extraction (failed or not attempted).
    pub completion: Option<Completeness>,
    /// No parser handles this format.
    pub unsupported: bool,
    /// Positions handed to the destination; zero for an unchanged source.
    pub positions: i64,
    /// Why it failed, is unknown, or is partial.
    pub error: Option<String>,
}

#[cfg(feature = "reader")]
type Read<'a> = &'a (dyn Fn(&Original) -> std::io::Result<Vec<u8>> + Sync);

/// Runs on a parser thread. `Err` is the finished receipt of a source that needs no write.
#[cfg(feature = "reader")]
fn prepare(cfg: &Config, held: &Result<Option<Held>>, original: &Original, read: Read) -> std::result::Result<Source, Receipt> {
    let done = |outcome, completion, unsupported, error| Receipt { key: original.key.clone(), outcome, completion, unsupported, positions: 0, error };
    let failed = |e: &anyhow::Error| done(Outcome::Failed, None, false, Some(format!("{e:#}")));
    let held = held.as_ref().map_err(failed)?;
    let (raw, version) = {
        let _span = tracing::info_span!("access", source = original.key).entered();
        let raw = read(original).map_err(|e| failed(&e.into()))?;
        let version = format!("sha256:{}", hex::encode(Sha256::digest(&raw)));
        (raw, version)
    };
    if let Some(h) = held {
        if h.version == version && h.extractor == cfg.parser && h.completion == Completeness::Complete {
            return Err(done(Outcome::Unchanged, Some(h.completion), h.parser == OPAQUE, None));
        }
    }
    let _span = tracing::info_span!("parse", source = original.key).entered();
    observe(cfg, original, &raw, version).map_err(|e| failed(&e))
}

/// The extractor's own refusal of a format it has no parser for (not a decode or parse failure).
/// The same test as `is_unsupported_format` in the Ladybug runtime's `admit.rs`.
#[cfg(feature = "reader")]
fn is_unsupported_format(e: &str) -> bool { e.contains("unsupported source format") || e.contains("unsupported extensionless source") }

/// Parse one original into its observation and position rows.
#[cfg(feature = "reader")]
fn observe(cfg: &Config, original: &Original, raw: &[u8], version: String) -> Result<Source> {
    let identity = Identity::new(&cfg.authority, &original.key, &version);
    let source_id = canonical(&identity.id("native", "source"));
    let mut positions = Positions::new(identity, raw.len(), None);
    let (mut ordinals, mut kinds, mut encodings) = (vec![], StringBuilder::new(), StringBuilder::new());
    let mut payloads = LargeBinaryBuilder::new();
    let mut record = |ordinal: i64, kind: &str, encoding: &str, payload: Option<&[u8]>| {
        ordinals.push(ordinal); kinds.append_value(kind); encodings.append_value(encoding); payloads.append_option(payload);
    };
    let (mut seq, mut has_text, mut only_unsupported, mut receiver_failed) = (0usize, false, true, false);
    let result = jitk_extractor::extract(&original.parse_as, raw, |out| {
        let kind = jitk_native_serialization::kind(&out);
        only_unsupported &= matches!(out, NativeOutput::Unsupported);
        let unit = format!("{seq}/output");
        let mut emit = || -> Result<()> {
            if !cfg.structure {
                positions.push(kind, &unit, Some(0), seq as i64, None, None, None);
                return Ok(());
            }
            match &out {
                NativeOutput::TreeSitter(tree) => {
                    has_text = true;
                    let payload = positions.syntax(seq, tree, raw)?;
                    record(seq as i64, kind, encoding::ARROW, Some(&payload));
                }
                NativeOutput::Docling(payload) => {
                    let extension = original.parse_as.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
                    has_text |= matches!(extension.as_str(), "md" | "markdown" | "txt");
                    positions.docling(seq, payload);
                    record(seq as i64, kind, encoding::JSON, Some(&serde_json::to_vec(payload)?));
                }
                NativeOutput::Text(text) if text.as_bytes() == raw => {
                    has_text = true;
                    positions.push(kind, &unit, Some(0), seq as i64, Some((0, raw.len())), None, None);
                    record(seq as i64, kind, encoding::SAME_AS_SOURCE, None);
                }
                _ => {
                    // Transcoded or rendered text has no range in the source bytes, so it is literal.
                    let lexical = match &out { NativeOutput::Text(t) | NativeOutput::RenderedDom(t) => Some(*t), _ => None };
                    positions.push(kind, &unit, Some(0), seq as i64, None, None, lexical);
                    record(seq as i64, kind, encoding::JSON, Some(jitk_native_serialization::serialized(&out)?.as_bytes()));
                }
            }
            Ok(())
        };
        let emitted = emit();
        receiver_failed |= emitted.is_err();
        seq += 1;
        emitted
    });
    let mut parser = cfg.parser.as_str();
    let (completion, diagnostic) = match result {
        // An output this writer could not encode is not a partial parse: nothing is written.
        Err(e) if receiver_failed => return Err(e),
        Ok(Completion::Complete) => (Completeness::Complete, None),
        Ok(Completion::Partial(why)) => (Completeness::PartialOrFailed, Some(why)),
        // No parser for this format: the extractor reports it and then refuses. The source keeps
        // its identity and digest, with no invented structure (UKC-17).
        Err(e) if seq > 0 && only_unsupported && is_unsupported_format(&format!("{e:#}")) => {
            parser = OPAQUE;
            (Completeness::Complete, None)
        }
        // The parser delivered something and then failed: keep it, marked partial.
        Err(e) if !only_unsupported => (Completeness::PartialOrFailed, Some(format!("{e:#}"))),
        Err(e) => return Err(e),
    };
    if cfg.retain_text && has_text && std::str::from_utf8(raw).is_ok() { record(-1, "source", encoding::SOURCE_TEXT, Some(raw)) }
    let n = ordinals.len();
    let observation = RecordBatch::try_new(OBSERVATION_SCHEMA.clone(), vec![
        Arc::new(StringArray::from_iter_values(std::iter::repeat_n(&source_id, n))), Arc::new(Int64Array::from(ordinals)),
        Arc::new(kinds.finish()), Arc::new(encodings.finish()), Arc::new(payloads.finish())])?;
    let position = positions.finish(&source_id)?;
    Ok(Source {
        authority: cfg.authority.clone(), key: original.key.clone(), source_id, version, parser: parser.into(), extractor: cfg.parser.clone(),
        completion, diagnostic, observed_unix_ns: SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos() as i64,
        observation, position, vectors: vec![], vector_space: None, linked: vec![],
    })
}

// ------------------------------------------------------------------ the run

/// Admit `originals`. Keys must be distinct. Returns one receipt per original.
#[cfg(feature = "reader")]
pub fn ingest<S: Store>(store: &mut S, cfg: &Config, originals: &[Original], read: Read) -> Result<Vec<Receipt>> {
    let mut keys = HashSet::new();
    ensure!(originals.iter().all(|o| keys.insert(o.key.as_str())), "a source key appears twice in one run");
    // The destination is used from this thread only, so the lookups happen before the parsers start.
    let held: Vec<Result<Option<Held>>> = originals.iter().map(|o| store.held(&cfg.authority, &o.key)).collect();
    let cursor = AtomicUsize::new(0);
    let workers = cfg.workers.max(1);
    let mut receipts = Vec::with_capacity(originals.len());
    std::thread::scope(|scope| {
        // Bounded: when the destination is slower than the parsers, the parsers wait.
        let (tx, rx) = mpsc::sync_channel(workers * 2);
        for _ in 0..workers {
            let (tx, held, cursor) = (tx.clone(), &held, &cursor);
            scope.spawn(move || loop {
                let i = cursor.fetch_add(1, Ordering::Relaxed);
                let Some(original) = originals.get(i) else { break };
                if tx.send(prepare(cfg, &held[i], original, read)).is_err() { break }
            });
        }
        drop(tx);
        while let Ok(first) = rx.recv() {
            let (mut group, mut bytes, mut next) = (vec![], 0, Some(first));
            while let Some(result) = next {
                match result {
                    Ok(source) => {
                        bytes += source.observation.get_array_memory_size() + source.position.get_array_memory_size();
                        group.push(source)
                    }
                    Err(receipt) => receipts.push(receipt),
                }
                // Wait for a full group: a commit costs far more than the wait.
                next = if bytes < cfg.flush_bytes { rx.recv().ok() } else { None };
            }
            if !publish(store, group, &mut receipts) { break }
        }
        // Leaving drops `rx`, so a parser blocked on the full channel gets an error and stops.
    });
    let reported: HashSet<String> = receipts.iter().map(|r| r.key.clone()).collect();
    receipts.extend(originals.iter().filter(|o| !reported.contains(&o.key)).map(|o| Receipt {
        key: o.key.clone(), outcome: Outcome::NotAttempted, completion: None, unsupported: false, positions: 0, error: None,
    }));
    Ok(receipts)
}

/// Returns false once a commit went unacknowledged: nothing more may be published.
#[cfg(feature = "reader")]
fn publish<S: Store>(store: &mut S, group: Vec<Source>, receipts: &mut Vec<Receipt>) -> bool {
    if group.is_empty() { return true }
    let (outcome, error) = match store.publish(&group) {
        Ok(()) => (Outcome::Admitted, None),
        Err(PublishError::Unknown(e)) => (Outcome::Unknown, Some(e)),
        // Nothing was applied: one bad source must not fail its neighbours.
        Err(PublishError::Failed(_)) if group.len() > 1 => return group.into_iter().all(|s| publish(store, vec![s], receipts)),
        Err(PublishError::Failed(e)) => (Outcome::Failed, Some(e)),
    };
    receipts.extend(group.into_iter().map(|s| Receipt {
        key: s.key, outcome, completion: Some(s.completion), unsupported: s.parser == OPAQUE, positions: s.position.num_rows() as i64,
        error: error.clone().or(s.diagnostic),
    }));
    outcome != Outcome::Unknown
}

// ------------------------------------------------------------------ any ADBC destination

#[cfg(feature = "adbc")]
pub mod adbc {
    //! Bulk append through Arrow Database Connectivity: the driver chooses its native mechanism.
    //! The table layout and the SQL live here and nowhere else.
    use super::*;
    use adbc_core::options::{IngestMode, OptionConnection, OptionStatement};
    use adbc_core::{Connection, Optionable, Statement};
    use arrow_array::{cast::AsArray, RecordBatchIterator};
    use arrow_cast::cast;

    /// One current row per authority and key.
    const SOURCE: &str = "kp_source";
    const OBSERVATION: &str = "kp_observation";
    const POSITION: &str = "kp_position";

    static SOURCE_SCHEMA: LazyLock<SchemaRef> = LazyLock::new(|| schema(&[
        ("source_id", DataType::Utf8, false), ("authority", DataType::Utf8, false), ("key", DataType::Utf8, false),
        ("version", DataType::Utf8, false), ("parser", DataType::Utf8, false),
        ("extractor", DataType::Utf8, false), ("completion", DataType::Utf8, false),
        ("diagnostic", DataType::Utf8, true), ("observed_unix_ns", DataType::Int64, false), ("positions", DataType::Int64, false),
    ]));

    /// A standard SQL string literal. Placeholder syntax differs between drivers; this does not.
    fn literal(v: &str) -> String { format!("'{}'", v.replace('\'', "''")) }

    pub struct AdbcStore<C>(C);
    impl<C: Connection> AdbcStore<C> {
        /// Creates missing tables by appending empty batches; the driver maps the Arrow types.
        /// Drivers create no keys or indexes: add them on `source_id`, and on authority and key,
        /// for a large store.
        pub fn open(mut connection: C) -> Result<Self> {
            connection.set_option(OptionConnection::AutoCommit, "false".into())?;
            let mut store = AdbcStore(connection);
            for (table, schema) in [(SOURCE, &*SOURCE_SCHEMA), (OBSERVATION, &*OBSERVATION_SCHEMA), (POSITION, &*POSITION_SCHEMA)] {
                store.append(table, vec![RecordBatch::new_empty(schema.clone())])?;
            }
            store.0.commit()?;
            Ok(store)
        }
        fn append(&mut self, table: &str, batches: Vec<RecordBatch>) -> Result<()> {
            let Some(first) = batches.first() else { return Ok(()) };
            let schema = first.schema();
            let rows = RecordBatchIterator::new(batches.into_iter().map(Ok), schema);
            let mut statement = self.0.new_statement()?;
            statement.set_option(OptionStatement::TargetTable, table.into())?;
            statement.set_option(OptionStatement::IngestMode, IngestMode::CreateAppend.into())?;
            statement.bind_stream(Box::new(rows))?;
            statement.execute_update()?;
            Ok(())
        }
        fn execute(&mut self, sql: String) -> Result<()> {
            let mut statement = self.0.new_statement()?;
            statement.set_sql_query(sql)?;
            statement.execute_update()?;
            Ok(())
        }
        /// Replace the given sources' rows, inside the open transaction.
        fn write(&mut self, sources: &[Source]) -> Result<()> {
            for group in sources.chunk_by(|a, b| a.authority == b.authority) {
                let keys = group.iter().map(|s| literal(&s.key)).collect::<Vec<_>>().join(",");
                let these = format!("authority = {} AND key IN ({keys})", literal(&group[0].authority));
                for table in [OBSERVATION, POSITION] {
                    self.execute(format!("DELETE FROM {table} WHERE source_id IN (SELECT source_id FROM {SOURCE} WHERE {these})"))?;
                }
                self.execute(format!("DELETE FROM {SOURCE} WHERE {these}"))?;
            }
            let text = |v: &dyn Fn(&Source) -> &str| Arc::new(StringArray::from_iter_values(sources.iter().map(v))) as ArrayRef;
            let int = |v: &dyn Fn(&Source) -> i64| Arc::new(Int64Array::from_iter_values(sources.iter().map(v))) as ArrayRef;
            let diagnostics: StringArray = sources.iter().map(|s| s.diagnostic.as_deref()).collect();
            let records = RecordBatch::try_new(SOURCE_SCHEMA.clone(), vec![
                text(&|s| &s.source_id), text(&|s| &s.authority), text(&|s| &s.key), text(&|s| &s.version), text(&|s| &s.parser),
                text(&|s| &s.extractor), text(&|s| s.completion.as_str()), Arc::new(diagnostics), int(&|s| s.observed_unix_ns), int(&|s| s.position.num_rows() as i64)])?;
            // Arrow clones share their buffers.
            self.append(OBSERVATION, sources.iter().map(|s| s.observation.clone()).collect())?;
            self.append(POSITION, sources.iter().map(|s| s.position.clone()).collect())?;
            self.append(SOURCE, vec![records])
        }
        fn read(&mut self, sql: String) -> Result<Option<Held>> {
            let mut statement = self.0.new_statement()?;
            statement.set_sql_query(sql)?;
            for batch in statement.execute()? {
                let batch = batch?;
                if batch.num_rows() == 0 { continue }
                // Drivers differ in the string width they return.
                let text = |i: usize| -> Result<String> { Ok(cast(batch.column(i), &DataType::Utf8)?.as_string::<i32>().value(0).to_string()) };
                let completion = if text(3)? == Completeness::Complete.as_str() { Completeness::Complete } else { Completeness::PartialOrFailed };
                return Ok(Some(Held { version: text(0)?, parser: text(1)?, extractor: text(2)?, completion }));
            }
            Ok(None)
        }
    }
    impl<C: Connection> Store for AdbcStore<C> {
        fn held(&mut self, authority: &str, key: &str) -> Result<Option<Held>> {
            let found = self.read(format!("SELECT version, parser, extractor, completion FROM {SOURCE} WHERE authority = {} AND key = {}",
                literal(authority), literal(key)));
            self.0.rollback()?; // ends the read transaction
            found
        }
        fn publish(&mut self, sources: &[Source]) -> std::result::Result<(), PublishError> {
            if let Err(e) = self.write(sources) {
                return Err(match self.0.rollback() {
                    Ok(()) => PublishError::Failed(format!("{e:#}")),
                    Err(r) => PublishError::Unknown(format!("{e:#}; rollback was not acknowledged: {r}")),
                });
            }
            self.0.commit().map_err(|e| PublishError::Unknown(e.to_string()))
        }
    }
}

#[cfg(test)]
#[cfg(feature = "reader")]
mod tests {
    use super::*;
    use arrow_array::cast::AsArray;
    use std::io::Write;

    /// The precomputed prefix must not change any published id.
    #[test]
    fn identity_matches_the_contract() {
        for unit in ["source", "0/node/7", "é\"\\\n"] {
            let whole = serde_json::to_string(&["ukc/1", "repo:x", "dir/ä.md", "sha256:00", "kind", unit]).unwrap();
            assert_eq!(Identity::new("repo:x", "dir/ä.md", "sha256:00").id("kind", unit), <[u8; 32]>::from(Sha256::digest(whole)));
        }
    }

    #[derive(Default)]
    struct Memory { current: HashMap<(String, String), Source>, publishes: usize, lose_commit: bool }
    impl Store for Memory {
        fn held(&mut self, authority: &str, key: &str) -> Result<Option<Held>> {
            Ok(self.current.get(&(authority.into(), key.into()))
                .map(|s| Held { version: s.version.clone(), parser: s.parser.clone(), extractor: s.extractor.clone(), completion: s.completion }))
        }
        fn publish(&mut self, sources: &[Source]) -> std::result::Result<(), PublishError> {
            self.publishes += 1;
            if self.lose_commit { return Err(PublishError::Unknown("lost".into())) }
            for s in sources { self.current.insert((s.authority.clone(), s.key.clone()), s.clone()); }
            Ok(())
        }
    }
    impl Memory {
        fn ids(&self) -> Vec<String> {
            self.current.values().flat_map(|s| s.position.column(0).as_string::<i32>().iter().flatten().map(str::to_string)).collect()
        }
    }

    fn config(authority: &str) -> Config {
        Config { authority: authority.into(), parser: "p1".into(), retain_text: true, structure: true, workers: 2, flush_bytes: 1 << 20 }
    }
    fn one(store: &mut Memory, authority: &str, name: &str, body: &[u8]) -> Receipt {
        let originals = [Original { key: name.into(), parse_as: name.into() }];
        ingest(store, &config(authority), &originals, &|_| Ok(body.to_vec())).unwrap().remove(0)
    }

    #[test]
    fn without_structure_a_source_is_two_positions() {
        for (name, body) in [("a.py", &b"def f(): pass\n"[..]), ("a.md", b"# A\n\ntext\n")] {
            let mut store = Memory::default();
            let originals = [Original { key: name.into(), parse_as: name.into() }];
            let cfg = Config { structure: false, retain_text: false, ..config("t") };
            let r = ingest(&mut store, &cfg, &originals, &|_| Ok(body.to_vec())).unwrap().remove(0);
            assert_eq!((r.outcome, r.completion, r.positions), (Outcome::Admitted, Some(Completeness::Complete), 2));
            assert_eq!(store.current.values().next().unwrap().observation.num_rows(), 0);
        }
    }

    #[test]
    fn repeat_admission_writes_nothing() {
        let mut store = Memory::default();
        assert_eq!(one(&mut store, "t", "a.py", b"def f(): pass\n").outcome, Outcome::Admitted);
        for _ in 0..3 {
            let r = one(&mut store, "t", "a.py", b"def f(): pass\n");
            assert_eq!((r.outcome, r.completion, r.positions), (Outcome::Unchanged, Some(Completeness::Complete), 0));
        }
        assert_eq!(store.publishes, 1);
    }

    #[test]
    fn changed_source_leaves_only_its_current_positions() {
        let mut store = Memory::default();
        one(&mut store, "t", "a.py", b"def f(): pass\n");
        let first = store.ids();
        assert_eq!(one(&mut store, "t", "a.py", b"def g(): pass\n").outcome, Outcome::Admitted);
        let current = store.ids();
        assert!(!current.is_empty() && current.iter().all(|id| !first.contains(id)));
        assert_eq!(current.iter().collect::<HashSet<_>>().len(), current.len(), "ids are unique");
    }

    #[test]
    fn same_key_under_two_authorities_stays_separate() {
        let mut store = Memory::default();
        assert_eq!(one(&mut store, "one", "a.py", b"x = 1\n").outcome, Outcome::Admitted);
        assert_eq!(one(&mut store, "two", "a.py", b"x = 1\n").outcome, Outcome::Admitted);
        assert_eq!(store.current.len(), 2);
        let ids = store.ids();
        assert_eq!(ids.iter().collect::<HashSet<_>>().len(), ids.len());
        assert_eq!(one(&mut store, "one", "a.py", b"x = 1\n").outcome, Outcome::Unchanged);
    }

    /// An Office package whose second XML part is broken: the extractor delivers, then fails.
    #[test]
    fn partial_is_stored_marked_and_not_skipped() {
        let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        let stored = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
        for (name, xml) in [("[Content_Types].xml", "<a/>"), ("broken.xml", "<b")] {
            zip.start_file(name, stored).unwrap();
            zip.write_all(xml.as_bytes()).unwrap();
        }
        let raw = zip.finish().unwrap().into_inner();
        let mut store = Memory::default();
        for _ in 0..2 {
            let r = one(&mut store, "t", "package.bin", &raw);
            assert_eq!((r.outcome, r.completion), (Outcome::Admitted, Some(Completeness::PartialOrFailed)), "{:?}", r.error);
            assert!(r.error.is_some() && r.positions > 1);
        }
        assert_eq!(store.publishes, 2);
        assert_eq!(store.current.values().next().unwrap().completion, Completeness::PartialOrFailed);
    }

    #[test]
    fn unsupported_is_explicit_and_a_failure_writes_nothing() {
        let mut store = Memory::default();
        let r = one(&mut store, "t", "a.unknown", b"opaque\0");
        assert_eq!((r.outcome, r.completion, r.unsupported, r.positions), (Outcome::Admitted, Some(Completeness::Complete), true, 2));
        let held = store.current.values().next().unwrap();
        assert_eq!((held.parser.as_str(), held.extractor.as_str()), (OPAQUE, "p1"));
        let r = one(&mut store, "t", "a.unknown", b"opaque\0");
        assert_eq!((r.outcome, r.completion, r.unsupported), (Outcome::Unchanged, Some(Completeness::Complete), true));
        // Not an Office package at all: the parser fails before delivering anything.
        let r = one(&mut store, "t", "a.docm", b"PK\x03\x04broken");
        assert_eq!((r.outcome, r.completion), (Outcome::Failed, None));
        assert_eq!((store.publishes, store.current.len()), (1, 1));
    }

    #[test]
    fn unknown_commit_stops_publishing() {
        // More sources than the channel holds, so parsers are blocked when the writer stops.
        let originals: Vec<Original> = (0..50).map(|i| Original { key: format!("{i}.py"), parse_as: "a.py".into() }).collect();
        let mut store = Memory { lose_commit: true, ..Memory::default() };
        let cfg = Config { flush_bytes: 0, ..config("t") };
        let receipts = ingest(&mut store, &cfg, &originals, &|_| Ok(b"x = 1\n".to_vec())).unwrap();
        assert_eq!(store.publishes, 1);
        assert_eq!(receipts.len(), 50);
        assert_eq!(receipts.iter().filter(|r| r.outcome == Outcome::Unknown).count(), 1);
        assert_eq!(receipts.iter().filter(|r| r.outcome == Outcome::NotAttempted).count(), 49);
    }
}

/// Bump when `from_extracted` makes other KPs from the same parser output: part of the recorded parser
/// identity (universal-extractor, `parse`), so that sources already held are written again once.
pub const EXTRACTED: &str = "3";

/// Construct from an already extracted native document, without invoking another parser.
/// Native groups and structure become positions; the entire native result remains an observation.
pub fn from_extracted(authority:&str,key:&str,raw:&[u8],parser:&str,native:&Value,source_lexical:&str,retain_observations:bool)->Result<Source>{
    let version=format!("sha256:{}",hex::encode(Sha256::digest(raw)));
    let identity=Identity::new(authority,key,&version);
    let source_id=canonical(&identity.id("native","source"));
    let mut positions=Positions::new(identity,raw.len(),Some(source_lexical));
    // A position is recorded only when the original proves it: the parser's own span holds the text, or
    // the text occurs there exactly once. Parsers also report offsets into text they rewrote.
    let original=std::str::from_utf8(raw).unwrap_or("");
    let proven=|text:Option<&str>,from:&Value,to:&Value|{
        let text=text.filter(|t|!t.is_empty())?;
        if let (Some(a),Some(b))=(from.as_u64(),to.as_u64()){
            if original.get(a as usize..b as usize).is_some_and(|s|s.contains(text)){return Some((a as usize,b as usize))}
        }
        let mut found=original.match_indices(text);
        match (found.next(),found.next()){(Some((a,_)),None)=>Some((a,a+text.len())),_=>None}
    };
    let (mut vectors,mut linked)=(vec![],vec![]);
    for (i,group) in native["chunks"].as_array().into_iter().flatten().enumerate(){
        let (text,at)=(group["content"].as_str(),&group["metadata"]);
        let span=proven(text,&at["byte_start"],&at["byte_end"]);
        let row=positions.push("group",&format!("group/{i}"),Some(0),i as i64,span,None,text);
        // Only when the position holds the text the vector was made from: the proven span may be wider.
        if span.is_none_or(|(a,b)|text.is_some_and(|t|original[a..b].trim()==t.trim())){
            if let Some(v)=group["embedding"].as_array(){vectors.push((row,v.iter().filter_map(|x|x.as_f64().map(|x|x as f32)).collect()))}
        }
    }
    // Native structure: declarations of code, otherwise the document's own nodes.
    if native["code_intelligence"].is_object(){
        let mut open:Vec<(&Value,usize,String,i64)>=native["code_intelligence"]["structure"].as_array().into_iter().flatten().enumerate().map(|(i,v)|(v,0,format!("structure/{i}"),i as i64)).collect();
        while let Some((item,parent,unit,ordinal))=open.pop(){
            let (name,span)=(item["name"].as_str(),&item["span"]);
            let at=positions.push(&item["kind"].as_str().unwrap_or("structure").to_lowercase(),&unit,Some(parent),ordinal,proven(name,&span["start_byte"],&span["end_byte"]),name,item["signature"].as_str());
            open.extend(item["children"].as_array().into_iter().flatten().enumerate().map(|(i,v)|(v,at,format!("{unit}/{i}"),i as i64)));
        }
    } else {
        let text_of=|node:&'_ Value|{let c=&node["content"]; c["text"].as_str().or(c["heading_text"].as_str()).filter(|t|!t.is_empty()).map(str::to_string)};
        let nodes=native["document"]["nodes"].as_array().map_or(&[][..],Vec::as_slice);
        // The same rule as `proven`, for all nodes in one pass: a large file can have 100,000 of them.
        let texts:Vec<String>=nodes.iter().filter_map(text_of).collect::<HashSet<_>>().into_iter().collect();
        let mut found:HashMap<&str,Option<usize>>=HashMap::new();
        for m in aho_corasick::AhoCorasick::new(&texts)?.find_overlapping_iter(original){
            found.entry(&texts[m.pattern()]).and_modify(|at|*at=None).or_insert(Some(m.start()));
        }
        let mut at:Vec<usize>=vec![];
        for (i,node) in nodes.iter().enumerate(){
            let (content,parent)=(&node["content"],node["parent"].as_u64().and_then(|p|at.get(p as usize)).copied().unwrap_or(0));
            // The parser calls a heading with what belongs to it a "group"; here that word names the text groups.
            let kind=match content["node_type"].as_str(){Some("group")=>"section",Some(kind)=>kind,None=>"node"};
            let (heading,text)=(content["heading_text"].as_str(),content["text"].as_str());
            let name=if kind=="heading"{text}else{heading};
            at.push(positions.push(kind,&format!("node/{i}"),Some(parent),i as i64,text_of(node).and_then(|t|Some((found.get(t.as_str()).copied().flatten()?,t.len()))).map(|(a,n)|(a,a+n)),name,text));
            if node["annotations"].as_array().into_iter().flatten().any(|a|a["kind"]["url"].is_string()){linked.push(at[i])}
        }
    }
    // The selected JSON experiment deliberately constructs neither old hex payload.
    // Keep the existing storage path unchanged until its read consumers migrate.
    let observation=if retain_observations {
        let payload=serde_json::to_vec(native)?;
        let kept=if std::str::from_utf8(raw).is_ok(){2}else{1};
        let mut bytes=LargeBinaryBuilder::new(); bytes.append_value(&payload); bytes.append_value(raw);
        RecordBatch::try_new(OBSERVATION_SCHEMA.clone(),vec![Arc::new(StringArray::from_iter_values([&source_id,&source_id])),Arc::new(Int64Array::from(vec![0,-1])),Arc::new(StringArray::from(vec![parser,"source"])),Arc::new(StringArray::from(vec![encoding::JSON,encoding::SOURCE_TEXT])),Arc::new(bytes.finish())])?.slice(0,kept)
    } else { RecordBatch::new_empty(OBSERVATION_SCHEMA.clone()) };
    Ok(Source{authority:authority.into(),key:key.into(),source_id:source_id.clone(),version,parser:parser.into(),extractor:parser.into(),completion:Completeness::Complete,diagnostic:None,observed_unix_ns:SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos() as i64,observation,position:positions.finish(&source_id)?,vectors,vector_space:None,linked})
}

impl Source {
    /// Lossless JSON representation of the destination-neutral write input.
    pub fn write_json(&self, path: &std::path::Path, selected: &Value, diagnostics: &Value) -> Result<()> {
        use arrow_array::{Array, LargeBinaryArray, LargeStringArray, Int64Array, StringArray};
        fn rows(batch: &RecordBatch) -> Result<Vec<Value>> {
            (0..batch.num_rows()).map(|i| {
                let mut row = serde_json::Map::new();
                for (field, col) in batch.schema().fields().iter().zip(batch.columns()) {
                    let a = col.as_any();
                    let v = if col.is_null(i) { Value::Null }
                    else if let Some(x) = a.downcast_ref::<StringArray>() { serde_json::json!(x.value(i)) }
                    else if let Some(x) = a.downcast_ref::<LargeStringArray>() { serde_json::json!(x.value(i)) }
                    else if let Some(x) = a.downcast_ref::<Int64Array>() { serde_json::json!(x.value(i)) }
                    else if let Some(x) = a.downcast_ref::<LargeBinaryArray>() {
                        serde_json::json!({"hex": hex::encode(x.value(i))})
                    } else { anyhow::bail!("unsupported column {}", field.name()) };
                    row.insert(field.name().clone(), v);
                }
                Ok(Value::Object(row))
            }).collect()
        }
        let value = serde_json::json!({
            "authority": self.authority, "key": self.key, "source_id": self.source_id,
            "version": self.version, "parser": self.parser, "extractor": self.extractor,
            "completion": self.completion.as_str(), "diagnostic": self.diagnostic,
            "observed_unix_ns": self.observed_unix_ns,
            "observation_count": self.observation.num_rows(), "position": rows(&self.position)?,
            "selected_input": selected, "diagnostic_remainder": diagnostics,
            "vectors": self.vectors, "vector_space": self.vector_space, "linked": self.linked
        });
        serde_json::to_writer_pretty(std::fs::File::create(path)?, &value)?;
        Ok(())
    }
}
