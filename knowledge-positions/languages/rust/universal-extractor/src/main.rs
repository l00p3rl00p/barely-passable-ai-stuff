//! Access it. Parse it. Emit it. Write KP. Done.
//! Settings: `bundle.env` (identity, storage name), `xberg.toml` (parser) and the storage list.
//! A storage whose entry names a write tool gets the location; the server does the rest itself.
use anyhow::{bail, ensure, Context, Result};
use jitk_knowledge_writer::from_extracted;
use jitk_universal_extractor::{access, local, parse, records, setting, storages};
use serde_json::Value;
use std::time::Instant;

#[tokio::main]
async fn main() -> Result<()> {
    let address = std::env::args().nth(1).context("usage: jitk-universal-extractor PATH_OR_URL")?;
    let name = setting("JITK_STORAGE")?;
    // The list is read first: an unknown storage refuses before anything else is done.
    let storage = storages::storage(&name)?;
    let write = storage.write.with_context(|| format!("storage {name} has no write entry"))?;
    let start = Instant::now();
    if let Some(tool) = &write.tool {
        ensure!(write.records.is_none(), "storage {name}: write takes tool or records, not both");
        let arguments = storages::fill(&Value::Object(write.arguments), &mut |what| placeholder(what, &address))?;
        let result = storages::Session::open(&name)?.call(tool, arguments)?;
        println!("{result}");
        ensure!(result["isError"] != true, "storage {name}: {tool} reported an error");
        eprintln!("elapsed_us={}", start.elapsed().as_micros());
        return Ok(());
    }
    if write.records.is_none() { bail!("storage {name}: write needs tool or records") }
    let original = access(&address)?;
    let accessed = start.elapsed();
    let extracted = parse(&address, &original.raw).await?;
    let parsed = start.elapsed();
    let mut source = from_extracted(&setting("JITK_AUTHORITY")?, &address, &original.raw, &extracted.parser, &extracted.native)?;
    // Unset: the parser's vectors stay in its stored output, and search does not compare them.
    source.vector_space = setting("JITK_VECTOR_SPACE").ok();
    let built = start.elapsed();
    let outcome = records::write(&name, &source)?;
    let written = start.elapsed();
    println!("{outcome} positions={} vectors={} access_us={} parse_us={} build_us={} write_us={} elapsed_us={}", source.position.num_rows(), extracted.vectors.len(),
        accessed.as_micros(), (parsed - accessed).as_micros(), (built - parsed).as_micros(), (written - built).as_micros(), written.as_micros());
    Ok(())
}

/// `$location`: a web address as given, a file as its absolute path. `$name`: its last part.
/// `$text`: the original's content.
fn placeholder(what: &str, address: &str) -> Result<Option<String>> {
    let location = || -> Result<String> {
        if address.contains("://") && !address.starts_with("file://") { return Ok(address.to_owned()) }
        let path = std::path::Path::new(local(address)).canonicalize().with_context(|| address.to_owned())?;
        Ok(path.to_str().context("the path is not UTF-8")?.to_owned())
    };
    Ok(match what {
        "location" => Some(location()?),
        "name" => Some(location()?.rsplit('/').next().unwrap_or_default().to_owned()),
        "text" => Some(String::from_utf8(access(address)?.raw).with_context(|| format!("{address} is not UTF-8 text"))?),
        _ => None,
    })
}
