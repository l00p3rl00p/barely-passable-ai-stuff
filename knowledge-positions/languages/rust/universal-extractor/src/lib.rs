//! Access, native extraction and OKF emission. No KP construction or storage here.
//! Every parser setting is in the parser's own configuration file (`xberg.toml`).
use anyhow::{anyhow, ensure, Context, Result};
use okf_core::{Document, Frontmatter};
use ureq::ResponseExt;
use jitk_knowledge_writer::{Completeness, Source, Store};
use xberg::{extract, ExtractInput, ExtractionConfig};

pub mod omnigraph;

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
    // The bundle owns its pinned model and persistent cache, independent of caller configuration.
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
    /// Native source text before the transient OKF envelope; the source KP records this lexical value.
    pub source_lexical: String,
    /// Experiment-only diagnostic remainder of the pre-OKF native selection.
    pub diagnostic_remainder: Option<serde_json::Value>,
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

// 2026-12-29: positive selection at the typed Xberg result, before OKF. The
// JSON experiment exercises this mapping without retaining the old observation
// payloads. Native storage migration follows after its consumers are reconciled.
// This is code, not a saved mapping file or an independently maintained schema.
fn select_knowledge(mut remaining: serde_json::Value) -> (serde_json::Value, serde_json::Value) {
    use serde_json::{Map, Value};
    fn select(source: &mut Value, keys: &[&str]) -> Value {
        let mut kept = Map::new();
        if let Some(object) = source.as_object_mut() {
            for key in keys {
                if let Some(value) = object.remove(*key) { kept.insert((*key).into(), value); }
            }
        }
        Value::Object(kept)
    }
    // The common result covers the enabled format readers. Typed document units,
    // their coordinates and relationships are knowledge, not diagnostic metadata.
    let mut knowledge = select(&mut remaining, &[
        "content", "mime_type", "extraction_method", "document", "tables", "pages",
        "elements", "images", "ocr_elements", "annotations", "children", "uris",
        "revisions", "formulas", "form_fields", "detected_languages",
    ]);
    if let Some(metadata) = remaining.get_mut("metadata") {
        let mut kept = select(metadata, &[
            "title", "subject", "authors", "keywords", "language", "created_at",
            "modified_at", "created_by", "modified_by", "pages", "json_schema",
            "category", "tags", "document_version", "abstract_text",
        ]);
        if let Some(additional) = metadata.get_mut("additional") {
            kept["additional"] = select(additional, &["source_uri", "final_uri", "source_kind"]);
        }
        if let Some(format) = metadata.get_mut("format") {
            // The tagged format-specific source structure is knowledge; select
            // recognised source-bearing properties, not duplicate text/chunk copies.
            kept["format"] = select(format, &[
                "format_type", "language", "sheet_names", "sheet_count", "slide_count",
                "sender", "recipients", "subject", "date", "message_id", "attachments",
                "links", "canonical_url", "title", "description", "root_element",
                "encoding", "entries", "width", "height",
            ]);
        }
        knowledge["metadata"] = kept;
    }
    if let Some(chunks) = remaining.get_mut("chunks").and_then(Value::as_array_mut) {
        knowledge["chunks"] = Value::Array(chunks.iter_mut().map(|chunk| {
            let mut kept = select(chunk, &["content", "chunk_type", "embedding"]);
            if let Some(metadata) = chunk.get_mut("metadata") {
                kept["metadata"] = select(metadata, &[
                    "byte_start", "byte_end", "chunk_index", "total_chunks",
                    "first_page", "last_page", "page_spans", "heading_context",
                    "heading_path", "node_ids", "image_indices",
                ]);
            }
            kept
        }).collect());
    }
    if let Some(code) = remaining.get_mut("code_intelligence").filter(|v| v.is_object()) {
        let mut kept = select(code, &[
            "language", "structure", "imports", "exports", "symbols", "comments", "docstrings",
        ]);
        if let Some(chunks) = code.get_mut("chunks").and_then(Value::as_array_mut) {
            kept["chunks"] = Value::Array(chunks.iter_mut().map(|chunk| {
                let mut part = select(chunk, &["start_byte", "end_byte", "start_line", "end_line"]);
                if let Some(metadata) = chunk.get_mut("metadata") {
                    part["metadata"] = select(metadata, &[
                        "language", "chunk_index", "context_path", "node_types",
                        "symbols_defined", "comments", "docstrings", "has_error_nodes",
                    ]);
                }
                part
            }).collect());
        }
        knowledge["code_intelligence"] = kept;
    }
    (knowledge, remaining)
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
    // Exercise the selected path end to end on JSON first. Native readers still
    // consume legacy observations; do not change their storage during this experiment.
    let mapped = if setting("JITK_STORAGE")?.as_str() == "json" {
        Some(select_knowledge(serde_json::to_value(&document)?))
    } else { None };
    let source_lexical = std::mem::take(&mut document.content);
    document.content = Document::new(Frontmatter::parse(&setting("JITK_OKF_FRONTMATTER")?)?, &source_lexical).serialize();
    let (native, diagnostic_remainder) = match mapped {
        Some((mut knowledge, diagnostics)) => {
            knowledge["content"] = serde_json::Value::String(document.content);
            (knowledge, Some(diagnostics))
        }
        None => (serde_json::to_value(&document)?, None),
    };
    Ok(Extracted { parser, native, vectors, source_lexical, diagnostic_remainder })
}

/// The writer's own rule (`ingest`): a source held in this version, by this parser, is not written again.
pub fn publish(store: &mut impl Store, source: &Source) -> Result<&'static str> {
    if let Some(held) = store.held(&source.authority, &source.key)? {
        if held.version == source.version && held.extractor == source.extractor && held.completion == Completeness::Complete { return Ok("unchanged") }
    }
    store.publish(std::slice::from_ref(source)).map_err(|e| anyhow!("{e:?}"))?;
    Ok("admitted")
}


// Expose established retrieval capabilities to native provider adapters.
pub mod resonance_capabilities;
pub use lucid_core;
pub use textdistance;


pub mod retrieval_capabilities;
pub use petgraph;
