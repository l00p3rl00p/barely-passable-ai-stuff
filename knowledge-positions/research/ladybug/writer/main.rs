//! Access it. Parse it. Emit it. Write KP. Done. Destination: Ladybug.
//!
//! `jitk-ladybug-writer DATABASE AUTHORITY ROOT FILE...` writes into a database created by JITK's
//! `native_create_database_ladybug`, in the tables JITK's own tools read, so they work on the result.
//! Rows are handed to Ladybug's own bulk loader (`COPY`) as Parquet, in one transaction per group.
//! Vectors and ownership hashes stay empty: they belong to touch 1. `spanHash` is written, because
//! `resolve` proves a passage against the original with it.
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

use anyhow::{ensure, Context, Result};
use arrow_array::{Array, ArrayRef, BooleanArray, Int32Array, Int64Array, LargeBinaryArray, LargeStringArray, RecordBatch, StringArray};
use jitk_knowledge_writer::{ingest, Completeness, Config, Held, Original, Outcome, PublishError, Source, Store};
use lbug::{Connection, Database, SystemConfig, Value};
use parquet::arrow::ArrowWriter;

/// What JITK's tables have no place for: the admission record, and the parser output as delivered.
const SCHEMA: [&str; 2] = [
    "CREATE NODE TABLE IF NOT EXISTS KpSource(id STRING PRIMARY KEY, authority STRING, key STRING, source_id STRING, version STRING, parser STRING, extractor STRING, completion STRING, diagnostic STRING, observed_unix_ns INT64)",
    "CREATE NODE TABLE IF NOT EXISTS KpObservation(id STRING PRIMARY KEY, source_id STRING, ordinal INT64, kind STRING, encoding STRING, payload BLOB)",
];

struct Ladybug<'a> { conn: Connection<'a>, staging: PathBuf, commits: usize }
impl<'a> Ladybug<'a> {
    fn open(db: &'a Database, staging: PathBuf) -> Result<Self> {
        let conn = Connection::new(db)?;
        for q in SCHEMA { conn.query(q)?; }
        std::fs::create_dir_all(&staging)?;
        Ok(Ladybug { conn, staging, commits: 0 })
    }
    fn run(&self, query: &str, params: Vec<(&str, Value)>) -> Result<Vec<Vec<Value>>> {
        let mut statement = self.conn.prepare(query)?;
        Ok(self.conn.execute(&mut statement, params)?.collect::<std::result::Result<_, _>>()?)
    }
    fn copy(&self, table: &str, columns: &str, batches: &[RecordBatch]) -> Result<()> {
        if batches.iter().all(|b| b.num_rows() == 0) { return Ok(()) }
        let path = self.staging.join(format!("{table}.parquet"));
        let mut out = ArrowWriter::try_new(std::fs::File::create(&path)?, batches[0].schema(), None)?;
        for b in batches { out.write(b)? }
        out.close()?;
        let path = path.to_str().context("staging path is not UTF-8")?.replace('\'', "\\'");
        self.conn.query(&format!("COPY {table}{columns} FROM '{path}'")).with_context(|| format!("COPY {table}"))?;
        std::fs::remove_file(self.staging.join(format!("{table}.parquet")))?;
        Ok(())
    }
    fn write(&self, sources: &[Source]) -> Result<()> {
        for s in sources {
            // One keyed read; only a source already held has anything to replace.
            let id = Value::String(record_id(&s.authority, &s.key));
            let old = self.run("MATCH (s:KpSource {id:$id}) RETURN s.source_id", vec![("id", id.clone())])?;
            if let Some(Value::String(old)) = old.first().map(|r| r[0].clone()) {
                self.run("MATCH (o:KpObservation) WHERE o.source_id=$old DELETE o", vec![("old", Value::String(old.clone()))])?;
                self.run("MATCH (n:JNative {id:$old}) DELETE n", vec![("old", Value::String(old))])?;
                // Accepted discoveries are not in the source, so what carries one is retired, never deleted.
                let key = || vec![("k", Value::String(s.key.clone()))];
                self.run("MATCH (n:JItem) WHERE n.sourceKey=$k SET n.active=false", key())?;
                self.run("MATCH (n:JItem) WHERE n.sourceKey=$k AND n.touch=0 AND NOT EXISTS { MATCH (n)-[e:JEdge]-() WHERE e.origin='accepted-discovery' } DETACH DELETE n", key())?;
                self.run("MATCH (r:JReceipt {sourceKey:$k}) DELETE r", key())?;
                self.run("MATCH (s:KpSource {id:$id}) DELETE s", vec![("id", id)])?;
            }
        }
        let text = |f: &dyn Fn(&Source) -> Option<String>| Arc::new(sources.iter().map(f).collect::<StringArray>()) as ArrayRef;
        self.copy("KpSource", "", &[RecordBatch::try_from_iter_with_nullable([
            ("id", text(&|s| Some(record_id(&s.authority, &s.key))), true), ("authority", text(&|s| Some(s.authority.clone())), true),
            ("key", text(&|s| Some(s.key.clone())), true), ("source_id", text(&|s| Some(s.source_id.clone())), true),
            ("version", text(&|s| Some(s.version.clone())), true), ("parser", text(&|s| Some(s.parser.clone())), true),
            ("extractor", text(&|s| Some(s.extractor.clone())), true), ("completion", text(&|s| Some(s.completion.as_str().into())), true),
            ("diagnostic", text(&|s| s.diagnostic.clone()), true),
            ("observed_unix_ns", Arc::new(Int64Array::from_iter_values(sources.iter().map(|s| s.observed_unix_ns))) as ArrayRef, true)])?])?;
        let observations = sources.iter().map(|s| {
            let ordinals = s.observation.column_by_name("ordinal").context("ordinal")?.as_any().downcast_ref::<Int64Array>().context("ordinal type")?.clone();
            let ids = StringArray::from_iter_values(ordinals.values().iter().map(|n| format!("{}:{n}", s.source_id)));
            columns(&s.observation, Some(Arc::new(ids)), &["source_id", "ordinal", "kind", "encoding", "payload"])
        }).collect::<Result<Vec<_>>>()?;
        self.copy("KpObservation", "", &observations)?;
        self.copy("JNative", "(id,sourceKey,version,sourceText)", &[RecordBatch::try_from_iter_with_nullable([
            ("id", text(&|s| Some(s.source_id.clone())), true), ("sourceKey", text(&|s| Some(s.key.clone())), true),
            ("version", text(&|s| Some(s.version.clone())), true), ("sourceText", text(&|s| source_text(s).map(str::to_string)), true)])?])?;
        self.copy("JReceipt", "", &[RecordBatch::try_from_iter_with_nullable([
            ("sourceKey", text(&|s| Some(s.key.clone())), true), ("version", text(&|s| Some(s.version.clone())), true),
            ("count", Arc::new(Int64Array::from_iter_values(sources.iter().map(|s| s.position.num_rows() as i64))) as ArrayRef, true)])?])?;
        self.copy("JItem", "(id,sourceKey,version,active,kind,unitKey,startByte,endByte,startChar,endChar,nameFromSpan,locationUnit,name,lexical,nativeId,spanHash,touch,hasLink)",
            &sources.iter().map(items).collect::<Result<Vec<_>>>()?)?;
        self.copy("JEdge", "(edgeKey,predicate,origin,qualification,ordinal,childKey,sourceVersion)", &sources.iter().map(edges).collect::<Result<Vec<_>>>()?)
    }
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
        ("nativeId", same(&s.source_id, n), true), ("spanHash", Arc::new(hashes) as ArrayRef, true), ("touch", Arc::new(Int32Array::from(vec![0; n])) as ArrayRef, true), ("hasLink", no(), true)])?)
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
fn record_id(authority: &str, key: &str) -> String { format!("{}:{authority}{key}", authority.len()) }
fn columns(batch: &RecordBatch, id: Option<ArrayRef>, names: &[&str]) -> Result<RecordBatch> {
    let mut out: Vec<(&str, ArrayRef, bool)> = id.into_iter().map(|c| ("id", c, true)).collect();
    for n in names { out.push((n, batch.column_by_name(n).with_context(|| format!("no column {n}"))?.clone(), true)) }
    Ok(RecordBatch::try_from_iter_with_nullable(out)?)
}

