//! Access, native extraction and OKF emission. No KP construction or storage here.
//! Every parser setting is in the parser's own configuration file (`xberg.toml`).
use anyhow::{ensure, Context, Result};
use okf_core::{Document, Frontmatter};
use xberg::{extract, ExtractInput, ExtractionConfig};

pub mod mcp;

/// A setting from the environment (`bundle.env`). There are no defaults in code.
pub fn setting(name: &str) -> Result<String> {
    std::env::var(name).with_context(|| format!("{name} is not set; see bundle.env"))
}

/// The original bytes, read once: a local path or an HTTP(S) address.
pub fn access(address: &str) -> Result<Vec<u8>> {
    if !(address.starts_with("http://") || address.starts_with("https://")) {
        return std::fs::read(address).with_context(|| address.to_string());
    }
    let mut raw = Vec::new();
    std::io::Read::read_to_end(&mut ureq::get(address).call()?.into_body().into_reader(), &mut raw)?;
    Ok(raw)
}

pub struct Extracted {
    /// The parser's whole result. Its `content` is an OKF document; its groups are untouched source text.
    pub native: serde_json::Value,
    /// One vector per group, in order; empty when the configuration has no `[chunking.embedding]`.
    pub vectors: Vec<Vec<f32>>,
}

pub async fn parse(address: &str, raw: &[u8]) -> Result<Extracted> {
    let mut config = ExtractionConfig::from_file(setting("JITK_PARSER_CONFIG")?)?;
    // Builds with static vectors only do not attach them while extracting (experiment 11): call them below.
    let embedding = config.chunking.as_mut().and_then(|c| c.embedding.take());
    // Neutral type: the parser detects it, by the policy in its configuration.
    let input = ExtractInput::from_bytes(raw, "application/octet-stream", Some(address.into()));
    let mut result = extract(input, &config).await?;
    ensure!(result.errors.is_empty() && result.results.len() == 1, "extraction failed: {:?}", result.errors);
    let mut document = result.results.remove(0);
    let mut groups = document.chunks.take().unwrap_or_default();
    // Experiment 11: a source with content but no groups must not be recorded as complete.
    ensure!(!groups.is_empty() || raw.trim_ascii().is_empty(), "native chunks absent");
    let vectors = match embedding {
        Some(embedding) if !groups.is_empty() => {
            let texts: Vec<&str> = groups.iter().map(|g| g.content.as_str()).collect();
            xberg::embeddings::embed_texts(&texts, &embedding)?
        }
        _ => vec![],
    };
    for (group, vector) in groups.iter_mut().zip(&vectors) { group.embedding = Some(vector.clone()) }
    document.chunks = Some(groups);
    // The envelope goes around the finished content, so it cannot reach the groups.
    document.content = Document::new(Frontmatter::parse(&setting("JITK_OKF_FRONTMATTER")?)?, &document.content).serialize();
    Ok(Extracted { native: serde_json::to_value(&document)?, vectors })
}
