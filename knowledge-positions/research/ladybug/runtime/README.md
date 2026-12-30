> **Retired RC2 Rust application — 2026-12-29.** The executable and its build/install sources are removed from RC3. This directory holds historical documentation, test/evidence records and the engine-fetch helper still used by native `ladybug-mcp` CI. The exact pre-retirement source is preserved in Git at `5664a5a3fcb2b25312bc9cb09a800000e08baae0`; use that revision or the RC2 release to reproduce its historical tests. The current application is [JITK Capture](../../../languages/rust/capture/README.md), using the native storage MCP. Do not revive the retired runtime or treat the historical instructions below as RC3 instructions.

# Ladybug JITK — Rust runtime (in progress)

Native Rust implementation of the Ladybug JITK MCP, per the
[SDF conformance specification](../JITK-Ladybug-SDF-Conformance-Review.md) (spec revision `6cc50d2`).
It is fully Rust: no Python, no subprocess, no wrapper around the old runtime. The engine is embedded
in-process through `lbug =0.23.1`, the same storage engine as `ladybug==0.23.1`, so it opens existing
databases unchanged.

**Status: PARTIAL. Phase 1 is 0/8 established (no Phase 1 assessment has been run).** The Python runtime is not a conformance reference:
it violates the SDF in the ways the spec lists. Tests that compare against Python output only prove
that old behaviour was preserved; they are never SDF evidence.

## Phase 1 (spec §2), evidence only

| Component | Phase 1 | What exists now | What is missing |
|---|---|---|---|
| Universal scanner | NO | The Universal Bundle (`languages/rust/universal-extractor`, called in `bundle.rs`); `scan` admits local and explicit HTTPS sources in ingest or reference mode (`admit.rs`, `remote.rs`); `rescan` re-admits them (`tools.rs`). An unchanged source is skipped while its parser and settings are the same; a format without a parser fails with its reason | no Phase 1 assessment run |
| Target emitter | NO | `research/ladybug/writer` (rows from Parquet, created by query), one transaction per source (`admit.rs`) | no Phase 1 assessment run |
| Target KP writer | NO | `admit.rs` (touch 0), `enrich.rs` (touch 1), `tools.rs` enrich (touch 2/3, frozen at 3) | no Phase 1 assessment run |
| Target KP enricher | NO | `enrich_deterministic` (touch 1, Cypher writes; record integrity checked in Rust against recorded findings), run automatically in the background after intake on the hosted owner; Markdown Start/End grouping and Office block grouping (rule `office-block-v1`, over the native contains hierarchy) recorded as `part_of`; `enrich` (qualified, evidence-backed) | semantic model is optional and reported when absent; Office grouping recognizes OOXML (WordprocessingML, DrawingML, SpreadsheetML, PresentationML): ODF nodes stay ungrouped and touch 1 reports them as not grouped; no Phase 1 assessment run |
| Retrieval | NO | get, neighbors, search (every method incl. ranked), answer, resolve (signed receipts), working set, resonance activate/reinforce; recorded spans cut by code point; ranked reads local and remote originals and ranks native text positions (Office paragraphs/shared strings joined transiently, PDF pages, transcoded text), streaming the recorded observation one native row at a time | lexical/exact do not search Office/PDF body text (LESSONS:139: native text units serve ranked/resolve); Dropbox/reader access; no Phase 1 assessment run |
| Target KP maintainer | NO | `status` (audit by default), `verify`, `maintain` audit/apply (`maintain.rs`) | no Phase 1 assessment run |
| Interchange | NO | removed on 2026-12-24 with the amended SDF (see below); no `export_okf` or `import_okf` operation exists | the export → import → equal views → byte-identical re-export round trip has only been run in scratch (4 databases, 2026-12-09), not as stamped evidence; no Phase 1 assessment run |
| Operational interface / MCP | NO | rmcp 3.12.1; 31 workspace tools (23 plain; workspace adds scan, rescan, enrich_deterministic, reset_knowledge, reset_enrichment, reset_all, native_delete_database), every exposed tool implemented and dispatched (`dispatch` fixture); one table drives tools/list, tools/call and capabilities (§3.6); one native writer at a time; bounded drain | 6 canonical operations are not exposed and capabilities reports each as unsupported: admit, put_vector, upsert_relation, rebuild, reset_schema (privileged adapter/administrative calls, mcp-operations.md:17) and resonance_reset (not implemented) |

