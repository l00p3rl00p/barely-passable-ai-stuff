//! Destination-neutral touch-0 knowledge writer.
//!
//! STATUS: SUGGESTED DESIGN. Written against the published crate sources; not compiled or run.
//!
//! Original -> native parser -> Arrow columns -> one bulk append per group of sources.
//!
//! What makes it cheap:
//! * Append only. A position's id contains its source version, so a changed source can only add
//!   rows. The newest `kp_source` row for a key says which version is current: no search, upsert,
//!   per-row deactivation or delete on the ordinary path.
//! * A source already recorded with the same bytes and parser is skipped before it is parsed.
//! * Each parser value is encoded once, inside the parser callback, from borrowed output.
//! * Text is stored once per source version; positions hold UTF-8 byte ranges into it.
//! * Parsing runs in parallel and overlaps the single writer. The writer commits whatever arrived
//!   during its previous commit, so transactions grow exactly when commits are the bottleneck.
//!
//! Not here on purpose: vectors, evolution hashes, grouping, link resolution, pruning. They are
//! derivable from what is stored and belong to touch-1 enrichment or maintenance.
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{mpsc, Arc, LazyLock};
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{bail, ensure, Result};
use arrow_array::builder::{LargeBinaryBuilder, LargeStringBuilder, StringBuilder};
use arrow_array::types::Int32Type;
use arrow_array::{ArrayRef, BooleanArray, DictionaryArray, Int64Array, RecordBatch, StringArray, UInt16Array, UInt32Array};
use arrow_ipc::writer::StreamWriter;
use arrow_schema::{DataType, Field, Schema, SchemaRef};
use jitk_extractor::{Completion, NativeOutput};
use serde_json::Value;
use sha2::{Digest, Sha256};

// ------------------------------------------------------------------ the stored shape

/// Append-only log of what was observed, newest `seq` per `key` is current.
pub const SOURCE: &str = "kp_source";
/// Every native parser output, whole, plus the source text.
pub const OBSERVATION: &str = "kp_observation";
/// The touch-0 Knowledge Positions. `parent_id` + `ordinal` is the observed containment edge; a
/// graph destination loads its relationship table from these same columns.
pub const POSITION: &str = "kp_position";

fn schema(fields: &[(&str, DataType, bool)]) -> SchemaRef {
    Arc::new(Schema::new(fields.iter().map(|(n, t, null)| Field::new(*n, t.clone(), *null)).collect::<Vec<_>>()))
}
pub static SOURCE_SCHEMA: LazyLock<SchemaRef> = LazyLock::new(|| schema(&[
    ("source_id", DataType::Utf8, false), ("authority", DataType::Utf8, false), ("key", DataType::Utf8, false),
    ("version", DataType::Utf8, false), ("parser", DataType::Utf8, false), ("seq", DataType::Int64, false),
    ("observed_unix_ns", DataType::Int64, false), ("positions", DataType::Int64, false),
]));
pub static OBSERVATION_SCHEMA: LazyLock<SchemaRef> = LazyLock::new(|| schema(&[
    ("source_id", DataType::Utf8, false), ("ordinal", DataType::Int64, false), ("kind", DataType::Utf8, false),
    ("encoding", DataType::Utf8, false), ("payload", DataType::LargeBinary, true),
]));
pub static POSITION_SCHEMA: LazyLock<SchemaRef> = LazyLock::new(|| schema(&[
    ("id", DataType::Utf8, false), ("source_id", DataType::Utf8, false), ("parent_id", DataType::Utf8, true),
    ("ordinal", DataType::Int64, false), ("kind", DataType::Utf8, false), ("unit", DataType::Utf8, false),
    ("start_byte", DataType::Int64, true), ("end_byte", DataType::Int64, true),
    ("name", DataType::LargeUtf8, true), ("lexical", DataType::LargeUtf8, true),
]));

/// `kp_observation.encoding`.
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

/// One recorded admission, as `Store::sources` returns it.
pub struct Stamp { pub key: String, pub version: String, pub parser: String, pub seq: i64, pub positions: i64 }

/// What one transaction must make durable, all or nothing.
#[derive(Default)]
pub struct Batch {
    /// Source ids whose observation and position rows are deleted first. Only filled when the
    /// parser changed for bytes already recorded, because then the ids repeat.
    pub replace: Vec<String>,
    pub source: Vec<RecordBatch>,
    pub observation: Vec<RecordBatch>,
    pub position: Vec<RecordBatch>,
}

