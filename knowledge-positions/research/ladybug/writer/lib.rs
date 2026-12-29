//! Access it. Parse it. Emit it. Write KP. Done. Destination: Ladybug.
//!
//! It writes into a database created by JITK's
//! `native_create_database_ladybug`. That database already says whose it is and where its originals
//! are, and has a table for everything written here (`../runtime/src/schema.rs`); none is added.
//! Rows are handed to Ladybug as Parquet and created by query (`LOAD FROM ... CREATE`), in one transaction per
//! group. Not by its bulk loader: rows from `COPY` are not in Ladybug's log, so a process killed between the
//! commit and the end of the checkpoint that must follow left a database that no longer opened (lbug 0.23.1).
//! Vectors the parser supplied are stored on their positions, with the hashes that bind them to their text.
//! All other vectors and ownership hashes stay empty: they belong to touch 1. `spanHash` is written, because
//! `resolve` proves a passage against the original with it.
use std::collections::HashMap;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use anyhow::{bail, ensure, Context, Result};
use arrow_array::types::UInt64Type;
use arrow_array::{Array, ArrayRef, BooleanArray, Float64Array, Int32Array, Int64Array, LargeBinaryArray, LargeStringArray, ListArray, RecordBatch, StringArray, StructArray, UInt64Array};
use arrow_buffer::OffsetBuffer;
use arrow_cast::cast;
use arrow_schema::{DataType, Field};
use jitk_knowledge_writer::{Completeness, Held, PublishError, Source, Store};
use lbug::{Connection, Database, LogicalType, Value};
use parquet::arrow::ArrowWriter;
use serde_json::{json, Value as Json};

pub struct Ladybug<'a> { conn: Connection<'a>, staging: PathBuf, pub commits: usize, held: HashMap<String, Held> }
impl<'a> Ladybug<'a> {
    pub fn open(db: &'a Database, staging: PathBuf) -> Result<Self> {
        std::fs::create_dir_all(&staging)?;
        let mut store = Ladybug { conn: Connection::new(db)?, staging, commits: 0, held: HashMap::new() };
        // One read of what is already held, not one per source.
        for r in store.run("MATCH (r:JReceipt),(n:JNative) WHERE n.sourceKey=r.sourceKey AND n.version=r.version RETURN r.sourceKey, r.version, n.payload", vec![])? {
            let field = |name| recorded(&r[2], name).unwrap_or_default();
            let completion = if field("completion") == "complete" { Completeness::Complete } else { Completeness::PartialOrFailed };
            store.held.insert(r[0].to_string(), Held { version: r[1].to_string(), parser: field("parser"), extractor: field("extractor"), completion });
        }
        Ok(store)
    }
    /// The authority and originals root the database was created with.
    pub fn scope(&self) -> Result<(String, String)> {
        let rows = self.run("MATCH (n:JConfig {id:'scope'}) RETURN n.value", vec![])?;
        let value = &rows.first().context("not a JITK database: no scope")?[0];
        Ok((recorded(value, "authority").context("no authority")?, recorded(value, "root").context("no root")?))
    }
    /// Records where a remote source is read again, as the JITK runtime's own scan records it: resolve and
    /// verify read the original from this address. A recorded source keeps its address and mode.
    pub fn register(&self, key: &str, url: &str, html: bool) -> Result<()> {
        let id = format!("remote:{key}");
        if let Some(held) = self.run("MATCH (c:JConfig {id:$id}) RETURN c.value", vec![("id", Value::String(id.clone()))])?.first() {
            let (at, mode) = (recorded(&held[0], "url"), recorded(&held[0], "mode"));
            ensure!(at.as_deref() == Some(url) && mode.as_deref() == Some("ingest"), "{url} is already registered in {} mode; it never changes silently", mode.unwrap_or_default());
            return Ok(())
        }
        let mut meta = json!({"url": url, "mode": "ingest"});
        if html { meta["parser_hint"] = json!("html") }
        let mut value = Typed::default();
        value.push(-1, "", &meta);
        self.load("JConfig", &[RecordBatch::try_from_iter_with_nullable([
            ("id", Arc::new(StringArray::from(vec![id])) as ArrayRef, true), ("value", value.finish(usize::MAX)?, true)])?])
    }
    pub fn run(&self, query: &str, params: Vec<(&str, Value)>) -> Result<Vec<Vec<Value>>> { self.rows().run(query, params) }
    fn load(&self, table: &str, batches: &[RecordBatch]) -> Result<()> { self.rows().load(table, batches) }
    fn rows(&self) -> Rows<'_, 'a> { Rows { conn: &self.conn, staging: &self.staging } }
    fn write(&self, sources: &[Source]) -> Result<()> {
        for s in sources {
            if self.held.contains_key(&s.key) {
                self.run("MATCH (n:JNative),(c:JNativeChunk) WHERE n.sourceKey=$k AND c.observationId=n.id DELETE c", vec![("k", Value::String(s.key.clone()))])?;
                self.run("MATCH (n:JNative) WHERE n.sourceKey=$k DELETE n", vec![("k", Value::String(s.key.clone()))])?;
                // Accepted discoveries are durable, so what carries one (touch 2 and up) is retired. All else is
                // disposable (core/lifecycle.md) and written again.
                let key = || vec![("k", Value::String(s.key.clone()))];
                self.run("MATCH (n:JItem) WHERE n.sourceKey=$k SET n.active=false", key())?;
                self.run("MATCH (n:JItem) WHERE n.sourceKey=$k AND n.touch<2 AND NOT EXISTS { MATCH (n)-[e:JEdge]-() WHERE e.origin='accepted-discovery' } DETACH DELETE n", key())?;
                self.run("MATCH (r:JReceipt {sourceKey:$k}) DELETE r", key())?;
            }
        }
        self.rows().insert(sources, &Kept::new())
    }
}

