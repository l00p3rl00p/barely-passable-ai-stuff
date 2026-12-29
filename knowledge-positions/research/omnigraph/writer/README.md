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

Each paragraph, heading, list item and text group also has its own text as it reads in `values_json`
(`{"text": ...}`), so the stored query `ask` answers a question with the passage, its address and what
holds it in one call. Its byte position and `span_sha256` are given only where the original confirms them.
Xberg reports no usable position for text it rewrote (links, bold, tables), and the writer does not guess.
Tables have no text of their own; the text group around them does. A source stored before
this existed is written once more at its next admission: its positions get their text and hash, and their
enrichment and links stay as they are.

## Request size and long parser outputs

Records are packed into as few requests as fit. A parser output too long for one record is cut into
pieces of at most 40,000 escaped bytes: the first is in `values_json` of the file's own position, the
rest are `NativeOutput` rows (`source` = that position's id, `seq` = 1, 2, ...). `values_pieces` in
`native_json` says how many there are; joined in order they are the original JSON. The pieces are small
because OmniGraph's MCP answers at most 96 KiB: a larger value could be stored but not read back.

So a stock OmniGraph (0.17.1, 64 KiB per MCP request) takes every length of output. That 64 KiB is a
constant with no setting; `omnigraph-mcp-32mb.patch` raises it to 32 MiB, which means fewer requests:

```sh
git clone --branch v0.17.1 https://github.com/ModernRelay/omnigraph && cd omnigraph
git apply /path/to/omnigraph-mcp-32mb.patch
cargo build --release --locked -p omnigraph-server --bin omnigraph-server
```

Settings that go with it, and the order of a reinstall: `../BEFORE-REINSTALL.md`.

Install the result in place of `omnigraph-server`, restart it, and run the writer with
`OMNIGRAPH_MCP_REQUEST_BYTES=33554432`.

## Limits

An experiment, for the `schema.pg` and `queries/kp.gq` in the parent folder. Exercised with OmniGraph 0.17.1.

- An unanswered write is reported as unknown and never replayed. Running again is safe.
- One writer per branch at a time.
- An interrupted run can leave positions of an unfinished file; running again completes it.
- Removed files are not noticed.
- Supplied vectors are written with the record (2026-12-29). Before writing, a value the graph has no
  place for is refused by name (`load` alone drops it and reports success); afterwards the stored values
  are counted against the emitted ones. An installed graph needs `../schema.pg` applied first.

## Release 3 (2026-12-28): supersedes the command line and `OMNIGRAPH_*` settings above

The writer takes its server, login, graph, branch and request size from a storage list entry with `write.records: "KnowledgeItem"` ([example](../../../languages/rust/storages/storages.example.json)):

```sh
jitk-omnigraph-writer STORAGE AUTHORITY FILE...
```

2026-12-29: the `jitk-omnigraph-writer` program above is removed; write through `jitk-universal-extractor`.