pub enum PublishError {
    /// The destination established that nothing was applied.
    Failed(String),
    /// The commit was sent and not acknowledged. Never replayed here.
    Unknown(String),
}

/// A destination needs its own bulk append, one transaction, and one read at start.
/// One writer per destination: the host holds whatever lock enforces that.
pub trait Store {
    /// Every `kp_source` row, in any order.
    fn sources(&mut self) -> Result<Vec<Stamp>>;
    fn publish(&mut self, batch: &Batch) -> std::result::Result<(), PublishError>;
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

/// The columns of `kp_position` for one source version. Row 0 is the source itself.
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
    fn new(identity: Identity, len: usize) -> Self {
        let mut p = Positions { identity, ids: vec![], parents: vec![], ordinals: vec![], starts: vec![], ends: vec![], names: vec![],
            kinds: StringBuilder::new(), units: StringBuilder::new(), lexical: LargeStringBuilder::new() };
        p.push("source", "source", None, 0, Some((0, len)), None, None);
        p
    }
    /// `lexical` is only for text the source bytes do not contain at `span`; anything else unknown
    /// stays null.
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

/// Every field Tree-sitter exposes for a node, as columns. `Node::id` is left out: it is an address
/// in this process, different on every run; the row number identifies the node and `parent` uses it.
#[derive(Default)]
struct Syntax<'t> {
    kind: Vec<&'t str>, grammar_name: Vec<&'t str>, field: Vec<Option<&'t str>>,
    small: [Vec<u16>; 4], wide: [Vec<u32>; 10], parent: Vec<Option<u32>>, flags: [Vec<bool>; 6],
}
const SMALL: [&str; 4] = ["kind_id", "grammar_id", "parse_state", "next_parse_state"];
const WIDE: [&str; 10] = ["start_byte", "end_byte", "start_row", "start_column", "end_row", "end_column", "ordinal", "child_count", "named_child_count", "descendant_count"];
const FLAGS: [&str; 6] = ["named", "extra", "missing", "error", "has_error", "has_changes"];
impl<'t> Syntax<'t> {
    fn push(&mut self, n: &tree_sitter::Node<'t>, parent: Option<usize>, field: Option<&'t str>, ordinal: i64) {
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
            ("field", Arc::new(field) as ArrayRef), ("parent", Arc::new(UInt32Array::from(self.parent)) as ArrayRef)];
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
    pub workers: usize,
    /// Upper bound of one transaction, in Arrow bytes.
    pub flush_bytes: usize,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Outcome { Admitted, Unchanged, Failed, Unknown }
pub struct Receipt { pub key: String, pub outcome: Outcome, pub positions: i64, pub error: Option<String> }

/// What the destination already holds, read once per run.
struct Known { latest: HashMap<String, Stamp>, content: HashMap<(String, String), (i64, String, i64)>, seq: i64 }
impl Known {
    fn new(stamps: Vec<Stamp>) -> Self {
        let mut k = Known { latest: HashMap::new(), content: HashMap::new(), seq: 0 };
        for s in stamps {
            k.seq = k.seq.max(s.seq);
            let content = k.content.entry((s.key.clone(), s.version.clone())).or_insert((i64::MIN, String::new(), 0));
            if s.seq > content.0 { *content = (s.seq, s.parser.clone(), s.positions) }
            if k.latest.get(&s.key).map_or(true, |l| s.seq > l.seq) { k.latest.insert(s.key.clone(), s); }
        }
        k
    }
}

struct Ready { key: String, positions: i64, bytes: usize, replace: Option<String>, source: RecordBatch, rows: Option<(RecordBatch, RecordBatch)> }

type Read<'a> = &'a (dyn Fn(&Original) -> std::io::Result<Vec<u8>> + Sync);

/// Runs on a parser thread. `Err` is the finished receipt of a source that needs no write.
fn prepare(cfg: &Config, known: &Known, original: &Original, read: Read) -> std::result::Result<Ready, Receipt> {
    let run = || -> Result<std::result::Result<Ready, i64>> {
        let raw = read(original)?;
        let version = format!("sha256:{}", hex::encode(Sha256::digest(&raw)));
        let held = known.content.get(&(original.key.clone(), version.clone())).filter(|h| h.1 == cfg.parser);
        if let (Some(h), Some(l)) = (held, known.latest.get(&original.key)) {
            if l.version == version { return Ok(Err(h.2)) }
        }
        let identity = Identity::new(&cfg.authority, &original.key, &version);
        let source_id = canonical(&identity.id("native", "source"));
        // Bytes seen before and now current again: their rows exist, only the log entry is new.
        let (rows, positions) = match held {
            Some(h) => (None, h.2),
            None => { let r = observe(cfg, original, &raw, identity, &source_id)?; let n = r.1.num_rows() as i64; (Some(r), n) }
        };
        let replace = (rows.is_some() && known.content.contains_key(&(original.key.clone(), version.clone()))).then(|| source_id.clone());
        let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos() as i64;
        let text = |v: &str| Arc::new(StringArray::from_iter_values([v])) as ArrayRef;
        let int = |v: i64| Arc::new(Int64Array::from(vec![v])) as ArrayRef;
        let source = RecordBatch::try_new(SOURCE_SCHEMA.clone(), vec![text(&source_id), text(&cfg.authority), text(&original.key),
            text(&version), text(&cfg.parser), int(known.seq + 1), int(now), int(positions)])?;
        let bytes = source.get_array_memory_size() + rows.as_ref().map_or(0, |(o, p)| o.get_array_memory_size() + p.get_array_memory_size());
        Ok(Ok(Ready { key: original.key.clone(), positions, bytes, replace, source, rows }))
    };
    let done = |outcome, positions, error| Receipt { key: original.key.clone(), outcome, positions, error };
    match run() {
        Ok(Ok(ready)) => Ok(ready),
        Ok(Err(positions)) => Err(done(Outcome::Unchanged, positions, None)),
        Err(e) => Err(done(Outcome::Failed, 0, Some(format!("{e:#}")))),
    }
}

/// Parse one original into its observation and position rows. Nothing is delivered unless the
/// parser finished, so a partial parse cannot reach the destination.
fn observe(cfg: &Config, original: &Original, raw: &[u8], identity: Identity, source_id: &str) -> Result<(RecordBatch, RecordBatch)> {
    let mut positions = Positions::new(identity, raw.len());
    let (mut ordinals, mut kinds, mut encodings) = (vec![], StringBuilder::new(), StringBuilder::new());
    let mut payloads = LargeBinaryBuilder::new();
    let mut record = |ordinal: i64, kind: &str, encoding: &str, payload: Option<&[u8]>| {
        ordinals.push(ordinal); kinds.append_value(kind); encodings.append_value(encoding); payloads.append_option(payload);
    };
    let (mut seq, mut has_text, mut only_unsupported) = (0usize, false, true);
    let result = jitk_extractor::extract(&original.parse_as, raw, |out| {
        let kind = jitk_native_serialization::kind(&out);
        only_unsupported &= matches!(out, NativeOutput::Unsupported);
        let unit = format!("{seq}/output");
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
        seq += 1;
        Ok(())
    });
    match result {
        Ok(Completion::Complete) => {}
        Ok(Completion::Partial(why)) => bail!("partial extraction: {why}"),
        // No parser for this format: the extractor reports it and then refuses. The source keeps
        // its identity and digest, with no invented structure (UKC-17).
        Err(_) if seq > 0 && only_unsupported => {}
        Err(e) => return Err(e),
    }
    if cfg.retain_text && has_text && std::str::from_utf8(raw).is_ok() { record(-1, "source", encoding::SOURCE_TEXT, Some(raw)) }
    let n = ordinals.len();
    let observation = RecordBatch::try_new(OBSERVATION_SCHEMA.clone(), vec![
        Arc::new(StringArray::from_iter_values(std::iter::repeat(source_id).take(n))), Arc::new(Int64Array::from(ordinals)),
        Arc::new(kinds.finish()), Arc::new(encodings.finish()), Arc::new(payloads.finish())])?;
    Ok((observation, positions.finish(source_id)?))
}

// ------------------------------------------------------------------ the run

/// Admit `originals`. Keys must be distinct. Returns one receipt per original, in completion order.
pub fn ingest<S: Store>(store: &mut S, cfg: &Config, originals: &[Original], read: Read) -> Result<Vec<Receipt>> {
    let mut keys = HashSet::new();
    ensure!(originals.iter().all(|o| keys.insert(o.key.as_str())), "a source key appears twice in one run");
    let known = Known::new(store.sources()?);
    let cursor = AtomicUsize::new(0);
    let workers = cfg.workers.max(1);
    let mut receipts = Vec::with_capacity(originals.len());
    std::thread::scope(|scope| {
        // Bounded: when the destination is slower than the parsers, the parsers wait.
        let (tx, rx) = mpsc::sync_channel(workers * 2);
        for _ in 0..workers {
            let (tx, known, cursor) = (tx.clone(), &known, &cursor);
            scope.spawn(move || {
                while let Some(o) = originals.get(cursor.fetch_add(1, Ordering::Relaxed)) {
                    if tx.send(prepare(cfg, known, o, read)).is_err() { break }
                }
            });
        }
        drop(tx);
        while let Ok(first) = rx.recv() {
            let (mut group, mut bytes, mut next) = (vec![], 0, Some(first));
            while let Some(result) = next {
                match result {
                    Ok(ready) => { bytes += ready.bytes; group.push(ready) }
                    Err(receipt) => receipts.push(receipt),
                }
                next = if bytes < cfg.flush_bytes { rx.try_recv().ok() } else { None };
            }
            publish(store, group, &mut receipts);
        }
    });
    Ok(receipts)
}

fn publish<S: Store>(store: &mut S, mut group: Vec<Ready>, receipts: &mut Vec<Receipt>) {
    if group.is_empty() { return }
    let mut batch = Batch::default();
    for r in &group {
        batch.replace.extend(r.replace.clone());
        batch.source.push(r.source.clone()); // Arrow clones share their buffers
        if let Some((o, p)) = &r.rows { batch.observation.push(o.clone()); batch.position.push(p.clone()) }
    }
    let (outcome, error) = match store.publish(&batch) {
        Ok(()) => (Outcome::Admitted, None),
        Err(PublishError::Unknown(e)) => (Outcome::Unknown, Some(e)),
        // Nothing was applied: one bad source must not fail its neighbours.
        Err(PublishError::Failed(_)) if group.len() > 1 => {
            for r in group.drain(..) { publish(store, vec![r], receipts) }
            return;
        }
        Err(PublishError::Failed(e)) => (Outcome::Failed, Some(e)),
    };
    receipts.extend(group.into_iter().map(|r| Receipt { key: r.key, outcome, positions: r.positions, error: error.clone() }));
}

// ------------------------------------------------------------------ any ADBC destination

#[cfg(feature = "adbc")]
pub mod adbc {
    //! Bulk append through Arrow Database Connectivity: the driver chooses its native mechanism.
    use super::*;
    use adbc_core::options::{IngestMode, OptionConnection, OptionStatement};
    use adbc_core::{Connection, Optionable, Statement};
    use arrow_array::{cast::AsArray, types::Int64Type, RecordBatchIterator};
    use arrow_cast::cast;

