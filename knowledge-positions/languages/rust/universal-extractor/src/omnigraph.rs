//! OmniGraph: the existing writer's destination, with its own version handling. Nothing is mapped here.
//! Vectors stay in the source's stored parser output: the writer does not fill `vector_model2vec_256` yet.
use jitk_knowledge_writer::Source;
use jitk_omnigraph_writer::OmniGraph;
use jitk_universal_extractor::setting;

pub fn write(source: &Source) -> anyhow::Result<&'static str> {
    let mut store = OmniGraph::new(setting("OMNIGRAPH_MCP_URL")?, &setting("OMNIGRAPH_TOKEN")?, setting("OMNIGRAPH_GRAPH")?,
        setting("OMNIGRAPH_BRANCH")?, setting("OMNIGRAPH_MCP_REQUEST_BYTES")?.parse()?);
    store.read_held(&source.authority, std::slice::from_ref(&source.key))?;
    crate::publish(&mut store, source)
}
