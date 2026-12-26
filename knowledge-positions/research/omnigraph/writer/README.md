# Knowledge writer, OmniGraph destination

Access it. Parse it. Emit it. Write KP. Done.

The [generic writer](../../../languages/rust/knowledge-writer/README.md) with OmniGraph's own MCP server
as its destination. Arrow in memory, NDJSON in the request, no staging files.

```sh
OMNIGRAPH_TOKEN=... jitk-omnigraph-writer http://127.0.0.1:8765/mcp GRAPH BRANCH AUTHORITY FILE...
```

| Native tool | Use |
|---|---|
| `query` | Current records of the files in scope, 50 per call |
| `load` (`merge`) | Whole sources, as many as fit in one 64 KiB request |
| `mutate` | Marks a changed source's older version `deprecated` |

Each source gives one position for the file and one per parser output. They point to the original by
path, version digest and byte range. The graph receives no source text, parser detail or vectors, so
text search finds none of these records yet.

- Written for OmniGraph 0.17.1 and the installed `KnowledgeItem` schema (statuses `draft`, `stable`,
  `deprecated`), not the older `schema.pg` in the parent folder.
- An unanswered write is reported as unknown and never replayed. Running again is safe.
- Files removed from disk are not noticed.
