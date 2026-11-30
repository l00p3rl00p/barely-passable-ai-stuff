# Just-in-Time Knowledge — Ladybug candidate

Current release identity: implementation 0.5.0, SDF 1.4.0 at `98779dbfadb4bd3d51485045a8b49207b42cc184`. Historical SDF 1.3.0 evidence remains version-specific. Existing native kit initially verified against ef80c404. See [MCP-CONFORMANCE.md](MCP-CONFORMANCE.md) for historical 1.2.0 seam verification and [REAL-CORPUS-TEST.md](REAL-CORPUS-TEST.md) for current runtime evidence. This is an independent target implementation, not a port of OmniGraph. Existing schema.cypher and vector-index.cypher remain intact as historical native projection experiments. The runtime uses separate J-prefixed tables in a fresh dedicated database. Do not aim it at an existing production database.

## Current implementation — 2026-11-30

**Architecture unchanged; acceptance remains NO-GO.** The current evidence and complete gate-by-gate assessment are in [CONFORMANCE.md](CONFORMANCE.md). The extractor and its serializer are the existing upstream pinned sources; no local parser, fallback, or replacement is used. The following is the actual target-native physical implementation, not a new architecture.

1. **Extractor:** `native-adapter/build.sh` verifies the four upstream Git blob hashes before compiling the established Rust extractor/serializer. `native_observations.extract` invokes that executable. The caller retains complete supplied native output, ordinal and diagnostics, including failed prefixes. No parser-source edits. A PDF runtime requires `JITK_PDFIUM_LIB` pointing to an ABI-compatible library (tested Chromium 8125). The current shared CSV parser gap is explicit, not papered over.
2. **Emitter:** `Kit.store_observations` stores the exact supplied observation once in `JNative` and its native `JNativeChunk` fragments when needed. The physical fragment ID is not a second knowledge identity. Native unit keys reserve the single shared destination `JItem` identities in the same native emission transaction; rows are inactive, with no KP values or touch. Native acknowledgement ends emission. These are the shared holistic destination records, not a second KP-layer copy. The emitter does not set KP semantics, derive enrichment, create confirmation files, or perform independent readback verification.
3. **KP writer:** `Kit.admit_pending` independently reads the stored native output, maps the unchanged common-record crosswalk, and uses bounded native set updates on exactly the already emitted IDs. No additional KP nodes. Native `JEdge` holds observed relationships. Valid UTF-8 source text has one source-level lexical value, with byte/character span references and exact-name references instead of copying the text into overlapping units. Source-level lexical access still requires the source text alongside the lossless native observation; this is not a zero-byte-overhead representation. The writer publishes touch 0 and native admission receipts atomically per bounded batch. Incomplete parser output is retained but not exposed as complete KPs.

   **Qualification 2026-11-30 (c6d0eaa).** "Valid UTF-8 source text has one source-level lexical value" does **not** mean no duplication: for Markdown the same text is also in `JNative.payload`. A text source that is **not** valid UTF-8 gets no byte/character map, so each child unit stores its own overlapping copy (measured 12x on `sorttable.js`). Both are open mandatory failures. Lexical text is now withheld for sources whose extractor output kinds are not text (images, PDF, Office); unsupported formats fail admission altogether. PDF and Office were not tested.
4. **Enricher:** `Kit.enrich_deterministic`, `Kit.enrich_delta`, and `compact_record.py` update those exact identities. The vector is stored once in native `n.vec`; only deterministic access metadata remains in the record. Accepted finding prose is stored once and native JSON queries search it directly; the official Ladybug JSON extension is loaded/installed as a native query capability, not a data store. Complete edge values live only in native `JEdge`, with the record retaining relationship hashes; missing declared edges can be independently regenerated from original evidence and verified hashes. Multi-evidence primary references and structured-edge quotes are resolved from the owning accepted operation rather than copied. No extra touch on replay.
5. **Maintainer:** `Kit.rescan_many`, `reset_knowledge_many`, `reconcile_lifecycle`, `prune_obsolete`, and `maintain` use native source/version receipts, span hashes and structural fingerprints to reconnect verified unchanged logical units. A changed source gets the canonical versioned identity mandated by UKC-ID-1; ambiguous or changed evidence remains unresolved. Scoped reset retains findings and learned-use anchors natively before removing disposable observations, reconstructs touch-0 knowledge, restores deterministic access and replays accepted intelligence without another contribution. Obsolete scoped disposable payload is pruned only after native current-source reconciliation. Explicitly authorized repair verifies relations/vectors independently and does not invent missing evidence.
6. **Public operations:** `mcp_seam.Seam` exposes the canonical MCP operations using the same Kit; no alternate implementation. Source-backed OKF import validates the original authoritative file and real parser output before admission, then uses the existing emission and writer path. Retry receipts retain operation identity/references rather than another accepted finding payload. Use the existing native code or MCP for investigations, not ad hoc database access. The independent checker and fault-injection tests inspect real native state outside the runtime path.