## Spec violations addressed (code + real runs)

- **§3.2:** `get` returns the recorded record only. `resolve` alone fetches and verifies the
  original: whole-source digest against the version, then span digest against the evidence. Verified
  over MCP stdio on a disposable copy: inputs `tests/fixtures/resolve-calls.json`, output `tests/evidence/resolve-wire.json` (receipt redacted).
- **§3.3:** search answers every non-ranked method from admitted knowledge. Results are candidate
  leads (`originals_read: false`), and the hybrid default excludes ranked.
- **§3.4:** neighbors and the 14 traversal algorithms use recorded `JEdge` relations only.
- **§3.5:** answer counts the selector over recorded values. It reports recorded admission state
  (receipts, pending rebuild) separately from original freshness (`not_checked`) and runs no audit.
- **§3.6:** `tools/list` schemas, `capabilities` and `tools/call` come from one implementation table.

## Upgrade without stopping clients (gateway independence)

The owner (`shared-service PORT`) never depends on its clients. On SIGTERM it refuses new requests
at once (HTTP 503) and drains in-flight work for at most 10 s. It then exits even if a client
still holds a connection. The stdio proxy (`shared-proxy PORT`, which is how MCP clients attach)
holds no session and reads the owner token per request. It starts before the owner, reports
"temporarily unavailable" while the owner is down, and serves again after restart without being
restarted itself. Proof: `tests/lifecycle.py`, with evidence in
`tests/evidence/lifecycle-gateway-independence.json`.

## Build and test

The runtime release version is declared only in `Cargo.toml` (`[package].version`). Cargo generates the lockfile and supplies `CARGO_PKG_VERSION` directly to the runtime; the CLI and MCP report that value. Release packaging derives versioned names from it. `implementation.json` contains only non-version implementation metadata. The framework and dependency releases are independent.

```bash
CARGO_TARGET_DIR=/path/to/target cargo build --release
```

The `lbug` engine's CMake step requires OpenSSL 3.x. If the default OpenSSL is 4.x, the build fails with "Ladybug requires OpenSSL 3.x". Point CMake at a 3.x install (macOS Homebrew):

```bash
OPENSSL_ROOT_DIR=$(brew --prefix openssl@3) CARGO_TARGET_DIR=/path/to/target cargo build --release
```

Keep `CARGO_TARGET_DIR` on a persistent path so rebuilds reuse compiled dependencies.

On a fresh install, create the first database with `jitk-ladybug create-database NAME`; it prints the path to put in `JITK_DB`, and refuses a name that already exists.

Semantic parity needs the pinned local model. It fails rather than skips when the model is absent:

```bash
JITK_LADYBUG_MODEL_PATH=... JITK_LADYBUG_MODEL_DIGEST=... cargo test --release
```

Wire-level calls through the real binary, on a copy of a database:

```bash
python tests/wire_calls.py CALLS.json DB_COPY OUT.json -- target/release/jitk-ladybug mcp
```

The persona suite (`../tests/test_mcp_personas.py` with `JITK_TEST_EXECUTABLE`) has not been re-run
against this build (2026-12-09); its last recorded run stopped at its first check, before `ranked` was ported.

`tests/evidence.sh COMMIT DB_SOURCE PYTHON_WITH_MCP SCRATCH` builds one commit in a clean worktree and
runs lifecycle plus every `tests/fixtures/*-calls.json` set (read, resolve, ranked, write, tools,
tools-a2a, unicode), failing on any outcome or `assert` mismatch. Fixtures may hold filesystem steps
(`move`, `delete`, `append`, `write`, `mkdir`, `link`) that run locally between real MCP calls.

