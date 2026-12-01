---
okf_version: "0.3"
title: "Knowledge Positions documentation"
---

# Knowledge Positions — documentation knowledge graph

This is the generated navigation view of the source documents, not a separate knowledge record store.
Each document is its own entity; Markdown links are observed directed relationships. Folder membership is structural, not semantic.
Open the existing [human guide](README.md) or [SDF assembly guide](SDF/README.md).
The active documents have native OKF concept headers; historical and locked sources remain unchanged. This navigation view includes ordinary Markdown files as well as concepts. It is not a claim of whole-bundle or UKC conformance.

**126 source documents · 580 directed document links · 81 OKF concepts**

## Browse by area

### Overview

* [Native ingestion — canonical boundary](ARCHITECTURE.md) — [15 outgoing / 5 incoming](#node-001)
* [Attribution](ATTRIBUTION.md) — [4 outgoing / 4 incoming](#node-002)
* [Backlog](BACKLOG.md) — [5 outgoing / 3 incoming](#node-003)
* [Contributing](CONTRIBUTING.md) — [3 outgoing / 2 incoming](#node-004)
* [Core Knowledge Vocabulary](CORE_VOCABULARY.md) — [9 outgoing / 13 incoming](#node-005)
* [Coverage, evidence and warnings](COVERAGE.md) — [9 outgoing / 6 incoming](#node-006)
* [For deployments using native ingestion, document the actual Scanner, Neuron Connector and storage destination, including their installed locations, configuration and invocation. These are deployment details of the same \[Parse → Emit contract\](contracts/native-ingestion.md), not separate processing stages. The implementation inventory below describes the standalone Python library.](ENVIRONMENT.md) — [11 outgoing / 7 incoming](#node-007)
* [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.3.md) — [6 outgoing / 7 incoming](#node-008)
* [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.5.md) — [7 outgoing / 10 incoming](#node-009)
* [Knowledge Graph Relationships: The Useful 80%](Knowledge_Graph_Relationships_and_Enrichment.md) — [3 outgoing / 10 incoming](#node-010)
* [Precise location and access signals](LOCATION_ACCESS.md) — [6 outgoing / 9 incoming](#node-011)
* [Mission](MISSION.md) — [2 outgoing / 5 incoming](#node-012)
* [Knowledge Positions](README.md) — [38 outgoing / 10 incoming](#node-013)
* [Roadmap](ROADMAP.md) — [13 outgoing / 3 incoming](#node-014)
* [For native ingestion, execute the Scanner with the appropriate Neuron Connector and destination, following the \[Parse → Emit contract\](contracts/native-ingestion.md). A successful native storage acknowledgement ends ingestion. The examples below describe direct library usage and historical host workflows, not mandatory stages of native ingestion.](RUNBOOK.md) — [12 outgoing / 8 incoming](#node-015)
* [Agent reference — Knowledge Positions library](agent.md) — [3 outgoing / 1 incoming](#node-027)
* [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md) — [46 outgoing / 9 incoming](#node-126)

### adapters

* [SDK adapters — existing integrations](adapters/README.md) — [6 outgoing / 3 incoming](#node-024)

### adapters/omnigraph

* [OmniGraph agent startup and delegation (non-normative profile)](adapters/omnigraph/agent-startup.md) — [0 outgoing / 2 incoming](#node-025)
* [OmniGraph automatic JITK host integration (non-normative profile)](adapters/omnigraph/jitk-host-contract.md) — [0 outgoing / 2 incoming](#node-026)

### archive/knowledge-positions-skill-2026-11-21

* [Knowledge Positions — generic JITK skill package](archive/knowledge-positions-skill-2026-11-21/README.md) — [3 outgoing / 0 incoming](#node-028)
* [Knowledge Positions — just in time](archive/knowledge-positions-skill-2026-11-21/SKILL.md) — [0 outgoing / 1 incoming](#node-029)
* [Optional integration: Just-in-time knowledge (Knowledge Positions)](archive/knowledge-positions-skill-2026-11-21/jitk.md) — [0 outgoing / 1 incoming](#node-030)

### conformance

* [Check your work](conformance/README.md) — [15 outgoing / 4 incoming](#node-031)
* [3.5 Executed characterization — seven real inputs and one shared record per source](conformance/characterization.md) — [0 outgoing / 4 incoming](#node-032)
* [Mandatory installation and update contract (SDF-INSTALL-01)](conformance/install-update-checklist.md) — [1 outgoing / 4 incoming](#node-033)
* [Mandatory MCP operational conformance checklist (SDF-MCP-02)](conformance/mcp-operational-checklist.md) — [1 outgoing / 5 incoming](#node-034)
* [Reusable MCP red-team personas](conformance/mcp-test-personas.md) — [0 outgoing / 3 incoming](#node-035)
* [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md) — [13 outgoing / 17 incoming](#node-036)
* [Scanner-to-Neuron Connector validation checklist](conformance/scanner-emitter-checklist.md) — [1 outgoing / 2 incoming](#node-037)
* [Independent SDF improvement review](conformance/sdf-independent-review.md) — [0 outgoing / 6 incoming](#node-038)
* [Mandatory single-source architecture regression (SDF-ARCH-01)](conformance/single-source-checklist.md) — [0 outgoing / 2 incoming](#node-039)

### contracts

* [Contracts](contracts/README.md) — [9 outgoing / 1 incoming](#node-040)
* [3. One logical record: the representation contract](contracts/common-record.md) — [8 outgoing / 19 incoming](#node-041)
* [0. FIRST LAW — the entire mechanism before any implementation detail](contracts/first-law.md) — [2 outgoing / 5 incoming](#node-042)
* [JITK SDF public MCP contract (1.3.0)](contracts/mcp-operations.md) — [6 outgoing / 13 incoming](#node-043)
* [Native ingestion contract — Parse → Emit](contracts/native-ingestion.md) — [4 outgoing / 15 incoming](#node-044)
* [2. The three positions and fourth-position extension](contracts/positions.md) — [1 outgoing / 4 incoming](#node-045)
* [8. Public SDK operations — required semantics, arbitrary language syntax](contracts/public-operations.md) — [6 outgoing / 15 incoming](#node-046)

### core

* [Core behavior](core/README.md) — [8 outgoing / 1 incoming](#node-047)
* [Agent contribution and progressive disclosure (non-normative profile)](core/agent-contribution.md) — [2 outgoing / 2 incoming](#node-048)
* [4. Identity, exact source positions and deterministic equality](core/identity.md) — [2 outgoing / 9 incoming](#node-049)
* [3.2.4 Existing location, evolution and recovery: selective behavior, not another ingestion phase](core/known-location-and-recovery.md) — [1 outgoing / 2 incoming](#node-050)
* [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md) — [17 outgoing / 27 incoming](#node-051)
* [3.6 On-touch enrichment and cold reconstruction — essential operational example](core/on-touch-recovery.md) — [0 outgoing / 3 incoming](#node-052)
* [5. Relationship rules and enrichment boundary](core/relations-and-enrichment.md) — [3 outgoing / 4 incoming](#node-053)

### docs

* [Implementation and operational guidance](docs/README.md) — [12 outgoing / 1 incoming](#node-054)
* [Agent knowledge workflow — optional OmniGraph profile](docs/agent-knowledge-overview.md) — [0 outgoing / 2 incoming](#node-055)
* [1. Purpose, sources of authority and normative language](docs/authority-and-evidence.md) — [7 outgoing / 2 incoming](#node-056)
* [For the logical architecture rather than this implementation inventory, see \[Understanding JITK\](jitk-architecture-and-ingestion.md). Ordinary deterministic operations are usable without a generative LLM; optional host background integration is distinct from installed library functionality.](docs/component-and-capability-map.md) — [9 outgoing / 10 incoming](#node-057)
* [12. Implementer's cookbook](docs/implementer-guide.md) — [17 outgoing / 22 incoming](#node-058)
* [Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md) — [15 outgoing / 10 incoming](#node-059)
* [JITK operational MCP template — target kits](docs/operational-mcp-template.md) — [9 outgoing / 4 incoming](#node-060)
* [Knowledge Positions](docs/python-library-guide.md) — [19 outgoing / 4 incoming](#node-061)
* [13. Resonance — UKC/1 optional learned-use profile](docs/resonance.md) — [3 outgoing / 14 incoming](#node-062)
* [SDK reference use in an OmniGraph agent (non-normative)](docs/sdk-reference-usage.md) — [1 outgoing / 2 incoming](#node-063)

### examples

* [Knowledge Positions examples and expected results](examples/README.md) — [9 outgoing / 3 incoming](#node-064)
* [3.3 Source → common OKF record → Location / Relation / Proximity: executable examples](examples/source-mappings.md) — [1 outgoing / 4 incoming](#node-067)

### examples/gps

* [GPS experiment: cold-context retrieval](examples/gps/README.md) — [1 outgoing / 7 incoming](#node-065)

### examples/native-lifecycle

* [Native deterministic enrichment and maintenance — executable SDF example](examples/native-lifecycle/README.md) — [4 outgoing / 6 incoming](#node-066)

### languages

* [Implementations by language](languages/README.md) — [5 outgoing / 0 incoming](#node-068)

### languages/python

* [Python SDK — existing library](languages/python/README.md) — [4 outgoing / 3 incoming](#node-069)

### languages/rust

* [Rust — existing native components](languages/rust/README.md) — [8 outgoing / 9 incoming](#node-070)

### languages/typescript

* [TypeScript SDK — contract entry point](languages/typescript/README.md) — [5 outgoing / 4 incoming](#node-071)

### methods

* [Methods](methods/README.md) — [10 outgoing / 3 incoming](#node-072)
* [Agent capability selection and composable traversal (non-normative profile)](methods/agent-capabilities.md) — [1 outgoing / 2 incoming](#node-073)
* [Agent knowledge-access decisions (non-normative profile)](methods/agent-knowledge-access.md) — [0 outgoing / 2 incoming](#node-074)
* [3.4 Same stored values, different algorithms — implementation crosswalk](methods/algorithm-crosswalk.md) — [0 outgoing / 5 incoming](#node-075)
* [3.2.3 Recovered graph contract: ten algorithms, two additional operations, ten views](methods/graph-contract.md) — [0 outgoing / 8 incoming](#node-076)
* [OmniGraph-first discovery policy (non-normative profile)](methods/local-discovery-priority.md) — [0 outgoing / 2 incoming](#node-077)
* [7. Proximity: useful even when imperfect; never blocking](methods/proximity.md) — [0 outgoing / 3 incoming](#node-078)
* [Retrieval is not an LLM-only operation. A human, script or application may invoke a supported lookup, traversal, ranking or count directly and receive structured results without any model inference. See \[LLM-independent retrieval in the JITK architecture guide\](../docs/jitk-architecture-and-ingestion.md#example-answering-without-an-llm).](methods/retrieval.md) — [3 outgoing / 5 incoming](#node-079)

### paper

* [The paper](paper/README.md) — [3 outgoing / 3 incoming](#node-080)

### readers

* [Readers and parser mappings](readers/README.md) — [6 outgoing / 1 incoming](#node-081)
* [3.2.1 Parser fidelity is mandatory: raw input → native parser output → copied OKF values](readers/native-parser-fidelity.md) — [0 outgoing / 5 incoming](#node-082)
* [3.2.2 Recovered native-to-common translation contract (mandatory; from working code and original research)](readers/native-to-common.md) — [1 outgoing / 6 incoming](#node-083)
* [6. Deterministic source acquisition and adapters](readers/source-adapters.md) — [0 outgoing / 4 incoming](#node-084)

### research

* [Architecture in motion — companion to the research paper](research/ARCHITECTURE_VIEWS.md) — [1 outgoing / 2 incoming](#node-085)
* [Original GPS experiment: evidence and replay](research/EXPERIMENT.md) — [1 outgoing / 6 incoming](#node-086)
* [Just-in-Time Knowledge — research manuscript](research/README.md) — [5 outgoing / 0 incoming](#node-087)
* [Just-in-Time Knowledge: Beyond the Context Window](research/paper.md) — [10 outgoing / 13 incoming](#node-118)

### research/alpha

* [Section-addressed JIT Knowledge — alpha](research/alpha/README.md) — [1 outgoing / 3 incoming](#node-088)

### research/alpha/example

* [Alpha evidence — two real manuscript excerpts](research/alpha/example/SUMMARY.md) — [3 outgoing / 0 incoming](#node-089)

### research/alpha/example/okf

* [14. Getting started: from an empty graph to working knowledge \[EKC:27\]](research/alpha/example/okf/EKC-27.md) — [0 outgoing / 2 incoming](#node-090)
* [15. Execution-boundary capture: persistence cannot be an optional thought \[EKC:28\]](research/alpha/example/okf/EKC-28.md) — [1 outgoing / 1 incoming](#node-091)

### research/alpha/fixture

* [14. Getting started: from an empty graph to working knowledge \[EKC:27\]](research/alpha/fixture/paper.md) — [0 outgoing / 1 incoming](#node-092)

### research/clickhouse

* [ClickHouse JITK](research/clickhouse/README.md) — [1 outgoing / 1 incoming](#node-093)
* [ClickHouse JITK runbook](research/clickhouse/RUNBOOK.md) — [0 outgoing / 2 incoming](#node-094)

### research/graphrag

* [GraphRAG JITK](research/graphrag/README.md) — [1 outgoing / 1 incoming](#node-095)
* [GraphRAG JITK runbook](research/graphrag/RUNBOOK.md) — [0 outgoing / 2 incoming](#node-096)

### research/ladybug

* [Ladybug — lessons learned and applied](research/ladybug/LESSONS-LEARNED-AND-APPLIED.md) — [6 outgoing / 3 incoming](#node-097)
* [MCP operational acceptance — native skills](research/ladybug/MCP-ACCEPTANCE.md) — [2 outgoing / 6 incoming](#node-098)
* [Ladybug JITK](research/ladybug/README.md) — [3 outgoing / 4 incoming](#node-099)
* [Run Ladybug JITK](research/ladybug/RUNBOOK.md) — [4 outgoing / 7 incoming](#node-100)
* [Independent red-team overview](research/ladybug/red-team-overview.md) — [3 outgoing / 1 incoming](#node-101)

### research/ladybug/skills/jitk-ladybug

* [Use Ladybug JITK](research/ladybug/skills/jitk-ladybug/SKILL.md) — [0 outgoing / 2 incoming](#node-102)

### research/ladybug/skills/jitk-ladybug/references

* [Capture and contribution](research/ladybug/skills/jitk-ladybug/references/capture.md) — [0 outgoing / 0 incoming](#node-103)
* [Native operations](research/ladybug/skills/jitk-ladybug/references/operations.md) — [0 outgoing / 0 incoming](#node-104)

### research/linkml

* [Knowledge Positions — LinkML implementation](research/linkml/README.md) — [4 outgoing / 0 incoming](#node-105)

### research/neuron-connector

* [Historical Neuron Connector experiment — receive, map, emit](research/neuron-connector/README.md) — [2 outgoing / 0 incoming](#node-106)

### research/omnigraph

* [OmniGraph representation of Knowledge Positions](research/omnigraph/README.md) — [3 outgoing / 1 incoming](#node-107)
* [Runbook — install by copying files](research/omnigraph/RUNBOOK.md) — [1 outgoing / 2 incoming](#node-108)

### research/omnigraph/rust-dependencies

* [Rust build prerequisites (separate from the OmniGraph representation)](research/omnigraph/rust-dependencies/README.md) — [0 outgoing / 2 incoming](#node-109)

### research/omnigraph/skills/knowledge-positions-omnigraph

* [Knowledge Positions — just in time](research/omnigraph/skills/knowledge-positions-omnigraph/SKILL.md) — [2 outgoing / 2 incoming](#node-110)

### research/omnigraph/skills/knowledge-positions-omnigraph/references

* [Capture and contribution](research/omnigraph/skills/knowledge-positions-omnigraph/references/capture.md) — [0 outgoing / 2 incoming](#node-111)
* [Native operations](research/omnigraph/skills/knowledge-positions-omnigraph/references/operations.md) — [0 outgoing / 0 incoming](#node-112)

### research/omnigraph/skills/omnigraph-upstream-plus-quatrus

* [OmniGraph skill + append-only Knowledge Positions integration](research/omnigraph/skills/omnigraph-upstream-plus-quatrus/README.md) — [5 outgoing / 1 incoming](#node-113)
* [Operating Omnigraph](research/omnigraph/skills/omnigraph-upstream-plus-quatrus/SKILL.md) — [0 outgoing / 1 incoming](#node-114)
* [Quatrus: scan, rescan and discover knowledge](research/omnigraph/skills/omnigraph-upstream-plus-quatrus/quatrus-ingestion.appendix.md) — [0 outgoing / 1 incoming](#node-115)

### research/opentelemetry

* [OpenTelemetry JITK](research/opentelemetry/README.md) — [1 outgoing / 1 incoming](#node-116)
* [OpenTelemetry JITK runbook](research/opentelemetry/RUNBOOK.md) — [0 outgoing / 2 incoming](#node-117)

### research/sqlite

* [SQLite JITK](research/sqlite/README.md) — [1 outgoing / 1 incoming](#node-119)
* [SQLite JITK runbook](research/sqlite/RUNBOOK.md) — [0 outgoing / 2 incoming](#node-120)

### SDF

* [Comparative implementation reporting](SDF/COMPARATIVE-REPORTING.md) — [1 outgoing / 3 incoming](#node-016)
* [Implementation verification and lessons learned](SDF/IMPLEMENTATION-VERIFICATION-AND-LESSONS.md) — [7 outgoing / 7 incoming](#node-017)
* [Public checklist — historical relationship provenance](SDF/INVESTIGATION-editorial-relationship-provenance-TODO.md) — [2 outgoing / 0 incoming](#node-018)
* [Public technical note — historical paper navigation](SDF/INVESTIGATION-editorial-relationship-provenance.md) — [0 outgoing / 1 incoming](#node-019)
* [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md) — [44 outgoing / 32 incoming](#node-020)

### SDF/examples

* [Deterministic recovery of historical Knowledge Positions](SDF/examples/DETERMINISTIC-HISTORICAL-RELOCATION.md) — [1 outgoing / 2 incoming](#node-021)
* [Reconstructing enrichment state — source and evidence survive; the database does not have to](SDF/examples/DETERMINISTIC-RECONSTRUCTION-HUMAN-REVIEW.md) — [2 outgoing / 1 incoming](#node-022)
* [Reconstructing Knowledge Positions in another language](SDF/examples/README.md) — [4 outgoing / 4 incoming](#node-023)

### skills/appendices

* [Optional integration: Just-in-time knowledge (Knowledge Positions)](skills/appendices/jitk.md) — [0 outgoing / 0 incoming](#node-121)

### skills/jitk

* [JITK — Just-in-Time Knowledge skill](skills/jitk/README.md) — [3 outgoing / 3 incoming](#node-122)
* [Just-in-Time Knowledge (JITK)](skills/jitk/SKILL.md) — [0 outgoing / 5 incoming](#node-123)
* [Appendix — JITK with available knowledge tools](skills/jitk/jitk.md) — [0 outgoing / 2 incoming](#node-124)

### tools

* [SDK validation tools](tools/README.md) — [1 outgoing / 1 incoming](#node-125)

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

- Links to: [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.3.md), [Knowledge Graph Relationships: The Useful 80%](Knowledge_Graph_Relationships_and_Enrichment.md), [Precise location and access signals](LOCATION_ACCESS.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [3. One logical record: the representation contract](contracts/common-record.md), [2. The three positions and fourth-position extension](contracts/positions.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [Knowledge Positions](docs/python-library-guide.md), [3.2.3 Recovered graph contract: ten algorithms, two additional operations, ten views](methods/graph-contract.md)
- Linked from: [Native ingestion — canonical boundary](ARCHITECTURE.md), [Coverage, evidence and warnings](COVERAGE.md), [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.3.md), [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.5.md), [Knowledge Graph Relationships: The Useful 80%](Knowledge_Graph_Relationships_and_Enrichment.md), [Precise location and access signals](LOCATION_ACCESS.md), [For native ingestion, execute the Scanner with the appropriate Neuron Connector and destination, following the \[Parse → Emit contract\](contracts/native-ingestion.md). A successful native storage acknowledgement ends ingestion. The examples below describe direct library usage and historical host workflows, not mandatory stages of native ingestion.](RUNBOOK.md), [Agent reference — Knowledge Positions library](agent.md), [3. One logical record: the representation contract](contracts/common-record.md), [5. Relationship rules and enrichment boundary](core/relations-and-enrichment.md), [Knowledge Positions](docs/python-library-guide.md), [Knowledge Positions — LinkML implementation](research/linkml/README.md), [Just-in-Time Knowledge: Beyond the Context Window](research/paper.md)

### node-006

**[Coverage, evidence and warnings](COVERAGE.md)**

- Links to: [Native ingestion — canonical boundary](ARCHITECTURE.md), [Attribution](ATTRIBUTION.md), [Core Knowledge Vocabulary](CORE_VOCABULARY.md), [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.3.md), [Knowledge Graph Relationships: The Useful 80%](Knowledge_Graph_Relationships_and_Enrichment.md), [Knowledge Positions](README.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Independent SDF improvement review](conformance/sdf-independent-review.md), [GPS experiment: cold-context retrieval](examples/gps/README.md)
- Linked from: [Attribution](ATTRIBUTION.md), [For deployments using native ingestion, document the actual Scanner, Neuron Connector and storage destination, including their installed locations, configuration and invocation. These are deployment details of the same \[Parse → Emit contract\](contracts/native-ingestion.md), not separate processing stages. The implementation inventory below describes the standalone Python library.](ENVIRONMENT.md), [Knowledge Positions](README.md), [Roadmap](ROADMAP.md), [For native ingestion, execute the Scanner with the appropriate Neuron Connector and destination, following the \[Parse → Emit contract\](contracts/native-ingestion.md). A successful native storage acknowledgement ends ingestion. The examples below describe direct library usage and historical host workflows, not mandatory stages of native ingestion.](RUNBOOK.md), [GPS experiment: cold-context retrieval](examples/gps/README.md)

### node-007

**[For deployments using native ingestion, document the actual Scanner, Neuron Connector and storage destination, including their installed locations, configuration and invocation. These are deployment details of the same \[Parse → Emit contract\](contracts/native-ingestion.md), not separate processing stages. The implementation inventory below describes the standalone Python library.](ENVIRONMENT.md)**

- Links to: [Native ingestion — canonical boundary](ARCHITECTURE.md), [Backlog](BACKLOG.md), [Coverage, evidence and warnings](COVERAGE.md), [Precise location and access signals](LOCATION_ACCESS.md), [Knowledge Positions](README.md), [For native ingestion, execute the Scanner with the appropriate Neuron Connector and destination, following the \[Parse → Emit contract\](contracts/native-ingestion.md). A successful native storage acknowledgement ends ingestion. The examples below describe direct library usage and historical host workflows, not mandatory stages of native ingestion.](RUNBOOK.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Native ingestion contract — Parse → Emit](contracts/native-ingestion.md), [For the logical architecture rather than this implementation inventory, see \[Understanding JITK\](jitk-architecture-and-ingestion.md). Ordinary deterministic operations are usable without a generative LLM; optional host background integration is distinct from installed library functionality.](docs/component-and-capability-map.md), [Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md), [Rust — existing native components](languages/rust/README.md)
- Linked from: [Native ingestion — canonical boundary](ARCHITECTURE.md), [Attribution](ATTRIBUTION.md), [Backlog](BACKLOG.md), [Roadmap](ROADMAP.md), [For native ingestion, execute the Scanner with the appropriate Neuron Connector and destination, following the \[Parse → Emit contract\](contracts/native-ingestion.md). A successful native storage acknowledgement ends ingestion. The examples below describe direct library usage and historical host workflows, not mandatory stages of native ingestion.](RUNBOOK.md), [Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md), [Knowledge Positions](docs/python-library-guide.md)

### node-008

**[Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.3.md)**

- Links to: [Core Knowledge Vocabulary](CORE_VOCABULARY.md), [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.5.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [12. Implementer's cookbook](docs/implementer-guide.md), [13. Resonance — UKC/1 optional learned-use profile](docs/resonance.md), [3.2.3 Recovered graph contract: ten algorithms, two additional operations, ten views](methods/graph-contract.md)
- Linked from: [Native ingestion — canonical boundary](ARCHITECTURE.md), [Attribution](ATTRIBUTION.md), [Core Knowledge Vocabulary](CORE_VOCABULARY.md), [Coverage, evidence and warnings](COVERAGE.md), [Knowledge Positions](docs/python-library-guide.md), [Knowledge Positions — LinkML implementation](research/linkml/README.md), [Just-in-Time Knowledge: Beyond the Context Window](research/paper.md)

### node-009

**[Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.5.md)**

- Links to: [Core Knowledge Vocabulary](CORE_VOCABULARY.md), [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [12. Implementer's cookbook](docs/implementer-guide.md), [13. Resonance — UKC/1 optional learned-use profile](docs/resonance.md), [Native deterministic enrichment and maintenance — executable SDF example](examples/native-lifecycle/README.md), [3.2.3 Recovered graph contract: ten algorithms, two additional operations, ten views](methods/graph-contract.md)
- Linked from: [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.3.md), [Knowledge Graph Relationships: The Useful 80%](Knowledge_Graph_Relationships_and_Enrichment.md), [Knowledge Positions](README.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [8. Public SDK operations — required semantics, arbitrary language syntax](contracts/public-operations.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [5. Relationship rules and enrichment boundary](core/relations-and-enrichment.md), [1. Purpose, sources of authority and normative language](docs/authority-and-evidence.md), [Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md), [13. Resonance — UKC/1 optional learned-use profile](docs/resonance.md)

### node-010

**[Knowledge Graph Relationships: The Useful 80%](Knowledge_Graph_Relationships_and_Enrichment.md)**

- Links to: [Core Knowledge Vocabulary](CORE_VOCABULARY.md), [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.5.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md)
- Linked from: [Native ingestion — canonical boundary](ARCHITECTURE.md), [Attribution](ATTRIBUTION.md), [Core Knowledge Vocabulary](CORE_VOCABULARY.md), [Coverage, evidence and warnings](COVERAGE.md), [Knowledge Positions](README.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [1. Purpose, sources of authority and normative language](docs/authority-and-evidence.md), [Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md), [Knowledge Positions](docs/python-library-guide.md), [Just-in-Time Knowledge: Beyond the Context Window](research/paper.md)

### node-011

**[Precise location and access signals](LOCATION_ACCESS.md)**

- Links to: [Core Knowledge Vocabulary](CORE_VOCABULARY.md), [Mission](MISSION.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [3. One logical record: the representation contract](contracts/common-record.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [Section-addressed JIT Knowledge — alpha](research/alpha/README.md)
- Linked from: [Native ingestion — canonical boundary](ARCHITECTURE.md), [Core Knowledge Vocabulary](CORE_VOCABULARY.md), [For deployments using native ingestion, document the actual Scanner, Neuron Connector and storage destination, including their installed locations, configuration and invocation. These are deployment details of the same \[Parse → Emit contract\](contracts/native-ingestion.md), not separate processing stages. The implementation inventory below describes the standalone Python library.](ENVIRONMENT.md), [For native ingestion, execute the Scanner with the appropriate Neuron Connector and destination, following the \[Parse → Emit contract\](contracts/native-ingestion.md). A successful native storage acknowledgement ends ingestion. The examples below describe direct library usage and historical host workflows, not mandatory stages of native ingestion.](RUNBOOK.md), [Knowledge Positions](docs/python-library-guide.md), [Architecture in motion — companion to the research paper](research/ARCHITECTURE_VIEWS.md), [Section-addressed JIT Knowledge — alpha](research/alpha/README.md), [Knowledge Positions — LinkML implementation](research/linkml/README.md), [Just-in-Time Knowledge: Beyond the Context Window](research/paper.md)

### node-012

**[Mission](MISSION.md)**

- Links to: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md)
- Linked from: [Backlog](BACKLOG.md), [Contributing](CONTRIBUTING.md), [Precise location and access signals](LOCATION_ACCESS.md), [Roadmap](ROADMAP.md), [Knowledge Positions](docs/python-library-guide.md)

### node-013

**[Knowledge Positions](README.md)**

- Links to: [Contributing](CONTRIBUTING.md), [Coverage, evidence and warnings](COVERAGE.md), [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.5.md), [Knowledge Graph Relationships: The Useful 80%](Knowledge_Graph_Relationships_and_Enrichment.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [SDK adapters — existing integrations](adapters/README.md), [3.5 Executed characterization — seven real inputs and one shared record per source](conformance/characterization.md), [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md), [3. One logical record: the representation contract](contracts/common-record.md), [0. FIRST LAW — the entire mechanism before any implementation detail](contracts/first-law.md), [JITK SDF public MCP contract (1.3.0)](contracts/mcp-operations.md), [Native ingestion contract — Parse → Emit](contracts/native-ingestion.md), [8. Public SDK operations — required semantics, arbitrary language syntax](contracts/public-operations.md), [4. Identity, exact source positions and deterministic equality](core/identity.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [For the logical architecture rather than this implementation inventory, see \[Understanding JITK\](jitk-architecture-and-ingestion.md). Ordinary deterministic operations are usable without a generative LLM; optional host background integration is distinct from installed library functionality.](docs/component-and-capability-map.md), [12. Implementer's cookbook](docs/implementer-guide.md), [Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md), [Knowledge Positions](docs/python-library-guide.md), [Knowledge Positions examples and expected results](examples/README.md), [GPS experiment: cold-context retrieval](examples/gps/README.md), [3.3 Source → common OKF record → Location / Relation / Proximity: executable examples](examples/source-mappings.md), [Python SDK — existing library](languages/python/README.md), [Rust — existing native components](languages/rust/README.md), [TypeScript SDK — contract entry point](languages/typescript/README.md), [3.4 Same stored values, different algorithms — implementation crosswalk](methods/algorithm-crosswalk.md), [The paper](paper/README.md), [3.2.1 Parser fidelity is mandatory: raw input → native parser output → copied OKF values](readers/native-parser-fidelity.md), [3.2.2 Recovered native-to-common translation contract (mandatory; from working code and original research)](readers/native-to-common.md), [6. Deterministic source acquisition and adapters](readers/source-adapters.md), [Original GPS experiment: evidence and replay](research/EXPERIMENT.md), [MCP operational acceptance — native skills](research/ladybug/MCP-ACCEPTANCE.md), [Ladybug JITK](research/ladybug/README.md), [Run Ladybug JITK](research/ladybug/RUNBOOK.md), [Just-in-Time Knowledge: Beyond the Context Window](research/paper.md), [JITK — Just-in-Time Knowledge skill](skills/jitk/README.md), [Just-in-Time Knowledge (JITK)](skills/jitk/SKILL.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)
- Linked from: [Coverage, evidence and warnings](COVERAGE.md), [For deployments using native ingestion, document the actual Scanner, Neuron Connector and storage destination, including their installed locations, configuration and invocation. These are deployment details of the same \[Parse → Emit contract\](contracts/native-ingestion.md), not separate processing stages. The implementation inventory below describes the standalone Python library.](ENVIRONMENT.md), [For native ingestion, execute the Scanner with the appropriate Neuron Connector and destination, following the \[Parse → Emit contract\](contracts/native-ingestion.md). A successful native storage acknowledgement ends ingestion. The examples below describe direct library usage and historical host workflows, not mandatory stages of native ingestion.](RUNBOOK.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Agent reference — Knowledge Positions library](agent.md), [Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md), [Knowledge Positions](docs/python-library-guide.md), [Just-in-Time Knowledge: Beyond the Context Window](research/paper.md), [JITK — Just-in-Time Knowledge skill](skills/jitk/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-014

**[Roadmap](ROADMAP.md)**

- Links to: [Native ingestion — canonical boundary](ARCHITECTURE.md), [Attribution](ATTRIBUTION.md), [Coverage, evidence and warnings](COVERAGE.md), [For deployments using native ingestion, document the actual Scanner, Neuron Connector and storage destination, including their installed locations, configuration and invocation. These are deployment details of the same \[Parse → Emit contract\](contracts/native-ingestion.md), not separate processing stages. The implementation inventory below describes the standalone Python library.](ENVIRONMENT.md), [Mission](MISSION.md), [For native ingestion, execute the Scanner with the appropriate Neuron Connector and destination, following the \[Parse → Emit contract\](contracts/native-ingestion.md). A successful native storage acknowledgement ends ingestion. The examples below describe direct library usage and historical host workflows, not mandatory stages of native ingestion.](RUNBOOK.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Mandatory MCP operational conformance checklist (SDF-MCP-02)](conformance/mcp-operational-checklist.md), [Independent SDF improvement review](conformance/sdf-independent-review.md), [JITK SDF public MCP contract (1.3.0)](contracts/mcp-operations.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [12. Implementer's cookbook](docs/implementer-guide.md), [Run Ladybug JITK](research/ladybug/RUNBOOK.md)
- Linked from: [Native ingestion — canonical boundary](ARCHITECTURE.md), [Backlog](BACKLOG.md), [Knowledge Positions](docs/python-library-guide.md)

### node-015

**[For native ingestion, execute the Scanner with the appropriate Neuron Connector and destination, following the \[Parse → Emit contract\](contracts/native-ingestion.md). A successful native storage acknowledgement ends ingestion. The examples below describe direct library usage and historical host workflows, not mandatory stages of native ingestion.](RUNBOOK.md)**

- Links to: [Core Knowledge Vocabulary](CORE_VOCABULARY.md), [Coverage, evidence and warnings](COVERAGE.md), [For deployments using native ingestion, document the actual Scanner, Neuron Connector and storage destination, including their installed locations, configuration and invocation. These are deployment details of the same \[Parse → Emit contract\](contracts/native-ingestion.md), not separate processing stages. The implementation inventory below describes the standalone Python library.](ENVIRONMENT.md), [Precise location and access signals](LOCATION_ACCESS.md), [Knowledge Positions](README.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Native ingestion contract — Parse → Emit](contracts/native-ingestion.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md), [GPS experiment: cold-context retrieval](examples/gps/README.md), [Rust — existing native components](languages/rust/README.md), [Just-in-Time Knowledge: Beyond the Context Window](research/paper.md)
- Linked from: [Native ingestion — canonical boundary](ARCHITECTURE.md), [For deployments using native ingestion, document the actual Scanner, Neuron Connector and storage destination, including their installed locations, configuration and invocation. These are deployment details of the same \[Parse → Emit contract\](contracts/native-ingestion.md), not separate processing stages. The implementation inventory below describes the standalone Python library.](ENVIRONMENT.md), [Roadmap](ROADMAP.md), [Agent reference — Knowledge Positions library](agent.md), [Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md), [Knowledge Positions](docs/python-library-guide.md), [Just-in-Time Knowledge — research manuscript](research/README.md), [Just-in-Time Knowledge: Beyond the Context Window](research/paper.md)

### node-016

**[Comparative implementation reporting](SDF/COMPARATIVE-REPORTING.md)**

- Links to: [Implementation verification and lessons learned](SDF/IMPLEMENTATION-VERIFICATION-AND-LESSONS.md)
- Linked from: [Implementation verification and lessons learned](SDF/IMPLEMENTATION-VERIFICATION-AND-LESSONS.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Check your work](conformance/README.md)

### node-017

**[Implementation verification and lessons learned](SDF/IMPLEMENTATION-VERIFICATION-AND-LESSONS.md)**

- Links to: [Comparative implementation reporting](SDF/COMPARATIVE-REPORTING.md), [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md), [Native ingestion contract — Parse → Emit](contracts/native-ingestion.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [Ladybug — lessons learned and applied](research/ladybug/LESSONS-LEARNED-AND-APPLIED.md), [MCP operational acceptance — native skills](research/ladybug/MCP-ACCEPTANCE.md), [Run Ladybug JITK](research/ladybug/RUNBOOK.md)
- Linked from: [Comparative implementation reporting](SDF/COMPARATIVE-REPORTING.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Check your work](conformance/README.md), [Mandatory installation and update contract (SDF-INSTALL-01)](conformance/install-update-checklist.md), [Mandatory MCP operational conformance checklist (SDF-MCP-02)](conformance/mcp-operational-checklist.md), [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md), [Ladybug — lessons learned and applied](research/ladybug/LESSONS-LEARNED-AND-APPLIED.md)

### node-018

**[Public checklist — historical relationship provenance](SDF/INVESTIGATION-editorial-relationship-provenance-TODO.md)**

- Links to: [Public technical note — historical paper navigation](SDF/INVESTIGATION-editorial-relationship-provenance.md), [Reconstructing Knowledge Positions in another language](SDF/examples/README.md)
- Linked from: —

### node-019

**[Public technical note — historical paper navigation](SDF/INVESTIGATION-editorial-relationship-provenance.md)**

- Links to: —
- Linked from: [Public checklist — historical relationship provenance](SDF/INVESTIGATION-editorial-relationship-provenance-TODO.md)

### node-020

**[Knowledge Positions — Software Development Framework (SDF)](SDF/README.md)**

- Links to: [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.5.md), [Knowledge Graph Relationships: The Useful 80%](Knowledge_Graph_Relationships_and_Enrichment.md), [Knowledge Positions](README.md), [Comparative implementation reporting](SDF/COMPARATIVE-REPORTING.md), [Implementation verification and lessons learned](SDF/IMPLEMENTATION-VERIFICATION-AND-LESSONS.md), [Reconstructing Knowledge Positions in another language](SDF/examples/README.md), [Check your work](conformance/README.md), [Mandatory installation and update contract (SDF-INSTALL-01)](conformance/install-update-checklist.md), [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md), [Contracts](contracts/README.md), [3. One logical record: the representation contract](contracts/common-record.md), [0. FIRST LAW — the entire mechanism before any implementation detail](contracts/first-law.md), [JITK SDF public MCP contract (1.3.0)](contracts/mcp-operations.md), [Native ingestion contract — Parse → Emit](contracts/native-ingestion.md), [8. Public SDK operations — required semantics, arbitrary language syntax](contracts/public-operations.md), [Core behavior](core/README.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [Implementation and operational guidance](docs/README.md), [For the logical architecture rather than this implementation inventory, see \[Understanding JITK\](jitk-architecture-and-ingestion.md). Ordinary deterministic operations are usable without a generative LLM; optional host background integration is distinct from installed library functionality.](docs/component-and-capability-map.md), [12. Implementer's cookbook](docs/implementer-guide.md), [JITK operational MCP template — target kits](docs/operational-mcp-template.md), [13. Resonance — UKC/1 optional learned-use profile](docs/resonance.md), [Knowledge Positions examples and expected results](examples/README.md), [Native deterministic enrichment and maintenance — executable SDF example](examples/native-lifecycle/README.md), [Rust — existing native components](languages/rust/README.md), [Methods](methods/README.md), [The paper](paper/README.md), [Readers and parser mappings](readers/README.md), [ClickHouse JITK](research/clickhouse/README.md), [ClickHouse JITK runbook](research/clickhouse/RUNBOOK.md), [GraphRAG JITK](research/graphrag/README.md), [GraphRAG JITK runbook](research/graphrag/RUNBOOK.md), [Ladybug JITK](research/ladybug/README.md), [Run Ladybug JITK](research/ladybug/RUNBOOK.md), [OmniGraph representation of Knowledge Positions](research/omnigraph/README.md), [Runbook — install by copying files](research/omnigraph/RUNBOOK.md), [OpenTelemetry JITK](research/opentelemetry/README.md), [OpenTelemetry JITK runbook](research/opentelemetry/RUNBOOK.md), [Just-in-Time Knowledge: Beyond the Context Window](research/paper.md), [SQLite JITK](research/sqlite/README.md), [SQLite JITK runbook](research/sqlite/RUNBOOK.md), [JITK — Just-in-Time Knowledge skill](skills/jitk/README.md), [Just-in-Time Knowledge (JITK)](skills/jitk/SKILL.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)
- Linked from: [Native ingestion — canonical boundary](ARCHITECTURE.md), [Backlog](BACKLOG.md), [Contributing](CONTRIBUTING.md), [Core Knowledge Vocabulary](CORE_VOCABULARY.md), [Coverage, evidence and warnings](COVERAGE.md), [For deployments using native ingestion, document the actual Scanner, Neuron Connector and storage destination, including their installed locations, configuration and invocation. These are deployment details of the same \[Parse → Emit contract\](contracts/native-ingestion.md), not separate processing stages. The implementation inventory below describes the standalone Python library.](ENVIRONMENT.md), [Precise location and access signals](LOCATION_ACCESS.md), [Mission](MISSION.md), [Knowledge Positions](README.md), [Roadmap](ROADMAP.md), [For native ingestion, execute the Scanner with the appropriate Neuron Connector and destination, following the \[Parse → Emit contract\](contracts/native-ingestion.md). A successful native storage acknowledgement ends ingestion. The examples below describe direct library usage and historical host workflows, not mandatory stages of native ingestion.](RUNBOOK.md), [Check your work](conformance/README.md), [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md), [Contracts](contracts/README.md), [3. One logical record: the representation contract](contracts/common-record.md), [0. FIRST LAW — the entire mechanism before any implementation detail](contracts/first-law.md), [JITK SDF public MCP contract (1.3.0)](contracts/mcp-operations.md), [Native ingestion contract — Parse → Emit](contracts/native-ingestion.md), [8. Public SDK operations — required semantics, arbitrary language syntax](contracts/public-operations.md), [Core behavior](core/README.md), [4. Identity, exact source positions and deterministic equality](core/identity.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [Implementation and operational guidance](docs/README.md), [1. Purpose, sources of authority and normative language](docs/authority-and-evidence.md), [12. Implementer's cookbook](docs/implementer-guide.md), [JITK operational MCP template — target kits](docs/operational-mcp-template.md), [Implementations by language](languages/README.md), [Rust — existing native components](languages/rust/README.md), [Methods](methods/README.md), [The paper](paper/README.md), [Readers and parser mappings](readers/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-021

**[Deterministic recovery of historical Knowledge Positions](SDF/examples/DETERMINISTIC-HISTORICAL-RELOCATION.md)**

- Links to: [Just-in-Time Knowledge: Beyond the Context Window](research/paper.md)
- Linked from: [Reconstructing enrichment state — source and evidence survive; the database does not have to](SDF/examples/DETERMINISTIC-RECONSTRUCTION-HUMAN-REVIEW.md), [Reconstructing Knowledge Positions in another language](SDF/examples/README.md)

### node-022

**[Reconstructing enrichment state — source and evidence survive; the database does not have to](SDF/examples/DETERMINISTIC-RECONSTRUCTION-HUMAN-REVIEW.md)**

- Links to: [Deterministic recovery of historical Knowledge Positions](SDF/examples/DETERMINISTIC-HISTORICAL-RELOCATION.md), [Reconstructing Knowledge Positions in another language](SDF/examples/README.md)
- Linked from: [Reconstructing Knowledge Positions in another language](SDF/examples/README.md)

### node-023

**[Reconstructing Knowledge Positions in another language](SDF/examples/README.md)**

- Links to: [Deterministic recovery of historical Knowledge Positions](SDF/examples/DETERMINISTIC-HISTORICAL-RELOCATION.md), [Reconstructing enrichment state — source and evidence survive; the database does not have to](SDF/examples/DETERMINISTIC-RECONSTRUCTION-HUMAN-REVIEW.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [The paper](paper/README.md)
- Linked from: [Public checklist — historical relationship provenance](SDF/INVESTIGATION-editorial-relationship-provenance-TODO.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Reconstructing enrichment state — source and evidence survive; the database does not have to](SDF/examples/DETERMINISTIC-RECONSTRUCTION-HUMAN-REVIEW.md), [The paper](paper/README.md)

### node-024

**[SDK adapters — existing integrations](adapters/README.md)**

- Links to: [OmniGraph agent startup and delegation (non-normative profile)](adapters/omnigraph/agent-startup.md), [OmniGraph automatic JITK host integration (non-normative profile)](adapters/omnigraph/jitk-host-contract.md), [8. Public SDK operations — required semantics, arbitrary language syntax](contracts/public-operations.md), [For the logical architecture rather than this implementation inventory, see \[Understanding JITK\](jitk-architecture-and-ingestion.md). Ordinary deterministic operations are usable without a generative LLM; optional host background integration is distinct from installed library functionality.](docs/component-and-capability-map.md), [Rust — existing native components](languages/rust/README.md), [6. Deterministic source acquisition and adapters](readers/source-adapters.md)
- Linked from: [Knowledge Positions](README.md), [12. Implementer's cookbook](docs/implementer-guide.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-025

**[OmniGraph agent startup and delegation (non-normative profile)](adapters/omnigraph/agent-startup.md)**

- Links to: —
- Linked from: [SDK adapters — existing integrations](adapters/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-026

**[OmniGraph automatic JITK host integration (non-normative profile)](adapters/omnigraph/jitk-host-contract.md)**

- Links to: —
- Linked from: [SDK adapters — existing integrations](adapters/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-027

**[Agent reference — Knowledge Positions library](agent.md)**

- Links to: [Core Knowledge Vocabulary](CORE_VOCABULARY.md), [Knowledge Positions](README.md), [For native ingestion, execute the Scanner with the appropriate Neuron Connector and destination, following the \[Parse → Emit contract\](contracts/native-ingestion.md). A successful native storage acknowledgement ends ingestion. The examples below describe direct library usage and historical host workflows, not mandatory stages of native ingestion.](RUNBOOK.md)
- Linked from: [Knowledge Positions](docs/python-library-guide.md)

### node-028

**[Knowledge Positions — generic JITK skill package](archive/knowledge-positions-skill-2026-11-21/README.md)**

- Links to: [Knowledge Positions — just in time](archive/knowledge-positions-skill-2026-11-21/SKILL.md), [Optional integration: Just-in-time knowledge (Knowledge Positions)](archive/knowledge-positions-skill-2026-11-21/jitk.md), [OmniGraph skill + append-only Knowledge Positions integration](research/omnigraph/skills/omnigraph-upstream-plus-quatrus/README.md)
- Linked from: —

### node-029

**[Knowledge Positions — just in time](archive/knowledge-positions-skill-2026-11-21/SKILL.md)**

- Links to: —
- Linked from: [Knowledge Positions — generic JITK skill package](archive/knowledge-positions-skill-2026-11-21/README.md)

### node-030

**[Optional integration: Just-in-time knowledge (Knowledge Positions)](archive/knowledge-positions-skill-2026-11-21/jitk.md)**

- Links to: —
- Linked from: [Knowledge Positions — generic JITK skill package](archive/knowledge-positions-skill-2026-11-21/README.md)

### node-031

**[Check your work](conformance/README.md)**

- Links to: [Comparative implementation reporting](SDF/COMPARATIVE-REPORTING.md), [Implementation verification and lessons learned](SDF/IMPLEMENTATION-VERIFICATION-AND-LESSONS.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [3.5 Executed characterization — seven real inputs and one shared record per source](conformance/characterization.md), [Mandatory installation and update contract (SDF-INSTALL-01)](conformance/install-update-checklist.md), [Mandatory MCP operational conformance checklist (SDF-MCP-02)](conformance/mcp-operational-checklist.md), [Reusable MCP red-team personas](conformance/mcp-test-personas.md), [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md), [Scanner-to-Neuron Connector validation checklist](conformance/scanner-emitter-checklist.md), [Independent SDF improvement review](conformance/sdf-independent-review.md), [Mandatory single-source architecture regression (SDF-ARCH-01)](conformance/single-source-checklist.md), [12. Implementer's cookbook](docs/implementer-guide.md), [13. Resonance — UKC/1 optional learned-use profile](docs/resonance.md), [3.2.3 Recovered graph contract: ten algorithms, two additional operations, ten views](methods/graph-contract.md), [3.2.1 Parser fidelity is mandatory: raw input → native parser output → copied OKF values](readers/native-parser-fidelity.md)
- Linked from: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md), [Implementation and operational guidance](docs/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-032

**[3.5 Executed characterization — seven real inputs and one shared record per source](conformance/characterization.md)**

- Links to: —
- Linked from: [Knowledge Positions](README.md), [Check your work](conformance/README.md), [Knowledge Positions examples and expected results](examples/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-033

**[Mandatory installation and update contract (SDF-INSTALL-01)](conformance/install-update-checklist.md)**

- Links to: [Implementation verification and lessons learned](SDF/IMPLEMENTATION-VERIFICATION-AND-LESSONS.md)
- Linked from: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Check your work](conformance/README.md), [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md), [12. Implementer's cookbook](docs/implementer-guide.md)

### node-034

**[Mandatory MCP operational conformance checklist (SDF-MCP-02)](conformance/mcp-operational-checklist.md)**

- Links to: [Implementation verification and lessons learned](SDF/IMPLEMENTATION-VERIFICATION-AND-LESSONS.md)
- Linked from: [Roadmap](ROADMAP.md), [Check your work](conformance/README.md), [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md), [JITK SDF public MCP contract (1.3.0)](contracts/mcp-operations.md), [Agent capability selection and composable traversal (non-normative profile)](methods/agent-capabilities.md)

### node-035

**[Reusable MCP red-team personas](conformance/mcp-test-personas.md)**

- Links to: —
- Linked from: [Check your work](conformance/README.md), [MCP operational acceptance — native skills](research/ladybug/MCP-ACCEPTANCE.md), [Independent red-team overview](research/ladybug/red-team-overview.md)

### node-036

**[10. Mandatory conformance suite: no claims without execution](conformance/requirements.md)**

- Links to: [Implementation verification and lessons learned](SDF/IMPLEMENTATION-VERIFICATION-AND-LESSONS.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Check your work](conformance/README.md), [Mandatory installation and update contract (SDF-INSTALL-01)](conformance/install-update-checklist.md), [Mandatory MCP operational conformance checklist (SDF-MCP-02)](conformance/mcp-operational-checklist.md), [Independent SDF improvement review](conformance/sdf-independent-review.md), [Mandatory single-source architecture regression (SDF-ARCH-01)](conformance/single-source-checklist.md), [3. One logical record: the representation contract](contracts/common-record.md), [JITK SDF public MCP contract (1.3.0)](contracts/mcp-operations.md), [8. Public SDK operations — required semantics, arbitrary language syntax](contracts/public-operations.md), [12. Implementer's cookbook](docs/implementer-guide.md), [13. Resonance — UKC/1 optional learned-use profile](docs/resonance.md), [Native deterministic enrichment and maintenance — executable SDF example](examples/native-lifecycle/README.md)
- Linked from: [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.5.md), [Knowledge Positions](README.md), [Implementation verification and lessons learned](SDF/IMPLEMENTATION-VERIFICATION-AND-LESSONS.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Check your work](conformance/README.md), [8. Public SDK operations — required semantics, arbitrary language syntax](contracts/public-operations.md), [For the logical architecture rather than this implementation inventory, see \[Understanding JITK\](jitk-architecture-and-ingestion.md). Ordinary deterministic operations are usable without a generative LLM; optional host background integration is distinct from installed library functionality.](docs/component-and-capability-map.md), [12. Implementer's cookbook](docs/implementer-guide.md), [13. Resonance — UKC/1 optional learned-use profile](docs/resonance.md), [Knowledge Positions examples and expected results](examples/README.md), [Native deterministic enrichment and maintenance — executable SDF example](examples/native-lifecycle/README.md), [Python SDK — existing library](languages/python/README.md), [Rust — existing native components](languages/rust/README.md), [TypeScript SDK — contract entry point](languages/typescript/README.md), [Methods](methods/README.md), [SDK validation tools](tools/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-037

**[Scanner-to-Neuron Connector validation checklist](conformance/scanner-emitter-checklist.md)**

- Links to: [Native ingestion contract — Parse → Emit](contracts/native-ingestion.md)
- Linked from: [Check your work](conformance/README.md), [Native ingestion contract — Parse → Emit](contracts/native-ingestion.md)

### node-038

**[Independent SDF improvement review](conformance/sdf-independent-review.md)**

- Links to: —
- Linked from: [Backlog](BACKLOG.md), [Coverage, evidence and warnings](COVERAGE.md), [Roadmap](ROADMAP.md), [Check your work](conformance/README.md), [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md), [Rust — existing native components](languages/rust/README.md)

### node-039

**[Mandatory single-source architecture regression (SDF-ARCH-01)](conformance/single-source-checklist.md)**

- Links to: —
- Linked from: [Check your work](conformance/README.md), [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md)

### node-040

**[Contracts](contracts/README.md)**

- Links to: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [3. One logical record: the representation contract](contracts/common-record.md), [0. FIRST LAW — the entire mechanism before any implementation detail](contracts/first-law.md), [JITK SDF public MCP contract (1.3.0)](contracts/mcp-operations.md), [Native ingestion contract — Parse → Emit](contracts/native-ingestion.md), [2. The three positions and fourth-position extension](contracts/positions.md), [8. Public SDK operations — required semantics, arbitrary language syntax](contracts/public-operations.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [12. Implementer's cookbook](docs/implementer-guide.md)
- Linked from: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md)

### node-041

**[3. One logical record: the representation contract](contracts/common-record.md)**

- Links to: [Core Knowledge Vocabulary](CORE_VOCABULARY.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [4. Identity, exact source positions and deterministic equality](core/identity.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [5. Relationship rules and enrichment boundary](core/relations-and-enrichment.md), [12. Implementer's cookbook](docs/implementer-guide.md), [13. Resonance — UKC/1 optional learned-use profile](docs/resonance.md), [3.2.2 Recovered native-to-common translation contract (mandatory; from working code and original research)](readers/native-to-common.md)
- Linked from: [Core Knowledge Vocabulary](CORE_VOCABULARY.md), [Precise location and access signals](LOCATION_ACCESS.md), [Knowledge Positions](README.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md), [Contracts](contracts/README.md), [0. FIRST LAW — the entire mechanism before any implementation detail](contracts/first-law.md), [4. Identity, exact source positions and deterministic equality](core/identity.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [12. Implementer's cookbook](docs/implementer-guide.md), [Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md), [JITK operational MCP template — target kits](docs/operational-mcp-template.md), [3.3 Source → common OKF record → Location / Relation / Proximity: executable examples](examples/source-mappings.md), [Python SDK — existing library](languages/python/README.md), [Rust — existing native components](languages/rust/README.md), [TypeScript SDK — contract entry point](languages/typescript/README.md), [Readers and parser mappings](readers/README.md), [3.2.2 Recovered native-to-common translation contract (mandatory; from working code and original research)](readers/native-to-common.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-042

**[0. FIRST LAW — the entire mechanism before any implementation detail](contracts/first-law.md)**

- Links to: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [3. One logical record: the representation contract](contracts/common-record.md)
- Linked from: [Knowledge Positions](README.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Contracts](contracts/README.md), [12. Implementer's cookbook](docs/implementer-guide.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-043

**[JITK SDF public MCP contract (1.3.0)](contracts/mcp-operations.md)**

- Links to: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Mandatory MCP operational conformance checklist (SDF-MCP-02)](conformance/mcp-operational-checklist.md), [8. Public SDK operations — required semantics, arbitrary language syntax](contracts/public-operations.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [JITK operational MCP template — target kits](docs/operational-mcp-template.md), [13. Resonance — UKC/1 optional learned-use profile](docs/resonance.md)
- Linked from: [Knowledge Positions](README.md), [Roadmap](ROADMAP.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md), [Contracts](contracts/README.md), [8. Public SDK operations — required semantics, arbitrary language syntax](contracts/public-operations.md), [Implementation and operational guidance](docs/README.md), [1. Purpose, sources of authority and normative language](docs/authority-and-evidence.md), [12. Implementer's cookbook](docs/implementer-guide.md), [Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md), [JITK operational MCP template — target kits](docs/operational-mcp-template.md), [Retrieval is not an LLM-only operation. A human, script or application may invoke a supported lookup, traversal, ranking or count directly and receive structured results without any model inference. See \[LLM-independent retrieval in the JITK architecture guide\](../docs/jitk-architecture-and-ingestion.md#example-answering-without-an-llm).](methods/retrieval.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-044

**[Native ingestion contract — Parse → Emit](contracts/native-ingestion.md)**

- Links to: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Scanner-to-Neuron Connector validation checklist](conformance/scanner-emitter-checklist.md), [12. Implementer's cookbook](docs/implementer-guide.md), [Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md)
- Linked from: [Native ingestion — canonical boundary](ARCHITECTURE.md), [For deployments using native ingestion, document the actual Scanner, Neuron Connector and storage destination, including their installed locations, configuration and invocation. These are deployment details of the same \[Parse → Emit contract\](contracts/native-ingestion.md), not separate processing stages. The implementation inventory below describes the standalone Python library.](ENVIRONMENT.md), [Knowledge Positions](README.md), [For native ingestion, execute the Scanner with the appropriate Neuron Connector and destination, following the \[Parse → Emit contract\](contracts/native-ingestion.md). A successful native storage acknowledgement ends ingestion. The examples below describe direct library usage and historical host workflows, not mandatory stages of native ingestion.](RUNBOOK.md), [Implementation verification and lessons learned](SDF/IMPLEMENTATION-VERIFICATION-AND-LESSONS.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Scanner-to-Neuron Connector validation checklist](conformance/scanner-emitter-checklist.md), [Contracts](contracts/README.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [12. Implementer's cookbook](docs/implementer-guide.md), [Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md), [JITK operational MCP template — target kits](docs/operational-mcp-template.md), [Historical Neuron Connector experiment — receive, map, emit](research/neuron-connector/README.md), [Just-in-Time Knowledge: Beyond the Context Window](research/paper.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-045

**[2. The three positions and fourth-position extension](contracts/positions.md)**

- Links to: [13. Resonance — UKC/1 optional learned-use profile](docs/resonance.md)
- Linked from: [Core Knowledge Vocabulary](CORE_VOCABULARY.md), [Contracts](contracts/README.md), [Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-046

**[8. Public SDK operations — required semantics, arbitrary language syntax](contracts/public-operations.md)**

- Links to: [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.5.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md), [JITK SDF public MCP contract (1.3.0)](contracts/mcp-operations.md), [12. Implementer's cookbook](docs/implementer-guide.md), [Retrieval is not an LLM-only operation. A human, script or application may invoke a supported lookup, traversal, ranking or count directly and receive structured results without any model inference. See \[LLM-independent retrieval in the JITK architecture guide\](../docs/jitk-architecture-and-ingestion.md#example-answering-without-an-llm).](methods/retrieval.md)
- Linked from: [Knowledge Positions](README.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [SDK adapters — existing integrations](adapters/README.md), [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md), [Contracts](contracts/README.md), [JITK SDF public MCP contract (1.3.0)](contracts/mcp-operations.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [For the logical architecture rather than this implementation inventory, see \[Understanding JITK\](jitk-architecture-and-ingestion.md). Ordinary deterministic operations are usable without a generative LLM; optional host background integration is distinct from installed library functionality.](docs/component-and-capability-map.md), [12. Implementer's cookbook](docs/implementer-guide.md), [JITK operational MCP template — target kits](docs/operational-mcp-template.md), [Rust — existing native components](languages/rust/README.md), [TypeScript SDK — contract entry point](languages/typescript/README.md), [Methods](methods/README.md), [Retrieval is not an LLM-only operation. A human, script or application may invoke a supported lookup, traversal, ranking or count directly and receive structured results without any model inference. See \[LLM-independent retrieval in the JITK architecture guide\](../docs/jitk-architecture-and-ingestion.md#example-answering-without-an-llm).](methods/retrieval.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-047

**[Core behavior](core/README.md)**

- Links to: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Agent contribution and progressive disclosure (non-normative profile)](core/agent-contribution.md), [4. Identity, exact source positions and deterministic equality](core/identity.md), [3.2.4 Existing location, evolution and recovery: selective behavior, not another ingestion phase](core/known-location-and-recovery.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [3.6 On-touch enrichment and cold reconstruction — essential operational example](core/on-touch-recovery.md), [5. Relationship rules and enrichment boundary](core/relations-and-enrichment.md), [12. Implementer's cookbook](docs/implementer-guide.md)
- Linked from: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md)

### node-048

**[Agent contribution and progressive disclosure (non-normative profile)](core/agent-contribution.md)**

- Links to: [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [Capture and contribution](research/omnigraph/skills/knowledge-positions-omnigraph/references/capture.md)
- Linked from: [Core behavior](core/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-049

**[4. Identity, exact source positions and deterministic equality](core/identity.md)**

- Links to: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [3. One logical record: the representation contract](contracts/common-record.md)
- Linked from: [Knowledge Positions](README.md), [3. One logical record: the representation contract](contracts/common-record.md), [Core behavior](core/README.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [For the logical architecture rather than this implementation inventory, see \[Understanding JITK\](jitk-architecture-and-ingestion.md). Ordinary deterministic operations are usable without a generative LLM; optional host background integration is distinct from installed library functionality.](docs/component-and-capability-map.md), [12. Implementer's cookbook](docs/implementer-guide.md), [Python SDK — existing library](languages/python/README.md), [TypeScript SDK — contract entry point](languages/typescript/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-050

**[3.2.4 Existing location, evolution and recovery: selective behavior, not another ingestion phase](core/known-location-and-recovery.md)**

- Links to: [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md)
- Linked from: [Core behavior](core/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-051

**[11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md)**

- Links to: [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.5.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [3. One logical record: the representation contract](contracts/common-record.md), [Native ingestion contract — Parse → Emit](contracts/native-ingestion.md), [8. Public SDK operations — required semantics, arbitrary language syntax](contracts/public-operations.md), [4. Identity, exact source positions and deterministic equality](core/identity.md), [3.6 On-touch enrichment and cold reconstruction — essential operational example](core/on-touch-recovery.md), [5. Relationship rules and enrichment boundary](core/relations-and-enrichment.md), [12. Implementer's cookbook](docs/implementer-guide.md), [13. Resonance — UKC/1 optional learned-use profile](docs/resonance.md), [Native deterministic enrichment and maintenance — executable SDF example](examples/native-lifecycle/README.md), [Methods](methods/README.md), [3.4 Same stored values, different algorithms — implementation crosswalk](methods/algorithm-crosswalk.md), [3.2.3 Recovered graph contract: ten algorithms, two additional operations, ten views](methods/graph-contract.md), [7. Proximity: useful even when imperfect; never blocking](methods/proximity.md), [Retrieval is not an LLM-only operation. A human, script or application may invoke a supported lookup, traversal, ranking or count directly and receive structured results without any model inference. See \[LLM-independent retrieval in the JITK architecture guide\](../docs/jitk-architecture-and-ingestion.md#example-answering-without-an-llm).](methods/retrieval.md), [Just-in-Time Knowledge: Beyond the Context Window](research/paper.md)
- Linked from: [Native ingestion — canonical boundary](ARCHITECTURE.md), [Core Knowledge Vocabulary](CORE_VOCABULARY.md), [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.3.md), [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.5.md), [Knowledge Graph Relationships: The Useful 80%](Knowledge_Graph_Relationships_and_Enrichment.md), [Precise location and access signals](LOCATION_ACCESS.md), [Knowledge Positions](README.md), [Roadmap](ROADMAP.md), [For native ingestion, execute the Scanner with the appropriate Neuron Connector and destination, following the \[Parse → Emit contract\](contracts/native-ingestion.md). A successful native storage acknowledgement ends ingestion. The examples below describe direct library usage and historical host workflows, not mandatory stages of native ingestion.](RUNBOOK.md), [Implementation verification and lessons learned](SDF/IMPLEMENTATION-VERIFICATION-AND-LESSONS.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Reconstructing Knowledge Positions in another language](SDF/examples/README.md), [Contracts](contracts/README.md), [3. One logical record: the representation contract](contracts/common-record.md), [JITK SDF public MCP contract (1.3.0)](contracts/mcp-operations.md), [Core behavior](core/README.md), [Agent contribution and progressive disclosure (non-normative profile)](core/agent-contribution.md), [3.2.4 Existing location, evolution and recovery: selective behavior, not another ingestion phase](core/known-location-and-recovery.md), [5. Relationship rules and enrichment boundary](core/relations-and-enrichment.md), [12. Implementer's cookbook](docs/implementer-guide.md), [Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md), [JITK operational MCP template — target kits](docs/operational-mcp-template.md), [Knowledge Positions](docs/python-library-guide.md), [13. Resonance — UKC/1 optional learned-use profile](docs/resonance.md), [Native deterministic enrichment and maintenance — executable SDF example](examples/native-lifecycle/README.md), [Rust — existing native components](languages/rust/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-052

**[3.6 On-touch enrichment and cold reconstruction — essential operational example](core/on-touch-recovery.md)**

- Links to: —
- Linked from: [Core behavior](core/README.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-053

**[5. Relationship rules and enrichment boundary](core/relations-and-enrichment.md)**

- Links to: [Core Knowledge Vocabulary](CORE_VOCABULARY.md), [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.5.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md)
- Linked from: [3. One logical record: the representation contract](contracts/common-record.md), [Core behavior](core/README.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-054

**[Implementation and operational guidance](docs/README.md)**

- Links to: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Check your work](conformance/README.md), [JITK SDF public MCP contract (1.3.0)](contracts/mcp-operations.md), [Agent knowledge workflow — optional OmniGraph profile](docs/agent-knowledge-overview.md), [1. Purpose, sources of authority and normative language](docs/authority-and-evidence.md), [For the logical architecture rather than this implementation inventory, see \[Understanding JITK\](jitk-architecture-and-ingestion.md). Ordinary deterministic operations are usable without a generative LLM; optional host background integration is distinct from installed library functionality.](docs/component-and-capability-map.md), [12. Implementer's cookbook](docs/implementer-guide.md), [Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md), [Knowledge Positions](docs/python-library-guide.md), [13. Resonance — UKC/1 optional learned-use profile](docs/resonance.md), [SDK reference use in an OmniGraph agent (non-normative)](docs/sdk-reference-usage.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)
- Linked from: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md)

### node-055

**[Agent knowledge workflow — optional OmniGraph profile](docs/agent-knowledge-overview.md)**

- Links to: —
- Linked from: [Implementation and operational guidance](docs/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-056

**[1. Purpose, sources of authority and normative language](docs/authority-and-evidence.md)**

- Links to: [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.5.md), [Knowledge Graph Relationships: The Useful 80%](Knowledge_Graph_Relationships_and_Enrichment.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [JITK SDF public MCP contract (1.3.0)](contracts/mcp-operations.md), [Original GPS experiment: evidence and replay](research/EXPERIMENT.md), [Just-in-Time Knowledge: Beyond the Context Window](research/paper.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)
- Linked from: [Implementation and operational guidance](docs/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-057

**[For the logical architecture rather than this implementation inventory, see \[Understanding JITK\](jitk-architecture-and-ingestion.md). Ordinary deterministic operations are usable without a generative LLM; optional host background integration is distinct from installed library functionality.](docs/component-and-capability-map.md)**

- Links to: [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md), [8. Public SDK operations — required semantics, arbitrary language syntax](contracts/public-operations.md), [4. Identity, exact source positions and deterministic equality](core/identity.md), [Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md), [JITK operational MCP template — target kits](docs/operational-mcp-template.md), [Rust — existing native components](languages/rust/README.md), [TypeScript SDK — contract entry point](languages/typescript/README.md), [3.2.2 Recovered native-to-common translation contract (mandatory; from working code and original research)](readers/native-to-common.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)
- Linked from: [For deployments using native ingestion, document the actual Scanner, Neuron Connector and storage destination, including their installed locations, configuration and invocation. These are deployment details of the same \[Parse → Emit contract\](contracts/native-ingestion.md), not separate processing stages. The implementation inventory below describes the standalone Python library.](ENVIRONMENT.md), [Knowledge Positions](README.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [SDK adapters — existing integrations](adapters/README.md), [Implementation and operational guidance](docs/README.md), [Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md), [Python SDK — existing library](languages/python/README.md), [Rust — existing native components](languages/rust/README.md), [TypeScript SDK — contract entry point](languages/typescript/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-058

**[12. Implementer's cookbook](docs/implementer-guide.md)**

- Links to: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [SDK adapters — existing integrations](adapters/README.md), [Mandatory installation and update contract (SDF-INSTALL-01)](conformance/install-update-checklist.md), [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md), [3. One logical record: the representation contract](contracts/common-record.md), [0. FIRST LAW — the entire mechanism before any implementation detail](contracts/first-law.md), [JITK SDF public MCP contract (1.3.0)](contracts/mcp-operations.md), [Native ingestion contract — Parse → Emit](contracts/native-ingestion.md), [8. Public SDK operations — required semantics, arbitrary language syntax](contracts/public-operations.md), [4. Identity, exact source positions and deterministic equality](core/identity.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [JITK operational MCP template — target kits](docs/operational-mcp-template.md), [13. Resonance — UKC/1 optional learned-use profile](docs/resonance.md), [Native deterministic enrichment and maintenance — executable SDF example](examples/native-lifecycle/README.md), [3.3 Source → common OKF record → Location / Relation / Proximity: executable examples](examples/source-mappings.md), [Methods](methods/README.md), [3.2.3 Recovered graph contract: ten algorithms, two additional operations, ten views](methods/graph-contract.md)
- Linked from: [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.3.md), [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.5.md), [Knowledge Positions](README.md), [Roadmap](ROADMAP.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Check your work](conformance/README.md), [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md), [Contracts](contracts/README.md), [3. One logical record: the representation contract](contracts/common-record.md), [Native ingestion contract — Parse → Emit](contracts/native-ingestion.md), [8. Public SDK operations — required semantics, arbitrary language syntax](contracts/public-operations.md), [Core behavior](core/README.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [Implementation and operational guidance](docs/README.md), [JITK operational MCP template — target kits](docs/operational-mcp-template.md), [Knowledge Positions](docs/python-library-guide.md), [Native deterministic enrichment and maintenance — executable SDF example](examples/native-lifecycle/README.md), [Implementations by language](languages/README.md), [Rust — existing native components](languages/rust/README.md), [Readers and parser mappings](readers/README.md), [Historical Neuron Connector experiment — receive, map, emit](research/neuron-connector/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-059

**[Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md)**

- Links to: [For deployments using native ingestion, document the actual Scanner, Neuron Connector and storage destination, including their installed locations, configuration and invocation. These are deployment details of the same \[Parse → Emit contract\](contracts/native-ingestion.md), not separate processing stages. The implementation inventory below describes the standalone Python library.](ENVIRONMENT.md), [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.5.md), [Knowledge Graph Relationships: The Useful 80%](Knowledge_Graph_Relationships_and_Enrichment.md), [Knowledge Positions](README.md), [For native ingestion, execute the Scanner with the appropriate Neuron Connector and destination, following the \[Parse → Emit contract\](contracts/native-ingestion.md). A successful native storage acknowledgement ends ingestion. The examples below describe direct library usage and historical host workflows, not mandatory stages of native ingestion.](RUNBOOK.md), [3. One logical record: the representation contract](contracts/common-record.md), [JITK SDF public MCP contract (1.3.0)](contracts/mcp-operations.md), [Native ingestion contract — Parse → Emit](contracts/native-ingestion.md), [2. The three positions and fourth-position extension](contracts/positions.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [For the logical architecture rather than this implementation inventory, see \[Understanding JITK\](jitk-architecture-and-ingestion.md). Ordinary deterministic operations are usable without a generative LLM; optional host background integration is distinct from installed library functionality.](docs/component-and-capability-map.md), [Retrieval is not an LLM-only operation. A human, script or application may invoke a supported lookup, traversal, ranking or count directly and receive structured results without any model inference. See \[LLM-independent retrieval in the JITK architecture guide\](../docs/jitk-architecture-and-ingestion.md#example-answering-without-an-llm).](methods/retrieval.md), [Just-in-Time Knowledge: Beyond the Context Window](research/paper.md), [Just-in-Time Knowledge (JITK)](skills/jitk/SKILL.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)
- Linked from: [Native ingestion — canonical boundary](ARCHITECTURE.md), [For deployments using native ingestion, document the actual Scanner, Neuron Connector and storage destination, including their installed locations, configuration and invocation. These are deployment details of the same \[Parse → Emit contract\](contracts/native-ingestion.md), not separate processing stages. The implementation inventory below describes the standalone Python library.](ENVIRONMENT.md), [Mission](MISSION.md), [Knowledge Positions](README.md), [For native ingestion, execute the Scanner with the appropriate Neuron Connector and destination, following the \[Parse → Emit contract\](contracts/native-ingestion.md). A successful native storage acknowledgement ends ingestion. The examples below describe direct library usage and historical host workflows, not mandatory stages of native ingestion.](RUNBOOK.md), [Native ingestion contract — Parse → Emit](contracts/native-ingestion.md), [Implementation and operational guidance](docs/README.md), [For the logical architecture rather than this implementation inventory, see \[Understanding JITK\](jitk-architecture-and-ingestion.md). Ordinary deterministic operations are usable without a generative LLM; optional host background integration is distinct from installed library functionality.](docs/component-and-capability-map.md), [Retrieval is not an LLM-only operation. A human, script or application may invoke a supported lookup, traversal, ranking or count directly and receive structured results without any model inference. See \[LLM-independent retrieval in the JITK architecture guide\](../docs/jitk-architecture-and-ingestion.md#example-answering-without-an-llm).](methods/retrieval.md), [Just-in-Time Knowledge: Beyond the Context Window](research/paper.md)

### node-060

**[JITK operational MCP template — target kits](docs/operational-mcp-template.md)**

- Links to: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [3. One logical record: the representation contract](contracts/common-record.md), [JITK SDF public MCP contract (1.3.0)](contracts/mcp-operations.md), [Native ingestion contract — Parse → Emit](contracts/native-ingestion.md), [8. Public SDK operations — required semantics, arbitrary language syntax](contracts/public-operations.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [12. Implementer's cookbook](docs/implementer-guide.md), [13. Resonance — UKC/1 optional learned-use profile](docs/resonance.md), [Rust — existing native components](languages/rust/README.md)
- Linked from: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [JITK SDF public MCP contract (1.3.0)](contracts/mcp-operations.md), [For the logical architecture rather than this implementation inventory, see \[Understanding JITK\](jitk-architecture-and-ingestion.md). Ordinary deterministic operations are usable without a generative LLM; optional host background integration is distinct from installed library functionality.](docs/component-and-capability-map.md), [12. Implementer's cookbook](docs/implementer-guide.md)

### node-061

**[Knowledge Positions](docs/python-library-guide.md)**

- Links to: [Native ingestion — canonical boundary](ARCHITECTURE.md), [Attribution](ATTRIBUTION.md), [Backlog](BACKLOG.md), [Contributing](CONTRIBUTING.md), [Core Knowledge Vocabulary](CORE_VOCABULARY.md), [For deployments using native ingestion, document the actual Scanner, Neuron Connector and storage destination, including their installed locations, configuration and invocation. These are deployment details of the same \[Parse → Emit contract\](contracts/native-ingestion.md), not separate processing stages. The implementation inventory below describes the standalone Python library.](ENVIRONMENT.md), [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.3.md), [Knowledge Graph Relationships: The Useful 80%](Knowledge_Graph_Relationships_and_Enrichment.md), [Precise location and access signals](LOCATION_ACCESS.md), [Mission](MISSION.md), [Knowledge Positions](README.md), [Roadmap](ROADMAP.md), [For native ingestion, execute the Scanner with the appropriate Neuron Connector and destination, following the \[Parse → Emit contract\](contracts/native-ingestion.md). A successful native storage acknowledgement ends ingestion. The examples below describe direct library usage and historical host workflows, not mandatory stages of native ingestion.](RUNBOOK.md), [Agent reference — Knowledge Positions library](agent.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [12. Implementer's cookbook](docs/implementer-guide.md), [GPS experiment: cold-context retrieval](examples/gps/README.md), [Section-addressed JIT Knowledge — alpha](research/alpha/README.md), [Just-in-Time Knowledge: Beyond the Context Window](research/paper.md)
- Linked from: [Native ingestion — canonical boundary](ARCHITECTURE.md), [Core Knowledge Vocabulary](CORE_VOCABULARY.md), [Knowledge Positions](README.md), [Implementation and operational guidance](docs/README.md)

### node-062

**[13. Resonance — UKC/1 optional learned-use profile](docs/resonance.md)**

- Links to: [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.5.md), [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md)
- Linked from: [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.3.md), [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.5.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Check your work](conformance/README.md), [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md), [3. One logical record: the representation contract](contracts/common-record.md), [JITK SDF public MCP contract (1.3.0)](contracts/mcp-operations.md), [2. The three positions and fourth-position extension](contracts/positions.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [Implementation and operational guidance](docs/README.md), [12. Implementer's cookbook](docs/implementer-guide.md), [JITK operational MCP template — target kits](docs/operational-mcp-template.md), [Native deterministic enrichment and maintenance — executable SDF example](examples/native-lifecycle/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-063

**[SDK reference use in an OmniGraph agent (non-normative)](docs/sdk-reference-usage.md)**

- Links to: [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)
- Linked from: [Implementation and operational guidance](docs/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-064

**[Knowledge Positions examples and expected results](examples/README.md)**

- Links to: [3.5 Executed characterization — seven real inputs and one shared record per source](conformance/characterization.md), [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md), [GPS experiment: cold-context retrieval](examples/gps/README.md), [Native deterministic enrichment and maintenance — executable SDF example](examples/native-lifecycle/README.md), [3.3 Source → common OKF record → Location / Relation / Proximity: executable examples](examples/source-mappings.md), [3.4 Same stored values, different algorithms — implementation crosswalk](methods/algorithm-crosswalk.md), [3.2.1 Parser fidelity is mandatory: raw input → native parser output → copied OKF values](readers/native-parser-fidelity.md), [3.2.2 Recovered native-to-common translation contract (mandatory; from working code and original research)](readers/native-to-common.md), [Original GPS experiment: evidence and replay](research/EXPERIMENT.md)
- Linked from: [Knowledge Positions](README.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-065

**[GPS experiment: cold-context retrieval](examples/gps/README.md)**

- Links to: [Coverage, evidence and warnings](COVERAGE.md)
- Linked from: [Coverage, evidence and warnings](COVERAGE.md), [Knowledge Positions](README.md), [For native ingestion, execute the Scanner with the appropriate Neuron Connector and destination, following the \[Parse → Emit contract\](contracts/native-ingestion.md). A successful native storage acknowledgement ends ingestion. The examples below describe direct library usage and historical host workflows, not mandatory stages of native ingestion.](RUNBOOK.md), [Knowledge Positions](docs/python-library-guide.md), [Knowledge Positions examples and expected results](examples/README.md), [Original GPS experiment: evidence and replay](research/EXPERIMENT.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-066

**[Native deterministic enrichment and maintenance — executable SDF example](examples/native-lifecycle/README.md)**

- Links to: [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [12. Implementer's cookbook](docs/implementer-guide.md), [13. Resonance — UKC/1 optional learned-use profile](docs/resonance.md)
- Linked from: [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.5.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [12. Implementer's cookbook](docs/implementer-guide.md), [Knowledge Positions examples and expected results](examples/README.md)

### node-067

**[3.3 Source → common OKF record → Location / Relation / Proximity: executable examples](examples/source-mappings.md)**

- Links to: [3. One logical record: the representation contract](contracts/common-record.md)
- Linked from: [Knowledge Positions](README.md), [12. Implementer's cookbook](docs/implementer-guide.md), [Knowledge Positions examples and expected results](examples/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-068

**[Implementations by language](languages/README.md)**

- Links to: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [12. Implementer's cookbook](docs/implementer-guide.md), [Python SDK — existing library](languages/python/README.md), [Rust — existing native components](languages/rust/README.md), [TypeScript SDK — contract entry point](languages/typescript/README.md)
- Linked from: —

### node-069

**[Python SDK — existing library](languages/python/README.md)**

- Links to: [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md), [3. One logical record: the representation contract](contracts/common-record.md), [4. Identity, exact source positions and deterministic equality](core/identity.md), [For the logical architecture rather than this implementation inventory, see \[Understanding JITK\](jitk-architecture-and-ingestion.md). Ordinary deterministic operations are usable without a generative LLM; optional host background integration is distinct from installed library functionality.](docs/component-and-capability-map.md)
- Linked from: [Knowledge Positions](README.md), [Implementations by language](languages/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-070

**[Rust — existing native components](languages/rust/README.md)**

- Links to: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md), [Independent SDF improvement review](conformance/sdf-independent-review.md), [3. One logical record: the representation contract](contracts/common-record.md), [8. Public SDK operations — required semantics, arbitrary language syntax](contracts/public-operations.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [For the logical architecture rather than this implementation inventory, see \[Understanding JITK\](jitk-architecture-and-ingestion.md). Ordinary deterministic operations are usable without a generative LLM; optional host background integration is distinct from installed library functionality.](docs/component-and-capability-map.md), [12. Implementer's cookbook](docs/implementer-guide.md)
- Linked from: [For deployments using native ingestion, document the actual Scanner, Neuron Connector and storage destination, including their installed locations, configuration and invocation. These are deployment details of the same \[Parse → Emit contract\](contracts/native-ingestion.md), not separate processing stages. The implementation inventory below describes the standalone Python library.](ENVIRONMENT.md), [Knowledge Positions](README.md), [For native ingestion, execute the Scanner with the appropriate Neuron Connector and destination, following the \[Parse → Emit contract\](contracts/native-ingestion.md). A successful native storage acknowledgement ends ingestion. The examples below describe direct library usage and historical host workflows, not mandatory stages of native ingestion.](RUNBOOK.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [SDK adapters — existing integrations](adapters/README.md), [For the logical architecture rather than this implementation inventory, see \[Understanding JITK\](jitk-architecture-and-ingestion.md). Ordinary deterministic operations are usable without a generative LLM; optional host background integration is distinct from installed library functionality.](docs/component-and-capability-map.md), [JITK operational MCP template — target kits](docs/operational-mcp-template.md), [Implementations by language](languages/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-071

**[TypeScript SDK — contract entry point](languages/typescript/README.md)**

- Links to: [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md), [3. One logical record: the representation contract](contracts/common-record.md), [8. Public SDK operations — required semantics, arbitrary language syntax](contracts/public-operations.md), [4. Identity, exact source positions and deterministic equality](core/identity.md), [For the logical architecture rather than this implementation inventory, see \[Understanding JITK\](jitk-architecture-and-ingestion.md). Ordinary deterministic operations are usable without a generative LLM; optional host background integration is distinct from installed library functionality.](docs/component-and-capability-map.md)
- Linked from: [Knowledge Positions](README.md), [For the logical architecture rather than this implementation inventory, see \[Understanding JITK\](jitk-architecture-and-ingestion.md). Ordinary deterministic operations are usable without a generative LLM; optional host background integration is distinct from installed library functionality.](docs/component-and-capability-map.md), [Implementations by language](languages/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-072

**[Methods](methods/README.md)**

- Links to: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md), [8. Public SDK operations — required semantics, arbitrary language syntax](contracts/public-operations.md), [Agent capability selection and composable traversal (non-normative profile)](methods/agent-capabilities.md), [Agent knowledge-access decisions (non-normative profile)](methods/agent-knowledge-access.md), [3.4 Same stored values, different algorithms — implementation crosswalk](methods/algorithm-crosswalk.md), [3.2.3 Recovered graph contract: ten algorithms, two additional operations, ten views](methods/graph-contract.md), [OmniGraph-first discovery policy (non-normative profile)](methods/local-discovery-priority.md), [7. Proximity: useful even when imperfect; never blocking](methods/proximity.md), [Retrieval is not an LLM-only operation. A human, script or application may invoke a supported lookup, traversal, ranking or count directly and receive structured results without any model inference. See \[LLM-independent retrieval in the JITK architecture guide\](../docs/jitk-architecture-and-ingestion.md#example-answering-without-an-llm).](methods/retrieval.md)
- Linked from: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [12. Implementer's cookbook](docs/implementer-guide.md)

### node-073

**[Agent capability selection and composable traversal (non-normative profile)](methods/agent-capabilities.md)**

- Links to: [Mandatory MCP operational conformance checklist (SDF-MCP-02)](conformance/mcp-operational-checklist.md)
- Linked from: [Methods](methods/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-074

**[Agent knowledge-access decisions (non-normative profile)](methods/agent-knowledge-access.md)**

- Links to: —
- Linked from: [Methods](methods/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-075

**[3.4 Same stored values, different algorithms — implementation crosswalk](methods/algorithm-crosswalk.md)**

- Links to: —
- Linked from: [Knowledge Positions](README.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [Knowledge Positions examples and expected results](examples/README.md), [Methods](methods/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-076

**[3.2.3 Recovered graph contract: ten algorithms, two additional operations, ten views](methods/graph-contract.md)**

- Links to: —
- Linked from: [Core Knowledge Vocabulary](CORE_VOCABULARY.md), [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.3.md), [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.5.md), [Check your work](conformance/README.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [12. Implementer's cookbook](docs/implementer-guide.md), [Methods](methods/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-077

**[OmniGraph-first discovery policy (non-normative profile)](methods/local-discovery-priority.md)**

- Links to: —
- Linked from: [Methods](methods/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-078

**[7. Proximity: useful even when imperfect; never blocking](methods/proximity.md)**

- Links to: —
- Linked from: [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [Methods](methods/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-079

**[Retrieval is not an LLM-only operation. A human, script or application may invoke a supported lookup, traversal, ranking or count directly and receive structured results without any model inference. See \[LLM-independent retrieval in the JITK architecture guide\](../docs/jitk-architecture-and-ingestion.md#example-answering-without-an-llm).](methods/retrieval.md)**

- Links to: [JITK SDF public MCP contract (1.3.0)](contracts/mcp-operations.md), [8. Public SDK operations — required semantics, arbitrary language syntax](contracts/public-operations.md), [Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md)
- Linked from: [8. Public SDK operations — required semantics, arbitrary language syntax](contracts/public-operations.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md), [Methods](methods/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-080

**[The paper](paper/README.md)**

- Links to: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Reconstructing Knowledge Positions in another language](SDF/examples/README.md), [Just-in-Time Knowledge: Beyond the Context Window](research/paper.md)
- Linked from: [Knowledge Positions](README.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Reconstructing Knowledge Positions in another language](SDF/examples/README.md)

### node-081

**[Readers and parser mappings](readers/README.md)**

- Links to: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [3. One logical record: the representation contract](contracts/common-record.md), [12. Implementer's cookbook](docs/implementer-guide.md), [3.2.1 Parser fidelity is mandatory: raw input → native parser output → copied OKF values](readers/native-parser-fidelity.md), [3.2.2 Recovered native-to-common translation contract (mandatory; from working code and original research)](readers/native-to-common.md), [6. Deterministic source acquisition and adapters](readers/source-adapters.md)
- Linked from: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md)

### node-082

**[3.2.1 Parser fidelity is mandatory: raw input → native parser output → copied OKF values](readers/native-parser-fidelity.md)**

- Links to: —
- Linked from: [Knowledge Positions](README.md), [Check your work](conformance/README.md), [Knowledge Positions examples and expected results](examples/README.md), [Readers and parser mappings](readers/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-083

**[3.2.2 Recovered native-to-common translation contract (mandatory; from working code and original research)](readers/native-to-common.md)**

- Links to: [3. One logical record: the representation contract](contracts/common-record.md)
- Linked from: [Knowledge Positions](README.md), [3. One logical record: the representation contract](contracts/common-record.md), [For the logical architecture rather than this implementation inventory, see \[Understanding JITK\](jitk-architecture-and-ingestion.md). Ordinary deterministic operations are usable without a generative LLM; optional host background integration is distinct from installed library functionality.](docs/component-and-capability-map.md), [Knowledge Positions examples and expected results](examples/README.md), [Readers and parser mappings](readers/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-084

**[6. Deterministic source acquisition and adapters](readers/source-adapters.md)**

- Links to: —
- Linked from: [Knowledge Positions](README.md), [SDK adapters — existing integrations](adapters/README.md), [Readers and parser mappings](readers/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-085

**[Architecture in motion — companion to the research paper](research/ARCHITECTURE_VIEWS.md)**

- Links to: [Precise location and access signals](LOCATION_ACCESS.md)
- Linked from: [Just-in-Time Knowledge — research manuscript](research/README.md), [Just-in-Time Knowledge: Beyond the Context Window](research/paper.md)

### node-086

**[Original GPS experiment: evidence and replay](research/EXPERIMENT.md)**

- Links to: [GPS experiment: cold-context retrieval](examples/gps/README.md)
- Linked from: [Knowledge Positions](README.md), [1. Purpose, sources of authority and normative language](docs/authority-and-evidence.md), [Knowledge Positions examples and expected results](examples/README.md), [Just-in-Time Knowledge — research manuscript](research/README.md), [Just-in-Time Knowledge: Beyond the Context Window](research/paper.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-087

**[Just-in-Time Knowledge — research manuscript](research/README.md)**

- Links to: [For native ingestion, execute the Scanner with the appropriate Neuron Connector and destination, following the \[Parse → Emit contract\](contracts/native-ingestion.md). A successful native storage acknowledgement ends ingestion. The examples below describe direct library usage and historical host workflows, not mandatory stages of native ingestion.](RUNBOOK.md), [Architecture in motion — companion to the research paper](research/ARCHITECTURE_VIEWS.md), [Original GPS experiment: evidence and replay](research/EXPERIMENT.md), [Section-addressed JIT Knowledge — alpha](research/alpha/README.md), [Just-in-Time Knowledge: Beyond the Context Window](research/paper.md)
- Linked from: —

### node-088

**[Section-addressed JIT Knowledge — alpha](research/alpha/README.md)**

- Links to: [Precise location and access signals](LOCATION_ACCESS.md)
- Linked from: [Precise location and access signals](LOCATION_ACCESS.md), [Knowledge Positions](docs/python-library-guide.md), [Just-in-Time Knowledge — research manuscript](research/README.md)

### node-089

**[Alpha evidence — two real manuscript excerpts](research/alpha/example/SUMMARY.md)**

- Links to: [14. Getting started: from an empty graph to working knowledge \[EKC:27\]](research/alpha/example/okf/EKC-27.md), [15. Execution-boundary capture: persistence cannot be an optional thought \[EKC:28\]](research/alpha/example/okf/EKC-28.md), [14. Getting started: from an empty graph to working knowledge \[EKC:27\]](research/alpha/fixture/paper.md)
- Linked from: —

### node-090

**[14. Getting started: from an empty graph to working knowledge \[EKC:27\]](research/alpha/example/okf/EKC-27.md)**

- Links to: —
- Linked from: [Alpha evidence — two real manuscript excerpts](research/alpha/example/SUMMARY.md), [15. Execution-boundary capture: persistence cannot be an optional thought \[EKC:28\]](research/alpha/example/okf/EKC-28.md)

### node-091

**[15. Execution-boundary capture: persistence cannot be an optional thought \[EKC:28\]](research/alpha/example/okf/EKC-28.md)**

- Links to: [14. Getting started: from an empty graph to working knowledge \[EKC:27\]](research/alpha/example/okf/EKC-27.md)
- Linked from: [Alpha evidence — two real manuscript excerpts](research/alpha/example/SUMMARY.md)

### node-092

**[14. Getting started: from an empty graph to working knowledge \[EKC:27\]](research/alpha/fixture/paper.md)**

- Links to: —
- Linked from: [Alpha evidence — two real manuscript excerpts](research/alpha/example/SUMMARY.md)

### node-093

**[ClickHouse JITK](research/clickhouse/README.md)**

- Links to: [ClickHouse JITK runbook](research/clickhouse/RUNBOOK.md)
- Linked from: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md)

### node-094

**[ClickHouse JITK runbook](research/clickhouse/RUNBOOK.md)**

- Links to: —
- Linked from: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [ClickHouse JITK](research/clickhouse/README.md)

### node-095

**[GraphRAG JITK](research/graphrag/README.md)**

- Links to: [GraphRAG JITK runbook](research/graphrag/RUNBOOK.md)
- Linked from: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md)

### node-096

**[GraphRAG JITK runbook](research/graphrag/RUNBOOK.md)**

- Links to: —
- Linked from: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [GraphRAG JITK](research/graphrag/README.md)

### node-097

**[Ladybug — lessons learned and applied](research/ladybug/LESSONS-LEARNED-AND-APPLIED.md)**

- Links to: [Implementation verification and lessons learned](SDF/IMPLEMENTATION-VERIFICATION-AND-LESSONS.md), [MCP operational acceptance — native skills](research/ladybug/MCP-ACCEPTANCE.md), [Ladybug JITK](research/ladybug/README.md), [Run Ladybug JITK](research/ladybug/RUNBOOK.md), [Independent red-team overview](research/ladybug/red-team-overview.md), [Use Ladybug JITK](research/ladybug/skills/jitk-ladybug/SKILL.md)
- Linked from: [Implementation verification and lessons learned](SDF/IMPLEMENTATION-VERIFICATION-AND-LESSONS.md), [Ladybug JITK](research/ladybug/README.md), [Independent red-team overview](research/ladybug/red-team-overview.md)

### node-098

**[MCP operational acceptance — native skills](research/ladybug/MCP-ACCEPTANCE.md)**

- Links to: [Reusable MCP red-team personas](conformance/mcp-test-personas.md), [Run Ladybug JITK](research/ladybug/RUNBOOK.md)
- Linked from: [Knowledge Positions](README.md), [Implementation verification and lessons learned](SDF/IMPLEMENTATION-VERIFICATION-AND-LESSONS.md), [Ladybug — lessons learned and applied](research/ladybug/LESSONS-LEARNED-AND-APPLIED.md), [Ladybug JITK](research/ladybug/README.md), [Run Ladybug JITK](research/ladybug/RUNBOOK.md), [Independent red-team overview](research/ladybug/red-team-overview.md)

### node-099

**[Ladybug JITK](research/ladybug/README.md)**

- Links to: [Ladybug — lessons learned and applied](research/ladybug/LESSONS-LEARNED-AND-APPLIED.md), [MCP operational acceptance — native skills](research/ladybug/MCP-ACCEPTANCE.md), [Run Ladybug JITK](research/ladybug/RUNBOOK.md)
- Linked from: [Knowledge Positions](README.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Ladybug — lessons learned and applied](research/ladybug/LESSONS-LEARNED-AND-APPLIED.md), [Run Ladybug JITK](research/ladybug/RUNBOOK.md)

### node-100

**[Run Ladybug JITK](research/ladybug/RUNBOOK.md)**

- Links to: [MCP operational acceptance — native skills](research/ladybug/MCP-ACCEPTANCE.md), [Ladybug JITK](research/ladybug/README.md), [Use Ladybug JITK](research/ladybug/skills/jitk-ladybug/SKILL.md), [Just-in-Time Knowledge (JITK)](skills/jitk/SKILL.md)
- Linked from: [Knowledge Positions](README.md), [Roadmap](ROADMAP.md), [Implementation verification and lessons learned](SDF/IMPLEMENTATION-VERIFICATION-AND-LESSONS.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Ladybug — lessons learned and applied](research/ladybug/LESSONS-LEARNED-AND-APPLIED.md), [MCP operational acceptance — native skills](research/ladybug/MCP-ACCEPTANCE.md), [Ladybug JITK](research/ladybug/README.md)

### node-101

**[Independent red-team overview](research/ladybug/red-team-overview.md)**

- Links to: [Reusable MCP red-team personas](conformance/mcp-test-personas.md), [Ladybug — lessons learned and applied](research/ladybug/LESSONS-LEARNED-AND-APPLIED.md), [MCP operational acceptance — native skills](research/ladybug/MCP-ACCEPTANCE.md)
- Linked from: [Ladybug — lessons learned and applied](research/ladybug/LESSONS-LEARNED-AND-APPLIED.md)

### node-102

**[Use Ladybug JITK](research/ladybug/skills/jitk-ladybug/SKILL.md)**

- Links to: —
- Linked from: [Ladybug — lessons learned and applied](research/ladybug/LESSONS-LEARNED-AND-APPLIED.md), [Run Ladybug JITK](research/ladybug/RUNBOOK.md)

### node-103

**[Capture and contribution](research/ladybug/skills/jitk-ladybug/references/capture.md)**

- Links to: —
- Linked from: —

### node-104

**[Native operations](research/ladybug/skills/jitk-ladybug/references/operations.md)**

- Links to: —
- Linked from: —

### node-105

**[Knowledge Positions — LinkML implementation](research/linkml/README.md)**

- Links to: [Core Knowledge Vocabulary](CORE_VOCABULARY.md), [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.3.md), [Precise location and access signals](LOCATION_ACCESS.md), [Just-in-Time Knowledge: Beyond the Context Window](research/paper.md)
- Linked from: —

### node-106

**[Historical Neuron Connector experiment — receive, map, emit](research/neuron-connector/README.md)**

- Links to: [Native ingestion contract — Parse → Emit](contracts/native-ingestion.md), [12. Implementer's cookbook](docs/implementer-guide.md)
- Linked from: —

### node-107

**[OmniGraph representation of Knowledge Positions](research/omnigraph/README.md)**

- Links to: [Runbook — install by copying files](research/omnigraph/RUNBOOK.md), [Rust build prerequisites (separate from the OmniGraph representation)](research/omnigraph/rust-dependencies/README.md), [Knowledge Positions — just in time](research/omnigraph/skills/knowledge-positions-omnigraph/SKILL.md)
- Linked from: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md)

### node-108

**[Runbook — install by copying files](research/omnigraph/RUNBOOK.md)**

- Links to: [Rust build prerequisites (separate from the OmniGraph representation)](research/omnigraph/rust-dependencies/README.md)
- Linked from: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [OmniGraph representation of Knowledge Positions](research/omnigraph/README.md)

### node-109

**[Rust build prerequisites (separate from the OmniGraph representation)](research/omnigraph/rust-dependencies/README.md)**

- Links to: —
- Linked from: [OmniGraph representation of Knowledge Positions](research/omnigraph/README.md), [Runbook — install by copying files](research/omnigraph/RUNBOOK.md)

### node-110

**[Knowledge Positions — just in time](research/omnigraph/skills/knowledge-positions-omnigraph/SKILL.md)**

- Links to: [Capture and contribution](research/omnigraph/skills/knowledge-positions-omnigraph/references/capture.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)
- Linked from: [OmniGraph representation of Knowledge Positions](research/omnigraph/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-111

**[Capture and contribution](research/omnigraph/skills/knowledge-positions-omnigraph/references/capture.md)**

- Links to: —
- Linked from: [Agent contribution and progressive disclosure (non-normative profile)](core/agent-contribution.md), [Knowledge Positions — just in time](research/omnigraph/skills/knowledge-positions-omnigraph/SKILL.md)

### node-112

**[Native operations](research/omnigraph/skills/knowledge-positions-omnigraph/references/operations.md)**

- Links to: —
- Linked from: —

### node-113

**[OmniGraph skill + append-only Knowledge Positions integration](research/omnigraph/skills/omnigraph-upstream-plus-quatrus/README.md)**

- Links to: [Operating Omnigraph](research/omnigraph/skills/omnigraph-upstream-plus-quatrus/SKILL.md), [Quatrus: scan, rescan and discover knowledge](research/omnigraph/skills/omnigraph-upstream-plus-quatrus/quatrus-ingestion.appendix.md), [JITK — Just-in-Time Knowledge skill](skills/jitk/README.md), [Appendix — JITK with available knowledge tools](skills/jitk/jitk.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)
- Linked from: [Knowledge Positions — generic JITK skill package](archive/knowledge-positions-skill-2026-11-21/README.md)

### node-114

**[Operating Omnigraph](research/omnigraph/skills/omnigraph-upstream-plus-quatrus/SKILL.md)**

- Links to: —
- Linked from: [OmniGraph skill + append-only Knowledge Positions integration](research/omnigraph/skills/omnigraph-upstream-plus-quatrus/README.md)

### node-115

**[Quatrus: scan, rescan and discover knowledge](research/omnigraph/skills/omnigraph-upstream-plus-quatrus/quatrus-ingestion.appendix.md)**

- Links to: —
- Linked from: [OmniGraph skill + append-only Knowledge Positions integration](research/omnigraph/skills/omnigraph-upstream-plus-quatrus/README.md)

### node-116

**[OpenTelemetry JITK](research/opentelemetry/README.md)**

- Links to: [OpenTelemetry JITK runbook](research/opentelemetry/RUNBOOK.md)
- Linked from: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md)

### node-117

**[OpenTelemetry JITK runbook](research/opentelemetry/RUNBOOK.md)**

- Links to: —
- Linked from: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [OpenTelemetry JITK](research/opentelemetry/README.md)

### node-118

**[Just-in-Time Knowledge: Beyond the Context Window](research/paper.md)**

- Links to: [Core Knowledge Vocabulary](CORE_VOCABULARY.md), [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.3.md), [Knowledge Graph Relationships: The Useful 80%](Knowledge_Graph_Relationships_and_Enrichment.md), [Precise location and access signals](LOCATION_ACCESS.md), [Knowledge Positions](README.md), [For native ingestion, execute the Scanner with the appropriate Neuron Connector and destination, following the \[Parse → Emit contract\](contracts/native-ingestion.md). A successful native storage acknowledgement ends ingestion. The examples below describe direct library usage and historical host workflows, not mandatory stages of native ingestion.](RUNBOOK.md), [Native ingestion contract — Parse → Emit](contracts/native-ingestion.md), [Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md), [Architecture in motion — companion to the research paper](research/ARCHITECTURE_VIEWS.md), [Original GPS experiment: evidence and replay](research/EXPERIMENT.md)
- Linked from: [Native ingestion — canonical boundary](ARCHITECTURE.md), [Knowledge Positions](README.md), [For native ingestion, execute the Scanner with the appropriate Neuron Connector and destination, following the \[Parse → Emit contract\](contracts/native-ingestion.md). A successful native storage acknowledgement ends ingestion. The examples below describe direct library usage and historical host workflows, not mandatory stages of native ingestion.](RUNBOOK.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Deterministic recovery of historical Knowledge Positions](SDF/examples/DETERMINISTIC-HISTORICAL-RELOCATION.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [1. Purpose, sources of authority and normative language](docs/authority-and-evidence.md), [Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md), [Knowledge Positions](docs/python-library-guide.md), [The paper](paper/README.md), [Just-in-Time Knowledge — research manuscript](research/README.md), [Knowledge Positions — LinkML implementation](research/linkml/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-119

**[SQLite JITK](research/sqlite/README.md)**

- Links to: [SQLite JITK runbook](research/sqlite/RUNBOOK.md)
- Linked from: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md)

### node-120

**[SQLite JITK runbook](research/sqlite/RUNBOOK.md)**

- Links to: —
- Linked from: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [SQLite JITK](research/sqlite/README.md)

### node-121

**[Optional integration: Just-in-time knowledge (Knowledge Positions)](skills/appendices/jitk.md)**

- Links to: —
- Linked from: —

### node-122

**[JITK — Just-in-Time Knowledge skill](skills/jitk/README.md)**

- Links to: [Knowledge Positions](README.md), [Just-in-Time Knowledge (JITK)](skills/jitk/SKILL.md), [Appendix — JITK with available knowledge tools](skills/jitk/jitk.md)
- Linked from: [Knowledge Positions](README.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [OmniGraph skill + append-only Knowledge Positions integration](research/omnigraph/skills/omnigraph-upstream-plus-quatrus/README.md)

### node-123

**[Just-in-Time Knowledge (JITK)](skills/jitk/SKILL.md)**

- Links to: —
- Linked from: [Knowledge Positions](README.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md), [Run Ladybug JITK](research/ladybug/RUNBOOK.md), [JITK — Just-in-Time Knowledge skill](skills/jitk/README.md)

### node-124

**[Appendix — JITK with available knowledge tools](skills/jitk/jitk.md)**

- Links to: —
- Linked from: [OmniGraph skill + append-only Knowledge Positions integration](research/omnigraph/skills/omnigraph-upstream-plus-quatrus/README.md), [JITK — Just-in-Time Knowledge skill](skills/jitk/README.md)

### node-125

**[SDK validation tools](tools/README.md)**

- Links to: [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md)
- Linked from: [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-126

**[Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)**

- Links to: [Knowledge Positions](README.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [SDK adapters — existing integrations](adapters/README.md), [OmniGraph agent startup and delegation (non-normative profile)](adapters/omnigraph/agent-startup.md), [OmniGraph automatic JITK host integration (non-normative profile)](adapters/omnigraph/jitk-host-contract.md), [Check your work](conformance/README.md), [3.5 Executed characterization — seven real inputs and one shared record per source](conformance/characterization.md), [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md), [3. One logical record: the representation contract](contracts/common-record.md), [0. FIRST LAW — the entire mechanism before any implementation detail](contracts/first-law.md), [JITK SDF public MCP contract (1.3.0)](contracts/mcp-operations.md), [Native ingestion contract — Parse → Emit](contracts/native-ingestion.md), [2. The three positions and fourth-position extension](contracts/positions.md), [8. Public SDK operations — required semantics, arbitrary language syntax](contracts/public-operations.md), [Agent contribution and progressive disclosure (non-normative profile)](core/agent-contribution.md), [4. Identity, exact source positions and deterministic equality](core/identity.md), [3.2.4 Existing location, evolution and recovery: selective behavior, not another ingestion phase](core/known-location-and-recovery.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [3.6 On-touch enrichment and cold reconstruction — essential operational example](core/on-touch-recovery.md), [5. Relationship rules and enrichment boundary](core/relations-and-enrichment.md), [Agent knowledge workflow — optional OmniGraph profile](docs/agent-knowledge-overview.md), [1. Purpose, sources of authority and normative language](docs/authority-and-evidence.md), [For the logical architecture rather than this implementation inventory, see \[Understanding JITK\](jitk-architecture-and-ingestion.md). Ordinary deterministic operations are usable without a generative LLM; optional host background integration is distinct from installed library functionality.](docs/component-and-capability-map.md), [12. Implementer's cookbook](docs/implementer-guide.md), [13. Resonance — UKC/1 optional learned-use profile](docs/resonance.md), [SDK reference use in an OmniGraph agent (non-normative)](docs/sdk-reference-usage.md), [Knowledge Positions examples and expected results](examples/README.md), [GPS experiment: cold-context retrieval](examples/gps/README.md), [3.3 Source → common OKF record → Location / Relation / Proximity: executable examples](examples/source-mappings.md), [Python SDK — existing library](languages/python/README.md), [Rust — existing native components](languages/rust/README.md), [TypeScript SDK — contract entry point](languages/typescript/README.md), [Agent capability selection and composable traversal (non-normative profile)](methods/agent-capabilities.md), [Agent knowledge-access decisions (non-normative profile)](methods/agent-knowledge-access.md), [3.4 Same stored values, different algorithms — implementation crosswalk](methods/algorithm-crosswalk.md), [3.2.3 Recovered graph contract: ten algorithms, two additional operations, ten views](methods/graph-contract.md), [OmniGraph-first discovery policy (non-normative profile)](methods/local-discovery-priority.md), [7. Proximity: useful even when imperfect; never blocking](methods/proximity.md), [Retrieval is not an LLM-only operation. A human, script or application may invoke a supported lookup, traversal, ranking or count directly and receive structured results without any model inference. See \[LLM-independent retrieval in the JITK architecture guide\](../docs/jitk-architecture-and-ingestion.md#example-answering-without-an-llm).](methods/retrieval.md), [3.2.1 Parser fidelity is mandatory: raw input → native parser output → copied OKF values](readers/native-parser-fidelity.md), [3.2.2 Recovered native-to-common translation contract (mandatory; from working code and original research)](readers/native-to-common.md), [6. Deterministic source acquisition and adapters](readers/source-adapters.md), [Original GPS experiment: evidence and replay](research/EXPERIMENT.md), [Knowledge Positions — just in time](research/omnigraph/skills/knowledge-positions-omnigraph/SKILL.md), [Just-in-Time Knowledge: Beyond the Context Window](research/paper.md), [SDK validation tools](tools/README.md)
- Linked from: [Knowledge Positions](README.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Implementation and operational guidance](docs/README.md), [1. Purpose, sources of authority and normative language](docs/authority-and-evidence.md), [For the logical architecture rather than this implementation inventory, see \[Understanding JITK\](jitk-architecture-and-ingestion.md). Ordinary deterministic operations are usable without a generative LLM; optional host background integration is distinct from installed library functionality.](docs/component-and-capability-map.md), [Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md), [SDK reference use in an OmniGraph agent (non-normative)](docs/sdk-reference-usage.md), [Knowledge Positions — just in time](research/omnigraph/skills/knowledge-positions-omnigraph/SKILL.md), [OmniGraph skill + append-only Knowledge Positions integration](research/omnigraph/skills/omnigraph-upstream-plus-quatrus/README.md)
