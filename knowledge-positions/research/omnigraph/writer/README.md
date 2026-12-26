# Knowledge writer, OmniGraph destination

Access it. Parse it. Emit it. Write KP. Done.

The [generic writer](../../../languages/rust/knowledge-writer/README.md) with OmniGraph's own MCP server
as its destination. Arrow in memory, NDJSON in the request, no staging files.

```sh
OMNIGRAPH_TOKEN=... jitk-omnigraph-writer http://127.0.0.1:8765/mcp GRAPH BRANCH AUTHORITY FILE...
```

| Native tool | Use |
|---|---|
| `query` | Current records of the files in scope, 50 per call; what a changed file already has stored |
| `load` (`merge`) | Positions, then links, then the file's own position, which makes the file current |
| `mutate` | Marks older versions `deprecated`; makes a returning version current again |

Every position the parser gives is written: headings, paragraphs, syntax nodes. The parser's whole
output is in `values_json` of the file's own position, so for Markdown and similar formats the graph
holds the text. A position already in the graph is never reloaded, so its enrichment is kept.

## Request size

A stock OmniGraph (0.17.1) takes 64 KiB per MCP request. It is a constant in its source,
`REQUEST_BYTES` in `crates/omnigraph-mcp/src/lib.rs`, with no setting. A file whose parser output does
not fit is refused before anything is written. With a server built with a larger constant, set
`OMNIGRAPH_MCP_REQUEST_BYTES` to the same number of bytes.

## Limits

An experiment, for OmniGraph 0.17.1 and the installed `KnowledgeItem` schema, not the older
`schema.pg` in the parent folder.

- An unanswered write is reported as unknown and never replayed. Running again is safe.
- One writer per branch at a time.
- An interrupted run can leave positions of an unfinished file; running again completes it.
- Removed files are not noticed. No vectors are written.
