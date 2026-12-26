//! OmniGraph: the existing writer's destination, with its own version handling. Nothing is mapped here.
//! Vectors stay in the source's stored parser output: the graph has no column for this model's space.
use jitk_knowledge_writer::{Source, Store};
use jitk_omnigraph_writer::OmniGraph;
use jitk_universal_extractor::setting;

pub fn write(source: &Source) -> anyhow::Result<()> {
    let mut store = OmniGraph::new(setting("OMNIGRAPH_MCP_URL")?, &setting("OMNIGRAPH_TOKEN")?, setting("OMNIGRAPH_GRAPH")?,
        setting("OMNIGRAPH_BRANCH")?, setting("OMNIGRAPH_MCP_REQUEST_BYTES")?.parse()?);
    store.read_held(&source.authority, std::slice::from_ref(&source.key))?;
    store.publish(std::slice::from_ref(source)).map_err(|e| anyhow::anyhow!("{e:?}"))
}
