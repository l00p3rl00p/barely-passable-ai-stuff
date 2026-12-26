//! Access it. Parse it. Emit it. Write KP. Done.
//! Settings: `bundle.env` (identity, storage) and `xberg.toml` (parser).
use anyhow::{bail, Context, Result};
use jitk_knowledge_writer::from_extracted;
use jitk_universal_extractor::{access, parse, setting};
use std::time::Instant;

mod ladybug;
mod omnigraph;

#[tokio::main]
async fn main() -> Result<()> {
    let address = std::env::args().nth(1).context("usage: jitk-universal-extractor PATH_OR_URL")?;
    let start = Instant::now();
    let raw = access(&address)?;
    let accessed = start.elapsed();
    let extracted = parse(&address, &raw).await?;
    let parsed = start.elapsed();
    let source = from_extracted(&setting("JITK_AUTHORITY")?, &address, &raw, &setting("JITK_PARSER")?, &extracted.native)?;
    let built = start.elapsed();
    // Another storage area: one file with a `write` function, one line here, one block in `bundle.env`.
    match setting("JITK_STORAGE")?.as_str() {
        "ladybug" => ladybug::write(&source, &extracted.vectors).await?,
        "omnigraph" => omnigraph::write(&source)?,
        other => bail!("no storage named {other}"),
    }
    let written = start.elapsed();
    println!("positions={} vectors={} access_us={} parse_us={} build_us={} write_us={} elapsed_us={}", source.position.num_rows(), extracted.vectors.len(),
        accessed.as_micros(), (parsed - accessed).as_micros(), (built - parsed).as_micros(), (written - built).as_micros(), written.as_micros());
    Ok(())
}
