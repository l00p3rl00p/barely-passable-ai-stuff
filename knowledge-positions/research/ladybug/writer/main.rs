//! `jitk-ladybug-writer DATABASE FILE...`: files into a JITK Ladybug database. The writing is in `lib.rs`.
use std::path::{Path, PathBuf};
use std::time::Instant;

use anyhow::{ensure, Result};
use jitk_knowledge_writer::{ingest, Config, Original, Outcome};
use jitk_ladybug_writer::Ladybug;
use lbug::{Database, SystemConfig};

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    ensure!(args.len() >= 2, "usage: jitk-ladybug-writer DATABASE FILE...");
    let originals: Vec<Original> = args[1..].iter().map(|k| Original { key: k.clone(), parse_as: k.into() }).collect();
    let db = Database::new(&args[0], SystemConfig::default())?;
    let mut store = Ladybug::open(&db, PathBuf::from(format!("{}.staging", args[0])))?;
    let (authority, root) = store.scope()?;
    let root = Path::new(&root);
    let config = Config { authority, parser: "jitk-extractor-0.1.0".into(), retain_text: true, structure: true,
        workers: std::thread::available_parallelism()?.get(), flush_bytes: 1 << 30 };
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
