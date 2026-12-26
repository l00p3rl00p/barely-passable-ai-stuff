# Knowledge writer, OmniGraph destination

Access it. Parse it. Emit it. Write KP. Done.

The [generic writer](../../../languages/rust/knowledge-writer/README.md) with OmniGraph's own MCP server
as its destination. Arrow in memory, NDJSON in the request, no staging files.

```sh
OMNIGRAPH_TOKEN=... jitk-omnigraph-writer http://127.0.0.1:8765/mcp GRAPH BRANCH AUTHORITY FILE...
```

| Native tool | Use |
|---|---|
| `query` | Current records of the files in scope, 50 per call; which positions of a changed file already exist |
| `load` (`merge`) | Whole sources, as many as fit in one 64 KiB request |
| `mutate` | Marks a changed source's older version `deprecated`; makes a returning version current again |

Each source gives one position for the file and one per parser output. A position already in the graph
is never reloaded, so its enrichment is kept.

- Written for OmniGraph 0.17.1 and the installed `KnowledgeItem` schema (statuses `draft`, `stable`,
  `deprecated`), not the older `schema.pg` in the parent folder.
- An unanswered write is reported as unknown and never replayed. Running again is safe.
- One writer per branch at a time.

## Not SDF-conformant

An experiment. Reviewed against the SDF on 2026-12-26. Open:

| Rule | Gap |
|---|---|
| `contracts/native-ingestion.md`: everything the parser supplies reaches storage | **The parser's output is not stored.** Each record says `native.storage: not_stored` |
| `contracts/common-record.md` 3.4: keep the parser's real units | A whole document is one position; headings, functions and paragraphs are not separate positions |
| Lexical and vector access | None recorded, so text and vector search find nothing |
| Removed sources | Not noticed |

Size of the first two, for 200 files of this repository: 240,800 positions instead of 400, and 37.6 MB of
native output. One MCP request holds 64 KiB.