/// Row writes on a connection the caller holds, inside the caller's transaction. JITK's own runtime uses
/// this: it already owns the database, its lock and the transaction that retires the earlier version.
pub struct Rows<'c, 'a> { pub conn: &'c Connection<'a>, pub staging: &'c Path }
/// Positions already in the database that the source's rows must not replace, with their span hash and text.
pub type Kept = HashMap<String, (Option<String>, Option<String>)>;
impl Rows<'_, '_> {
    fn run(&self, query: &str, params: Vec<(&str, Value)>) -> Result<Vec<Vec<Value>>> {
        let mut statement = self.conn.prepare(query)?;
        Ok(self.conn.execute(&mut statement, params)?.collect::<std::result::Result<_, _>>()?)
    }
    fn load(&self, table: &str, batches: &[RecordBatch]) -> Result<()> {
        if batches.iter().all(|b| b.num_rows() == 0) { return Ok(()) }
        let stage = tracing::info_span!("stage", table).entered();
        let path = self.staging.join(format!("{table}.parquet"));
        let mut out = ArrowWriter::try_new(std::fs::File::create(&path)?, batches[0].schema(), None)?;
        for b in batches { out.write(b)? }
        out.close()?;
        drop(stage);
        let _load = tracing::info_span!("kp_native_write", table).entered();
        let path = path.to_str().context("staging path is not UTF-8")?.replace('\'', "\\'");
        // Each Parquet column is named after the property it fills; an edge also has its two ends.
        let schema = batches[0].schema();
        let fill = schema.fields().iter().map(|f| f.name().as_str()).filter(|n| !matches!(*n, "from" | "to")).map(|n| format!("`{n}`:`{n}`")).collect::<Vec<_>>().join(",");
        let create = if schema.index_of("from").is_ok() { format!("MATCH (a:JItem {{id:`from`}}),(b:JItem {{id:`to`}}) CREATE (a)-[:{table} {{{fill}}}]->(b)") } else { format!("CREATE (:{table} {{{fill}}})") };
        self.conn.query(&format!("LOAD FROM '{path}' {create}")).with_context(|| format!("load {table}"))?;
        std::fs::remove_file(self.staging.join(format!("{table}.parquet")))?;
        Ok(())
    }
    /// The supplied vectors, as JITK's Model2Vec profile (`semanticVec`). JITK compares a vector only within
    /// its declared space and while it is bound to its position's record (`candidateInput`), so these
    /// positions get their record hashes here; touch 1 checks them (`../runtime/src/enrich.rs`).
    fn vectors(&self, s: &Source, kept: &Kept) -> Result<()> {
        let Some(space) = s.vector_space.as_ref().filter(|_| !s.vectors.is_empty()) else { return Ok(()) };
        let (p, original) = (&s.position, source_text(s));
        let (ids, kinds) = (column::<StringArray>(p, "id")?, column::<StringArray>(p, "kind")?);
        let (names, lexical) = (column::<LargeStringArray>(p, "name")?, column::<LargeStringArray>(p, "lexical")?);
        let (starts, ends) = (column::<Int64Array>(p, "start_byte")?, column::<Int64Array>(p, "end_byte")?);
        let sha = |text: &str| hex::encode(Sha256::digest(text));
        let machine = sha("[]"); // no findings yet
        let mut rows = vec![];
        for (i, vector) in &s.vectors {
            let i = *i;
            if kept.contains_key(ids.value(i)) { continue }
            ensure!(vector.len() == 256 && vector.iter().all(|x| x.is_finite()), "{}: the JITK schema holds vectors of 256 finite numbers", s.key);
            let span = original.filter(|_| starts.is_valid(i) && ends.is_valid(i)).and_then(|t| t.get(starts.value(i) as usize..ends.value(i) as usize));
            // As touch 1 reads them: the span's text where the original is kept, else the recorded words;
            // and the name `items` stores.
            let recorded = lexical.is_valid(i).then(|| lexical.value(i));
            let text = span.or(recorded);
            let name = names.is_valid(i).then(|| names.value(i)).or_else(|| recorded.filter(|_| matches!(kinds.value(i), "title" | "section_header")));
            // Keys in sorted order: the hash is over the canonical JSON.
            // Must equal the runtime's (../runtime/src/enrich.rs), or touch 1 refuses the whole source (corrupt_record).
            let author = sha(&format!(r#"{{"kind":{},"native":null,"values":{{"lexical":{},"name":{}}}}}"#,
                json!(kinds.value(i)), json!(text), json!(name)));
            let logical = sha(&format!(r#"["{author}","{machine}"]"#));
            rows.push(Value::Struct(vec![("id".into(), Value::String(ids.value(i).into())), ("author".into(), Value::String(author)), ("logical".into(), Value::String(logical)),
                ("v".into(), Value::List(LogicalType::Float, vector.iter().map(|x| Value::Float(*x)).collect()))]));
        }
        let ty = LogicalType::Struct { fields: vec![("id".into(), LogicalType::String), ("author".into(), LogicalType::String), ("logical".into(), LogicalType::String),
            ("v".into(), LogicalType::List { child_type: Box::new(LogicalType::Float) })] };
        // `pi2:` is JITK's marker of the text a profile is made from (`PROFILE_MARKER` in ../runtime/src/text.rs).
        self.run("UNWIND $rows AS row MATCH (n:JItem {id:row.id}) SET n.authorHash=row.author, n.machineHash=$machine, n.logicalHash=row.logical,
            n.semanticVec=CAST(row.v AS FLOAT[256]), n.semanticSpace=$space, n.candidateInput=concat('pi2:', row.logical)",
            vec![("rows", Value::List(ty, rows)), ("machine", Value::String(machine)), ("space", Value::String(space.clone()))])?;
        Ok(())
    }
    /// All rows of sources the database does not hold in this version, except the positions in `kept`: those
    /// carry an accepted discovery, which stays only on the same text.
    pub fn insert(&self, sources: &[Source], kept: &Kept) -> Result<()> {
        std::fs::create_dir_all(self.staging)?;
        let text = |f: &dyn Fn(&Source) -> Option<String>| Arc::new(sources.iter().map(f).collect::<StringArray>()) as ArrayRef;
        let emit = tracing::info_span!("kp_construct").entered();
        let observed = sources.iter().map(observation).collect::<Result<Vec<_>>>()?;
        let items = sources.iter().map(|s| without(items(s)?, kept)).collect::<Result<Vec<_>>>()?;
        let edges = sources.iter().map(edges).collect::<Result<Vec<_>>>()?;
        drop(emit);
        self.load("JNativeChunk", &observed.iter().map(|o| o.values.clone()).collect::<Vec<_>>())?;
        self.load("JNativeChunk", &observed.iter().flat_map(|o| o.trees.clone()).collect::<Vec<_>>())?;
        self.load("JNative", &sources.iter().zip(&observed).map(|(s, o)| Ok(RecordBatch::try_from_iter_with_nullable([
            ("id", same(&s.source_id, 1), true), ("sourceKey", same(&s.key, 1), true), ("version", same(&s.version, 1), true),
            ("payload", o.record.clone(), true), ("sourceText", Arc::new(StringArray::from(vec![source_text(s)])) as ArrayRef, true)])?)).collect::<Result<Vec<_>>>()?)?;
        self.load("JReceipt", &[RecordBatch::try_from_iter_with_nullable([
            ("sourceKey", text(&|s| Some(s.key.clone())), true), ("version", text(&|s| Some(s.version.clone())), true),
            ("count", Arc::new(Int64Array::from_iter_values(sources.iter().map(|s| s.position.num_rows() as i64))) as ArrayRef, true)])?])?;
        self.load("JItem",
            &items)?;
        for s in sources { self.vectors(s, kept)? }
        self.load("JEdge", &edges)
    }
}
fn without(items: RecordBatch, kept: &Kept) -> Result<RecordBatch> {
    if kept.is_empty() { return Ok(items) }
    let (ids, units) = (column::<StringArray>(&items, "id")?, column::<StringArray>(&items, "unitKey")?);
    let (hashes, texts) = (column::<StringArray>(&items, "spanHash")?, column::<LargeStringArray>(&items, "lexical")?);
    let new = ids.iter().enumerate().map(|(i, id)| {
        let Some((hash, text)) = id.and_then(|id| kept.get(id)) else { return Ok(Some(true)) };
        let same = match hash { Some(h) => hashes.is_valid(i) && hashes.value(i) == h, None => text.as_deref() == texts.is_valid(i).then(|| texts.value(i)) };
        ensure!(same, "{} carries an accepted discovery, and its text would change under the current parser settings; nothing was written", units.value(i));
        Ok(Some(false))
    }).collect::<Result<BooleanArray>>()?;
    Ok(arrow_select::filter::filter_record_batch(&items, &new)?)
}
fn column<'a, T: 'static>(batch: &'a RecordBatch, name: &str) -> Result<&'a T> {
    batch.column_by_name(name).and_then(|c| c.as_any().downcast_ref::<T>()).with_context(|| format!("column {name}"))
}
fn same(value: &str, rows: usize) -> ArrayRef { Arc::new(StringArray::from_iter_values(std::iter::repeat_n(value, rows))) }

/// The source's own text, when the writer kept it (observation ordinal -1).
fn source_text(s: &Source) -> Option<&str> {
    let ordinals = column::<Int64Array>(&s.observation, "ordinal").ok()?;
    let at = ordinals.values().iter().position(|n| *n == -1)?;
    std::str::from_utf8(column::<LargeBinaryArray>(&s.observation, "payload").ok()?.value(at)).ok()
}

/// JITK also locates text by character, and finds a heading by its name, which is its own text.
fn items(s: &Source) -> Result<RecordBatch> {
    let (p, n) = (&s.position, s.position.num_rows());
    let text = source_text(s);
    // Characters before each byte. Not needed when every character is one byte.
    let before: Option<Vec<i64>> = text.filter(|t| !t.is_ascii()).map(|t| {
        let mut count = 0;
        let mut out: Vec<i64> = t.bytes().map(|b| { let c = count; count += i64::from(b & 0xC0 != 0x80); c }).collect();
        out.push(count);
        out
    });
    let chars = |name: &str| -> Result<ArrayRef> {
        let bytes = column::<Int64Array>(p, name)?;
        Ok(Arc::new(bytes.iter().map(|b| b.filter(|_| text.is_some()).map(|b| before.as_ref().map_or(b, |m| m[b as usize]))).collect::<Int64Array>()))
    };
    let (kinds, names, lexical) = (column::<StringArray>(p, "kind")?, column::<LargeStringArray>(p, "name")?, column::<LargeStringArray>(p, "lexical")?);
    let names: LargeStringArray = (0..n).map(|i| {
        let heading = matches!(kinds.value(i), "title" | "section_header") && lexical.is_valid(i);
        if names.is_valid(i) { Some(names.value(i)) } else { heading.then(|| lexical.value(i)) }
    }).collect();
    // The source's own span is the whole file, which `version` already hashes.
    let (starts, ends) = (column::<Int64Array>(p, "start_byte")?, column::<Int64Array>(p, "end_byte")?);
    let hashes: StringArray = (0..n).map(|i| {
        if kinds.value(i) == "source" { return s.version.strip_prefix("sha256:").map(str::to_string) }
        let span = text.filter(|_| starts.is_valid(i) && ends.is_valid(i))?.as_bytes().get(starts.value(i) as usize..ends.value(i) as usize)?;
        Some(hex::encode(Sha256::digest(span)))
    }).collect();
    let as_is = |name: &str| p.column_by_name(name).cloned().with_context(|| format!("column {name}"));
    let no = || Arc::new(BooleanArray::from(vec![false; n])) as ArrayRef;
    Ok(RecordBatch::try_from_iter_with_nullable([
        ("id", as_is("id")?, true), ("sourceKey", same(&s.key, n), true), ("version", same(&s.version, n), true),
        ("active", Arc::new(BooleanArray::from(vec![true; n])) as ArrayRef, true), ("kind", as_is("kind")?, true), ("unitKey", as_is("unit")?, true),
        ("startByte", as_is("start_byte")?, true), ("endByte", as_is("end_byte")?, true), ("startChar", chars("start_byte")?, true), ("endChar", chars("end_byte")?, true),
        ("nameFromSpan", no(), true), ("locationUnit", same("utf8-byte", n), true), ("name", Arc::new(names) as ArrayRef, true), ("lexical", as_is("lexical")?, true),
        ("nativeId", same(&s.source_id, n), true), ("spanHash", Arc::new(hashes) as ArrayRef, true), ("touch", Arc::new(Int32Array::from(vec![0; n])) as ArrayRef, true), ("hasLink", Arc::new((0..n).map(|i| Some(s.linked.contains(&i))).collect::<BooleanArray>()) as ArrayRef, true)])?)
}

/// The parser's own containment. Every row but the source itself has a parent, and only one.
fn edges(s: &Source) -> Result<RecordBatch> {
    let p = &s.position;
    let parents = column::<StringArray>(p, "parent_id")?;
    let child: BooleanArray = (0..p.num_rows()).map(|i| Some(parents.is_valid(i))).collect();
    let p = arrow_select::filter::filter_record_batch(p, &child)?;
    let n = p.num_rows();
    let c = |name: &str| p.column_by_name(name).cloned().with_context(|| format!("column {name}"));
    Ok(RecordBatch::try_from_iter_with_nullable([
        ("from", c("parent_id")?, true), ("to", c("id")?, true), ("edgeKey", c("id")?, true), ("predicate", same("contains", n), true),
        ("origin", same("native-parser", n), true), ("qualification", same("observed", n), true), ("ordinal", c("ordinal")?, true),
        ("childKey", c("unit")?, true), ("sourceVersion", same(&s.version, n), true)])?)
}

/// JITK's row limit per `JNativeChunk` list.
const CHUNK: usize = 2048;

/// JITK's typed form of a JSON value (`native_values`): one row per value, parents first.
#[derive(Default)]
struct Typed { parent: Vec<i64>, field: Vec<String>, tag: Vec<&'static str>, text: Vec<String>, integer: Vec<i64>, real: Vec<f64>, flag: Vec<bool> }
impl Typed {
    fn row(&mut self, parent: i64, field: &str, tag: &'static str, text: String, integer: i64, real: f64, flag: bool) -> i64 {
        self.parent.push(parent); self.field.push(field.into()); self.tag.push(tag); self.text.push(text);
        self.integer.push(integer); self.real.push(real); self.flag.push(flag);
        self.parent.len() as i64 - 1
    }
    fn push(&mut self, parent: i64, field: &str, v: &Json) -> i64 {
        let none = String::new;
        match v {
            Json::Null => self.row(parent, field, "null", none(), 0, 0.0, false),
            Json::Bool(b) => self.row(parent, field, "bool", none(), 0, 0.0, *b),
            Json::String(s) => self.row(parent, field, "string", s.clone(), 0, 0.0, false),
            Json::Number(n) => match (n.as_i64(), n.as_u64()) {
                (Some(i), _) => self.row(parent, field, "int", none(), i, 0.0, false),
                (_, Some(u)) => self.row(parent, field, "bigint", u.to_string(), 0, 0.0, false),
                _ => self.row(parent, field, "real", none(), 0, n.as_f64().unwrap_or(0.0), false),
            },
            Json::Object(m) => { let at = self.row(parent, field, "object", none(), 0, 0.0, false); for (k, x) in m { self.push(at, k, x); } at }
            Json::Array(a) => { let at = self.row(parent, field, "list", none(), 0, 0.0, false); for x in a { self.push(at, "", x); } at }
        }
    }
    /// One list per `size` rows.
    fn finish(self, size: usize) -> Result<ArrayRef> {
        let n = self.parent.len();
        lists(StructArray::try_from(vec![
            ("parent", Arc::new(Int64Array::from(self.parent)) as ArrayRef), ("field", Arc::new(StringArray::from(self.field)) as ArrayRef),
            ("tag", Arc::new(StringArray::from(self.tag)) as ArrayRef), ("owner", Arc::new(Int64Array::from(vec![-1; n])) as ArrayRef),
            ("text", Arc::new(StringArray::from(self.text)) as ArrayRef), ("integer", Arc::new(Int64Array::from(self.integer)) as ArrayRef),
            ("real", Arc::new(Float64Array::from(self.real)) as ArrayRef), ("flag", Arc::new(BooleanArray::from(self.flag)) as ArrayRef)])?, size)
    }
}
fn lists(rows: StructArray, size: usize) -> Result<ArrayRef> {
    let n = rows.len();
    let lengths = (0..n.div_ceil(size)).map(|i| size.min(n - i * size));
    Ok(Arc::new(ListArray::try_new(Arc::new(Field::new("item", rows.data_type().clone(), true)), OffsetBuffer::from_lengths(lengths), Arc::new(rows), None)?))
}

/// One syntax node as JSON, keys in canonical order: what JITK recomputes the digest from.
#[derive(serde::Serialize)]
struct Node<'a> {
    child_count: u64, descendant_count: u64, end_byte: u64, end_point: [u64; 2], error: bool, extra: bool, field: Option<&'a str>, grammar_id: u64,
    grammar_name: &'a str, has_changes: bool, has_error: bool, kind: &'a str, kind_id: u64, missing: bool, named: bool, named_child_count: u64, native_id: u64,
    next_parse_state: u64, ordinal: u64, parent: Option<u64>, parse_state: u64, start_byte: u64, start_point: [u64; 2],
}

struct Observed { record: ArrayRef, values: RecordBatch, trees: Vec<RecordBatch> }

/// The parser output as JITK records it: JSON as typed values, syntax nodes as typed columns, and one
/// digest over the canonical JSON of the whole.
fn observation(s: &Source) -> Result<Observed> {
    let o = &s.observation;
    let (ordinals, kinds, encodings, payloads) = (column::<Int64Array>(o, "ordinal")?, column::<StringArray>(o, "kind")?, column::<StringArray>(o, "encoding")?, column::<LargeBinaryArray>(o, "payload")?);
    let (mut typed, mut digest, mut trees) = (Typed::default(), Vec::new(), vec![]);
    let head = json!({"completion": s.completion.as_str(), "diagnostic": s.diagnostic, "parser": s.parser});
    let root = typed.push(-1, "", &head);
    let list = typed.push(root, "payload", &json!([]));
    digest.extend_from_slice(head.to_string().trim_end_matches('}').as_bytes());
    digest.extend_from_slice(b",\"payload\":[");
    for i in (0..o.num_rows()).filter(|i| ordinals.value(*i) >= 0) {
        let (kind, ordinal) = (kinds.value(i), ordinals.value(i));
        let row = typed.push(list, "", &json!({"kind": kind, "ordinal": ordinal}));
        if digest.last() != Some(&b'[') { digest.push(b',') }
        digest.extend_from_slice(json!({"kind": kind, "ordinal": ordinal}).to_string().trim_end_matches('}').as_bytes());
        digest.extend_from_slice(b",\"payload\":");
        match encodings.value(i) {
            "json" => {
                let mut value: Json = serde_json::from_slice(payloads.value(i))?;
                value.sort_all_objects();
                serde_json::to_writer(&mut digest, &value)?;
                typed.push(row, "payload", &value);
            }
            // The parser returned the source text itself, which `sourceText` holds once.
            "same-as-source" => {
                let text = source_text(s).context("no source text")?;
                serde_json::to_writer(&mut digest, text)?;
                typed.row(row, "payload", "source_span", String::new(), 0, text.chars().count() as f64, false);
            }
            "arrow-ipc" => {
                let (nodes, ranges) = syntax(payloads.value(i), &mut digest)?;
                typed.push(row, "payload", &json!({"nodes": [], "ranges": ranges}));
                trees.push((ordinal, lists(nodes, CHUNK)?));
            }
            other => bail!("unknown observation encoding {other}"),
        }
        digest.push(b'}');
    }
    digest.extend_from_slice(b"]}");
    let mut count = 0;
    let mut place = |n: usize| {
        let at = count..count + n as i64;
        count = at.end;
        let ids: StringArray = at.clone().map(|c| Some(format!("{}:{c}", s.source_id))).collect();
        [("id", Arc::new(ids) as ArrayRef, true), ("observationId", same(&s.source_id, n), true), ("ordinal", Arc::new(Int64Array::from_iter_values(at)) as ArrayRef, true)]
    };
    let values = typed.finish(CHUNK)?;
    let values = RecordBatch::try_from_iter_with_nullable(place(values.len()).into_iter().chain([("payload", values, true)]))?;
    let trees = trees.into_iter().map(|(ordinal, nodes)| {
        let n = nodes.len();
        Ok(RecordBatch::try_from_iter_with_nullable(place(n).into_iter().chain([("treeOrdinal", Arc::new(Int64Array::from(vec![ordinal; n])) as ArrayRef, true), ("treeNodes", nodes, true)]))?)
    }).collect::<Result<Vec<_>>>()?;
    let mut record = Typed::default();
    record.push(-1, "", &json!({"storage": "native-typed-v1", "sha256": hex::encode(Sha256::digest(&digest)), "count": count, "completion": s.completion.as_str(),
        "parser": s.parser, "extractor": s.extractor, "parser_key": s.key,
        "x-temporal": [{"native_time": format!("{}.{:09}", s.observed_unix_ns / 1_000_000_000, s.observed_unix_ns % 1_000_000_000), "time_basis": "unix_epoch_seconds_utc"}]}));
    Ok(Observed { record: record.finish(usize::MAX)?, values, trees })
}

/// The writer's syntax columns in `JNativeChunk.treeNodes` order, and their JSON into the digest.
fn syntax(ipc: &[u8], digest: &mut Vec<u8>) -> Result<(StructArray, Json)> {
    let batch = arrow_ipc::reader::StreamReader::try_new(ipc, None)?.next().context("empty syntax stream")??;
    let ranges: Json = serde_json::from_str(batch.schema().metadata().get("included_ranges").context("included_ranges")?)?;
    let n = batch.num_rows();
    let to = |name: &str, t: &DataType| -> Result<ArrayRef> { Ok(cast(batch.column_by_name(name).with_context(|| format!("column {name}"))?, t)?) };
    let mut out: Vec<(&str, ArrayRef)> = vec![];
    for c in ["kind", "grammar_name", "field"] { out.push((c, to(c, &DataType::Utf8)?)) }
    for c in ["kind_id", "grammar_id", "native_id", "parse_state", "next_parse_state", "start_byte", "end_byte", "parent", "ordinal", "child_count", "named_child_count", "descendant_count"] { out.push((c, to(c, &DataType::UInt64)?)) }
    for c in ["named", "extra", "missing", "error", "has_error", "has_changes"] { out.push((c, to(c, &DataType::Boolean)?)) }
    for (c, a, b) in [("start_point", "start_row", "start_column"), ("end_point", "end_row", "end_column")] {
        let (a, b) = (to(a, &DataType::UInt64)?, to(b, &DataType::UInt64)?);
        let (a, b) = (a.as_any().downcast_ref::<UInt64Array>().context(c)?, b.as_any().downcast_ref::<UInt64Array>().context(c)?);
        out.push((c, Arc::new(ListArray::from_iter_primitive::<UInt64Type, _, _>((0..n).map(|i| Some([Some(a.value(i)), Some(b.value(i))])))) as ArrayRef));
    }
    let get = |c: &str| &out.iter().find(|(n, _)| *n == c).expect("listed above").1;
    let (text, number, flag) = (|c| get(c).as_any().downcast_ref::<StringArray>().expect("cast above"), |c| get(c).as_any().downcast_ref::<UInt64Array>().expect("cast above"), |c| get(c).as_any().downcast_ref::<BooleanArray>().expect("cast above"));
    let raw = |c: &str| to(c, &DataType::UInt64).map(|a| a.as_any().downcast_ref::<UInt64Array>().expect("cast").clone());
    let (kind, grammar_name, field, parent) = (text("kind"), text("grammar_name"), text("field"), number("parent"));
    let [child_count, descendant_count, end_byte, grammar_id, kind_id, named_child_count, native_id, next_parse_state, ordinal, parse_state, start_byte] =
        ["child_count", "descendant_count", "end_byte", "grammar_id", "kind_id", "named_child_count", "native_id", "next_parse_state", "ordinal", "parse_state", "start_byte"].map(number);
    let [error, extra, has_changes, has_error, missing, named] = ["error", "extra", "has_changes", "has_error", "missing", "named"].map(flag);
    let (start_row, start_column, end_row, end_column) = (raw("start_row")?, raw("start_column")?, raw("end_row")?, raw("end_column")?);
    digest.extend_from_slice(b"{\"nodes\":[");
    for i in 0..n {
        if i > 0 { digest.push(b',') }
        serde_json::to_writer(&mut *digest, &Node {
            child_count: child_count.value(i), descendant_count: descendant_count.value(i), end_byte: end_byte.value(i), end_point: [end_row.value(i), end_column.value(i)],
            error: error.value(i), extra: extra.value(i), field: field.is_valid(i).then(|| field.value(i)), grammar_id: grammar_id.value(i), grammar_name: grammar_name.value(i),
            has_changes: has_changes.value(i), has_error: has_error.value(i), kind: kind.value(i), kind_id: kind_id.value(i), missing: missing.value(i), named: named.value(i),
            named_child_count: named_child_count.value(i), native_id: native_id.value(i), next_parse_state: next_parse_state.value(i), ordinal: ordinal.value(i),
            parent: parent.is_valid(i).then(|| parent.value(i)), parse_state: parse_state.value(i), start_byte: start_byte.value(i), start_point: [start_row.value(i), start_column.value(i)] })?;
    }
    digest.extend_from_slice(b"],\"ranges\":");
    let mut sorted = ranges.clone();
    sorted.sort_all_objects();
    serde_json::to_writer(&mut *digest, &sorted)?;
    digest.push(b'}');
    Ok((StructArray::try_from(out)?, ranges))
}

/// A text field of a value JITK recorded in its typed form.
fn recorded(value: &Value, name: &str) -> Option<String> {
    let Value::List(_, rows) = value else { return None };
    rows.iter().find_map(|r| {
        let Value::Struct(f) = r else { return None };
        let get = |k: &str| f.iter().find(|(n, _)| n == k).map(|(_, v)| v.to_string());
        (get("field").as_deref() == Some(name)).then(|| get("text"))?
    })
}

impl Store for Ladybug<'_> {
    fn held(&mut self, _authority: &str, key: &str) -> Result<Option<Held>> { Ok(self.held.get(key).cloned()) }
    fn publish(&mut self, sources: &[Source]) -> std::result::Result<(), PublishError> {
        let failed = |e: String| PublishError::Failed(e);
        self.conn.query("BEGIN TRANSACTION").map_err(|e| failed(e.to_string()))?;
        if let Err(e) = self.write(sources) {
            // Ladybug may already have ended the transaction when a statement failed.
            let _ = self.conn.query("ROLLBACK");
            return Err(failed(format!("{e:#}")));
        }
        self.commits += 1;
        let _span = tracing::info_span!("kp_commit", sources = sources.len()).entered();
        self.conn.query("COMMIT").map(|_| ()).map_err(|e| PublishError::Unknown(e.to_string()))
    }
}

