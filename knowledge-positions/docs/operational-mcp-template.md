---
type: MarkdownDocument
title: "JITK operational MCP template — target kits"
---
# JITK operational MCP template — target kits

[Back to SDF](../SDF/README.md) · [Implementation cookbook](implementer-guide.md) · [Lifecycle](../core/lifecycle.md)

This is reusable SDF **implementation guidance**, not an additional UKC/1 requirement, storage schema, research-paper amendment or fifth ingestion stage. A JITK kit may expose operations via MCP, CLI or a native library. The operational MCP is an interface to outcomes, not an inventory of parser functions or implementation languages. Each destination owns its backend.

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

Use the following logical names with the destination suffix. Expose supported operations with typed scope and inputs; report an unavailable operation explicitly rather than substituting a different outcome.

| Operation | Complete outcome |
|---|---|
| `list_projects` | Resolve existing source/project/realm and target scope using native inventory. |
| `status` | Read actual target, scope, schema, source freshness, completeness, enrichment and in-flight operation state where supported. Distinguish missing, unsupported, failed and unknown. |
| `scan` | Universal extractor → native emitter acknowledgment → deterministic KP writer admission at touch 0. No implied enrichment; record actual completion evidence. |
| `rescan` | Compare authoritative source inventory and digests with completed ingestion state. Skip unchanged complete sources, admit new/changed sources, reconcile deleted sources. Preserve valid accepted findings and relations through evidence-based logical hashes, not file names alone. |
| `reset_knowledge` | Reconstruct native knowledge and touch-0 projections in the selected scope, then reconnect independently verified valid accepted enrichment. Preserve unaffected findings; report invalid/unresolved evidence without guessing. |
| `reset_enrichment` | Clear enrichment-owned fields/relations and reset enrichment lifecycle without re-ingesting source-native knowledge or removing authored fields. If the kit includes resonance, declare its reset scope explicitly; independent resonance reset must remain possible without altering knowledge. |
| `reset_all` | Clear native/derived knowledge, enrichment and learned-use state in the selected scope. No implicit rebuild; scan is separately requested. Original sources remain intact. |
| `reset_schema` | Administrative schema reset or deployment using native mechanisms; may require service shutdown, branch removal/recreation, restart and relinking. Enumerate impacted resources and preserve unrelated targets. Rebuild is separate unless explicitly requested. |

The [native ingestion contract](../contracts/native-ingestion.md), [common record](../contracts/common-record.md), [lifecycle](../core/lifecycle.md) and [resonance profile](resonance.md) govern data semantics. Schema reset and service administration are target-specific and require the actual administrative authorization. A confirmation string is not authorization.

## Execution and recovery rules

- One operational entry point, one shared dispatch path, one coherent status and log per target; reuse established installation paths. No separate ingestion implementation for MCP versus CLI.
- Use native incremental writes for routine work; favor a single native atomic mutation for a complete reset that fits native limits. Use staging/transaction/snapshot facilities only when a multi-step operation needs isolation, recovery or publication of a complete result. Do not impose OmniGraph branches on targets without branches.
- Scope every mutation by destination, project/realm and working state. Require explicit human authorization for destructive operations and protect unrelated resources and protected branches. Never automatically grant privileges, override a refused plan or retry an uncertain write.
- Durable source completion evidence must distinguish successful current-version ingestion from partial or failed output. Source digests, logical knowledge hashes and author/machine/schema ownership gates are separate. Reconcile accepted findings on verified evidence; a changed physical source does not invalidate every logical discovery.
- Use stable operation IDs and native receipts when long or asynchronous operations require them; return stage, outcome, errors, affected counts and recovery details. A lost reply is unknown, not a failure known to have no effect. Reconcile before retry. Do not label partially completed work successful.
- Keep native data and original sources authoritative. Do not introduce mock stores or a secondary search engine merely to implement a tool.

## First implementation: OmniGraph (inspected, not certified)

The existing separate Rust kit is inventoried in [Rust sources](../languages/rust/README.md). Operational MCP candidate revision 7d8607a uses a thin stdio/CLI adapter and Rust maintenance backend; its schema reset delegates to the existing native administration script. The four implementation components remain independent. The MCP protocol/naming tests passed in the authoring environment; Rust compile, installed CLI compatibility and live target behavior were not verified there.

Red-team findings to carry into subsequent implementations, not copy as requirements:

1. The candidate stages all lifecycle operations. Prefer direct atomic reset-all and targeted mutations where feasible; retain staging for multi-step reconstruction or when native atomic capability cannot meet the outcome.
2. Rescan currently reparses all supplied files and launches the scanner per file because durable source-completion receipts are missing. This is not the intended incremental rescan; use a completion ledger/hash gate and bounded native batches.
3. Removing an older source-version identity can cascade useful links even where logical knowledge survives. Implement accepted-finding evidence reconciliation before claiming enrichment preservation for changed sources.
4. Enrichment reset recognizes deterministic touch-1 ownership and refuses unattributed/higher-touch records; complete ownership attribution is still needed. Preserve ambiguous author fields, and report incomplete reset rather than certify it.
5. Schema-reset plans must protect all unrelated resources, not just a known neighboring graph. Native administration remains separate from ordinary agent privileges.
6. Long synchronous MCP calls can time out while the target continues; use the reference's independent status pattern when measured necessary. Verify native receipts and concurrency before deployment.

## Acceptance checklist for every target

Record the installed version and actual source, exact tool inputs, native receipts and observed results. Check tool discovery and destination naming; CLI/MCP parity; authorization, scope and destructive confirmations; scan and partial-failure behavior; unchanged/changed/deleted rescan; reset ownership isolation, preservation and relinking; schema scope; recovery/no blind replay; and measured latency on representative sources. Run against the intended target, not a substitute. Report pass, fail, blocked or justified not-applicable. A tool definition or protocol test alone does not establish native behavior or UKC/1 conformance.

No changes to the research paper, core identity or touch model are implied.
