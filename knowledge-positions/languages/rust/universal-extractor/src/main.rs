//! JITK's universal Read and Write. It links no storage engine: every store is reached through its own MCP
//! server, named in the storage list.
//!   jitk-universal-extractor PATH_OR_URL   Access it. Parse it. Emit it. Write KP. Done.
//!   jitk-universal-extractor read-mcp      the universal read-only MCP server, over stdio
//!   jitk-universal-extractor retire ID     retire one position with the storage's own recipe
//! Settings: `bundle.env` (identity, storage name), `xberg.toml` (parser) and the storage list.
//! A storage whose entry names a write tool gets the location; its server does the rest itself.
use anyhow::{bail, ensure, Context, Result};
use jitk_knowledge_writer::{from_extracted, Completeness};
use jitk_universal_extractor::{access, embed, parse, read, records, setting, storages, write};
use serde_json::Value;
use std::time::Instant;

#[tokio::main]
async fn main() -> Result<()> {
    let address = std::env::args().nth(1).context("usage: jitk-universal-extractor PATH_OR_URL | read-mcp | retire ID")?;
    if address == "read-mcp" { return read::serve_stdio().await.map_err(anyhow::Error::msg) }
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
