//! Storage-independent access, native extraction and OKF emission.
//! Reuses Xberg's dispatch and okf-core's serializer; no KP construction or persistence here.
//! Based on Experiment 13 (Actions run 51897912541); the packaged crate is not yet compiled.
use xberg::{extract, ExtractInput, ExtractionConfig, TreeSitterConfig, TreeSitterProcessConfig, CodeContentMode, ChunkingConfig, ChunkerType};
use okf_core::{Document,Frontmatter};
use xberg::plugins::{Plugin,Renderer,register_renderer};
/// Native renderer hook avoids a second parsing or serialization pipeline.
/// Only content is rendered into OKF; other native fields remain in the returned document.
pub struct OkfRenderer;
impl Plugin for OkfRenderer { fn name(&self)->&str {"okf"} }
impl Renderer for OkfRenderer {
    fn render_result(&self, doc:&xberg::ExtractedDocument)->xberg::Result<String> {
        Ok(Document::new(Frontmatter::parse("type: Document\n").expect("constant frontmatter"),&doc.content).serialize())
    }
}

/// Register once at process startup using Xberg's own plugin registry.
pub fn initialize() -> anyhow::Result<()> {
    register_renderer(std::sync::Arc::new(OkfRenderer))?;
    Ok(())
}

/// Experiment configuration: bypass extraction cache and quality transformations,
/// retain native structure and code observations. Markdown output keeps headings, tables and links
/// in the groups; Plain and the custom "okf" renderer strip them, and "okf" adds a header absent from the source.
/// The 8192-character grouping target is the experimental setting, not a proven optimum.
/// Zero overlap avoids duplicated group text; no trimming preserves boundary whitespace.
/// The Markdown chunker needs no switch for code: detected code uses tree-sitter's own groups.
/// Static embeddings are compiled in but not requested here.
pub fn config() -> ExtractionConfig {
    ExtractionConfig {
        use_cache:false, enable_quality_processing:false, include_document_structure:true, output_format:xberg::core::config::OutputFormat::Markdown,
        tree_sitter:Some(TreeSitterConfig {
            process:TreeSitterProcessConfig {structure:true,imports:true,exports:true,comments:true,docstrings:true,symbols:true,diagnostics:true,chunk_max_size:Some(8192),content_mode:CodeContentMode::Raw,..Default::default()},
            ..Default::default()
        }), chunking:Some(ChunkingConfig {max_characters:8192,overlap:0,trim:false,chunker_type:ChunkerType::Markdown,..Default::default()}), ..Default::default()
    }
}

/// Delegate URI access and parser selection to Xberg; propagate extraction failures.
/// Return full native results rather than dropping structure or metadata at the OKF boundary.
pub async fn emit(uri: &str) -> anyhow::Result<Vec<xberg::ExtractedDocument>> {
    extract_input(ExtractInput::from_uri(uri)).await
}

/// Reuse already accessed bytes or a native URI without a second parser.
pub async fn extract_input(input: ExtractInput) -> anyhow::Result<Vec<xberg::ExtractedDocument>> {
    let result = extract(input, &config()).await?;
    anyhow::ensure!(result.errors.is_empty(), "extraction failed: {:?}", result.errors);
    Ok(result.results)
}

/// Standard native MCP invocation; destination mapping stays outside the transport.
pub mod mcp;
