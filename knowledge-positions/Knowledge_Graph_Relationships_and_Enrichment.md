---
type: MarkdownDocument
title: "Knowledge Graph Relationships: The Useful 80%"
---
# Knowledge Graph Relationships: The Useful 80%

*A practical description of a knowledge graph that connects software, human understanding, evidence, and evolving decisions.*

## The central idea

A graph does not become useful because it has more edges. Sixty thousand relationships can create sixty thousand ways to get lost. The value comes from **a small, understandable vocabulary of relationships**, clear direction, reliable source evidence, and the ability to answer a real question.

The starting point is simple:

> **Entity → relationship → entity**
>
> A relationship should explain something worth knowing: what exists, what depends on what, what causes or produces what, what supports a claim, or what has changed.

An *entity* may be a function, document, system, person, observation, requirement, decision, or idea. An *edge* describes how two entities relate. Some statements are directly observed; others are interpretations, proposals, or unresolved questions. These are not interchangeable.

## 1. The foundation: relationships that answer most questions

The [Knowledge Positions relationship ontology](CORE_VOCABULARY.md#1-relationships) is the single authoritative vocabulary for the foundation and extended relationship families. Begin with the core and use the appropriate shared predicates for structure, classification, dependencies, information flow, implementation, evidence and provenance. Domain extensions remain available.

These relationships provide a practical starting set, **not a statistically measured 80% coverage claim**. Their purpose is to answer everyday questions such as:

- Where is it, and what does it do?
- What uses it, and what would change if it changed?
- Which requirement is it intended to satisfy?
- What proves the result, and where did that knowledge come from?

**The discipline:** Use the most specific relationship that improves an actual query. Do not create three synonyms for the same edge unless they have materially different meanings.

## 2. The enrichment: relationships added for deeper understanding

Once the foundation works, additional edges are useful for particular domains. These enrich the graph; they are not prerequisites for every graph.

### Software structure, routing, and dependencies

Use the ontology's software and engineering predicates to navigate calls, inheritance, routing, configuration, artifacts and verification coverage.

### Gaps and unresolved relationships

These are **findings about the graph**, not necessarily normal connections to invented target nodes.

| Finding | What it means | Why retain it |
|---|---|---|
| `unrouted_flag` | A command flag lacks a discovered route. | Expose possible broken command wiring. |
| `dead_space_candidate` | A symbol has no discovered inbound caller. | Surface potentially unused code without calling it dead. |
| `calls_unresolved` | A call target could not be resolved. | Avoid claiming certainty from incomplete parsing. |
| `missing_receiver` | A call receiver could not be identified. | Preserve the exact missing link for later investigation. |

An unresolved edge is **not proof of a missing dependency**. It may reflect dynamic dispatch, incomplete analysis, unsupported syntax, or a genuinely absent connection. Record which one is known.

### Execution, evidence, and intent

Use the ontology's execution, evidence and intent predicates to distinguish proposals, authorization, execution, observation, assessment and intervention.

These do not make the graph itself a judge. **An evaluation is a separate operation** that consumes relationships and evidence, then records its result with provenance. A code path that *could* write a file is not proof that a file *was* written.

### Human knowledge, decisions, and learning

Use the ontology's evidence and human-knowledge predicates to trace support, refutation, assumptions, refinements, outdated conclusions, impact and source derivation.

## 3. How intersections become knowledge

A single edge tells you one fact. A **small, well-grounded path** tells you something actionable.

For example:

```text
Requirement
    ↑ IMPLEMENTS
Function ── reads_config ──> Configuration
    │
    ├── writes_artifact ─────> Output
    │
    └── TESTED_BY <────────── Test

Runtime execution ── EMITS ──> Observation
Observation ── SUPPORTS or CONTRADICTS ──> Claim about the result
```

This answers different questions without confusing them:

1. **Structure:** What can the function do?
2. **Intent:** What is it supposed to accomplish?
3. **Execution:** What actually happened?
4. **Evidence:** What independent source confirms the result?
5. **History:** Was that conclusion refined, rejected, or superseded later?

A relationship's **direction**, scope, and evidence matter more than adding a large number of loosely defined edges.

## 4. How the knowledge center operates

The knowledge center joins **human knowledge** and **computer-derived knowledge** without making either silently overwrite the other.

```text
Human-authored knowledge ──┐
                           ├──> Portable knowledge assets
Code / docs / configs ─────┤       (Markdown + metadata + links)
Runtime observations ──────┘                  │
                                             ▼
                                Parse / index / enrich
                                             │
                              ┌──────────────┴─────────────┐
                              ▼                            ▼
                       Knowledge index               Graph relationships
                              └──────────────┬─────────────┘
                                             ▼
                              Query relevant connected facts
                                             ▼
                              Return answer + source evidence
```

**Human knowledge** includes intent, decisions, rationale, requirements, lessons, context, and corrections. **Computer knowledge** includes syntax, code structure, dependencies, file and process behavior, tests, telemetry, and observed results. **Links** join these without demanding that every source be stored in one database.

The operating rules are deliberately modest:

- **Source remains source.** Keep original text, code, event, and human decisions available. An index or semantic projection is not a substitute for them.
- **Separate ownership.** Human-authored material and machine-generated enrichment have distinguishable regions or records. Automation may suggest or annotate without silently rewriting a human decision.
- **Enrich only when relevant content changes.** In the Wiki-specific ownership profile, keep a whole-file `file_hash` as the freshness/watchdog check, then independently compare stable author-section `author_hash[]` and machine-enrichment `machine_hash[]` values only for touched files. The sentinel distinguishes ownership, not a single document-wide author unit. A changed author section initiates a materiality assessment, not automatic regeneration: formatting-only changes may leave tags, claims, and relationship hashes unchanged. Uncertain claims require review, not silent acceptance; only qualified affected dependencies need revalidation. The machine's own writes must not retrigger author enrichment.
- **Navigate across files, not only within one document.** File-local section positions contribute to a single derived repository JSON index: stable section identity, source coordinates and hash, optional vector position, and qualified cross-document edges. NetworkX can traverse the same evidence-linked graph that vector retrieval helps discover. Mere lexical overlap is a candidate relationship, not a verified semantic edge; preserve unaffected section identity and vectors when files elsewhere change.
- **Preserve qualification.** Store relationship type, direction, origin, evidence, confidence when meaningful, and lifecycle status (`observed`, `proposed`, `reviewed`, `rejected`, `superseded`, or `unresolved`).
- **Keep history.** Correct a mistaken claim by recording the correction and its source, not by pretending the earlier claim never existed.
- **Retrieve just in time.** Find the smallest connected set that answers the question; expand to the original source only when needed.
- **Treat missing evidence carefully.** An absent event is meaningful only if the source was expected to capture it and coverage is known.

The two key distinctions are **knowledge versus index** (original knowledge persists even if an index is rebuilt) and **evidence versus interpretation** (an inference never silently becomes an observation).

## 5. How OKF fits

[Open Knowledge Format (OKF)](https://github.com/GoogleCloudPlatform/open-knowledge-format/blob/main/SPEC.md) is a portable way to exchange knowledge using Markdown with YAML frontmatter, concepts, and links. It is not itself a mandatory graph database or a prescribed list of edge types.

**Cross-Wiki interoperability is inherent in the common format, not a shared domain schema.** Each Wiki may define and evolve its own schema, concept types, properties, and relationship vocabulary while remaining OKF-compatible. The meaning of standard fields such as `type`, `title`, `description`, and `tags` is shared across Wikis; their values need not be. Only `type` is mandatory for an ordinary concept, and its values are not centrally registered. Consumers accept unfamiliar types and preserve unfamiliar extension fields.

A Wiki is a boundary of knowledge organization and governance, not a boundary of knowledge relationships. For example, a books Wiki may contain a `Book`, a plumbing Wiki a `Valve`, and a code Wiki a `Function`. A book may describe the valve, and a function may calculate its operating pressure. Their standard OKF fields support shared discovery and presentation, while explicit URI references can connect the original documents across bundle boundaries. Consumers with authorized access may resolve these external references and traverse the resulting relationships without merging schemas, duplicating knowledge, or centralizing storage. OKF compatibility enables this interoperability; it does not by itself discover, resolve, or verify external relationships. Preserve unresolved targets and qualify semantic relationships using actual evidence.

A simple portable knowledge note might look like:

```markdown
---
type: decision
title: Use a shared configuration service
tags: [architecture, configuration]
---

# Use a shared configuration service

The service centralizes settings for the application.

## Relationships
- REQUIRES: [Configuration schema](../schemas/configuration.md)
- IMPLEMENTED_BY: [Configuration client](../components/config-client.md)
- DERIVED_FROM: [Architecture discussion](../sessions/architecture-discussion.md)
```

**Typed labels above are an application convention in the Markdown body**, not required OKF relationship syntax. Use the canonical ontology predicates (inverse labels in this example are presentation forms). A graph indexer can read them and build navigable relationships while the underlying notes remain ordinary, portable Markdown. If a system uses machine-readable typed edges in additional YAML fields, those fields should be documented as an extension rather than attributed to the base specification.

An extended **Knowledge Asset Evolution** profile (current version **1.6.5**) describes additions for living knowledge: human/machine ownership boundaries, a whole-file freshness watchdog plus independently hashed author sections and required machine enrichment sections, materiality-sensitive updates, human-reviewed schema evolution, and the separation of durable execution truth from derived meaning. The historical two-hash reference tests establish its original ownership boundary, not yet the generalized section-scoped refinement. Its version number belongs to that extension profile, **not to Google's OKF specification**.

**References**

- [Google — Open Knowledge Format historical specification (deprecated upstream v0.2)](https://github.com/GoogleCloudPlatform/open-knowledge-format/blob/main/SPEC.md)
- [Google — Knowledge Catalog OKF specification](https://github.com/GoogleCloudPlatform/knowledge-catalog/blob/main/okf/SPEC.md)
- Companion document: [Knowledge Asset Evolution: An OKF-Compatible Extension Profile](Knowledge-Asset-Evolution-Spec-v1.6.5.md), version 1.6.5. The [portable deterministic change contract](core/lifecycle.md#deterministic-change-decision) governs native kits; Wiki file hashes, watcher and layout are an example, not universal requirements.

---

**The point:** Build the relationships that let someone locate something, explain its purpose, trace its dependencies, test its behavior, inspect the evidence, and recover how the understanding changed. Everything else is an enrichment justified by a real question—not a competition to create the most edges.