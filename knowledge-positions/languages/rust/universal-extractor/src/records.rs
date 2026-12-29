//! Writing as KnowledgeItem records, for a storage whose list entry says so: the existing writer, with its own
//! version handling. Nothing is mapped here.
use jitk_knowledge_writer::Source;
use jitk_omnigraph_writer::OmniGraph;

pub fn write(storage: &str, source: &Source) -> anyhow::Result<&'static str> {
    let mut store = OmniGraph::open(storage)?;
    store.read_held(&source.authority, std::slice::from_ref(&source.key))?;
    crate::publish(&mut store, source)
}
