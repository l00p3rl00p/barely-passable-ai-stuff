//! Access, native extraction and OKF emission. No KP construction or storage here.
//! Every parser setting is in the parser's own configuration file (`xberg.toml`).
use anyhow::{anyhow, ensure, Context, Result};
use okf_core::{Document, Frontmatter};
use ureq::ResponseExt;
use jitk_knowledge_writer::{Completeness, PublishError, Source, Store};
use xberg::{extract, ExtractInput, ExtractionConfig};

pub mod read;
pub mod instrumentation;
pub mod resonance_capabilities;
pub mod records;
pub mod write;
pub use jitk_storages as storages;

pub mod semantic {
use std::{path::{Path, PathBuf}, sync::OnceLock};
use sha2::{Digest, Sha256};
const LIBRARY_VERSION: &str = "0.11.0";

struct Semantic { space: String, model: model2vec_rs::model::StaticModel }

/// proximity_candidates.StaticSemantic digest: sorted recursive regular files (no dot parts),
/// each as 8-byte big-endian path length + relative POSIX path + sha256(file bytes).
fn artifact_digest(root: &Path) -> std::io::Result<String> {
    fn walk(dir: &Path, rel: &mut Vec<String>, out: &mut Vec<Vec<String>>) -> std::io::Result<()> {
        for e in std::fs::read_dir(dir)? {
            let e = e?;
            rel.push(e.file_name().to_string_lossy().into_owned());
            let ft = e.file_type()?;
            if ft.is_dir() { walk(&e.path(), rel, out)? } else if std::fs::metadata(e.path()).map(|m| m.is_file()).unwrap_or(false) { out.push(rel.clone()) }
            rel.pop();
        }
        Ok(())
    }
    let mut files = vec![];
    walk(root, &mut vec![], &mut files)?;
    files.sort(); // PurePath ordering compares path parts
    let mut h = Sha256::new();
    for parts in files.iter().filter(|p| !p.iter().any(|x| x.starts_with('.'))) {
        let rel = parts.join("/");
        h.update((rel.len() as u64).to_be_bytes());
        h.update(rel.as_bytes());
        h.update(Sha256::digest(std::fs::read(root.join(&rel))?));
    }
    Ok(hex::encode(h.finalize()))
}

fn load() -> Result<Semantic, String> {
    // Capture owns its pinned model and persistent cache, independent of caller configuration.
    const REV: &str = "bf8b056651a2c21b8d2565580b8569da283cab23";
    const EXPECTED: &str = "e894d7bca4ea79148bc7294370eae5b1fee1e0deff4dad689c3e9729b41802b4";
    const FILES: &[&str] = &["README.md", "config.json", "model.safetensors", "modules.json", "special_tokens_map.json", "tokenizer.json", "tokenizer_config.json"];
    let home = PathBuf::from(std::env::var_os("HOME").ok_or("HOME unavailable")?);
    let path = home.join("jitk/jit-ladybug/models/potion-base-8M").join(REV);
    if !path.exists() {
        let parent = path.parent().ok_or("model cache parent unavailable")?;
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        let stage = parent.join(format!(".download-{}", std::process::id()));
        std::fs::create_dir(&stage).map_err(|e| e.to_string())?;
        let result = (|| -> Result<(), String> {
            for file in FILES {
                let url = format!("https://huggingface.co/minishlab/potion-base-8M/resolve/{REV}/{file}");
                let response = ureq::get(&url).call().map_err(|e| e.to_string())?;
                let mut out = std::fs::File::create(stage.join(file)).map_err(|e| e.to_string())?;
                std::io::copy(&mut response.into_body().into_reader(), &mut out).map_err(|e| e.to_string())?;
            }
            if artifact_digest(&stage).map_err(|e| e.to_string())? != EXPECTED { return Err("downloaded model digest mismatch".into()) }
            if let Err(e) = std::fs::rename(&stage, &path) { if !path.is_dir() { return Err(e.to_string()) } }
            Ok(())
        })();
        let _ = std::fs::remove_dir_all(&stage);
        result?;
    }
    let digest = artifact_digest(&path).map_err(|e| format!("model cache {}: {e}", path.display()))?;
    if digest != EXPECTED { return Err("model artifact digest mismatch".into()) }
    let read = |f: &str| std::fs::read(path.join(f)).map_err(|e| format!("{f}: {e}"));
    // Load the verified cached artifact.
    let model = model2vec_rs::model::StaticModel::from_bytes(read("tokenizer.json")?, read("model.safetensors")?, read("config.json")?, Some(false)).map_err(|e| e.to_string())?;
    let me = Semantic { space: format!("ladybug-model2vec-{LIBRARY_VERSION}-{digest}"), model };
    // Same dimensional validation probe as proximity_candidates._model.
    let probe = me.model.encode_with_args(&["semantic model dimensional validation".to_string()], None, 1, Some(false));
    if probe.first().map(|v| v.len()) != Some(256) { return Err("unsupported Model2Vec dimensions".into()) }
    Ok(me)
}

fn model() -> Result<&'static Semantic, String> {
    static M: OnceLock<Result<Semantic, String>> = OnceLock::new();
    M.get_or_init(load).as_ref().map_err(|e| format!("semantic_vector encoder unavailable: {e}"))
}

