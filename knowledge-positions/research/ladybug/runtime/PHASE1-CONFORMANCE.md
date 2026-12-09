# Ladybug Rust runtime: Phase 1 conformance matrix

**Outcome: Phase 1 is NOT established.** This matrix counts a requirement as verified only when stamped
evidence at **f694b47** proves it; the evidence was stamped by `tests/evidence.sh` and committed in
ce6adae. Reading code alone is not proof; such rows say **code-only**. If a row cannot point to
evidence, it is not MET. The SDF has not changed since 71a0386.

- Spec: `knowledge-positions/research/ladybug/JITK-Ladybug-SDF-Conformance-Review.md` (cited as
  **Review**). Also `knowledge-positions/conformance/requirements.md` (**Req**),
  `conformance/mcp-operational-checklist.md` (**MCP-CL**), and the checklists Req and
  `conformance/README.md:18-33` (the mandatory register) point to.
- Evidence: `runtime/tests/evidence/*.json` at f694b47. `F#N` means call index N in file F (for
  example `write#34` is call 34 of `write-wire.json`). Cargo tests come from `cargo-test.json`
  (30 passed, 7 ignored; an ignored test proves nothing). Lifecycle steps come from
  `lifecycle-gateway-independence.json`.
- Status meanings:
  - MET: stamped evidence covers the requirement.
  - PARTIAL: stamped evidence covers part of it; the gap is named.
  - NOT MET: no stamped evidence, or the requirement was not executed.
  - N/A: not applicable, with the reason given.

## A. Conformance review (Review)

