---
type: MarkdownDocument
title: "Roadmap"
---
# Roadmap

[SDF guide](SDF/README.md) · [Current conformance gaps](conformance/sdf-independent-review.md). The roadmap below includes historical library plans; it is not the current Rust implementation status.

The technical means by which Knowledge Positions intends to achieve its [mission](MISSION.md). The [architecture](ARCHITECTURE.md) defines the high-level design; the [environment](ENVIRONMENT.md) describes the actual implementation; the [runbook](RUNBOOK.md) explains how humans use it today. This roadmap describes planned engineering work and its validation.

| Mission objective | Planned technical means | Evidence of completion |
|---|---|---|
| Precise knowledge navigation | Source IDs, version hashes, source-relative ordered item paths and exact spans; optional position-aware embedding inputs with separate policy labels; NetworkX node/edge identities; exact source resolver | Cold agent retrieves verified originals from known addresses or search results |
| Agent-directed investigation | Build on implemented ten named native graph views, ten core algorithms and open-ended NetworkX derivation; optional exact/FTS5, fuzzy and vector retrieval; optional hybrid rank fusion, corpus-specific weighting and bounded context windows | Agent constructs its own graph and traversal; paraphrase and distractor tests |
| Continuity across sessions | Persist graph identities, coordinates, vectors and qualified edges; evaluate LadybugDB for larger stores; keep original sources external; portable OKF adapters | Reload in a fresh process and retrieve the same evidence without reingestion |
| Compounding knowledge | Idempotent node/edge writes; source/version hashes; independent author/index hash gates; retrieval counters with sixth-use promotion; evidence-backed write-back | Second agent benefits from first agent's discoveries without duplicate processing |
| Evolving knowledge | Explicit derived-from dependencies; NetworkX reverse dependency traversal; source-version change detection; stale markers and explicit revalidation; preserve historical versions | Changed source flags dependent descendants, leaves unrelated/similarity-only nodes unchanged, and preserves history |
| Demonstrable usefulness | Jupyter and Marimo experiments; cold-session SDK/application investigation; increasing corpus size and distractors; record retrieval success, tool calls, evidence bytes and latency | Reproducible evidence that the mission is being achieved |

## Engineering sequence

1. **Validate the existing library:** execute both notebooks with the actual semantic model, reproduce GPS retrieval and source rejection, and test address-only handoff.
2. **Strengthen retrieval:** calibrate the implemented PPR/RWR working-context profiles, compare explicit ego-radius and other graph-native boundaries (including community-aware approaches when justified), and evaluate optional lexical/fuzzy/semantic rank fusion; retain agent control over graph construction and traversal.
3. **Persist and enrich on touch:** establish durable, idempotent source identities and qualified write-back; evaluate optional LadybugDB and portable OKF; use independent source/annotation hash gates. Let structural AST indexing run broadly without LLM enrichment. Enforce the three-touch mutation budget (admission + two later semantic passes) on nodes/clusters, freezing payloads after touch 3 while allowing outward relationships; bulk LLM enrichment is a separate explicit task.
4. **Maintain currency:** build on implemented dependency-based cascading staleness and deprecation, inspired by [Noosphere Lite MCP](ATTRIBUTION.md); integrate source monitoring, evidence-driven revalidation and cycle recovery.
5. **Validate real workflows:** connect SDKs, application code, documentation and decisions; measure cold-context retrieval and enrichment reuse at increasing scale.

The named graph capabilities, deferred vector slots and explicit dependency lifecycle are already implemented; see [Environment](ENVIRONMENT.md) and [Coverage](COVERAGE.md) for evidence and limitations. Remaining work is planned. These are technical directions, not dated release commitments. No mandatory custom graph-search engine, Tree-sitter parser or graph ontology is introduced.

## Unstructured-source path

