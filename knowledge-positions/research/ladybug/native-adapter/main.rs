// Adapter only: the existing universal extractor and its existing native serializer
// are compiled unchanged from the pinned upstream checkout.
use anyhow::{Context, Result};
use serde_json::json;
use std::{io::{self, Read, Write}, path::Path};
#[path = "shared_payload.rs"]
mod payload;
fn main() -> Result<()> {
    let path = std::env::args_os().nth(1).context("source path required")?;
    let path = Path::new(&path);
    let mut bytes = Vec::new();
    io::stdin().lock().read_to_end(&mut bytes)?;
    let mut stdout = io::BufWriter::new(io::stdout().lock());
    let mut ordinal = 0u64;
    let completion = jitk_extractor::extract(path, &bytes, |out| {
        let serialized = payload::serialized(&out)?;
        serde_json::to_writer(&mut stdout, &json!({
            "ordinal": ordinal, "kind": payload::kind(&out),
            "payload": serialized
        }))?;
        stdout.write_all(b"\n")?;
        ordinal += 1;
        Ok(())
    })?;
    stdout.flush()?;
    if completion != jitk_extractor::Completion::Complete {
        anyhow::bail!("partial extraction: {:?}", completion);
    }
    Ok(())
}
