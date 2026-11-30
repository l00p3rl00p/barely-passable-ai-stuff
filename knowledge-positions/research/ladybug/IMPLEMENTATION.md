# Just-in-Time Knowledge — Ladybug candidate

Framework pin: 1e9a3a88dd721d3dad9e617f1cbaf831260ec034 (restored SDF 1.3.0; identical specification tree to 29ab4d1). Existing native kit initially verified against ef80c404. See [MCP-CONFORMANCE.md](MCP-CONFORMANCE.md) for historical 1.2.0 seam verification and [REAL-CORPUS-TEST.md](REAL-CORPUS-TEST.md) for current runtime evidence. This is an independent target implementation, not a port of OmniGraph. Existing schema.cypher and vector-index.cypher remain intact as historical native projection experiments. The runtime uses separate J-prefixed tables in a fresh dedicated database. Do not aim it at an existing production database.

## Install and run

Current candidate: see [executed evidence](jitk-info/IMPLEMENTATION-EVIDENCE.md). The parser is the existing shared Rust extractor, not a Python reader. Build the adapter before running the CLI or MCP; use the exact upstream checkout identified in the research README.

```sh
native-adapter/build.sh /absolute/path/to/quatrus-scratchpad /absolute/path/to/adapter-build
export JITK_LADYBUG_EXTRACTOR=/absolute/path/to/adapter-build/target/release/jitk-ladybug-native-adapter
```

Use a fresh derived database; the prior layout is not migrated in place.

Python 3.12 used in verification. From this directory:

```sh
python -m venv .venv
. .venv/bin/activate
pip install -r requirements.txt
mkdir -p /tmp/jitk-example/source
printf '# Graph\n\nOriginal source evidence.\n' > /tmp/jitk-example/source/example.md
python jitk_ladybug.py --db /tmp/jitk-example/knowledge.lbdb --root /tmp/jitk-example/source --authority example --admin scan_ladybug
python jitk_ladybug.py --db /tmp/jitk-example/knowledge.lbdb --root /tmp/jitk-example/source --authority example search_ladybug '{"query":"Graph"}'
python jitk_ladybug.py --db /tmp/jitk-example/knowledge.lbdb --root /tmp/jitk-example/source --authority example status_ladybug
python test_ladybug.py
```

The root is an authorized local directory, authority is a stable caller-supplied identity namespace, source keys are relative paths, the database and durable discovery journal must live outside that root. The DB binds the exact resolved root and authority. Use OS permissions to protect both; never give consumers the admin process or unrestricted filesystem/DB access. Only one owning process may open a database at once. The POSIX ownership guard rejects competing public CLI calls with database_busy before opening native state. Close CLI before starting MCP or vice versa. Do not bypass native locks. One-source scan then immediate retrieval is supported. For a standalone scan with inter-source public access, add --admin --cooperative before scan; a concurrent CLI reader adds --wait-lock before its operation. Each source is natively checkpointed and owner released before the next source. A normal full scan or MCP owner retains exclusive access while active. No cloud services or mandatory LLM calls. The native buffer pool is configurable in MiB via JITK_LADYBUG_BUFFER_MB (default 1024; the large Barely Passable graph reconciliation exercised 1536). Use a volume with adequate free space for native DB, WAL and checkpoint shadow files.

MCP host config (replace paths with actual absolute paths; consumer mode intentionally excludes host administration):
```json
{
  "mcpServers": {
    "just-in-time-knowledge-ladybug": {
      "command": "/absolute/ladybug/.venv/bin/python",
      "args": ["/absolute/ladybug/jitk_ladybug.py", "--db", "/absolute/state/knowledge.lbdb", "--root", "/absolute/source", "--authority", "my-repository", "mcp"]
    }
  }
}
```

For trusted host administration only, add --admin before mcp, or use CLI. Do not expose this admin instance to a normal LLM consumer. All tools use the _ladybug suffix; the CLI uses the identical method. MCP uses the normative SDF 1.3.0 request/response schemas: scope is an explicit object with project equal to the configured authority. No partition support. Explicit sources are individual authorized local paths or file URIs. The public CLI can use the same validated operation seam without an MCP connection: use request with an operation and args object. Legacy CLI signatures remain available for compatibility. For repeated public calls without MCP, use session instead of request: send one JSON operation/args object per input line and receive one result per line. It owns the same native database until stdin closes, preserving session-only retrieval receipts for explicit resonance. No new daemon, service or storage path.

Example: `python jitk_ladybug.py --db /tmp/jitk-example/knowledge.lbdb --root /tmp/jitk-example/source --authority example request '{"operation":"answer","args":{"scope":{"project":"example"},"question":{"kind":"count","query":"Graph","method":"lexical"}}}'`.

