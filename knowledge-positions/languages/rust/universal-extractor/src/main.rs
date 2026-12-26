//! Access it. Parse it. Emit it. Write KP. Done.
//! Settings: `bundle.env` (identity, storage) and `xberg.toml` (parser).
use anyhow::{anyhow, bail, Context, Result};
use jitk_knowledge_writer::{from_extracted, Completeness, Source, Store};
use jitk_universal_extractor::{access, parse, setting};
use std::time::Instant;

mod ladybug;
mod omnigraph;

/// The writer's own rule (`ingest`): a source held in this version, by this parser, is not written again.
fn publish(store: &mut impl Store, source: &Source) -> Result<&'static str> {
    if let Some(held) = store.held(&source.authority, &source.key)? {
        if held.version == source.version && held.extractor == source.extractor && held.completion == Completeness::Complete { return Ok("unchanged") }
    }
    store.publish(std::slice::from_ref(source)).map_err(|e| anyhow!("{e:?}"))?;
    Ok("admitted")
}

#[tokio::main]
async fn main() -> Result<()> {
    let address = std::env::args().nth(1).context("usage: jitk-universal-extractor PATH_OR_URL")?;
    let start = Instant::now();
    // Another storage area: one file with a `write` function, two lines in this function, one block in `bundle.env`.
    // The storage is opened first: it decides the source's key, and refuses before anything is read.
    let ladybug = match setting("JITK_STORAGE")?.as_str() {
        "ladybug" => Some(ladybug::Owned::open()?),
        "omnigraph" => None,
        other => bail!("no storage named {other}"),
    };
    let key = match &ladybug { Some(db) => db.key(&address)?, None => address.clone() };
    let original = access(&address)?;
    let accessed = start.elapsed();
    let extracted = parse(&address, &original.raw).await?;
    let parsed = start.elapsed();
    let mut source = from_extracted(&setting("JITK_AUTHORITY")?, &key, &original.raw, &extracted.parser, &extracted.native)?;
    // Unset: the parser's vectors stay in its stored output, and search does not compare them.
    source.vector_space = setting("JITK_VECTOR_SPACE").ok();
    let built = start.elapsed();
    let outcome = match &ladybug {
        Some(db) => db.write(&source, &address, &original)?,
        None => omnigraph::write(&source)?,
    };
    let written = start.elapsed();
    // `vectors`: made by the parser. `on_kps`: of those, stored on their KPs, where search finds them (Ladybug only).
    let on_kps = if source.vector_space.is_some() && ladybug.is_some() { source.vectors.len() } else { 0 };
    println!("{outcome} positions={} vectors={} on_kps={on_kps} access_us={} parse_us={} build_us={} write_us={} elapsed_us={}", source.position.num_rows(), extracted.vectors.len(),
        accessed.as_micros(), (parsed - accessed).as_micros(), (built - parsed).as_micros(), (written - built).as_micros(), written.as_micros());
    Ok(())
}
