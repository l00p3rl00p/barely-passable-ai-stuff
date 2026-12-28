//! Access, native extraction and OKF emission. No KP construction or storage here.
//! Every parser setting is in the parser's own configuration file (`xberg.toml`).
use anyhow::{anyhow, ensure, Context, Result};
use okf_core::{Document, Frontmatter};
use ureq::ResponseExt;
use jitk_knowledge_writer::{Completeness, Source, Store};
use xberg::{extract, ExtractInput, ExtractionConfig};

pub mod omnigraph;

/// A setting from the environment (`bundle.env`). There are no defaults in code.
pub fn setting(name: &str) -> Result<String> {
    std::env::var(name).with_context(|| format!("{name} is not set; see bundle.env"))
}

pub struct Original {
    pub raw: Vec<u8>,
    /// What a web server says the content is, without parameters. None for a file.
    pub media: Option<String>,
    /// The web address that answered, when a redirect led somewhere else than asked.
    pub redirected: Option<String>,
}

/// The original, read once: a local path (or `file://` address) or an HTTP(S) address.
pub fn access(address: &str) -> Result<Original> {
    if !(address.starts_with("http://") || address.starts_with("https://")) {
        let raw = std::fs::read(local(address)).with_context(|| address.to_string())?;
        return Ok(Original { raw, media: None, redirected: None });
    }
    let response = ureq::get(address).call()?;
    let media = response.headers().get("Content-Type").and_then(|v| v.to_str().ok())
        .map(|v| v.split(';').next().unwrap_or("").trim().to_ascii_lowercase());
    let answered = response.get_uri();
    let redirected = (*answered != address.parse::<ureq::http::Uri>()?).then(|| answered.to_string());
    let mut raw = Vec::new();
    std::io::Read::read_to_end(&mut response.into_body().into_reader(), &mut raw)?;
    Ok(Original { raw, media, redirected })
}

/// The path of a local address.
pub fn local(address: &str) -> &str { address.strip_prefix("file://").unwrap_or(address) }

pub struct Extracted {
    /// `JITK_PARSER` with a checksum of the settings and KP construction in effect, so that a source parsed under other
    /// settings is never taken for unchanged.
    pub parser: String,
    /// The parser's whole result. Its `content` is an OKF document; its groups are untouched source text.
    pub native: serde_json::Value,
    /// One vector per group, in order; empty when the configuration has no `[chunking.embedding]`.
    pub vectors: Vec<Vec<f32>>,
}

/// The parser's settings, and the identity recorded for what is parsed under them.
pub fn settings() -> Result<(ExtractionConfig, String)> {
    let config = ExtractionConfig::from_file(setting("JITK_PARSER_CONFIG")?)?;
    let settings = serde_json::to_vec(&serde_json::json!([jitk_knowledge_writer::EXTRACTED, config, setting("JITK_OKF_FRONTMATTER")?, setting("JITK_VECTOR_SPACE").ok()]))?;
    let settings: String = sha2::Digest::finalize(sha2::Digest::chain_update(<sha2::Sha256 as sha2::Digest>::new(), settings)).iter().take(8).map(|b| format!("{b:02x}")).collect();
    Ok((config, format!("{}+settings-{settings}", setting("JITK_PARSER")?)))
}

pub async fn parse(address: &str, raw: &[u8]) -> Result<Extracted> {
    let (mut config, parser) = settings()?;
    // Builds with static vectors only do not attach them while extracting: call them below.
    let embedding = config.chunking.as_mut().and_then(|c| c.embedding.take());
    // Neutral type: the parser detects it, by the policy in its configuration.
    let input = ExtractInput::from_bytes(raw, "application/octet-stream", Some(address.into()));
    let mut result = extract(input, &config).await?;
    ensure!(result.errors.is_empty() && result.results.len() == 1, "extraction failed: {:?}", result.errors);
    let mut document = result.results.remove(0);
    let mut groups = document.chunks.take().unwrap_or_default();
    // A source with content but no groups must not be recorded as complete.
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
    let before = serde_json::to_value(&document)?;
    document.content = Document::new(Frontmatter::parse(&setting("JITK_OKF_FRONTMATTER")?)?, &document.content).serialize();
    let native = serde_json::to_value(&document)?;
    // Verify the emission boundary: every native field except the enveloped content must survive unchanged.
    let mut expected = before.clone();
    expected["content"] = native["content"].clone();
    ensure!(expected == native, "OKF emission changed native parser fields");
    let original_content = before["content"].as_str().context("native content missing")?;
    let emitted_content = native["content"].as_str().context("OKF content missing")?;
    ensure!(emitted_content.contains(original_content), "OKF emission lost native content");
    tracing::trace!(native_fields = before.as_object().map_or(0, |v| v.len()), emitted_fields = native.as_object().map_or(0, |v| v.len()), "OKF emission completeness verified");
    Ok(Extracted { parser, native, vectors })
}

/// The writer's own rule (`ingest`): a source held in this version, by this parser, is not written again.
pub fn publish(store: &mut impl Store, source: &Source) -> Result<&'static str> {
    if let Some(held) = store.held(&source.authority, &source.key)? {
        if held.version == source.version && held.extractor == source.extractor && held.completion == Completeness::Complete { return Ok("unchanged") }
    }
    store.publish(std::slice::from_ref(source)).map_err(|e| anyhow!("{e:?}"))?;
    Ok("admitted")
}
