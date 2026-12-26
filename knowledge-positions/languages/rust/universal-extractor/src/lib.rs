use xberg::{extract, ExtractInput, ExtractionConfig, TreeSitterConfig, TreeSitterProcessConfig, CodeContentMode, ChunkingConfig, ChunkerType};
use okf_core::{Document,Frontmatter};
use xberg::plugins::{Plugin,Renderer,register_renderer};
pub struct OkfRenderer;
impl Plugin for OkfRenderer { fn name(&self)->&str {"okf"} }
impl Renderer for OkfRenderer {
    fn render_result(&self, doc:&xberg::ExtractedDocument)->xberg::Result<String> {
        Ok(Document::new(Frontmatter::parse("type: Document\n").expect("constant frontmatter"),&doc.content).serialize())
    }
}

pub fn initialize() -> anyhow::Result<()> {
    register_renderer(std::sync::Arc::new(OkfRenderer))?;
    Ok(())
}

pub fn config() -> ExtractionConfig {
    ExtractionConfig {
        use_cache:false, enable_quality_processing:false, include_document_structure:true, output_format:xberg::core::config::OutputFormat::Custom("okf".into()),
        tree_sitter:Some(TreeSitterConfig {
            process:TreeSitterProcessConfig {structure:true,imports:true,exports:true,comments:true,docstrings:true,symbols:true,diagnostics:true,chunk_max_size:Some(8192),content_mode:CodeContentMode::Raw,..Default::default()},
            ..Default::default()
        }), chunking:Some(ChunkingConfig {max_characters:8192,overlap:0,trim:false,chunker_type:ChunkerType::Markdown,..Default::default()}), ..Default::default()
    }
}

pub async fn emit(uri: &str) -> anyhow::Result<Vec<xberg::ExtractedDocument>> {
    let result = extract(ExtractInput::from_uri(uri), &config()).await?;
    anyhow::ensure!(result.errors.is_empty(), "extraction failed: {:?}", result.errors);
    Ok(result.results)
}