/// The loaded model's vector space, or None without a model (loading validates it once).
pub fn semantic_space() -> Option<&'static str> { model().ok().map(|m| m.space.as_str()) }

/// Query embedding for semantic_vector: Some((space, l2-normalized vector)) or None if the
/// encoder yields a zero vector (no known tokens). Normalized in f64 then stored as f32,
/// as proximity_candidates._normalize does before float32 storage.
pub fn semantic_query(query: &str) -> Result<Option<(String, Vec<f32>)>, String> {
    let m = model()?;
    let raw = m.model.encode_with_args(&[query.to_string()], None, 1, Some(false)).into_iter().next().unwrap_or_default();
    if raw.len() != 256 { return Err("unsupported Model2Vec dimensions".into()) }
    let norm = raw.iter().map(|v| (*v as f64) * (*v as f64)).sum::<f64>().sqrt();
    if norm == 0.0 { return Ok(None) }
    let v: Vec<f64> = raw.iter().map(|x| *x as f64 / norm).collect();
    if !v.iter().all(|x| x.is_finite()) { return Err("nonfinite embedding".into()) }
    Ok(Some((m.space.clone(), v.into_iter().map(|x| x as f32).collect())))
}


}

/// A setting from the environment (`capture.env`). There are no defaults in code.
pub fn setting(name: &str) -> Result<String> {
    std::env::var(name).with_context(|| format!("{name} is not set; see capture.env"))
}

pub struct Original {
    pub raw: Vec<u8>,
    /// What a web server says the content is, without parameters. None for a file.
    pub media: Option<String>,
    /// The web address that answered, when a redirect led somewhere else than asked.
    pub redirected: Option<String>,
}

/// Fetches the parser's grammars before anything has to parse, with the parser library's own prefetch: it
/// downloads the platform's whole bundle once, checks it against the checksum the library publishes and
/// keeps it, so later languages are unpacked from that copy. Returns the folder.
pub fn prefetch_grammars() -> Result<String> {
    use tree_sitter_language_pack as grammars;
    // The same folder the parser will use: the host's own, when its parser settings name one.
    if let Some(dir) = settings()?.0.tree_sitter.and_then(|t| t.cache_dir) {
        grammars::configure(&grammars::PackConfig { cache_dir: Some(dir), languages: None, groups: None })?;
    }
    // Any one language makes the library fetch and keep the whole bundle.
    grammars::prefetch(&["rust"])?;
    Ok(grammars::cache_dir()?)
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
    /// The parser result excluding selected operational fields. Its `content` is an OKF document; groups are untouched source text.
    pub native: serde_json::Value,
    /// Native lexical value before the transient OKF envelope.
    pub source_lexical: String,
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
            {
                let _ = embedding;
                texts.iter().map(|text| semantic::semantic_query(text).map_err(anyhow::Error::msg).map(|v| v.map(|(_, vector)| vector).unwrap_or_else(|| vec![0.0; 256]))).collect::<Result<Vec<_>>>()?
            }
        }
        _ => vec![],
    };
    for (group, vector) in groups.iter_mut().zip(&vectors) { group.embedding = Some(vector.clone()) }
    document.chunks = Some(groups);
    // The envelope goes around the finished content, so it cannot reach the groups.
    let source_lexical = std::mem::take(&mut document.content);
    document.content = Document::new(Frontmatter::parse(&setting("JITK_OKF_FRONTMATTER")?)?, &source_lexical).serialize();
    let mut native = serde_json::to_value(&document)?;
    tracing::trace!(native_payload = ?native, "Capture full extraction before operational exclusion");
    let fields = native.as_object_mut().context("Xberg extraction must be an object")?;
    fields.remove("processing_warnings");
    fields.remove("quality_score");
    // Keep document knowledge and page/source location; remove only the parser's operational fields.
    if let Some(metadata) = fields.get_mut("metadata").and_then(serde_json::Value::as_object_mut) {
        metadata.remove("output_format");
        metadata.remove("ocr_used");
        if let Some(additional) = metadata.get_mut("additional").and_then(serde_json::Value::as_object_mut) {
            additional.remove("source_index");
            additional.remove("extraction_method");
            additional.remove("source_kind");
        }
    }
    Ok(Extracted { parser, native, vectors, source_lexical })
}

/// Vectors for every position of the emit, made as the text groups' are. No embedding configured: none.
pub fn embed(source: &mut Source, raw: &[u8], extracted: &Extracted) -> Result<()> {
    if extracted.vectors.is_empty() { return Ok(()) }
    source.add_vectors(raw, |text| Ok(semantic::semantic_query(text).map_err(anyhow::Error::msg)?.map(|(_, vector)| vector)))
}

/// The writer's own rule (`ingest`): a source held in this version, by this parser, is not written again.
pub fn publish(store: &mut impl Store, source: &Source) -> Result<&'static str> {
    if let Some(held) = store.held(&source.authority, &source.key)? {
        if held.version == source.version && held.extractor == source.extractor && held.completion == Completeness::Complete { return Ok("unchanged") }
    }
    // An unanswered write keeps saying so to the caller: it is never a plain failure.
    store.publish(std::slice::from_ref(source)).map_err(|e| match e {
        PublishError::Unknown(e) => anyhow::Error::new(storages::Error::Unknown(e)),
        PublishError::Failed(e) => anyhow!(e),
    })?;
    Ok("admitted")
}