| ID | Requirement (brief) | Status | Evidence | Gap |
|---|---|---|---|---|
| R-1.14 | Rust runtime with no Python runtime dependency or subprocess; reuse the shared extractor (Review:14) | PARTIAL | `capabilities` identity `runtime_dependencies.python:false` is served (write#0). Every wire file was driven against the Rust binary only | "No Python subprocess" and extractor reuse are code-only |
| R-1.15 | One logical record and canonical identity; no parallel store (Review:15) | PARTIAL | `reset_knowledge` reattaches to the identical ID with identical hashes (tools#56,#70); `import` with preserved==3 (parsers#26) | No stamped single-source audit (see SSC row) |
| R-3.1 | Preserve available knowledge at admission, references included (Review:46) | PARTIAL | `get` serves the name and lexical recorded at admission (write#34); the opaque source keeps its byte span and digest with lexical honestly null (parsers#22) | No stamped assert that a **reference-mode** position keeps its name and lexical, which is the case Review:44 names |
| R-3.2 | Get is independent of the original; Resolve verifies; typed failures (Review:54) | MET | Changed original: get served (write#50), resolve `source_changed` (write#51). Moved original: get served (write#54), resolve `source_inaccessible` (write#55). Missing original: resolve `source_inaccessible` (write#59) | — |
| R-3.3 | Ordinary search must not acquire originals; ranked is explicit with bounded coverage (Review:62) | PARTIAL | ranked is selected explicitly with `coverage.sources_searched` (parsers#2, #18); candidate verification refused with ranked (ranked#3); hybrid with candidate (read#14) | No stamped proof that exact/structural/lexical search reads no original; that part is code-only |
| R-3.4 | Neighbors read recorded relations directly (Review:70) | PARTIAL | neighbors with filters, a cursor and complete coverage (read#9, #26); relations restored after reset (tools#58); office part_of (parsers#11, #12) | No stamped neighbors call while the original is missing, to prove no original read |
| R-3.5 | Counts and lists answer from recorded values; no audit of unrelated sources (Review:78) | PARTIAL | exact count equals the listed population (write#43, #44); zero (write#42); truncated list is not the population (write#45); incomplete coverage claims no count (read#24) | "No hashing or audit of unrelated originals" is code-only |
| R-3.6 | Capabilities, callable schemas and guidance agree (Review:86) | MET | every tool advertised in workspace mode reaches its own dispatch (dispatch#0-30, asserts `!~ unsupported_operation`); answer kinds advertised equal those supported (read#36); 27 canonical operations accounted for (write#0); unknown argument refused by name (read#31) | — |
| R-4.1 | Moved passage: candidate by recorded position, verify before calling it current (Review:94) | PARTIAL | moved original: get served, resolve refused, verify `partial` with a limitation naming the source (write#53-56) | Locating a candidate at the new location by recorded position is not exercised |
| R-4.2 | Missing source: keep facts, qualify availability, find an alternative (Review:95) | PARTIAL | rescan reports `missing_sources` with records kept (tools#49); still retrievable (tools#50); resolve typed (write#59) | Grounded-alternative lookup not exercised |
| R-4.3 | No alternative: keep the historical/unresolved record (Review:96) | MET | discovery on a superseded version stays retained and is reported unresolved (tools#69); changed-source findings reported unresolved (tools#36) | — |
| R-4.4 | Rebuild keeps registrations, accepted discoveries and resonance; missing originals do not permit erasure (Review:98) | MET | reset refused while an original is missing (tools#55, #65); the discovery survives with identical hashes (tools#56-58, #63, #67-70); other database unchanged (tools#71); unparseable source means nothing cleared (tools#73-76); `reset::tests::rebuild_rolls_back_in_full` | — |
| R-5.1 | Touch-1 preparation: no redundant blocking; touch 0 retrievable at once (Review:102) | PARTIAL | lifecycle `automatic_touch1_after_hosted_scan` (worker completed, 36 affected); `bounded_deep_json_owner_responsive` (other clients served during the scan, max 0.079 s) | Listed as a concern, not a requirement; redundant reconstruction not measured |
| R-5.2 | Status and maintenance responsive; availability, progress and integrity kept distinct (Review:103) | MET | lifecycle `status_before`, `call_after_restart`, `bounded_deep_json_owner_responsive`; fresh status after a change (write#60-63) | — |
| R-6.1 | rc5: staged rebuild keeps discoveries; missing sources cannot publish a destructive partial (Review:109) | MET | tools#55, #65, #73-76; `reset::tests::rebuild_rolls_back_in_full` | — |
| R-6.2 | rc5: grouped audit and stable observations; correct failure tags (Review:110) | PARTIAL | maintain healthy (write#18, #19); GA1 audit `edge_endpoint_inactive == 0` (tools#80, #86) | `maintain::tests::*` ignored; no stamped false-corruption regression case |
| R-6.3 | rc5: path-word crowding, compatible profiles, consistent fusion (Review:111) | NOT MET | — | No stamped case for path-word crowding or migration-compatible profiles |
| R-6.4 | rc5: bounded remote acquisition, exact pagination, routing and identity safeguards (Review:112) | MET | remote reference/ingest/no-op/mode conflict (parsers#13-16); pages 50/20/57/200 and 0/201 refused (read#18-23); cursors (ranked#4-6, read#26-28); `binding_gate` 409/409/200 | — |
| R-6.5 | rc5: root binding, scoped scans, collision and escape checks (Review:113) | MET | write#5, #35-37, #72, #73; `resolve::tests::local_paths_stay_inside_root` | — |
| R-2 | Phase 1 YES for all 8 components (Review:21-34) | NOT MET | — | Follows from the NOT MET and PARTIAL rows below |

## B. UKC core tests (Req:13-38)

| ID | Requirement (brief) | Status | Evidence | Gap |
|---|---|---|---|---|
| UKC-01 | Every entry path resolves one exact canonical ID with the same values (Req:15) | NOT MET | — | No stamped assert that name, structural, graph and vector entry points return the same ID and values |
| UKC-02 | Parsed parent/child/sibling order traversable as observed edges at once (Req:16) | PARTIAL | office part_of edges (parsers#11, #12, touch 1); `enrich::tests::markdown_groups_match_enclosing_start` | No stamped touch-0 assert on contains/sibling order and direction |
| UKC-03 | Literal preservation through OKF export→import (Req:17) | PARTIAL | export then import: no_op with observations preserved (parsers#25-26); cleared observation written once, repeat no_op (parsers#30-31); exact Unicode bytes kept (unicode#3) | No byte-for-byte round-trip compare of fields; `export::tests::export_on_copy` ignored; pinned OKF version not checked |
| UKC-04 | Missing values stay explicitly unknown (Req:18) | PARTIAL | opaque lexical null (parsers#22); count null when coverage is incomplete (read#24) | Missing vector, title and unknown relation not asserted |
| UKC-05 | Admit with no LLM, encoder or network; access before vectors (Req:19) | PARTIAL | scans complete in the harness; ranked works on admitted data before touch 1 (parsers#2 before #9); lifecycle bounded scan | No stamped assert that no encoder or network ran during admission |
| UKC-06 | Known edge queryable at once with direction, type and provenance (Req:20) | PARTIAL | neighbors completed (write#15, read#8) | Direction, type and provenance of an input link not asserted at touch 0 |
| UKC-07 | Enrichment delta: evidence-backed only, idempotent (Req:21) | MET | deterministic rerun is a no_op (write#9-10, parsers#9-10); qualified enrich, then repeat no_op (tools#23-24); unqualified refused (tools#26-28); version conflict (tools#29); frozen at touch 3 (tools#32-33) | — |
| UKC-08 | Vector profile: reject mismatches; reproduce own encoder deterministically (Req:22) | PARTIAL | `similarity::tests::semantic_query_matches_python_float32` and `similarity_matches_python_exactly` | No stamped mismatched-profile rejection |
| UKC-09 | Imperfect lead investigated end to end (Req:23) | NOT MET | — | Not executed |
| UKC-10 | Changed source refuses stale exact reads and keeps prior evidence (Req:24) | MET | write#49-52 (get served, resolve `source_changed`, verify invalid); tools#36 | — |
| UKC-11 | Recreate projections from sources and accepted discoveries (Req:25) | PARTIAL | reset_all to 0 records, then reset_knowledge reattaches with identical hashes (tools#67-70); parsers#28-31 | Vector projection reconstruction not asserted |
| UKC-12 | Cross-language agreement (Req:26) | N/A | — | Single-language certification (Req:38); Python is not a conformance reference (user decision) |
| UKC-13 | A known locator does not grant access (Req:27) | PARTIAL | project isolation both ways (write#21, #22); unknown scope (write#24, read#7); receipt for another KP refused (tools#47); bearer and binding gate (lifecycle `binding_gate`) | Private-locator resolution without authorization not exercised |
| UKC-14 | Source agnostic: code, HTML, Markdown, prose, conversation (Req:28) | PARTIAL | code/Markdown/JSON (write, tools); docx/pptx/xlsx/PDF/UTF-16/opaque (parsers#1-8, #21-24) | HTML and conversation sources not in a stamped fixture |
| UKC-15 | Re-run the original OpenKC/GPS proofs (Req:34) | NOT MET | — | Not executed |
| UKC-16 | Woburn on-touch enrichment fixture (Req:29) | NOT MET | — | Not executed |
| UKC-17 | Seven-source reference characterization (Req:30) | PARTIAL | opaque binary keeps one identity (parsers#21-23); Office/PDF positions (parsers#3-8) | The seven declared reference sources were not run as one fixture |
| UKC-18 | Cold context recovery, asked twice cold (Req:31) | PARTIAL | clear and reconstruct with discoveries reattached (tools#67-70) | No two independent cold question runs |
| UKC-19 | Native parser fidelity: real tokens, parser version, coordinate system (Req:32) | PARTIAL | observation names the parser (parsers#23); Office span unit `office_xml_part_utf8_byte` (parsers#7); code-point spans (unicode#3); `admit::tests::admit_local_fixtures` | CommonMark/HTMLParser/CSV declared cases not stamped |
| UKC-20 | Field crosswalk and twelve graph algorithms (Req:33) | PARTIAL | `graph::tests::networkx_parity` | Crosswalk comparison not stamped; the algorithm test is a parity test, not a source-backed topology run |

## C. Lifecycle, evolution and identity checks (Req)

| ID | Requirement (brief) | Status | Evidence | Gap |
|---|---|---|---|---|
| Req-11/40 | A language-neutral runner with shared fixtures under `conformance/` (Req:11, :40) | NOT MET | the runner is `tests/wire_calls.py` with runtime-local fixtures | Nothing under shared `conformance/`; no expected-ID or hash-input fixtures |
| Req-60/62 | Malformed and oversized input bounded; touch 3 freeze; reads use no budget; separate supplied-edge and Start/End fixtures (Req:60-62) | PARTIAL | deep JSON bounded (lifecycle); invalid UTF-8 refused (tools#73-77); freeze (tools#33); reads leave touches unchanged (write#33, read#25, tools-a2a#0-16) | Separate supplied-edge and ungrouped Start/End fixtures not stamped |
| Req-66/73 | Evolution: repeat with no duplicates; touch-1 idempotent; touch 2/3; affected-only on change; real native failure (Req:68-73) | PARTIAL | scan no_op (write#8); tools#23-33, #36; rollback (`reset::tests::rebuild_rolls_back_in_full`) | Concurrency with background work and machine-only no self-wake not asserted |
| Req-75/84 | Deterministic and maintenance: A/B navigable enrichment, graph health, status before/after (Req:77-84) | PARTIAL | status before and after a change (write#60-63); audit and authorized apply (write#18-19, ranked#7); GA1 health (tools#86) | Two-source A/B case not run; `maintain::tests` ignored |
| Req-86 | Resonance numerical fixture when advertised (Req:86) | PARTIAL | reinforce counts once; conflict and invalid refused; activate (tools-a2a#6-16, tools#19-22) | Numerical fixture from `docs/resonance.md` not run |
| SDF-ID-01 | Framework identity checked against the runtime (Req:90) | PARTIAL | `capabilities` identity and 27 operations (write#0) | Mismatched or unknown version handling not exercised |
| SDF-MCP-01 | Whole public MCP contract (Req:94) | PARTIAL | dispatch#0-30; typed failures throughout; isolation (write#21-22); reset confirmation (tools#54, dispatch#27-29); idempotent retries (write#1-2, #68-71, #75-77; delete#20; tools#59-60) | Canonical `reset_schema`, `rebuild`, `admit`, `put_vector`, `upsert_relation` and `resonance_reset` are declared unsupported (write#0) but not called |
| SDF-1.3 | Deterministic answers (Req:98) | PARTIAL | write#42-47; read#24, #32-35 | Exact count over more than the search limit not asserted; answers during background enrichment not asserted |
| SDF-NATIVE-01 | Native capability inventory and restriction justification (Req:102-108) | NOT MET | — | No executed inventory or restriction record |
| Req-129 | Common-record and OKF compliance on every write (Req:129) | PARTIAL | import validation refuses bad endpoints (parsers#29) | Export is not checked against the pinned OKF version |
| SDF-ARCH-01 | Single-source checklist (`single-source-checklist.md:3-9`) | NOT MET | — | Not executed (size, duplication and allocation tests) |
| SCAN-OR | Scanner/emitter OR-01..08 (`scanner-emitter-checklist.md:79-86`) | NOT MET | — | Not executed as a checklist |
| SDF-INSTALL-01 | Install/update INSTALL-01..07 (`install-update-checklist.md:6-19`) | NOT MET | — | Not executed. The review deliverable (Review:119) excludes live install, so it is blocked by scope |
| IND-REV | Independent review (`sdf-independent-review.md`) | NOT MET | — | No independent review recorded |

## D. Operational MCP checklist (MCP-CL)

| ID | Requirement (brief) | Status | Evidence | Gap |
|---|---|---|---|---|
| MCP-01 | Pin the protocol revision; review every spec section (MCP-CL:6) | NOT MET | the delete fixture records negotiated 2025-11-25 (delete-wire `client`) | No per-section record; the checklist pins 2026-07-28 |
| MCP-02 | Official SDK; live discovery; typed schemas and annotations (MCP-CL:7) | PARTIAL | live tools/list and dispatch over rmcp stdio (dispatch); schemas refuse unknown arguments (read#31, write#65) | Annotations not asserted |
| MCP-03 | Resources, prompts and completions evaluated; client features negotiated (MCP-CL:8) | PARTIAL | elicitation is negotiated and fails closed (delete-nocap#2, delete-http#2) | Resources and prompts not exercised. Delete depends on elicitation by user decision; this checklist warns against such dependencies |
| MCP-04 | Stateless execution (MCP-CL:9) | MET | lifecycle `call_while_owner_down`, `call_after_restart`; stateless cursors (read#26-27, ranked#4-6) | — |
| MCP-05 | Authorization, read-only vs mutation, isolation, limits, retries (MCP-CL:10) | MET | `binding_gate`; unauthorized apply (ranked#7); workspace-only tools (tools-a2a#17); limits (read#22-23, #28, #30); isolation (write#21-22) | — |
| MCP-06 | Inventory algorithms and expose them (MCP-CL:13) | PARTIAL | `native_working_set` (read#16); `graph::tests::networkx_parity` | No stamped inventory against the algorithm crosswalk |
| MCP-07 | Compound multi-method, multi-hop retrieval (MCP-CL:14) | PARTIAL | hybrid (ranked#2, read#14) | Up to three hops in one request not shown |
| MCP-08 | Literal lexical only as an explicit last resort; ranked distinct (MCP-CL:15) | PARTIAL | unsupported method names the real methods (read#29) | No automatic fallback is code-only |
| MCP-09 | Algorithmic answers: traversal, shortest path, ranking (MCP-CL:16) | PARTIAL | `graph::tests::networkx_parity` | No stamped wire call for shortest path or reachability |
| MCP-10 | End-to-end imperfect-lead investigation (MCP-CL:17) | NOT MET | — | Not executed |
| MCP-11 | Skill and guidance updated with real examples (MCP-CL:18) | PARTIAL | `native_skill` served (tools#7-8, tools-a2a#4); guide choices (tools#3-6) | Skill content accuracy not verified |
| MCP-12 | Independent execution with exact revisions (MCP-CL:19) | PARTIAL | `evidence.sh` stamps commit and binary sha (provenance) | Not independently executed |
| MCP-guide | Ambiguous intents return structured choices; no implicit consent (MCP-CL:25-35) | MET | reset/replace give choices with performed:false (tools#5, tools-a2a#3); fuzzy target (tools#4); ambiguous delete refused (tools#6); delete needs the client's approval prompt (delete#9-21) | — |
| MCP-13 | Paging over more than 200 matches; bounds; stable continuation; latency (MCP-CL:42) | PARTIAL | 276 matches: 50/20/57/200, and 0/201 refused (read#18-23); cursor scope and expiry (ranked#5-6) | No full-walk no-duplicate assert; latency and bytes not recorded; installed client not used |
| MCP-14 | Adaptive multi-method investigation (MCP-CL:43) | NOT MET | — | Not executed |

## Totals

| Status | Rows |
|---|---|
| MET | 13 |
| PARTIAL | 40 |
| NOT MET | 15 |
| N/A | 1 |
| **Total** | **69** |

The rows that are not MET (PARTIAL and NOT MET) are listed in the tables above with their gaps. The
NOT MET rows are R-6.3, R-2, UKC-01, UKC-09, UKC-15, UKC-16, Req-11/40, SDF-NATIVE-01, SDF-ARCH-01,
SCAN-OR, SDF-INSTALL-01, IND-REV, MCP-01, MCP-10 and MCP-14.
