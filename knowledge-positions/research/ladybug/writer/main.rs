//! Access it. Parse it. Emit it. Write KP. Done. Destination: Ladybug.
//!
//! `jitk-ladybug-writer DATABASE AUTHORITY ROOT FILE...` creates the database if it does not exist.
//! Rows are handed to Ladybug's own bulk loader (`COPY`) as Parquet, in one transaction per group.
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

use anyhow::{ensure, Context, Result};
use arrow_array::{ArrayRef, Array, BooleanArray, Int64Array, RecordBatch, StringArray};
use jitk_knowledge_writer::{ingest, Completeness, Config, Held, Original, Outcome, PublishError, Source, Store};
use lbug::{Connection, Database, SystemConfig, Value};
use parquet::arrow::ArrowWriter;

const SCHEMA: [&str; 4] = [
    "CREATE NODE TABLE IF NOT EXISTS KpSource(id STRING PRIMARY KEY, authority STRING, key STRING, source_id STRING, version STRING, parser STRING, extractor STRING, completion STRING, diagnostic STRING, observed_unix_ns INT64)",
    "CREATE NODE TABLE IF NOT EXISTS KpObservation(id STRING PRIMARY KEY, source_id STRING, ordinal INT64, kind STRING, encoding STRING, payload BLOB)",
    "CREATE NODE TABLE IF NOT EXISTS KpPosition(id STRING PRIMARY KEY, source_id STRING, ordinal INT64, kind STRING, unit STRING, start_byte INT64, end_byte INT64, name STRING, lexical STRING)",
    "CREATE REL TABLE IF NOT EXISTS KpContains(FROM KpPosition TO KpPosition, ordinal INT64)",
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
    fn copy(&self, table: &str, batches: &[RecordBatch]) -> Result<()> {
        if batches.iter().all(|b| b.num_rows() == 0) { return Ok(()) }
        let path = self.staging.join(format!("{table}.parquet"));
        let mut out = ArrowWriter::try_new(std::fs::File::create(&path)?, batches[0].schema(), None)?;
        for b in batches { out.write(b)? }
        out.close()?;
        let path = path.to_str().context("staging path is not UTF-8")?.replace('\'', "\\'");
        self.conn.query(&format!("COPY {table} FROM '{path}'")).with_context(|| format!("COPY {table}"))?;
        std::fs::remove_file(self.staging.join(format!("{table}.parquet")))?;
        Ok(())
    }
    fn write(&self, sources: &[Source]) -> Result<()> {
        for s in sources {
            // One keyed read; only a source already held has anything to replace.
            let id = Value::String(record_id(&s.authority, &s.key));
            let old = self.run("MATCH (s:KpSource {id:$id}) RETURN s.source_id", vec![("id", id.clone())])?;
            if let Some(Value::String(old)) = old.first().map(|r| r[0].clone()) {
                let old = || vec![("old", Value::String(old.clone()))];
                self.run("MATCH (p:KpPosition) WHERE p.source_id=$old DETACH DELETE p", old())?;
                self.run("MATCH (o:KpObservation) WHERE o.source_id=$old DELETE o", old())?;
                self.run("MATCH (s:KpSource {id:$id}) DELETE s", vec![("id", id)])?;
            }
        }
        let text = |f: &dyn Fn(&Source) -> Option<String>| Arc::new(sources.iter().map(f).collect::<StringArray>()) as ArrayRef;
        self.copy("KpSource", &[RecordBatch::try_from_iter_with_nullable([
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
        self.copy("KpObservation", &observations)?;
        let positions = sources.iter().map(|s| columns(&s.position, None, &["id", "source_id", "ordinal", "kind", "unit", "start_byte", "end_byte", "name", "lexical"])).collect::<Result<Vec<_>>>()?;
        self.copy("KpPosition", &positions)?;
        // The parser's own containment. Every row but the source itself has a parent.
        let edges = sources.iter().map(|s| {
            let all = columns(&s.position, None, &["parent_id", "id", "ordinal"])?;
            let child: BooleanArray = (0..all.num_rows()).map(|i| Some(all.column(0).is_valid(i))).collect();
            Ok(arrow_select::filter::filter_record_batch(&all, &child)?)
        }).collect::<Result<Vec<_>>>()?;
        self.copy("KpContains", &edges)
    }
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
    for q in ["MATCH (p:KpPosition) RETURN count(p)", "MATCH ()-[c:KpContains]->() RETURN count(c)", "MATCH (p:KpPosition) WHERE p.name IS NOT NULL RETURN count(p)"] {
        println!("{q}: {}", store.run(q, vec![])?[0][0]);
    }
    ensure!(!bad, "some sources were not written");
    Ok(())
}
