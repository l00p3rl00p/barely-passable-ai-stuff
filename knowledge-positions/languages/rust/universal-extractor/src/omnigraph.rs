//! OmniGraph: the existing writer's destination, with its own version handling. Nothing is mapped here.
//! Vectors stay in the source's stored parser output: the writer does not fill `vector_model2vec_256` yet.
use jitk_knowledge_writer::Source;
use jitk_omnigraph_writer::OmniGraph;
use crate::setting;

fn connect() -> anyhow::Result<OmniGraph> {
    Ok(OmniGraph::new(setting("OMNIGRAPH_MCP_URL")?, &setting("OMNIGRAPH_TOKEN")?, setting("OMNIGRAPH_GRAPH")?,
        setting("OMNIGRAPH_BRANCH")?, setting("OMNIGRAPH_MCP_REQUEST_BYTES")?.parse()?))
}

/// Read via the writer's existing native MCP connection and settings.
pub fn query(query: &str, params: serde_json::Value) -> anyhow::Result<serde_json::Value> {
    connect()?.read_query(query, params)
}

pub fn read_tools() -> anyhow::Result<serde_json::Value> {
    connect()?.read_tools()
}

pub fn write(source: &Source) -> anyhow::Result<&'static str> {
    let mut store = connect()?;
    store.read_held(&source.authority, std::slice::from_ref(&source.key))?;
    crate::publish(&mut store, source)
}
