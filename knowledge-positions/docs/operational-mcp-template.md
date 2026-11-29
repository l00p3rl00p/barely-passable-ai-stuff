---
type: MarkdownDocument
title: "JITK operational MCP template — target kits"
---
# JITK operational MCP template — target kits

[Back to SDF](../SDF/README.md) · [Implementation cookbook](implementer-guide.md) · [Lifecycle](../core/lifecycle.md)

The [public MCP contract](../contracts/mcp-operations.md) is normative for every SDF MCP; this document is reusable SDF **implementation guidance**, not an additional UKC/1 requirement, storage schema, research-paper amendment or fifth ingestion stage. A JITK kit may expose operations via MCP, CLI or a native library. The operational MCP is an interface to outcomes, not an inventory of parser functions or implementation languages. Each destination owns its backend.

## Reference pattern: Codebase Memory MCP

Primary source: [DeusData/codebase-memory-mcp](https://github.com/DeusData/codebase-memory-mcp), [README tool catalog and CLI](https://github.com/DeusData/codebase-memory-mcp/blob/main/README.md#mcp-tools), inspected 2026-11-29. The upstream implementation is not a required dependency; this is a reusable design derived from its documented interface, not a copy of its source.

| Reference capability | Reusable JITK pattern |
|---|---|
| `index_repository` | One operation owns the complete ingestion/indexing outcome and reports actual completion; incremental updates reuse existing valid state. |
| `list_projects` | Discover actual configured scopes instead of guessing names or destinations. |
| `index_status` | Read indexing state and freshness, distinguish never run, running, complete and failed; report actual data/coverage rather than tool availability. |
| `delete_project` | Explicit destructive operation with well-defined scope and effects. JITK separates reset kinds because knowledge and enrichment have independent lifecycles. |
| One-shot CLI for MCP tools | Same operation handler and validation for MCP and CLI; no dependence on an LLM remembering a skill or assembling shell commands. |
| Optional asynchronous indexing and status polling | Long work may return an operation ID; report progress and final receipt independently. Synchronous is sufficient when measured to fit the client timeout. |
| Shared process admission/coordination | Avoid competing mutation jobs; prefer the target's concurrency controls and a simple local coordinator only where needed. |

Do not copy its native graph schema, C runtime, daemon, watcher or code-intelligence retrieval implementations solely to match the reference. Reuse the destination's own engines and native retrieval wherever sufficient.

## Naming and routing convention

Use lowercase ASCII stable destination slugs, hyphenated server names and underscore-delimited MCP tool names:

- Server: `just-in-time-knowledge-<destination>`.
- Every SDF MCP MUST declare the [framework implementation identity](../contracts/public-operations.md#framework-implementation-identity) in configuration/package documentation and expose it via read-only `capabilities_<destination>` and `status_<destination>`. Use the actual implementation revision as the server version; report SDF version and specification revision separately. Stable names identify behavior, not a license to claim conformance.
- Every common operation follows this catalog or the public operation contract; target extensions are explicitly distinguished and cannot change shared meanings. Multiple deployments of the same destination must retain canonical operation names and identify the actual selected scope; disambiguate registrations at the host level.
- Tool: `<operation>_<destination>` (normalize a multiword destination to underscores).
- Installed backend and logs identify the same destination, scope and operation. Backend executable names are language/platform choices, not a public tool contract.
- Every description names the target, explains the scope and intended result, and states destructive effects or limitations. Never infer the destination from a prior session or silently switch to a different graph/store.
- The target's existing native MCP may remain independently registered. Do not duplicate sufficient native retrieval capabilities.

| Destination | MCP server | Example tools |
|---|---|---|
| OmniGraph | `just-in-time-knowledge-omnigraph` | `scan_omnigraph`, `reset_enrichment_omnigraph` |
| Ladybug | `just-in-time-knowledge-ladybug` | `scan_ladybug`, `reset_enrichment_ladybug` |
| ClickHouse | `just-in-time-knowledge-clickhouse` | `scan_clickhouse`, `reset_enrichment_clickhouse` |
| SQLite | `just-in-time-knowledge-sqlite` | `scan_sqlite`, `reset_enrichment_sqlite` |

Only OmniGraph is an inspected implementation candidate below. Other rows are naming examples, not claims of completed kits.

## Operation catalog

The normative [complete operation catalog and wire fields](../contracts/mcp-operations.md) controls every MCP call, including retrieval, interchange and optional resonance. The table below is an operational explanation, not a competing interface.

| Operation | Complete outcome |
|---|---|
| `capabilities` | Return framework identity and operation availability without mutation. |
| `answer` | Return deterministic scoped computation, evidence, leads and actual coverage; no generative LLM or implicit writes. See the normative answer contract. |
| `list_projects` | Resolve existing source/project/realm and target scope using native inventory. |
| `status` | Return one coherent fresh graph/target status, including native service/storage/branch state as applicable and maintenance health. Invoke the same read-only maintenance health checks for the requested target/scope (native and independent verification); return actual target, scope, check time/coverage, schema, source freshness, completeness, enrichment, health/diagnosis findings and repair candidates where supported. Distinguish missing, unsupported, failed and unknown; do not substitute a cached report. An explicit operation-ID poll instead reads that job's state, without starting another audit. |
| `enrich` | Controlled optional intelligence enrichment: submit target identity/expected version, proposed discovery/critical insight/investigation delta (human-readable explanation and resolvable references) and evidence/qualification; shared writer validates and atomically admits one eligible touch, or reports no-op/rejection/unresolved. No consumer direct record or counter writes. See [enrichment call](../core/lifecycle.md#intelligence-enrichment-call). |
| `enrich_deterministic` | Add missing native deterministic access after admission, zero LLM calls; background where appropriate. Expose actual supported location/relation/proximity and hash capabilities. Never delete or overwrite accepted knowledge. |
| `maintain` | Independently callable health check, diagnosis and scoped repair: default read-only fresh native/independent audit; explicit authorized apply may use native auto-fix or reconciliation/rebuild, followed by independent verification. Separate reset operations; no implicit mutation or additional touch. Reuse the same health-check handler for fresh status rather than creating a second maintenance implementation. |
| `scan` | Universal extractor → native emitter acknowledgment → deterministic KP writer admission at touch 0. No implied enrichment; record actual completion evidence. |
| `rescan` | Compare authoritative source inventory and source/version evidence with completed ingestion state. Skip verified unchanged complete sources on inventory reconciliation; at the write boundary rescan the known affected whole source by default using scan (parse, emit, KP admission), reconcile deleted/obsolete active records with native operations. Select affected deterministic access; preserve or rebind independently verified accepted findings and relations, not by file names alone. See [source change detection and rescan](../core/lifecycle.md#source-change-detection-and-rescan). |
| `reset_knowledge` | Reconstruct native knowledge and touch-0 projections in the selected scope, then reconnect independently verified valid accepted enrichment. Preserve unaffected findings; report invalid/unresolved evidence without guessing. |
| `reset_enrichment` | Clear scoped enrichment-owned fields/relations in the target and reset enrichment lifecycle without re-ingesting source-native knowledge or removing authored fields. Preserve durable accepted discoveries outside the targeted projection unless a separate explicit authorization discards them. If the kit includes resonance, declare its reset scope explicitly; independent resonance reset must remain possible without altering knowledge. |
| `reset_all` | Clear native/derived knowledge, enrichment and learned-use state in the selected scope. No implicit rebuild; scan is separately requested. Original sources remain intact; retain accepted discoveries outside the reset unless the explicit reset scope discards them. |
| `reset_schema` | Administrative schema reset or deployment using native mechanisms; may require service shutdown, branch removal/recreation, restart and relinking. Enumerate impacted resources and preserve unrelated targets. Rebuild is separate unless explicitly requested. |

The [native ingestion contract](../contracts/native-ingestion.md), [common record](../contracts/common-record.md), [lifecycle](../core/lifecycle.md) and [resonance profile](resonance.md) govern data semantics. Schema reset and service administration are target-specific and require the actual administrative authorization. A confirmation string is not authorization.

**Existing Wiki crosswalk:** the Knowledgebase laboratory currently exposes `enrich(path, apply=False)` for its deterministic machine writer (touch-scoped End Matter, not intelligence admission). Its `write_note(path, markdown, expected_sha256, apply=False)` accepts a full reviewed native OKF candidate with a version precondition. Neither is proof of the new controlled intelligence touch operation. For destination kits, distinguish `enrich_deterministic` from the intelligence `enrich(target, delta, evidence)` contract; do not silently change the meaning of an installed Wiki tool. The Wiki's proposed intelligence adapter should preserve author-owned content, existing AI knowledge and the independent gate/resonance regions while validating the qualified delta through the same writer boundary. No requirement to implement Markdown in another destination.

## Execution and recovery rules

- One operational entry point, one shared dispatch path, one coherent status and log per target; reuse established installation paths. No separate ingestion implementation for MCP versus CLI.
- Use native batched writes and whole-source rescan/replacement by default; incremental source parsing/reconciliation is an explicitly selected implementation-time optimization, not a runtime cost decision. Favor a single native atomic mutation for a complete reset that fits native limits. Use staging/transaction/snapshot facilities only when a multi-step operation needs isolation, recovery or publication of a complete result. Do not impose OmniGraph branches on targets without branches.
- Scope every mutation by destination, project/realm and working state. Require explicit human authorization for destructive operations and protect unrelated resources and protected branches. Never automatically grant privileges, override a refused plan or retry an uncertain write.
- Optional native source-change hooks/watchdogs select affected scopes and invoke the same rescan/maintenance handlers; no separate required daemon. Durable source completion evidence must distinguish successful current-version ingestion from partial or failed output. Source digests, logical knowledge hashes and author/machine/schema ownership gates are separate. Reconcile accepted findings on verified evidence; a changed physical source does not invalidate every logical discovery.
- Use stable operation IDs and native receipts when long or asynchronous operations require them; return stage, outcome, errors, affected counts and recovery details. A lost reply is unknown, not a failure known to have no effect. Reconcile before retry. Do not label partially completed work successful.
- Keep native data and original sources authoritative. Do not introduce mock stores or a secondary search engine merely to implement a tool.

## Implementation evidence — historical OmniGraph reviews (not framework requirements)

Current published candidate at [6a69935](https://github.com/l00p3rl00p/quatrus-scratchpad/commit/6a699355a861eb4cdbc1a1dc5765e4d3a2ca855d): SDF 1.2.0 adapter, 26 canonical operations accounted for, explicit unsupported operations, identity, structured responses, protocol and legacy regression tests passed; independent review corrected scope/retry/privilege and repair issues. Native repair-only source and canonical native tests are not yet compiled/executed at that revision. Earlier [08203ee](https://github.com/l00p3rl00p/quatrus-scratchpad/commit/08203ee191d641023e401855d360c5f13ca1d9cc) records 16 Rust library tests and a real isolated OmniGraph 0.15 fixture for discovery, shared retrieval, repair and replay. These results are historical evidence, not proof of current complete UKC or SDF conformance. The new 1.3.0 answer operation has not been verified for this kit.

The following earlier reviews remain pinned historical evidence.

The existing separate Rust kit is inventoried in [Rust sources](../languages/rust/README.md). Operational MCP hardening candidate revision 04d4da7 follows the original 7d8607a implementation and red-team review. The target-specific adapter delegates to Rust maintenance and the existing native schema administration script. The universal extractor and native emitter remain unchanged. Local protocol/naming, async worker failure/lock release and schema-plan validator tests passed. Rust compilation, installed CLI compatibility and live target behavior were not verified in the authoring environment.

The subsequent source-only candidate [239ae8c](https://github.com/l00p3rl00p/quatrus-scratchpad/commit/239ae8c082ffa63de417a2a4208b04725d23d461) exposes `group_omnigraph` and `maintain_omnigraph` (grouping dry-run audit). These are partial capabilities, not the complete native enrichment or maintenance contract; Rust compilation and live target tests remain unverified.

Second review and implementation dispositions:

| Prior finding | Implemented candidate change | Remaining verification or gap |
|---|---|---|
| Unnecessary branch staging | Direct conditional atomic reset-all; skip a staging branch when rescan is a verified no-op; stage multi-step reconstruction and ownership-sensitive reset | Native commit/precondition and isolation checks required |
| Rescan reparses all files | Receipt gate scoped by target, branch, root, authority and source scope; physical digest, executable fingerprint, native IDs, payload hash, published head and KP coverage; scan only missing/changed/unverified receipts | Native performance and partial-failure tests; initial legacy receipt establishment |
| Changed physical source can destroy valid discoveries | Separate source-unit digest at admission; reject deletion of accepted/unattributed items and incident relations before active writes | Full logical knowledge hash and cross-version accepted-finding reconciliation/relinking remain open; safe refusal is not completed rescan |
| Enrichment reset lacks ownership | Touch-1 records exact before/after machine-owned field deltas; reset only still-matching machine values; independent resonance reset and empty state at touch 0 | Legacy touch-1 and unattributed touches 2/3 fail closed; resonance activation and reinforcement not implemented |
| Schema reset can affect unrelated resources | Restrict affected resources to knowledge and its policy; re-plan offline before removal | Actual native plan shapes and destructive schema reset not verified |
| Long synchronous MCP calls exceed timeout | Optional asynchronous local worker, independent operation ID/status and local mutation lock; unknown outcome not blindly retried | Native long-run and concurrency tests; lock coordinates this host only |

Do not equate source hardening or passing protocol tests with a measured >95% stability rate or UKC/1 conformance. Before deployment require native compilation and representative actual-target tests with zero data-loss, wrong-target and protected-main regressions; count unknown, missing and unsupported outcomes separately from successful operations. Safe refusal is valuable safety behavior but does not prove normal-operation availability.

## Acceptance checklist for every target

Record the installed version and actual source, exact tool inputs, native receipts and observed results. Check all 27 canonical operations in SDF 1.3.0, deterministic answer coverage and evidence, tool discovery and destination naming; CLI/MCP parity; authorization, scope and destructive confirmations; scan and partial-failure behavior; native deterministic enrichment and no-op repeat; read-only maintenance and explicit scoped reconciliation without touch advance; unchanged/changed/deleted rescan; reset ownership isolation, preservation and relinking; schema scope; recovery/no blind replay; and measured latency on representative sources. Run against the intended target, not a substitute. Report pass, fail, blocked or justified not-applicable. A tool definition or protocol test alone does not establish native behavior or UKC/1 conformance.

No changes to the research paper, core identity or touch model are implied.
