---
type: MarkdownDocument
title: "Knowledge Positions — Software Development Framework (SDF)"
---
# Knowledge Positions — Software Development Framework (SDF)

[Knowledge Positions home](../README.md)

## Framework release: 1.4.0

Stable framework identifier: `jitk-kp-sdf`. This release supersedes SDF 1.3.0 at commit `29ab4d1b7e0730b422e9bbe736ae4498166a0046`. It makes implementation-runtime integrity and proof-of-concept isolation mandatory (SDF-RUNTIME-01), without changing the 27-operation MCP wire contract or knowledge record. Existing implementations retain their pinned versions until verified against this release. It incorporates the generic native lifecycle, controlled enrichment, maintenance and operational identity requirements. The UKC/1 record, pinned OKF interchange version, Evolution profile and research paper retain their independent versions. No record migration is implied.

**Runtime rule:** a kit executes in its explicitly selected implementation language and native destination capabilities. Experimental JavaScript reconstruction/relinking scripts are historical evidence only, never implementation dependencies or integration targets. JavaScript is permissible only when explicitly selected for the implementation itself; see the [normative runtime boundary](../contracts/public-operations.md#implementation-runtime-boundary) and [verification](../conformance/requirements.md#implementation-runtime-verification).

Every SDF implementation and component must declare its framework affiliation, exact specification revision, role, implementation revision and actual conformance status. See the normative [implementation identity contract](../contracts/public-operations.md#framework-implementation-identity) and [verification requirements](../conformance/requirements.md#framework-identity-verification). The [public MCP contract](../contracts/mcp-operations.md) defines the shared wire interface; the operational template is assembly guidance. New compatible requirements increment the SDF minor version; corrections increment patch; incompatible contract changes require a major version. Pin the actual immutable specification revision in every implementation; do not claim compatibility solely from a name or version number.

## Start here

You do not need to read every Markdown file. Pick the task you want to complete and follow only that path.

| I want to… | Start with one document |
|---|---|
| Understand the method | [First Law](../contracts/first-law.md) |
| Build or improve a kit | [Implementation cookbook](../docs/implementer-guide.md) |
| Know what data to capture | [Complete capture reference](../contracts/common-record.md) |
| Expose target-specific operational tools | [Normative MCP contract](../contracts/mcp-operations.md); [assembly template](../docs/operational-mcp-template.md) |
| Check a kit or its implementation status | [Conformance](../conformance/requirements.md) |
| Find the existing Rust components | [Rust component guide](../languages/rust/README.md) |
| Run a native deterministic enrichment/maintenance example | [Native lifecycle example](../examples/native-lifecycle/README.md) |
| Run other examples | [Examples](../examples/README.md) |
| Use JITK as an agent | [JITK skill](../skills/knowledge-positions/README.md) |
| Read the research | [The paper](../paper/README.md) |

JITK is an approach to making knowledge available when needed. KP represents knowledge through Location, Relation, Proximity and Resonance (optional learned-use profile; [contract and fixture](../docs/resonance.md)). UKC is the common record contract; OKF is the external interoperability format; the SDF is the development framework; kits implement it against native targets. The paper is an independent research perspective.

## Authoritative framework (not examples)

The [complete specification index](../unified-knowledge-context.md#contract-sections) leads to the normative contracts, core lifecycle, retrieval/method requirements, reader fidelity and conformance. The cookbook, generic runtime examples, research and target implementation inventories are separately labeled guidance or evidence; they cannot replace the requirements. A framework release identifies this entire set, not only this folder or the MCP contract.

## Build a kit: read in this order

Each step has one primary document. Follow its supporting links only when needed. Stop when the question you are answering is resolved; do not read research to discover mandatory requirements.

| Step | Open | Done when |
|---|---|---|
| 1. Understand | [First Law](../contracts/first-law.md) | You understand one identity, one logical record and independent access methods. |
| 2. Capture | [Common record](../contracts/common-record.md) | You can list required/conditional fields and unknown-value behavior. |
| 3. Process | [Lifecycle](../core/lifecycle.md) | You can distinguish touch 0–3, deterministic access enrichment and independent native maintenance; native ingestion is independently defined in the [native ingestion contract](../contracts/native-ingestion.md). |
| 4. Assemble | [SIPOC cookbook](../docs/implementer-guide.md) | You know the supplier, input, process, output, customer, native capabilities and checks for each selected component. |
| 5. Verify | [Conformance requirements and whole-framework checklist](../conformance/requirements.md) | You can account for every applicable requirement with actual pass, fail, blocked, unsupported or unverified results. |

## Reference map — open only as needed

**Framework ownership:** `contracts/`, `core/` and `CORE_VOCABULARY.md` define the language-neutral foundation. `methods/` and `conformance/` support that framework, and `docs/` provides implementation guidance. **Kit ownership:** `readers/`, `adapters/` and `languages/` contain native mappings and implementations; target-specific requirements must not silently redefine the framework. Use the universal scanner across kits and choose the emitter, writer, enricher, maintainer and optional MCP integration for each target.

The installed Python package is **legacy compatibility/reference only** for the historical API and research proofs. It does not implement the current touch-0 admission / touch-1 deterministic access lifecycle. Do not model a new kit on its mutation defaults; use the lifecycle contract and cookbook instead.


| Folder | First document | Purpose |
|---|---|---|
| Contracts | [Contracts guide](../contracts/README.md) | Normative record, ingestion and operations. |
| Core | [Core guide](../core/README.md) | Identity, lifecycle, relationships and recovery. |
| Methods | [Methods guide](../methods/README.md) | Applicable retrieval, graph and proximity methods. |
| Readers | [Reader guide](../readers/README.md) | Native parser fidelity and field mappings. |
| Implementation guidance | [Docs guide](../docs/README.md) | Cookbook, authority and component inventory. |
| Conformance | [Conformance guide](../conformance/README.md) | Requirements, evidence and review checklists. |

For the complete section-by-section normative index, see [UKC specification](../unified-knowledge-context.md). For what is actually implemented, see the [capability map](../docs/component-and-capability-map.md). Normative requirements are distinct from implementation guidance, optional host profiles, historical experiments and research.

### Existing higher-order specifications

These existing specifications extend the practical guidance beyond the introductory paper and core method; neither is rewritten or treated as a new foundational identity:

- [Knowledge Asset Evolution — OKF-compatible extension profile](../Knowledge-Asset-Evolution-Spec-v1.6.5.md): independent source/author/machine/schema hash gates, controlled enrichment, and lifecycle/event boundaries (proposal status in the existing document). The native-kit [lifecycle](../core/lifecycle.md), [enricher recipe](../docs/implementer-guide.md#recipe-d--target-kp-enricher) and [resonance profile](../docs/resonance.md) carry the portable behavior and validation; the Wiki file layout is not a kit requirement.
- [Knowledge Graph Relationships and Enrichment](../Knowledge_Graph_Relationships_and_Enrichment.md): useful directional relationship families, evidence distinctions, and qualified enrichment. Its vocabulary is descriptive, not a compulsory universal ontology.

The framework points to the specifications as authored; it does not collapse their separate rules into a rewritten summary or claim that all proposals are implemented.

The stages above are **a reading path**, not a required runtime pipeline. Location, relation, and proximity are addressable values of the **same record**; no sequential conversion between separate knowledge objects is prescribed.

## Paper and framework

- **The paper:** [Just-in-Time Knowledge: Beyond the Context Window](../research/paper.md). Its hypotheses, experiments, limitations, and evolving findings remain at their existing location; the [paper entry point](../paper/README.md) identifies it.
- **Framework reference:** Existing [conceptual](../core/), [contract](../contracts/), and [method](../methods/) documents. These define and explain the shared-identity method without prescribing a programming language.
- **Reference code and practical experiments:** The repository includes an installable [Python implementation](../knowledge_positions.py), [examples](../examples/), and [research experiments](../research/). Other language guides describe their actual status; they are not promises of completed implementations.
- **Generic skill:** The [JITK skill](../skills/knowledge-positions/SKILL.md) belongs conceptually with this framework: it describes how an agent uses available knowledge capabilities, independent of any one agent host. Provider-specific skill packaging and integration are practical examples rather than framework requirements.

The folder layout is intentionally **not** a new set of copied concepts, contracts, or examples. Links point to their existing authoritative files so that organizational cleanup does not fork the framework or disturb the working package.

## Existing outlier to review

The existing `research/` directory contains more than the manuscript: it also holds runnable connector and storage integration experiments (including OmniGraph and LadybugDB work). Those are practical demonstrations, not part of the paper's prose. They are **left where they are for now** rather than moved speculatively or treated as a third conceptual pillar.

## What this does not change

This navigation does **not** rename the Python package, rewrite or relocate the paper, declare additional conformance, or change runtime code, packaging, tests or configuration. Approved contract clarifications are owned by their linked normative sections. Any future physical moves should preserve links and test entry points and be made only when the move itself adds value.

## Reconstructed Knowledge Positions — executed, cross-language paper proof

[Run the complete current-paper reconstruction](examples/README.md) in Python or JavaScript. Both implementations read the existing public paper and archived companion without modifying them. In the latest verified execution, they produced **29 current `ukc/1` common records**, found **15 unchanged historical sections**, reproduced **15 matching lexical vectors**, and reconstructed **38 source-observed structural relations plus eight hash-qualified historical editorial navigation relations**. Another 22 historical editorial links remain inactive because the underlying source version changed.

This is the language-neutral shared-record method in actual use: one canonical source-backed identity per section, available Location/Relation/Proximity values, honest native structural metadata, verified original-byte resolution, and portable records using the current `x-ukc` interchange spelling. The [shared regression test](../tests/test_paper_reconstruction.py) can be executed locally with `python tests/test_paper_reconstruction.py`. Existing [three-touch tests](../tests/test_enrichment_budget.py) separately establish that semantic payload mutation freezes after the third touch while qualified outward relationships remain possible. No historical per-edge touch attribution is claimed.

The public example is intentionally **EKC-anchored Markdown only**; it does not claim full CommonMark AST fidelity or complete source-agnostic SDK certification. The original manuscript and historical index remain intact. This is a technical reproduction of the current paper, not a retroactive amendment to its original research.