Use source-specific extraction (Python AST for code, spaCy for language structure, document extraction for PDFs/text, deterministic schema mapping for structured sources). Map results to common source coordinates; build contentless FTS5 discovery indexes without duplicating originals, then generate semantic vectors and agent-selected NetworkX relationships for ingested knowledge. Use on-demand scans for previously unindexed sources and promote frequently retrieved knowledge on the sixth retrieval. Validate source resolution, hash reuse and dependency staleness across versions. This is planned, not current core functionality.

## Current deployment

The chat-only capture workflow and ten graph capabilities are implemented. The research manuscript now resides with the library on main. Future work: real source acquisition and cold-session reuse evaluation, semantic embeddings, independent submodule deployment and database security (see Backlog).


## MCP as a self-describing JITK application (priority: complete existing MCP first)

Implement and validate the existing [mandatory operational MCP checklist](conformance/mcp-operational-checklist.md) and [wire contract](contracts/mcp-operations.md) before introducing optimization. The MCP must remain useful to a cold agent without installed skills; skill availability does not excuse primitive operations or missing capabilities. No change to the extractor, emitter, writer, record model, domain boundaries, or mandatory admission cost.

### Candidate enhancements, in dependency order

| Stage | Candidate | Evidence before acceptance |
|---|---|---|
| 1 — Required baseline | Audit all applicable MCP protocol surfaces and SDF operations, live schemas, scope/authorization, stateless requests, compound investigation with provenance, pagination/coverage, and native graph/other supported methods. | Execute MCP-01 through MCP-12 on the intended installation, including no-skill cold-client retrieval; measure accuracy, calls, bytes and time. No conformance claim until required checks pass. |
| 2 — Native skill distribution | Each target MCP owns its implementation-specific skill and companion references; publish through MCP resources and a discoverable skill manifest, and permit clients/installer to copy the authoritative content. Keep generic `jitk` externally usable (including QDocker Compose); target skill explicitly chains to it. Stable skill names, no separate skill versions or independent version authority; use the release identity and content digest. No independent duplicate instruction corpus or user-specific configuration. | Native resource list/read, exact copy verification, offline packaged availability, and compatibility with clients that expose only tools. Do not assume MCP can install skills on a remote host or that clients automatically inject resources. |
| 3 — Guided investigation | Use actual capabilities, task-sensitive method guidance, reusable prompts and bounded composite operations. Return evidence and actionable next leads, not obligatory extra calls or automatic reinforcement. | Cold agents with MCP only, generic skill, and chained skills: compare quality, latency, calls and tokens. |
| 4 — Optional method resonance | Evaluate recording successful, evidence-backed investigative methods using the existing native knowledge/resonance mechanisms where applicable. Explicit feedback, distinguish use frequency from success, no automatic touches, no new persistence layer or cross-domain routing. | Repeated independent held-out investigations demonstrate useful method recall without amplifying mistakes or increasing mandatory calls. |
| 5 — Optional SkillOpt | Evaluate [Microsoft SkillOpt](https://github.com/microsoft/SkillOpt) as a separate, explicitly authorized feedback-driven optimization of skill instructions. Propose bounded edits, validate against unseen tasks, publish accepted improvements through the MCP. No automatic edits to SDF, permissions or implementation architecture; no new service, paid API or background training by default. | Compare against unchanged skill and no-skill baselines; reject regressions and preserve authoritative skill source. |

Reference applications: [GitHub MCP](https://github.com/github/github-mcp-server) (toolsets, resources, prompts), [Playwright MCP](https://github.com/microsoft/playwright-mcp) (structured actionable observations), [Supabase MCP](https://github.com/supabase/mcp) (project scoping, feature groups, documentation), and [Codebase Memory MCP](https://github.com/DeusData/codebase-memory-mcp) (outcome-oriented operations). Borrow proven interface patterns, not their storage designs or infrastructure. See the [official MCP specification](https://modelcontextprotocol.io/specification/2026-07-28).

Stages 2–5 are candidates, not claims of implementation or acceptance; select deployment scope before adding optional mechanisms. Q is a consumer/gateway for the actual native MCP, not its replacement or a second knowledge store.
