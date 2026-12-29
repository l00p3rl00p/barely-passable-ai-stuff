//! Admission's connection to the universal bundle (languages/rust/universal-extractor): its parser, its KP
//! construction and its row writer, on the database this server has open. Nothing is parsed or mapped here.
//!
//! Settings are the bundle's own (bundle.env, xberg.toml). Two of them do not apply here, because the
//! server decides both per request: JITK_AUTHORITY and JITK_LADYBUG_DATABASE.
use std::path::PathBuf;
use std::sync::{Once, OnceLock};

use jitk_knowledge_writer::Source;
use jitk_universal_extractor as bundle;

/// The parser settings this release ships with; the editable copy is `$JITK_HOME/xberg.toml`.
const XBERG: &str = include_str!("../../../../languages/rust/universal-extractor/xberg.toml");
/// Used when the host sets nothing: the values of bundle.env, with this server's own storage.
const DEFAULTS: &[(&str, &str)] = &[("JITK_STORAGE", "ladybug"), ("JITK_PARSER", "xberg-1.1.0"), ("JITK_OKF_FRONTMATTER", "type: Document"),
    ("JITK_VECTOR_SPACE", "ladybug-model2vec-0.11.0-e894d7bca4ea79148bc7294370eae5b1fee1e0deff4dad689c3e9729b41802b4")];

fn text(e: impl std::fmt::Display) -> String { format!("{e:#}") }

/// Fills in what the host left unset and checks that the settings load. Called once at start, before any
/// other thread; a scan repeats only the check, so a changed xberg.toml applies from the next scan.
pub fn check() -> Result<String, String> {
    static READY: Once = Once::new();
    READY.call_once(|| {
        for (k, v) in DEFAULTS { if std::env::var_os(k).is_none() { std::env::set_var(k, v) } }
        if std::env::var_os("JITK_PARSER_CONFIG").is_none() {
            let path = crate::workspace::home().join("xberg.toml");
            // Never overwritten: from the first start on, this file is the host's.
            if !path.exists() { let _ = std::fs::create_dir_all(crate::workspace::home()).and_then(|_| std::fs::write(&path, XBERG)); }
            std::env::set_var("JITK_PARSER_CONFIG", path);
        }
    });
    // Another storage must be in the list, and take records: a scan here parses, and hands over records.
    if let Some(name) = elsewhere() {
        let storage = bundle::storages::storage(&name).map_err(|e| format!("JITK_STORAGE: {e:#}"))?;
        if !storage.write.is_some_and(|w| w.tool.is_none() && w.records.is_some()) {
            return Err(format!("JITK_STORAGE: scan can send records only; storage {name} has no write.records (write to it with jitk-universal-extractor)"))
        }
    }
    let config = bundle::setting("JITK_PARSER_CONFIG").map_err(text)?;
    Ok(bundle::settings().map_err(|e| format!("parser settings {config}: {e:#}"))?.1)
}

/// The storage that scan writes to, when it is not this server's own database. This server is the provider
/// called `ladybug`: for that name it writes through its embedded writer and never calls itself.
pub fn elsewhere() -> Option<String> { std::env::var("JITK_STORAGE").ok().filter(|s| !s.is_empty() && s != "ladybug") }

/// The parser ends a failed model download with a remark about its checksum list, which is not the cause.
fn unparsed(e: &str) -> String {
    match e.split_once("Failed to download ").map(|(_, what)| what.split(": ").next().unwrap_or(what)) {
        Some(what) => format!("the embedding model could not be downloaded: {what}. Allow this server to reach huggingface.co, or give it a copy: \
            HF_HUB_CACHE names a Hugging Face cache folder that holds it, and HF_HUB_OFFLINE=1 uses only that folder"),
        None => format!("universal extraction failed: {e}"),
    }
}

/// One source, parsed and constructed. `parse_as`: its name for the parser, when that differs from its key.
/// `reference`: no copy of the original is kept beside the parser's output; its positions hold their own text.
/// Architectural decision (2026-12-27): Native supplies the JITK-designated stored retrieval
/// location for ingestion; reference uses the original or referenced location. KP construction
/// and identity must be identical; only retrieval location differs. This is the intended contract,
/// not a claim that the current implementation has been verified against it.
pub fn source(authority: &str, key: &str, parse_as: &str, raw: &[u8], reference: bool) -> Result<Source, String> {
    let _span = tracing::info_span!("parse", source = key).entered();
    static ASYNC: OnceLock<tokio::runtime::Runtime> = OnceLock::new();
    let run = ASYNC.get_or_init(|| tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build().expect("threads for the parser"));
    let extracted = run.block_on(bundle::parse(parse_as, raw)).map_err(|e| unparsed(&format!("{e:#}")))?;
    let mut source = jitk_knowledge_writer::from_extracted(authority, key, raw, &extracted.parser, &extracted.native).map_err(text)?;
    source.vector_space = bundle::setting("JITK_VECTOR_SPACE").ok().filter(|s| !s.is_empty());
    if reference { source.observation = source.observation.slice(0, 1) }
    Ok(source)
}

/// Writes to another storage instead. This server searches Ladybug only, so the row says where the source went.
pub fn to_storage(storage: &str, source: &Source) -> Result<serde_json::Value, String> {
    let status = bundle::records::write(storage, source).map_err(|e| format!("{e:#}"))?;
    Ok(serde_json::json!({"key": source.key, "status": status, "count": source.position.num_rows(), "removed": 0, "written_to":
        format!("storage {storage}; this server's search does not read it")}))
}

/// Where the writer puts its Parquet files between building and loading them.
pub fn staging() -> PathBuf { std::env::temp_dir().join(format!("jitk-scan-{}", std::process::id())) }
