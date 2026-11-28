---
okf_version: "0.3"
title: "Knowledge Positions documentation"
---

# Knowledge Positions — documentation knowledge graph

This is the generated navigation view of the source documents, not a separate knowledge record store.
Each document is its own entity; Markdown links are observed directed relationships. Folder membership is structural, not semantic.
Open the existing [human guide](README.md) or [SDF assembly guide](SDF/README.md).
The active documents have native OKF concept headers; historical and locked sources remain unchanged. This navigation view includes ordinary Markdown files as well as concepts. It is not a claim of whole-bundle or UKC conformance.

**106 source documents · 434 directed document links · 82 OKF concepts**

## Browse by area

### Overview

* [Native ingestion — canonical boundary](ARCHITECTURE.md) — [15 outgoing / 5 incoming](#node-001)
* [Attribution](ATTRIBUTION.md) — [4 outgoing / 4 incoming](#node-002)
* [Backlog](BACKLOG.md) — [5 outgoing / 3 incoming](#node-003)
* [Contributing](CONTRIBUTING.md) — [3 outgoing / 2 incoming](#node-004)
* [Core Knowledge Vocabulary](CORE_VOCABULARY.md) — [9 outgoing / 12 incoming](#node-005)
* [Coverage, evidence and warnings](COVERAGE.md) — [9 outgoing / 6 incoming](#node-006)
* [For deployments using native ingestion, document the actual Scanner, Neuron Connector and storage destination, including their installed locations, configuration and invocation. These are deployment details of the same \[Parse → Emit contract\](contracts/native-ingestion.md), not separate processing stages. The implementation inventory below describes the standalone Python library.](ENVIRONMENT.md) — [11 outgoing / 7 incoming](#node-007)
* [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.3.md) — [3 outgoing / 12 incoming](#node-008)
* [Knowledge Graph Relationships: The Useful 80%](Knowledge_Graph_Relationships_and_Enrichment.md) — [2 outgoing / 10 incoming](#node-009)
* [Precise location and access signals](LOCATION_ACCESS.md) — [6 outgoing / 9 incoming](#node-010)
* [Mission](MISSION.md) — [2 outgoing / 5 incoming](#node-011)
* [Knowledge Positions](README.md) — [35 outgoing / 10 incoming](#node-012)
* [Roadmap](ROADMAP.md) — [8 outgoing / 3 incoming](#node-013)
* [For native ingestion, execute the Scanner with the appropriate Neuron Connector and destination, following the \[Parse → Emit contract\](contracts/native-ingestion.md). A successful native storage acknowledgement ends ingestion. The examples below describe direct library usage and historical host workflows, not mandatory stages of native ingestion.](RUNBOOK.md) — [12 outgoing / 8 incoming](#node-014)
* [Agent reference — Knowledge Positions library](agent.md) — [3 outgoing / 1 incoming](#node-024)
* [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md) — [43 outgoing / 6 incoming](#node-106)

### adapters

* [SDK adapters — existing integrations](adapters/README.md) — [6 outgoing / 3 incoming](#node-021)

### adapters/omnigraph

* [OmniGraph agent startup and delegation (non-normative profile)](adapters/omnigraph/agent-startup.md) — [0 outgoing / 2 incoming](#node-022)
* [OmniGraph automatic JITK host integration (non-normative profile)](adapters/omnigraph/jitk-host-contract.md) — [0 outgoing / 2 incoming](#node-023)

### archive/knowledge-positions-skill-2026-11-21

* [Knowledge Positions — generic JITK skill package](archive/knowledge-positions-skill-2026-11-21/README.md) — [3 outgoing / 0 incoming](#node-025)
* [Knowledge Positions — just in time](archive/knowledge-positions-skill-2026-11-21/SKILL.md) — [0 outgoing / 1 incoming](#node-026)
* [Optional integration: Just-in-time knowledge (Knowledge Positions)](archive/knowledge-positions-skill-2026-11-21/jitk.md) — [0 outgoing / 1 incoming](#node-027)

### conformance

* [Check your work](conformance/README.md) — [6 outgoing / 2 incoming](#node-028)
* [3.5 Executed characterization — seven real inputs and one shared record per source](conformance/characterization.md) — [0 outgoing / 4 incoming](#node-029)
* [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md) — [4 outgoing / 13 incoming](#node-030)
* [Scanner-to-Neuron Connector validation checklist](conformance/scanner-emitter-checklist.md) — [1 outgoing / 2 incoming](#node-031)
* [Independent SDF improvement review](conformance/sdf-independent-review.md) — [0 outgoing / 6 incoming](#node-032)

### contracts

* [Contracts](contracts/README.md) — [8 outgoing / 1 incoming](#node-033)
* [3. One logical record: the representation contract](contracts/common-record.md) — [7 outgoing / 19 incoming](#node-034)
* [0. FIRST LAW — the entire mechanism before any implementation detail](contracts/first-law.md) — [2 outgoing / 5 incoming](#node-035)
* [Native ingestion contract — Parse → Emit](contracts/native-ingestion.md) — [4 outgoing / 11 incoming](#node-036)
* [2. The three positions and fourth-position extension](contracts/positions.md) — [0 outgoing / 4 incoming](#node-037)
* [8. Public SDK operations — required semantics, arbitrary language syntax](contracts/public-operations.md) — [3 outgoing / 9 incoming](#node-038)

### core

* [Core behavior](core/README.md) — [8 outgoing / 1 incoming](#node-039)
* [Agent contribution and progressive disclosure (non-normative profile)](core/agent-contribution.md) — [2 outgoing / 2 incoming](#node-040)
* [4. Identity, exact source positions and deterministic equality](core/identity.md) — [2 outgoing / 8 incoming](#node-041)
* [3.2.4 Existing location, evolution and recovery: selective behavior, not another ingestion phase](core/known-location-and-recovery.md) — [1 outgoing / 2 incoming](#node-042)
* [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md) — [3 outgoing / 19 incoming](#node-043)
* [3.6 On-touch enrichment and cold reconstruction — essential operational example](core/on-touch-recovery.md) — [0 outgoing / 2 incoming](#node-044)
* [5. Relationship rules and enrichment boundary](core/relations-and-enrichment.md) — [2 outgoing / 3 incoming](#node-045)

### docs

* [Implementation and operational guidance](docs/README.md) — [10 outgoing / 1 incoming](#node-046)
* [Agent knowledge workflow — optional OmniGraph profile](docs/agent-knowledge-overview.md) — [0 outgoing / 2 incoming](#node-047)
* [1. Purpose, sources of authority and normative language](docs/authority-and-evidence.md) — [5 outgoing / 2 incoming](#node-048)
* [For the logical architecture rather than this implementation inventory, see \[Understanding JITK\](jitk-architecture-and-ingestion.md). Ordinary deterministic operations are usable without a generative LLM; optional host background integration is distinct from installed library functionality.](docs/component-and-capability-map.md) — [8 outgoing / 9 incoming](#node-049)
* [12. Implementer's cookbook](docs/implementer-guide.md) — [11 outgoing / 17 incoming](#node-050)
* [Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md) — [12 outgoing / 10 incoming](#node-051)
* [Knowledge Positions](docs/python-library-guide.md) — [19 outgoing / 4 incoming](#node-052)
* [13. Future fourth position: Resonance](docs/resonance.md) — [0 outgoing / 2 incoming](#node-053)
* [SDK reference use in an OmniGraph agent (non-normative)](docs/sdk-reference-usage.md) — [1 outgoing / 2 incoming](#node-054)

### examples

* [Knowledge Positions examples and expected results](examples/README.md) — [8 outgoing / 3 incoming](#node-055)
* [3.3 Source → common OKF record → Location / Relation / Proximity: executable examples](examples/source-mappings.md) — [1 outgoing / 4 incoming](#node-057)

### examples/gps

* [GPS experiment: cold-context retrieval](examples/gps/README.md) — [1 outgoing / 7 incoming](#node-056)

### languages

* [Implementations by language](languages/README.md) — [5 outgoing / 0 incoming](#node-058)

### languages/python

* [Python SDK — existing library](languages/python/README.md) — [4 outgoing / 3 incoming](#node-059)

### languages/rust

* [Rust — existing native components](languages/rust/README.md) — [7 outgoing / 8 incoming](#node-060)

### languages/typescript

* [TypeScript SDK — contract entry point](languages/typescript/README.md) — [5 outgoing / 4 incoming](#node-061)

### methods

* [Methods](methods/README.md) — [10 outgoing / 1 incoming](#node-062)
* [Agent capability selection and composable traversal (non-normative profile)](methods/agent-capabilities.md) — [0 outgoing / 2 incoming](#node-063)
* [Agent knowledge-access decisions (non-normative profile)](methods/agent-knowledge-access.md) — [0 outgoing / 2 incoming](#node-064)
* [3.4 Same stored values, different algorithms — implementation crosswalk](methods/algorithm-crosswalk.md) — [0 outgoing / 4 incoming](#node-065)
* [3.2.3 Recovered graph contract: ten algorithms, two additional operations, ten views](methods/graph-contract.md) — [0 outgoing / 5 incoming](#node-066)
* [OmniGraph-first discovery policy (non-normative profile)](methods/local-discovery-priority.md) — [0 outgoing / 2 incoming](#node-067)
* [7. Proximity: useful even when imperfect; never blocking](methods/proximity.md) — [0 outgoing / 2 incoming](#node-068)
* [Retrieval is not an LLM-only operation. A human, script or application may invoke a supported lookup, traversal, ranking or count directly and receive structured results without any model inference. See \[LLM-independent retrieval in the JITK architecture guide\](../docs/jitk-architecture-and-ingestion.md#example-answering-without-an-llm).](methods/retrieval.md) — [1 outgoing / 3 incoming](#node-069)

### paper

* [The paper](paper/README.md) — [3 outgoing / 3 incoming](#node-070)

### readers

* [Readers and parser mappings](readers/README.md) — [6 outgoing / 1 incoming](#node-071)
* [3.2.1 Parser fidelity is mandatory: raw input → native parser output → copied OKF values](readers/native-parser-fidelity.md) — [0 outgoing / 4 incoming](#node-072)
* [3.2.2 Recovered native-to-common translation contract (mandatory; from working code and original research)](readers/native-to-common.md) — [1 outgoing / 6 incoming](#node-073)
* [6. Deterministic source acquisition and adapters](readers/source-adapters.md) — [0 outgoing / 4 incoming](#node-074)

### research

* [Architecture in motion — companion to the research paper](research/ARCHITECTURE_VIEWS.md) — [1 outgoing / 2 incoming](#node-075)
* [Original GPS experiment: evidence and replay](research/EXPERIMENT.md) — [1 outgoing / 6 incoming](#node-076)
* [Just-in-Time Knowledge — research manuscript](research/README.md) — [5 outgoing / 0 incoming](#node-077)
* [Just-in-Time Knowledge: Beyond the Context Window](research/paper.md) — [10 outgoing / 13 incoming](#node-100)

### research/alpha

* [Section-addressed JIT Knowledge — alpha](research/alpha/README.md) — [1 outgoing / 3 incoming](#node-078)

### research/alpha/example

* [Alpha evidence — two real manuscript excerpts](research/alpha/example/SUMMARY.md) — [3 outgoing / 0 incoming](#node-079)

### research/alpha/example/okf

* [14. Getting started: from an empty graph to working knowledge \[EKC:27\]](research/alpha/example/okf/EKC-27.md) — [0 outgoing / 2 incoming](#node-080)
* [15. Execution-boundary capture: persistence cannot be an optional thought \[EKC:28\]](research/alpha/example/okf/EKC-28.md) — [1 outgoing / 1 incoming](#node-081)

### research/alpha/fixture

* [14. Getting started: from an empty graph to working knowledge \[EKC:27\]](research/alpha/fixture/paper.md) — [0 outgoing / 1 incoming](#node-082)

### research/ladybug

* [Native access](research/ladybug/ACCESS.md) — [0 outgoing / 2 incoming](#node-083)
* [Knowledge Positions — LadybugDB](research/ladybug/README.md) — [5 outgoing / 1 incoming](#node-084)
* [Load and use](research/ladybug/RUNBOOK.md) — [1 outgoing / 1 incoming](#node-085)

### research/ladybug/skills/knowledge-positions-ladybug

* [Knowledge Positions — just in time](research/ladybug/skills/knowledge-positions-ladybug/SKILL.md) — [2 outgoing / 0 incoming](#node-086)

### research/ladybug/skills/knowledge-positions-ladybug/references

* [Capture and contribution](research/ladybug/skills/knowledge-positions-ladybug/references/capture.md) — [0 outgoing / 1 incoming](#node-087)
* [Native operations](research/ladybug/skills/knowledge-positions-ladybug/references/operations.md) — [0 outgoing / 1 incoming](#node-088)

### research/linkml

* [Knowledge Positions — LinkML implementation](research/linkml/README.md) — [4 outgoing / 0 incoming](#node-089)

### research/neuron-connector

* [Historical Neuron Connector experiment — receive, map, emit](research/neuron-connector/README.md) — [2 outgoing / 0 incoming](#node-090)

### research/omnigraph

* [OmniGraph representation of Knowledge Positions](research/omnigraph/README.md) — [3 outgoing / 0 incoming](#node-091)
* [Runbook — install by copying files](research/omnigraph/RUNBOOK.md) — [1 outgoing / 1 incoming](#node-092)

### research/omnigraph/rust-dependencies

* [Rust build prerequisites (separate from the OmniGraph representation)](research/omnigraph/rust-dependencies/README.md) — [0 outgoing / 2 incoming](#node-093)

### research/omnigraph/skills/knowledge-positions-omnigraph

* [Knowledge Positions — just in time](research/omnigraph/skills/knowledge-positions-omnigraph/SKILL.md) — [2 outgoing / 2 incoming](#node-094)

### research/omnigraph/skills/knowledge-positions-omnigraph/references

* [Capture and contribution](research/omnigraph/skills/knowledge-positions-omnigraph/references/capture.md) — [0 outgoing / 2 incoming](#node-095)
* [Native operations](research/omnigraph/skills/knowledge-positions-omnigraph/references/operations.md) — [0 outgoing / 0 incoming](#node-096)

### research/omnigraph/skills/omnigraph-upstream-plus-quatrus

* [OmniGraph skill + append-only Knowledge Positions integration](research/omnigraph/skills/omnigraph-upstream-plus-quatrus/README.md) — [5 outgoing / 1 incoming](#node-097)
* [Operating Omnigraph](research/omnigraph/skills/omnigraph-upstream-plus-quatrus/SKILL.md) — [0 outgoing / 1 incoming](#node-098)
* [Quatrus: scan, rescan and discover knowledge](research/omnigraph/skills/omnigraph-upstream-plus-quatrus/quatrus-ingestion.appendix.md) — [0 outgoing / 1 incoming](#node-099)

### SDF

* [Public checklist — historical relationship provenance](SDF/INVESTIGATION-editorial-relationship-provenance-TODO.md) — [2 outgoing / 0 incoming](#node-015)
* [Public technical note — historical paper navigation](SDF/INVESTIGATION-editorial-relationship-provenance.md) — [0 outgoing / 1 incoming](#node-016)
* [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md) — [24 outgoing / 30 incoming](#node-017)

### SDF/examples

* [Deterministic recovery of historical Knowledge Positions](SDF/examples/DETERMINISTIC-HISTORICAL-RELOCATION.md) — [1 outgoing / 2 incoming](#node-018)
* [Reconstructing enrichment state — source and evidence survive; the database does not have to](SDF/examples/DETERMINISTIC-RECONSTRUCTION-HUMAN-REVIEW.md) — [2 outgoing / 1 incoming](#node-019)
* [Reconstructing Knowledge Positions in another language](SDF/examples/README.md) — [4 outgoing / 4 incoming](#node-020)

### skills/appendices

* [Optional integration: Just-in-time knowledge (Knowledge Positions)](skills/appendices/jitk.md) — [0 outgoing / 0 incoming](#node-101)

### skills/knowledge-positions

* [JITK — Just-in-Time Knowledge skill](skills/knowledge-positions/README.md) — [3 outgoing / 3 incoming](#node-102)
* [Just-in-Time Knowledge (JITK)](skills/knowledge-positions/SKILL.md) — [0 outgoing / 4 incoming](#node-103)
* [Appendix — JITK with available knowledge tools](skills/knowledge-positions/jitk.md) — [0 outgoing / 2 incoming](#node-104)

### tools

* [SDK validation tools](tools/README.md) — [1 outgoing / 1 incoming](#node-105)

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
- Linked from: [Native ingestion — canonical boundary](ARCHITECTURE.md), [Coverage, evidence and warnings](COVERAGE.md), [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.3.md), [Knowledge Graph Relationships: The Useful 80%](Knowledge_Graph_Relationships_and_Enrichment.md), [Precise location and access signals](LOCATION_ACCESS.md), [For native ingestion, execute the Scanner with the appropriate Neuron Connector and destination, following the \[Parse → Emit contract\](contracts/native-ingestion.md). A successful native storage acknowledgement ends ingestion. The examples below describe direct library usage and historical host workflows, not mandatory stages of native ingestion.](RUNBOOK.md), [Agent reference — Knowledge Positions library](agent.md), [3. One logical record: the representation contract](contracts/common-record.md), [5. Relationship rules and enrichment boundary](core/relations-and-enrichment.md), [Knowledge Positions](docs/python-library-guide.md), [Knowledge Positions — LinkML implementation](research/linkml/README.md), [Just-in-Time Knowledge: Beyond the Context Window](research/paper.md)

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

- Links to: [Core Knowledge Vocabulary](CORE_VOCABULARY.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [3.2.3 Recovered graph contract: ten algorithms, two additional operations, ten views](methods/graph-contract.md)
- Linked from: [Native ingestion — canonical boundary](ARCHITECTURE.md), [Attribution](ATTRIBUTION.md), [Core Knowledge Vocabulary](CORE_VOCABULARY.md), [Coverage, evidence and warnings](COVERAGE.md), [Knowledge Graph Relationships: The Useful 80%](Knowledge_Graph_Relationships_and_Enrichment.md), [Knowledge Positions](README.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [1. Purpose, sources of authority and normative language](docs/authority-and-evidence.md), [Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md), [Knowledge Positions](docs/python-library-guide.md), [Knowledge Positions — LinkML implementation](research/linkml/README.md), [Just-in-Time Knowledge: Beyond the Context Window](research/paper.md)

### node-009

**[Knowledge Graph Relationships: The Useful 80%](Knowledge_Graph_Relationships_and_Enrichment.md)**

- Links to: [Core Knowledge Vocabulary](CORE_VOCABULARY.md), [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.3.md)
- Linked from: [Native ingestion — canonical boundary](ARCHITECTURE.md), [Attribution](ATTRIBUTION.md), [Core Knowledge Vocabulary](CORE_VOCABULARY.md), [Coverage, evidence and warnings](COVERAGE.md), [Knowledge Positions](README.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [1. Purpose, sources of authority and normative language](docs/authority-and-evidence.md), [Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md), [Knowledge Positions](docs/python-library-guide.md), [Just-in-Time Knowledge: Beyond the Context Window](research/paper.md)

### node-010

**[Precise location and access signals](LOCATION_ACCESS.md)**

- Links to: [Core Knowledge Vocabulary](CORE_VOCABULARY.md), [Mission](MISSION.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [3. One logical record: the representation contract](contracts/common-record.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [Section-addressed JIT Knowledge — alpha](research/alpha/README.md)
- Linked from: [Native ingestion — canonical boundary](ARCHITECTURE.md), [Core Knowledge Vocabulary](CORE_VOCABULARY.md), [For deployments using native ingestion, document the actual Scanner, Neuron Connector and storage destination, including their installed locations, configuration and invocation. These are deployment details of the same \[Parse → Emit contract\](contracts/native-ingestion.md), not separate processing stages. The implementation inventory below describes the standalone Python library.](ENVIRONMENT.md), [For native ingestion, execute the Scanner with the appropriate Neuron Connector and destination, following the \[Parse → Emit contract\](contracts/native-ingestion.md). A successful native storage acknowledgement ends ingestion. The examples below describe direct library usage and historical host workflows, not mandatory stages of native ingestion.](RUNBOOK.md), [Knowledge Positions](docs/python-library-guide.md), [Architecture in motion — companion to the research paper](research/ARCHITECTURE_VIEWS.md), [Section-addressed JIT Knowledge — alpha](research/alpha/README.md), [Knowledge Positions — LinkML implementation](research/linkml/README.md), [Just-in-Time Knowledge: Beyond the Context Window](research/paper.md)

### node-011

**[Mission](MISSION.md)**

- Links to: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md)
- Linked from: [Backlog](BACKLOG.md), [Contributing](CONTRIBUTING.md), [Precise location and access signals](LOCATION_ACCESS.md), [Roadmap](ROADMAP.md), [Knowledge Positions](docs/python-library-guide.md)

### node-012

**[Knowledge Positions](README.md)**

- Links to: [Contributing](CONTRIBUTING.md), [Coverage, evidence and warnings](COVERAGE.md), [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.3.md), [Knowledge Graph Relationships: The Useful 80%](Knowledge_Graph_Relationships_and_Enrichment.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [SDK adapters — existing integrations](adapters/README.md), [3.5 Executed characterization — seven real inputs and one shared record per source](conformance/characterization.md), [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md), [3. One logical record: the representation contract](contracts/common-record.md), [0. FIRST LAW — the entire mechanism before any implementation detail](contracts/first-law.md), [Native ingestion contract — Parse → Emit](contracts/native-ingestion.md), [8. Public SDK operations — required semantics, arbitrary language syntax](contracts/public-operations.md), [4. Identity, exact source positions and deterministic equality](core/identity.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [For the logical architecture rather than this implementation inventory, see \[Understanding JITK\](jitk-architecture-and-ingestion.md). Ordinary deterministic operations are usable without a generative LLM; optional host background integration is distinct from installed library functionality.](docs/component-and-capability-map.md), [12. Implementer's cookbook](docs/implementer-guide.md), [Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md), [Knowledge Positions](docs/python-library-guide.md), [Knowledge Positions examples and expected results](examples/README.md), [GPS experiment: cold-context retrieval](examples/gps/README.md), [3.3 Source → common OKF record → Location / Relation / Proximity: executable examples](examples/source-mappings.md), [Python SDK — existing library](languages/python/README.md), [Rust — existing native components](languages/rust/README.md), [TypeScript SDK — contract entry point](languages/typescript/README.md), [3.4 Same stored values, different algorithms — implementation crosswalk](methods/algorithm-crosswalk.md), [The paper](paper/README.md), [3.2.1 Parser fidelity is mandatory: raw input → native parser output → copied OKF values](readers/native-parser-fidelity.md), [3.2.2 Recovered native-to-common translation contract (mandatory; from working code and original research)](readers/native-to-common.md), [6. Deterministic source acquisition and adapters](readers/source-adapters.md), [Original GPS experiment: evidence and replay](research/EXPERIMENT.md), [Knowledge Positions — LadybugDB](research/ladybug/README.md), [Just-in-Time Knowledge: Beyond the Context Window](research/paper.md), [JITK — Just-in-Time Knowledge skill](skills/knowledge-positions/README.md), [Just-in-Time Knowledge (JITK)](skills/knowledge-positions/SKILL.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)
- Linked from: [Coverage, evidence and warnings](COVERAGE.md), [For deployments using native ingestion, document the actual Scanner, Neuron Connector and storage destination, including their installed locations, configuration and invocation. These are deployment details of the same \[Parse → Emit contract\](contracts/native-ingestion.md), not separate processing stages. The implementation inventory below describes the standalone Python library.](ENVIRONMENT.md), [For native ingestion, execute the Scanner with the appropriate Neuron Connector and destination, following the \[Parse → Emit contract\](contracts/native-ingestion.md). A successful native storage acknowledgement ends ingestion. The examples below describe direct library usage and historical host workflows, not mandatory stages of native ingestion.](RUNBOOK.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Agent reference — Knowledge Positions library](agent.md), [Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md), [Knowledge Positions](docs/python-library-guide.md), [Just-in-Time Knowledge: Beyond the Context Window](research/paper.md), [JITK — Just-in-Time Knowledge skill](skills/knowledge-positions/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-013

**[Roadmap](ROADMAP.md)**

- Links to: [Native ingestion — canonical boundary](ARCHITECTURE.md), [Attribution](ATTRIBUTION.md), [Coverage, evidence and warnings](COVERAGE.md), [For deployments using native ingestion, document the actual Scanner, Neuron Connector and storage destination, including their installed locations, configuration and invocation. These are deployment details of the same \[Parse → Emit contract\](contracts/native-ingestion.md), not separate processing stages. The implementation inventory below describes the standalone Python library.](ENVIRONMENT.md), [Mission](MISSION.md), [For native ingestion, execute the Scanner with the appropriate Neuron Connector and destination, following the \[Parse → Emit contract\](contracts/native-ingestion.md). A successful native storage acknowledgement ends ingestion. The examples below describe direct library usage and historical host workflows, not mandatory stages of native ingestion.](RUNBOOK.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Independent SDF improvement review](conformance/sdf-independent-review.md)
- Linked from: [Native ingestion — canonical boundary](ARCHITECTURE.md), [Backlog](BACKLOG.md), [Knowledge Positions](docs/python-library-guide.md)

### node-014

**[For native ingestion, execute the Scanner with the appropriate Neuron Connector and destination, following the \[Parse → Emit contract\](contracts/native-ingestion.md). A successful native storage acknowledgement ends ingestion. The examples below describe direct library usage and historical host workflows, not mandatory stages of native ingestion.](RUNBOOK.md)**

- Links to: [Core Knowledge Vocabulary](CORE_VOCABULARY.md), [Coverage, evidence and warnings](COVERAGE.md), [For deployments using native ingestion, document the actual Scanner, Neuron Connector and storage destination, including their installed locations, configuration and invocation. These are deployment details of the same \[Parse → Emit contract\](contracts/native-ingestion.md), not separate processing stages. The implementation inventory below describes the standalone Python library.](ENVIRONMENT.md), [Precise location and access signals](LOCATION_ACCESS.md), [Knowledge Positions](README.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Native ingestion contract — Parse → Emit](contracts/native-ingestion.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md), [GPS experiment: cold-context retrieval](examples/gps/README.md), [Rust — existing native components](languages/rust/README.md), [Just-in-Time Knowledge: Beyond the Context Window](research/paper.md)
- Linked from: [Native ingestion — canonical boundary](ARCHITECTURE.md), [For deployments using native ingestion, document the actual Scanner, Neuron Connector and storage destination, including their installed locations, configuration and invocation. These are deployment details of the same \[Parse → Emit contract\](contracts/native-ingestion.md), not separate processing stages. The implementation inventory below describes the standalone Python library.](ENVIRONMENT.md), [Roadmap](ROADMAP.md), [Agent reference — Knowledge Positions library](agent.md), [Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md), [Knowledge Positions](docs/python-library-guide.md), [Just-in-Time Knowledge — research manuscript](research/README.md), [Just-in-Time Knowledge: Beyond the Context Window](research/paper.md)

### node-015

**[Public checklist — historical relationship provenance](SDF/INVESTIGATION-editorial-relationship-provenance-TODO.md)**

- Links to: [Public technical note — historical paper navigation](SDF/INVESTIGATION-editorial-relationship-provenance.md), [Reconstructing Knowledge Positions in another language](SDF/examples/README.md)
- Linked from: —

### node-016

**[Public technical note — historical paper navigation](SDF/INVESTIGATION-editorial-relationship-provenance.md)**

- Links to: —
- Linked from: [Public checklist — historical relationship provenance](SDF/INVESTIGATION-editorial-relationship-provenance-TODO.md)

### node-017

**[Knowledge Positions — Software Development Framework (SDF)](SDF/README.md)**

- Links to: [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.3.md), [Knowledge Graph Relationships: The Useful 80%](Knowledge_Graph_Relationships_and_Enrichment.md), [Knowledge Positions](README.md), [Reconstructing Knowledge Positions in another language](SDF/examples/README.md), [Check your work](conformance/README.md), [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md), [Contracts](contracts/README.md), [3. One logical record: the representation contract](contracts/common-record.md), [0. FIRST LAW — the entire mechanism before any implementation detail](contracts/first-law.md), [Native ingestion contract — Parse → Emit](contracts/native-ingestion.md), [Core behavior](core/README.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [Implementation and operational guidance](docs/README.md), [For the logical architecture rather than this implementation inventory, see \[Understanding JITK\](jitk-architecture-and-ingestion.md). Ordinary deterministic operations are usable without a generative LLM; optional host background integration is distinct from installed library functionality.](docs/component-and-capability-map.md), [12. Implementer's cookbook](docs/implementer-guide.md), [Knowledge Positions examples and expected results](examples/README.md), [Rust — existing native components](languages/rust/README.md), [Methods](methods/README.md), [The paper](paper/README.md), [Readers and parser mappings](readers/README.md), [Just-in-Time Knowledge: Beyond the Context Window](research/paper.md), [JITK — Just-in-Time Knowledge skill](skills/knowledge-positions/README.md), [Just-in-Time Knowledge (JITK)](skills/knowledge-positions/SKILL.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)
- Linked from: [Native ingestion — canonical boundary](ARCHITECTURE.md), [Backlog](BACKLOG.md), [Contributing](CONTRIBUTING.md), [Core Knowledge Vocabulary](CORE_VOCABULARY.md), [Coverage, evidence and warnings](COVERAGE.md), [For deployments using native ingestion, document the actual Scanner, Neuron Connector and storage destination, including their installed locations, configuration and invocation. These are deployment details of the same \[Parse → Emit contract\](contracts/native-ingestion.md), not separate processing stages. The implementation inventory below describes the standalone Python library.](ENVIRONMENT.md), [Precise location and access signals](LOCATION_ACCESS.md), [Mission](MISSION.md), [Knowledge Positions](README.md), [Roadmap](ROADMAP.md), [For native ingestion, execute the Scanner with the appropriate Neuron Connector and destination, following the \[Parse → Emit contract\](contracts/native-ingestion.md). A successful native storage acknowledgement ends ingestion. The examples below describe direct library usage and historical host workflows, not mandatory stages of native ingestion.](RUNBOOK.md), [Check your work](conformance/README.md), [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md), [Contracts](contracts/README.md), [3. One logical record: the representation contract](contracts/common-record.md), [0. FIRST LAW — the entire mechanism before any implementation detail](contracts/first-law.md), [Native ingestion contract — Parse → Emit](contracts/native-ingestion.md), [8. Public SDK operations — required semantics, arbitrary language syntax](contracts/public-operations.md), [Core behavior](core/README.md), [4. Identity, exact source positions and deterministic equality](core/identity.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [Implementation and operational guidance](docs/README.md), [1. Purpose, sources of authority and normative language](docs/authority-and-evidence.md), [12. Implementer's cookbook](docs/implementer-guide.md), [Implementations by language](languages/README.md), [Rust — existing native components](languages/rust/README.md), [Methods](methods/README.md), [The paper](paper/README.md), [Readers and parser mappings](readers/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-018

**[Deterministic recovery of historical Knowledge Positions](SDF/examples/DETERMINISTIC-HISTORICAL-RELOCATION.md)**

- Links to: [Just-in-Time Knowledge: Beyond the Context Window](research/paper.md)
- Linked from: [Reconstructing enrichment state — source and evidence survive; the database does not have to](SDF/examples/DETERMINISTIC-RECONSTRUCTION-HUMAN-REVIEW.md), [Reconstructing Knowledge Positions in another language](SDF/examples/README.md)

### node-019

**[Reconstructing enrichment state — source and evidence survive; the database does not have to](SDF/examples/DETERMINISTIC-RECONSTRUCTION-HUMAN-REVIEW.md)**

- Links to: [Deterministic recovery of historical Knowledge Positions](SDF/examples/DETERMINISTIC-HISTORICAL-RELOCATION.md), [Reconstructing Knowledge Positions in another language](SDF/examples/README.md)
- Linked from: [Reconstructing Knowledge Positions in another language](SDF/examples/README.md)

### node-020

**[Reconstructing Knowledge Positions in another language](SDF/examples/README.md)**

- Links to: [Deterministic recovery of historical Knowledge Positions](SDF/examples/DETERMINISTIC-HISTORICAL-RELOCATION.md), [Reconstructing enrichment state — source and evidence survive; the database does not have to](SDF/examples/DETERMINISTIC-RECONSTRUCTION-HUMAN-REVIEW.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [The paper](paper/README.md)
- Linked from: [Public checklist — historical relationship provenance](SDF/INVESTIGATION-editorial-relationship-provenance-TODO.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Reconstructing enrichment state — source and evidence survive; the database does not have to](SDF/examples/DETERMINISTIC-RECONSTRUCTION-HUMAN-REVIEW.md), [The paper](paper/README.md)

### node-021

**[SDK adapters — existing integrations](adapters/README.md)**

- Links to: [OmniGraph agent startup and delegation (non-normative profile)](adapters/omnigraph/agent-startup.md), [OmniGraph automatic JITK host integration (non-normative profile)](adapters/omnigraph/jitk-host-contract.md), [8. Public SDK operations — required semantics, arbitrary language syntax](contracts/public-operations.md), [For the logical architecture rather than this implementation inventory, see \[Understanding JITK\](jitk-architecture-and-ingestion.md). Ordinary deterministic operations are usable without a generative LLM; optional host background integration is distinct from installed library functionality.](docs/component-and-capability-map.md), [Rust — existing native components](languages/rust/README.md), [6. Deterministic source acquisition and adapters](readers/source-adapters.md)
- Linked from: [Knowledge Positions](README.md), [12. Implementer's cookbook](docs/implementer-guide.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-022

**[OmniGraph agent startup and delegation (non-normative profile)](adapters/omnigraph/agent-startup.md)**

- Links to: —
- Linked from: [SDK adapters — existing integrations](adapters/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-023

**[OmniGraph automatic JITK host integration (non-normative profile)](adapters/omnigraph/jitk-host-contract.md)**

- Links to: —
- Linked from: [SDK adapters — existing integrations](adapters/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-024

**[Agent reference — Knowledge Positions library](agent.md)**

- Links to: [Core Knowledge Vocabulary](CORE_VOCABULARY.md), [Knowledge Positions](README.md), [For native ingestion, execute the Scanner with the appropriate Neuron Connector and destination, following the \[Parse → Emit contract\](contracts/native-ingestion.md). A successful native storage acknowledgement ends ingestion. The examples below describe direct library usage and historical host workflows, not mandatory stages of native ingestion.](RUNBOOK.md)
- Linked from: [Knowledge Positions](docs/python-library-guide.md)

### node-025

**[Knowledge Positions — generic JITK skill package](archive/knowledge-positions-skill-2026-11-21/README.md)**

- Links to: [Knowledge Positions — just in time](archive/knowledge-positions-skill-2026-11-21/SKILL.md), [Optional integration: Just-in-time knowledge (Knowledge Positions)](archive/knowledge-positions-skill-2026-11-21/jitk.md), [OmniGraph skill + append-only Knowledge Positions integration](research/omnigraph/skills/omnigraph-upstream-plus-quatrus/README.md)
- Linked from: —

### node-026

**[Knowledge Positions — just in time](archive/knowledge-positions-skill-2026-11-21/SKILL.md)**

- Links to: —
- Linked from: [Knowledge Positions — generic JITK skill package](archive/knowledge-positions-skill-2026-11-21/README.md)

### node-027

**[Optional integration: Just-in-time knowledge (Knowledge Positions)](archive/knowledge-positions-skill-2026-11-21/jitk.md)**

- Links to: —
- Linked from: [Knowledge Positions — generic JITK skill package](archive/knowledge-positions-skill-2026-11-21/README.md)

### node-028

**[Check your work](conformance/README.md)**

- Links to: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [3.5 Executed characterization — seven real inputs and one shared record per source](conformance/characterization.md), [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md), [Scanner-to-Neuron Connector validation checklist](conformance/scanner-emitter-checklist.md), [Independent SDF improvement review](conformance/sdf-independent-review.md), [12. Implementer's cookbook](docs/implementer-guide.md)
- Linked from: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Implementation and operational guidance](docs/README.md)

### node-029

**[3.5 Executed characterization — seven real inputs and one shared record per source](conformance/characterization.md)**

- Links to: —
- Linked from: [Knowledge Positions](README.md), [Check your work](conformance/README.md), [Knowledge Positions examples and expected results](examples/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-030

**[10. Mandatory conformance suite: no claims without execution](conformance/requirements.md)**

- Links to: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Independent SDF improvement review](conformance/sdf-independent-review.md), [3. One logical record: the representation contract](contracts/common-record.md), [12. Implementer's cookbook](docs/implementer-guide.md)
- Linked from: [Knowledge Positions](README.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Check your work](conformance/README.md), [8. Public SDK operations — required semantics, arbitrary language syntax](contracts/public-operations.md), [For the logical architecture rather than this implementation inventory, see \[Understanding JITK\](jitk-architecture-and-ingestion.md). Ordinary deterministic operations are usable without a generative LLM; optional host background integration is distinct from installed library functionality.](docs/component-and-capability-map.md), [12. Implementer's cookbook](docs/implementer-guide.md), [Knowledge Positions examples and expected results](examples/README.md), [Python SDK — existing library](languages/python/README.md), [Rust — existing native components](languages/rust/README.md), [TypeScript SDK — contract entry point](languages/typescript/README.md), [Methods](methods/README.md), [SDK validation tools](tools/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-031

**[Scanner-to-Neuron Connector validation checklist](conformance/scanner-emitter-checklist.md)**

- Links to: [Native ingestion contract — Parse → Emit](contracts/native-ingestion.md)
- Linked from: [Check your work](conformance/README.md), [Native ingestion contract — Parse → Emit](contracts/native-ingestion.md)

### node-032

**[Independent SDF improvement review](conformance/sdf-independent-review.md)**

- Links to: —
- Linked from: [Backlog](BACKLOG.md), [Coverage, evidence and warnings](COVERAGE.md), [Roadmap](ROADMAP.md), [Check your work](conformance/README.md), [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md), [Rust — existing native components](languages/rust/README.md)

### node-033

**[Contracts](contracts/README.md)**

- Links to: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [3. One logical record: the representation contract](contracts/common-record.md), [0. FIRST LAW — the entire mechanism before any implementation detail](contracts/first-law.md), [Native ingestion contract — Parse → Emit](contracts/native-ingestion.md), [2. The three positions and fourth-position extension](contracts/positions.md), [8. Public SDK operations — required semantics, arbitrary language syntax](contracts/public-operations.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [12. Implementer's cookbook](docs/implementer-guide.md)
- Linked from: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md)

### node-034

**[3. One logical record: the representation contract](contracts/common-record.md)**

- Links to: [Core Knowledge Vocabulary](CORE_VOCABULARY.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [4. Identity, exact source positions and deterministic equality](core/identity.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [5. Relationship rules and enrichment boundary](core/relations-and-enrichment.md), [12. Implementer's cookbook](docs/implementer-guide.md), [3.2.2 Recovered native-to-common translation contract (mandatory; from working code and original research)](readers/native-to-common.md)
- Linked from: [Core Knowledge Vocabulary](CORE_VOCABULARY.md), [Precise location and access signals](LOCATION_ACCESS.md), [Knowledge Positions](README.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md), [Contracts](contracts/README.md), [0. FIRST LAW — the entire mechanism before any implementation detail](contracts/first-law.md), [4. Identity, exact source positions and deterministic equality](core/identity.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [12. Implementer's cookbook](docs/implementer-guide.md), [Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md), [3.3 Source → common OKF record → Location / Relation / Proximity: executable examples](examples/source-mappings.md), [Python SDK — existing library](languages/python/README.md), [Rust — existing native components](languages/rust/README.md), [TypeScript SDK — contract entry point](languages/typescript/README.md), [Readers and parser mappings](readers/README.md), [3.2.2 Recovered native-to-common translation contract (mandatory; from working code and original research)](readers/native-to-common.md), [Knowledge Positions — LadybugDB](research/ladybug/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-035

**[0. FIRST LAW — the entire mechanism before any implementation detail](contracts/first-law.md)**

- Links to: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [3. One logical record: the representation contract](contracts/common-record.md)
- Linked from: [Knowledge Positions](README.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Contracts](contracts/README.md), [12. Implementer's cookbook](docs/implementer-guide.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-036

**[Native ingestion contract — Parse → Emit](contracts/native-ingestion.md)**

- Links to: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Scanner-to-Neuron Connector validation checklist](conformance/scanner-emitter-checklist.md), [12. Implementer's cookbook](docs/implementer-guide.md), [Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md)
- Linked from: [Native ingestion — canonical boundary](ARCHITECTURE.md), [For deployments using native ingestion, document the actual Scanner, Neuron Connector and storage destination, including their installed locations, configuration and invocation. These are deployment details of the same \[Parse → Emit contract\](contracts/native-ingestion.md), not separate processing stages. The implementation inventory below describes the standalone Python library.](ENVIRONMENT.md), [Knowledge Positions](README.md), [For native ingestion, execute the Scanner with the appropriate Neuron Connector and destination, following the \[Parse → Emit contract\](contracts/native-ingestion.md). A successful native storage acknowledgement ends ingestion. The examples below describe direct library usage and historical host workflows, not mandatory stages of native ingestion.](RUNBOOK.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Scanner-to-Neuron Connector validation checklist](conformance/scanner-emitter-checklist.md), [Contracts](contracts/README.md), [12. Implementer's cookbook](docs/implementer-guide.md), [Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md), [Historical Neuron Connector experiment — receive, map, emit](research/neuron-connector/README.md), [Just-in-Time Knowledge: Beyond the Context Window](research/paper.md)

### node-037

**[2. The three positions and fourth-position extension](contracts/positions.md)**

- Links to: —
- Linked from: [Core Knowledge Vocabulary](CORE_VOCABULARY.md), [Contracts](contracts/README.md), [Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-038

**[8. Public SDK operations — required semantics, arbitrary language syntax](contracts/public-operations.md)**

- Links to: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md), [12. Implementer's cookbook](docs/implementer-guide.md)
- Linked from: [Knowledge Positions](README.md), [SDK adapters — existing integrations](adapters/README.md), [Contracts](contracts/README.md), [For the logical architecture rather than this implementation inventory, see \[Understanding JITK\](jitk-architecture-and-ingestion.md). Ordinary deterministic operations are usable without a generative LLM; optional host background integration is distinct from installed library functionality.](docs/component-and-capability-map.md), [12. Implementer's cookbook](docs/implementer-guide.md), [Rust — existing native components](languages/rust/README.md), [TypeScript SDK — contract entry point](languages/typescript/README.md), [Methods](methods/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-039

**[Core behavior](core/README.md)**

- Links to: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Agent contribution and progressive disclosure (non-normative profile)](core/agent-contribution.md), [4. Identity, exact source positions and deterministic equality](core/identity.md), [3.2.4 Existing location, evolution and recovery: selective behavior, not another ingestion phase](core/known-location-and-recovery.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [3.6 On-touch enrichment and cold reconstruction — essential operational example](core/on-touch-recovery.md), [5. Relationship rules and enrichment boundary](core/relations-and-enrichment.md), [12. Implementer's cookbook](docs/implementer-guide.md)
- Linked from: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md)

### node-040

**[Agent contribution and progressive disclosure (non-normative profile)](core/agent-contribution.md)**

- Links to: [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [Capture and contribution](research/omnigraph/skills/knowledge-positions-omnigraph/references/capture.md)
- Linked from: [Core behavior](core/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-041

**[4. Identity, exact source positions and deterministic equality](core/identity.md)**

- Links to: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [3. One logical record: the representation contract](contracts/common-record.md)
- Linked from: [Knowledge Positions](README.md), [3. One logical record: the representation contract](contracts/common-record.md), [Core behavior](core/README.md), [For the logical architecture rather than this implementation inventory, see \[Understanding JITK\](jitk-architecture-and-ingestion.md). Ordinary deterministic operations are usable without a generative LLM; optional host background integration is distinct from installed library functionality.](docs/component-and-capability-map.md), [12. Implementer's cookbook](docs/implementer-guide.md), [Python SDK — existing library](languages/python/README.md), [TypeScript SDK — contract entry point](languages/typescript/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-042

**[3.2.4 Existing location, evolution and recovery: selective behavior, not another ingestion phase](core/known-location-and-recovery.md)**

- Links to: [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md)
- Linked from: [Core behavior](core/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-043

**[11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md)**

- Links to: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [3. One logical record: the representation contract](contracts/common-record.md), [12. Implementer's cookbook](docs/implementer-guide.md)
- Linked from: [Native ingestion — canonical boundary](ARCHITECTURE.md), [Core Knowledge Vocabulary](CORE_VOCABULARY.md), [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.3.md), [Precise location and access signals](LOCATION_ACCESS.md), [Knowledge Positions](README.md), [For native ingestion, execute the Scanner with the appropriate Neuron Connector and destination, following the \[Parse → Emit contract\](contracts/native-ingestion.md). A successful native storage acknowledgement ends ingestion. The examples below describe direct library usage and historical host workflows, not mandatory stages of native ingestion.](RUNBOOK.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Reconstructing Knowledge Positions in another language](SDF/examples/README.md), [Contracts](contracts/README.md), [3. One logical record: the representation contract](contracts/common-record.md), [Core behavior](core/README.md), [Agent contribution and progressive disclosure (non-normative profile)](core/agent-contribution.md), [3.2.4 Existing location, evolution and recovery: selective behavior, not another ingestion phase](core/known-location-and-recovery.md), [5. Relationship rules and enrichment boundary](core/relations-and-enrichment.md), [12. Implementer's cookbook](docs/implementer-guide.md), [Knowledge Positions](docs/python-library-guide.md), [Rust — existing native components](languages/rust/README.md), [Knowledge Positions — LadybugDB](research/ladybug/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-044

**[3.6 On-touch enrichment and cold reconstruction — essential operational example](core/on-touch-recovery.md)**

- Links to: —
- Linked from: [Core behavior](core/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-045

**[5. Relationship rules and enrichment boundary](core/relations-and-enrichment.md)**

- Links to: [Core Knowledge Vocabulary](CORE_VOCABULARY.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md)
- Linked from: [3. One logical record: the representation contract](contracts/common-record.md), [Core behavior](core/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-046

**[Implementation and operational guidance](docs/README.md)**

- Links to: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Check your work](conformance/README.md), [Agent knowledge workflow — optional OmniGraph profile](docs/agent-knowledge-overview.md), [1. Purpose, sources of authority and normative language](docs/authority-and-evidence.md), [For the logical architecture rather than this implementation inventory, see \[Understanding JITK\](jitk-architecture-and-ingestion.md). Ordinary deterministic operations are usable without a generative LLM; optional host background integration is distinct from installed library functionality.](docs/component-and-capability-map.md), [12. Implementer's cookbook](docs/implementer-guide.md), [Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md), [Knowledge Positions](docs/python-library-guide.md), [13. Future fourth position: Resonance](docs/resonance.md), [SDK reference use in an OmniGraph agent (non-normative)](docs/sdk-reference-usage.md)
- Linked from: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md)

### node-047

**[Agent knowledge workflow — optional OmniGraph profile](docs/agent-knowledge-overview.md)**

- Links to: —
- Linked from: [Implementation and operational guidance](docs/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-048

**[1. Purpose, sources of authority and normative language](docs/authority-and-evidence.md)**

- Links to: [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.3.md), [Knowledge Graph Relationships: The Useful 80%](Knowledge_Graph_Relationships_and_Enrichment.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Original GPS experiment: evidence and replay](research/EXPERIMENT.md), [Just-in-Time Knowledge: Beyond the Context Window](research/paper.md)
- Linked from: [Implementation and operational guidance](docs/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-049

**[For the logical architecture rather than this implementation inventory, see \[Understanding JITK\](jitk-architecture-and-ingestion.md). Ordinary deterministic operations are usable without a generative LLM; optional host background integration is distinct from installed library functionality.](docs/component-and-capability-map.md)**

- Links to: [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md), [8. Public SDK operations — required semantics, arbitrary language syntax](contracts/public-operations.md), [4. Identity, exact source positions and deterministic equality](core/identity.md), [Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md), [Rust — existing native components](languages/rust/README.md), [TypeScript SDK — contract entry point](languages/typescript/README.md), [3.2.2 Recovered native-to-common translation contract (mandatory; from working code and original research)](readers/native-to-common.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)
- Linked from: [For deployments using native ingestion, document the actual Scanner, Neuron Connector and storage destination, including their installed locations, configuration and invocation. These are deployment details of the same \[Parse → Emit contract\](contracts/native-ingestion.md), not separate processing stages. The implementation inventory below describes the standalone Python library.](ENVIRONMENT.md), [Knowledge Positions](README.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [SDK adapters — existing integrations](adapters/README.md), [Implementation and operational guidance](docs/README.md), [Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md), [Python SDK — existing library](languages/python/README.md), [TypeScript SDK — contract entry point](languages/typescript/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-050

**[12. Implementer's cookbook](docs/implementer-guide.md)**

- Links to: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [SDK adapters — existing integrations](adapters/README.md), [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md), [3. One logical record: the representation contract](contracts/common-record.md), [0. FIRST LAW — the entire mechanism before any implementation detail](contracts/first-law.md), [Native ingestion contract — Parse → Emit](contracts/native-ingestion.md), [8. Public SDK operations — required semantics, arbitrary language syntax](contracts/public-operations.md), [4. Identity, exact source positions and deterministic equality](core/identity.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [3.3 Source → common OKF record → Location / Relation / Proximity: executable examples](examples/source-mappings.md), [3.2.3 Recovered graph contract: ten algorithms, two additional operations, ten views](methods/graph-contract.md)
- Linked from: [Knowledge Positions](README.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Check your work](conformance/README.md), [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md), [Contracts](contracts/README.md), [3. One logical record: the representation contract](contracts/common-record.md), [Native ingestion contract — Parse → Emit](contracts/native-ingestion.md), [8. Public SDK operations — required semantics, arbitrary language syntax](contracts/public-operations.md), [Core behavior](core/README.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [Implementation and operational guidance](docs/README.md), [Knowledge Positions](docs/python-library-guide.md), [Implementations by language](languages/README.md), [Rust — existing native components](languages/rust/README.md), [Readers and parser mappings](readers/README.md), [Historical Neuron Connector experiment — receive, map, emit](research/neuron-connector/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-051

**[Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md)**

- Links to: [For deployments using native ingestion, document the actual Scanner, Neuron Connector and storage destination, including their installed locations, configuration and invocation. These are deployment details of the same \[Parse → Emit contract\](contracts/native-ingestion.md), not separate processing stages. The implementation inventory below describes the standalone Python library.](ENVIRONMENT.md), [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.3.md), [Knowledge Graph Relationships: The Useful 80%](Knowledge_Graph_Relationships_and_Enrichment.md), [Knowledge Positions](README.md), [For native ingestion, execute the Scanner with the appropriate Neuron Connector and destination, following the \[Parse → Emit contract\](contracts/native-ingestion.md). A successful native storage acknowledgement ends ingestion. The examples below describe direct library usage and historical host workflows, not mandatory stages of native ingestion.](RUNBOOK.md), [3. One logical record: the representation contract](contracts/common-record.md), [Native ingestion contract — Parse → Emit](contracts/native-ingestion.md), [2. The three positions and fourth-position extension](contracts/positions.md), [For the logical architecture rather than this implementation inventory, see \[Understanding JITK\](jitk-architecture-and-ingestion.md). Ordinary deterministic operations are usable without a generative LLM; optional host background integration is distinct from installed library functionality.](docs/component-and-capability-map.md), [Retrieval is not an LLM-only operation. A human, script or application may invoke a supported lookup, traversal, ranking or count directly and receive structured results without any model inference. See \[LLM-independent retrieval in the JITK architecture guide\](../docs/jitk-architecture-and-ingestion.md#example-answering-without-an-llm).](methods/retrieval.md), [Just-in-Time Knowledge: Beyond the Context Window](research/paper.md), [Just-in-Time Knowledge (JITK)](skills/knowledge-positions/SKILL.md)
- Linked from: [Native ingestion — canonical boundary](ARCHITECTURE.md), [For deployments using native ingestion, document the actual Scanner, Neuron Connector and storage destination, including their installed locations, configuration and invocation. These are deployment details of the same \[Parse → Emit contract\](contracts/native-ingestion.md), not separate processing stages. The implementation inventory below describes the standalone Python library.](ENVIRONMENT.md), [Mission](MISSION.md), [Knowledge Positions](README.md), [For native ingestion, execute the Scanner with the appropriate Neuron Connector and destination, following the \[Parse → Emit contract\](contracts/native-ingestion.md). A successful native storage acknowledgement ends ingestion. The examples below describe direct library usage and historical host workflows, not mandatory stages of native ingestion.](RUNBOOK.md), [Native ingestion contract — Parse → Emit](contracts/native-ingestion.md), [Implementation and operational guidance](docs/README.md), [For the logical architecture rather than this implementation inventory, see \[Understanding JITK\](jitk-architecture-and-ingestion.md). Ordinary deterministic operations are usable without a generative LLM; optional host background integration is distinct from installed library functionality.](docs/component-and-capability-map.md), [Retrieval is not an LLM-only operation. A human, script or application may invoke a supported lookup, traversal, ranking or count directly and receive structured results without any model inference. See \[LLM-independent retrieval in the JITK architecture guide\](../docs/jitk-architecture-and-ingestion.md#example-answering-without-an-llm).](methods/retrieval.md), [Just-in-Time Knowledge: Beyond the Context Window](research/paper.md)

### node-052

**[Knowledge Positions](docs/python-library-guide.md)**

- Links to: [Native ingestion — canonical boundary](ARCHITECTURE.md), [Attribution](ATTRIBUTION.md), [Backlog](BACKLOG.md), [Contributing](CONTRIBUTING.md), [Core Knowledge Vocabulary](CORE_VOCABULARY.md), [For deployments using native ingestion, document the actual Scanner, Neuron Connector and storage destination, including their installed locations, configuration and invocation. These are deployment details of the same \[Parse → Emit contract\](contracts/native-ingestion.md), not separate processing stages. The implementation inventory below describes the standalone Python library.](ENVIRONMENT.md), [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.3.md), [Knowledge Graph Relationships: The Useful 80%](Knowledge_Graph_Relationships_and_Enrichment.md), [Precise location and access signals](LOCATION_ACCESS.md), [Mission](MISSION.md), [Knowledge Positions](README.md), [Roadmap](ROADMAP.md), [For native ingestion, execute the Scanner with the appropriate Neuron Connector and destination, following the \[Parse → Emit contract\](contracts/native-ingestion.md). A successful native storage acknowledgement ends ingestion. The examples below describe direct library usage and historical host workflows, not mandatory stages of native ingestion.](RUNBOOK.md), [Agent reference — Knowledge Positions library](agent.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [12. Implementer's cookbook](docs/implementer-guide.md), [GPS experiment: cold-context retrieval](examples/gps/README.md), [Section-addressed JIT Knowledge — alpha](research/alpha/README.md), [Just-in-Time Knowledge: Beyond the Context Window](research/paper.md)
- Linked from: [Native ingestion — canonical boundary](ARCHITECTURE.md), [Core Knowledge Vocabulary](CORE_VOCABULARY.md), [Knowledge Positions](README.md), [Implementation and operational guidance](docs/README.md)

### node-053

**[13. Future fourth position: Resonance](docs/resonance.md)**

- Links to: —
- Linked from: [Implementation and operational guidance](docs/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-054

**[SDK reference use in an OmniGraph agent (non-normative)](docs/sdk-reference-usage.md)**

- Links to: [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)
- Linked from: [Implementation and operational guidance](docs/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-055

**[Knowledge Positions examples and expected results](examples/README.md)**

- Links to: [3.5 Executed characterization — seven real inputs and one shared record per source](conformance/characterization.md), [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md), [GPS experiment: cold-context retrieval](examples/gps/README.md), [3.3 Source → common OKF record → Location / Relation / Proximity: executable examples](examples/source-mappings.md), [3.4 Same stored values, different algorithms — implementation crosswalk](methods/algorithm-crosswalk.md), [3.2.1 Parser fidelity is mandatory: raw input → native parser output → copied OKF values](readers/native-parser-fidelity.md), [3.2.2 Recovered native-to-common translation contract (mandatory; from working code and original research)](readers/native-to-common.md), [Original GPS experiment: evidence and replay](research/EXPERIMENT.md)
- Linked from: [Knowledge Positions](README.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-056

**[GPS experiment: cold-context retrieval](examples/gps/README.md)**

- Links to: [Coverage, evidence and warnings](COVERAGE.md)
- Linked from: [Coverage, evidence and warnings](COVERAGE.md), [Knowledge Positions](README.md), [For native ingestion, execute the Scanner with the appropriate Neuron Connector and destination, following the \[Parse → Emit contract\](contracts/native-ingestion.md). A successful native storage acknowledgement ends ingestion. The examples below describe direct library usage and historical host workflows, not mandatory stages of native ingestion.](RUNBOOK.md), [Knowledge Positions](docs/python-library-guide.md), [Knowledge Positions examples and expected results](examples/README.md), [Original GPS experiment: evidence and replay](research/EXPERIMENT.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-057

**[3.3 Source → common OKF record → Location / Relation / Proximity: executable examples](examples/source-mappings.md)**

- Links to: [3. One logical record: the representation contract](contracts/common-record.md)
- Linked from: [Knowledge Positions](README.md), [12. Implementer's cookbook](docs/implementer-guide.md), [Knowledge Positions examples and expected results](examples/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-058

**[Implementations by language](languages/README.md)**

- Links to: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [12. Implementer's cookbook](docs/implementer-guide.md), [Python SDK — existing library](languages/python/README.md), [Rust — existing native components](languages/rust/README.md), [TypeScript SDK — contract entry point](languages/typescript/README.md)
- Linked from: —

### node-059

**[Python SDK — existing library](languages/python/README.md)**

- Links to: [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md), [3. One logical record: the representation contract](contracts/common-record.md), [4. Identity, exact source positions and deterministic equality](core/identity.md), [For the logical architecture rather than this implementation inventory, see \[Understanding JITK\](jitk-architecture-and-ingestion.md). Ordinary deterministic operations are usable without a generative LLM; optional host background integration is distinct from installed library functionality.](docs/component-and-capability-map.md)
- Linked from: [Knowledge Positions](README.md), [Implementations by language](languages/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-060

**[Rust — existing native components](languages/rust/README.md)**

- Links to: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md), [Independent SDF improvement review](conformance/sdf-independent-review.md), [3. One logical record: the representation contract](contracts/common-record.md), [8. Public SDK operations — required semantics, arbitrary language syntax](contracts/public-operations.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [12. Implementer's cookbook](docs/implementer-guide.md)
- Linked from: [For deployments using native ingestion, document the actual Scanner, Neuron Connector and storage destination, including their installed locations, configuration and invocation. These are deployment details of the same \[Parse → Emit contract\](contracts/native-ingestion.md), not separate processing stages. The implementation inventory below describes the standalone Python library.](ENVIRONMENT.md), [Knowledge Positions](README.md), [For native ingestion, execute the Scanner with the appropriate Neuron Connector and destination, following the \[Parse → Emit contract\](contracts/native-ingestion.md). A successful native storage acknowledgement ends ingestion. The examples below describe direct library usage and historical host workflows, not mandatory stages of native ingestion.](RUNBOOK.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [SDK adapters — existing integrations](adapters/README.md), [For the logical architecture rather than this implementation inventory, see \[Understanding JITK\](jitk-architecture-and-ingestion.md). Ordinary deterministic operations are usable without a generative LLM; optional host background integration is distinct from installed library functionality.](docs/component-and-capability-map.md), [Implementations by language](languages/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-061

**[TypeScript SDK — contract entry point](languages/typescript/README.md)**

- Links to: [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md), [3. One logical record: the representation contract](contracts/common-record.md), [8. Public SDK operations — required semantics, arbitrary language syntax](contracts/public-operations.md), [4. Identity, exact source positions and deterministic equality](core/identity.md), [For the logical architecture rather than this implementation inventory, see \[Understanding JITK\](jitk-architecture-and-ingestion.md). Ordinary deterministic operations are usable without a generative LLM; optional host background integration is distinct from installed library functionality.](docs/component-and-capability-map.md)
- Linked from: [Knowledge Positions](README.md), [For the logical architecture rather than this implementation inventory, see \[Understanding JITK\](jitk-architecture-and-ingestion.md). Ordinary deterministic operations are usable without a generative LLM; optional host background integration is distinct from installed library functionality.](docs/component-and-capability-map.md), [Implementations by language](languages/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-062

**[Methods](methods/README.md)**

- Links to: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md), [8. Public SDK operations — required semantics, arbitrary language syntax](contracts/public-operations.md), [Agent capability selection and composable traversal (non-normative profile)](methods/agent-capabilities.md), [Agent knowledge-access decisions (non-normative profile)](methods/agent-knowledge-access.md), [3.4 Same stored values, different algorithms — implementation crosswalk](methods/algorithm-crosswalk.md), [3.2.3 Recovered graph contract: ten algorithms, two additional operations, ten views](methods/graph-contract.md), [OmniGraph-first discovery policy (non-normative profile)](methods/local-discovery-priority.md), [7. Proximity: useful even when imperfect; never blocking](methods/proximity.md), [Retrieval is not an LLM-only operation. A human, script or application may invoke a supported lookup, traversal, ranking or count directly and receive structured results without any model inference. See \[LLM-independent retrieval in the JITK architecture guide\](../docs/jitk-architecture-and-ingestion.md#example-answering-without-an-llm).](methods/retrieval.md)
- Linked from: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md)

### node-063

**[Agent capability selection and composable traversal (non-normative profile)](methods/agent-capabilities.md)**

- Links to: —
- Linked from: [Methods](methods/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-064

**[Agent knowledge-access decisions (non-normative profile)](methods/agent-knowledge-access.md)**

- Links to: —
- Linked from: [Methods](methods/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-065

**[3.4 Same stored values, different algorithms — implementation crosswalk](methods/algorithm-crosswalk.md)**

- Links to: —
- Linked from: [Knowledge Positions](README.md), [Knowledge Positions examples and expected results](examples/README.md), [Methods](methods/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-066

**[3.2.3 Recovered graph contract: ten algorithms, two additional operations, ten views](methods/graph-contract.md)**

- Links to: —
- Linked from: [Core Knowledge Vocabulary](CORE_VOCABULARY.md), [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.3.md), [12. Implementer's cookbook](docs/implementer-guide.md), [Methods](methods/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-067

**[OmniGraph-first discovery policy (non-normative profile)](methods/local-discovery-priority.md)**

- Links to: —
- Linked from: [Methods](methods/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-068

**[7. Proximity: useful even when imperfect; never blocking](methods/proximity.md)**

- Links to: —
- Linked from: [Methods](methods/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-069

**[Retrieval is not an LLM-only operation. A human, script or application may invoke a supported lookup, traversal, ranking or count directly and receive structured results without any model inference. See \[LLM-independent retrieval in the JITK architecture guide\](../docs/jitk-architecture-and-ingestion.md#example-answering-without-an-llm).](methods/retrieval.md)**

- Links to: [Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md)
- Linked from: [Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md), [Methods](methods/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-070

**[The paper](paper/README.md)**

- Links to: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Reconstructing Knowledge Positions in another language](SDF/examples/README.md), [Just-in-Time Knowledge: Beyond the Context Window](research/paper.md)
- Linked from: [Knowledge Positions](README.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Reconstructing Knowledge Positions in another language](SDF/examples/README.md)

### node-071

**[Readers and parser mappings](readers/README.md)**

- Links to: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [3. One logical record: the representation contract](contracts/common-record.md), [12. Implementer's cookbook](docs/implementer-guide.md), [3.2.1 Parser fidelity is mandatory: raw input → native parser output → copied OKF values](readers/native-parser-fidelity.md), [3.2.2 Recovered native-to-common translation contract (mandatory; from working code and original research)](readers/native-to-common.md), [6. Deterministic source acquisition and adapters](readers/source-adapters.md)
- Linked from: [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md)

### node-072

**[3.2.1 Parser fidelity is mandatory: raw input → native parser output → copied OKF values](readers/native-parser-fidelity.md)**

- Links to: —
- Linked from: [Knowledge Positions](README.md), [Knowledge Positions examples and expected results](examples/README.md), [Readers and parser mappings](readers/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-073

**[3.2.2 Recovered native-to-common translation contract (mandatory; from working code and original research)](readers/native-to-common.md)**

- Links to: [3. One logical record: the representation contract](contracts/common-record.md)
- Linked from: [Knowledge Positions](README.md), [3. One logical record: the representation contract](contracts/common-record.md), [For the logical architecture rather than this implementation inventory, see \[Understanding JITK\](jitk-architecture-and-ingestion.md). Ordinary deterministic operations are usable without a generative LLM; optional host background integration is distinct from installed library functionality.](docs/component-and-capability-map.md), [Knowledge Positions examples and expected results](examples/README.md), [Readers and parser mappings](readers/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-074

**[6. Deterministic source acquisition and adapters](readers/source-adapters.md)**

- Links to: —
- Linked from: [Knowledge Positions](README.md), [SDK adapters — existing integrations](adapters/README.md), [Readers and parser mappings](readers/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-075

**[Architecture in motion — companion to the research paper](research/ARCHITECTURE_VIEWS.md)**

- Links to: [Precise location and access signals](LOCATION_ACCESS.md)
- Linked from: [Just-in-Time Knowledge — research manuscript](research/README.md), [Just-in-Time Knowledge: Beyond the Context Window](research/paper.md)

### node-076

**[Original GPS experiment: evidence and replay](research/EXPERIMENT.md)**

- Links to: [GPS experiment: cold-context retrieval](examples/gps/README.md)
- Linked from: [Knowledge Positions](README.md), [1. Purpose, sources of authority and normative language](docs/authority-and-evidence.md), [Knowledge Positions examples and expected results](examples/README.md), [Just-in-Time Knowledge — research manuscript](research/README.md), [Just-in-Time Knowledge: Beyond the Context Window](research/paper.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-077

**[Just-in-Time Knowledge — research manuscript](research/README.md)**

- Links to: [For native ingestion, execute the Scanner with the appropriate Neuron Connector and destination, following the \[Parse → Emit contract\](contracts/native-ingestion.md). A successful native storage acknowledgement ends ingestion. The examples below describe direct library usage and historical host workflows, not mandatory stages of native ingestion.](RUNBOOK.md), [Architecture in motion — companion to the research paper](research/ARCHITECTURE_VIEWS.md), [Original GPS experiment: evidence and replay](research/EXPERIMENT.md), [Section-addressed JIT Knowledge — alpha](research/alpha/README.md), [Just-in-Time Knowledge: Beyond the Context Window](research/paper.md)
- Linked from: —

### node-078

**[Section-addressed JIT Knowledge — alpha](research/alpha/README.md)**

- Links to: [Precise location and access signals](LOCATION_ACCESS.md)
- Linked from: [Precise location and access signals](LOCATION_ACCESS.md), [Knowledge Positions](docs/python-library-guide.md), [Just-in-Time Knowledge — research manuscript](research/README.md)

### node-079

**[Alpha evidence — two real manuscript excerpts](research/alpha/example/SUMMARY.md)**

- Links to: [14. Getting started: from an empty graph to working knowledge \[EKC:27\]](research/alpha/example/okf/EKC-27.md), [15. Execution-boundary capture: persistence cannot be an optional thought \[EKC:28\]](research/alpha/example/okf/EKC-28.md), [14. Getting started: from an empty graph to working knowledge \[EKC:27\]](research/alpha/fixture/paper.md)
- Linked from: —

### node-080

**[14. Getting started: from an empty graph to working knowledge \[EKC:27\]](research/alpha/example/okf/EKC-27.md)**

- Links to: —
- Linked from: [Alpha evidence — two real manuscript excerpts](research/alpha/example/SUMMARY.md), [15. Execution-boundary capture: persistence cannot be an optional thought \[EKC:28\]](research/alpha/example/okf/EKC-28.md)

### node-081

**[15. Execution-boundary capture: persistence cannot be an optional thought \[EKC:28\]](research/alpha/example/okf/EKC-28.md)**

- Links to: [14. Getting started: from an empty graph to working knowledge \[EKC:27\]](research/alpha/example/okf/EKC-27.md)
- Linked from: [Alpha evidence — two real manuscript excerpts](research/alpha/example/SUMMARY.md)

### node-082

**[14. Getting started: from an empty graph to working knowledge \[EKC:27\]](research/alpha/fixture/paper.md)**

- Links to: —
- Linked from: [Alpha evidence — two real manuscript excerpts](research/alpha/example/SUMMARY.md)

### node-083

**[Native access](research/ladybug/ACCESS.md)**

- Links to: —
- Linked from: [Knowledge Positions — LadybugDB](research/ladybug/README.md), [Load and use](research/ladybug/RUNBOOK.md)

### node-084

**[Knowledge Positions — LadybugDB](research/ladybug/README.md)**

- Links to: [3. One logical record: the representation contract](contracts/common-record.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [Native access](research/ladybug/ACCESS.md), [Load and use](research/ladybug/RUNBOOK.md), [Just-in-Time Knowledge: Beyond the Context Window](research/paper.md)
- Linked from: [Knowledge Positions](README.md)

### node-085

**[Load and use](research/ladybug/RUNBOOK.md)**

- Links to: [Native access](research/ladybug/ACCESS.md)
- Linked from: [Knowledge Positions — LadybugDB](research/ladybug/README.md)

### node-086

**[Knowledge Positions — just in time](research/ladybug/skills/knowledge-positions-ladybug/SKILL.md)**

- Links to: [Capture and contribution](research/ladybug/skills/knowledge-positions-ladybug/references/capture.md), [Native operations](research/ladybug/skills/knowledge-positions-ladybug/references/operations.md)
- Linked from: —

### node-087

**[Capture and contribution](research/ladybug/skills/knowledge-positions-ladybug/references/capture.md)**

- Links to: —
- Linked from: [Knowledge Positions — just in time](research/ladybug/skills/knowledge-positions-ladybug/SKILL.md)

### node-088

**[Native operations](research/ladybug/skills/knowledge-positions-ladybug/references/operations.md)**

- Links to: —
- Linked from: [Knowledge Positions — just in time](research/ladybug/skills/knowledge-positions-ladybug/SKILL.md)

### node-089

**[Knowledge Positions — LinkML implementation](research/linkml/README.md)**

- Links to: [Core Knowledge Vocabulary](CORE_VOCABULARY.md), [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.3.md), [Precise location and access signals](LOCATION_ACCESS.md), [Just-in-Time Knowledge: Beyond the Context Window](research/paper.md)
- Linked from: —

### node-090

**[Historical Neuron Connector experiment — receive, map, emit](research/neuron-connector/README.md)**

- Links to: [Native ingestion contract — Parse → Emit](contracts/native-ingestion.md), [12. Implementer's cookbook](docs/implementer-guide.md)
- Linked from: —

### node-091

**[OmniGraph representation of Knowledge Positions](research/omnigraph/README.md)**

- Links to: [Runbook — install by copying files](research/omnigraph/RUNBOOK.md), [Rust build prerequisites (separate from the OmniGraph representation)](research/omnigraph/rust-dependencies/README.md), [Knowledge Positions — just in time](research/omnigraph/skills/knowledge-positions-omnigraph/SKILL.md)
- Linked from: —

### node-092

**[Runbook — install by copying files](research/omnigraph/RUNBOOK.md)**

- Links to: [Rust build prerequisites (separate from the OmniGraph representation)](research/omnigraph/rust-dependencies/README.md)
- Linked from: [OmniGraph representation of Knowledge Positions](research/omnigraph/README.md)

### node-093

**[Rust build prerequisites (separate from the OmniGraph representation)](research/omnigraph/rust-dependencies/README.md)**

- Links to: —
- Linked from: [OmniGraph representation of Knowledge Positions](research/omnigraph/README.md), [Runbook — install by copying files](research/omnigraph/RUNBOOK.md)

### node-094

**[Knowledge Positions — just in time](research/omnigraph/skills/knowledge-positions-omnigraph/SKILL.md)**

- Links to: [Capture and contribution](research/omnigraph/skills/knowledge-positions-omnigraph/references/capture.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)
- Linked from: [OmniGraph representation of Knowledge Positions](research/omnigraph/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-095

**[Capture and contribution](research/omnigraph/skills/knowledge-positions-omnigraph/references/capture.md)**

- Links to: —
- Linked from: [Agent contribution and progressive disclosure (non-normative profile)](core/agent-contribution.md), [Knowledge Positions — just in time](research/omnigraph/skills/knowledge-positions-omnigraph/SKILL.md)

### node-096

**[Native operations](research/omnigraph/skills/knowledge-positions-omnigraph/references/operations.md)**

- Links to: —
- Linked from: —

### node-097

**[OmniGraph skill + append-only Knowledge Positions integration](research/omnigraph/skills/omnigraph-upstream-plus-quatrus/README.md)**

- Links to: [Operating Omnigraph](research/omnigraph/skills/omnigraph-upstream-plus-quatrus/SKILL.md), [Quatrus: scan, rescan and discover knowledge](research/omnigraph/skills/omnigraph-upstream-plus-quatrus/quatrus-ingestion.appendix.md), [JITK — Just-in-Time Knowledge skill](skills/knowledge-positions/README.md), [Appendix — JITK with available knowledge tools](skills/knowledge-positions/jitk.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)
- Linked from: [Knowledge Positions — generic JITK skill package](archive/knowledge-positions-skill-2026-11-21/README.md)

### node-098

**[Operating Omnigraph](research/omnigraph/skills/omnigraph-upstream-plus-quatrus/SKILL.md)**

- Links to: —
- Linked from: [OmniGraph skill + append-only Knowledge Positions integration](research/omnigraph/skills/omnigraph-upstream-plus-quatrus/README.md)

### node-099

**[Quatrus: scan, rescan and discover knowledge](research/omnigraph/skills/omnigraph-upstream-plus-quatrus/quatrus-ingestion.appendix.md)**

- Links to: —
- Linked from: [OmniGraph skill + append-only Knowledge Positions integration](research/omnigraph/skills/omnigraph-upstream-plus-quatrus/README.md)

### node-100

**[Just-in-Time Knowledge: Beyond the Context Window](research/paper.md)**

- Links to: [Core Knowledge Vocabulary](CORE_VOCABULARY.md), [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.3.md), [Knowledge Graph Relationships: The Useful 80%](Knowledge_Graph_Relationships_and_Enrichment.md), [Precise location and access signals](LOCATION_ACCESS.md), [Knowledge Positions](README.md), [For native ingestion, execute the Scanner with the appropriate Neuron Connector and destination, following the \[Parse → Emit contract\](contracts/native-ingestion.md). A successful native storage acknowledgement ends ingestion. The examples below describe direct library usage and historical host workflows, not mandatory stages of native ingestion.](RUNBOOK.md), [Native ingestion contract — Parse → Emit](contracts/native-ingestion.md), [Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md), [Architecture in motion — companion to the research paper](research/ARCHITECTURE_VIEWS.md), [Original GPS experiment: evidence and replay](research/EXPERIMENT.md)
- Linked from: [Native ingestion — canonical boundary](ARCHITECTURE.md), [Knowledge Positions](README.md), [For native ingestion, execute the Scanner with the appropriate Neuron Connector and destination, following the \[Parse → Emit contract\](contracts/native-ingestion.md). A successful native storage acknowledgement ends ingestion. The examples below describe direct library usage and historical host workflows, not mandatory stages of native ingestion.](RUNBOOK.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Deterministic recovery of historical Knowledge Positions](SDF/examples/DETERMINISTIC-HISTORICAL-RELOCATION.md), [1. Purpose, sources of authority and normative language](docs/authority-and-evidence.md), [Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md), [Knowledge Positions](docs/python-library-guide.md), [The paper](paper/README.md), [Just-in-Time Knowledge — research manuscript](research/README.md), [Knowledge Positions — LadybugDB](research/ladybug/README.md), [Knowledge Positions — LinkML implementation](research/linkml/README.md), [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-101

**[Optional integration: Just-in-time knowledge (Knowledge Positions)](skills/appendices/jitk.md)**

- Links to: —
- Linked from: —

### node-102

**[JITK — Just-in-Time Knowledge skill](skills/knowledge-positions/README.md)**

- Links to: [Knowledge Positions](README.md), [Just-in-Time Knowledge (JITK)](skills/knowledge-positions/SKILL.md), [Appendix — JITK with available knowledge tools](skills/knowledge-positions/jitk.md)
- Linked from: [Knowledge Positions](README.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [OmniGraph skill + append-only Knowledge Positions integration](research/omnigraph/skills/omnigraph-upstream-plus-quatrus/README.md)

### node-103

**[Just-in-Time Knowledge (JITK)](skills/knowledge-positions/SKILL.md)**

- Links to: —
- Linked from: [Knowledge Positions](README.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md), [JITK — Just-in-Time Knowledge skill](skills/knowledge-positions/README.md)

### node-104

**[Appendix — JITK with available knowledge tools](skills/knowledge-positions/jitk.md)**

- Links to: —
- Linked from: [OmniGraph skill + append-only Knowledge Positions integration](research/omnigraph/skills/omnigraph-upstream-plus-quatrus/README.md), [JITK — Just-in-Time Knowledge skill](skills/knowledge-positions/README.md)

### node-105

**[SDK validation tools](tools/README.md)**

- Links to: [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md)
- Linked from: [Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)

### node-106

**[Knowledge Positions SDF — specification and developer guide](unified-knowledge-context.md)**

- Links to: [Knowledge Positions](README.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [SDK adapters — existing integrations](adapters/README.md), [OmniGraph agent startup and delegation (non-normative profile)](adapters/omnigraph/agent-startup.md), [OmniGraph automatic JITK host integration (non-normative profile)](adapters/omnigraph/jitk-host-contract.md), [3.5 Executed characterization — seven real inputs and one shared record per source](conformance/characterization.md), [10. Mandatory conformance suite: no claims without execution](conformance/requirements.md), [3. One logical record: the representation contract](contracts/common-record.md), [0. FIRST LAW — the entire mechanism before any implementation detail](contracts/first-law.md), [2. The three positions and fourth-position extension](contracts/positions.md), [8. Public SDK operations — required semantics, arbitrary language syntax](contracts/public-operations.md), [Agent contribution and progressive disclosure (non-normative profile)](core/agent-contribution.md), [4. Identity, exact source positions and deterministic equality](core/identity.md), [3.2.4 Existing location, evolution and recovery: selective behavior, not another ingestion phase](core/known-location-and-recovery.md), [11. Lifecycles, updates, concurrency, storage and performance](core/lifecycle.md), [3.6 On-touch enrichment and cold reconstruction — essential operational example](core/on-touch-recovery.md), [5. Relationship rules and enrichment boundary](core/relations-and-enrichment.md), [Agent knowledge workflow — optional OmniGraph profile](docs/agent-knowledge-overview.md), [1. Purpose, sources of authority and normative language](docs/authority-and-evidence.md), [For the logical architecture rather than this implementation inventory, see \[Understanding JITK\](jitk-architecture-and-ingestion.md). Ordinary deterministic operations are usable without a generative LLM; optional host background integration is distinct from installed library functionality.](docs/component-and-capability-map.md), [12. Implementer's cookbook](docs/implementer-guide.md), [13. Future fourth position: Resonance](docs/resonance.md), [SDK reference use in an OmniGraph agent (non-normative)](docs/sdk-reference-usage.md), [Knowledge Positions examples and expected results](examples/README.md), [GPS experiment: cold-context retrieval](examples/gps/README.md), [3.3 Source → common OKF record → Location / Relation / Proximity: executable examples](examples/source-mappings.md), [Python SDK — existing library](languages/python/README.md), [Rust — existing native components](languages/rust/README.md), [TypeScript SDK — contract entry point](languages/typescript/README.md), [Agent capability selection and composable traversal (non-normative profile)](methods/agent-capabilities.md), [Agent knowledge-access decisions (non-normative profile)](methods/agent-knowledge-access.md), [3.4 Same stored values, different algorithms — implementation crosswalk](methods/algorithm-crosswalk.md), [3.2.3 Recovered graph contract: ten algorithms, two additional operations, ten views](methods/graph-contract.md), [OmniGraph-first discovery policy (non-normative profile)](methods/local-discovery-priority.md), [7. Proximity: useful even when imperfect; never blocking](methods/proximity.md), [Retrieval is not an LLM-only operation. A human, script or application may invoke a supported lookup, traversal, ranking or count directly and receive structured results without any model inference. See \[LLM-independent retrieval in the JITK architecture guide\](../docs/jitk-architecture-and-ingestion.md#example-answering-without-an-llm).](methods/retrieval.md), [3.2.1 Parser fidelity is mandatory: raw input → native parser output → copied OKF values](readers/native-parser-fidelity.md), [3.2.2 Recovered native-to-common translation contract (mandatory; from working code and original research)](readers/native-to-common.md), [6. Deterministic source acquisition and adapters](readers/source-adapters.md), [Original GPS experiment: evidence and replay](research/EXPERIMENT.md), [Knowledge Positions — just in time](research/omnigraph/skills/knowledge-positions-omnigraph/SKILL.md), [Just-in-Time Knowledge: Beyond the Context Window](research/paper.md), [SDK validation tools](tools/README.md)
- Linked from: [Knowledge Positions](README.md), [Knowledge Positions — Software Development Framework (SDF)](SDF/README.md), [For the logical architecture rather than this implementation inventory, see \[Understanding JITK\](jitk-architecture-and-ingestion.md). Ordinary deterministic operations are usable without a generative LLM; optional host background integration is distinct from installed library functionality.](docs/component-and-capability-map.md), [SDK reference use in an OmniGraph agent (non-normative)](docs/sdk-reference-usage.md), [Knowledge Positions — just in time](research/omnigraph/skills/knowledge-positions-omnigraph/SKILL.md), [OmniGraph skill + append-only Knowledge Positions integration](research/omnigraph/skills/omnigraph-upstream-plus-quatrus/README.md)
