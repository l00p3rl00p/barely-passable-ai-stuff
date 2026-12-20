---
type: MarkdownDocument
title: "Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval"
---
# Understanding Just-in-Time Knowledge — architecture, ingestion and independent retrieval

## Purpose

Just-in-Time Knowledge (JITK) makes accumulated information available for discovery, retrieval, reuse and intelligent work. Original sources remain authoritative. Storage and knowledge representations are reconstructable projections. The goal is to make reconstruction fast, inexpensive and ordinary, rather than make a database indispensable.

The [research paper](../research/paper.md) explains the broader endeavor. The [Knowledge Positions SDK](../README.md) provides an optional shared-identity representation within JITK. The [native ingestion contract](../contracts/native-ingestion.md) specifies the ingestion boundary. This guide explains how those pieces fit together for a newcomer.

**None of the core mechanisms requires an LLM.** A human, application, script or agent can use the same capabilities. Parsing, emitting, storing, deterministic knowledge projection, graph traversal, exact lookup, fuzzy matching, lexical search and ordinary maintenance can operate independently of model inference. Optional semantic contributions by an LLM do not define or control the system.

## 1. Architecture — numbered logical responsibilities

Numbers identify responsibilities for discussion, not mandatory sequential stages or processes.

```mermaid
flowchart TB
    O["Authoritative sources"] --> A["1 · Universal Access"]
    A --> S["2 · Scanner / Parser"]
    S --> E["3 · Neuron Connector / Emitter"]
    E --> D["Native storage (unnumbered infrastructure)"]
    D --> W["4 · Knowledge Positions Writer — Touch 0"]
    W --> K["Shared knowledge identity and positions"]
    K --> U["5 · Knowledge Positions Utilization"]
    K <--> M["6 · Maintenance — independent, no touch"]
    K --> T["7 · Enrichment — Touch 1 assessment"]
    T --> I["Touches 2/3 — qualified intelligence enrichment"]
    I --> K
    T --> K
    U -.->|original resolution| A
    U -.->|early enrichment request triggers pending Touch 1| T
```

| Number | Architectural responsibility |
|---|---|
| 1 | Universal Access — open, navigate, enumerate, read or seek authoritative resources; also usable independently for resolution. |
| 2 | Scanner / Parser — preserve complete native parser output. |
| 3 | Neuron Connector / Emitter — deliver complete native observations through an authorized destination interface and receive its acknowledgement. |
| — | Native storage — infrastructure; not a numbered processing responsibility. |
| 4 | Knowledge Positions Writer — admit representative, source-backed positions at Touch 0, independently of native ingestion. |
| 5 | Knowledge Positions Utilization — independently use available location, relation, proximity and optional resonance capabilities; available from Touch 0. |
| 6 | Maintenance — independently assess and reconcile currency, integrity and derived access; no enrichment touch. |
| 7 | Enrichment — scheduled deterministic assessment (Touch 1) followed by optional qualified intelligence discoveries (Touches 2/3). |

MCP Access is an independent invocation boundary, not a mandatory ingestion stage. Universal Access is independent of MCP Access and destination storage. Native ingestion remains functionally Parse → Emit; source access supports parsing, not a third transformation.

### Implementation and environment (distinct from architecture)

| Responsibility | Current implementation or candidate components |
|---|---|
| 1 | OpenDAL is the selected Rust access substrate; conformance is subject to operational evidence. |
| 2 | Rust scanner and native parsing libraries (including Tree-sitter where applicable). |
| 3 | Current destination-specific native emission; target environment below. |
| Native storage | Ladybug is the current native Rust target; other engines may be used under the same contract. |
| 4 | Target-native deterministic KP admission. |
| 5 | Native retrieval and computation; Semble is a named retrieval component under evaluation, not a required dependency or a claim of installed integration. |
| 6 | Independent native maintenance. |
| 7 | Deterministic worker and controlled intelligence contribution boundary. |

**Current environment:** the emitter uses destination-specific native writing implementations. **Target environment (not yet certified):** the emitter submits the complete native payload to an authorized destination MCP through Agent Gateway; the destination MCP invokes its existing native writer. If a needed native operation is absent, it can be implemented and exposed through an individually scoped virtual MCP. The gateway routes; it neither owns storage nor changes the payload. The goal is a genuinely universal emitter without duplicating native writing capabilities. The architecture remains unchanged across these environments.

