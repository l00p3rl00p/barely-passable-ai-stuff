# Ladybug JITK — current implementation and acceptance

Current candidate is implementation 0.6.0, using SDF 1.4.0 pinned to `98779dbfadb4bd3d51485045a8b49207b42cc184`. Historical measurements below retain their original version. See [0.6.0 clean rebuild upgrade](MCP-UPGRADE.md#060-clean-rebuild-upgrade) and [Round 3 installation and self-use lessons](LESSONS-LEARNED-AND-APPLIED.md#round-3--installation-recovery-and-correct-self-use-2026-11-30) before evaluating an installed MCP. See [Implementation](IMPLEMENTATION.md), [full conformance assessment](CONFORMANCE.md), and [MCP evidence](MCP-CONFORMANCE.md). **Full acceptance remains NO-GO.** The existing universal Rust extractor is reused; native emission, same-record KP writer, enrichment, maintenance and the public MCP are independent responsibilities. Historical experimental schema documentation follows.

---
type: MarkdownDocument
title: "Knowledge Positions — LadybugDB"
---
# Knowledge Positions — LadybugDB

**Knowledge = { Position. Relation. Proximity. Resonance. }**

**Current candidate (2026-11-30):** [native implementation evidence](jitk-info/IMPLEMENTATION-EVIDENCE.md) and [queryable research corpus](jitk-info/README.md). The prior local-reader implementation has been replaced by the shared Rust extractor adapter; historical reports below are not current acceptance results. Full SDF conformance and efficient physical storage remain no-go.

**Update 2026-11-30 (c6d0eaa):** read [Round 2 lessons and open failures](LESSONS-LEARNED-AND-APPLIED.md) first. Acceptance remains **NO-GO**; PDF/Office are untested after the latest change. This supersedes the older docs-corpus size figures in the linked reports.

For the latest comparative rerun (five blind questions passed; full graph health failed), see [results](COMPARATIVE-RESULTS.json), [lessons](LESSONS-LEARNED-AND-APPLIED.md), [runtime evidence](OBSERVED-RUNTIME-EVIDENCE.txt) and [real-corpus test](REAL-CORPUS-TEST.md).

For SDF 1.3.0 actual CLI corpus evidence, see [real-corpus test](REAL-CORPUS-TEST.md) and [implementation identity](implementation.json). Historical SDF 1.2.0 MCP evidence is retained in [MCP conformance](MCP-CONFORMANCE.md).

For the executable independent target candidate, see [Implementation and MCP runbook](IMPLEMENTATION.md) and [Conformance results](CONFORMANCE.md). The statements below describe the original experimental schema, which is retained unchanged.

Native declarative storage projection of the [research](../paper.md). Independent of OmniGraph. No application code, custom service, MCP implementation, embedding provider, or ingester is included. LadybugDB owns persistence, Cypher, transactions and indexing. The [UKC contract](../../contracts/common-record.md), [lifecycle specification](../../core/lifecycle.md) and research govern admission and lifecycle; writers must conform. Resonance remains research.

- schema.cypher — native tables.
- vector-index.cypher — native index for the scanner-compatible lexical-hash-512 space.
- [Runbook](RUNBOOK.md) — load and connect.
- [Access](ACCESS.md) — native access and concurrency.
- skills/knowledge-positions-ladybug/ — portable skill and native operation references.

Every reader feeds the same Knowledge Positions representation. Adding a reader does not change the architecture. Detect → select parser → extract → establish knowledge → persist. Parsing is not understanding. Original evidence remains authoritative. No synthetic semantic embedding.

Fresh schema for the current contract, not migration of an older database. DDL and commands follow official documentation; live execution not verified.