Native indexes, transaction/WAL files and the zero-payload owner lock are not alternate knowledge stores. No assistant-created runtime auxiliary knowledge file, shadow index or external discovery store is introduced.

### Executed entry point and tests

```sh
export JITK_LADYBUG_EXTRACTOR=/absolute/path/to/adapter-build/target/release/jitk-ladybug-native-adapter
# Required only when PDF sources are used:
export JITK_PDFIUM_LIB=/absolute/path/to/pdfium8125/lib/libpdfium.so
python jitk_ladybug.py --db /absolute/path/to/knowledge.lbdb --root /absolute/path/to/sources --authority my-source --admin mcp
# Run independent acceptance tests with an isolated database:
python -m unittest test_ladybug test_lifecycle test_mcp_seam test_algorithms -v
python native-adapter/test_bulk.py
python native-adapter/test_grouping.py
```

An optional, explicitly selected HTTP transport for a private Site or local UI uses the **same** native MCP server and consumer tool schemas. It is disabled by default, binds only to `127.0.0.1`, requires a caller-provided `JITK_MCP_TOKEN` of at least 32 characters, and rejects administrative mode. No external host, tunnel, credential creation or paid API is enabled by this code. If an already authorized private HTTPS route exists, configure its upstream to the loopback MCP (preserve the upstream loopback Host header). Never expose the native DB or an admin process.

```sh
# Only on the intended native host; reuse your existing configured token.
python jitk_ladybug.py --db /absolute/state/knowledge.lbdb --root /absolute/source --authority q-jitk mcp '{"transport":"http","port":8765}'
```

Do not use `--admin` for an unprivileged consumer process. The actual user installation was not accessible in this environment. Use the existing CLI/MCP entry point, not a separate service.


## Install and run

### Installation acceptance and recovery

A checkout or a connected transport is not an operational installation. Before testing retrieval:

1. Confirm the checked-out commit and response from `capabilities_ladybug` match the intended release. Restart old server processes after upgrading; do not reuse their method catalogue.
2. Install the pinned Python dependencies and build the unchanged shared extractor as below. Confirm the MCP process receives the absolute executable path, not just the interactive shell.
3. The native JSON extension must be available to the Ladybug process. On restricted networks the driver's automatic download may fail even when the host HTTPS proxy works. If that happens, use the exact official extension URL named in the error and install the matching binary into the engine-created cache path. For Ladybug 0.23.1 on Linux x86-64 the observed URL was https://extension.ladybugdb.com/v0.23.0/linux_amd64/json/libjson.lbug_extension and cache path was `~/.lbdb/extension/0.23.0/linux_amd64/json/libjson.lbug_extension`. Other platforms or versions must use their actual native paths. Do not bypass the extension or rewrite queries to conceal the dependency.
4. Restore the **same** existing database, exact bound root and authority. A restored database without its authoritative source files is not a fully operational knowledge installation. Recover exact original bytes from the recorded source revision/hash; never silently replace them with newer files, reset the database, or claim an unverified excerpt. For reference sources restore the approved host configuration.
5. Initialize the actual MCP client, list tools, call capabilities and list_projects, then execute a real ranked or hybrid query and resolve one hit with exact evidence. A partial result with inaccessible sources is an installation/coverage issue, not proof of poor retrieval. Verify admission separately via the authorized scanner; consumer mode intentionally hides administrative tools.