```mermaid
flowchart LR
    E["3 · Emitter"] --> G["Agent Gateway — target transport"]
    G --> M["Destination MCP / virtual MCP"]
    M --> N["Existing or individually supplied native writer"]
    N --> D["Native storage"]
    D --> W["4 · KP Writer"]
```

## 2. Functional description — what we do

**Parse → Emit**

```mermaid
flowchart LR
    P["Parse<br/>Scanner"] --> E["Emit<br/>Neuron Connector"]
    E --> S["Stored native information"]
```

There are two active ingestion functions: parsing and emitting. There is no transformation stage, mapping stage or independent loading component. Serialization is an implementation requirement of emitting information, not a separate functional responsibility. The Neuron Connector is the emitter; it is not a container for independent receivers, mappers and writers.

If the parser supplies ten properties, all ten reach storage. Changing representation to meet the destination's native interface is permitted; changing substance is not. Preserve native structure, types, ordering, relationships, coordinates, metadata, diagnostics and binary values. Do not filter, truncate, summarize, infer or enrich. Use established native serialization and efficient native write capabilities. The [normative contract](../contracts/native-ingestion.md) governs details and exceptions.

## 3. Runtime — what happens during execution

```mermaid
sequenceDiagram
    participant S as Scanner
    participant N as Neuron Connector
    participant D as Storage
    S->>S: Parse
    S->>N: Complete native parser output
    N->>D: Native write
    D->>D: Store
    D-->>N: Native acknowledgement
    Note over N,D: Finished
```

1. The Scanner parses.
2. The Neuron Connector emits.
3. Storage stores and acknowledges.
4. The operation ends.

No read-back, additional verification query, confirmation record or acknowledgement write follows a successful native acknowledgement. Only an actual failure requires exception handling. Retry only when the native interface establishes that the previous operation had no effect and is retryable; handle uncertain outcomes using established destination mechanisms, not blind replay.

Efficient batching and serialization belong within emitting, not as new stages. Acceptance tests and performance measurement are external development activities, not additional runtime duties.

## 4. Correct terminology across documentation

| Perspective | Description |
|---|---|
| Architecture | Scanner → Neuron Connector → Storage |
| Functional | Parse → Emit |
| Runtime | Parser output → Native write → Storage acknowledgement |
| Runbook | Execute the Scanner with the appropriate Neuron Connector and destination. |
| Environment | Actual installation locations, configuration and invocation. |
| Implementation | Native parsing, lossless serialization and native writes. |

These describe the same capability, not different architectures. A shell command, MCP tool or host hook can invoke the same implementation. A connector may have a writer implementation internally without creating a separate architectural component.

### Retired descriptions for native ingestion

| Retired description | Reason |
|---|---|
| Parse → Transform → Emit | No transformation stage. |
| Receive → Map → Emit | Receiving and serialization are inherent in emitting. |
| Mapper as a separate ingestion component | The Neuron Connector emits directly. |
| Writer as a separate ingestion component | The Neuron Connector already writes. |
| Confirmation processor | Storage acknowledges its own writes. |
| Read-back verification as a normal stage | Successful native acknowledgement ends ingestion. |
| Neuron alone as the architectural label | Neuron Connector makes its purpose intelligible to newcomers. |

ETL (Extract → Transform → Load) and ELT (Extract → Load → Transform) are useful industry comparisons, not precise descriptions of this contract. Downstream knowledge processing is not an ingestion transformation. Historical direct SDK capture and native-to-common projection examples are separate contexts; they do not override this boundary.

## 5. Where Knowledge Positions begins

Touch 1 runs independently on a schedule or an applicable host trigger. Before accepting an intelligence contribution, complete the affected item's deterministic assessment; an early contribution triggers it on demand. A completed no-op assessment is sufficient and must not manufacture a Touch 1 mutation. Maintenance remains independent of enrichment, and retrieval is available from Touch 0.

```mermaid
flowchart TB
    subgraph I["Native ingestion"]
        S["Scanner: Parse"] --> N["Neuron Connector: Emit"] --> D["Storage: Store and acknowledge"]
    end
    D -->|"Already stored information"| W
    subgraph K["Independent Knowledge Positions processing"]
        W["KP Writer: Deterministic representative record"]
        W --> E["KP Deterministic Enricher"]
        W --> M["KP Maintainer"]
    end
```

