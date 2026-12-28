//! Experiment only: observe the actual bundle's in-memory output and both native destinations.
use anyhow::{ensure, Context, Result};
use jitk_knowledge_writer::from_extracted;
use jitk_universal_extractor::{access, omnigraph, parse, setting};
use jitk_ladybug_writer::Ladybug;
use lbug::{Database, SystemConfig, Value};
use std::{collections::BTreeSet, path::PathBuf, time::Instant};
#[path = "../src/ladybug.rs"]
mod ladybug;

#[tokio::main]
async fn main() -> Result<()> {
    // This executable bypasses MCP diagnostics, so initialize the same library-backed tracing here.
    // Native writer spans and the boundary evidence go to stderr, not application data.
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::try_from_default_env()
            .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("off")))
        .with_span_events(tracing_subscriber::fmt::format::FmtSpan::NEW | tracing_subscriber::fmt::format::FmtSpan::CLOSE)
        .with_ansi(false)
        .with_writer(std::io::stderr)
        .init();
    let address = std::env::args().nth(1).context("source path")?;
    let evidence = PathBuf::from(setting("EXPERIMENT17_EVIDENCE")?);
    std::fs::create_dir_all(&evidence)?;
    let db = ladybug::Owned::open()?;
    let start = Instant::now();
    let original = access(&address)?;
    let access_us = start.elapsed().as_micros();
    let t = Instant::now();
    let extracted = parse(&address, &original.raw).await?;
    let parse_us = t.elapsed().as_micros();
    tracing::trace!(source = %address, okf_content_present = extracted.native["content"].is_string(),
        "parse and OKF emission complete");
    let t = Instant::now();
    let mut source = from_extracted(&setting("JITK_AUTHORITY")?, &db.key(&address)?, &original.raw, &extracted.parser, &extracted.native)?;
    source.vector_space = setting("JITK_VECTOR_SPACE").ok();
    let construct_us = t.elapsed().as_micros();
    let mode = std::env::args().nth(2).context("custody mode")?;
    ensure!(mode == "ingest" || mode == "reference", "invalid mode");
    tracing::trace!(source = %address, custody = %mode, fields = ?source.position.schema().fields(),
        observation_rows = source.observation.num_rows(), "shared KP construction complete");
    if mode == "reference" { source.observation = source.observation.slice(0, 1); }
    tracing::trace!(source = %address, custody = %mode, fields = ?source.position.schema().fields(),
        observation_rows = source.observation.num_rows(), "handoff to native writer");
    std::fs::write(evidence.join("observation.txt"), format!("{:#?}", source.observation))?;
    let expected: BTreeSet<String> = source.ids().map(str::to_owned).collect();
    ensure!(expected.len() == source.position.num_rows() && expected.len() > 1, "missing or duplicate KP IDs");
    std::fs::write(evidence.join("constructed-kps.txt"), format!("{:#?}", source.position))?;
    std::fs::write(evidence.join("constructed-ids.json"), serde_json::to_vec_pretty(&expected)?)?;
    std::fs::write(evidence.join("emitter-output.json"), serde_json::to_vec_pretty(&extracted.native)?)?;
    let t = Instant::now();
    let outcome = db.write(&source, &address, &original)?;
    let ladybug_write_us = t.elapsed().as_micros();
    ensure!(outcome == "admitted", "expected fresh database");
    drop(db);
    let t = Instant::now();
    let path = setting("JITK_LADYBUG_DATABASE")?;
    let db = Database::new(&path, SystemConfig::default())?;
    let store = Ladybug::open(&db, PathBuf::from(format!("{path}.staging")))?;
    let rows = store.run("MATCH (n:JItem) WHERE n.active=true RETURN n.id,n.kind,n.unitKey,n.startByte,n.endByte,n.spanHash,n.lexical,n.version,n.touch,n.nativeId,n.startChar,n.endChar,n.name ORDER BY n.id", vec![])?;
    tracing::trace!(source = %address, custody = %mode, rows = rows.len(),
        span_hashes = rows.iter().filter(|row| matches!(&row[5], lbug::Value::String(_))).count(),
        start_chars = rows.iter().filter(|row| matches!(&row[10], lbug::Value::Int64(_))).count(),
        end_chars = rows.iter().filter(|row| matches!(&row[11], lbug::Value::Int64(_))).count(),
        "native KP readback");
    let actual: BTreeSet<String> = rows.iter().filter_map(|r| match &r[0] { Value::String(s) => Some(s.clone()), _ => None }).collect();
    std::fs::write(evidence.join("ladybug-readback.txt"), format!("{rows:#?}"))?;
    let native = store.run("MATCH (n:JNative) RETURN n.id,n.sourceKey,n.version,n.payload,n.sourceText", vec![])?;
    let chunks = store.run("MATCH (n:JNativeChunk) RETURN n.id,n.observationId,n.ordinal,n.payload", vec![])?;
    std::fs::write(evidence.join("native-readback.txt"), format!("{native:#?}\n{chunks:#?}"))?;
    println!("native_rows={} native_chunks={} mode={mode}", native.len(), chunks.len());
    let counts = store.run("MATCH (a:JItem)-[e:JEdge]->(b:JItem) RETURN count(e)", vec![])?;
    println!("access_us={access_us} parse_emit_us={parse_us} construct_us={construct_us} ladybug_write_us={ladybug_write_us} readback_us={} kps={} readback={} edges={counts:?} emitter_vectors={} mapped_vectors={}", t.elapsed().as_micros(), expected.len(), actual.len(), extracted.vectors.len(), source.vectors.len());
    ensure!(actual == expected && rows.len() == expected.len(), "Ladybug KP identities differ");
    drop(store);
    drop(db);
    println!("database_bytes={}", std::fs::metadata(&path)?.len());
    // Same in-memory Source, not a second parser or separate native-output write.
    if setting("OMNIGRAPH_TOKEN").is_ok() {
        let t = Instant::now();
        let outcome = omnigraph::write(&source)?;
        println!("omnigraph_outcome={outcome} omnigraph_write_us={}", t.elapsed().as_micros());
        ensure!(outcome == "admitted", "expected fresh OmniGraph");
    } else {
        println!("OmniGraph: NOT EXECUTED (native server setup unavailable)");
    }
    Ok(())
}
