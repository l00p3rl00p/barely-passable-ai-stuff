//! JITK Capture coordinates Access, Parse, Emit and Write. It also serves universal Read. It links no storage engine: every store is reached through its own MCP
//! server, named in the storage list.
//!   jitk-capture PATH_OR_URL   Access it. Parse it. Emit it. Write KP. Done.
//!   jitk-capture read-mcp      the universal read-only MCP server, over stdio
//!   jitk-capture retire ID     retire one position with the storage's own recipe
//! Settings: `capture.env` (identity, storage name), `xberg.toml` (parser) and the storage list.
use anyhow::{bail, ensure, Context, Result};
use jitk_knowledge_writer::{from_extracted, Completeness};
use jitk_capture::{access, embed, parse, read, records, setting, storages, write};
use std::time::Instant;

#[tokio::main]
async fn main() -> Result<()> {
    jitk_capture::instrumentation::diagnostics::init();
    jitk_capture::instrumentation::work_events::session_start();
    let address = std::env::args().skip(1).filter(|arg| arg != "--trace").next().context("usage: jitk-capture [--trace] PATH_OR_URL | read-mcp | retire ID")?;
    if address == "read-mcp" { return read::serve_stdio().await.map_err(anyhow::Error::msg) }
    // CLI Capture/retire are complete work operations too. Instrument the future rather
    // than holding an entered span across await; the stdio server instruments its own calls.
    use tracing::Instrument;
    let operation=if address=="retire" {"retire"} else {"capture"};
    let work=jitk_capture::instrumentation::work_events::tool_call(operation,None);
    let result=run(address).instrument(work.clone()).await;
    if result.is_ok() { jitk_capture::instrumentation::work_events::accepted(&work); }
    else { jitk_capture::instrumentation::work_events::fail(&work); }
    result
}

async fn run(address:String) -> Result<()> {
    let name = setting("JITK_STORAGE")?;
    if address == "retire" {
        let id = std::env::args().skip(1).filter(|arg| arg != "--trace").nth(1).context("usage: jitk-capture retire ID")?;
        println!("{}", write::retire(&name, &id)?);
        return Ok(());
    }
    // The list is read first: an unknown storage refuses before anything else is done.
    let storage = storages::storage(&name)?;
    let entry = storage.write.with_context(|| format!("storage {name} has no write entry"))?;
    let start = Instant::now();
    if entry.records.as_deref() != Some("KnowledgeItem") || entry.statements.is_none() {
        bail!("storage {name}: write needs KnowledgeItem records and statements")
    }
    let original = access(&address)?;
    let accessed = start.elapsed();
    let extracted = parse(&address, &original.raw).await?;
    let parsed = start.elapsed();
    let mut source = from_extracted(&setting("JITK_AUTHORITY")?, &address, &original.raw, &extracted.parser, &extracted.native, &extracted.source_lexical)?;
    embed(&mut source, &original.raw, &extracted)?;
    // Unset: the parser's vectors stay in its stored output, and search does not compare them.
    source.vector_space = setting("JITK_VECTOR_SPACE").ok();
    let built = start.elapsed();
    tracing::trace!(kp_payload=?source.position, "Capture KP batch before native write");
    let outcome = records::write(&name, &source)?;
    let written = start.elapsed();
    println!("{outcome} positions={} vectors={} access_us={} parse_us={} build_us={} write_us={} elapsed_us={}", source.position.num_rows(), source.vectors.len(),
        accessed.as_micros(), (parsed - accessed).as_micros(), (built - parsed).as_micros(), (written - built).as_micros(), written.as_micros());
    ensure!(source.completion == Completeness::Complete, "storage {name}: the source is not complete: {} {}", source.completion.as_str(), source.diagnostic.unwrap_or_default());
    Ok(())
}