| Operation | Outcome |
|---|---|
| scan / rescan | Native observations persisted before KP admission. Receipt counts and source digests; partial results explicit. |
| get / native_observation / resolve | Same canonical ID, logical record, stored native output; exact original bytes only after hash/span check. |
| answer | Deterministic count, list, get, resolve, neighbors; counts require complete current source admission and method coverage. |
| search | lexical substring, exact native title/name/ID/source key, source location, native cosine over compatible vector. Bounded results with currency. |
| neighbors | Native directed adjacency with evidence; active endpoints only. |
| enrich_deterministic | Selected record, signed SHA-256 hash vector, native cosine; no LLM. |
| enrich | Expected version, category, explanation, evidence ID, unique operation ID, explicit qualification and exact evidence quote. Reject questions, missing quotes and version mismatch; verified reference/quote does not prove semantic entailment. |
| retrieve / reinforce / activation | Explicit exact retrieval receipt, separate reinforcement in same process, daily-bucket cosine/decay activation. No automatic increase. |
| status / maintain / verify | Fresh active record and native adjacency/vector checks; maintain apply requires admin. Not comprehensive native structural corruption repair. |
| reset_enrichment | Clears accepted projection and derived vector, touch 0; durable journal retained; resonance retained. |
| reset_knowledge | Rebuild from sources and committed journal; same-ID replay, unresolved reported; preserves learned-use events. |
| reset_all | Deletes selected native/KP/learned-use projections, retains originals and committed journal. No scan. |
| reset_resonance | Deletes selected learned-use events only. |
| reconcile_journal | Admin checks projected findings against pending journal entries and records native outcome; no blind replay. |
| reset_schema | Explicit unsupported; preserves current/legacy tables. |
| export_okf | Legacy CLI emits x-ukc YAML; standard request/MCP exports verified OKF 0.3 bundle with exact source bytes and native observation. Import remains unsupported. |

For MCP destructive resets use boolean confirm=true, e.g. {"scope":{"project":"my-repository"},"confirm":true}. Legacy CLI accepts exact operation-name confirmation. Confirmation alone is not authorization; admin process and OS permission required. Keep journal alongside DB but outside reset scope; back it up independently. Pending journal transactions block resets until reconciled; journal is not a replacement for a native transaction. A replay after external journal loss cannot restore discoveries. No claim of crash-fault certification.

## Design and official native evidence

- Ladybug property graph, native PKs, directed relationships, native serializable transactions, persistent on-disk storage: https://docs.ladybugdb.com/get-started/ and https://docs.ladybugdb.com/cypher/transaction/
- Python client https://docs.ladybugdb.com/client-apis/python/; actual installed PyPI distribution and import real-ladybug / real_ladybug 0.15.3. The binding segfaulted with long string parameters in versions 0.15.2 and 0.15.3 during native preparation/execution; fixed internal query templates encode only typed JSON literals. No user-supplied query text. This workaround needs further adversarial testing; do not deploy as a multi-tenant service.
- Native array_cosine_similarity executed; HNSW extension installation blocked by extension host connection. Exact native scan remains supported; not approximate HNSW. https://docs.ladybugdb.com/extensions/vector/
- One canonical UKC record per source-native unit. JNative stores emitted observations (large serialized observations use lossless compressed JNativeChunk parts with integrity verification), JItem contains shared record and native materialized searchable/vector fields, JEdge is the native materialization of record relations. No separate persistent graph or vector engine. Source and accepted discoveries outside disposable graph. Logical author/machine digests exclude resonance, vector and lifecycle. Independent assessment baselines and cross-version relocation remain incomplete.
- Local native readers are limited to Python AST, CommonMark tokens, native Tree-sitter JavaScript/TypeScript grammar bindings, CSV, JSON, UTF-8 text and opaque bytes. JavaScript files are input data, never a runtime or proof-of-concept dependency. JavaScript/TypeScript positions use named declarations and imports/exports while the full syntax tree is retained. The actual universal Rust extractor is a separate repository; its source was inspected via GitHub, but this environment lacks a Rust compiler and private git clone credentials. This local reader is a limited characterization, NOT a replacement scanner or a claim that the universal ingestion contract is fully implemented. No HTML DOM/browser or PDF/Office parser integration. Markdown block hierarchy is derived from actual token nesting; detailed inline byte span unresolved.
- Discovery journal persists proposal before native transaction and commit marker after; pending outcomes require explicit reconciliation. Semantic truth is not independently verified by exact quotation. No LLM direct Cypher. No automated host watcher or background scheduling.
- Source-relative scope and version checking; stale IDs retained as history and exact reads rejected. Same-version accepted replay tested. Changed-version discoveries explicitly unresolved; no speculative relocation. Full cross-version evidence rebind, independent logical assessment baselines, cross-process availability is observed between source commits in cooperative CLI mode; simultaneous access during a single source write, full MCP concurrent availability, timeout/load, complete universal-reader compatibility, and twelve graph algorithms remain unverified. See real-corpus evidence; do not certify full conformance from these tests.