## Surface changes

- 2026-12-24, shared-service settings: `JITK_READ_ONLY=1` opens every database read only, runs no background work and offers only read tools. `JITK_MCP_PUBLIC_HOST` accepts that Host name from a reverse proxy (read only required). `JITK_READ_MCP_TOKEN_BASE` adds a second accepted bearer token for a remote gateway.
- 2026-12-24, correction (supersedes the entry above): there is no read-only mode; `JITK_READ_ONLY` is removed and databases open for read and write. Access is by key: the database's own token has write access; the `JITK_READ_MCP_TOKEN_BASE` token has read access. `JITK_MCP_PUBLIC_HOST` accepts that Host name from a reverse proxy.
- 2026-12-26, correction (supersedes the access rule above): both keys have the same actions. A missing or wrong key is still refused, database deletion still needs the human approval prompt, and resets still need `confirm:true`.

Changes to `contract/surface.json` after it was captured from `mcp_seam.py`. The same record is in
that file's top-level `changes` list.

- **2026-12-26: `rescan_ladybug` is a complete Focus Scan.** It admits the selection, then awaits Touch 1,
  maintenance and verification for that selection only; `receipt.focus_scan` reports every stage and
  target. `sources` must be given (`["."]` selects the whole domain). No schema change.
- **2026-12-24: KP export and import removed** (amended SDF). `export_okf_ladybug` and `import_okf_ladybug`
  are gone. `export_sources_ladybug` returns a source-only JSONL inventory; restoring is an ordinary
  `scan_ladybug` of chosen sources. `get_ladybug` takes `options.okf` for the OKF representation.
  Accepted discoveries are not in the inventory and do not survive deleting the database (unmet: UKC-11).
  Entries below that describe export or import are history.

- **2026-12-23: `resonance_reset_ladybug` added** (workspace list only). The Python writer offered it
  and this runtime did not. It clears learned use (all, or given current ids) and replaces the receipt
  signing key. `status_ladybug` with `operation_id` now returns the recorded result of an acknowledged
  `request_id` for that project, instead of `unsupported`.
- **2026-12-08: `import_okf_ladybug` added.** The user asked for it ("make an import"; the MCP is a
  fully realized application, not an operations center).
  - Lists: `workspace_tools` only. The SDF classes import as C/A: an administrative call that writes
    to a store, never offered to unprivileged consumers. That is the same placement as `scan` and
    `create_database`. It is not in `plain_tools`.
  - SDF lines it implements:
    - `contracts/public-operations.md` import_okf (line 44): recreate the same identities, fields,
      positions, relations, vector descriptors and source-backed payloads, with no inference.
    - `contracts/mcp-operations.md` (line 39): class C/A, input `assets`, output receipt.
    - `conformance/requirements.md` UKC-03 (line 17): round trip; also UKC-04.
    - common-record §3.2: the OKF v0.3 frontmatter is a mapping with a nonempty `type`.
  - Code: `src/import.rs`.
  - Behaviour:
    - Everything is validated before anything is written.
    - Writes happen in one transaction, all or nothing.
    - An identical existing position is preserved, never rewritten. A different one is a
      `duplicate_conflict`.
    - The recorded touch state is kept. Nothing is enriched, and no original is read.
    - *Correction, 2026-12-23:* a local original that is still the described version is now read, and
      the bundle is checked against it. An absent or changed original is counted in `checks`, not refused.
    - At most 500 assets and 64 MiB per call. A larger input is refused whole, never truncated.