    pub struct AdbcStore<C>(C);
    impl<C: Connection> AdbcStore<C> {
        /// Creates missing tables by appending empty batches; the driver maps the Arrow types.
        /// Drivers do not create keys. Add a unique index on `kp_position.id` if other programs
        /// also write to these tables.
        pub fn open(mut connection: C) -> Result<Self> {
            connection.set_option(OptionConnection::AutoCommit, "false".into())?;
            let mut store = AdbcStore(connection);
            for (table, schema) in [(SOURCE, &*SOURCE_SCHEMA), (OBSERVATION, &*OBSERVATION_SCHEMA), (POSITION, &*POSITION_SCHEMA)] {
                store.append(table, &[RecordBatch::new_empty(schema.clone())])?;
            }
            store.0.commit()?;
            Ok(store)
        }
        fn append(&mut self, table: &str, batches: &[RecordBatch]) -> Result<()> {
            let Some(first) = batches.first() else { return Ok(()) };
            let rows = RecordBatchIterator::new(batches.to_vec().into_iter().map(Ok), first.schema());
            let mut statement = self.0.new_statement()?;
            statement.set_option(OptionStatement::TargetTable, table.into())?;
            statement.set_option(OptionStatement::IngestMode, IngestMode::CreateAppend.into())?;
            statement.bind_stream(Box::new(rows))?;
            statement.execute_update()?;
            Ok(())
        }
        fn write(&mut self, batch: &Batch) -> Result<()> {
            if !batch.replace.is_empty() {
                // Canonical ids are `ukc:v1:` plus hexadecimal, so they need no escaping.
                let ids = batch.replace.iter().map(|id| format!("'{id}'")).collect::<Vec<_>>().join(",");
                for table in [OBSERVATION, POSITION] {
                    let mut statement = self.0.new_statement()?;
                    statement.set_sql_query(format!("DELETE FROM {table} WHERE source_id IN ({ids})"))?;
                    statement.execute_update()?;
                }
            }
            self.append(OBSERVATION, &batch.observation)?;
            self.append(POSITION, &batch.position)?;
            self.append(SOURCE, &batch.source)
        }
    }
    impl<C: Connection> Store for AdbcStore<C> {
        fn sources(&mut self) -> Result<Vec<Stamp>> {
            let mut statement = self.0.new_statement()?;
            statement.set_sql_query(format!("SELECT key, version, parser, seq, positions FROM {SOURCE}"))?;
            let mut out = vec![];
            for batch in statement.execute()? {
                let batch = batch?;
                // Drivers differ in the string and integer widths they return.
                let text = |i: usize| cast(batch.column(i), &DataType::Utf8);
                let int = |i: usize| cast(batch.column(i), &DataType::Int64);
                let (key, version, parser, seq, positions) = (text(0)?, text(1)?, text(2)?, int(3)?, int(4)?);
                for i in 0..batch.num_rows() {
                    out.push(Stamp { key: key.as_string::<i32>().value(i).into(), version: version.as_string::<i32>().value(i).into(),
                        parser: parser.as_string::<i32>().value(i).into(), seq: seq.as_primitive::<Int64Type>().value(i),
                        positions: positions.as_primitive::<Int64Type>().value(i) });
                }
            }
            Ok(out)
        }
        fn publish(&mut self, batch: &Batch) -> std::result::Result<(), PublishError> {
            if let Err(e) = self.write(batch) {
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
mod tests {
    use super::*;
    use arrow_array::cast::AsArray;

    /// The precomputed prefix must not change any published id.
    #[test]
    fn identity_matches_the_contract() {
        for unit in ["source", "0/node/7", "é\"\\\n"] {
            let whole = serde_json::to_string(&["ukc/1", "repo:x", "dir/ä.md", "sha256:00", "kind", unit]).unwrap();
            assert_eq!(Identity::new("repo:x", "dir/ä.md", "sha256:00").id("kind", unit), <[u8; 32]>::from(Sha256::digest(whole)));
        }
    }

    #[derive(Default)]
    struct Memory { stamps: Vec<(String, String, String, i64, i64)>, positions: Vec<String>, commits: usize }
    impl Store for Memory {
        fn sources(&mut self) -> Result<Vec<Stamp>> {
            Ok(self.stamps.iter().cloned().map(|(key, version, parser, seq, positions)| Stamp { key, version, parser, seq, positions }).collect())
        }
        fn publish(&mut self, b: &Batch) -> std::result::Result<(), PublishError> {
            assert!(b.replace.is_empty());
            for s in &b.source {
                let text = |i: usize| s.column(i).as_string::<i32>().value(0).to_string();
                let int = |i: usize| s.column(i).as_primitive::<arrow_array::types::Int64Type>().value(0);
                self.stamps.push((text(2), text(3), text(4), int(5), int(7)));
            }
            for p in &b.position { self.positions.extend(p.column(0).as_string::<i32>().iter().flatten().map(str::to_string)) }
            self.commits += 1;
            Ok(())
        }
    }

    /// Repeats write nothing; a change only adds; a revert adds one log row and no positions.
    #[test]
    fn repeat_change_revert() {
        let cfg = Config { authority: "t".into(), parser: "p1".into(), retain_text: true, workers: 2, flush_bytes: 1 << 20 };
        let originals = [Original { key: "a.py".into(), parse_as: "a.py".into() }];
        let mut store = Memory::default();
        let run = |store: &mut Memory, body: &'static str| ingest(store, &cfg, &originals, &|_| Ok(body.as_bytes().to_vec())).unwrap()[0].outcome;
        assert_eq!(run(&mut store, "def f(): pass\n"), Outcome::Admitted);
        let (rows, commits) = (store.positions.len(), store.commits);
        for _ in 0..3 { assert_eq!(run(&mut store, "def f(): pass\n"), Outcome::Unchanged) }
        assert_eq!((store.positions.len(), store.commits), (rows, commits));
        assert_eq!(run(&mut store, "def g(): pass\n"), Outcome::Admitted);
        let changed = store.positions.len();
        assert!(changed > rows);
        assert_eq!(run(&mut store, "def f(): pass\n"), Outcome::Admitted);
        assert_eq!(store.positions.len(), changed);
        assert_eq!(store.positions.iter().collect::<HashSet<_>>().len(), changed, "ids are unique");
    }
}