Hybrid example: `method:"hybrid", options:{"methods":["ranked","fuzzy","vector","resonance"],"hops":2,"limit":5}`. Graph traversal is requested with hops and bounds, not as an entry in the hybrid methods array. Use standalone graph search only with a known canonical ID. Check coverage before interpreting missing vector or resonance hits.


Current candidate: see [executed evidence](jitk-info/IMPLEMENTATION-EVIDENCE.md). The parser is the existing shared Rust extractor, not a Python reader. Build the adapter before running the CLI or MCP; use the exact upstream checkout identified in the research README.

```sh
native-adapter/build.sh /absolute/path/to/quatrus-scratchpad /absolute/path/to/adapter-build
export JITK_LADYBUG_EXTRACTOR=/absolute/path/to/adapter-build/target/release/jitk-ladybug-native-adapter
```

Use an isolated derived database for testing. An existing integrated native v2 database receives additive coordinate/anchor columns. Status diagnoses old duplicate representations; an explicitly authorized `reset_knowledge` reconstructs those projections in place while preserving readable accepted discoveries and learned-use state. Do not delete the database file to perform this upgrade. Other historical layouts are not implicitly migrated.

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

The root is an authorized local directory, authority is a stable caller-supplied identity namespace, source keys are relative paths, the database must live outside that root. The DB binds the exact resolved root and authority. Use OS permissions to protect both; never give consumers the admin process or unrestricted filesystem/DB access. Only one owning process may open a database at once. The POSIX ownership guard rejects competing public CLI calls with database_busy before opening native state. Close CLI before starting MCP or vice versa. Do not bypass native locks. One-source scan then immediate retrieval is supported. For a standalone scan with inter-source public access, add --admin --cooperative before scan; a concurrent CLI reader adds --wait-lock before its operation. Each source is natively checkpointed and owner released before the next source. A normal full scan or MCP owner retains exclusive access while active. No cloud services or mandatory LLM calls. The native buffer pool is configurable in MiB via JITK_LADYBUG_BUFFER_MB (default 1024; the large Barely Passable graph reconciliation exercised 1536). Use a volume with adequate free space for native DB, WAL and checkpoint shadow files.

MCP host config (replace paths with actual absolute paths; consumer mode intentionally excludes host administration):
```json
{
  "mcpServers": {
    "just-in-time-knowledge-ladybug": {
      "command": "/absolute/ladybug/.venv/bin/python",
      "args": ["/absolute/ladybug/jitk_ladybug.py", "--db", "/absolute/state/knowledge.lbdb", "--root", "/absolute/source", "--authority", "my-repository", "mcp"],
      "env": {"JITK_LADYBUG_EXTRACTOR": "/absolute/adapter-build/target/release/jitk-ladybug-native-adapter"}
    }
  }
}
```

