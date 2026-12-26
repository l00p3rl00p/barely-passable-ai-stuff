//! Command line of the OmniGraph writer. The destination itself is in `lib.rs`.
use std::path::Path;
use std::time::Instant;

use anyhow::{bail, ensure, Context, Result};
use jitk_knowledge_writer::{ingest, Config, Original, Outcome};
use jitk_omnigraph_writer::OmniGraph;

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [url, graph, branch, authority, files @ ..] = args.as_slice() else {
        bail!("usage: OMNIGRAPH_TOKEN=... jitk-omnigraph-writer MCP_URL GRAPH BRANCH AUTHORITY FILE...")
    };
    // One file, one key, however it was typed.
    let root = std::env::current_dir()?.canonicalize()?;
    let key = |f: &String| Path::new(f).canonicalize().ok().and_then(|p| Some(p.strip_prefix(&root).ok()?.to_str()?.to_string())).unwrap_or_else(|| f.clone());
    let mut files: Vec<String> = files.iter().map(key).collect();
    files.sort();
    files.dedup();
    let originals: Vec<Original> = files.iter().map(|k| Original { key: k.clone(), parse_as: k.into() }).collect();
    let request_bytes = std::env::var("OMNIGRAPH_MCP_REQUEST_BYTES").map_or(Ok(64 * 1024), |v| v.parse())?;
    let mut store = OmniGraph::new(url.clone(), &std::env::var("OMNIGRAPH_TOKEN").context("OMNIGRAPH_TOKEN")?, graph.clone(), branch.clone(), request_bytes);
    let config = Config { authority: authority.clone(), parser: "jitk-extractor-0.1.0".into(), retain_text: false, structure: true,
        workers: std::thread::available_parallelism()?.get(), flush_bytes: 1 << 20 };
    let start = Instant::now();
    store.read_held(authority, &files)?;
    let receipts = ingest(&mut store, &config, &originals, &|o| std::fs::read(&o.key))?;
    let elapsed = start.elapsed();
    for r in &receipts { println!("{:?}\t{}\t{}\t{}", r.outcome, r.positions, r.key, r.error.as_deref().unwrap_or(if r.unsupported { "no parser for this format: identity and digest only" } else { "" })) }
    println!("{} sources, {} positions written, {} MCP calls, {:.3} s", receipts.len(), receipts.iter().filter(|r| r.outcome == Outcome::Admitted).map(|r| r.positions).sum::<i64>(), store.calls, elapsed.as_secs_f64());
    ensure!(receipts.iter().all(|r| matches!(r.outcome, Outcome::Admitted | Outcome::Unchanged)), "some sources were not written");
    Ok(())
}