impl Store for Ladybug<'_> {
    fn held(&mut self, authority: &str, key: &str) -> Result<Option<Held>> {
        let rows = self.run("MATCH (s:KpSource {id:$id}) RETURN s.version,s.parser,s.extractor,s.completion", vec![("id", Value::String(record_id(authority, key)))])?;
        let Some(r) = rows.first() else { return Ok(None) };
        let text = |i: usize| r[i].to_string();
        Ok(Some(Held { version: text(0), parser: text(1), extractor: text(2),
            completion: if text(3) == "complete" { Completeness::Complete } else { Completeness::PartialOrFailed } }))
    }
    fn publish(&mut self, sources: &[Source]) -> std::result::Result<(), PublishError> {
        let failed = |e: String| PublishError::Failed(e);
        self.conn.query("BEGIN TRANSACTION").map_err(|e| failed(e.to_string()))?;
        if let Err(e) = self.write(sources) {
            // Ladybug may already have ended the transaction when a statement failed.
            let _ = self.conn.query("ROLLBACK");
            return Err(failed(format!("{e:#}")));
        }
        self.commits += 1;
        self.conn.query("COMMIT").map(|_| ()).map_err(|e| PublishError::Unknown(e.to_string()))
    }
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    ensure!(args.len() >= 4, "usage: jitk-ladybug-writer DATABASE AUTHORITY ROOT FILE...");
    let root = Path::new(&args[2]);
    let originals: Vec<Original> = args[3..].iter().map(|k| Original { key: k.clone(), parse_as: k.into() }).collect();
    let db = Database::new(&args[0], SystemConfig::default())?;
    let mut store = Ladybug::open(&db, PathBuf::from(format!("{}.staging", args[0])))?;
    let config = Config { authority: args[1].clone(), parser: "jitk-extractor-0.1.0".into(), retain_text: true,
        workers: std::thread::available_parallelism()?.get(), flush_bytes: 64 << 20 };
    let start = Instant::now();
    let receipts = ingest(&mut store, &config, &originals, &|o| std::fs::read(root.join(&o.key)))?;
    let elapsed = start.elapsed();
    let mut bad = false;
    for r in &receipts {
        bad |= matches!(r.outcome, Outcome::Failed | Outcome::Unknown);
        println!("{:?}\t{}\t{}\t{}", r.outcome, r.positions, r.key, r.error.as_deref().unwrap_or(""));
    }
    println!("{} sources, {} positions written or held, {} commits, {:.3} s", receipts.len(), receipts.iter().map(|r| r.positions).sum::<i64>(), store.commits, elapsed.as_secs_f64());
    for q in ["MATCH (n:JItem) RETURN count(n)", "MATCH ()-[e:JEdge]->() RETURN count(e)", "MATCH (n:JItem) WHERE n.name IS NOT NULL RETURN count(n)"] {
        println!("{q}: {}", store.run(q, vec![])?[0][0]);
    }
    ensure!(!bad, "some sources were not written");
    Ok(())
}