MCP stdio servers do not inherit the host shell environment: without the `env` entry (or the adapter on the server's PATH) every scan/rescan returns `partial` with `universal_extractor_unavailable`. For trusted host administration only, add --admin before mcp, or use CLI. Do not expose this admin instance to a normal LLM consumer. All tools use the _ladybug suffix; the CLI uses the identical method. MCP exposes the current implementation identity and live request/response schemas: scope is an explicit object with project equal to the configured authority. No partition support. Explicit sources are individual authorized local paths, file URIs, or approved HTTPS locators (see REMOTE-SOURCES.md). The public CLI can use the same validated operation seam without an MCP connection: use request with an operation and args object. Legacy CLI signatures remain available for compatibility. For repeated public calls without MCP, use session instead of request: send one JSON operation/args object per input line and receive one result per line. It owns the same native database until stdin closes, preserving session-only retrieval receipts for explicit resonance. No new daemon, service or storage path.

**[SUPERSEDED 2026-11-30, in part]** "returns `partial` with `universal_extractor_unavailable`" above: the envelope code is `incomplete_native_payload`; `universal_extractor_unavailable` is the per-source failure message.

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
| reset_enrichment | Clears accepted projection and derived vector, touch 0; native accepted findings retained; resonance retained. |
| reset_knowledge | Rebuild from sources and native accepted findings; same-ID replay, unresolved reported; preserves learned-use events. |
| reset_all | Deletes selected native/KP/learned-use projections, retains originals and native accepted findings. No scan. |
| reset_resonance | Deletes selected learned-use events only. |
| reset_schema | Explicit unsupported; preserves current/legacy tables. |
| export_okf | Legacy CLI emits x-ukc YAML; standard request/MCP exports verified OKF 0.3 bundle with exact source bytes and native observation. Import remains unsupported. |

For MCP destructive resets use boolean confirm=true, e.g. {"scope":{"project":"my-repository"},"confirm":true}. Legacy CLI accepts exact operation-name confirmation. Confirmation alone is not authorization; admin process and OS permission required. Accepted findings are stored in the existing native item while attached; when reset removes the item or enrichment, the same finding moves atomically to native retained state. No auxiliary persisted payload is permitted without explicit user approval.

## Design and official native evidence

- Ladybug property graph, native PKs, directed relationships, native serializable transactions, persistent on-disk storage: https://docs.ladybugdb.com/get-started/ and https://docs.ladybugdb.com/cypher/transaction/
- Python client https://docs.ladybugdb.com/client-apis/python/; actual installed PyPI distribution and import real-ladybug / real_ladybug 0.15.3. The binding segfaulted with long string parameters in versions 0.15.2 and 0.15.3 during native preparation/execution; fixed internal query templates encode only typed JSON literals. No user-supplied query text. This workaround needs further adversarial testing; do not deploy as a multi-tenant service.
- Native array_cosine_similarity executed; HNSW extension installation blocked by extension host connection. Exact native scan remains supported; not approximate HNSW. https://docs.ladybugdb.com/extensions/vector/
- One canonical UKC record per source-native unit. JNative stores emitted observations (large serialized observations use lossless compressed JNativeChunk parts with integrity verification), JItem contains shared record and native materialized searchable/vector fields, JEdge is the native materialization of record relations. No separate persistent graph or vector engine. Source and accepted discoveries outside disposable graph. Logical author/machine digests exclude resonance, vector and lifecycle. Independent assessment baselines and cross-version relocation remain incomplete.
- Local native readers are limited to Python AST, CommonMark tokens, native Tree-sitter JavaScript/TypeScript grammar bindings, CSV, JSON, UTF-8 text and opaque bytes. JavaScript files are input data, never a runtime or proof-of-concept dependency. JavaScript/TypeScript positions use named declarations and imports/exports while the full syntax tree is retained. The actual universal Rust extractor is a separate repository; its source was inspected via GitHub, but this environment lacks a Rust compiler and private git clone credentials. This local reader is a limited characterization, NOT a replacement scanner or a claim that the universal ingestion contract is fully implemented. No HTML DOM/browser or PDF/Office parser integration. Markdown block hierarchy is derived from actual token nesting; detailed inline byte span unresolved.
- Accepted discoveries commit atomically in Ladybug with their item, evidence edges and touch. Failed native transactions leave no accepted finding. Semantic truth is not independently verified by exact quotation. No LLM direct Cypher. No automated host watcher or background scheduling.
- Source-relative scope and version checking; stale IDs retained as history and exact reads rejected. Same-version accepted replay tested. Changed-version discoveries explicitly unresolved; no speculative relocation. Full cross-version evidence rebind, independent logical assessment baselines, cross-process availability is observed between source commits in cooperative CLI mode; simultaneous access during a single source write, full MCP concurrent availability, timeout/load, complete universal-reader compatibility, and twelve graph algorithms remain unverified. See real-corpus evidence; do not certify full conformance from these tests.

## Known limits at c6d0eaa (2026-11-30)

- **Correction to the MCP paragraph above:** a missing extractor makes the result `partial` with code `incomplete_native_payload`; `universal_extractor_unavailable` appears in the per-source failure message, not as the envelope code.
- **Buffer pool:** 1024 MiB is this kit's setting (`jitk_ladybug.py:43`, `JITK_LADYBUG_BUFFER_MB`), not Ladybug's default. The DSH corpus fails at it; 2048 MB completes and is a workaround only.
- **No physical reclamation** of the database file has been demonstrated.
- **Search:** no relevance ranking or spread across files; hits give no snippet or unit kind; vector search over unenriched records reports `completed` with nothing.
- **Acceptance: NO-GO.** See [Round 2 lessons](LESSONS-LEARNED-AND-APPLIED.md).