- **2026-12-09: five extension tools renamed to `native_*`.** The user asked for it ("They should be
  renamed"). They are native extensions, not SDF canonical operations, so they carry the `native_`
  prefix like the other extensions. Old to new: `guide_ladybug` to `native_guide_ladybug`,
  `list_sources_ladybug` to `native_list_sources_ladybug`, `list_databases_ladybug` to
  `native_list_databases_ladybug`, `create_database_ladybug` to `native_create_database_ladybug`,
  `register_database_ladybug` to `native_register_database_ladybug`. Each envelope's `operation`
  field carries the new name. The old names are gone; clients that call them get `unsupported_operation`.

- **2026-12-09: `neighbors_ladybug` gains optional `filters.cursor`.** Chaos finding R1: a cut page
  said `has_more:true` with `next_cursor:null`, so a person could not continue. Pass
  `pagination.next_cursor` back as `filters.cursor` with the same id, scope and filters (`filters.limit`
  may change). The cursor is stateless: an edge offset bound to the id, the other filters and the
  database; a cursor from another request is refused (`retrieval_cursor_scope_mismatch`). Coverage
  stays independent of page size (`mcp-operations.md:105`). Additive; existing calls are unchanged.

- **2026-12-09: `reset_knowledge_ladybug`, `reset_enrichment_ladybug`, `reset_all_ladybug` added.**
  Chaos finding M6: the three required destructive resets (`mcp-operations.md:29-31`, class R) were
  advertised unsupported. Code: `src/reset.rs`.
  - Lists: `workspace_tools` only (the operator's write grant, like `scan`); the router also refuses
    them with `unauthorized` outside workspace mode. `confirm:true` is required and never replaces
    that authorization (`:49`). They act only on the routed `scope.project`.
  - What each removes and keeps:
    - `reset_enrichment {confirm, ids?}`: touch-1 enrichment and derived access (assessment, vectors,
      profile binding, deterministic relations); touch-1 positions return to touch 0. Admitted
      knowledge, accepted discoveries (touch 2+) and learned use are unchanged.
    - `reset_knowledge {confirm, sources?}`: the selected sources' projection, rebuilt from the
      originals at touch 0 through the one admission path (`lifecycle.md:122`). Accepted
      discoveries are copied into `JRetainedFinding` first and reattached only to the identical
      canonical ID with the identical author hash; relations from other sources into the selection
      are captured and restored. What cannot be reattached stays retained and is reported (`partial`).
    - `reset_all {confirm}`: records, relations, observations and receipts of every local source.
      Originals, the source root and registration, retained accepted discoveries, learned use and the
      request registry are kept; `reset_knowledge` rebuilds.
  - A selected original that is missing refuses the whole reset before any change
    (`source_inaccessible`; spec §4/§6). Remote sources are never cleared (this runtime cannot
    re-admit them). Learned use is a separate domain (`resonance_reset`, not built).
  - Superseded positions (history of an earlier version of a changed source) are projection: a
    reset removes them; accepted discoveries on them stay retained and are reported unresolved.
  - Additive; existing tools are unchanged.
  - Staged and atomic (watchdogs #18, #19): `reset_knowledge` first parses and extracts every
    selected original in memory through the admission parser, with no writes; if any would fail it
    refuses (`invalid_input`, naming the sources) and nothing is cleared. Then capture, clear,
    re-admission (ingest mode, as scan admits local sources), observed links and reattachment run
    in ONE native transaction (`admit::rebuild`); any later failure rolls all of it back
    (`reset::tests::rebuild_rolls_back_in_full` proves it on the engine). Retain and relink are
    set-based (UNWIND batches, one relation read). `reset_all` checks writability first and clears
    in one transaction.

- **2026-12-09: `native_delete_database_ladybug` added.** Native extension (`mcp-operations.md:77`),
  `workspace_tools` only, `destructive_hint: true`. Code: `Workspace::delete_plan`/`delete_execute`
  (`src/workspace.rs`), `Server::delete_prepare`/`delete_finish` and `Mcp::delete_with_approval`
  (`src/mcp.rs`).
  - User decision 1 (verbatim): "Delete database can be built but it requires explicit human
    approval to execute. It should warn that there is no database backup to be made and ask if they
    want the sources exported. It should explain that per jitk it's the regular normal mode .. the
    database is replaceable."
  - User decision 2: approval = "Client approval prompt", i.e. MCP elicitation. The earlier
    confirmation-token draft was withdrawn and never committed: the agent never receives anything
    that lets it complete a delete.
  - Arguments: `name`, optional `request_id`. Refusals first, before any human is asked: invalid name
    or path traversal (`invalid_input`), unknown name (`invalid_input`, listing the available
    databases), the owner's own/default database (`invalid_scope`), a database in use
    (`database_busy`). A replayed `request_id` of a completed delete answers `no_op` without asking.
  - Then the server sends `elicitation/create` to the client (form mode; rmcp allows server→client
    requests only on protocols before 2026-07-28; proven at 2025-11-25, the version the test client negotiated). The
    message says: no backup is made and the delete cannot be undone; do you want the sources exported
    first (with the exact `export_okf_ladybug` call); per JITK this is the normal mode, the database
    is replaceable and can be rebuilt from its sources; original source files are kept. Schema:
    required `choice` (`delete` | `export first` | `cancel`); `confirm_name` is optional in the schema but
    the server requires it, matching exactly, for a delete.
  - Only `accept` + `delete` + `confirm_name` equal to the name deletes, and only if the file is still
    the one approved: same device and inode, and the same digest of the database's own random signing
    key (the key itself is never kept or returned), so a database replaced or re-created while the
    prompt was open is refused even where a filesystem reuses a freed inode number. A database another
    process takes while the prompt is open answers `database_busy`. It removes `<name>.lbdb` and its wal/lock/token files; originals and `sources/` are never
    deleted. `export first` answers `blocked`/`export_requested` with the export calls; decline,
    cancel, a mismatch answer `blocked`/`approval_declined`; no answer within 300 s or a prompt that
    cannot be shown answer `blocked`/`approval_unavailable`. Nothing is deleted in any of these, and a
    blocked result is never recorded under its `request_id`.
  - Fails closed: a client that did not declare elicitation, and every call through the stateless
    HTTP owner (and so the shared proxy), get `approval_unavailable`. There is no bypass.
  - Changed existing tool: `native_create_database` without `root` may now create the same name again
    over a retained `sources/` folder (it answered `duplicate_conflict` before); the receipt says
    `reused_retained_sources`.
  - Trust boundary: the server cannot tell whether a human or a program answered the prompt. The
    guarantee is that nothing in a tool argument or tool result can complete a delete; approval
    arrives only through the client's elicitation handler.
  - Proof: `tests/fixtures/delete-calls.json` (stdio, scripted human), `delete-nocap-calls.json`,
    `delete-http-calls.json`, stamped by `tests/evidence.sh`.
  - **Update (later the same day): MCP 2026-07-28.** rmcp 3.13.0 serves 2026-07-28, which has no
    `initialize`; each request carries its version and client capabilities in `_meta`. On that
    revision rmcp refuses server-to-client requests, so `elicitation/create` cannot be sent. The
    revision's own client-approval mechanism is the multi round-trip (SEP-2322, `Mcp::delete_with_mrtr`):
    - The first call returns `input_required`. It carries the same approval form as an elicitation
      request, plus a sealed `requestState`.
    - The client's retry carries its answer (`inputResponses`) and the echoed state.
    - The server keeps the round-1 plan server-side (device, inode and signing-key digest; never sent
      to the client) under a nonce it issued. The retry executes against **that** plan. A file
      replaced, deleted or re-created between the prompt and the answer is refused with nothing
      removed, and stays listed.
    - Earlier revisions keep `elicitation/create` unchanged. The HTTP owner still never asks.
    - Proof: `tests/mrtr_delete.py` (`delete-mrtr-wire.json`): prompt, decline, single-use replay,
      no state, tampered state, state for another database, wrong typed name, no form capability,
      file replaced between prompt and answer, accept, and the gateway (HTTP) refusal.
  - **Trust boundary under MRTR, stated plainly.** Under MRTR the approval arrives in the client's
    retry. A conforming client gets it from its human prompt. The server cannot tell a human from a
    program that builds the retry itself. This is the same boundary as elicitation, where the server
    cannot tell who answered the prompt either. A raw JSON-RPC client can build the retry itself, so
    the human gate holds only for clients that run their own elicitation handler. What the server
    does enforce:
    - The `requestState` is sealed with a per-process key held only in memory (rmcp
      `RequestStateCodec`).
    - It is bound to the owner, the database name and the exact arguments.
    - It can be used once, and it expires after 300 s.
    - On its own it grants nothing. Tool arguments never carry approval.

## Integration notes (2026-12-09)

- `native_create_database` now creates the database's own receipt-signing key
  (`JConfig mcp_receipt_key`, 32 bytes from the OS random source, stored as existing databases store
  it). Before this, resolve in a newly created database issued no receipt, so resonance reinforce
  could never succeed there. Evidence: `write-calls.json` call 16 and `tools-calls.json` calls 20, 21, 47.
- Recorded spans over `JNative.sourceText` are cut by Unicode code point in Rust
  (`text::cp_slice`). Ladybug's `substring` counts grapheme clusters, so a span after a combining mark,
  ZWJ emoji or flag was cut wrong. This affected get, lexical/exact search, lexical count, similarity
  candidates and the touch-1 writer. Evidence: `unicode-calls.json` (the value equals the original bytes 130..364; the
  pre-fix build returned a shifted span and found 3 of 4 holders).
- Touch-1 integrity: Cypher checks `logicalHash = sha256([authorHash, machineHash])`, and Rust checks
  `machineHash` against the findings actually recorded. Test: `enrich::tests::tampered_machine_hash_refused`.
  Checked against copies of every installed database (2026-12-09): all touch 0/1 records match.
  One Python-written touch-2 record in `jitk-release-assurance` does not: its recorded findings hash
  differently from its stored `machineHash` (Python's own decode gives the same result as Rust's),
  so it is reported `corrupt_record`. The earlier check refused it too; the live database was not changed.

## Operations notes (chaos red-team, 2026-12-09)

- **Every call is validated against its advertised `inputSchema`** (the schema `tools/list` returns;
  MCP-02, MCP-05). Unknown keys, wrong types and out-of-range limits are refused as `invalid_input`
  naming the key and the range; a malformed canonical ID is `invalid_identity`; an unadvertised search
  method is `unsupported_method` listing the methods; a missing or unknown scope is `invalid_scope`
  listing the selectable projects. An error envelope names a database only when one was resolved.
- **`request_id` is a stable retry key on every mutation that takes one** (`mcp-operations.md:13`).
  The same id with the same operation and arguments returns the recorded result as `no_op` with
  `data.replay`; with any other operation or argument it is `operation_conflict` and nothing runs. The
  record is `JConfig mcp_request:<id>` in the owner's anchor database for every mutation, whichever
  database it targets, and its digest includes the target database: the same id against a second
  project is `operation_conflict` and nothing is written there (watchdog #17; earlier the record
  lived in each target database, so a second project executed again).
- **The HTTP owner requires `X-JITK-Database-Binding`.** A token without the binding is refused (409)
  like a wrong binding; `tests/lifecycle.py` checks all three cases.
- **`maintain` with `apply:true` is authorized by the operator's grant, not a per-call flag.** The
  owner started with `JITK_MCP_WORKSPACE=1` is the "explicitly authorized scope/policy"
  (`lifecycle.md:120`); `mcp-operations.md:28` gives maintain no `confirm` field, and `:49` asks for
  `confirm:true` on destructive calls (reset). Without the grant, apply is refused `unauthorized`.
- **Workspace token = workspace authority.** In workspace mode a caller holding the owner's token can
  read any managed database it names explicitly in `scope.project` (never implicitly); this is the
  SDF routing rule (`mcp-operations.md:11`).
- **Cross-database routing.** A named database held by another running owner is reached through
  that owner: its port is announced in `<db>.mcp-endpoint` (owner-only, removed on exit), the call
  is forwarded with that database's token and binding, and the answer is used only if its
  `database_binding` matches (`tests/cross_owner.py`). A database with no running owner is opened
  directly by the caller.
- **`native_create_database` accepts any existing absolute directory as `root`** under
  `confirm:true`, outside the managed-databases area. The root is the operator's grant; there is no
  guard against system folders (`/`, `$HOME`) — a scan of such a root reads everything below it.
- **Deleting a database needs a direct stdio client that can show a human approval prompt**
  (`native_delete_database_ladybug`, see Surface changes). Through the HTTP owner or a client without
  elicitation it is refused (`approval_unavailable`); there, remove a managed database by hand (stop
  the owner, delete `databases/<name>/<name>.lbdb*`, keep `sources/`). `reset_*` clears knowledge
  inside a database. (Until 2026-12-09 this note said delete was not an operation yet.)
- **Rescan reports vanished originals.** A previously admitted local source that is gone is listed in
  `missing_sources` and `unresolved_findings` (outcome `partial`); its records are retained, not
  erased (spec §4).
- **Accepted relations whose endpoint a re-admission retired are kept as history and reported,
  never reattached.** When a changed original no longer has the unit an accepted relation (origin
  `accepted-discovery`) points at, scan and rescan list it once in `unresolved_findings`
  (`status: endpoint_inactive`, `source_key` = the finding's own source, the changed source named in
  `reason`; the run's outcome is `partial`, the same rule for scan, remote scan and rescan); the relation and the finding record stay, and only native-parser and
  deterministic-enrichment edges are retired. Reattaching it to a new position automatically would
  manufacture an edge (`core/lifecycle.md:65`: "Do not manufacture an edge or rewrite an accepted
  relationship"); re-submit it through `enrich_ladybug` after checking it still holds. (Policy as of
  2026-12-09; a change goes to the user.)

## Update 2026-12-09 (later): export paging, stored vector values, skill resources

- **`export_okf_ladybug` pages (defect 5).** The contract takes `ids` as an array without a bound
  (`mcp-operations.md:38`), so 50 is now a page size, not a refusal. A page holds at most 50 assets.
  `data.pagination` reports `offset`, `returned`, `total_ids`, `has_more` and `next_cursor`. Pass
  `next_cursor` as `options.cursor` with the same ids. A page with more to come is `partial`. A cursor
  is bound to a digest of the exact id list; any other list is `invalid_input`. Proof:
  `tests/fixtures/paging-calls.json` (79 ids, 50 + 29).
- **`get_ladybug` `options.include_vectors` (Req-11/40 vector clause).** Returns `data.vectors`, the
  stored values of each profile, read-only, exactly as `export_okf` records them (`export::vectors`).
  Without the option the answer is unchanged. Proof: `paging-calls.json`, and the conformance runner
  (`conformance/targets/ladybug-rust.json` `vector_values`) checks that dimensions match the values and
  that the values are identical after export/import.
- **`jitk://skills` resources (defect 3).** The instructions named these resources, but none were
  served. The embedded skill files are now served through MCP resources (`resources/list`,
  `resources/read`). Proof: `tests/fixtures/resources-calls.json`.
- **Malformed JSON line on stdio (defect 2): unchanged.** rmcp's stdio transport skips a line it cannot
  parse, by design (rust-sdk issue #938, test `receive_ignores_parse_error`), and offers no hook. The
  HTTP transport does answer -32700. Answering -32700 on stdio would mean replacing rmcp's transport.
  That was not done.
- **Rulings recorded (coordinator, 2026-12-09).**
  - Malformed JSON on stdio is an accepted known gap. It is rmcp's stdio behaviour (rust-sdk #938),
    and the transport is not replaced. Over HTTP, rmcp answers -32700.
  - PDF extraction stays on the installed PDFium 8125 (`pdfium_8125` in the extractor). Moving to
    8179 needs a library download, and that is the user's decision.

## Semble beside JITK

Semble is its own MCP server. This runtime does not start it, contain it or call it; the MCP client runs both. How to map its hits to knowledge positions, and its limits, are in the [jitk-ladybug skill](../skills/jitk-ladybug/SKILL.md) under "Semble".

It needs [uv](https://docs.astral.sh/uv/). Run this once with network access, in a small folder that holds some code (it indexes the current folder). It installs the pinned version and downloads Semble's two models (about 19 MB) from huggingface.co:

```bash
HF_HUB_DISABLE_XET=1 uvx --from "semble[mcp]==0.9.2" semble search "test" .
```

Then add the server to the client. For Codex, in `~/.codex/config.toml`:

```toml
[mcp_servers.semble]
# uvx runs the package in its own environment, so nothing is added to JITK or to the system Python.
command = "uvx"
args = [
  # Pinned: the mapping was checked with this version. Check it again before raising the number.
  "--from", "semble[mcp]==0.9.2", "semble",
  # Index documentation and configuration as well. Without this, Semble searches code only.
  "--content", "all",
]

[mcp_servers.semble.env]
# Use the models already downloaded and never contact Hugging Face, so the models cannot change
# without notice. If they are missing, Semble reports an error. Remove this line only to download again.
HF_HUB_OFFLINE = "1"
# Download over plain HTTPS from huggingface.co and its CDN instead of the Xet transfer hosts, which
# some networks block (the download then hangs). It has no effect while HF_HUB_OFFLINE is set.
HF_HUB_DISABLE_XET = "1"
```

The same settings for Claude Code:

```bash
claude mcp add --scope user --transport stdio semble -e HF_HUB_OFFLINE=1 -e HF_HUB_DISABLE_XET=1 -- uvx --from "semble[mcp]==0.9.2" semble --content all
```

Semble keeps its index, which includes text from the files it searched, in the user's cache folder. `SEMBLE_CACHE_LOCATION` (an absolute path) moves it.

Checked on 2026-12-26 on Linux with this version and the real models: eight hits from two questions over seven admitted files all mapped to positions, and those resolved. The models were `minishlab/blink-code-16M-int8` at `fab6ed20` and `minishlab/shimmer` at `5340bba8`. Not checked: the two client registrations above, macOS, URL sources and an OmniGraph database.

- 2026-12-28, Release 3 "Any Storage": Read and Write name a storage from one list, `$JITK_STORAGES` or `$JITK_HOME/storages.json` ([example](../../../languages/rust/storages/storages.example.json), [Universal Read](UNIVERSAL-READ.md)). `JITK_STORAGE` other than `ladybug` sends this server's scans to that entry, which must take records (`write.records`). The embedded Ladybug engine stays in this program: it is the Ladybug provider itself.

## RC2.1 — optional exact evidence deduplication (2026-12-29)

- Keep the original question, discovery algorithm, returned KP identities, order, provenance,
  scores and method contributions unchanged. Search normally by default.
- Set `search_ladybug` `options.deduplicate: true` when the human's question must remain
  unchanged and repeated information is overfilling context. Improve queries from discovered
  knowledge, never by assuming the answer. Reuse previously retrieved KPs.
- Read `evidence.text_reference.kp_id` and `byte_span` as “same evidence as this KP”,
  using the zero-based, end-exclusive UTF-8 byte range within that referenced KP's
  `evidence.text` in this response. All other fields remain verbatim. Keep distinct
  passages and evidence that is cheaper to return verbatim.
- Use the existing locked Aho–Corasick library at the final search response boundary;
  no new retrieval stage, database change, model, ranking filter or storage format.
- See [the recorded experiment and verification procedure](experiments/rc21-response-deduplication.md).
