---
okf_version: "0.3"
title: "Knowledge Positions documentation"
---

# Knowledge Positions — documentation knowledge graph

This is the generated navigation view of the source documents, not a separate knowledge record store.
Each document is its own entity; Markdown links are observed directed relationships. Folder membership is structural, not semantic.
Open the existing [human guide](README.md) or [SDF assembly guide](SDF/README.md).
The active documents have native OKF concept headers; historical and locked sources remain unchanged. This navigation view includes ordinary Markdown files as well as concepts. It is not a claim of whole-bundle or UKC conformance.

**152 source documents · 730 directed document links · 86 OKF concepts**

## Browse by area

### Overview

* [Native ingestion — canonical boundary](ARCHITECTURE.md) — [15 outgoing / 5 incoming](#node-001)
* [Attribution](ATTRIBUTION.md) — [4 outgoing / 4 incoming](#node-002)
* [Backlog](BACKLOG.md) — [5 outgoing / 3 incoming](#node-003)
* [Contributing](CONTRIBUTING.md) — [3 outgoing / 2 incoming](#node-004)
* [Core Knowledge Vocabulary](CORE_VOCABULARY.md) — [9 outgoing / 13 incoming](#node-005)
* [Coverage, evidence and warnings](COVERAGE.md) — [10 outgoing / 7 incoming](#node-006)
* [For deployments using native ingestion, document the actual Scanner, Neuron Connector and storage destination, including their installed locations, configuration and invocation. These are deployment details of the same \[Parse → Emit contract\](contracts/native-ingestion.md), not separate processing stages. The implementation inventory below describes the standalone Python library.](ENVIRONMENT.md) — [13 outgoing / 7 incoming](#node-007)
* [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.3.md) — [6 outgoing / 8 incoming](#node-008)
* [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.5.md) — [8 outgoing / 12 incoming](#node-009)
* [Knowledge Graph Relationships: The Useful 80%](Knowledge_Graph_Relationships_and_Enrichment.md) — [3 outgoing / 11 incoming](#node-010)
* [Precise location and access signals](LOCATION_ACCESS.md) — [6 outgoing / 9 incoming](#node-011)
* [Mission](MISSION.md) — [2 outgoing / 7 incoming](#node-012)
* [Knowledge Positions](README.md) — [41 outgoing / 17 incoming](#node-013)
* [JITK Release 1 — first usable engineering release](RELEASE-1.md) — [8 outgoing / 5 incoming](#node-014)
* [Roadmap](ROADMAP.md) — [18 outgoing / 5 incoming](#node-015)
* [For native ingestion, execute the Scanner with the appropriate Neuron Connector and destination, following the \[Parse → Emit contract\](contracts/native-ingestion.md). A successful native storage acknowledgement ends ingestion. The examples below describe direct library usage and historical host workflows, not mandatory stages of native ingestion.](RUNBOOK.md) — [13 outgoing / 8 incoming](#node-016)
* [Agent reference — Knowledge Positions library](agent.md) — [3 outgoing / 1 incoming](#node-030)
* [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md) — [46 outgoing / 10 incoming](#node-152)

### adapters

* [SDK adapters — existing integrations](adapters/README.md) — [6 outgoing / 3 incoming](#node-027)

### adapters/omnigraph

* [OmniGraph agent startup and delegation (non-normative profile)](adapters/omnigraph/agent-startup.md) — [0 outgoing / 2 incoming](#node-028)
* [OmniGraph automatic JITK host integration (non-normative profile)](adapters/omnigraph/jitk-host-contract.md) — [0 outgoing / 2 incoming](#node-029)

### archive/knowledge-positions-skill-2026-11-21

* [Knowledge Positions — generic JITK skill package](archive/knowledge-positions-skill-2026-11-21/README.md) — [3 outgoing / 0 incoming](#node-031)
* [Knowledge Positions — just in time](archive/knowledge-positions-skill-2026-11-21/SKILL.md) — [0 outgoing / 1 incoming](#node-032)
* [Optional integration: Just-in-time knowledge (Knowledge Positions)](archive/knowledge-positions-skill-2026-11-21/jitk.md) — [0 outgoing / 1 incoming](#node-033)

### conformance

* [Check your work](conformance/README.md) — [17 outgoing / 7 incoming](#node-034)
* [3.5 Executed characterization — seven real inputs and one shared record per source](conformance/characterization.md) — [0 outgoing / 4 incoming](#node-035)
* [Mandatory installation and update contract (SDF-INSTALL-01)](conformance/install-update-checklist.md) — [1 outgoing / 7 incoming](#node-036)
* [Mandatory MCP operational conformance checklist (SDF-MCP-02)](conformance/mcp-operational-checklist.md) — [1 outgoing / 8 incoming](#node-037)
* [Reusable MCP red-team personas](conformance/mcp-test-personas.md) — [0 outgoing / 3 incoming](#node-038)
* [Phase 2 — Native specialization checklist](conformance/phase-2-specialization-checklist.md) — [2 outgoing / 3 incoming](#node-039)
* [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md) — [14 outgoing / 20 incoming](#node-040)
* [Scanner-to-Neuron Connector validation checklist](conformance/scanner-emitter-checklist.md) — [1 outgoing / 2 incoming](#node-041)
* [Independent SDF improvement review](conformance/sdf-independent-review.md) — [0 outgoing / 6 incoming](#node-042)
* [Mandatory single-source architecture regression (SDF-ARCH-01)](conformance/single-source-checklist.md) — [0 outgoing / 2 incoming](#node-043)

### contracts

* [Contracts](contracts/README.md) — [9 outgoing / 1 incoming](#node-044)
* [3. One logical record: the representation contract](contracts/common-record.md) — [8 outgoing / 22 incoming](#node-045)
* [0. FIRST LAW — the entire mechanism before any implementation detail](contracts/first-law.md) — [3 outgoing / 5 incoming](#node-046)
* [JITK SDF public MCP contract (1.3.0)](contracts/mcp-operations.md) — [7 outgoing / 18 incoming](#node-047)
* [Native ingestion contract — Parse → Emit](contracts/native-ingestion.md) — [4 outgoing / 16 incoming](#node-048)
* [2. The three positions and the optional Resonance profile](contracts/positions.md) — [1 outgoing / 4 incoming](#node-049)
* [8. Public SDK operations — required semantics, arbitrary language syntax](contracts/public-operations.md) — [6 outgoing / 17 incoming](#node-050)

### core

* [Core behavior](core/README.md) — [8 outgoing / 1 incoming](#node-051)
* [Agent contribution and progressive disclosure (non-normative profile)](core/agent-contribution.md) — [2 outgoing / 2 incoming](#node-052)
* [4. Identity, exact source positions and deterministic equality](core/identity.md) — [2 outgoing / 10 incoming](#node-053)
* [3.2.4 Existing location, evolution and recovery: selective behavior, not another ingestion phase](core/known-location-and-recovery.md) — [1 outgoing / 2 incoming](#node-054)
* [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md) — [17 outgoing / 34 incoming](#node-055)
* [3.6 On-touch enrichment and cold reconstruction — essential operational example](core/on-touch-recovery.md) — [0 outgoing / 3 incoming](#node-056)
* [5. Relationship rules and enrichment boundary](core/relations-and-enrichment.md) — [3 outgoing / 4 incoming](#node-057)

### docs

* [Implementation and operational guidance](docs/README.md) — [14 outgoing / 1 incoming](#node-058)
* [Agent knowledge workflow — optional OmniGraph profile](docs/agent-knowledge-overview.md) — [0 outgoing / 2 incoming](#node-059)
* [1. Purpose, sources of authority and normative language](docs/authority-and-evidence.md) — [10 outgoing / 6 incoming](#node-060)
* [For the logical architecture rather than this implementation inventory, see \[Understanding JITK\](jitk-architecture-and-ingestion.md). Ordinary deterministic operations are usable without a generative LLM; optional host background integration is distinct from installed library functionality.](docs/component-and-capability-map.md) — [9 outgoing / 10 incoming](#node-061)
* [Implementer's cookbook](docs/implementer-guide.md) — [18 outgoing / 22 incoming](#node-062)
* [Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md) — [16 outgoing / 11 incoming](#node-063)
* [Orchestration using Just-in-Time Knowledge](docs/jitk-orchestration.md) — [5 outgoing / 4 incoming](#node-064)
* [JITK operational MCP template — target kits](docs/operational-mcp-template.md) — [10 outgoing / 6 incoming](#node-065)
* [Knowledge Positions](docs/python-library-guide.md) — [19 outgoing / 4 incoming](#node-066)
* [13. Resonance — UKC/1 optional learned-use profile](docs/resonance.md) — [3 outgoing / 17 incoming](#node-067)
* [SDK reference use in an OmniGraph agent (non-normative)](docs/sdk-reference-usage.md) — [1 outgoing / 2 incoming](#node-068)

### examples

* [Knowledge Positions examples and expected results](examples/README.md) — [9 outgoing / 3 incoming](#node-069)
* [3.3 Source → common OKF record → Location / Relation / Proximity: executable examples](examples/source-mappings.md) — [1 outgoing / 4 incoming](#node-072)

### examples/gps

* [GPS experiment: cold-context retrieval](examples/gps/README.md) — [1 outgoing / 7 incoming](#node-070)

### examples/native-lifecycle

* [Native deterministic enrichment and maintenance — executable SDF example](examples/native-lifecycle/README.md) — [4 outgoing / 6 incoming](#node-071)

### languages

* [Implementations by language](languages/README.md) — [5 outgoing / 0 incoming](#node-073)

### languages/python

* [Python SDK — existing library](languages/python/README.md) — [4 outgoing / 3 incoming](#node-074)

### languages/rust

* [Rust — existing native components](languages/rust/README.md) — [8 outgoing / 10 incoming](#node-075)

### languages/rust/extractor

* [Universal native extractor](languages/rust/extractor/README.md) — [1 outgoing / 0 incoming](#node-076)

### languages/rust/serialization

* [Native output serialization](languages/rust/serialization/README.md) — [0 outgoing / 0 incoming](#node-077)

### languages/typescript

* [TypeScript SDK — contract entry point](languages/typescript/README.md) — [5 outgoing / 4 incoming](#node-078)

### methods

* [Methods](methods/README.md) — [10 outgoing / 3 incoming](#node-079)
* [Agent capability selection and composable traversal (non-normative profile)](methods/agent-capabilities.md) — [1 outgoing / 2 incoming](#node-080)
* [Agent knowledge-access decisions (non-normative profile)](methods/agent-knowledge-access.md) — [0 outgoing / 2 incoming](#node-081)
* [3.4 Same stored values, different algorithms — implementation crosswalk](methods/algorithm-crosswalk.md) — [0 outgoing / 5 incoming](#node-082)
* [3.2.3 Recovered graph contract: ten algorithms, two additional operations, ten views](methods/graph-contract.md) — [0 outgoing / 8 incoming](#node-083)
* [OmniGraph-first discovery policy (non-normative profile)](methods/local-discovery-priority.md) — [0 outgoing / 2 incoming](#node-084)
* [7. Proximity: useful even when imperfect; never blocking](methods/proximity.md) — [0 outgoing / 6 incoming](#node-085)
* [Retrieval is not an LLM-only operation. A human, script or application may invoke a supported lookup, traversal, ranking or count directly and receive structured results without any model inference. See \[LLM-independent retrieval in the JITK architecture guide\](../docs/jitk-architecture-and-ingestion.md#example-answering-without-an-llm).](methods/retrieval.md) — [4 outgoing / 15 incoming](#node-086)

### paper

* [The paper](paper/README.md) — [3 outgoing / 1 incoming](#node-087)

### readers

* [Readers and parser mappings](readers/README.md) — [6 outgoing / 1 incoming](#node-088)
* [3.2.1 Parser fidelity is mandatory: raw input → native parser output → copied OKF values](readers/native-parser-fidelity.md) — [0 outgoing / 5 incoming](#node-089)
* [3.2.2 Recovered native-to-common translation contract (mandatory; from working code and original research)](readers/native-to-common.md) — [1 outgoing / 6 incoming](#node-090)
* [6. Deterministic source acquisition and adapters](readers/source-adapters.md) — [0 outgoing / 4 incoming](#node-091)

### research

* [A2A working note — Paper II temporal computation and future SDF implementation](research/A2A-PAPER-II-TEMPORAL-IMPLEMENTATION.md) — [13 outgoing / 6 incoming](#node-092)
* [Architecture in motion — companion to the research paper](research/ARCHITECTURE_VIEWS.md) — [1 outgoing / 2 incoming](#node-093)
* [Original GPS experiment: evidence and replay](research/EXPERIMENT.md) — [1 outgoing / 6 incoming](#node-094)
* [Applied lesson — mission-aware intellectual partnership](research/LESSON-MISSION-AWARE-INTELLECTUAL-PARTNERSHIP.md) — [0 outgoing / 0 incoming](#node-095)
* [Research observation — Evidence convergence and exploratory divergence](research/OBSERVATION-EVIDENCE-CONVERGENCE-AND-EXPLORATORY-DIVERGENCE.md) — [0 outgoing / 2 incoming](#node-096)
* [Just-in-Time Knowledge — research manuscripts](research/README.md) — [14 outgoing / 2 incoming](#node-097)
* [Just-in-Time Knowledge — Shared research bibliography (Papers I–III)](research/bibliography.md) — [10 outgoing / 3 incoming](#node-103)
* [Just-in-Time Knowledge II: Applying Intelligence with JITK](research/paper-2.md) — [14 outgoing / 5 incoming](#node-142)
* [Just-in-Time Knowledge III: Executing with JITK](research/paper-3.md) — [9 outgoing / 5 incoming](#node-143)
* [Just-in-Time Knowledge: Beyond the Context Window](research/paper.md) — [11 outgoing / 16 incoming](#node-144)

### research/alpha

* [Section-addressed JIT Knowledge — alpha](research/alpha/README.md) — [1 outgoing / 3 incoming](#node-098)

### research/alpha/example

* [Alpha evidence — two real manuscript excerpts](research/alpha/example/SUMMARY.md) — [3 outgoing / 0 incoming](#node-099)

### research/alpha/example/okf

* [14. Getting started: from an empty graph to working knowledge \[EKC:27\]](research/alpha/example/okf/EKC-27.md) — [0 outgoing / 2 incoming](#node-100)
* [15. Execution-boundary capture: persistence cannot be an optional thought \[EKC:28\]](research/alpha/example/okf/EKC-28.md) — [1 outgoing / 1 incoming](#node-101)

### research/alpha/fixture

* [14. Getting started: from an empty graph to working knowledge \[EKC:27\]](research/alpha/fixture/paper.md) — [0 outgoing / 1 incoming](#node-102)

### research/clickhouse

* [ClickHouse JITK](research/clickhouse/README.md) — [1 outgoing / 1 incoming](#node-104)
* [ClickHouse JITK runbook](research/clickhouse/RUNBOOK.md) — [0 outgoing / 2 incoming](#node-105)

### research/experiments/orchestration-quadrants

* [Exploratory Bayesian quadrant experiment — December 11, 2026](research/experiments/orchestration-quadrants/README.md) — [1 outgoing / 2 incoming](#node-106)

### research/graphrag

* [GraphRAG JITK](research/graphrag/README.md) — [1 outgoing / 1 incoming](#node-107)
* [GraphRAG JITK runbook](research/graphrag/RUNBOOK.md) — [0 outgoing / 2 incoming](#node-108)

### research/ladybug

* [Composite discovery — owner request reconciliation, 2026-12-11](research/ladybug/COMPOSITE-DISCOVERY-ACCEPTANCE.md) — [2 outgoing / 0 incoming](#node-109)
* [Ladybug JITK — Rust MCP conformance specification](research/ladybug/JITK-Ladybug-SDF-Conformance-Review.md) — [8 outgoing / 0 incoming](#node-110)
* [Ladybug — lessons learned and applied](research/ladybug/LESSONS-LEARNED-AND-APPLIED.md) — [8 outgoing / 10 incoming](#node-111)
* [MCP operational acceptance — native skills](research/ladybug/MCP-ACCEPTANCE.md) — [4 outgoing / 10 incoming](#node-112)
* [Release team — Ladybug 0.6.31 scoped concurrency correction](research/ladybug/ORT_REPORT.md) — [3 outgoing / 4 incoming](#node-113)
* [Ladybug JITK](research/ladybug/README.md) — [9 outgoing / 3 incoming](#node-114)
* [Opus handoff — resumable native Ladybug database rebuild](research/ladybug/REBUILD-RECOVERY-HANDOFF.md) — [0 outgoing / 0 incoming](#node-115)
* [Ladybug JITK — current runbook](research/ladybug/RUNBOOK.md) — [5 outgoing / 12 incoming](#node-116)
* [Touch 1 discovery candidate — engineering evidence (2026-12-02)](research/ladybug/TOUCH1-DISCOVERY-CANDIDATE.md) — [0 outgoing / 0 incoming](#node-117)
* [Independent red-team overview](research/ladybug/red-team-overview.md) — [3 outgoing / 1 incoming](#node-118)
* [Windows engineering record — reported field evidence](research/ladybug/windows-engineering-record-2026-12-14.md) — [0 outgoing / 0 incoming](#node-127)
* [Field evidence — Windows installation, 2026-12-14](research/ladybug/windows-installation-observation-2026-12-14.md) — [0 outgoing / 0 incoming](#node-128)

### research/ladybug/skills/jitk-ladybug

* [Use Ladybug JITK](research/ladybug/skills/jitk-ladybug/SKILL.md) — [0 outgoing / 4 incoming](#node-119)

### research/ladybug/skills/jitk-ladybug/references

* [Capture and contribution](research/ladybug/skills/jitk-ladybug/references/capture.md) — [0 outgoing / 0 incoming](#node-120)
* [Native operations](research/ladybug/skills/jitk-ladybug/references/operations.md) — [0 outgoing / 0 incoming](#node-121)

### research/ladybug/tests/fixtures/path-crowding

* [Path-crowding fixture provenance](research/ladybug/tests/fixtures/path-crowding/PROVENANCE.md) — [0 outgoing / 0 incoming](#node-122)

### research/ladybug/tests/fixtures/path-crowding/agent/agents

* [Review checklist](research/ladybug/tests/fixtures/path-crowding/agent/agents/review-agent.md) — [0 outgoing / 0 incoming](#node-123)

### research/ladybug/tests/fixtures/path-crowding/personas

* [Disruption personas](research/ladybug/tests/fixtures/path-crowding/personas/test-personas.md) — [0 outgoing / 0 incoming](#node-124)

### research/ladybug/tests/storage-study

* [Release 1 storage closeout — candidate, not release acceptance](research/ladybug/tests/storage-study/README.md) — [0 outgoing / 1 incoming](#node-125)
* [Scoped Release 1 storage candidate audit — 0.6.33rc4](research/ladybug/tests/storage-study/RELEASE-AUDIT.md) — [0 outgoing / 0 incoming](#node-126)

### research/linkml

* [Knowledge Positions — LinkML implementation](research/linkml/README.md) — [4 outgoing / 0 incoming](#node-129)

### research/neuron-connector

* [Historical Neuron Connector experiment — receive, map, emit](research/neuron-connector/README.md) — [2 outgoing / 1 incoming](#node-130)

### research/omnigraph

* [OmniGraph representation of Knowledge Positions](research/omnigraph/README.md) — [3 outgoing / 1 incoming](#node-131)
* [Runbook — install by copying files](research/omnigraph/RUNBOOK.md) — [1 outgoing / 2 incoming](#node-132)

### research/omnigraph/rust-dependencies

* [Rust build prerequisites (separate from the OmniGraph representation)](research/omnigraph/rust-dependencies/README.md) — [0 outgoing / 2 incoming](#node-133)

### research/omnigraph/skills/knowledge-positions-omnigraph

* [Knowledge Positions — just in time](research/omnigraph/skills/knowledge-positions-omnigraph/SKILL.md) — [2 outgoing / 2 incoming](#node-134)

### research/omnigraph/skills/knowledge-positions-omnigraph/references

* [Capture and contribution](research/omnigraph/skills/knowledge-positions-omnigraph/references/capture.md) — [0 outgoing / 2 incoming](#node-135)
* [Native operations](research/omnigraph/skills/knowledge-positions-omnigraph/references/operations.md) — [0 outgoing / 0 incoming](#node-136)

### research/omnigraph/skills/omnigraph-upstream-plus-quatrus

* [OmniGraph skill + append-only Knowledge Positions integration](research/omnigraph/skills/omnigraph-upstream-plus-quatrus/README.md) — [5 outgoing / 1 incoming](#node-137)
* [Operating Omnigraph](research/omnigraph/skills/omnigraph-upstream-plus-quatrus/SKILL.md) — [0 outgoing / 1 incoming](#node-138)
* [Quatrus: scan, rescan and discover knowledge](research/omnigraph/skills/omnigraph-upstream-plus-quatrus/quatrus-ingestion.appendix.md) — [0 outgoing / 1 incoming](#node-139)

### research/opentelemetry

* [OpenTelemetry JITK](research/opentelemetry/README.md) — [1 outgoing / 1 incoming](#node-140)
* [OpenTelemetry JITK runbook](research/opentelemetry/RUNBOOK.md) — [0 outgoing / 2 incoming](#node-141)

### research/sqlite

* [SQLite JITK](research/sqlite/README.md) — [1 outgoing / 1 incoming](#node-145)
* [SQLite JITK runbook](research/sqlite/RUNBOOK.md) — [0 outgoing / 2 incoming](#node-146)

### SDF

* [Comparative implementation reporting](SDF/COMPARATIVE-REPORTING.md) — [1 outgoing / 3 incoming](#node-017)
* [Application chapter moved](SDF/EXECUTING-WITH-JITK.md) — [2 outgoing / 0 incoming](#node-018)
* [Implementation verification and lessons learned](SDF/IMPLEMENTATION-VERIFICATION-AND-LESSONS.md) — [16 outgoing / 8 incoming](#node-019)
* [Public checklist — historical relationship provenance](SDF/INVESTIGATION-editorial-relationship-provenance-TODO.md) — [2 outgoing / 0 incoming](#node-020)
* [Public technical note — historical paper navigation](SDF/INVESTIGATION-editorial-relationship-provenance.md) — [0 outgoing / 1 incoming](#node-021)
* [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md) — [51 outgoing / 40 incoming](#node-022)
* [The Token-nomics of Agentic Orchestration](SDF/TOKEN-NOMICS-OF-AGENTIC-ORCHESTRATION.md) — [8 outgoing / 6 incoming](#node-023)

### SDF/examples

* [Deterministic recovery of historical Knowledge Positions](SDF/examples/DETERMINISTIC-HISTORICAL-RELOCATION.md) — [1 outgoing / 2 incoming](#node-024)
* [Reconstructing enrichment state — source and evidence survive; the database does not have to](SDF/examples/DETERMINISTIC-RECONSTRUCTION-HUMAN-REVIEW.md) — [2 outgoing / 1 incoming](#node-025)
* [Reconstructing Knowledge Positions in another language](SDF/examples/README.md) — [4 outgoing / 4 incoming](#node-026)

### skills/appendices

* [Optional integration: Just-in-time knowledge (Knowledge Positions)](skills/appendices/jitk.md) — [0 outgoing / 0 incoming](#node-147)

### skills/jitk

* [JITK — Just-in-Time Knowledge skill](skills/jitk/README.md) — [3 outgoing / 3 incoming](#node-148)
* [Just-in-Time Knowledge (JITK)](skills/jitk/SKILL.md) — [0 outgoing / 7 incoming](#node-149)
* [Appendix — JITK with available knowledge tools](skills/jitk/jitk.md) — [0 outgoing / 2 incoming](#node-150)

### tools

* [SDK validation tools](tools/README.md) — [1 outgoing / 1 incoming](#node-151)

## Relationship browser

These are native links, not inferred semantic relationships. A backlink is a reverse view of an observed link, not a new source assertion.

### node-001

**[Native ingestion — canonical boundary](ARCHITECTURE.md)**

- Links to: [Attribution](ATTRIBUTION.md), [Backlog](BACKLOG.md), [Core Knowledge Vocabulary](CORE_VOCABULARY.md), [For deployments using native ingestion, document the actual Scanner, Neuron Connector and storage destination, including their installed locations, configuration and invocation. These are deployment details of the same \[Parse → Emit contract\](contracts/native-ingestion.md), not separate processing stages. The implementation inventory below describes the standalone Python library.](ENVIRONMENT.md), [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.3.md), [Knowledge Graph Relationships: The Useful 80%](Knowledge_Graph_Relationships_and_Enrichment.md), [Precise location and access signals](LOCATION_ACCESS.md), [Roadmap](ROADMAP.md), [For native ingestion, execute the Scanner with the appropriate Neuron Connector and destination, following the \[Parse → Emit contract\](contracts/native-ingestion.md). A successful native storage acknowledgement ends ingestion. The examples below describe direct library usage and historical host workflows, not mandatory stages of native ingestion.](RUNBOOK.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Native ingestion contract — Parse → Emit](contracts/native-ingestion.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md), [Knowledge Positions](docs/python-library-guide.md), [Just-in-Time Knowledge: Beyond the Context Window](research/paper.md)
- Linked from: [Contributing](CONTRIBUTING.md), [Coverage, evidence and warnings](COVERAGE.md), [For deployments using native ingestion, document the actual Scanner, Neuron Connector and storage destination, including their installed locations, configuration and invocation. These are deployment details of the same \[Parse → Emit contract\](contracts/native-ingestion.md), not separate processing stages. The implementation inventory below describes the standalone Python library.](ENVIRONMENT.md), [Roadmap](ROADMAP.md), [Knowledge Positions](docs/python-library-guide.md)

### node-002

**[Attribution](ATTRIBUTION.md)**

- Links to: [Coverage, evidence and warnings](COVERAGE.md), [For deployments using native ingestion, document the actual Scanner, Neuron Connector and storage destination, including their installed locations, configuration and invocation. These are deployment details of the same \[Parse → Emit contract\](contracts/native-ingestion.md), not separate processing stages. The implementation inventory below describes the standalone Python library.](ENVIRONMENT.md), [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.3.md), [Knowledge Graph Relationships: The Useful 80%](Knowledge_Graph_Relationships_and_Enrichment.md)
- Linked from: [Native ingestion — canonical boundary](ARCHITECTURE.md), [Coverage, evidence and warnings](COVERAGE.md), [Roadmap](ROADMAP.md), [Knowledge Positions](docs/python-library-guide.md)

### node-003

**[Backlog](BACKLOG.md)**

- Links to: [For deployments using native ingestion, document the actual Scanner, Neuron Connector and storage destination, including their installed locations, configuration and invocation. These are deployment details of the same \[Parse → Emit contract\](contracts/native-ingestion.md), not separate processing stages. The implementation inventory below describes the standalone Python library.](ENVIRONMENT.md), [Mission](MISSION.md), [Roadmap](ROADMAP.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Independent SDF improvement review](conformance/sdf-independent-review.md)
- Linked from: [Native ingestion — canonical boundary](ARCHITECTURE.md), [For deployments using native ingestion, document the actual Scanner, Neuron Connector and storage destination, including their installed locations, configuration and invocation. These are deployment details of the same \[Parse → Emit contract\](contracts/native-ingestion.md), not separate processing stages. The implementation inventory below describes the standalone Python library.](ENVIRONMENT.md), [Knowledge Positions](docs/python-library-guide.md)

### node-004

**[Contributing](CONTRIBUTING.md)**

- Links to: [Native ingestion — canonical boundary](ARCHITECTURE.md), [Mission](MISSION.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md)
- Linked from: [Knowledge Positions](README.md), [Knowledge Positions](docs/python-library-guide.md)

### node-005

**[Core Knowledge Vocabulary](CORE_VOCABULARY.md)**

- Links to: [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.3.md), [Knowledge Graph Relationships: The Useful 80%](Knowledge_Graph_Relationships_and_Enrichment.md), [Precise location and access signals](LOCATION_ACCESS.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [3. One logical record: the representation contract](contracts/common-record.md), [2. The three positions and the optional Resonance profile](contracts/positions.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [Knowledge Positions](docs/python-library-guide.md), [3.2.3 Recovered graph contract: ten algorithms, two additional operations, ten views](methods/graph-contract.md)
- Linked from: [Native ingestion — canonical boundary](ARCHITECTURE.md), [Coverage, evidence and warnings](COVERAGE.md), [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.3.md), [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.5.md), [Knowledge Graph Relationships: The Useful 80%](Knowledge_Graph_Relationships_and_Enrichment.md), [Precise location and access signals](LOCATION_ACCESS.md), [For native ingestion, execute the Scanner with the appropriate Neuron Connector and destination, following the \[Parse → Emit contract\](contracts/native-ingestion.md). A successful native storage acknowledgement ends ingestion. The examples below describe direct library usage and historical host workflows, not mandatory stages of native ingestion.](RUNBOOK.md), [Agent reference — Knowledge Positions library](agent.md), [3. One logical record: the representation contract](contracts/common-record.md), [5. Relationship rules and enrichment boundary](core/relations-and-enrichment.md), [Knowledge Positions](docs/python-library-guide.md), [Knowledge Positions — LinkML implementation](research/linkml/README.md), [Just-in-Time Knowledge: Beyond the Context Window](research/paper.md)

### node-006

**[Coverage, evidence and warnings](COVERAGE.md)**

- Links to: [Native ingestion — canonical boundary](ARCHITECTURE.md), [Attribution](ATTRIBUTION.md), [Core Knowledge Vocabulary](CORE_VOCABULARY.md), [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.3.md), [Knowledge Graph Relationships: The Useful 80%](Knowledge_Graph_Relationships_and_Enrichment.md), [Knowledge Positions](README.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Independent SDF improvement review](conformance/sdf-independent-review.md), [GPS experiment: cold-context retrieval](examples/gps/README.md), [A2A working note — Paper II temporal computation and future SDF implementation](research/A2A-PAPER-II-TEMPORAL-IMPLEMENTATION.md)
- Linked from: [Attribution](ATTRIBUTION.md), [For deployments using native ingestion, document the actual Scanner, Neuron Connector and storage destination, including their installed locations, configuration and invocation. These are deployment details of the same \[Parse → Emit contract\](contracts/native-ingestion.md), not separate processing stages. The implementation inventory below describes the standalone Python library.](ENVIRONMENT.md), [Knowledge Positions](README.md), [Roadmap](ROADMAP.md), [For native ingestion, execute the Scanner with the appropriate Neuron Connector and destination, following the \[Parse → Emit contract\](contracts/native-ingestion.md). A successful native storage acknowledgement ends ingestion. The examples below describe direct library usage and historical host workflows, not mandatory stages of native ingestion.](RUNBOOK.md), [GPS experiment: cold-context retrieval](examples/gps/README.md), [A2A working note — Paper II temporal computation and future SDF implementation](research/A2A-PAPER-II-TEMPORAL-IMPLEMENTATION.md)

### node-007

**[For deployments using native ingestion, document the actual Scanner, Neuron Connector and storage destination, including their installed locations, configuration and invocation. These are deployment details of the same \[Parse → Emit contract\](contracts/native-ingestion.md), not separate processing stages. The implementation inventory below describes the standalone Python library.](ENVIRONMENT.md)**

- Links to: [Native ingestion — canonical boundary](ARCHITECTURE.md), [Backlog](BACKLOG.md), [Coverage, evidence and warnings](COVERAGE.md), [Precise location and access signals](LOCATION_ACCESS.md), [Knowledge Positions](README.md), [For native ingestion, execute the Scanner with the appropriate Neuron Connector and destination, following the \[Parse → Emit contract\](contracts/native-ingestion.md). A successful native storage acknowledgement ends ingestion. The examples below describe direct library usage and historical host workflows, not mandatory stages of native ingestion.](RUNBOOK.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Mandatory installation and update contract (SDF-INSTALL-01)](conformance/install-update-checklist.md), [Native ingestion contract — Parse → Emit](contracts/native-ingestion.md), [For the logical architecture rather than this implementation inventory, see \[Understanding JITK\](jitk-architecture-and-ingestion.md). Ordinary deterministic operations are usable without a generative LLM; optional host background integration is distinct from installed library functionality.](docs/component-and-capability-map.md), [Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md), [Rust — existing native components](languages/rust/README.md), [Ladybug JITK — current runbook](research/ladybug/RUNBOOK.md)
- Linked from: [Native ingestion — canonical boundary](ARCHITECTURE.md), [Attribution](ATTRIBUTION.md), [Backlog](BACKLOG.md), [Roadmap](ROADMAP.md), [For native ingestion, execute the Scanner with the appropriate Neuron Connector and destination, following the \[Parse → Emit contract\](contracts/native-ingestion.md). A successful native storage acknowledgement ends ingestion. The examples below describe direct library usage and historical host workflows, not mandatory stages of native ingestion.](RUNBOOK.md), [Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md), [Knowledge Positions](docs/python-library-guide.md)

### node-008

**[Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.3.md)**

- Links to: [Core Knowledge Vocabulary](CORE_VOCABULARY.md), [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.5.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [Implementer's cookbook](docs/implementer-guide.md), [13. Resonance — UKC/1 optional learned-use profile](docs/resonance.md), [3.2.3 Recovered graph contract: ten algorithms, two additional operations, ten views](methods/graph-contract.md)
- Linked from: [Native ingestion — canonical boundary](ARCHITECTURE.md), [Attribution](ATTRIBUTION.md), [Core Knowledge Vocabulary](CORE_VOCABULARY.md), [Coverage, evidence and warnings](COVERAGE.md), [Knowledge Positions](docs/python-library-guide.md), [Just-in-Time Knowledge — Shared research bibliography (Papers I–III)](research/bibliography.md), [Knowledge Positions — LinkML implementation](research/linkml/README.md), [Just-in-Time Knowledge: Beyond the Context Window](research/paper.md)

### node-009

**[Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.5.md)**

- Links to: [Core Knowledge Vocabulary](CORE_VOCABULARY.md), [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [Implementer's cookbook](docs/implementer-guide.md), [13. Resonance — UKC/1 optional learned-use profile](docs/resonance.md), [Native deterministic enrichment and maintenance — executable SDF example](examples/native-lifecycle/README.md), [3.2.3 Recovered graph contract: ten algorithms, two additional operations, ten views](methods/graph-contract.md), [Retrieval is not an LLM-only operation. A human, script or application may invoke a supported lookup, traversal, ranking or count directly and receive structured results without any model inference. See \[LLM-independent retrieval in the JITK architecture guide\](../docs/jitk-architecture-and-ingestion.md#example-answering-without-an-llm).](methods/retrieval.md)
- Linked from: [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.3.md), [Knowledge Graph Relationships: The Useful 80%](Knowledge_Graph_Relationships_and_Enrichment.md), [Knowledge Positions](README.md), [Implementation verification and lessons learned](SDF/IMPLEMENTATION-VERIFICATION-AND-LESSONS.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [8. Public SDK operations — required semantics, arbitrary language syntax](contracts/public-operations.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [5. Relationship rules and enrichment boundary](core/relations-and-enrichment.md), [1. Purpose, sources of authority and normative language](docs/authority-and-evidence.md), [Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md), [13. Resonance — UKC/1 optional learned-use profile](docs/resonance.md), [Just-in-Time Knowledge — research manuscripts](research/README.md)

### node-010

**[Knowledge Graph Relationships: The Useful 80%](Knowledge_Graph_Relationships_and_Enrichment.md)**

- Links to: [Core Knowledge Vocabulary](CORE_VOCABULARY.md), [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.5.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md)
- Linked from: [Native ingestion — canonical boundary](ARCHITECTURE.md), [Attribution](ATTRIBUTION.md), [Core Knowledge Vocabulary](CORE_VOCABULARY.md), [Coverage, evidence and warnings](COVERAGE.md), [Knowledge Positions](README.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [1. Purpose, sources of authority and normative language](docs/authority-and-evidence.md), [Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md), [Knowledge Positions](docs/python-library-guide.md), [Just-in-Time Knowledge — Shared research bibliography (Papers I–III)](research/bibliography.md), [Just-in-Time Knowledge: Beyond the Context Window](research/paper.md)

### node-011

**[Precise location and access signals](LOCATION_ACCESS.md)**

- Links to: [Core Knowledge Vocabulary](CORE_VOCABULARY.md), [Mission](MISSION.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [3. One logical record: the representation contract](contracts/common-record.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [Section-addressed JIT Knowledge — alpha](research/alpha/README.md)
- Linked from: [Native ingestion — canonical boundary](ARCHITECTURE.md), [Core Knowledge Vocabulary](CORE_VOCABULARY.md), [For deployments using native ingestion, document the actual Scanner, Neuron Connector and storage destination, including their installed locations, configuration and invocation. These are deployment details of the same \[Parse → Emit contract\](contracts/native-ingestion.md), not separate processing stages. The implementation inventory below describes the standalone Python library.](ENVIRONMENT.md), [For native ingestion, execute the Scanner with the appropriate Neuron Connector and destination, following the \[Parse → Emit contract\](contracts/native-ingestion.md). A successful native storage acknowledgement ends ingestion. The examples below describe direct library usage and historical host workflows, not mandatory stages of native ingestion.](RUNBOOK.md), [Knowledge Positions](docs/python-library-guide.md), [Architecture in motion — companion to the research paper](research/ARCHITECTURE_VIEWS.md), [Section-addressed JIT Knowledge — alpha](research/alpha/README.md), [Knowledge Positions — LinkML implementation](research/linkml/README.md), [Just-in-Time Knowledge: Beyond the Context Window](research/paper.md)

### node-012

**[Mission](MISSION.md)**

- Links to: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md)
- Linked from: [Backlog](BACKLOG.md), [Contributing](CONTRIBUTING.md), [Precise location and access signals](LOCATION_ACCESS.md), [Roadmap](ROADMAP.md), [Knowledge Positions](docs/python-library-guide.md), [Just-in-Time Knowledge — Shared research bibliography (Papers I–III)](research/bibliography.md), [Just-in-Time Knowledge II: Applying Intelligence with JITK](research/paper-2.md)

### node-013

**[Knowledge Positions](README.md)**

- Links to: [Contributing](CONTRIBUTING.md), [Coverage, evidence and warnings](COVERAGE.md), [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.5.md), [Knowledge Graph Relationships: The Useful 80%](Knowledge_Graph_Relationships_and_Enrichment.md), [JITK Release 1 — first usable engineering release](RELEASE-1.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [SDK adapters — existing integrations](adapters/README.md), [3.5 Executed characterization — seven real inputs and one shared record per source](conformance/characterization.md), [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md), [3. One logical record: the representation contract](contracts/common-record.md), [0. FIRST LAW — the entire mechanism before any implementation detail](contracts/first-law.md), [JITK SDF public MCP contract (1.3.0)](contracts/mcp-operations.md), [Native ingestion contract — Parse → Emit](contracts/native-ingestion.md), [8. Public SDK operations — required semantics, arbitrary language syntax](contracts/public-operations.md), [4. Identity, exact source positions and deterministic equality](core/identity.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [For the logical architecture rather than this implementation inventory, see \[Understanding JITK\](jitk-architecture-and-ingestion.md). Ordinary deterministic operations are usable without a generative LLM; optional host background integration is distinct from installed library functionality.](docs/component-and-capability-map.md), [Implementer's cookbook](docs/implementer-guide.md), [Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md), [Knowledge Positions](docs/python-library-guide.md), [13. Resonance — UKC/1 optional learned-use profile](docs/resonance.md), [Knowledge Positions examples and expected results](examples/README.md), [GPS experiment: cold-context retrieval](examples/gps/README.md), [3.3 Source → common OKF record → Location / Relation / Proximity: executable examples](examples/source-mappings.md), [Python SDK — existing library](languages/python/README.md), [Rust — existing native components](languages/rust/README.md), [TypeScript SDK — contract entry point](languages/typescript/README.md), [3.4 Same stored values, different algorithms — implementation crosswalk](methods/algorithm-crosswalk.md), [3.2.1 Parser fidelity is mandatory: raw input → native parser output → copied OKF values](readers/native-parser-fidelity.md), [3.2.2 Recovered native-to-common translation contract (mandatory; from working code and original research)](readers/native-to-common.md), [6. Deterministic source acquisition and adapters](readers/source-adapters.md), [A2A working note — Paper II temporal computation and future SDF implementation](research/A2A-PAPER-II-TEMPORAL-IMPLEMENTATION.md), [Original GPS experiment: evidence and replay](research/EXPERIMENT.md), [Just-in-Time Knowledge — research manuscripts](research/README.md), [MCP operational acceptance — native skills](research/ladybug/MCP-ACCEPTANCE.md), [Ladybug JITK](research/ladybug/README.md), [Ladybug JITK — current runbook](research/ladybug/RUNBOOK.md), [Just-in-Time Knowledge: Beyond the Context Window](research/paper.md), [JITK — Just-in-Time Knowledge skill](skills/jitk/README.md), [Just-in-Time Knowledge (JITK)](skills/jitk/SKILL.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)
- Linked from: [Coverage, evidence and warnings](COVERAGE.md), [For deployments using native ingestion, document the actual Scanner, Neuron Connector and storage destination, including their installed locations, configuration and invocation. These are deployment details of the same \[Parse → Emit contract\](contracts/native-ingestion.md), not separate processing stages. The implementation inventory below describes the standalone Python library.](ENVIRONMENT.md), [For native ingestion, execute the Scanner with the appropriate Neuron Connector and destination, following the \[Parse → Emit contract\](contracts/native-ingestion.md). A successful native storage acknowledgement ends ingestion. The examples below describe direct library usage and historical host workflows, not mandatory stages of native ingestion.](RUNBOOK.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [The Token-nomics of Agentic Orchestration](SDF/TOKEN-NOMICS-OF-AGENTIC-ORCHESTRATION.md), [Agent reference — Knowledge Positions library](agent.md), [Implementer's cookbook](docs/implementer-guide.md), [Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md), [Knowledge Positions](docs/python-library-guide.md), [A2A working note — Paper II temporal computation and future SDF implementation](research/A2A-PAPER-II-TEMPORAL-IMPLEMENTATION.md), [Just-in-Time Knowledge — research manuscripts](research/README.md), [Just-in-Time Knowledge — Shared research bibliography (Papers I–III)](research/bibliography.md), [Just-in-Time Knowledge II: Applying Intelligence with JITK](research/paper-2.md), [Just-in-Time Knowledge III: Executing with JITK](research/paper-3.md), [Just-in-Time Knowledge: Beyond the Context Window](research/paper.md), [JITK — Just-in-Time Knowledge skill](skills/jitk/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-014

**[JITK Release 1 — first usable engineering release](RELEASE-1.md)**

- Links to: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Rust — existing native components](languages/rust/README.md), [Ladybug — lessons learned and applied](research/ladybug/LESSONS-LEARNED-AND-APPLIED.md), [MCP operational acceptance — native skills](research/ladybug/MCP-ACCEPTANCE.md), [Release team — Ladybug 0.6.31 scoped concurrency correction](research/ladybug/ORT_REPORT.md), [Ladybug JITK — current runbook](research/ladybug/RUNBOOK.md), [Use Ladybug JITK](research/ladybug/skills/jitk-ladybug/SKILL.md), [Just-in-Time Knowledge (JITK)](skills/jitk/SKILL.md)
- Linked from: [Knowledge Positions](README.md), [Ladybug — lessons learned and applied](research/ladybug/LESSONS-LEARNED-AND-APPLIED.md), [Release team — Ladybug 0.6.31 scoped concurrency correction](research/ladybug/ORT_REPORT.md), [Ladybug JITK](research/ladybug/README.md), [Ladybug JITK — current runbook](research/ladybug/RUNBOOK.md)

### node-015

**[Roadmap](ROADMAP.md)**

- Links to: [Native ingestion — canonical boundary](ARCHITECTURE.md), [Attribution](ATTRIBUTION.md), [Coverage, evidence and warnings](COVERAGE.md), [For deployments using native ingestion, document the actual Scanner, Neuron Connector and storage destination, including their installed locations, configuration and invocation. These are deployment details of the same \[Parse → Emit contract\](contracts/native-ingestion.md), not separate processing stages. The implementation inventory below describes the standalone Python library.](ENVIRONMENT.md), [Mission](MISSION.md), [For native ingestion, execute the Scanner with the appropriate Neuron Connector and destination, following the \[Parse → Emit contract\](contracts/native-ingestion.md). A successful native storage acknowledgement ends ingestion. The examples below describe direct library usage and historical host workflows, not mandatory stages of native ingestion.](RUNBOOK.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Mandatory MCP operational conformance checklist (SDF-MCP-02)](conformance/mcp-operational-checklist.md), [Independent SDF improvement review](conformance/sdf-independent-review.md), [JITK SDF public MCP contract (1.3.0)](contracts/mcp-operations.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [Implementer's cookbook](docs/implementer-guide.md), [A2A working note — Paper II temporal computation and future SDF implementation](research/A2A-PAPER-II-TEMPORAL-IMPLEMENTATION.md), [Research observation — Evidence convergence and exploratory divergence](research/OBSERVATION-EVIDENCE-CONVERGENCE-AND-EXPLORATORY-DIVERGENCE.md), [Ladybug — lessons learned and applied](research/ladybug/LESSONS-LEARNED-AND-APPLIED.md), [MCP operational acceptance — native skills](research/ladybug/MCP-ACCEPTANCE.md), [Ladybug JITK — current runbook](research/ladybug/RUNBOOK.md), [Release 1 storage closeout — candidate, not release acceptance](research/ladybug/tests/storage-study/README.md)
- Linked from: [Native ingestion — canonical boundary](ARCHITECTURE.md), [Backlog](BACKLOG.md), [Knowledge Positions](docs/python-library-guide.md), [A2A working note — Paper II temporal computation and future SDF implementation](research/A2A-PAPER-II-TEMPORAL-IMPLEMENTATION.md), [Ladybug JITK](research/ladybug/README.md)

### node-016

**[For native ingestion, execute the Scanner with the appropriate Neuron Connector and destination, following the \[Parse → Emit contract\](contracts/native-ingestion.md). A successful native storage acknowledgement ends ingestion. The examples below describe direct library usage and historical host workflows, not mandatory stages of native ingestion.](RUNBOOK.md)**

- Links to: [Core Knowledge Vocabulary](CORE_VOCABULARY.md), [Coverage, evidence and warnings](COVERAGE.md), [For deployments using native ingestion, document the actual Scanner, Neuron Connector and storage destination, including their installed locations, configuration and invocation. These are deployment details of the same \[Parse → Emit contract\](contracts/native-ingestion.md), not separate processing stages. The implementation inventory below describes the standalone Python library.](ENVIRONMENT.md), [Precise location and access signals](LOCATION_ACCESS.md), [Knowledge Positions](README.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Native ingestion contract — Parse → Emit](contracts/native-ingestion.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md), [GPS experiment: cold-context retrieval](examples/gps/README.md), [Rust — existing native components](languages/rust/README.md), [Ladybug JITK — current runbook](research/ladybug/RUNBOOK.md), [Just-in-Time Knowledge: Beyond the Context Window](research/paper.md)
- Linked from: [Native ingestion — canonical boundary](ARCHITECTURE.md), [For deployments using native ingestion, document the actual Scanner, Neuron Connector and storage destination, including their installed locations, configuration and invocation. These are deployment details of the same \[Parse → Emit contract\](contracts/native-ingestion.md), not separate processing stages. The implementation inventory below describes the standalone Python library.](ENVIRONMENT.md), [Roadmap](ROADMAP.md), [Agent reference — Knowledge Positions library](agent.md), [Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md), [Knowledge Positions](docs/python-library-guide.md), [Just-in-Time Knowledge — research manuscripts](research/README.md), [Just-in-Time Knowledge: Beyond the Context Window](research/paper.md)

### node-017

**[Comparative implementation reporting](SDF/COMPARATIVE-REPORTING.md)**

- Links to: [Implementation verification and lessons learned](SDF/IMPLEMENTATION-VERIFICATION-AND-LESSONS.md)
- Linked from: [Implementation verification and lessons learned](SDF/IMPLEMENTATION-VERIFICATION-AND-LESSONS.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Check your work](conformance/README.md)

### node-018

**[Application chapter moved](SDF/EXECUTING-WITH-JITK.md)**

- Links to: [The Token-nomics of Agentic Orchestration](SDF/TOKEN-NOMICS-OF-AGENTIC-ORCHESTRATION.md), [Just-in-Time Knowledge III: Executing with JITK](research/paper-3.md)
- Linked from: —

### node-019

**[Implementation verification and lessons learned](SDF/IMPLEMENTATION-VERIFICATION-AND-LESSONS.md)**

- Links to: [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.5.md), [Comparative implementation reporting](SDF/COMPARATIVE-REPORTING.md), [Mandatory installation and update contract (SDF-INSTALL-01)](conformance/install-update-checklist.md), [Mandatory MCP operational conformance checklist (SDF-MCP-02)](conformance/mcp-operational-checklist.md), [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md), [3. One logical record: the representation contract](contracts/common-record.md), [JITK SDF public MCP contract (1.3.0)](contracts/mcp-operations.md), [Native ingestion contract — Parse → Emit](contracts/native-ingestion.md), [4. Identity, exact source positions and deterministic equality](core/identity.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [13. Resonance — UKC/1 optional learned-use profile](docs/resonance.md), [A2A working note — Paper II temporal computation and future SDF implementation](research/A2A-PAPER-II-TEMPORAL-IMPLEMENTATION.md), [Ladybug — lessons learned and applied](research/ladybug/LESSONS-LEARNED-AND-APPLIED.md), [MCP operational acceptance — native skills](research/ladybug/MCP-ACCEPTANCE.md), [Ladybug JITK — current runbook](research/ladybug/RUNBOOK.md), [Just-in-Time Knowledge II: Applying Intelligence with JITK](research/paper-2.md)
- Linked from: [Comparative implementation reporting](SDF/COMPARATIVE-REPORTING.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Check your work](conformance/README.md), [Mandatory installation and update contract (SDF-INSTALL-01)](conformance/install-update-checklist.md), [Mandatory MCP operational conformance checklist (SDF-MCP-02)](conformance/mcp-operational-checklist.md), [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md), [A2A working note — Paper II temporal computation and future SDF implementation](research/A2A-PAPER-II-TEMPORAL-IMPLEMENTATION.md), [Ladybug — lessons learned and applied](research/ladybug/LESSONS-LEARNED-AND-APPLIED.md)

### node-020

**[Public checklist — historical relationship provenance](SDF/INVESTIGATION-editorial-relationship-provenance-TODO.md)**

- Links to: [Public technical note — historical paper navigation](SDF/INVESTIGATION-editorial-relationship-provenance.md), [Reconstructing Knowledge Positions in another language](SDF/examples/README.md)
- Linked from: —

### node-021

**[Public technical note — historical paper navigation](SDF/INVESTIGATION-editorial-relationship-provenance.md)**

- Links to: —
- Linked from: [Public checklist — historical relationship provenance](SDF/INVESTIGATION-editorial-relationship-provenance-TODO.md)

### node-022

**[Knowledge Positions — Software Development Framework (SDF)](SDF/README.md)**

- Links to: [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.5.md), [Knowledge Graph Relationships: The Useful 80%](Knowledge_Graph_Relationships_and_Enrichment.md), [Knowledge Positions](README.md), [Comparative implementation reporting](SDF/COMPARATIVE-REPORTING.md), [Implementation verification and lessons learned](SDF/IMPLEMENTATION-VERIFICATION-AND-LESSONS.md), [The Token-nomics of Agentic Orchestration](SDF/TOKEN-NOMICS-OF-AGENTIC-ORCHESTRATION.md), [Reconstructing Knowledge Positions in another language](SDF/examples/README.md), [Check your work](conformance/README.md), [Mandatory installation and update contract (SDF-INSTALL-01)](conformance/install-update-checklist.md), [Mandatory MCP operational conformance checklist (SDF-MCP-02)](conformance/mcp-operational-checklist.md), [Phase 2 — Native specialization checklist](conformance/phase-2-specialization-checklist.md), [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md), [Contracts](contracts/README.md), [3. One logical record: the representation contract](contracts/common-record.md), [0. FIRST LAW — the entire mechanism before any implementation detail](contracts/first-law.md), [JITK SDF public MCP contract (1.3.0)](contracts/mcp-operations.md), [Native ingestion contract — Parse → Emit](contracts/native-ingestion.md), [8. Public SDK operations — required semantics, arbitrary language syntax](contracts/public-operations.md), [Core behavior](core/README.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [Implementation and operational guidance](docs/README.md), [1. Purpose, sources of authority and normative language](docs/authority-and-evidence.md), [For the logical architecture rather than this implementation inventory, see \[Understanding JITK\](jitk-architecture-and-ingestion.md). Ordinary deterministic operations are usable without a generative LLM; optional host background integration is distinct from installed library functionality.](docs/component-and-capability-map.md), [Implementer's cookbook](docs/implementer-guide.md), [Orchestration using Just-in-Time Knowledge](docs/jitk-orchestration.md), [JITK operational MCP template — target kits](docs/operational-mcp-template.md), [13. Resonance — UKC/1 optional learned-use profile](docs/resonance.md), [Knowledge Positions examples and expected results](examples/README.md), [Native deterministic enrichment and maintenance — executable SDF example](examples/native-lifecycle/README.md), [Rust — existing native components](languages/rust/README.md), [Methods](methods/README.md), [Retrieval is not an LLM-only operation. A human, script or application may invoke a supported lookup, traversal, ranking or count directly and receive structured results without any model inference. See \[LLM-independent retrieval in the JITK architecture guide\](../docs/jitk-architecture-and-ingestion.md#example-answering-without-an-llm).](methods/retrieval.md), [Readers and parser mappings](readers/README.md), [Just-in-Time Knowledge — research manuscripts](research/README.md), [ClickHouse JITK](research/clickhouse/README.md), [ClickHouse JITK runbook](research/clickhouse/RUNBOOK.md), [GraphRAG JITK](research/graphrag/README.md), [GraphRAG JITK runbook](research/graphrag/RUNBOOK.md), [Ladybug JITK](research/ladybug/README.md), [Ladybug JITK — current runbook](research/ladybug/RUNBOOK.md), [OmniGraph representation of Knowledge Positions](research/omnigraph/README.md), [Runbook — install by copying files](research/omnigraph/RUNBOOK.md), [OpenTelemetry JITK](research/opentelemetry/README.md), [OpenTelemetry JITK runbook](research/opentelemetry/RUNBOOK.md), [Just-in-Time Knowledge II: Applying Intelligence with JITK](research/paper-2.md), [Just-in-Time Knowledge: Beyond the Context Window](research/paper.md), [SQLite JITK](research/sqlite/README.md), [SQLite JITK runbook](research/sqlite/RUNBOOK.md), [JITK — Just-in-Time Knowledge skill](skills/jitk/README.md), [Just-in-Time Knowledge (JITK)](skills/jitk/SKILL.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)
- Linked from: [Native ingestion — canonical boundary](ARCHITECTURE.md), [Backlog](BACKLOG.md), [Contributing](CONTRIBUTING.md), [Core Knowledge Vocabulary](CORE_VOCABULARY.md), [Coverage, evidence and warnings](COVERAGE.md), [For deployments using native ingestion, document the actual Scanner, Neuron Connector and storage destination, including their installed locations, configuration and invocation. These are deployment details of the same \[Parse → Emit contract\](contracts/native-ingestion.md), not separate processing stages. The implementation inventory below describes the standalone Python library.](ENVIRONMENT.md), [Precise location and access signals](LOCATION_ACCESS.md), [Mission](MISSION.md), [Knowledge Positions](README.md), [JITK Release 1 — first usable engineering release](RELEASE-1.md), [Roadmap](ROADMAP.md), [For native ingestion, execute the Scanner with the appropriate Neuron Connector and destination, following the \[Parse → Emit contract\](contracts/native-ingestion.md). A successful native storage acknowledgement ends ingestion. The examples below describe direct library usage and historical host workflows, not mandatory stages of native ingestion.](RUNBOOK.md), [Check your work](conformance/README.md), [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md), [Contracts](contracts/README.md), [3. One logical record: the representation contract](contracts/common-record.md), [0. FIRST LAW — the entire mechanism before any implementation detail](contracts/first-law.md), [JITK SDF public MCP contract (1.3.0)](contracts/mcp-operations.md), [Native ingestion contract — Parse → Emit](contracts/native-ingestion.md), [8. Public SDK operations — required semantics, arbitrary language syntax](contracts/public-operations.md), [Core behavior](core/README.md), [4. Identity, exact source positions and deterministic equality](core/identity.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [Implementation and operational guidance](docs/README.md), [1. Purpose, sources of authority and normative language](docs/authority-and-evidence.md), [Implementer's cookbook](docs/implementer-guide.md), [Orchestration using Just-in-Time Knowledge](docs/jitk-orchestration.md), [JITK operational MCP template — target kits](docs/operational-mcp-template.md), [Implementations by language](languages/README.md), [Rust — existing native components](languages/rust/README.md), [Methods](methods/README.md), [The paper](paper/README.md), [Readers and parser mappings](readers/README.md), [A2A working note — Paper II temporal computation and future SDF implementation](research/A2A-PAPER-II-TEMPORAL-IMPLEMENTATION.md), [Just-in-Time Knowledge — Shared research bibliography (Papers I–III)](research/bibliography.md), [Ladybug JITK — Rust MCP conformance specification](research/ladybug/JITK-Ladybug-SDF-Conformance-Review.md), [Ladybug JITK](research/ladybug/README.md), [Just-in-Time Knowledge II: Applying Intelligence with JITK](research/paper-2.md), [Just-in-Time Knowledge III: Executing with JITK](research/paper-3.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-023

**[The Token-nomics of Agentic Orchestration](SDF/TOKEN-NOMICS-OF-AGENTIC-ORCHESTRATION.md)**

- Links to: [Knowledge Positions](README.md), [Check your work](conformance/README.md), [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md), [8. Public SDK operations — required semantics, arbitrary language syntax](contracts/public-operations.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [Retrieval is not an LLM-only operation. A human, script or application may invoke a supported lookup, traversal, ranking or count directly and receive structured results without any model inference. See \[LLM-independent retrieval in the JITK architecture guide\](../docs/jitk-architecture-and-ingestion.md#example-answering-without-an-llm).](methods/retrieval.md), [Exploratory Bayesian quadrant experiment — December 11, 2026](research/experiments/orchestration-quadrants/README.md), [Just-in-Time Knowledge III: Executing with JITK](research/paper-3.md)
- Linked from: [Application chapter moved](SDF/EXECUTING-WITH-JITK.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Check your work](conformance/README.md), [Just-in-Time Knowledge — research manuscripts](research/README.md), [Just-in-Time Knowledge II: Applying Intelligence with JITK](research/paper-2.md), [Just-in-Time Knowledge III: Executing with JITK](research/paper-3.md)

### node-024

**[Deterministic recovery of historical Knowledge Positions](SDF/examples/DETERMINISTIC-HISTORICAL-RELOCATION.md)**

- Links to: [Just-in-Time Knowledge: Beyond the Context Window](research/paper.md)
- Linked from: [Reconstructing enrichment state — source and evidence survive; the database does not have to](SDF/examples/DETERMINISTIC-RECONSTRUCTION-HUMAN-REVIEW.md), [Reconstructing Knowledge Positions in another language](SDF/examples/README.md)

### node-025

**[Reconstructing enrichment state — source and evidence survive; the database does not have to](SDF/examples/DETERMINISTIC-RECONSTRUCTION-HUMAN-REVIEW.md)**

- Links to: [Deterministic recovery of historical Knowledge Positions](SDF/examples/DETERMINISTIC-HISTORICAL-RELOCATION.md), [Reconstructing Knowledge Positions in another language](SDF/examples/README.md)
- Linked from: [Reconstructing Knowledge Positions in another language](SDF/examples/README.md)

### node-026

**[Reconstructing Knowledge Positions in another language](SDF/examples/README.md)**

- Links to: [Deterministic recovery of historical Knowledge Positions](SDF/examples/DETERMINISTIC-HISTORICAL-RELOCATION.md), [Reconstructing enrichment state — source and evidence survive; the database does not have to](SDF/examples/DETERMINISTIC-RECONSTRUCTION-HUMAN-REVIEW.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [The paper](paper/README.md)
- Linked from: [Public checklist — historical relationship provenance](SDF/INVESTIGATION-editorial-relationship-provenance-TODO.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Reconstructing enrichment state — source and evidence survive; the database does not have to](SDF/examples/DETERMINISTIC-RECONSTRUCTION-HUMAN-REVIEW.md), [The paper](paper/README.md)

### node-027

**[SDK adapters — existing integrations](adapters/README.md)**

- Links to: [OmniGraph agent startup and delegation (non-normative profile)](adapters/omnigraph/agent-startup.md), [OmniGraph automatic JITK host integration (non-normative profile)](adapters/omnigraph/jitk-host-contract.md), [8. Public SDK operations — required semantics, arbitrary language syntax](contracts/public-operations.md), [For the logical architecture rather than this implementation inventory, see \[Understanding JITK\](jitk-architecture-and-ingestion.md). Ordinary deterministic operations are usable without a generative LLM; optional host background integration is distinct from installed library functionality.](docs/component-and-capability-map.md), [Rust — existing native components](languages/rust/README.md), [6. Deterministic source acquisition and adapters](readers/source-adapters.md)
- Linked from: [Knowledge Positions](README.md), [Implementer's cookbook](docs/implementer-guide.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-028

**[OmniGraph agent startup and delegation (non-normative profile)](adapters/omnigraph/agent-startup.md)**

- Links to: —
- Linked from: [SDK adapters — existing integrations](adapters/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-029

**[OmniGraph automatic JITK host integration (non-normative profile)](adapters/omnigraph/jitk-host-contract.md)**

- Links to: —
- Linked from: [SDK adapters — existing integrations](adapters/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-030

**[Agent reference — Knowledge Positions library](agent.md)**

- Links to: [Core Knowledge Vocabulary](CORE_VOCABULARY.md), [Knowledge Positions](README.md), [For native ingestion, execute the Scanner with the appropriate Neuron Connector and destination, following the \[Parse → Emit contract\](contracts/native-ingestion.md). A successful native storage acknowledgement ends ingestion. The examples below describe direct library usage and historical host workflows, not mandatory stages of native ingestion.](RUNBOOK.md)
- Linked from: [Knowledge Positions](docs/python-library-guide.md)

### node-031

**[Knowledge Positions — generic JITK skill package](archive/knowledge-positions-skill-2026-11-21/README.md)**

- Links to: [Knowledge Positions — just in time](archive/knowledge-positions-skill-2026-11-21/SKILL.md), [Optional integration: Just-in-time knowledge (Knowledge Positions)](archive/knowledge-positions-skill-2026-11-21/jitk.md), [OmniGraph skill + append-only Knowledge Positions integration](research/omnigraph/skills/omnigraph-upstream-plus-quatrus/README.md)
- Linked from: —

### node-032

**[Knowledge Positions — just in time](archive/knowledge-positions-skill-2026-11-21/SKILL.md)**

- Links to: —
- Linked from: [Knowledge Positions — generic JITK skill package](archive/knowledge-positions-skill-2026-11-21/README.md)

### node-033

**[Optional integration: Just-in-time knowledge (Knowledge Positions)](archive/knowledge-positions-skill-2026-11-21/jitk.md)**

- Links to: —
- Linked from: [Knowledge Positions — generic JITK skill package](archive/knowledge-positions-skill-2026-11-21/README.md)

### node-034

**[Check your work](conformance/README.md)**

- Links to: [Comparative implementation reporting](SDF/COMPARATIVE-REPORTING.md), [Implementation verification and lessons learned](SDF/IMPLEMENTATION-VERIFICATION-AND-LESSONS.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [The Token-nomics of Agentic Orchestration](SDF/TOKEN-NOMICS-OF-AGENTIC-ORCHESTRATION.md), [3.5 Executed characterization — seven real inputs and one shared record per source](conformance/characterization.md), [Mandatory installation and update contract (SDF-INSTALL-01)](conformance/install-update-checklist.md), [Mandatory MCP operational conformance checklist (SDF-MCP-02)](conformance/mcp-operational-checklist.md), [Reusable MCP red-team personas](conformance/mcp-test-personas.md), [Phase 2 — Native specialization checklist](conformance/phase-2-specialization-checklist.md), [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md), [Scanner-to-Neuron Connector validation checklist](conformance/scanner-emitter-checklist.md), [Independent SDF improvement review](conformance/sdf-independent-review.md), [Mandatory single-source architecture regression (SDF-ARCH-01)](conformance/single-source-checklist.md), [Implementer's cookbook](docs/implementer-guide.md), [13. Resonance — UKC/1 optional learned-use profile](docs/resonance.md), [3.2.3 Recovered graph contract: ten algorithms, two additional operations, ten views](methods/graph-contract.md), [3.2.1 Parser fidelity is mandatory: raw input → native parser output → copied OKF values](readers/native-parser-fidelity.md)
- Linked from: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [The Token-nomics of Agentic Orchestration](SDF/TOKEN-NOMICS-OF-AGENTIC-ORCHESTRATION.md), [Phase 2 — Native specialization checklist](conformance/phase-2-specialization-checklist.md), [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md), [Implementation and operational guidance](docs/README.md), [1. Purpose, sources of authority and normative language](docs/authority-and-evidence.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-035

**[3.5 Executed characterization — seven real inputs and one shared record per source](conformance/characterization.md)**

- Links to: —
- Linked from: [Knowledge Positions](README.md), [Check your work](conformance/README.md), [Knowledge Positions examples and expected results](examples/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-036

**[Mandatory installation and update contract (SDF-INSTALL-01)](conformance/install-update-checklist.md)**

- Links to: [Implementation verification and lessons learned](SDF/IMPLEMENTATION-VERIFICATION-AND-LESSONS.md)
- Linked from: [For deployments using native ingestion, document the actual Scanner, Neuron Connector and storage destination, including their installed locations, configuration and invocation. These are deployment details of the same \[Parse → Emit contract\](contracts/native-ingestion.md), not separate processing stages. The implementation inventory below describes the standalone Python library.](ENVIRONMENT.md), [Implementation verification and lessons learned](SDF/IMPLEMENTATION-VERIFICATION-AND-LESSONS.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Check your work](conformance/README.md), [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md), [Implementer's cookbook](docs/implementer-guide.md), [Ladybug — lessons learned and applied](research/ladybug/LESSONS-LEARNED-AND-APPLIED.md)

### node-037

**[Mandatory MCP operational conformance checklist (SDF-MCP-02)](conformance/mcp-operational-checklist.md)**

- Links to: [Implementation verification and lessons learned](SDF/IMPLEMENTATION-VERIFICATION-AND-LESSONS.md)
- Linked from: [Roadmap](ROADMAP.md), [Implementation verification and lessons learned](SDF/IMPLEMENTATION-VERIFICATION-AND-LESSONS.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Check your work](conformance/README.md), [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md), [JITK SDF public MCP contract (1.3.0)](contracts/mcp-operations.md), [Agent capability selection and composable traversal (non-normative profile)](methods/agent-capabilities.md), [Retrieval is not an LLM-only operation. A human, script or application may invoke a supported lookup, traversal, ranking or count directly and receive structured results without any model inference. See \[LLM-independent retrieval in the JITK architecture guide\](../docs/jitk-architecture-and-ingestion.md#example-answering-without-an-llm).](methods/retrieval.md)

### node-038

**[Reusable MCP red-team personas](conformance/mcp-test-personas.md)**

- Links to: —
- Linked from: [Check your work](conformance/README.md), [MCP operational acceptance — native skills](research/ladybug/MCP-ACCEPTANCE.md), [Independent red-team overview](research/ladybug/red-team-overview.md)

### node-039

**[Phase 2 — Native specialization checklist](conformance/phase-2-specialization-checklist.md)**

- Links to: [Check your work](conformance/README.md), [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md)
- Linked from: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Check your work](conformance/README.md), [Ladybug JITK — Rust MCP conformance specification](research/ladybug/JITK-Ladybug-SDF-Conformance-Review.md)

### node-040

**[10. Mandatory conformance suite: no claims without execution](conformance/requirements.md)**

- Links to: [Implementation verification and lessons learned](SDF/IMPLEMENTATION-VERIFICATION-AND-LESSONS.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Check your work](conformance/README.md), [Mandatory installation and update contract (SDF-INSTALL-01)](conformance/install-update-checklist.md), [Mandatory MCP operational conformance checklist (SDF-MCP-02)](conformance/mcp-operational-checklist.md), [Independent SDF improvement review](conformance/sdf-independent-review.md), [Mandatory single-source architecture regression (SDF-ARCH-01)](conformance/single-source-checklist.md), [3. One logical record: the representation contract](contracts/common-record.md), [JITK SDF public MCP contract (1.3.0)](contracts/mcp-operations.md), [8. Public SDK operations — required semantics, arbitrary language syntax](contracts/public-operations.md), [1. Purpose, sources of authority and normative language](docs/authority-and-evidence.md), [Implementer's cookbook](docs/implementer-guide.md), [13. Resonance — UKC/1 optional learned-use profile](docs/resonance.md), [Native deterministic enrichment and maintenance — executable SDF example](examples/native-lifecycle/README.md)
- Linked from: [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.5.md), [Knowledge Positions](README.md), [Implementation verification and lessons learned](SDF/IMPLEMENTATION-VERIFICATION-AND-LESSONS.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [The Token-nomics of Agentic Orchestration](SDF/TOKEN-NOMICS-OF-AGENTIC-ORCHESTRATION.md), [Check your work](conformance/README.md), [Phase 2 — Native specialization checklist](conformance/phase-2-specialization-checklist.md), [8. Public SDK operations — required semantics, arbitrary language syntax](contracts/public-operations.md), [1. Purpose, sources of authority and normative language](docs/authority-and-evidence.md), [For the logical architecture rather than this implementation inventory, see \[Understanding JITK\](jitk-architecture-and-ingestion.md). Ordinary deterministic operations are usable without a generative LLM; optional host background integration is distinct from installed library functionality.](docs/component-and-capability-map.md), [Implementer's cookbook](docs/implementer-guide.md), [13. Resonance — UKC/1 optional learned-use profile](docs/resonance.md), [Knowledge Positions examples and expected results](examples/README.md), [Native deterministic enrichment and maintenance — executable SDF example](examples/native-lifecycle/README.md), [Python SDK — existing library](languages/python/README.md), [Rust — existing native components](languages/rust/README.md), [TypeScript SDK — contract entry point](languages/typescript/README.md), [Methods](methods/README.md), [SDK validation tools](tools/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-041

**[Scanner-to-Neuron Connector validation checklist](conformance/scanner-emitter-checklist.md)**

- Links to: [Native ingestion contract — Parse → Emit](contracts/native-ingestion.md)
- Linked from: [Check your work](conformance/README.md), [Native ingestion contract — Parse → Emit](contracts/native-ingestion.md)

### node-042

**[Independent SDF improvement review](conformance/sdf-independent-review.md)**

- Links to: —
- Linked from: [Backlog](BACKLOG.md), [Coverage, evidence and warnings](COVERAGE.md), [Roadmap](ROADMAP.md), [Check your work](conformance/README.md), [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md), [Rust — existing native components](languages/rust/README.md)

### node-043

**[Mandatory single-source architecture regression (SDF-ARCH-01)](conformance/single-source-checklist.md)**

- Links to: —
- Linked from: [Check your work](conformance/README.md), [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md)

### node-044

**[Contracts](contracts/README.md)**

- Links to: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [3. One logical record: the representation contract](contracts/common-record.md), [0. FIRST LAW — the entire mechanism before any implementation detail](contracts/first-law.md), [JITK SDF public MCP contract (1.3.0)](contracts/mcp-operations.md), [Native ingestion contract — Parse → Emit](contracts/native-ingestion.md), [2. The three positions and the optional Resonance profile](contracts/positions.md), [8. Public SDK operations — required semantics, arbitrary language syntax](contracts/public-operations.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [Implementer's cookbook](docs/implementer-guide.md)
- Linked from: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md)

### node-045

**[3. One logical record: the representation contract](contracts/common-record.md)**

- Links to: [Core Knowledge Vocabulary](CORE_VOCABULARY.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [4. Identity, exact source positions and deterministic equality](core/identity.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [5. Relationship rules and enrichment boundary](core/relations-and-enrichment.md), [Implementer's cookbook](docs/implementer-guide.md), [13. Resonance — UKC/1 optional learned-use profile](docs/resonance.md), [3.2.2 Recovered native-to-common translation contract (mandatory; from working code and original research)](readers/native-to-common.md)
- Linked from: [Core Knowledge Vocabulary](CORE_VOCABULARY.md), [Precise location and access signals](LOCATION_ACCESS.md), [Knowledge Positions](README.md), [Implementation verification and lessons learned](SDF/IMPLEMENTATION-VERIFICATION-AND-LESSONS.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md), [Contracts](contracts/README.md), [0. FIRST LAW — the entire mechanism before any implementation detail](contracts/first-law.md), [4. Identity, exact source positions and deterministic equality](core/identity.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [Implementer's cookbook](docs/implementer-guide.md), [Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md), [JITK operational MCP template — target kits](docs/operational-mcp-template.md), [3.3 Source → common OKF record → Location / Relation / Proximity: executable examples](examples/source-mappings.md), [Python SDK — existing library](languages/python/README.md), [Rust — existing native components](languages/rust/README.md), [TypeScript SDK — contract entry point](languages/typescript/README.md), [Readers and parser mappings](readers/README.md), [3.2.2 Recovered native-to-common translation contract (mandatory; from working code and original research)](readers/native-to-common.md), [A2A working note — Paper II temporal computation and future SDF implementation](research/A2A-PAPER-II-TEMPORAL-IMPLEMENTATION.md), [Just-in-Time Knowledge II: Applying Intelligence with JITK](research/paper-2.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-046

**[0. FIRST LAW — the entire mechanism before any implementation detail](contracts/first-law.md)**

- Links to: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [3. One logical record: the representation contract](contracts/common-record.md), [13. Resonance — UKC/1 optional learned-use profile](docs/resonance.md)
- Linked from: [Knowledge Positions](README.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Contracts](contracts/README.md), [Implementer's cookbook](docs/implementer-guide.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-047

**[JITK SDF public MCP contract (1.3.0)](contracts/mcp-operations.md)**

- Links to: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Mandatory MCP operational conformance checklist (SDF-MCP-02)](conformance/mcp-operational-checklist.md), [8. Public SDK operations — required semantics, arbitrary language syntax](contracts/public-operations.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [JITK operational MCP template — target kits](docs/operational-mcp-template.md), [13. Resonance — UKC/1 optional learned-use profile](docs/resonance.md), [Retrieval is not an LLM-only operation. A human, script or application may invoke a supported lookup, traversal, ranking or count directly and receive structured results without any model inference. See \[LLM-independent retrieval in the JITK architecture guide\](../docs/jitk-architecture-and-ingestion.md#example-answering-without-an-llm).](methods/retrieval.md)
- Linked from: [Knowledge Positions](README.md), [Roadmap](ROADMAP.md), [Implementation verification and lessons learned](SDF/IMPLEMENTATION-VERIFICATION-AND-LESSONS.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md), [Contracts](contracts/README.md), [8. Public SDK operations — required semantics, arbitrary language syntax](contracts/public-operations.md), [Implementation and operational guidance](docs/README.md), [1. Purpose, sources of authority and normative language](docs/authority-and-evidence.md), [Implementer's cookbook](docs/implementer-guide.md), [Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md), [JITK operational MCP template — target kits](docs/operational-mcp-template.md), [Retrieval is not an LLM-only operation. A human, script or application may invoke a supported lookup, traversal, ranking or count directly and receive structured results without any model inference. See \[LLM-independent retrieval in the JITK architecture guide\](../docs/jitk-architecture-and-ingestion.md#example-answering-without-an-llm).](methods/retrieval.md), [A2A working note — Paper II temporal computation and future SDF implementation](research/A2A-PAPER-II-TEMPORAL-IMPLEMENTATION.md), [Just-in-Time Knowledge — Shared research bibliography (Papers I–III)](research/bibliography.md), [Ladybug JITK — Rust MCP conformance specification](research/ladybug/JITK-Ladybug-SDF-Conformance-Review.md), [Just-in-Time Knowledge II: Applying Intelligence with JITK](research/paper-2.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-048

**[Native ingestion contract — Parse → Emit](contracts/native-ingestion.md)**

- Links to: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Scanner-to-Neuron Connector validation checklist](conformance/scanner-emitter-checklist.md), [Implementer's cookbook](docs/implementer-guide.md), [Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md)
- Linked from: [Native ingestion — canonical boundary](ARCHITECTURE.md), [For deployments using native ingestion, document the actual Scanner, Neuron Connector and storage destination, including their installed locations, configuration and invocation. These are deployment details of the same \[Parse → Emit contract\](contracts/native-ingestion.md), not separate processing stages. The implementation inventory below describes the standalone Python library.](ENVIRONMENT.md), [Knowledge Positions](README.md), [For native ingestion, execute the Scanner with the appropriate Neuron Connector and destination, following the \[Parse → Emit contract\](contracts/native-ingestion.md). A successful native storage acknowledgement ends ingestion. The examples below describe direct library usage and historical host workflows, not mandatory stages of native ingestion.](RUNBOOK.md), [Implementation verification and lessons learned](SDF/IMPLEMENTATION-VERIFICATION-AND-LESSONS.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Scanner-to-Neuron Connector validation checklist](conformance/scanner-emitter-checklist.md), [Contracts](contracts/README.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [Implementer's cookbook](docs/implementer-guide.md), [Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md), [JITK operational MCP template — target kits](docs/operational-mcp-template.md), [A2A working note — Paper II temporal computation and future SDF implementation](research/A2A-PAPER-II-TEMPORAL-IMPLEMENTATION.md), [Historical Neuron Connector experiment — receive, map, emit](research/neuron-connector/README.md), [Just-in-Time Knowledge: Beyond the Context Window](research/paper.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-049

**[2. The three positions and the optional Resonance profile](contracts/positions.md)**

- Links to: [13. Resonance — UKC/1 optional learned-use profile](docs/resonance.md)
- Linked from: [Core Knowledge Vocabulary](CORE_VOCABULARY.md), [Contracts](contracts/README.md), [Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-050

**[8. Public SDK operations — required semantics, arbitrary language syntax](contracts/public-operations.md)**

- Links to: [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.5.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md), [JITK SDF public MCP contract (1.3.0)](contracts/mcp-operations.md), [Implementer's cookbook](docs/implementer-guide.md), [Retrieval is not an LLM-only operation. A human, script or application may invoke a supported lookup, traversal, ranking or count directly and receive structured results without any model inference. See \[LLM-independent retrieval in the JITK architecture guide\](../docs/jitk-architecture-and-ingestion.md#example-answering-without-an-llm).](methods/retrieval.md)
- Linked from: [Knowledge Positions](README.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [The Token-nomics of Agentic Orchestration](SDF/TOKEN-NOMICS-OF-AGENTIC-ORCHESTRATION.md), [SDK adapters — existing integrations](adapters/README.md), [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md), [Contracts](contracts/README.md), [JITK SDF public MCP contract (1.3.0)](contracts/mcp-operations.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [For the logical architecture rather than this implementation inventory, see \[Understanding JITK\](jitk-architecture-and-ingestion.md). Ordinary deterministic operations are usable without a generative LLM; optional host background integration is distinct from installed library functionality.](docs/component-and-capability-map.md), [Implementer's cookbook](docs/implementer-guide.md), [JITK operational MCP template — target kits](docs/operational-mcp-template.md), [Rust — existing native components](languages/rust/README.md), [TypeScript SDK — contract entry point](languages/typescript/README.md), [Methods](methods/README.md), [Retrieval is not an LLM-only operation. A human, script or application may invoke a supported lookup, traversal, ranking or count directly and receive structured results without any model inference. See \[LLM-independent retrieval in the JITK architecture guide\](../docs/jitk-architecture-and-ingestion.md#example-answering-without-an-llm).](methods/retrieval.md), [Ladybug JITK — Rust MCP conformance specification](research/ladybug/JITK-Ladybug-SDF-Conformance-Review.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-051

**[Core behavior](core/README.md)**

- Links to: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Agent contribution and progressive disclosure (non-normative profile)](core/agent-contribution.md), [4. Identity, exact source positions and deterministic equality](core/identity.md), [3.2.4 Existing location, evolution and recovery: selective behavior, not another ingestion phase](core/known-location-and-recovery.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [3.6 On-touch enrichment and cold reconstruction — essential operational example](core/on-touch-recovery.md), [5. Relationship rules and enrichment boundary](core/relations-and-enrichment.md), [Implementer's cookbook](docs/implementer-guide.md)
- Linked from: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md)

### node-052

**[Agent contribution and progressive disclosure (non-normative profile)](core/agent-contribution.md)**

- Links to: [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [Capture and contribution](research/omnigraph/skills/knowledge-positions-omnigraph/references/capture.md)
- Linked from: [Core behavior](core/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-053

**[4. Identity, exact source positions and deterministic equality](core/identity.md)**

- Links to: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [3. One logical record: the representation contract](contracts/common-record.md)
- Linked from: [Knowledge Positions](README.md), [Implementation verification and lessons learned](SDF/IMPLEMENTATION-VERIFICATION-AND-LESSONS.md), [3. One logical record: the representation contract](contracts/common-record.md), [Core behavior](core/README.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [For the logical architecture rather than this implementation inventory, see \[Understanding JITK\](jitk-architecture-and-ingestion.md). Ordinary deterministic operations are usable without a generative LLM; optional host background integration is distinct from installed library functionality.](docs/component-and-capability-map.md), [Implementer's cookbook](docs/implementer-guide.md), [Python SDK — existing library](languages/python/README.md), [TypeScript SDK — contract entry point](languages/typescript/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-054

**[3.2.4 Existing location, evolution and recovery: selective behavior, not another ingestion phase](core/known-location-and-recovery.md)**

- Links to: [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md)
- Linked from: [Core behavior](core/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-055

**[11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md)**

- Links to: [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.5.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [3. One logical record: the representation contract](contracts/common-record.md), [Native ingestion contract — Parse → Emit](contracts/native-ingestion.md), [8. Public SDK operations — required semantics, arbitrary language syntax](contracts/public-operations.md), [4. Identity, exact source positions and deterministic equality](core/identity.md), [3.6 On-touch enrichment and cold reconstruction — essential operational example](core/on-touch-recovery.md), [5. Relationship rules and enrichment boundary](core/relations-and-enrichment.md), [Implementer's cookbook](docs/implementer-guide.md), [13. Resonance — UKC/1 optional learned-use profile](docs/resonance.md), [Native deterministic enrichment and maintenance — executable SDF example](examples/native-lifecycle/README.md), [Methods](methods/README.md), [3.4 Same stored values, different algorithms — implementation crosswalk](methods/algorithm-crosswalk.md), [3.2.3 Recovered graph contract: ten algorithms, two additional operations, ten views](methods/graph-contract.md), [7. Proximity: useful even when imperfect; never blocking](methods/proximity.md), [Retrieval is not an LLM-only operation. A human, script or application may invoke a supported lookup, traversal, ranking or count directly and receive structured results without any model inference. See \[LLM-independent retrieval in the JITK architecture guide\](../docs/jitk-architecture-and-ingestion.md#example-answering-without-an-llm).](methods/retrieval.md), [Just-in-Time Knowledge: Beyond the Context Window](research/paper.md)
- Linked from: [Native ingestion — canonical boundary](ARCHITECTURE.md), [Core Knowledge Vocabulary](CORE_VOCABULARY.md), [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.3.md), [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.5.md), [Knowledge Graph Relationships: The Useful 80%](Knowledge_Graph_Relationships_and_Enrichment.md), [Precise location and access signals](LOCATION_ACCESS.md), [Knowledge Positions](README.md), [Roadmap](ROADMAP.md), [For native ingestion, execute the Scanner with the appropriate Neuron Connector and destination, following the \[Parse → Emit contract\](contracts/native-ingestion.md). A successful native storage acknowledgement ends ingestion. The examples below describe direct library usage and historical host workflows, not mandatory stages of native ingestion.](RUNBOOK.md), [Implementation verification and lessons learned](SDF/IMPLEMENTATION-VERIFICATION-AND-LESSONS.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [The Token-nomics of Agentic Orchestration](SDF/TOKEN-NOMICS-OF-AGENTIC-ORCHESTRATION.md), [Reconstructing Knowledge Positions in another language](SDF/examples/README.md), [Contracts](contracts/README.md), [3. One logical record: the representation contract](contracts/common-record.md), [JITK SDF public MCP contract (1.3.0)](contracts/mcp-operations.md), [Core behavior](core/README.md), [Agent contribution and progressive disclosure (non-normative profile)](core/agent-contribution.md), [3.2.4 Existing location, evolution and recovery: selective behavior, not another ingestion phase](core/known-location-and-recovery.md), [5. Relationship rules and enrichment boundary](core/relations-and-enrichment.md), [Implementer's cookbook](docs/implementer-guide.md), [Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md), [Orchestration using Just-in-Time Knowledge](docs/jitk-orchestration.md), [JITK operational MCP template — target kits](docs/operational-mcp-template.md), [Knowledge Positions](docs/python-library-guide.md), [13. Resonance — UKC/1 optional learned-use profile](docs/resonance.md), [Native deterministic enrichment and maintenance — executable SDF example](examples/native-lifecycle/README.md), [Rust — existing native components](languages/rust/README.md), [A2A working note — Paper II temporal computation and future SDF implementation](research/A2A-PAPER-II-TEMPORAL-IMPLEMENTATION.md), [Just-in-Time Knowledge — research manuscripts](research/README.md), [Just-in-Time Knowledge — Shared research bibliography (Papers I–III)](research/bibliography.md), [Just-in-Time Knowledge II: Applying Intelligence with JITK](research/paper-2.md), [Just-in-Time Knowledge III: Executing with JITK](research/paper-3.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-056

**[3.6 On-touch enrichment and cold reconstruction — essential operational example](core/on-touch-recovery.md)**

- Links to: —
- Linked from: [Core behavior](core/README.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-057

**[5. Relationship rules and enrichment boundary](core/relations-and-enrichment.md)**

- Links to: [Core Knowledge Vocabulary](CORE_VOCABULARY.md), [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.5.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md)
- Linked from: [3. One logical record: the representation contract](contracts/common-record.md), [Core behavior](core/README.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-058

**[Implementation and operational guidance](docs/README.md)**

- Links to: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Check your work](conformance/README.md), [JITK SDF public MCP contract (1.3.0)](contracts/mcp-operations.md), [Agent knowledge workflow — optional OmniGraph profile](docs/agent-knowledge-overview.md), [1. Purpose, sources of authority and normative language](docs/authority-and-evidence.md), [For the logical architecture rather than this implementation inventory, see \[Understanding JITK\](jitk-architecture-and-ingestion.md). Ordinary deterministic operations are usable without a generative LLM; optional host background integration is distinct from installed library functionality.](docs/component-and-capability-map.md), [Implementer's cookbook](docs/implementer-guide.md), [Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md), [Orchestration using Just-in-Time Knowledge](docs/jitk-orchestration.md), [JITK operational MCP template — target kits](docs/operational-mcp-template.md), [Knowledge Positions](docs/python-library-guide.md), [13. Resonance — UKC/1 optional learned-use profile](docs/resonance.md), [SDK reference use in an OmniGraph agent (non-normative)](docs/sdk-reference-usage.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)
- Linked from: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md)

### node-059

**[Agent knowledge workflow — optional OmniGraph profile](docs/agent-knowledge-overview.md)**

- Links to: —
- Linked from: [Implementation and operational guidance](docs/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-060

**[1. Purpose, sources of authority and normative language](docs/authority-and-evidence.md)**

- Links to: [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.5.md), [Knowledge Graph Relationships: The Useful 80%](Knowledge_Graph_Relationships_and_Enrichment.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Check your work](conformance/README.md), [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md), [JITK SDF public MCP contract (1.3.0)](contracts/mcp-operations.md), [Orchestration using Just-in-Time Knowledge](docs/jitk-orchestration.md), [Original GPS experiment: evidence and replay](research/EXPERIMENT.md), [Just-in-Time Knowledge: Beyond the Context Window](research/paper.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)
- Linked from: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md), [Implementation and operational guidance](docs/README.md), [JITK operational MCP template — target kits](docs/operational-mcp-template.md), [Ladybug JITK — Rust MCP conformance specification](research/ladybug/JITK-Ladybug-SDF-Conformance-Review.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-061

**[For the logical architecture rather than this implementation inventory, see \[Understanding JITK\](jitk-architecture-and-ingestion.md). Ordinary deterministic operations are usable without a generative LLM; optional host background integration is distinct from installed library functionality.](docs/component-and-capability-map.md)**

- Links to: [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md), [8. Public SDK operations — required semantics, arbitrary language syntax](contracts/public-operations.md), [4. Identity, exact source positions and deterministic equality](core/identity.md), [Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md), [JITK operational MCP template — target kits](docs/operational-mcp-template.md), [Rust — existing native components](languages/rust/README.md), [TypeScript SDK — contract entry point](languages/typescript/README.md), [3.2.2 Recovered native-to-common translation contract (mandatory; from working code and original research)](readers/native-to-common.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)
- Linked from: [For deployments using native ingestion, document the actual Scanner, Neuron Connector and storage destination, including their installed locations, configuration and invocation. These are deployment details of the same \[Parse → Emit contract\](contracts/native-ingestion.md), not separate processing stages. The implementation inventory below describes the standalone Python library.](ENVIRONMENT.md), [Knowledge Positions](README.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [SDK adapters — existing integrations](adapters/README.md), [Implementation and operational guidance](docs/README.md), [Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md), [Python SDK — existing library](languages/python/README.md), [Rust — existing native components](languages/rust/README.md), [TypeScript SDK — contract entry point](languages/typescript/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-062

**[Implementer's cookbook](docs/implementer-guide.md)**

- Links to: [Knowledge Positions](README.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [SDK adapters — existing integrations](adapters/README.md), [Mandatory installation and update contract (SDF-INSTALL-01)](conformance/install-update-checklist.md), [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md), [3. One logical record: the representation contract](contracts/common-record.md), [0. FIRST LAW — the entire mechanism before any implementation detail](contracts/first-law.md), [JITK SDF public MCP contract (1.3.0)](contracts/mcp-operations.md), [Native ingestion contract — Parse → Emit](contracts/native-ingestion.md), [8. Public SDK operations — required semantics, arbitrary language syntax](contracts/public-operations.md), [4. Identity, exact source positions and deterministic equality](core/identity.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [JITK operational MCP template — target kits](docs/operational-mcp-template.md), [13. Resonance — UKC/1 optional learned-use profile](docs/resonance.md), [Native deterministic enrichment and maintenance — executable SDF example](examples/native-lifecycle/README.md), [3.3 Source → common OKF record → Location / Relation / Proximity: executable examples](examples/source-mappings.md), [Methods](methods/README.md), [3.2.3 Recovered graph contract: ten algorithms, two additional operations, ten views](methods/graph-contract.md)
- Linked from: [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.3.md), [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.5.md), [Knowledge Positions](README.md), [Roadmap](ROADMAP.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Check your work](conformance/README.md), [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md), [Contracts](contracts/README.md), [3. One logical record: the representation contract](contracts/common-record.md), [Native ingestion contract — Parse → Emit](contracts/native-ingestion.md), [8. Public SDK operations — required semantics, arbitrary language syntax](contracts/public-operations.md), [Core behavior](core/README.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [Implementation and operational guidance](docs/README.md), [JITK operational MCP template — target kits](docs/operational-mcp-template.md), [Knowledge Positions](docs/python-library-guide.md), [Native deterministic enrichment and maintenance — executable SDF example](examples/native-lifecycle/README.md), [Implementations by language](languages/README.md), [Rust — existing native components](languages/rust/README.md), [Readers and parser mappings](readers/README.md), [Historical Neuron Connector experiment — receive, map, emit](research/neuron-connector/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-063

**[Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md)**

- Links to: [For deployments using native ingestion, document the actual Scanner, Neuron Connector and storage destination, including their installed locations, configuration and invocation. These are deployment details of the same \[Parse → Emit contract\](contracts/native-ingestion.md), not separate processing stages. The implementation inventory below describes the standalone Python library.](ENVIRONMENT.md), [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.5.md), [Knowledge Graph Relationships: The Useful 80%](Knowledge_Graph_Relationships_and_Enrichment.md), [Knowledge Positions](README.md), [For native ingestion, execute the Scanner with the appropriate Neuron Connector and destination, following the \[Parse → Emit contract\](contracts/native-ingestion.md). A successful native storage acknowledgement ends ingestion. The examples below describe direct library usage and historical host workflows, not mandatory stages of native ingestion.](RUNBOOK.md), [3. One logical record: the representation contract](contracts/common-record.md), [JITK SDF public MCP contract (1.3.0)](contracts/mcp-operations.md), [Native ingestion contract — Parse → Emit](contracts/native-ingestion.md), [2. The three positions and the optional Resonance profile](contracts/positions.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [For the logical architecture rather than this implementation inventory, see \[Understanding JITK\](jitk-architecture-and-ingestion.md). Ordinary deterministic operations are usable without a generative LLM; optional host background integration is distinct from installed library functionality.](docs/component-and-capability-map.md), [Retrieval is not an LLM-only operation. A human, script or application may invoke a supported lookup, traversal, ranking or count directly and receive structured results without any model inference. See \[LLM-independent retrieval in the JITK architecture guide\](../docs/jitk-architecture-and-ingestion.md#example-answering-without-an-llm).](methods/retrieval.md), [A2A working note — Paper II temporal computation and future SDF implementation](research/A2A-PAPER-II-TEMPORAL-IMPLEMENTATION.md), [Just-in-Time Knowledge: Beyond the Context Window](research/paper.md), [Just-in-Time Knowledge (JITK)](skills/jitk/SKILL.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)
- Linked from: [Native ingestion — canonical boundary](ARCHITECTURE.md), [For deployments using native ingestion, document the actual Scanner, Neuron Connector and storage destination, including their installed locations, configuration and invocation. These are deployment details of the same \[Parse → Emit contract\](contracts/native-ingestion.md), not separate processing stages. The implementation inventory below describes the standalone Python library.](ENVIRONMENT.md), [Mission](MISSION.md), [Knowledge Positions](README.md), [For native ingestion, execute the Scanner with the appropriate Neuron Connector and destination, following the \[Parse → Emit contract\](contracts/native-ingestion.md). A successful native storage acknowledgement ends ingestion. The examples below describe direct library usage and historical host workflows, not mandatory stages of native ingestion.](RUNBOOK.md), [Native ingestion contract — Parse → Emit](contracts/native-ingestion.md), [Implementation and operational guidance](docs/README.md), [For the logical architecture rather than this implementation inventory, see \[Understanding JITK\](jitk-architecture-and-ingestion.md). Ordinary deterministic operations are usable without a generative LLM; optional host background integration is distinct from installed library functionality.](docs/component-and-capability-map.md), [Retrieval is not an LLM-only operation. A human, script or application may invoke a supported lookup, traversal, ranking or count directly and receive structured results without any model inference. See \[LLM-independent retrieval in the JITK architecture guide\](../docs/jitk-architecture-and-ingestion.md#example-answering-without-an-llm).](methods/retrieval.md), [A2A working note — Paper II temporal computation and future SDF implementation](research/A2A-PAPER-II-TEMPORAL-IMPLEMENTATION.md), [Just-in-Time Knowledge: Beyond the Context Window](research/paper.md)

### node-064

**[Orchestration using Just-in-Time Knowledge](docs/jitk-orchestration.md)**

- Links to: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [JITK operational MCP template — target kits](docs/operational-mcp-template.md), [Retrieval is not an LLM-only operation. A human, script or application may invoke a supported lookup, traversal, ranking or count directly and receive structured results without any model inference. See \[LLM-independent retrieval in the JITK architecture guide\](../docs/jitk-architecture-and-ingestion.md#example-answering-without-an-llm).](methods/retrieval.md), [Just-in-Time Knowledge III: Executing with JITK](research/paper-3.md)
- Linked from: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Implementation and operational guidance](docs/README.md), [1. Purpose, sources of authority and normative language](docs/authority-and-evidence.md), [Ladybug JITK — Rust MCP conformance specification](research/ladybug/JITK-Ladybug-SDF-Conformance-Review.md)

### node-065

**[JITK operational MCP template — target kits](docs/operational-mcp-template.md)**

- Links to: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [3. One logical record: the representation contract](contracts/common-record.md), [JITK SDF public MCP contract (1.3.0)](contracts/mcp-operations.md), [Native ingestion contract — Parse → Emit](contracts/native-ingestion.md), [8. Public SDK operations — required semantics, arbitrary language syntax](contracts/public-operations.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [1. Purpose, sources of authority and normative language](docs/authority-and-evidence.md), [Implementer's cookbook](docs/implementer-guide.md), [13. Resonance — UKC/1 optional learned-use profile](docs/resonance.md), [Rust — existing native components](languages/rust/README.md)
- Linked from: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [JITK SDF public MCP contract (1.3.0)](contracts/mcp-operations.md), [Implementation and operational guidance](docs/README.md), [For the logical architecture rather than this implementation inventory, see \[Understanding JITK\](jitk-architecture-and-ingestion.md). Ordinary deterministic operations are usable without a generative LLM; optional host background integration is distinct from installed library functionality.](docs/component-and-capability-map.md), [Implementer's cookbook](docs/implementer-guide.md), [Orchestration using Just-in-Time Knowledge](docs/jitk-orchestration.md)

### node-066

**[Knowledge Positions](docs/python-library-guide.md)**

- Links to: [Native ingestion — canonical boundary](ARCHITECTURE.md), [Attribution](ATTRIBUTION.md), [Backlog](BACKLOG.md), [Contributing](CONTRIBUTING.md), [Core Knowledge Vocabulary](CORE_VOCABULARY.md), [For deployments using native ingestion, document the actual Scanner, Neuron Connector and storage destination, including their installed locations, configuration and invocation. These are deployment details of the same \[Parse → Emit contract\](contracts/native-ingestion.md), not separate processing stages. The implementation inventory below describes the standalone Python library.](ENVIRONMENT.md), [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.3.md), [Knowledge Graph Relationships: The Useful 80%](Knowledge_Graph_Relationships_and_Enrichment.md), [Precise location and access signals](LOCATION_ACCESS.md), [Mission](MISSION.md), [Knowledge Positions](README.md), [Roadmap](ROADMAP.md), [For native ingestion, execute the Scanner with the appropriate Neuron Connector and destination, following the \[Parse → Emit contract\](contracts/native-ingestion.md). A successful native storage acknowledgement ends ingestion. The examples below describe direct library usage and historical host workflows, not mandatory stages of native ingestion.](RUNBOOK.md), [Agent reference — Knowledge Positions library](agent.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [Implementer's cookbook](docs/implementer-guide.md), [GPS experiment: cold-context retrieval](examples/gps/README.md), [Section-addressed JIT Knowledge — alpha](research/alpha/README.md), [Just-in-Time Knowledge: Beyond the Context Window](research/paper.md)
- Linked from: [Native ingestion — canonical boundary](ARCHITECTURE.md), [Core Knowledge Vocabulary](CORE_VOCABULARY.md), [Knowledge Positions](README.md), [Implementation and operational guidance](docs/README.md)

### node-067

**[13. Resonance — UKC/1 optional learned-use profile](docs/resonance.md)**

- Links to: [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.5.md), [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md)
- Linked from: [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.3.md), [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.5.md), [Knowledge Positions](README.md), [Implementation verification and lessons learned](SDF/IMPLEMENTATION-VERIFICATION-AND-LESSONS.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Check your work](conformance/README.md), [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md), [3. One logical record: the representation contract](contracts/common-record.md), [0. FIRST LAW — the entire mechanism before any implementation detail](contracts/first-law.md), [JITK SDF public MCP contract (1.3.0)](contracts/mcp-operations.md), [2. The three positions and the optional Resonance profile](contracts/positions.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [Implementation and operational guidance](docs/README.md), [Implementer's cookbook](docs/implementer-guide.md), [JITK operational MCP template — target kits](docs/operational-mcp-template.md), [Native deterministic enrichment and maintenance — executable SDF example](examples/native-lifecycle/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-068

**[SDK reference use in an OmniGraph agent (non-normative)](docs/sdk-reference-usage.md)**

- Links to: [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)
- Linked from: [Implementation and operational guidance](docs/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-069

**[Knowledge Positions examples and expected results](examples/README.md)**

- Links to: [3.5 Executed characterization — seven real inputs and one shared record per source](conformance/characterization.md), [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md), [GPS experiment: cold-context retrieval](examples/gps/README.md), [Native deterministic enrichment and maintenance — executable SDF example](examples/native-lifecycle/README.md), [3.3 Source → common OKF record → Location / Relation / Proximity: executable examples](examples/source-mappings.md), [3.4 Same stored values, different algorithms — implementation crosswalk](methods/algorithm-crosswalk.md), [3.2.1 Parser fidelity is mandatory: raw input → native parser output → copied OKF values](readers/native-parser-fidelity.md), [3.2.2 Recovered native-to-common translation contract (mandatory; from working code and original research)](readers/native-to-common.md), [Original GPS experiment: evidence and replay](research/EXPERIMENT.md)
- Linked from: [Knowledge Positions](README.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-070

**[GPS experiment: cold-context retrieval](examples/gps/README.md)**

- Links to: [Coverage, evidence and warnings](COVERAGE.md)
- Linked from: [Coverage, evidence and warnings](COVERAGE.md), [Knowledge Positions](README.md), [For native ingestion, execute the Scanner with the appropriate Neuron Connector and destination, following the \[Parse → Emit contract\](contracts/native-ingestion.md). A successful native storage acknowledgement ends ingestion. The examples below describe direct library usage and historical host workflows, not mandatory stages of native ingestion.](RUNBOOK.md), [Knowledge Positions](docs/python-library-guide.md), [Knowledge Positions examples and expected results](examples/README.md), [Original GPS experiment: evidence and replay](research/EXPERIMENT.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-071

**[Native deterministic enrichment and maintenance — executable SDF example](examples/native-lifecycle/README.md)**

- Links to: [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [Implementer's cookbook](docs/implementer-guide.md), [13. Resonance — UKC/1 optional learned-use profile](docs/resonance.md)
- Linked from: [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.5.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [Implementer's cookbook](docs/implementer-guide.md), [Knowledge Positions examples and expected results](examples/README.md)

### node-072

**[3.3 Source → common OKF record → Location / Relation / Proximity: executable examples](examples/source-mappings.md)**

- Links to: [3. One logical record: the representation contract](contracts/common-record.md)
- Linked from: [Knowledge Positions](README.md), [Implementer's cookbook](docs/implementer-guide.md), [Knowledge Positions examples and expected results](examples/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-073

**[Implementations by language](languages/README.md)**

- Links to: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Implementer's cookbook](docs/implementer-guide.md), [Python SDK — existing library](languages/python/README.md), [Rust — existing native components](languages/rust/README.md), [TypeScript SDK — contract entry point](languages/typescript/README.md)
- Linked from: —

### node-074

**[Python SDK — existing library](languages/python/README.md)**

- Links to: [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md), [3. One logical record: the representation contract](contracts/common-record.md), [4. Identity, exact source positions and deterministic equality](core/identity.md), [For the logical architecture rather than this implementation inventory, see \[Understanding JITK\](jitk-architecture-and-ingestion.md). Ordinary deterministic operations are usable without a generative LLM; optional host background integration is distinct from installed library functionality.](docs/component-and-capability-map.md)
- Linked from: [Knowledge Positions](README.md), [Implementations by language](languages/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-075

**[Rust — existing native components](languages/rust/README.md)**

- Links to: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md), [Independent SDF improvement review](conformance/sdf-independent-review.md), [3. One logical record: the representation contract](contracts/common-record.md), [8. Public SDK operations — required semantics, arbitrary language syntax](contracts/public-operations.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [For the logical architecture rather than this implementation inventory, see \[Understanding JITK\](jitk-architecture-and-ingestion.md). Ordinary deterministic operations are usable without a generative LLM; optional host background integration is distinct from installed library functionality.](docs/component-and-capability-map.md), [Implementer's cookbook](docs/implementer-guide.md)
- Linked from: [For deployments using native ingestion, document the actual Scanner, Neuron Connector and storage destination, including their installed locations, configuration and invocation. These are deployment details of the same \[Parse → Emit contract\](contracts/native-ingestion.md), not separate processing stages. The implementation inventory below describes the standalone Python library.](ENVIRONMENT.md), [Knowledge Positions](README.md), [JITK Release 1 — first usable engineering release](RELEASE-1.md), [For native ingestion, execute the Scanner with the appropriate Neuron Connector and destination, following the \[Parse → Emit contract\](contracts/native-ingestion.md). A successful native storage acknowledgement ends ingestion. The examples below describe direct library usage and historical host workflows, not mandatory stages of native ingestion.](RUNBOOK.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [SDK adapters — existing integrations](adapters/README.md), [For the logical architecture rather than this implementation inventory, see \[Understanding JITK\](jitk-architecture-and-ingestion.md). Ordinary deterministic operations are usable without a generative LLM; optional host background integration is distinct from installed library functionality.](docs/component-and-capability-map.md), [JITK operational MCP template — target kits](docs/operational-mcp-template.md), [Implementations by language](languages/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-076

**[Universal native extractor](languages/rust/extractor/README.md)**

- Links to: [Ladybug JITK — current runbook](research/ladybug/RUNBOOK.md)
- Linked from: —

### node-077

**[Native output serialization](languages/rust/serialization/README.md)**

- Links to: —
- Linked from: —

### node-078

**[TypeScript SDK — contract entry point](languages/typescript/README.md)**

- Links to: [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md), [3. One logical record: the representation contract](contracts/common-record.md), [8. Public SDK operations — required semantics, arbitrary language syntax](contracts/public-operations.md), [4. Identity, exact source positions and deterministic equality](core/identity.md), [For the logical architecture rather than this implementation inventory, see \[Understanding JITK\](jitk-architecture-and-ingestion.md). Ordinary deterministic operations are usable without a generative LLM; optional host background integration is distinct from installed library functionality.](docs/component-and-capability-map.md)
- Linked from: [Knowledge Positions](README.md), [For the logical architecture rather than this implementation inventory, see \[Understanding JITK\](jitk-architecture-and-ingestion.md). Ordinary deterministic operations are usable without a generative LLM; optional host background integration is distinct from installed library functionality.](docs/component-and-capability-map.md), [Implementations by language](languages/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-079

**[Methods](methods/README.md)**

- Links to: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md), [8. Public SDK operations — required semantics, arbitrary language syntax](contracts/public-operations.md), [Agent capability selection and composable traversal (non-normative profile)](methods/agent-capabilities.md), [Agent knowledge-access decisions (non-normative profile)](methods/agent-knowledge-access.md), [3.4 Same stored values, different algorithms — implementation crosswalk](methods/algorithm-crosswalk.md), [3.2.3 Recovered graph contract: ten algorithms, two additional operations, ten views](methods/graph-contract.md), [OmniGraph-first discovery policy (non-normative profile)](methods/local-discovery-priority.md), [7. Proximity: useful even when imperfect; never blocking](methods/proximity.md), [Retrieval is not an LLM-only operation. A human, script or application may invoke a supported lookup, traversal, ranking or count directly and receive structured results without any model inference. See \[LLM-independent retrieval in the JITK architecture guide\](../docs/jitk-architecture-and-ingestion.md#example-answering-without-an-llm).](methods/retrieval.md)
- Linked from: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [Implementer's cookbook](docs/implementer-guide.md)

### node-080

**[Agent capability selection and composable traversal (non-normative profile)](methods/agent-capabilities.md)**

- Links to: [Mandatory MCP operational conformance checklist (SDF-MCP-02)](conformance/mcp-operational-checklist.md)
- Linked from: [Methods](methods/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-081

**[Agent knowledge-access decisions (non-normative profile)](methods/agent-knowledge-access.md)**

- Links to: —
- Linked from: [Methods](methods/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-082

**[3.4 Same stored values, different algorithms — implementation crosswalk](methods/algorithm-crosswalk.md)**

- Links to: —
- Linked from: [Knowledge Positions](README.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [Knowledge Positions examples and expected results](examples/README.md), [Methods](methods/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-083

**[3.2.3 Recovered graph contract: ten algorithms, two additional operations, ten views](methods/graph-contract.md)**

- Links to: —
- Linked from: [Core Knowledge Vocabulary](CORE_VOCABULARY.md), [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.3.md), [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.5.md), [Check your work](conformance/README.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [Implementer's cookbook](docs/implementer-guide.md), [Methods](methods/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-084

**[OmniGraph-first discovery policy (non-normative profile)](methods/local-discovery-priority.md)**

- Links to: —
- Linked from: [Methods](methods/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-085

**[7. Proximity: useful even when imperfect; never blocking](methods/proximity.md)**

- Links to: —
- Linked from: [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [Methods](methods/README.md), [A2A working note — Paper II temporal computation and future SDF implementation](research/A2A-PAPER-II-TEMPORAL-IMPLEMENTATION.md), [Just-in-Time Knowledge — Shared research bibliography (Papers I–III)](research/bibliography.md), [Just-in-Time Knowledge II: Applying Intelligence with JITK](research/paper-2.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-086

**[Retrieval is not an LLM-only operation. A human, script or application may invoke a supported lookup, traversal, ranking or count directly and receive structured results without any model inference. See \[LLM-independent retrieval in the JITK architecture guide\](../docs/jitk-architecture-and-ingestion.md#example-answering-without-an-llm).](methods/retrieval.md)**

- Links to: [Mandatory MCP operational conformance checklist (SDF-MCP-02)](conformance/mcp-operational-checklist.md), [JITK SDF public MCP contract (1.3.0)](contracts/mcp-operations.md), [8. Public SDK operations — required semantics, arbitrary language syntax](contracts/public-operations.md), [Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md)
- Linked from: [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.5.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [The Token-nomics of Agentic Orchestration](SDF/TOKEN-NOMICS-OF-AGENTIC-ORCHESTRATION.md), [JITK SDF public MCP contract (1.3.0)](contracts/mcp-operations.md), [8. Public SDK operations — required semantics, arbitrary language syntax](contracts/public-operations.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md), [Orchestration using Just-in-Time Knowledge](docs/jitk-orchestration.md), [Methods](methods/README.md), [A2A working note — Paper II temporal computation and future SDF implementation](research/A2A-PAPER-II-TEMPORAL-IMPLEMENTATION.md), [Just-in-Time Knowledge — Shared research bibliography (Papers I–III)](research/bibliography.md), [Exploratory Bayesian quadrant experiment — December 11, 2026](research/experiments/orchestration-quadrants/README.md), [Just-in-Time Knowledge II: Applying Intelligence with JITK](research/paper-2.md), [Just-in-Time Knowledge III: Executing with JITK](research/paper-3.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-087

**[The paper](paper/README.md)**

- Links to: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Reconstructing Knowledge Positions in another language](SDF/examples/README.md), [Just-in-Time Knowledge: Beyond the Context Window](research/paper.md)
- Linked from: [Reconstructing Knowledge Positions in another language](SDF/examples/README.md)

### node-088

**[Readers and parser mappings](readers/README.md)**

- Links to: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [3. One logical record: the representation contract](contracts/common-record.md), [Implementer's cookbook](docs/implementer-guide.md), [3.2.1 Parser fidelity is mandatory: raw input → native parser output → copied OKF values](readers/native-parser-fidelity.md), [3.2.2 Recovered native-to-common translation contract (mandatory; from working code and original research)](readers/native-to-common.md), [6. Deterministic source acquisition and adapters](readers/source-adapters.md)
- Linked from: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md)

### node-089

**[3.2.1 Parser fidelity is mandatory: raw input → native parser output → copied OKF values](readers/native-parser-fidelity.md)**

- Links to: —
- Linked from: [Knowledge Positions](README.md), [Check your work](conformance/README.md), [Knowledge Positions examples and expected results](examples/README.md), [Readers and parser mappings](readers/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-090

**[3.2.2 Recovered native-to-common translation contract (mandatory; from working code and original research)](readers/native-to-common.md)**

- Links to: [3. One logical record: the representation contract](contracts/common-record.md)
- Linked from: [Knowledge Positions](README.md), [3. One logical record: the representation contract](contracts/common-record.md), [For the logical architecture rather than this implementation inventory, see \[Understanding JITK\](jitk-architecture-and-ingestion.md). Ordinary deterministic operations are usable without a generative LLM; optional host background integration is distinct from installed library functionality.](docs/component-and-capability-map.md), [Knowledge Positions examples and expected results](examples/README.md), [Readers and parser mappings](readers/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-091

**[6. Deterministic source acquisition and adapters](readers/source-adapters.md)**

- Links to: —
- Linked from: [Knowledge Positions](README.md), [SDK adapters — existing integrations](adapters/README.md), [Readers and parser mappings](readers/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-092

**[A2A working note — Paper II temporal computation and future SDF implementation](research/A2A-PAPER-II-TEMPORAL-IMPLEMENTATION.md)**

- Links to: [Coverage, evidence and warnings](COVERAGE.md), [Knowledge Positions](README.md), [Roadmap](ROADMAP.md), [Implementation verification and lessons learned](SDF/IMPLEMENTATION-VERIFICATION-AND-LESSONS.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [3. One logical record: the representation contract](contracts/common-record.md), [JITK SDF public MCP contract (1.3.0)](contracts/mcp-operations.md), [Native ingestion contract — Parse → Emit](contracts/native-ingestion.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md), [7. Proximity: useful even when imperfect; never blocking](methods/proximity.md), [Retrieval is not an LLM-only operation. A human, script or application may invoke a supported lookup, traversal, ranking or count directly and receive structured results without any model inference. See \[LLM-independent retrieval in the JITK architecture guide\](../docs/jitk-architecture-and-ingestion.md#example-answering-without-an-llm).](methods/retrieval.md), [Just-in-Time Knowledge II: Applying Intelligence with JITK](research/paper-2.md)
- Linked from: [Coverage, evidence and warnings](COVERAGE.md), [Knowledge Positions](README.md), [Roadmap](ROADMAP.md), [Implementation verification and lessons learned](SDF/IMPLEMENTATION-VERIFICATION-AND-LESSONS.md), [Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md), [Just-in-Time Knowledge II: Applying Intelligence with JITK](research/paper-2.md)

### node-093

**[Architecture in motion — companion to the research paper](research/ARCHITECTURE_VIEWS.md)**

- Links to: [Precise location and access signals](LOCATION_ACCESS.md)
- Linked from: [Just-in-Time Knowledge — research manuscripts](research/README.md), [Just-in-Time Knowledge: Beyond the Context Window](research/paper.md)

### node-094

**[Original GPS experiment: evidence and replay](research/EXPERIMENT.md)**

- Links to: [GPS experiment: cold-context retrieval](examples/gps/README.md)
- Linked from: [Knowledge Positions](README.md), [1. Purpose, sources of authority and normative language](docs/authority-and-evidence.md), [Knowledge Positions examples and expected results](examples/README.md), [Just-in-Time Knowledge — research manuscripts](research/README.md), [Just-in-Time Knowledge: Beyond the Context Window](research/paper.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-095

**[Applied lesson — mission-aware intellectual partnership](research/LESSON-MISSION-AWARE-INTELLECTUAL-PARTNERSHIP.md)**

- Links to: —
- Linked from: —

### node-096

**[Research observation — Evidence convergence and exploratory divergence](research/OBSERVATION-EVIDENCE-CONVERGENCE-AND-EXPLORATORY-DIVERGENCE.md)**

- Links to: —
- Linked from: [Roadmap](ROADMAP.md), [Just-in-Time Knowledge — research manuscripts](research/README.md)

### node-097

**[Just-in-Time Knowledge — research manuscripts](research/README.md)**

- Links to: [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.5.md), [Knowledge Positions](README.md), [For native ingestion, execute the Scanner with the appropriate Neuron Connector and destination, following the \[Parse → Emit contract\](contracts/native-ingestion.md). A successful native storage acknowledgement ends ingestion. The examples below describe direct library usage and historical host workflows, not mandatory stages of native ingestion.](RUNBOOK.md), [The Token-nomics of Agentic Orchestration](SDF/TOKEN-NOMICS-OF-AGENTIC-ORCHESTRATION.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [Architecture in motion — companion to the research paper](research/ARCHITECTURE_VIEWS.md), [Original GPS experiment: evidence and replay](research/EXPERIMENT.md), [Research observation — Evidence convergence and exploratory divergence](research/OBSERVATION-EVIDENCE-CONVERGENCE-AND-EXPLORATORY-DIVERGENCE.md), [Section-addressed JIT Knowledge — alpha](research/alpha/README.md), [Just-in-Time Knowledge — Shared research bibliography (Papers I–III)](research/bibliography.md), [Just-in-Time Knowledge II: Applying Intelligence with JITK](research/paper-2.md), [Just-in-Time Knowledge III: Executing with JITK](research/paper-3.md), [Just-in-Time Knowledge: Beyond the Context Window](research/paper.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)
- Linked from: [Knowledge Positions](README.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md)

### node-098

**[Section-addressed JIT Knowledge — alpha](research/alpha/README.md)**

- Links to: [Precise location and access signals](LOCATION_ACCESS.md)
- Linked from: [Precise location and access signals](LOCATION_ACCESS.md), [Knowledge Positions](docs/python-library-guide.md), [Just-in-Time Knowledge — research manuscripts](research/README.md)

### node-099

**[Alpha evidence — two real manuscript excerpts](research/alpha/example/SUMMARY.md)**

- Links to: [14. Getting started: from an empty graph to working knowledge \[EKC:27\]](research/alpha/example/okf/EKC-27.md), [15. Execution-boundary capture: persistence cannot be an optional thought \[EKC:28\]](research/alpha/example/okf/EKC-28.md), [14. Getting started: from an empty graph to working knowledge \[EKC:27\]](research/alpha/fixture/paper.md)
- Linked from: —

### node-100

**[14. Getting started: from an empty graph to working knowledge \[EKC:27\]](research/alpha/example/okf/EKC-27.md)**

- Links to: —
- Linked from: [Alpha evidence — two real manuscript excerpts](research/alpha/example/SUMMARY.md), [15. Execution-boundary capture: persistence cannot be an optional thought \[EKC:28\]](research/alpha/example/okf/EKC-28.md)

### node-101

**[15. Execution-boundary capture: persistence cannot be an optional thought \[EKC:28\]](research/alpha/example/okf/EKC-28.md)**

- Links to: [14. Getting started: from an empty graph to working knowledge \[EKC:27\]](research/alpha/example/okf/EKC-27.md)
- Linked from: [Alpha evidence — two real manuscript excerpts](research/alpha/example/SUMMARY.md)

### node-102

**[14. Getting started: from an empty graph to working knowledge \[EKC:27\]](research/alpha/fixture/paper.md)**

- Links to: —
- Linked from: [Alpha evidence — two real manuscript excerpts](research/alpha/example/SUMMARY.md)

### node-103

**[Just-in-Time Knowledge — Shared research bibliography (Papers I–III)](research/bibliography.md)**

- Links to: [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.3.md), [Knowledge Graph Relationships: The Useful 80%](Knowledge_Graph_Relationships_and_Enrichment.md), [Mission](MISSION.md), [Knowledge Positions](README.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [JITK SDF public MCP contract (1.3.0)](contracts/mcp-operations.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [7. Proximity: useful even when imperfect; never blocking](methods/proximity.md), [Retrieval is not an LLM-only operation. A human, script or application may invoke a supported lookup, traversal, ranking or count directly and receive structured results without any model inference. See \[LLM-independent retrieval in the JITK architecture guide\](../docs/jitk-architecture-and-ingestion.md#example-answering-without-an-llm).](methods/retrieval.md), [Just-in-Time Knowledge: Beyond the Context Window](research/paper.md)
- Linked from: [Just-in-Time Knowledge — research manuscripts](research/README.md), [Just-in-Time Knowledge II: Applying Intelligence with JITK](research/paper-2.md), [Just-in-Time Knowledge III: Executing with JITK](research/paper-3.md)

### node-104

**[ClickHouse JITK](research/clickhouse/README.md)**

- Links to: [ClickHouse JITK runbook](research/clickhouse/RUNBOOK.md)
- Linked from: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md)

### node-105

**[ClickHouse JITK runbook](research/clickhouse/RUNBOOK.md)**

- Links to: —
- Linked from: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [ClickHouse JITK](research/clickhouse/README.md)

### node-106

**[Exploratory Bayesian quadrant experiment — December 11, 2026](research/experiments/orchestration-quadrants/README.md)**

- Links to: [Retrieval is not an LLM-only operation. A human, script or application may invoke a supported lookup, traversal, ranking or count directly and receive structured results without any model inference. See \[LLM-independent retrieval in the JITK architecture guide\](../docs/jitk-architecture-and-ingestion.md#example-answering-without-an-llm).](methods/retrieval.md)
- Linked from: [The Token-nomics of Agentic Orchestration](SDF/TOKEN-NOMICS-OF-AGENTIC-ORCHESTRATION.md), [Just-in-Time Knowledge III: Executing with JITK](research/paper-3.md)

### node-107

**[GraphRAG JITK](research/graphrag/README.md)**

- Links to: [GraphRAG JITK runbook](research/graphrag/RUNBOOK.md)
- Linked from: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md)

### node-108

**[GraphRAG JITK runbook](research/graphrag/RUNBOOK.md)**

- Links to: —
- Linked from: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [GraphRAG JITK](research/graphrag/README.md)

### node-109

**[Composite discovery — owner request reconciliation, 2026-12-11](research/ladybug/COMPOSITE-DISCOVERY-ACCEPTANCE.md)**

- Links to: [Ladybug — lessons learned and applied](research/ladybug/LESSONS-LEARNED-AND-APPLIED.md), [MCP operational acceptance — native skills](research/ladybug/MCP-ACCEPTANCE.md)
- Linked from: —

### node-110

**[Ladybug JITK — Rust MCP conformance specification](research/ladybug/JITK-Ladybug-SDF-Conformance-Review.md)**

- Links to: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Phase 2 — Native specialization checklist](conformance/phase-2-specialization-checklist.md), [JITK SDF public MCP contract (1.3.0)](contracts/mcp-operations.md), [8. Public SDK operations — required semantics, arbitrary language syntax](contracts/public-operations.md), [1. Purpose, sources of authority and normative language](docs/authority-and-evidence.md), [Orchestration using Just-in-Time Knowledge](docs/jitk-orchestration.md), [Ladybug — lessons learned and applied](research/ladybug/LESSONS-LEARNED-AND-APPLIED.md), [Ladybug JITK — current runbook](research/ladybug/RUNBOOK.md)
- Linked from: —

### node-111

**[Ladybug — lessons learned and applied](research/ladybug/LESSONS-LEARNED-AND-APPLIED.md)**

- Links to: [JITK Release 1 — first usable engineering release](RELEASE-1.md), [Implementation verification and lessons learned](SDF/IMPLEMENTATION-VERIFICATION-AND-LESSONS.md), [Mandatory installation and update contract (SDF-INSTALL-01)](conformance/install-update-checklist.md), [MCP operational acceptance — native skills](research/ladybug/MCP-ACCEPTANCE.md), [Ladybug JITK](research/ladybug/README.md), [Ladybug JITK — current runbook](research/ladybug/RUNBOOK.md), [Independent red-team overview](research/ladybug/red-team-overview.md), [Use Ladybug JITK](research/ladybug/skills/jitk-ladybug/SKILL.md)
- Linked from: [JITK Release 1 — first usable engineering release](RELEASE-1.md), [Roadmap](ROADMAP.md), [Implementation verification and lessons learned](SDF/IMPLEMENTATION-VERIFICATION-AND-LESSONS.md), [Composite discovery — owner request reconciliation, 2026-12-11](research/ladybug/COMPOSITE-DISCOVERY-ACCEPTANCE.md), [Ladybug JITK — Rust MCP conformance specification](research/ladybug/JITK-Ladybug-SDF-Conformance-Review.md), [MCP operational acceptance — native skills](research/ladybug/MCP-ACCEPTANCE.md), [Release team — Ladybug 0.6.31 scoped concurrency correction](research/ladybug/ORT_REPORT.md), [Ladybug JITK](research/ladybug/README.md), [Ladybug JITK — current runbook](research/ladybug/RUNBOOK.md), [Independent red-team overview](research/ladybug/red-team-overview.md)

### node-112

**[MCP operational acceptance — native skills](research/ladybug/MCP-ACCEPTANCE.md)**

- Links to: [Reusable MCP red-team personas](conformance/mcp-test-personas.md), [Ladybug — lessons learned and applied](research/ladybug/LESSONS-LEARNED-AND-APPLIED.md), [Release team — Ladybug 0.6.31 scoped concurrency correction](research/ladybug/ORT_REPORT.md), [Ladybug JITK — current runbook](research/ladybug/RUNBOOK.md)
- Linked from: [Knowledge Positions](README.md), [JITK Release 1 — first usable engineering release](RELEASE-1.md), [Roadmap](ROADMAP.md), [Implementation verification and lessons learned](SDF/IMPLEMENTATION-VERIFICATION-AND-LESSONS.md), [Composite discovery — owner request reconciliation, 2026-12-11](research/ladybug/COMPOSITE-DISCOVERY-ACCEPTANCE.md), [Ladybug — lessons learned and applied](research/ladybug/LESSONS-LEARNED-AND-APPLIED.md), [Release team — Ladybug 0.6.31 scoped concurrency correction](research/ladybug/ORT_REPORT.md), [Ladybug JITK](research/ladybug/README.md), [Independent red-team overview](research/ladybug/red-team-overview.md), [Just-in-Time Knowledge: Beyond the Context Window](research/paper.md)

### node-113

**[Release team — Ladybug 0.6.31 scoped concurrency correction](research/ladybug/ORT_REPORT.md)**

- Links to: [JITK Release 1 — first usable engineering release](RELEASE-1.md), [Ladybug — lessons learned and applied](research/ladybug/LESSONS-LEARNED-AND-APPLIED.md), [MCP operational acceptance — native skills](research/ladybug/MCP-ACCEPTANCE.md)
- Linked from: [JITK Release 1 — first usable engineering release](RELEASE-1.md), [MCP operational acceptance — native skills](research/ladybug/MCP-ACCEPTANCE.md), [Ladybug JITK](research/ladybug/README.md), [Ladybug JITK — current runbook](research/ladybug/RUNBOOK.md)

### node-114

**[Ladybug JITK](research/ladybug/README.md)**

- Links to: [JITK Release 1 — first usable engineering release](RELEASE-1.md), [Roadmap](ROADMAP.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Ladybug — lessons learned and applied](research/ladybug/LESSONS-LEARNED-AND-APPLIED.md), [MCP operational acceptance — native skills](research/ladybug/MCP-ACCEPTANCE.md), [Release team — Ladybug 0.6.31 scoped concurrency correction](research/ladybug/ORT_REPORT.md), [Ladybug JITK — current runbook](research/ladybug/RUNBOOK.md), [Use Ladybug JITK](research/ladybug/skills/jitk-ladybug/SKILL.md), [Just-in-Time Knowledge (JITK)](skills/jitk/SKILL.md)
- Linked from: [Knowledge Positions](README.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Ladybug — lessons learned and applied](research/ladybug/LESSONS-LEARNED-AND-APPLIED.md)

### node-115

**[Opus handoff — resumable native Ladybug database rebuild](research/ladybug/REBUILD-RECOVERY-HANDOFF.md)**

- Links to: —
- Linked from: —

### node-116

**[Ladybug JITK — current runbook](research/ladybug/RUNBOOK.md)**

- Links to: [JITK Release 1 — first usable engineering release](RELEASE-1.md), [Ladybug — lessons learned and applied](research/ladybug/LESSONS-LEARNED-AND-APPLIED.md), [Release team — Ladybug 0.6.31 scoped concurrency correction](research/ladybug/ORT_REPORT.md), [Use Ladybug JITK](research/ladybug/skills/jitk-ladybug/SKILL.md), [Just-in-Time Knowledge (JITK)](skills/jitk/SKILL.md)
- Linked from: [For deployments using native ingestion, document the actual Scanner, Neuron Connector and storage destination, including their installed locations, configuration and invocation. These are deployment details of the same \[Parse → Emit contract\](contracts/native-ingestion.md), not separate processing stages. The implementation inventory below describes the standalone Python library.](ENVIRONMENT.md), [Knowledge Positions](README.md), [JITK Release 1 — first usable engineering release](RELEASE-1.md), [Roadmap](ROADMAP.md), [For native ingestion, execute the Scanner with the appropriate Neuron Connector and destination, following the \[Parse → Emit contract\](contracts/native-ingestion.md). A successful native storage acknowledgement ends ingestion. The examples below describe direct library usage and historical host workflows, not mandatory stages of native ingestion.](RUNBOOK.md), [Implementation verification and lessons learned](SDF/IMPLEMENTATION-VERIFICATION-AND-LESSONS.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Universal native extractor](languages/rust/extractor/README.md), [Ladybug JITK — Rust MCP conformance specification](research/ladybug/JITK-Ladybug-SDF-Conformance-Review.md), [Ladybug — lessons learned and applied](research/ladybug/LESSONS-LEARNED-AND-APPLIED.md), [MCP operational acceptance — native skills](research/ladybug/MCP-ACCEPTANCE.md), [Ladybug JITK](research/ladybug/README.md)

### node-117

**[Touch 1 discovery candidate — engineering evidence (2026-12-02)](research/ladybug/TOUCH1-DISCOVERY-CANDIDATE.md)**

- Links to: —
- Linked from: —

### node-118

**[Independent red-team overview](research/ladybug/red-team-overview.md)**

- Links to: [Reusable MCP red-team personas](conformance/mcp-test-personas.md), [Ladybug — lessons learned and applied](research/ladybug/LESSONS-LEARNED-AND-APPLIED.md), [MCP operational acceptance — native skills](research/ladybug/MCP-ACCEPTANCE.md)
- Linked from: [Ladybug — lessons learned and applied](research/ladybug/LESSONS-LEARNED-AND-APPLIED.md)

### node-119

**[Use Ladybug JITK](research/ladybug/skills/jitk-ladybug/SKILL.md)**

- Links to: —
- Linked from: [JITK Release 1 — first usable engineering release](RELEASE-1.md), [Ladybug — lessons learned and applied](research/ladybug/LESSONS-LEARNED-AND-APPLIED.md), [Ladybug JITK](research/ladybug/README.md), [Ladybug JITK — current runbook](research/ladybug/RUNBOOK.md)

### node-120

**[Capture and contribution](research/ladybug/skills/jitk-ladybug/references/capture.md)**

- Links to: —
- Linked from: —

### node-121

**[Native operations](research/ladybug/skills/jitk-ladybug/references/operations.md)**

- Links to: —
- Linked from: —

### node-122

**[Path-crowding fixture provenance](research/ladybug/tests/fixtures/path-crowding/PROVENANCE.md)**

- Links to: —
- Linked from: —

### node-123

**[Review checklist](research/ladybug/tests/fixtures/path-crowding/agent/agents/review-agent.md)**

- Links to: —
- Linked from: —

### node-124

**[Disruption personas](research/ladybug/tests/fixtures/path-crowding/personas/test-personas.md)**

- Links to: —
- Linked from: —

### node-125

**[Release 1 storage closeout — candidate, not release acceptance](research/ladybug/tests/storage-study/README.md)**

- Links to: —
- Linked from: [Roadmap](ROADMAP.md)

### node-126

**[Scoped Release 1 storage candidate audit — 0.6.33rc4](research/ladybug/tests/storage-study/RELEASE-AUDIT.md)**

- Links to: —
- Linked from: —

### node-127

**[Windows engineering record — reported field evidence](research/ladybug/windows-engineering-record-2026-12-14.md)**

- Links to: —
- Linked from: —

### node-128

**[Field evidence — Windows installation, 2026-12-14](research/ladybug/windows-installation-observation-2026-12-14.md)**

- Links to: —
- Linked from: —

### node-129

**[Knowledge Positions — LinkML implementation](research/linkml/README.md)**

- Links to: [Core Knowledge Vocabulary](CORE_VOCABULARY.md), [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.3.md), [Precise location and access signals](LOCATION_ACCESS.md), [Just-in-Time Knowledge: Beyond the Context Window](research/paper.md)
- Linked from: —

### node-130

**[Historical Neuron Connector experiment — receive, map, emit](research/neuron-connector/README.md)**

- Links to: [Native ingestion contract — Parse → Emit](contracts/native-ingestion.md), [Implementer's cookbook](docs/implementer-guide.md)
- Linked from: [Just-in-Time Knowledge II: Applying Intelligence with JITK](research/paper-2.md)

### node-131

**[OmniGraph representation of Knowledge Positions](research/omnigraph/README.md)**

- Links to: [Runbook — install by copying files](research/omnigraph/RUNBOOK.md), [Rust build prerequisites (separate from the OmniGraph representation)](research/omnigraph/rust-dependencies/README.md), [Knowledge Positions — just in time](research/omnigraph/skills/knowledge-positions-omnigraph/SKILL.md)
- Linked from: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md)

### node-132

**[Runbook — install by copying files](research/omnigraph/RUNBOOK.md)**

- Links to: [Rust build prerequisites (separate from the OmniGraph representation)](research/omnigraph/rust-dependencies/README.md)
- Linked from: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [OmniGraph representation of Knowledge Positions](research/omnigraph/README.md)

### node-133

**[Rust build prerequisites (separate from the OmniGraph representation)](research/omnigraph/rust-dependencies/README.md)**

- Links to: —
- Linked from: [OmniGraph representation of Knowledge Positions](research/omnigraph/README.md), [Runbook — install by copying files](research/omnigraph/RUNBOOK.md)

### node-134

**[Knowledge Positions — just in time](research/omnigraph/skills/knowledge-positions-omnigraph/SKILL.md)**

- Links to: [Capture and contribution](research/omnigraph/skills/knowledge-positions-omnigraph/references/capture.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)
- Linked from: [OmniGraph representation of Knowledge Positions](research/omnigraph/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-135

**[Capture and contribution](research/omnigraph/skills/knowledge-positions-omnigraph/references/capture.md)**

- Links to: —
- Linked from: [Agent contribution and progressive disclosure (non-normative profile)](core/agent-contribution.md), [Knowledge Positions — just in time](research/omnigraph/skills/knowledge-positions-omnigraph/SKILL.md)

### node-136

**[Native operations](research/omnigraph/skills/knowledge-positions-omnigraph/references/operations.md)**

- Links to: —
- Linked from: —

### node-137

**[OmniGraph skill + append-only Knowledge Positions integration](research/omnigraph/skills/omnigraph-upstream-plus-quatrus/README.md)**

- Links to: [Operating Omnigraph](research/omnigraph/skills/omnigraph-upstream-plus-quatrus/SKILL.md), [Quatrus: scan, rescan and discover knowledge](research/omnigraph/skills/omnigraph-upstream-plus-quatrus/quatrus-ingestion.appendix.md), [JITK — Just-in-Time Knowledge skill](skills/jitk/README.md), [Appendix — JITK with available knowledge tools](skills/jitk/jitk.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)
- Linked from: [Knowledge Positions — generic JITK skill package](archive/knowledge-positions-skill-2026-11-21/README.md)

### node-138

**[Operating Omnigraph](research/omnigraph/skills/omnigraph-upstream-plus-quatrus/SKILL.md)**

- Links to: —
- Linked from: [OmniGraph skill + append-only Knowledge Positions integration](research/omnigraph/skills/omnigraph-upstream-plus-quatrus/README.md)

### node-139

**[Quatrus: scan, rescan and discover knowledge](research/omnigraph/skills/omnigraph-upstream-plus-quatrus/quatrus-ingestion.appendix.md)**

- Links to: —
- Linked from: [OmniGraph skill + append-only Knowledge Positions integration](research/omnigraph/skills/omnigraph-upstream-plus-quatrus/README.md)

### node-140

**[OpenTelemetry JITK](research/opentelemetry/README.md)**

- Links to: [OpenTelemetry JITK runbook](research/opentelemetry/RUNBOOK.md)
- Linked from: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md)

### node-141

**[OpenTelemetry JITK runbook](research/opentelemetry/RUNBOOK.md)**

- Links to: —
- Linked from: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [OpenTelemetry JITK](research/opentelemetry/README.md)

### node-142

**[Just-in-Time Knowledge II: Applying Intelligence with JITK](research/paper-2.md)**

- Links to: [Mission](MISSION.md), [Knowledge Positions](README.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [The Token-nomics of Agentic Orchestration](SDF/TOKEN-NOMICS-OF-AGENTIC-ORCHESTRATION.md), [3. One logical record: the representation contract](contracts/common-record.md), [JITK SDF public MCP contract (1.3.0)](contracts/mcp-operations.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [7. Proximity: useful even when imperfect; never blocking](methods/proximity.md), [Retrieval is not an LLM-only operation. A human, script or application may invoke a supported lookup, traversal, ranking or count directly and receive structured results without any model inference. See \[LLM-independent retrieval in the JITK architecture guide\](../docs/jitk-architecture-and-ingestion.md#example-answering-without-an-llm).](methods/retrieval.md), [A2A working note — Paper II temporal computation and future SDF implementation](research/A2A-PAPER-II-TEMPORAL-IMPLEMENTATION.md), [Just-in-Time Knowledge — Shared research bibliography (Papers I–III)](research/bibliography.md), [Historical Neuron Connector experiment — receive, map, emit](research/neuron-connector/README.md), [Just-in-Time Knowledge III: Executing with JITK](research/paper-3.md), [Just-in-Time Knowledge: Beyond the Context Window](research/paper.md)
- Linked from: [Implementation verification and lessons learned](SDF/IMPLEMENTATION-VERIFICATION-AND-LESSONS.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [A2A working note — Paper II temporal computation and future SDF implementation](research/A2A-PAPER-II-TEMPORAL-IMPLEMENTATION.md), [Just-in-Time Knowledge — research manuscripts](research/README.md), [Just-in-Time Knowledge III: Executing with JITK](research/paper-3.md)

### node-143

**[Just-in-Time Knowledge III: Executing with JITK](research/paper-3.md)**

- Links to: [Knowledge Positions](README.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [The Token-nomics of Agentic Orchestration](SDF/TOKEN-NOMICS-OF-AGENTIC-ORCHESTRATION.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [Retrieval is not an LLM-only operation. A human, script or application may invoke a supported lookup, traversal, ranking or count directly and receive structured results without any model inference. See \[LLM-independent retrieval in the JITK architecture guide\](../docs/jitk-architecture-and-ingestion.md#example-answering-without-an-llm).](methods/retrieval.md), [Just-in-Time Knowledge — Shared research bibliography (Papers I–III)](research/bibliography.md), [Exploratory Bayesian quadrant experiment — December 11, 2026](research/experiments/orchestration-quadrants/README.md), [Just-in-Time Knowledge II: Applying Intelligence with JITK](research/paper-2.md), [Just-in-Time Knowledge: Beyond the Context Window](research/paper.md)
- Linked from: [Application chapter moved](SDF/EXECUTING-WITH-JITK.md), [The Token-nomics of Agentic Orchestration](SDF/TOKEN-NOMICS-OF-AGENTIC-ORCHESTRATION.md), [Orchestration using Just-in-Time Knowledge](docs/jitk-orchestration.md), [Just-in-Time Knowledge — research manuscripts](research/README.md), [Just-in-Time Knowledge II: Applying Intelligence with JITK](research/paper-2.md)

### node-144

**[Just-in-Time Knowledge: Beyond the Context Window](research/paper.md)**

- Links to: [Core Knowledge Vocabulary](CORE_VOCABULARY.md), [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.3.md), [Knowledge Graph Relationships: The Useful 80%](Knowledge_Graph_Relationships_and_Enrichment.md), [Precise location and access signals](LOCATION_ACCESS.md), [Knowledge Positions](README.md), [For native ingestion, execute the Scanner with the appropriate Neuron Connector and destination, following the \[Parse → Emit contract\](contracts/native-ingestion.md). A successful native storage acknowledgement ends ingestion. The examples below describe direct library usage and historical host workflows, not mandatory stages of native ingestion.](RUNBOOK.md), [Native ingestion contract — Parse → Emit](contracts/native-ingestion.md), [Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md), [Architecture in motion — companion to the research paper](research/ARCHITECTURE_VIEWS.md), [Original GPS experiment: evidence and replay](research/EXPERIMENT.md), [MCP operational acceptance — native skills](research/ladybug/MCP-ACCEPTANCE.md)
- Linked from: [Native ingestion — canonical boundary](ARCHITECTURE.md), [Knowledge Positions](README.md), [For native ingestion, execute the Scanner with the appropriate Neuron Connector and destination, following the \[Parse → Emit contract\](contracts/native-ingestion.md). A successful native storage acknowledgement ends ingestion. The examples below describe direct library usage and historical host workflows, not mandatory stages of native ingestion.](RUNBOOK.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Deterministic recovery of historical Knowledge Positions](SDF/examples/DETERMINISTIC-HISTORICAL-RELOCATION.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [1. Purpose, sources of authority and normative language](docs/authority-and-evidence.md), [Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md), [Knowledge Positions](docs/python-library-guide.md), [The paper](paper/README.md), [Just-in-Time Knowledge — research manuscripts](research/README.md), [Just-in-Time Knowledge — Shared research bibliography (Papers I–III)](research/bibliography.md), [Knowledge Positions — LinkML implementation](research/linkml/README.md), [Just-in-Time Knowledge II: Applying Intelligence with JITK](research/paper-2.md), [Just-in-Time Knowledge III: Executing with JITK](research/paper-3.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-145

**[SQLite JITK](research/sqlite/README.md)**

- Links to: [SQLite JITK runbook](research/sqlite/RUNBOOK.md)
- Linked from: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md)

### node-146

**[SQLite JITK runbook](research/sqlite/RUNBOOK.md)**

- Links to: —
- Linked from: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [SQLite JITK](research/sqlite/README.md)

### node-147

**[Optional integration: Just-in-time knowledge (Knowledge Positions)](skills/appendices/jitk.md)**

- Links to: —
- Linked from: —

### node-148

**[JITK — Just-in-Time Knowledge skill](skills/jitk/README.md)**

- Links to: [Knowledge Positions](README.md), [Just-in-Time Knowledge (JITK)](skills/jitk/SKILL.md), [Appendix — JITK with available knowledge tools](skills/jitk/jitk.md)
- Linked from: [Knowledge Positions](README.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [OmniGraph skill + append-only Knowledge Positions integration](research/omnigraph/skills/omnigraph-upstream-plus-quatrus/README.md)

### node-149

**[Just-in-Time Knowledge (JITK)](skills/jitk/SKILL.md)**

- Links to: —
- Linked from: [Knowledge Positions](README.md), [JITK Release 1 — first usable engineering release](RELEASE-1.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md), [Ladybug JITK](research/ladybug/README.md), [Ladybug JITK — current runbook](research/ladybug/RUNBOOK.md), [JITK — Just-in-Time Knowledge skill](skills/jitk/README.md)

### node-150

**[Appendix — JITK with available knowledge tools](skills/jitk/jitk.md)**

- Links to: —
- Linked from: [OmniGraph skill + append-only Knowledge Positions integration](research/omnigraph/skills/omnigraph-upstream-plus-quatrus/README.md), [JITK — Just-in-Time Knowledge skill](skills/jitk/README.md)

### node-151

**[SDK validation tools](tools/README.md)**

- Links to: [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md)
- Linked from: [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-152

**[Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)**

- Links to: [Knowledge Positions](README.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [SDK adapters — existing integrations](adapters/README.md), [OmniGraph agent startup and delegation (non-normative profile)](adapters/omnigraph/agent-startup.md), [OmniGraph automatic JITK host integration (non-normative profile)](adapters/omnigraph/jitk-host-contract.md), [Check your work](conformance/README.md), [3.5 Executed characterization — seven real inputs and one shared record per source](conformance/characterization.md), [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md), [3. One logical record: the representation contract](contracts/common-record.md), [0. FIRST LAW — the entire mechanism before any implementation detail](contracts/first-law.md), [JITK SDF public MCP contract (1.3.0)](contracts/mcp-operations.md), [Native ingestion contract — Parse → Emit](contracts/native-ingestion.md), [2. The three positions and the optional Resonance profile](contracts/positions.md), [8. Public SDK operations — required semantics, arbitrary language syntax](contracts/public-operations.md), [Agent contribution and progressive disclosure (non-normative profile)](core/agent-contribution.md), [4. Identity, exact source positions and deterministic equality](core/identity.md), [3.2.4 Existing location, evolution and recovery: selective behavior, not another ingestion phase](core/known-location-and-recovery.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [3.6 On-touch enrichment and cold reconstruction — essential operational example](core/on-touch-recovery.md), [5. Relationship rules and enrichment boundary](core/relations-and-enrichment.md), [Agent knowledge workflow — optional OmniGraph profile](docs/agent-knowledge-overview.md), [1. Purpose, sources of authority and normative language](docs/authority-and-evidence.md), [For the logical architecture rather than this implementation inventory, see \[Understanding JITK\](jitk-architecture-and-ingestion.md). Ordinary deterministic operations are usable without a generative LLM; optional host background integration is distinct from installed library functionality.](docs/component-and-capability-map.md), [Implementer's cookbook](docs/implementer-guide.md), [13. Resonance — UKC/1 optional learned-use profile](docs/resonance.md), [SDK reference use in an OmniGraph agent (non-normative)](docs/sdk-reference-usage.md), [Knowledge Positions examples and expected results](examples/README.md), [GPS experiment: cold-context retrieval](examples/gps/README.md), [3.3 Source → common OKF record → Location / Relation / Proximity: executable examples](examples/source-mappings.md), [Python SDK — existing library](languages/python/README.md), [Rust — existing native components](languages/rust/README.md), [TypeScript SDK — contract entry point](languages/typescript/README.md), [Agent capability selection and composable traversal (non-normative profile)](methods/agent-capabilities.md), [Agent knowledge-access decisions (non-normative profile)](methods/agent-knowledge-access.md), [3.4 Same stored values, different algorithms — implementation crosswalk](methods/algorithm-crosswalk.md), [3.2.3 Recovered graph contract: ten algorithms, two additional operations, ten views](methods/graph-contract.md), [OmniGraph-first discovery policy (non-normative profile)](methods/local-discovery-priority.md), [7. Proximity: useful even when imperfect; never blocking](methods/proximity.md), [Retrieval is not an LLM-only operation. A human, script or application may invoke a supported lookup, traversal, ranking or count directly and receive structured results without any model inference. See \[LLM-independent retrieval in the JITK architecture guide\](../docs/jitk-architecture-and-ingestion.md#example-answering-without-an-llm).](methods/retrieval.md), [3.2.1 Parser fidelity is mandatory: raw input → native parser output → copied OKF values](readers/native-parser-fidelity.md), [3.2.2 Recovered native-to-common translation contract (mandatory; from working code and original research)](readers/native-to-common.md), [6. Deterministic source acquisition and adapters](readers/source-adapters.md), [Original GPS experiment: evidence and replay](research/EXPERIMENT.md), [Knowledge Positions — just in time](research/omnigraph/skills/knowledge-positions-omnigraph/SKILL.md), [Just-in-Time Knowledge: Beyond the Context Window](research/paper.md), [SDK validation tools](tools/README.md)
- Linked from: [Knowledge Positions](README.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Implementation and operational guidance](docs/README.md), [1. Purpose, sources of authority and normative language](docs/authority-and-evidence.md), [For the logical architecture rather than this implementation inventory, see \[Understanding JITK\](jitk-architecture-and-ingestion.md). Ordinary deterministic operations are usable without a generative LLM; optional host background integration is distinct from installed library functionality.](docs/component-and-capability-map.md), [Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md), [SDK reference use in an OmniGraph agent (non-normative)](docs/sdk-reference-usage.md), [Just-in-Time Knowledge — research manuscripts](research/README.md), [Knowledge Positions — just in time](research/omnigraph/skills/knowledge-positions-omnigraph/SKILL.md), [OmniGraph skill + append-only Knowledge Positions integration](research/omnigraph/skills/omnigraph-upstream-plus-quatrus/README.md)
