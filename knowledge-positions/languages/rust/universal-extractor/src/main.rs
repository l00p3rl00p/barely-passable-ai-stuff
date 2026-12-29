//! JITK's universal Read and Write. It links no storage engine: every store is reached through its own MCP
//! server, named in the storage list.
//!   jitk-universal-extractor PATH_OR_URL   Access it. Parse it. Emit it. Write KP. Done.
//!   jitk-universal-extractor read-mcp      the universal read-only MCP server, over stdio
//!   jitk-universal-extractor retire ID     retire one position with the storage's own recipe
//!   jitk-universal-extractor touch1 RECORDS [SOURCE...]   Touch 1 on a file of records (one JSON object a
//!                                          line); prints the changes. No store is involved.
//! Settings: `bundle.env` (identity, storage name), `xberg.toml` (parser) and the storage list.
//! A storage whose entry names a write tool gets the location; its server does the rest itself.
use anyhow::{bail, ensure, Context, Result};
use jitk_knowledge_writer::{from_extracted, Completeness};
use jitk_universal_extractor::{access, embed, parse, read, records, semantic, setting, storages, write};
use serde_json::Value;
use sha2::Digest;
use std::io::{BufRead, Write};
use std::time::Instant;

#[tokio::main]
async fn main() -> Result<()> {
    let address = std::env::args().nth(1).context("usage: jitk-universal-extractor PATH_OR_URL | read-mcp | retire ID | touch1 RECORDS [SOURCE...]")?;
    if address == "read-mcp" { return read::serve_stdio().await.map_err(anyhow::Error::msg) }
    if address == "touch1" {
        let records = std::env::args().nth(2).context("usage: jitk-universal-extractor touch1 RECORDS [SOURCE...]")?;
        return touch1_file(&records, std::env::args().skip(3).collect());
    }
    let name = setting("JITK_STORAGE")?;
    if address == "retire" {
        let id = std::env::args().nth(2).context("usage: jitk-universal-extractor retire ID")?;
        println!("{}", write::retire(&name, &id)?);
        return Ok(());
    }
    // The list is read first: an unknown storage refuses before anything else is done.
    let storage = storages::storage(&name)?;
    let entry = storage.write.with_context(|| format!("storage {name} has no write entry"))?;
    let start = Instant::now();
    if entry.tool.is_some() {
        let result: Value = write::location(&name, entry, &address)?;
        println!("{result}");
        eprintln!("elapsed_us={}", start.elapsed().as_micros());
        if let Some(why) = write::unfinished(&result) { bail!("storage {name}: the write is not complete: {why}") }
        return Ok(());
    }
    if entry.records.is_none() { bail!("storage {name}: write needs tool or records") }
    let original = access(&address)?;
    let accessed = start.elapsed();
    let extracted = parse(&address, &original.raw).await?;
    let parsed = start.elapsed();
    let mut source = from_extracted(&setting("JITK_AUTHORITY")?, &address, &original.raw, &extracted.parser, &extracted.native)?;
    embed(&mut source, &original.raw, &extracted)?;
    // Unset: the parser's vectors stay in its stored output, and search does not compare them.
    source.vector_space = setting("JITK_VECTOR_SPACE").ok();
    let built = start.elapsed();
    let outcome = records::write(&name, &source)?;
    let written = start.elapsed();
    println!("{outcome} positions={} vectors={} access_us={} parse_us={} build_us={} write_us={} elapsed_us={}", source.position.num_rows(), source.vectors.len(),
        accessed.as_micros(), (parsed - accessed).as_micros(), (built - parsed).as_micros(), (written - built).as_micros(), written.as_micros());
    ensure!(source.completion == Completeness::Complete, "storage {name}: the source is not complete: {} {}", source.completion.as_str(), source.diagnostic.unwrap_or_default());
    Ok(())
}

/// Touch 1 on a file of records, with the vectors the emit would make. Changes go to stdout, counts to stderr.
fn touch1_file(records: &str, sources: Vec<String>) -> Result<()> {
    let space = setting("JITK_VECTOR_SPACE")?;
    ensure!(semantic::semantic_space() == Some(space.as_str()), "the installed encoder is not the space JITK_VECTOR_SPACE names");
    let mut originals = std::collections::HashMap::new();
    for source in sources {
        let raw = access(&source)?.raw;
        originals.insert(format!("{:x}", sha2::Sha256::digest(&raw)), raw);
    }
    // A record may be the line itself or its `data`; a line about an edge is not a record.
    let lines = std::io::BufReader::new(std::fs::File::open(records).with_context(|| records.to_string())?).lines();
    let parsed = lines.filter_map(|line| match line.map_err(anyhow::Error::from).and_then(|l| Ok(serde_json::from_str::<Value>(&l)?)) {
        Ok(v) if !v["edge"].is_null() => None,
        Ok(mut v) => Some(Ok(if v["data"].is_object() { v["data"].take() } else { v })),
        Err(e) => Some(Err(e)),
    });
    let mut out = std::io::stdout().lock();
    let c = jitk_knowledge_writer::touch1::run(parsed, &originals, &space,
        &mut |text| Ok(semantic::semantic_query(text).map_err(anyhow::Error::msg)?.map(|(_, vector)| vector)),
        &mut |change| Ok(writeln!(out, "{change}")?))?;
    eprintln!("{}", serde_json::json!({"looked_at": c.looked_at, "changed": c.changed, "set": c.set, "replaced": c.replaced, "still_blank": c.still_blank}));
    ensure!(c.looked_at != 0, "nothing looked at: {records} holds no record");
    Ok(())
}