Native ingestion is complete when storage acknowledges its write. It does not wait for Knowledge Positions. **At acknowledged KP Writer admission, JITK is operational:** consumers can retrieve using available positions and optional resonance while independent background enrichment and maintenance run. No initial LLM work is required. Later intelligence discoveries enter only through the [controlled enrichment call](../core/lifecycle.md#intelligence-enrichment-call), not direct consumer edits.

**Readiness boundary:** the emitter writes native information; the KP Writer admits Knowledge Positions; acknowledged Touch 0 makes knowledge available for use. Enrichment and maintenance follow independently and must not block retrieval. Native batching does not require waiting for the entire corpus.

- **KP Writer:** independently creates a representative Knowledge Positions record from information already stored. Initial projection is deterministic; it does not reparse the original source, introduce inference or require an LLM.
- **KP Deterministic Enricher:** independently improves location, relation and proximity access using actual target-native capabilities and source-backed evidence. No LLM or deletion.
- **KP Maintainer:** independently checks native consistency/currency and explicitly reconciles or rebuilds disposable access using native capabilities. No LLM. Later qualified human or model discoveries are separate optional intelligence touches. See [lifecycle](../core/lifecycle.md).

These responsibilities are numbered in section 1; native storage separates ingestion from independent Knowledge Positions processing. They need not be separate processes or packages. The SDF is not itself a mandatory ingestion service or scheduler.

### One identity, many usable positions

Knowledge Positions preserves one source-backed identity and its available values in an OKF-compatible record. See the [common-record contract](../contracts/common-record.md), [positions contract](../contracts/positions.md) and [research paper](../research/paper.md).

| Position | What it enables |
|---|---|
| Location / structural position | Resolve original source, version, path, span, native hierarchy and coordinates. |
| Relation | Traverse observed or qualified relationships, containment, dependencies and other recorded edges. |
| Proximity | Find or rank candidates using available lexical, fuzzy or compatible vector values. |
| Resonance | Optional independent learned-use profile; not a prerequisite to retrieval or a claim of implemented conformance. |

These are complementary aspects of one record, not separate knowledge stores or sequential processing stages. Unknown values remain unknown. A method may use the values it needs without requiring the other methods to run.

## 6. Understanding the greater JITK architecture

```mermaid
flowchart TB
    O["Authoritative sources"] --> A["1 · Universal Access"]
    A --> S["2 · Scanner / Parser"]
    S --> N["3 · Neuron Connector / Emitter"]
    N --> D["Native storage"]
    D --> W["4 · KP Writer — Touch 0"]
    W --> K["Shared knowledge identity and positions"]
    K <--> M["6 · Maintenance — independent"]
    K --> T["7 · Enrichment — Touch 1 assessment"]
    T --> I["Touches 2/3 — optional intelligence discoveries"]
    T --> K
    I --> K
    K --> U["5 · Utilization — immediately available"]
    U --> L["Exact / structural / graph / lexical / fuzzy / compatible vector"]
    L --> R["Results and source evidence"]
    R --> C["Human, application, script or optional agent"]
    A -.->|authorized original resolution| R
    U -.->|early contribution triggers pending assessment| T
```

JITK is broader than Knowledge Positions. Existing native search and direct source access can also be used without a common Knowledge Positions representation. Knowledge Positions strengthens continuity across methods where a compatible shared identity exists.

The arrows between a record and retrieval methods are alternative access routes, not a pipeline. An investigator can begin with any supported method, stop when the answer is sufficient or pivot to another method using the same identity. No LLM is required to make this navigation possible.

### Example: answering without an LLM

Suppose an application needs to find where a function is defined and which recorded functions call it.

1. A lexical or fuzzy search finds candidate function names and their source-backed identities.
2. NetworkX, a native graph query or ordinary adjacency traversal finds the recorded caller relationships.
3. A source locator returns the exact file and span if requested.
4. Return the matching names, paths, count and relationships directly as structured data.

The answer is the result of ordinary computation. The [public answer operation](../contracts/mcp-operations.md#deterministic-answer) makes that behavior callable across targets; counts must be complete within their authorized scope and evidence must remain navigable. No model needs to interpret a prompt, invent a relationship or generate prose. The same principle applies to a recipe count, dependency list, document link lookup or exact source-span retrieval. A free-form question that requires semantic interpretation may benefit from an optional model, but that is a consumer capability, not a requirement of the knowledge system.

Available retrieval mechanisms include:

| Mechanism | LLM-independent operation |
|---|---|
| Direct access | Resolve and read an authorized exact source location. |
| Native structural search | Navigate an AST, DOM or parsed document structure. |
| NetworkX / graph queries | Traverse recorded edges, calculate paths, neighborhoods and graph measures. |
| Lexical / fuzzy search | Match names or text using ordinary string and index algorithms. |
| Vector similarity | Compare existing compatible vectors; deterministic lexical encoders can also operate without an LLM. |
| Filters and aggregation | Return matching identities, counts and recorded values. |

A learned embedding encoder may be optional; its absence must not prevent supported structural, graph, exact or lexical retrieval. Do not confuse a model-based encoder with a required generative LLM.

The [retrieval contract](../methods/retrieval.md) describes method choice and evidence. The [component inventory](component-and-capability-map.md) identifies existing APIs. The [standalone example](../examples/sdk_first_use.py) runs with embeddings deferred, without an LLM or database server. The [graph operations example](../core_operations.py) uses NetworkX and NumPy over saved knowledge. These are existing SDK capabilities, not proof of the complete external ingestion deployment.

### Background operation and the role of intelligence

The intended host deployment runs ordinary ingestion, deterministic projection and maintenance in the background, independently of the human's interactive task and an LLM deciding to call a tool. Bind established host execution boundaries, scheduled work or ordinary source events as appropriate. No generative model is required in that execution path.

An LLM may consume retrieved evidence, formulate a search, or contribute qualified discoveries from actual work. It is not the scheduler, parser, connector, database, required query executor or gatekeeper for knowledge maintenance. Human and programmatic consumers must be able to obtain supported results without it.

Background automation is a deployment responsibility, not proof that a standalone SDK install starts workers or installs hooks. The current deployment's actual automation, latency and conformance must be demonstrated separately. See [Environment](../ENVIRONMENT.md) and [Runbook](../RUNBOOK.md).

### Relationship to the paper, SDK and skill

| Part | Purpose |
|---|---|
| JITK research and [paper](../research/paper.md) | Explain and test the broader method of making knowledge available just in time. |
| Knowledge Positions [SDF](../unified-knowledge-context.md) | Define the portable shared-identity representation and operations, with implementation evidence distinguished from the contract. |
| [Native ingestion contract](../contracts/native-ingestion.md) | Establish Parse → Emit and the separation from downstream processing. |
| [JITK skill](../skills/jitk/SKILL.md) | Optional instructions for agents using available capabilities; not a prerequisite for execution. |
| [Evolution specification](../Knowledge-Asset-Evolution-Spec-v1.6.5.md) and [relationships and enrichment](../Knowledge_Graph_Relationships_and_Enrichment.md) | Govern portable assets, lifecycle and qualified enrichment rather than native ingestion. |

## Permanent mission

Speed beats everything.

Sources are durable. Projections are disposable.

Losing the database should be an inconvenience, not a disaster.

If rescanning is faster than recovery, rescan.

The database is a map of the knowledge. It is not the knowledge itself.

Ingestion should be so fast and ordinary that the human never needs to think about it.

**Parse → Emit.**

## Implementation examples — custody, scale and collective investigation

These are analogies and implementation examples, not requirements, prescribed topologies or measured performance claims. The [SDF custody principles](../SDF/README.md#reference-versus-ingestion--choosing-custody) govern both modes.

| Decision | Personal (illustrative 1 GB) | Professional (illustrative 20 GB) | Enterprise (illustrative 10 TB) |
|---|---|---|---|
| Reference | Preference, owned files, external SDKs | Temporary log investigation, large presentations or media | Distributed authoritative logs and existing databases |
| Ingestion | Manuscript preservation, offline travel | Local repeated access, durable research | Independent availability, required evidence retention |
| Resources | Laptop, local SSD | Workstation or server | Temporary object storage and multiple native databases |
| Consumers | Human and assistant | Independent investigators | Hundreds or thousands of agents |
| Completion | Keep or remove domain | Preserve findings, release working data | Preserve accepted findings and evidence, dismantle temporary infrastructure |

For a connected personal user, the difference may be almost entirely preference. A 3 MB presentation that becomes 120 MB after media additions, a 10 GB video, or a large geospatial file illustrates why source payload and useful knowledge representation are distinct. A Google Drive document needed on an offline flight illustrates the reciprocal benefit of ingestion. Neither mode mandates full RAM materialization. Existing canonical knowledge in another database can be accessed through supported native interfaces without unnecessary duplication. Actual format and cross-database support must be established.

### Enterprise investigation analogy

Imagine a multinational cloud operator investigating a New England data-center incident using logs held across Poland, China and other regions. Subject to authorized access, residency and retention boundaries, provision temporary storage and compute where appropriate (for example, S3 and several native database instances). Reference authoritative logs; establish KPs through supported native access and admission. Use existing indexes, native selectors, graph, proximity and source resolution to direct subsequent investigation rather than repeatedly asking each model to process the full corpus. Native scanning and computation still incur costs; no universal sublinear access guarantee is implied.

Establish knowledge once and exploit it repeatedly. For illustration, a $10,000 establishment cost shared by 1,000 agents allocates $10 per agent before ongoing compute, storage, network and model costs. Each agent can pursue independent hypotheses, share canonical KP identities and evidence coordinates, and independently resolve and examine the same original evidence without trusting another agent's interpretation or repeating its discovery. Preserve accepted findings and their independently resolvable provenance before releasing temporary projections and infrastructure. Preserve actual evidence when required; original logs remain unchanged. Deletion of working infrastructure must not delete originals or required findings.

### Evaluating the implementation

Compare equivalent investigative outcomes against credible alternatives, including existing indexed log analytics and retrieval systems, not only repeated full-corpus LLM reading. Measure establishment cost and latency, retained bytes including KP expansion, peak memory, transfer, retrieval latency, concurrent throughput, model tokens, evidence correctness, coverage, independent reproducibility, useful discoveries and total cost across repeated investigations. Distinguish one-time establishment from marginal use. Test preservation and resolution after temporary infrastructure is removed. The hypothesis is that shared addressable knowledge improves the economics and depth of adaptive investigation; the examples do not establish superiority.

## Implementation lessons — shared knowledge, complementary methods and scale

**Scale amplifies the benefits without requiring a fundamentally different knowledge architecture.** A connected individual may choose custody almost entirely by preference; enterprise investigations amplify acquisition, reuse, collaboration and resource economics. Reference and ingestion remain legitimate choices, including all-reference or all-ingestion deployments. An authorized read-only interface can supply knowledge without a downloadable replica when processing is permitted; a download restriction is not permission to bypass source controls. Existing owned local or remote information need not be duplicated. Offline travel, preservation and repeated local access can justify retention. Large media, presentations, geospatial files and logs illustrate the difference between payload and useful knowledge. Selective reads and bounded streaming are independent of custody. See the preceding matrix and SDF.

### Represent, do not replace

A common KP identity may expose source-native location, relation, proximity and optional resonance. Adding a vector value does not convert the knowledge into a vector or replace its original information. Adding an edge does not replace its source address. Each available value enables a different method of following knowledge; graph edges are one such method, not the entirety of traversal. Preserve native capabilities and use existing algorithms and libraries. Do not require every position to have every access value.

Representation can cost substantially more storage than the source. Illustrative 10x or 13x expansion, or a 20 GB log corpus with a hypothetical 300 GB representation, is not an established universal ratio. Account for the actual KP, index, enrichment and native storage costs separately from retained source payload. Evaluate the investigative capability purchased by that cost, not storage reduction alone.

### Combinatorial method matrix — complementary contributions

A matrix of supported methods or method combinations exposes candidate results, not a declaration of the right answer. An investigator may receive contributions it would not independently have chosen to request. Some combinations yield useful complementary context, some overlap, some mislead, and some supply too much information. The implementation should make actual method contributions available to the consumer under the existing bounded working-set and continuation contract. Do not require all combinations to execute, prescribe a sequence, or assume that a combination is better merely because it produces more results. Keep provenance, canonical identities and distinct evidence; account for duplicate and overlapping spans. Use deterministic computation for selection, joins, counts and other supported operations rather than requiring an LLM to inspect every record.

| Illustrative contribution | Direct answer | Surrounding knowledge |
|---|---|---|
| Exact location or lexical match | Source-backed candidate | Nearby structure and terminology |
| Relation traversal | Same or different candidate | Dependencies, containment, connections |
| Proximity (lexical, fuzzy or vector) | Potentially imperfect lead | Similar concepts, alternative explanations |
| Optional resonance | Previously useful lead | Experience-derived signal, not factual proof |
| Composed investigation | Evidence-supported strong answer | New associations, questions and directions |

The table is an analogy, not a mandatory execution matrix. An imperfect proximity result can open a path to exact original evidence. A method's inability to answer the original question does not imply its contribution is useless. A strong answer remains evidence-supported and uncertainty-qualified; exploratory leads are not factual assertions. The surrounding knowledge can improve immediate interpretation, expand understanding, generate questions, enable transfer through structural correspondence, or supply ephemeral working understanding. Association and experience can inform intuition; verify the resulting hypothesis before asserting or admitting it. More context is not automatically more knowledge, and finite model context is not durable memory. The consumer may focus, expand, pivot or stop.

### Collective knowledge, independent intelligence

An agent can share a canonical KP identity, source version and evidence location rather than transmit its entire context or require another agent to repeat discovery. An authorized second agent can resolve the same evidence, inspect surrounding knowledge, use different methods and independently disagree with the first interpretation. This works conceptually across models, humans, applications and agent frameworks without shared conversational memory. Shared knowledge does not imply shared reasoning or unrestricted access. Read-only investigations do not mutate knowledge; qualified discoveries use the existing enrichment boundary.

At enterprise scale, establish the representation once and reuse it across many independent investigations. A temporary domain may span multiple databases and object stores; these are implementation choices, not additional architectural entities. A hypothetical $10,000 establishment cost divided across 1,000 agents is $10 per agent before ongoing costs. Avoid repeated full-corpus model processing when supported native selectors, indexes and computations can direct attention to evidence. Initial parsing, indexing, network and query work still have costs; existing indexed analytics are credible comparators. Preserve accepted findings and independently resolvable evidence references (and evidence itself when necessary) before deleting temporary resources. Original logs remain untouched. The investigation survives the infrastructure only to the extent that its required evidence and resolution paths survive.

### Red-team review record and incorporated corrections

This is a documented adversarial self-review of the explanatory draft, not an independent agent review or runtime certification.

| Challenge | Correction incorporated |
|---|---|
| Reference equated with zero storage or no processing | Separate custody, source transfer, working memory and KP/index overhead; authorized reads only. |
| Scale examples treated as requirements or measured superiority | Label all sizes, costs, agent counts and topologies illustrative; compare credible indexed alternatives. |
| Vector conversion or graph-only traversal | Preserve common identity and independent access values; follow knowledge through available positions. |
| Combinatorial output mistaken for answer voting or mandatory exhaustive execution | Complementary leads, optional compositions, bounded context, evidence deduplication and actual contribution evaluation. |
| Strong answer mistaken for permission to be wrong | Evidence-supported answer with qualified uncertainty; verify leads and distinguish association from proof. |
| Shared agent context mistaken for shared truth or automatic enrichment | Independent evidence resolution, authorization, read-only operation and qualified writes. |
| Temporary teardown assumed to preserve everything automatically | Preserve accepted findings, required evidence and resolution paths independent of deleted projections. |
| Novelty or superiority asserted without evidence | Treat composition and investigative advantage as research hypotheses; evaluate direct answers, surrounding knowledge, subsequent useful questions, token and total resource cost, and reproducibility. |

These lessons elaborate existing SDF and retrieval principles; no new normative requirement, version change, parser support or runtime implementation is implied.

## Status and scope

This is the agreed architecture and intended operational behavior. It does not certify a particular Scanner, Neuron Connector, database, KP Writer, KP Enricher or background integration. The existing Python library implements a subset of SDK capabilities; the external Rust deployment and live database require their own evidence. No LLM dependency or additional processing service is introduced by this document.

## Optional temporal computation — research candidate, not runtime capability

The current working-set and graph retrieval boundary selects existing active KPs and native relations. Paper II investigates using those identities and authoritative version history to construct temporary, scoped temporal projections at **read/use time**. Do not manufacture a persistent time-series of KPs, add a touch or infer source history from an active-only set. Historical original versions and qualified relationships retain their separate evidence; event time, observed/publication time and ancestry are not interchangeable. Return reusable IDs, path/edge evidence and coverage to any application; compute natively where feasible or in a deterministic caller. The [change-impact and lifecycle matrix](../research/A2A-PAPER-II-TEMPORAL-IMPLEMENTATION.md#9-change-impact-and-lifecycle-closeout--2026-12-03) records the actual seam, remaining integration, skill/contract synchronisation and failed v1 assurance. This is proposed optional work, not an additional ingestion stage or a released SDF requirement.
