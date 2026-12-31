---
type: Guide
title: Knowledge Positions
description: Start here to understand, use or implement Knowledge Positions.
tags: [topic]
---

# Knowledge Positions

## The three authoritative JITK documents

- [SDF](SDF/README.md): What must be true.
- [Roadmap](ROADMAP.md): What remains to be done.
- [Runbook](RUNBOOK.md): How to operate, build, install and verify it.

Use the linked detailed chapters and evidence through these entry points. Handoffs and research preserve history and provenance; do not use them as a competing specification, backlog or operating manual.


**Current framework:** SDF 1.8.0 — [authoritative specification](unified-knowledge-context.md#contract-sections) · [canonical MCP contract](contracts/mcp-operations.md) · [conformance](conformance/requirements.md). The developer guide and examples are not the normative contract.

**Paper II research (not released):** [Temporal graph capability and change-impact acceptance](research/A2A-PAPER-II-TEMPORAL-IMPLEMENTATION.md#9-change-impact-and-lifecycle-closeout--2026-12-03).

## Why Knowledge Positions? — human-visible benefits

Knowledge Positions is valuable independently of Just-in-Time Knowledge, any particular database, agent framework or model. Its proposition is not a novel AST, graph or vector algorithm: it is the ability to approach the same source-backed knowledge through complementary positions and carry that knowledge into subsequent work.

| Benefit | What a person or intelligence gains |
|---|---|
| Find knowledge from multiple directions | An imperfect match can open a path to exact evidence; no single method must solve the entire inquiry. |
| Understand more than the immediate answer | Different methods can yield the same answer but different useful surrounding knowledge, associations and alternatives. |
| Continue investigating | A result is an addressable starting point for another inquiry, not a dead-end response. |
| Discover what was not asked | Complementary context can expose overlooked questions, structural correspondences and opportunities to reuse capabilities. |
| Share discoveries precisely | Another investigator can independently resolve the same source-backed evidence and disagree with the interpretation. |
| Reuse effort | Established positions and accepted findings can support subsequent investigations without repeating their discovery. |
| Scale independent intelligence | Many authorized consumers can investigate shared knowledge without shared conversational memory or identical models. |
| Verify and preserve findings | Return to original evidence and preserve independently resolvable provenance, even when disposable working projections are removed. |

**Represent, do not replace.** Adding vector information supplies another access value to the same knowledge; it does not convert knowledge into a vector. Relations, locations and proximity remain complementary. Optional resonance supplies learned-use signals, not truth. Traverse knowledge through whatever supported positions are useful.

**Use the existing deterministic proximity solution.** Vector access does not require semantic embeddings or an LLM. Use the implemented deterministic feature representation and supported similarity algorithms to produce useful approximate leads; close enough is sufficient to open another knowledge position and verify original evidence. Lexical, fuzzy and vector methods are complementary, not claims of semantic equivalence. Exercise the actual supported algorithms individually and in useful combinations before declaring a capability missing. Intelligence may interpret evidence when needed, but is not the solution to the deterministic proximity requirement. Durable semantic discoveries follow the existing qualified enrichment boundary.

The combinatorial method matrix supplies complementary candidates, not a vote for truth. A strong answer is evidence-supported and uncertainty-qualified, with useful surrounding knowledge that supports association, experience and continued inquiry. Immediate, expanded, generative, transferable and ephemeral knowledge can interact without a prescribed sequence. More results alone are not a benefit; measure their actual contribution.

**Scale amplifies the benefits without requiring a fundamentally different knowledge architecture.** Representation may cost additional storage and computation; the relevant question is what investigative capability and reusable effort that investment purchases. These are intended benefits and research propositions, not blanket benchmark claims. See [retrieval and investigative loop](methods/retrieval.md#9-retrieval-and-investigative-loop), [implementation lessons](docs/jitk-architecture-and-ingestion.md#implementation-lessons--shared-knowledge-complementary-methods-and-scale) and [research evidence](research/README.md).

## Purpose

Find, connect and reuse knowledge without having to rediscover it each time.

Knowledge Positions makes the same source-backed knowledge accessible through **Location, Relation and Proximity**. A knowledge graph can exist independently of Knowledge Positions; the method can also be applied to that graph.

Resonance is accessible through those three positions. An [optional learned-use profile](docs/resonance.md) records successful independent uses by activity. See the [shared glossary](#shared-glossary).

The existing Python library is **legacy compatibility/reference only**: it retains its historical lifecycle and IDs. For a current target implementation follow the [SDF lifecycle](core/lifecycle.md) and cookbook, not the legacy admission defaults.

### Independent knowledge, combined investigation

Keep authoritative sources and knowledge domains independently owned, scoped and maintained. A task may need several domains: documentation, a project, and another relevant knowledge base, for example. JITK lets the intelligence explicitly discover and retrieve from the authorized domains at the moment of need, resolve each contribution to its original evidence, and assemble the working context. Combining evidence for an investigation is not merging stores, duplicating knowledge identities, implicitly federating search or granting access to a protected source. The operator decides what is separated and what is available to a given activity. An unavailable domain remains unavailable.

## Requirements

| What must be true | Where to learn more |
|---|---|
| The same knowledge has one identity across access methods. | [First Law](contracts/first-law.md) |
| Preserve what the source knows; do not invent missing values. | [Common record](contracts/common-record.md) |
| Location, Relation and Proximity work against the same record. | [Framework contract](unified-knowledge-context.md) |
| Implementations demonstrate their behavior with evidence. | [Conformance requirements](conformance/requirements.md) |

## Related knowledge

| I want to understand… | Continue here |
|---|---|
| What Just-in-Time Knowledge means | [Research papers I, II and III](research/README.md) |
| How to build an implementation | [SDF developer guide](SDF/README.md) |
| How to construct and enrich a knowledge graph | [Knowledge Graph Relationships and Enrichment](Knowledge_Graph_Relationships_and_Enrichment.md) |
| How knowledge and schemas evolve safely | [Knowledge Asset Evolution](Knowledge-Asset-Evolution-Spec-v1.6.5.md) |
| How an agent can use available knowledge | [JITK skill](skills/jitk/README.md) |
| How the components fit together | [Implementation cookbook](docs/implementer-guide.md) |
| How the documentation itself is connected | [Documentation knowledge graph](index.md) |

---

<details>
<summary><strong>Existing reference documentation, examples and API — expand when needed</strong></summary>

## Start here — choose one goal
You do not need to read the whole directory.

**[Browse the documentation knowledge graph](index.md)** — all source documents and their native links and backlinks.

| I want to… | Open this next |
|---|---|
| Understand Knowledge Positions or build a kit | **[SDF developer guide](SDF/README.md)** — one reading path, with assembly and verification instructions. |
| See what the existing Rust implementation does | [Current inspected Rust components](languages/rust/README.md) — source and known gaps. |
| Use knowledge tools as an agent | [JITK skill](skills/jitk/README.md) — independent of whether KP is available. |
| Run the historical Python reference example | [Python getting started](#install-and-run-your-first-example). |
| Read the research and experiments | [Papers I, II and III](research/README.md) — separate from the implementation contract. |
| Install and use the Ladybug JITK implementation | [Ladybug JITK](research/ladybug/README.md) and [shared-owner runbook](research/ladybug/RUNBOOK.md#shared-owner-0610), [source access](research/ladybug/RUNBOOK.md#owner-context-source-access-checker) and [operational acceptance](research/ladybug/MCP-ACCEPTANCE.md). The native Ladybug 0.6.32 implementation is pinned to SDF 1.6.1; full certification remains unestablished. |

**Not sure? Open the SDF guide first.** The rest of this README explains the existing Python reference library; it is not a prerequisite for Rust or another kit.

**One knowledge identity. Many ways to find, traverse, verify and reuse it—without losing the source or starting over.**

Knowledge Positions is an experimental, source-backed knowledge library and a language-neutral framework contract (UKC/1, the candidate common record contract). It is for software that needs to preserve and retrieve knowledge from code, documents, conversations, structured data, and other sources **without repeatedly interpreting what the source already says**.

It is **not** an agent, LLM, database, ingestion service, or required application framework. An application calls the library or plugs existing implementations into the same contract. The application chooses its source readers, storage, search methods, and access policy.

![Knowledge Positions: original source, shared record, navigation, and evidence](diagrams/knowledge-loop.svg)

For the existing universal Rust scanner, target-specific emitter, KP writer, KP enricher and optional MCP integration, use the [SDF implementation cookbook](docs/implementer-guide.md).

## Where this fits in Just-in-Time Knowledge

JITK helps widen understanding as well as find answers. The five forms of working knowledge are immediate, expanded, generative, transferable and ephemeral. A related item might reveal a question we had overlooked (concept blindness) or suggest a new use for a familiar method (exaptation). Intuition can point us toward a connection that still needs checking. See [Paper I, §4](research/paper.md).

Start with [Understanding JITK — architecture, ingestion and independent retrieval](docs/jitk-architecture-and-ingestion.md). The core knowledge capabilities do not require an LLM; supported exact, graph, lexical, fuzzy and other operations can return results directly to a human or application.

The canonical [native ingestion contract](contracts/native-ingestion.md) defines **Parse → Emit** and the Scanner → Neuron Connector → Storage architecture. Knowledge Positions processing is independent of that path.

**Just-in-Time Knowledge (JITK) is the larger research and engineering effort** to make accumulated knowledge available, reusable and able to evolve through work. Direct lookup, AST/tree navigation, graph algorithms, lexical search, vector similarity and database queries already provide different ways to reach knowledge. **Knowledge Positions is the optional, cross-method representation that lets these methods operate on the *same source-backed identity*, with its known values available for the next method to use.** It is not one more search engine alongside those methods. A search result can become a graph traversal, a structural read, a ranking or a source verification without creating a new knowledge object or prescribed conversion chain. Each usable method requires its corresponding recorded values and a compatible mapping to that identity; unavailable values remain unknown.

The Knowledge Positions framework documents how to implement this shared-identity method. The [JITK skill](skills/jitk/SKILL.md) helps an agent use available knowledge capabilities with or without Knowledge Positions, and without reading the framework as a prerequisite. Files, codebase tools, OmniGraph, search engines and other systems provide access and execution, not competing knowledge identities by default.

For the research framing and how the paper, method, framework, skill and storage systems relate, see [§1.2 of the canonical JITK paper](research/paper.md#12-the-larger-endeavor-jitk-knowledge-positions-and-practical-use).

## What problem does this solve?

Imagine an application has already encountered a source file, a paragraph, and a link to another document. A later question may start with a filename, a nearby concept, or the related document. Without a shared identity and preserved source positions, each route can create a different representation and require a new investigation.

**Knowledge Positions keeps a lightweight navigational record—one identity, source/version locator, known positions and native links—rather than copying the source or pre-enriching every conceivable relationship.** Location resolves exact evidence; Relation makes observed or qualified connections traversable; Proximity offers lexical, fuzzy and compatible-vector candidates. These are three addressable aspects of the *same record*, not three methods that must be executed in order. For example, a lexical hit can resolve a record ID, a graph traversal can follow its real edges, a structural reader can inspect its native node, and a query can filter its recorded attributes—all without changing the identity. A method that lacks the required recorded values cannot fabricate them; new verified findings enrich that same identity with provenance.

**Why use this reference library rather than build it from scratch?** The existing Python library already supplies source-position records, deterministic repeat admission within its legacy identity scheme, directed relationships, graph traversal/algorithms, deferred vectors, persistence, and lifecycle operations. The framework contract specifies how independent implementations should preserve identity, native values, provenance, failure states, and portability. Its examples and conformance requirements make results inspectable instead of merely plausible.

The contract is language-neutral. **The currently installable implementation here is Python; Rust scanner/ingester source exists in a separate workspace; a complete TypeScript binding is not yet supplied.** Do not mistake the existing Python library's historical record IDs for certified UKC/1 canonical IDs.

## Quick start — capture working conversations

For the existing Python capture workflow, open the [Python reference guide](docs/python-library-guide.md#quick-start--capture-working-conversations). For the current Rust kit, use [Rust components](languages/rust/README.md).

## Install and run your first example

Requirements: Python 3.10+, Git, and access to the public repository. The example uses only the existing library, with embeddings deferred. It does **not** require an LLM, API key, GPU, database server, or source files from anyone else's machine.

```sh
git clone https://github.com/l00p3rl00p/barely-passable-ai-stuff.git
cd barely-passable-ai-stuff/knowledge-positions
python -m pip install .
python examples/sdk_first_use.py
```

The install uses the existing [`pyproject.toml`](pyproject.toml). Its declared Python dependencies are `networkx`, `numpy`, and `sentence-transformers`; **this particular example does not load or download an embedding model**.

### What the example does

1. Records two passages with exact UTF-8 byte ranges and the original source SHA-256.
2. Re-admits the first passage and checks that its identity stays the same.
3. Records an observed `next_passage` relationship and reads it through the graph.
4. Verifies the next passage against the original bytes.
5. Saves and reloads the existing graph without changing the identities.

**Expected output (JSON):**

```json
{
  "same_identity": true,
  "nodes": 2,
  "edges": 1,
  "first_text": "Alpha is a paragraph.",
  "next_text": "Beta follows Alpha.",
  "vector_status": "unknown",
  "source_verified": true,
  "reloaded": true
}
```

The [complete example](examples/sdk_first_use.py) asserts this output; a failed assertion produces a nonzero exit status. It demonstrates the **existing Python API** only; it does not imply that all UKC/1 conformance tests pass.

Run the standalone smoke check after installation:

```sh
bash tools/check-sdk.sh
```

It compiles the existing library and first-use example, then runs the example's assertions. It is a **smoke test**, not UKC/1 certification.

## Cookbook: choose the result you want

| Goal | Existing recipe / example | Compare with |
|---|---|---|
| Build, search, traverse, and read exact evidence | [GPS end-to-end walkthrough](examples/gps/README.md) | [Recorded GPS evidence](research/EXPERIMENT.md) |
| Preserve Python source structure and imports | [Code example](examples/source-mappings.md#a-code--actual-parser-shape-not-invented-software-semantics) | [Native parser observations](readers/native-parser-fidelity.md) |
| Read links from HTML, Markdown, or a book | [Seven source-mapping examples](examples/source-mappings.md) | [Recorded characterization](conformance/characterization.md) |
| Preserve CSV values without inventing numeric types | [CSV shoe-size example](examples/source-mappings.md) | [Native-to-common field mapping](readers/native-to-common.md) |
| Make opaque files discoverable without interpreting their contents | [Binary example](examples/source-mappings.md) | [Algorithm crosswalk](methods/algorithm-crosswalk.md) |
| Check whether another implementation is equivalent | [UKC/1 conformance requirements](conformance/requirements.md) | [Contract and certification conditions](contracts/public-operations.md) |

The [full example collection](examples/README.md) groups the original inputs, preserved values, and observed outputs. Some historical characterization runners are not checked into `main`; those pages state this limitation instead of claiming they are runnable.

## Use the API you actually have

The current Python distribution exposes `KnowledgePositions` from [`knowledge_positions.py`](knowledge_positions.py). These are **real existing entry points**, not speculative framework functions:

| Task | Existing Python API |
|---|---|
| Admit a source-backed passage | `add(source, text, version=..., position=..., defer_embedding=True)` |
| Read recorded items | `graph.nodes[id]` |
| Record and navigate observed relationships | `link(...)`, `neighbors(id)`, `graph_view(...)` |
| Select graph algorithms | `core_algorithms(...)`, `derive_graph(...)` |
| Find candidates | `search(text)`; vector computation when an encoder is supplied |
| Refine within-source position | `record_item_position(...)` |
| Preserve and reload a graph | `save(path)`, `KnowledgePositions.load(path)` |
| Manage changed sources and knowledge history | `mark_source_changed(...)`, `invalidate(...)`, `deprecate(...)` |

Use [the complete existing Python library guide](docs/python-library-guide.md) for capture workflows and graph behavior. The current library raises standard Python exceptions such as `ValueError` and `KeyError` for invalid inputs; it does **not** yet implement every typed failure defined by the candidate [UKC/1 contract](contracts/public-operations.md).

### Language and integration boundaries

- [Python](languages/python/README.md) — the installable existing API and its compatibility limitations.
- [Rust](languages/rust/README.md) — existing native scanner and ingester source; not a falsely advertised Rust UKC library.
- [TypeScript](languages/typescript/README.md) — contract entry point, not an installable binding yet.
- [Adapters](adapters/README.md) — existing OmniGraph integration and optional agent host profiles.

The [capability map](docs/component-and-capability-map.md) separates implemented functions, adapters, specification requirements, and unverified gaps.

## How to know your result is correct

**A valid result has an identity, a source/version, the original value and location when known, honest observed/qualified relationships, and explicit unavailable values.** Similarity alone is a lead, never proof of a relationship. Exact source resolution must reject changed bytes or inaccessible sources rather than silently substitute another source.

The [UKC/1 contract](unified-knowledge-context.md) defines the common record, canonical IDs, API semantics, supported method families, and import/export requirements. [Conformance](conformance/requirements.md) describes the required behavior for a conforming implementation, including source-fidelity, cross-language comparison, and failure states. A contract specification or successful Python example is **not a claim of full UKC/1 certification**.

## Framework reference, maintenance, and origins

- [UKC/1 specification and API reference](unified-knowledge-context.md)
- [First Law: one identity, one common knowledge record](contracts/first-law.md)
- [Canonical identity](core/identity.md), [source adapters](readers/source-adapters.md), [data interchange](contracts/common-record.md)
- [Contributing](CONTRIBUTING.md), [coverage and limitations](COVERAGE.md), [existing research](research/paper.md)
- [Original Python project guide](docs/python-library-guide.md)

**Status:** Experimental Python library (`0.1.0` in `pyproject.toml`) and UKC/1 candidate specification. The original sources and accepted discoveries are authoritative; graph and search indexes are reconstructable projections. Other implementations may use any suitable language, parser, or database as long as they meet and demonstrate the shared contract.

</details>

## Shared glossary

| Term | Meaning in this project |
| --- | --- |
| JITK, KP, SDF | Just-in-Time Knowledge makes relevant knowledge available when needed. Knowledge Positions identifies source-backed items. The Software Development Framework defines implementation and acceptance requirements. |
| Location, Relation, Proximity | The three positions used to access the same item through its source, graph relationships and similarity, respectively. Paper I uses Source, Graph and Vector. |
| Resonance | Experience associated with knowledge in an activity. The optional [profile](docs/resonance.md) records eligible uses. Results obtained through resonance alone cannot reinforce themselves. |
| Knowledge domain, field | A knowledge domain is an independently addressable, operator-selected boundary for knowledge, retrieval, maintenance and recovery. A field is a subject area. Transferring an idea across fields grants no access to another domain. |
| UKC/1, UKC-xx | The common record contract and its [numbered conformance checks](conformance/requirements.md). |
| OpenTelemetry, OKF | OpenTelemetry spans describe execution. Open Knowledge Format governs [knowledge interchange](contracts/common-record.md). |
| Touch, promotion | A [touch](core/lifecycle.md) is a stage in an item's lifecycle, beginning at Touch 0. In Paper I, promotion means retaining a repeatedly retrieved item or a durable link to it. |
| Qualified convergence, QXAND | A pattern of relevant observations that merits investigation. Paper I uses QXAND in discussing this signal. Agreement alone does not establish correctness. |
| PI, SIPOC | A planning increment is a period for reviewing work. SIPOC describes suppliers, inputs, process, outputs and customers. |
| Receding-horizon control | Act on the current plan and reassess the remaining steps as conditions change. |
| Session Recorder | The system discussed in Paper III for recording session activity alongside the work. |
| First and second referral | Two distinct referral tasks in the study discussed in Paper III, Figure 7. |
| DSH | The SDK example in Paper I illustrating a recurring development constraint. |
| Storage target, Ladybug Release 1, OmniGraph | A target is a destination for a native implementation. [Ladybug Release 1](RELEASE-1.md) is the first native release discussed in the papers. OmniGraph is a graph storage candidate. A proposal for several targets does not establish their acceptance. |
