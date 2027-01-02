# Just-in-Time Knowledge: Beyond the Context Window

**Albert Mowatt — Working research manuscript, November 10, 2026**  
Research draft; not peer reviewed or submitted. Author approval required before submission.

## Abstract [EKC:01]

We began by trying to save tokens. That led to a different question: why were we repeatedly asking an intelligence to discover what another intelligence had already learned? If the knowledge produced by an investigation could remain available after its context was gone, the cost of the next investigation might change.

We propose Just-in-Time Knowledge (JITK), an approach that separates the knowledge an intelligence can access from the information it needs in its current context. Its central contribution, Knowledge Positions, records the source-backed identity of a knowledge item alongside the values that existing retrieval methods can use: direct source access, abstract syntax tree (AST) navigation, graph traversal, lexical search and vector similarity, among others. The common record is compatible with Open Knowledge Format (OKF). A finding made through one method can be checked, extended or ranked through another while retaining its identity and original evidence. JITK can also operate without Knowledge Positions.

In our initial experiment, a fresh model session was given a navigation package for 28 conversation passages, without the original source file. It found two relevant passages, recognized that they did not adequately explain why the relationship mattered, and followed the graph to request two more. It answered using just those four passages (288 of 2,270 original source bytes, or 12.69%). It was the model's decision to seek additional evidence, not merely the number of bytes retrieved, that made the experiment interesting. Subsequent engineering investigations also uncovered differences between knowledge identity and evidence coverage, and between preserving evidence and establishing its meaning. The pilot establishes feasibility of selective navigation; it does not establish token savings, retrieval accuracy at scale or automated enrichment. We implemented a lightweight Python reference library to make these ideas inspectable.

**Keywords:** just-in-time knowledge, context management, retrieval-augmented generation, knowledge graphs, provenance, agent memory, source grounding.

## 1. The problem we started with [EKC:02]

When an AI coding assistant begins a new conversation, the human often supplies a repository, a specification, earlier decisions and a description of completed work. The assistant reads these materials, makes connections and carries out the task. When the context clears or the model changes, much of that investigation must be repeated.

We started by trying to save tokens. Then we found the bigger bill: paying to learn what we already know.

There are good reasons to reread material: an implementation may have changed, a new question may require a different interpretation, or a previous conclusion may have been wrong. But the work of locating a stable SDK method, relating it to a project and establishing why a tested design was selected is potentially reusable.

A process does not need to load an entire repository into memory before it can use a file. It needs a way to locate the file and determine whether it is current. Could an intelligence work with knowledge in a similar way, while retaining the ability to follow relationships and discover things it did not know to look for?

Our first response was context surgery: try to remove everything that was not needed from an existing context. Then we considered the opposite experiment. Start with an empty context and give the intelligence the means to find what it needs. That reversal changed the research question from what could be removed to what an intelligence must be able to discover.

A model still needs a question, instructions, relevant evidence and the results of its investigation. It need not carry the entire history of how that evidence became known.

The proposition of this paper is therefore:

> Do not make the intelligence carry everything it may need to know. Make everything it may need to know navigable.

This is an engineering proposition, not a theory of internal model cognition. Language models can formulate queries, inspect results, reason about relationships and identify missing evidence. We use those abilities to direct existing retrieval operations.

### 1.1 What we are and are not claiming [EKC:03]

Retrieval-augmented generation, external memory, graph retrieval and agent-directed tool use are established ideas. We bring together source-addressed knowledge, independently usable semantic and graph positions, agent-selected graph construction, original evidence and incremental enrichment in one proposed lifecycle. The reference implementation and exploratory experiment make part of that proposal inspectable.

Our research question is whether retaining the results of prior investigations outside the context window can reduce the cost of recovering a working understanding. We do not assume that every task benefits from retrieval or that JITK replaces long context windows.

Prompt caching, compression and longer windows are alternative or complementary approaches. Any comparison must account for total token use and tool overhead as well as the initial prompt.

The inquiry follows a design, implementation and exploratory evaluation sequence. Sections 2–4 describe the representation and lifecycle that emerged from the problem; Section 5 records the reference implementation. Sections 6–7 examine what actually happened, including the model's critique of the experiment and lessons from subsequent investigations. Sections 8–10 set out the remaining economic and technical questions in relation to existing research. Sections 12–15 describe later engineering work separately from the original trial.

### 1.2 The larger endeavor: JITK, Knowledge Positions, and practical use

The [complete JITK architecture guide](../docs/jitk-architecture-and-ingestion.md) and [native ingestion contract](../contracts/native-ingestion.md), clarified on November 25, 2026, distinguish Scanner → Neuron Connector → Storage (Parse → Emit) from independent Knowledge Positions projection and enrichment. The core deterministic mechanisms do not require a generative LLM. Graph, structural, exact, lexical, fuzzy and compatible-vector operations can return results directly. A model may consume or contribute knowledge. Background host execution remains an architectural intent, rather than a validated deployment.

JITK concerns how knowledge is found, used, reused and developed through work across sessions. Reducing context overhead was the starting question.

Knowledge Positions provides the common representation discussed in the abstract. JITK already has access to methods for reading sources, searching text, traversing structures, querying data and comparing vectors. Knowledge Positions retains the values those methods can use under one source-backed identity. Location, Relation and Proximity describe complementary aspects of a recorded item; they are not retrieval engines. Resonance was proposed as a further extension at this stage of the research.

A lexical hit, for example, may identify a record and its source position. The investigator may then traverse its recorded structural relations, filter numeric attributes, compare compatible vectors or read its original evidence. The investigator can change direction or stop at any point. New verified observations can be added with provenance. No AST-to-graph or graph-to-vector conversion chain is required, and missing fields must not be fabricated.

Consider a question about how many turkey recipes are known. A suitable index returns the number and matching identities without loading every recipe. If the next question asks for ten recipes, the investigator can rank or filter those identities, inspect the selected sources and use relational, structural, lexical or vector operations as needed. Both queries operate on the same knowledge. Participating tools must resolve their results to common identities; arbitrary tools do not automatically share an identity protocol. Absent values remain absent.

On December 1, 2026, we put the idea to work on a real engineering corpus. An investigation of buffering, transactions and the JITK lifecycle refined an architectural answer and prompted a new failure-injection question. Different queries recovered different verified portions of the same document; other apparently different results proved to be the same evidence. These were not merely improvements in ranking. They raised a question about what counts as a new piece of knowledge at all (see Section 7). Several methods contributed nothing useful, and improved Resonance was not demonstrated. See [execution evidence](../research/ladybug/MCP-ACCEPTANCE.md#real-engineering-corpus-adaptive-intelligence--2026-12-01).

The parts of this work have different jobs:

- **The research and paper** develop, explain, challenge, and test ideas for better knowledge retrieval and evolution. This manuscript documents a specific stage of an ongoing inquiry; it is not the final boundary of that inquiry.
- **Knowledge Positions** provides shared identities and values that lexical, AST, graph and vector methods can use interchangeably and cumulatively when supported. It may also have uses beyond JITK.
- **The SDK and implementation contracts** make research methods implementable, inspectable, and portable. The current Knowledge Positions SDK is a practical expression of one method; it does not define all possible JITK methods.
- **The JITK skill** teaches an agent when and how to use available knowledge during an actual task. It can draw upon Knowledge Positions without requiring the agent to read the SDK, and it can perform JITK without a Knowledge Positions implementation.
- **Storage and access systems**—files, parsers, lexical indexes, vector search, codebase navigation, graph engines such as OmniGraph, or others—are available means of execution, not the research mission or mandatory dependencies.

These layers are related but independently evolvable. A new retrieval method can strengthen JITK without changing Knowledge Positions. Improvements to Knowledge Positions can enhance retrieval and knowledge reuse without requiring a new storage engine or rewriting the JITK skill. The skill can adopt tools that already exist without making those tools part of the theory.

The broader aim is to make accumulated knowledge more useful as it is encountered, connected, verified and reused. The original evidence remains available for re-examination, and findings, assumptions and mechanisms remain open to revision.

## 2. Knowledge, context, and the three positions [EKC:04]

*Framework cross-reference: [SDF §3](../contracts/common-record.md#3-one-logical-record-the-representation-contract).*

**Historical scope (December 2026).** The original positions were Location (Source), Proximity (Vector) and Relation (Graph), as documented in the [November 11 research baseline](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/1159be9bc2e3317e3c2ac91628be1563694f3c5e). Later work recognized consequential experience (Resonance), temporal position and independently usable literal lexical retrieval. Section 2.4 describes Resonance at its proposal stage; [Paper II, §3.1](paper-2.md#31-common-identity-multiple-computations) traces the additions and the evolution of vector representations. The original experiment tested only the earlier representation.

### The recovered mechanical invariant: one record, many methods

The invariant is one source-backed identity that remains usable across methods. A tree, for example, already supplies nodes, containment, order and relationships; an LLM need not invent `related_to` edges. Preserve the values that a source or deterministic parser supplies in a common OKF-compatible record, including source structure and location, graph relationships, lexical terms and vector position. The number of fields is open; a value unused by the first consumer may be useful to the next.

**The method changes; the knowledge does not.** Structural lookup uses positions and hierarchy; NetworkX or another graph tool uses recorded nodes and edges; fuzzy and lexical retrieval find candidates; vector search uses a declared, compatible vector space. Each route resolves through the same identity to original evidence. Inquiries may retrieve different verified spans for one identity, and nested records may share a span, so record identity and evidence coordinates when combining results. The source may be code, a webpage, a document or a conversation; use its native structure or an appropriate parser. OKF provides the common portable representation and an extension surface. A parser, graph algorithm or vector encoder can compute derived values; translating supplied values is a mechanical operation, not semantic extraction.

Capture lightweight positions and native relationships when they become available. Names, titles, links and observed relationships are usable before an LLM interprets them. When an investigation establishes a new relationship, retain the delta with provenance without rereading or enriching the entire corpus. A deterministic lexical hash can supply a provisional proximity route, and vector generation can proceed independently of structural and graph lookup. An initially imperfect match may still lead to the correct evidence through traversal and direct source inspection.

One result helped us see why this representation mattered. The [OpenKC AST/OKF experiment](https://github.com/l00p3rl00p/quatrus-scratchpad/tree/main/experiments/openkc-ast-okf-yanp) demonstrated a faithful `AST → OKF → YANP → OKF → AST` round-trip, exact source recovery and persistence of observed syntax edges. The implication was straightforward but useful: a parser already knows a great deal about its source, and that knowledge can be made available to another method without asking an LLM to discover it a second time. The [original GPS experiment](EXPERIMENT.md), discussed in Section 6, then showed a different property: the intelligence itself could decide which positions to use in its investigation. Neither experiment establishes reconstruction of arbitrary vectors from AST fields. Knowledge Positions supplies the deterministic interface that preserves identity and available positions across these operations. Python and Rust implementations should honor that behavior; scanners, databases, enrichment and retrieval engines must not redefine the record or make extra inference a prerequisite for use.

The [Knowledge Asset Evolution specification](../Knowledge-Asset-Evolution-Spec-v1.6.3.md) governs portable assets and lifecycle; the [Relationships and Enrichment specification](../Knowledge_Graph_Relationships_and_Enrichment.md) governs qualified new relationships. Neither replaces this representation invariant.

We distinguish four things:

| Term | Meaning in this paper |
|---|---|
| Source | Original text, code, document, event or other evidence at an identifiable version. |
| Knowledge | A source-backed observation, relationship or qualified interpretation that can be reused. |
| Context | The information available to a model for a particular inference. |
| Index | A derived navigational representation used to find knowledge; not a substitute for the source. |

A knowledge item can be a function, an API contract, a test result, a decision, a book passage or a relationship between them. Choose the unit according to its usefulness rather than a universal chunk size.

Let a source version be S = (u, h), where u is its resolvable address and h is a digest of its bytes. A source-backed knowledge item k has one identity i and whatever positional values have actually been observed or computed:

    k = (i, S, known_values, provenance)
    known_values may include p (source coordinates), v (declared-space vector), and E (recorded edges).

Location uses (u, h, p) when p is known; vector comparison uses v only when available and compatible; graph traversal uses E. An edge can carry its direction, type, evidence and qualification. Missing values remain unknown, and the item can still be used through its known values. The notation describes the representation, not a required database schema.

| Position | Question answered | Example |
|---|---|---|
| Source | Where exactly is the evidence? | Repository, commit, file, line/column span |
| Vector | What is semantically near this item? | Embedding from a specified model |
| Graph | What is connected to it, and how? | An implementation uses an SDK method |

The three are complementary. A vector may locate a concept without explaining why two facts are connected. A graph may show a connection without carrying the original evidence. Source coordinates make that evidence retrievable without guessing which text was meant.

We call this the GPS analogy. The map is not the destination. A coordinate identifies a destination; a route describes how to reach it. If the original source no longer exists and no version was preserved, a graph or a digest cannot reconstruct its exact content.

### 2.1 Source positioning [EKC:05]

The Python abstract syntax tree provides a useful precedent: nodes representing source constructs can carry beginning and ending line and column coordinates. The source file identity and version must be supplied separately. For Python AST, column offsets are UTF-8 byte offsets; other source adapters may use byte ranges, page/region coordinates or time spans.

A second structural layer describes a node's ordered path within an item, its ancestors and parent, sibling index and depth. The AST positioning technique generalizes beyond Python: a Python adapter can compute these values on read, and document or HTML parsers can supply equivalent paths. Prefer verified native structure, then stable anchors, then version-scoped spans, retaining useful secondary coordinates. Model-supplied clues remain provisional. Record novel coordinate conventions for later reuse rather than requiring universal paragraph numbering. Maintenance belongs to the library and its host/read/watchdog integration. A separately declared positional embedding input may include this structure; merely changing metadata does not change an existing vector.

Use the same library method or register a reusable provisional convention when supporting a new format. Keep one verified source location with complementary coordinates and treat the graph as a navigational projection of current evidence. Historical snapshots are retained as history, rather than competing current authorities. Source-read adapters or watchdogs invoke deterministic maintenance; an LLM may propose a locator or interpretation but does not maintain it.

The general convention is a source-relative, versioned span. Neither Python AST parsing nor syntax-tree graphs are required for every source.

A source locator is not an access grant. Precise location can include an owning namespace, stable source ID, observed version and verified span, plus a *separate* realm and possible retrieval routes. The current caller must establish reachability and discover/read/write permission in its own environment. A knowledge graph may point to private chats, authenticated services, SSH-only machines or public pages without claiming that every intelligence can open them. Missing coordinates remain unresolved leads. See the [portable location and OKF design](../LOCATION_ACCESS.md).

For a codebase, a parser may produce syntax containment and exact spans. For a PDF, an extractor can retain page and region mapping. For language, token offsets, named entities, parts of speech and dependency relations can provide initial structure. For an event stream, sequence and time can identify an observation. The adapter supplies what is known; the graph need not invent the rest.

### 2.2 Vector positioning [EKC:06]

A semantic embedding locates an item in a learned representation space. The original design proposed providing such a position for each ingested item before vector search was needed. The configured Sentence Transformers model in the reference library is all-MiniLM-L6-v2; the model identity must accompany its vectors. Vectors from incompatible models or preprocessing cannot be assumed comparable. As Section 2 explains, missing values do not prevent retrieval through other positions.

The vector is a discovery aid, not a factual assertion. Similarity is neither causality nor equivalence. When a source remains unchanged, its existing representation can be reused, subject to model-version compatibility.

The November experiment instead used deterministic 512-dimensional hashed lexical vectors because the semantic model was unavailable. It tested navigation using lexical features rather than learned semantic retrieval. A later [December 2 comparison](ladybug/TOUCH1-DISCOVERY-CANDIDATE.md) made the distinction concrete: a paraphrased question about finding facts before background processing finished ranked the authoritative Touch 0 passage first with 256-dimensional Model2Vec, and a different passage first with the 512-dimensional lexical feature hash. These were four informal queries without a predeclared sufficiency measure, but this observation illustrates why we should preserve different representations rather than assume a wider vector or a single method will always produce the useful lead. Paper II examines the evolution of these complementary methods.

### 2.3 Graph positioning [EKC:07]

A graph position is defined by node identity and relationships, not by coordinates in a visualization. NetworkX supplies the ordinary graph structures and algorithms needed for this work. A tree is one possible graph. A directed dependency graph, undirected graph, multigraph, weighted graph, bipartite graph, DAG, or similarity graph is another useful perspective.

The intelligence should choose the graph appropriate to the question. A parser may identify a syntax tree, but the agent may need to connect an SDK to a function, a test to a result, and a design decision to a passage from a book. No syntax tree alone defines those relationships.

The reference implementation persists a directed multigraph. Agents can project selected edges, construct other graphs and choose traversals using NetworkX; our contribution is access to the recorded graph and evidence, using established graph algorithms.


### 2.4 Resonance: consequential knowledge activated by context (research proposal)

**Resonance is an accumulated, context-conditioned association between an activity and knowledge that experience has shown to be consequential.**

The operating principle is **“Lessons learned → lessons applied.”** A fresh intelligence may overlook a constraint that caused a failure in previous work because the SDK treats it as incidental or because the lessons-learned document was never retrieved. Resonance proposes recalling that experienced importance when the task calls for it. Its association is between the activity, the knowledge and the observed consequence. Global popularity, cosine similarity and frequently co-visited nodes alone do not establish it or the truth of the underlying fact.

Consider plugin development. A packaging-path or binding requirement can be easy to miss even after several deployment failures. Observations of failure when it is omitted and success when it is applied could make that knowledge highly resonant for **package/deploy plugin** tasks. Observations about UI volatility could instead matter to **modify plugin UI** tasks. A broad **work on plugin** task might surface both. Neither observation needs to resemble the current prompt semantically or lie along an explicit graph edge. The proposed signal is its learned consequence for the activity. These examples illustrate the proposal; they do not independently establish a particular DSH SDK rule or defect. Original evidence and current applicability still need verification.

```text
Past work                         New activity
----------                        ------------
Packaging failure -> path rule --- package/deploy plugin
UI failure -------> UI rule ------- modify plugin UI

                         work on plugin
                        /              \
                  path rule           UI rule
```

**Conceptual illustration — Same corpus, different consequential experience.** The activity and observed consequences determine which lessons may be useful. Verify applicability before acting.

**Proposed learning and application path:**

1. **Observe an activity and outcome.** Capture the task/context, knowledge that was consulted or applied, the result, evidence of success or failure, and any consequential omission or correction. Mere traversal or mention does not prove contribution.
2. **Attribute experience.** Associate useful or neglected knowledge with the conditions under which it mattered. Record provenance and uncertainty; a serious failure may justify high priority even after one verified occurrence, while repeated irrelevant visits must not strengthen it.
3. **Accumulate and adapt.** Update context-specific importance using observed contribution, frequency, consequence and changes over time. Aging, contradicted findings, source revisions and newer successful approaches can downgrade obsolete associations. The update rule must remain inspectable and must not silently turn an old experience into current truth.
4. **Condition on the new task.** At task entry or the appropriate execution boundary, match the activity against learned contexts and activate consequential knowledge and neighborhoods; a packaging question and a UI-editing question should produce different priorities from the same underlying corpus.
5. **Apply and observe again.** Present bounded, source-linked guidance early enough to affect the work; verify critical deterministic constraints using executable checks where possible; capture whether that knowledge was actually applied and whether it helped. A lesson stored but never surfaced or applied has not achieved the objective.

The mathematical target is relevance conditional on activity and observed outcomes, beyond geometric proximity in semantic embedding space. Candidate established methods include sparse activity–knowledge usage/outcome matrices, recency- or validity-adjusted consequence weighting, co-usage and neighborhood association, contextual ranking or contextual bandits with feedback, and learned attention over task, knowledge and experience representations. An interpretable score could weight activity match, verified contribution or consequential omission, impact and time-sensitive applicability. No formula, reward attribution rule, learned model or decay constant has been validated here. One high-consequence lesson, or repeated avoidance of a failure, may matter more than visit frequency. Evaluation must distinguish co-occurrence, causality, relevance and application.

[Memorilla](https://github.com/snap-stanford/memorilla) ([paper](https://arxiv.org/abs/2610.21375)) is a useful neighboring mechanism, **not the definition of Resonance**. It employs question-conditioned learned slots and cross-attention to aggregate document embeddings into compact, decoder-specific memory representations. Its released method does **not**, by itself, establish an inspectable historical activity→knowledge→observed-consequence reinforcement system. Its mathematics may inform the conditioning/aggregation component; outcome-based experience learning may require other established methods. Nor should a generated latent vector be mistaken for a cited fact or a lossless source copy.

At this stage, the three established positions were source/location (including within-source structure), graph/relation (including chosen traversal) and vector/proximity. Resonance might extend vector association and experience-conditioned relevance beyond nearest-neighbor search, or it might remain a fourth, optional access method operating independently over sources, graph neighborhoods and vector representations. Classification depends on demonstrated capabilities. Independent access through source, graph and vector representations remains available; none of these requires a particular tool vendor, decoder or storage engine.

**Reconstruction invariant: discoverability, not topology.** A knowledge environment can be reconstructed when its independent access positions and evidence are recoverable. Location identifies where knowledge exists, relation identifies its connections, proximity identifies conceptual resemblance and Resonance may surface consequential prior experience. Different schemas, scanners, graph engines or embedding models can yield different topologies without necessarily losing the ability to discover and apply knowledge. This depends on retaining authoritative sources, the external-source registry, qualified findings and relationships, and accumulated experience independently of disposable projections. A valid reconstruction must avoid repeating irreplaceable intellectual work. To test the hypothesis, hold these materials constant, reconstruct under different implementations and compare source-grounded discovery, applicability and execution outcomes rather than graph identity. Complementarity motivates the hypothesis; it neither guarantees retrieval nor establishes that Resonance was implemented or validated.

**Evidence and governance.** Resonance expresses the *learned operational importance* of knowledge, not QXAND/qualified-convergence signal strength and not a replacement for evidence qualification. It may surface a warning or a candidate relationship, but does not itself admit a fact, grant source access, prove causation or override the original source. Typed graph relationships and proposed enrichments still require evidence and qualification; ephemeral, question-conditioned working priorities may be computed from reusable experience signals without being promoted into permanent source claims. Derived scores, indexes and models are disposable/reconstructable projections where original sources and observed experience records remain available.

This proposal builds on [Core Knowledge Vocabulary](../CORE_VOCABULARY.md) (independent positions, vector and graph operations), [Knowledge Graph Relationships and Enrichment](../Knowledge_Graph_Relationships_and_Enrichment.md) (qualified, source-backed relationships) and [Knowledge Asset Evolution v1.6.3](../Knowledge-Asset-Evolution-Spec-v1.6.3.md) (Truth, Meaning and Learning separated, including weights and priors). It does not silently amend their conformance rules.

Resonance, including its classification as an extension of Vector or a fourth access method, was not implemented or tested in the experiment reported here. A follow-up should compare whether a fresh agent receives and applies consequential experience before repeating a known mistake, against source/vector/graph lookup alone. Measure retrieval precision, false activation, applicability after source changes, attribution quality, outcomes, cost and source traceability.

## 3. Architecture: knowledge that grows through work [EKC:08]

*Framework cross-reference: [SDF §11](../core/lifecycle.md#11-lifecycles-updates-concurrency-storage-and-performance).*

The proposed architecture begins with original sources. A JITK retrieval should return an answer or an evidence-supported likely answer, with enough positions and provenance for verification or further investigation. When the evidence is insufficient, distinguish available leads from an unsupported answer. Relationships established during work can be retained for later investigations, without duplicating full sources or enriching untouched items.

```mermaid
flowchart TD
  S["Original sources: code, text, documents, events"] --> P["Faithful native readers and source adapters"]
  P --> K["Lightweight knowledge record: one identity, source locator, known positions and native links"]
  K <--> M["Methods over the same identity: direct / AST / tree / lexical / graph / vector / query"]
  M <--> A["Investigator: pivot, rank, branch, inspect, or stop"]
  A --> R["Resolve and verify original evidence"]
  R --> W["Investigate and act"]
  W --> E["New evidenced findings and relationships"]
  E --> K
  S --> D["Detect changed source version"]
  D --> T["Mark affected known dependents stale"]
  T --> A
```

**Figure 1.** Proposed common-identity architecture. Different methods use the recorded values of the same knowledge; optional indexes or graph/vector materializations are access paths, not separate stores of knowledge or required phases. Methods may be combined in any order, and missing values remain unknown. Source adapters, vector generation, qualified enrichment and cascading invalidation describe intended lifecycle capabilities; the reference implementation and pilot realize only part of them.

The intelligence can initiate a deterministic lookup, choose exact or fuzzy search, request semantic neighbors or construct a graph traversal. Ordinary code executes database queries and graph algorithms; those operations need not invoke another language model. The intelligence decides what to investigate.

### 3.1 Search before enrichment [EKC:09]

A historical collection may contain years of documents. Must we ask a model to read and organize all of it before it can answer its first useful question? Much of the structure can already be recovered by ordinary parsing. This is why the distinction between discovery and permanent enrichment matters: the intelligence can begin work before every possible representation or relationship has been computed.

A lightweight lexical index can be created by scanning accessible source text. SQLite FTS5 supports contentless tables [7], which retain searchable index structures without storing the original text in the FTS table. A row identifier maps a match to a source address and span. The source stays in its existing authoritative location.

    CREATE VIRTUAL TABLE search USING fts5(text, content='');

A contentless index still requires an initial scan or extraction; SQLite cannot search a source it has never seen. Terms, frequencies, positions and other index metadata can also expose content, so the index is not a privacy boundary.

There are thus at least two economically different operations: discovering a source and performing deeper enrichment. The latter is not required for every historical document before the first useful search.

**Ingestion is not enrichment.** A source-specific parser can index a codebase's AST, file boundaries, structural edges, hashes and positions without an LLM interpreting every file. In the normal JITK workflow, semantic enrichment occurs when work touches a source that the intelligence has already read. Retain useful summaries, supported concepts and qualified cross-source relationships at that point. Opening or scanning a repository, or completing an AST pass, does not trigger corpus-wide LLM enrichment. Explicit offline bulk enrichment is a separate application policy.

For structured data, an adapter can map existing schema fields and identifiers into the common representation without asking an LLM to reread every record. For unstructured data, language tools such as spaCy can supply tokens, grammatical structure, entity candidates and offsets. Such outputs are fallible observations about text, not automatic proof of meaning. Human-readable Markdown and OKF-compatible assets can provide portable representations; the format is not a graph engine.

The [December 1 Touch 1 experiment](ladybug/MCP-ACCEPTANCE.md#touch-1-eligibility-and-adversarial-evidence--2026-12-01) provides an example of what mechanical enrichment can contribute. On four specification documents, it retained all 1,484 original KP identities, added 1,353 native `part_of` links and 476 bounded vector entry points, and used zero LLM calls. A previously unavailable containment path became directly traversable. The rankings, however, did not uniformly improve: the expected document ranked first for three of four preselected ranked queries both before and after, while default hybrid performance fell from three to two. More available knowledge positions increased the ways the intelligence could navigate; they did not guarantee a better ranking. This later test concerns a different implementation and is not a result of the November pilot.

### 3.2 Three modes of access [EKC:10]

| Mode | Input | What the intelligence does |
|---|---|---|
| Known destination | Stable source or knowledge addresses | Retrieves the specified evidence. |
| Unknown destination | Question, partial name or concept | Chooses search and graph traversal until it finds relevant evidence. |
| Continuing investigation | Existing working graph and discoveries | Follows new relationships, checks sources, updates its understanding. |

A fresh context can be supplied with addresses for the mission, architecture, current task and established decisions. It retrieves their contents when needed. Alternatively, a user asks a question and the intelligence discovers those addresses itself. An optional deterministic seed retrieval may reduce startup overhead, but a mandatory pre-inference reasoning pipeline is not required.

The pilot tests the second mode. An independently measured address-only handoff remains a follow-up experiment.

## 4. From retrieval to evolving knowledge [EKC:11]

A useful graph should retain the results of an investigation alongside the information available before it.

Suppose an intelligence is examining a software development kit. It reads the SDK and an application codebase and discovers that a particular application function calls an SDK method under a particular configuration. It identifies the relevant documentation, test and execution result. The relationship between those sources may not be expressed in any single document.

That relationship is knowledge. It can be retained with its supporting evidence and become a starting point for the next investigation.

```mermaid
flowchart LR
  D["SDK documentation"] -->|describes| M["SDK method"]
  F["Application function"] -->|uses| M
  C["Configuration"] -->|configures| F
  T["Test"] -->|tests| F
  E["Execution evidence"] -->|supports| R["Integration conclusion"]
  R -->|derived from| T
  R -->|derived from| D
```

**Figure 2.** Illustrative cross-source knowledge. These relationships are examples, not findings produced by the pilot. Each source retains its own structure and provenance.

The value of an edge depends on its usefulness and qualification. A supported, specific relationship may be more valuable than many unexplained similarity links. The companion specification, *Knowledge Graph Relationships: The Useful 80%*, describes a vocabulary for structure, dependencies, execution, evidence, intent and historical evolution [9].

### Principled exaptation: structural transfer across use cases

A further intended use of JITK is to transfer useful capabilities and intellectual experience across domains that share relevant underlying structure, even when their vocabulary and objects differ. We call this **exaptation through structural isomorphism**, or principled exaptation. Exaptation, in Gould and Vrba's biological formulation, distinguishes a feature's historical origin from the role it can serve now. We use that distinction as a conceptual analogy for methods, not as a claim that software evolves by biological selection. Structural correspondence provides the justification for repurposing: Gentner's structure-mapping theory emphasizes the mapping of relations and systems of relations rather than surface attributes. For example, Lighthill and Whitham applied kinematic-wave reasoning to traffic density and flow under specific assumptions; this is more than a verbal analogy.

Here the result of a search becomes material for thinking. Once the intelligence has Knowledge Positions in its working context, it can compare, connect and combine them with what it already knows, without necessarily executing another retrieval. A retrieved relationship that does not answer the current question may suggest a new one. A useful canonical ID can be followed later. A cluster or an outlier may reveal a correspondence that none of the original queries named. A filter selects for the present investigation; it does not judge excluded knowledge permanently irrelevant. Test the correspondence and verify original evidence before asserting or enriching.

This is why we distinguish five forms of knowledge. **Immediate knowledge** answers the question we asked. **Expanded knowledge** helps us understand the surrounding subject. **Generative knowledge** gives us a question we would not otherwise have asked; the failure-injection question from the December 1 investigation is an illustrative instance, not a controlled measure of generative ability. **Transferable knowledge** enables a different use by recognizing the governing relationships. **Ephemeral knowledge** is the temporary understanding that emerges as available knowledge is combined in the working context. Together they help us work with known knowns, unknown knowns, known unknowns, unknown unknowns and concept blindness. Discovery remains bounded. Temporary insight need not become another persisted record.

**Intuition — the “Huh…” moment.** Consider the change in direction that occurs when a piece of knowledge suggests something the intelligence was not explicitly seeking. We are interested in making that moment possible. The five forms are not a prescribed sequence: structural correspondence may suggest a direction, exaptation may make it useful, and a fresh question may send the investigation back to the evidence. Combining two, three, four or more methods may expose connections unavailable to an individual method. Premature filtering can remove precisely the evidence that would have prompted the insight. The human's prompt supplies the initial question, hypothesis or direction; verification determines whether the new lead can become an accepted finding. This describes a working capability, not subjective consciousness, a sixth knowledge category or a new storage mechanism. No combination or order is mandatory.

The intelligence can abstract the governing relation, identify a candidate mapping into a different problem, recover the original KPs and independently verified target evidence, instantiate the existing method, and test whether the invariant and its assumptions survive the transfer. A shared weighted relationship structure may allow a quality-engineering matrix to address a strategic prioritization problem; the source and target variables, scoring choices and validity conditions must be made explicit. A partial structural match can suggest a useful experiment, while a strict isomorphism claim requires an established structure-preserving correspondence. Neither a vector similarity, a matching output, nor a returned graph edge is in itself a demonstration of transfer. No fixed sequence, original-purpose restriction, or prescribed usage frequencies are imposed.

This is an intended intellectual working method, not a claim that the current Knowledge Positions representation automatically detects isomorphisms or proves analogies. The existing one-record/many-methods invariant makes recovered KPs reusable inputs to other searches, deterministic sets, algorithms and checks. Preserve original identity, source, uncertainty and evidence; record a new transfer insight only through qualified authorized enrichment supported by the actual investigation. Resonance can recall useful experience as a lead, not establish truth. No new record field, storage engine, retrieval algorithm, or lifecycle is required by this principle.

Conceptual foundations (primary sources):
- Stephen Jay Gould and Elisabeth S. Vrba (1982), [Exaptation—a Missing Term in the Science of Form](https://doi.org/10.1017/S0094837300004310).
- Dedre Gentner (1983), [Structure-Mapping: A Theoretical Framework for Analogy](https://groups.psych.northwestern.edu/gentner/papers/Gentner83.2b.pdf).
- Ludwig von Bertalanffy (1950), [An Outline of General System Theory](https://doi.org/10.1093/bjps/I.2.134).
- M. J. Lighthill and G. B. Whitham (1955), [On Kinematic Waves II: A Theory of Traffic Flow on Long Crowded Roads](https://doi.org/10.1098/rspa.1955.0089).

### 4.1 Reuse, hashing and promotion [EKC:12]

Knowledge can be acquired while reading documents, writing code, observing an execution, or answering a question. Explicitly important material may be ingested at once. Repeated use provides a different signal: something the system repeatedly retrieves may deserve a permanent representation or a permanent connection to one that already exists.

One experimental policy promotes information on its sixth retrieval, after more than five retrievals. The heuristic aims to avoid repeated discovery or processing costs. It is neither optimized nor a measure of the truth of frequently retrieved claims.

A source version is identified by its content digest. Unchanged material can reuse previous extraction and vector positioning. Newly discovered relationships can be added without rerunning the original source through a model. If an embedding model or extraction algorithm changes, the representation may need rebuilding even though the source has not changed. The existing [Ladybug reconstruction plan](https://github.com/l00p3rl00p/quatrus-scratchpad/blob/main/experiments/evolving-knowledge-context/GPT/jitk-ladybug/BUILD_PLAN.md#L177-L179) applies this rule during a rebuild: reuse vectors and enrichment only where the unit hash and embedding-model identity match; changed units are rescanned and their old enrichment is not active. Reusable derived enrichment is a cache, not a prerequisite for reconstruction. A rebuild with no reusable enrichment is valid; enrichment can accumulate again through ordinary work (§3.1). This does not make original sources, qualified evidence or independently retained intellectual work disposable (see the reconstruction invariant above).

In the original lifecycle terminology, working enrichment uses a **three-touch mutation budget** for a node or explicit cluster. Initial admission/extraction is touch 1; only touches 2 and 3 can revise or thicken the semantic payload, after which the core freezes. New context grows outward through new nodes and qualified relationships. A verified source-version change starts another enrichment epoch. This describes the historical design, rather than replacing later lifecycle terminology. The write budget is separate from retrieval, which uses graph-theoretic attenuation rather than a universal hop count. The application must observe a read/touch and reuse material already in context; an optional instruction can be skipped by the model.

The earlier Knowledge Asset Evolution profile v1.6.3 [8] describes independent ownership-sensitive hash gates for authored content and machine enrichment. A machine update should not trigger the same enrichment process indefinitely. Those gates are a design reference; the present library does not implement that complete lifecycle.

### 4.2 Knowledge that becomes stale [EKC:13]

Suppose an SDK contract changes. Which decisions and implementations depended on its previous behavior? A similarity search might find related examples, but it cannot by itself tell us which conclusions require review. This is a different use of the knowledge graph: identifying dependencies affected by a change in evidence. The old knowledge may still be historically correct.

Noosphere Lite MCP [10] provides an explicit contribution to this design: cascading staleness along declared derivation relationships. If a source changes, its dependent conclusions can be flagged for revalidation without erasing history.

Let an edge (a,b) of type derived_from mean that a depends on b. For a changed node b, the conservative affected set is:

    A(b) = { x : a directed path from x to b exists in the dependency graph }

NetworkX can compute this set with a reverse dependency traversal, for example ancestors in a directed graph with the stated orientation. Cycles require a visited set; multiple dependencies require retaining the relevant provenance. A stale marker means review is required, not that a conclusion has been disproved. Similarity edges do not carry this consequence by default.

```text
API contract v1 [changed]
       ^ derived_from
       |
  Client assumption [review]
       ^ derived_from
       |
  Deployment decision [review]

  Similar API example [not automatically stale]
```

**Conceptual illustration — Evidence changes; affected conclusions are located.** The arrows represent declared dependency, not topical similarity. Flag the affected chain for revalidation; keep the prior evidence and its history.

Implementation and validation of dependency invalidation were pending in Knowledge Positions at the time of the original pilot. Section 12 describes subsequent library work. Noosphere contributed the design; its source code was not incorporated.

## 5. Reference implementation: Knowledge Positions [EKC:14]

The reference implementation is a small Python library available in the project repository [6].

| Component | Role | Pilot status |
|---|---|---|
| Python AST | Optional Python source spans and syntax-containment extraction | Implemented in library |
| NetworkX | Directed multigraph, relationships, arbitrary graph operations | Used |
| Sentence Transformers / NumPy | Configurable embedding and vector similarity | Semantic path implemented; actual model untested in pilot |
| SHA-256 | Source-version and span identity/integrity | Used |
| SQLite FTS5 | Contentless lexical index | Used in example |
| JSON | Persist graph, vectors and metadata | Used |
| Jupyter / Marimo | Human-facing exploratory notebooks | Supplied; real-model execution pending |

A minimal use of the core library is:

```python
from knowledge_positions import KnowledgePositions
import networkx as nx

k = KnowledgePositions()
ids = k.ingest_python("example.py")
k.save("knowledge.json")
# The investigator may choose its own graph and traversal.
g = nx.DiGraph(k.graph)
```

The core library stores nodes with source identity, version, coordinates, content digest, vector and embedding-model metadata. It stores edges with relation and optional evidence. A separate example provides a contentless text index and source resolver. The library itself does not impose a database, mandatory MCP service, or custom graph-search framework.

The prototype keeps its graph in memory, searches vectors linearly, persists JSON and creates pairwise shared-term edges in its example. These choices make the mechanisms inspectable but have not been shown efficient at scale. General document extraction, automatic enrichment, cascading invalidation and durable multi-agent concurrency remained future work at the time of the pilot.


## 6. Experiment: a cold intelligence navigates unfamiliar knowledge [EKC:15]

### 6.1 Research question and protocol

Could an intelligence, starting without the source conversation, discover what it needed to know and recognize when it needed to look further? We tested this with a deliberately small fixture, so the routes taken and the original evidence could be inspected.

We conducted an exploratory, human-mediated trial on November 10, 2026. The fixture comprised 28 manually selected conversation excerpts. It represented the conversation without being a complete export or a random sample of a larger corpus. It provides ground truth for exact source retrieval, not independent confirmation of every statement or reconstruction of the entire conversation.

The source holder retained the text separately. A fresh second model session received the graph, lexical index, hashed lexical vectors and Python search/traversal tools. The question asked what we had established about connecting an SDK to an application's codebase and why that was useful. The model was instructed to identify node IDs and request individual passages instead of the full transcript. The source holder relayed the passages, after which the model answered.

We did not record the model identifier, sampling parameters, complete inference transcript or token usage as controlled metadata. Session separation is reported by the experimenters; it was not independently audited through provider logs. This was an exploratory case study rather than a blinded randomized evaluation.

### 6.2 Artifact and reconstruction

The original artifact, retained separately from the later GitHub example, was inspected and replayed during manuscript preparation. The archive's SHA-256 is:

    0b89a64820b4b2b716c6e0d13d0cb3b43f2a2e8ba5c979b1a3fcbd15947cc8a1

The source fixture's SHA-256 is:

    c8011e71a141e68d87b740ab138df63e5fe0c8a20f27d1b6100913dde9fb4e02

The original graph index contained 28 nodes, 27 next_passage edges and 15 shared_terms edges. Each node contained a source version, byte span, content hash and 512-dimensional lexical vector. The search used FTS5 and cosine similarity over the hashed vectors. Shared-term links were constructed using overlapping tokens; they were not validated semantic relations.

The GitHub example is a later reproducible implementation of the experiment. Original identifiers may differ in a rebuilt index unless its source version and identity algorithm match. The companion record identifies the original artifacts and documents the retrieval replay separately.

### 6.3 Results [EKC:16]

The second model first encountered an execution issue caused by Python isolated mode and corrected its invocation. It searched for SDK/codebase terms, found two exact matches, explored their neighbors and requested both passages. Those passages explained what the connection was: the SDK and codebase would remain distinct, with navigable relationships between them.

But the question had a second part: why was the connection useful? The two matches did not adequately explain that. The model followed the immediate upstream and downstream passage links and requested two more passages. The distinction matters. The model did not simply consume a ranked list. It recognized an incomplete answer and used a different available route to investigate.

| Step | Observed behavior | Source passage |
|---|---|---|
| 1 | Initial exact search | The SDK and the codebase become two connected knowledge graphs. |
| 2 | Adjacent matching passage | The SDK and codebase retain their own structures, but their connections become navigable knowledge. |
| 3 | Upstream traversal | The LLM doesn't have to carry the knowledge. It has to know how to reach it. |
| 4 | Downstream traversal | You and the LLM are navigating the same knowledge. |

The four passages were returned by the source holder. During manuscript preparation, all four original IDs were resolved again against the retained fixture and reproduced the passages above. The original search for "SDK codebase" also reproduced the two exact matches and ranked those two nodes first and second in the lexical-vector results.

| Quantity | Replayed artifact measurement |
|---|---:|
| Source bytes | 2,270 |
| Source passages | 28 |
| Graph edges | 42 |
| Sequential edges | 27 |
| Shared-term edges | 15 |
| Requested passages | 4 |
| Requested original span bytes | 288 |
| Retrieved span bytes / source bytes | 12.69% |
| Graph JSON bytes | 218,640 |
| FTS SQLite bytes | 24,576 |

```mermaid
flowchart LR
  Q["Fresh session: question"] --> S["Search: two matches"]
  S --> R["Resolve two passages"]
  R --> N["Need more context"]
  N --> T["Traverse upstream and downstream"]
  T --> F["Resolve two additional passages"]
  F --> A["Answer grounded in four passages"]
```

**Figure 3.** Observed investigation sequence. The model selected the additional evidence; the human relayed source text. This figure describes the recorded case, not an automated benchmark.

The final model answer distinguished linking the SDK and codebase from merging them. It explained that each retained its structure and that cross-source relationships became navigable. It identified the value as selective retrieval rather than bulk loading and described shared navigation by human and model. That answer was consistent with the four supplied passages.

The two initial hits were useful. They were also insufficient. The intelligence's subsequent requests supplied the missing explanation of why the design mattered. We observed a model use a search result as a starting point rather than a final answer, then judge when it had enough original evidence to stop. This is the behavior the common representation was intended to support. The significance of the 288 source bytes lies in that selective investigation, not in treating them as total context or claiming a token reduction.

### 6.4 What the result does not prove [EKC:17]

The economics of the trial reveal a second, less positive result. The 288 bytes are original source spans, excluding prompts, tool responses, identifiers, code, graph metadata, reasoning and model output. Meanwhile, the two indexes occupied 243,216 bytes against a 2,270-byte fixture. Inspectable JSON vectors and fixed database overhead dominated this tiny example. The result is useful because it separates the demonstrated ability to retrieve selectively from the unmeasured cost of doing so. It would be incorrect to claim either storage compression or reduced total token consumption from these figures.

No comparison with a full-context baseline, conventional retrieval baseline or graph-only baseline was performed. The model knew the target terms in the question, and the manually selected fixture was favorable to lexical retrieval. The experiment asked about the design discussed in the conversation, not an actual SDK/codebase integration. It does not establish correct cross-repository dependency discovery. Neither semantic embeddings nor automatic write-back nor cascading invalidation was tested in this trial.

The model was not deprived of all information about the source: its index contained derived terms, vectors and relationships. The appropriate claim is that the original source text was withheld and selectively supplied, not that the index reveals nothing about the source.

The trial supports the feasibility of selective navigation. Efficiency and performance at scale remain hypotheses.

## 7. Independent critique and design reconciliation [EKC:18]

The second intelligence evaluated the fixture after using it. It identified lexical brittleness, noisy shared-term edges, and the possibility that the correct node would not appear among the first results at scale. It suggested combining lexical and semantic rankings, filtering corpus-specific common terms, and providing optional bounded context windows.

A further observation came from the intelligence itself: it could critique the very representation it had just used. Its observations about brittle lexical matches and noisy shared-term links explain why finding a passage, following a relationship and establishing what that relationship means are different problems.

| Critique | Existing design direction | Remaining technical question |
|---|---|---|
| Lexical search can miss paraphrases | Semantic vectors plus exact and fuzzy discovery | Does real semantic retrieval improve recall without unacceptable false positives? |
| Shared terms are not meaningful relations | Qualified evidence-backed relationship enrichment | How should candidate edges be promoted, disputed and corrected? |
| Domain-common vocabulary generates noise | General lexical and graph discovery | What corpus-aware weighting improves discovery? |
| Top hits may not suffice | Agent-selected traversal and source resolution | What is the best optional hybrid ranking and expansion budget? |
| Adjacent passages add context | Source spans and graph navigation | Can bounded contextual reads reduce tool calls without returning irrelevant text? |

The November model chose which extra passages to request and stopped. A bounded contextual window is an optional design instrument, not a fixed expansion for every hit. Later investigations made the consequences of complementarity more visible.

### 7.1 What the later evidence taught us about discovery

In the [December 1 engineering-corpus investigation](ladybug/MCP-ACCEPTANCE.md#real-engineering-corpus-adaptive-intelligence--2026-12-01), different queries returned two portions of the same Rust document: one about checked flushing and the other about errors ignored during drop. These were distinct pieces of evidence reached through the same canonical KP. Conversely, different nested OKF KPs shared the exact same source, version, span and digest. They were distinct identities, but their overlapping evidence did not independently corroborate a conclusion.

The numbers made the distinction difficult to ignore. The OKF investigation returned 40 positions, 34 unique IDs, 28 distinct exact spans and just 16 maximal non-contained spans. A containment edge establishes grouping; it does not establish independent corroboration. Deduplicating by ID alone can hide additional evidence, and counting every identity can exaggerate the evidence available. Preserve the identity and the exact source span. This finding also explains why a correct first answer does not exhaust everything a search can contribute.

The same investigation refined an architectural answer and prompted a new failure-injection question (Section 4). It also encountered methods that contributed no evidence and a hybrid call that timed out after 120 seconds; two original references were unavailable. The useful outcome was the ability to pursue a question through available complementary routes, not a claim that more algorithms always give better results.

Comparison with the earlier lifecycle and Noosphere Lite MCP exposed a significant missing mechanism: cascading staleness through explicit dependencies. Section 4.2 describes the design; this was an implementation task at the time of the pilot.

A shared_terms edge is a discovery lead. After inspecting source and execution evidence, an intelligence may establish a more precise relationship. Both may coexist with different qualification. Repeated retrieval indicates potential utility, not factual confidence.

A later adversarial test exposed a more subtle problem. A [December 1 isolated Touch 2 test](ladybug/MCP-ACCEPTANCE.md#touch-1-eligibility-and-adversarial-evidence--2026-12-01) rejected an invented quotation, but accepted a false interpretation supported by an exact, irrelevant quotation. The bytes were authentic; the inference was not warranted. This is an important boundary for knowledge enrichment: provenance makes a claim inspectable and correctable, but it does not establish that the underlying evidence entails it. Keep an intelligence's interpretation distinguishable from original observations and deterministic derivations.

## 8. Evaluating the economics of just-in-time knowledge [EKC:19]

When we started, the economic question was how many tokens could be saved in one session. The research led to a wider question: what is the cost of recovering the same knowledge in each new session? A system might pay more on the first investigation and less on those that follow. The following accounting distinguishes these costs.

Let C be the token-equivalent cost of providing a full relevant corpus to one fresh session, B the fixed setup and instruction cost, R the evidence tokens retrieved, M the metadata and tool-response tokens, and T the additional investigation tokens. Let I be the one-time cost of indexing/enrichment, expressed in a common cost unit, and U the maintenance cost over n sessions. In a simplified accounting:

    Full-context cost = n × (B + C)
    JITK cost = I + U + n × (B + R + M + T)

A benefit is possible when:

    n × (C - R - M - T) > I + U

These expressions specify the proposed cost test; they are not measurements. A rigorous evaluation must account for actual tokens, model/provider pricing or compute, cache hits, latency, storage, extraction and indexing, including failed retrieval attempts. Ten tool calls to find a paragraph may cost more than reading the relevant document directly.

Measure the quality of the work as well as the cost. An inexpensive search may accurately answer the initial question while missing something that changes the investigation. The December 1 failure-injection question is one example of what a narrowly defined answer-only measure may miss. Equally, additional methods can return noise or waste resources. Compare relevant evidence, task outcomes and useful discoveries on equivalent requirements.

We suggest a small experimental matrix that future researchers can implement independently:

| Condition | Purpose |
|---|---|
| Full relevant source supplied | Baseline answer quality and context cost |
| Lexical or vector retrieval only | Baseline discovery |
| Agent-directed graph navigation | Incremental value of relationship traversal |
| Enriched graph from prior investigation | Reuse of earlier intellectual work |
| Source change with dependency invalidation | Currency and correction |
| Cold address-only handoff | Direct retrieval without a handoff summary |

For each condition record task success against independently specified evidence, evidence recall, incorrect assertions, number of tool calls, total model tokens, latency, index size and construction/maintenance cost. Increase corpus size and distractors while keeping the target questions controlled. Use questions paraphrased away from source vocabulary. Report failure cases, not just examples where the first search succeeds.

Also vary the number of sessions. A high initialization cost may be justified by repeated use; a single-query comparison cannot establish the benefit of reuse over time.

## 9. Relationship to existing work [EKC:20]

The following work provides context for the proposed representation and experiment.

| Work | Relevant contribution |
|---|---|
| Retrieval-Augmented Generation [1] | Explicit external retrieval combined with language generation. |
| Lost in the Middle [2] | Evidence that long-context performance can depend on the position of relevant information. |
| MemGPT [3] | Virtual context management through external memory tiers. |
| GraphRAG [4] | Graph-derived representations for corpus-level question answering and summarization. |
| A-MEM [5] | Agentic organization, linking and evolution of memory. |
| Open Knowledge Format [11] | Portable representation of knowledge assets, credited as a foundational format reference. |
| Noosphere Lite MCP [10] | Explicit cascading staleness and dependency-aware revalidation; a concrete contribution to this design. |

External retrieval, dynamic memory and graph-based discovery are established research areas. Our focus is the combination of original-source addresses, the proposed universal vector-positioning capability, freely selected graph navigation and persistent qualified discoveries. The cold-context trial and reference library illustrate parts of this approach.

A systematic comparison against other agent-memory systems remains open.

## 10. Open questions [EKC:21]

The following questions guide further evaluation.

1. **Working-set size.** What amount of evidence is sufficient for different classes of tasks, and can an intelligence reliably recognize when more is needed?
2. **Economics.** At what corpus size, session frequency and rate of source change does persistent navigation outperform repeated context loading, cached prompts or conventional retrieval?
3. **Discovery quality.** How should lexical, fuzzy, semantic and graph signals be combined without unnecessarily prescribing the model's investigation?
4. **Graph construction.** Which relationships emerge reliably from ordinary work, and which need explicit independent validation? How can a graph become more useful without becoming more noisy?
5. **Enrichment.** Is the sixth-retrieval promotion rule useful? What should count as an independent retrieval, and when is immediate promotion preferable?
6. **Currency.** What dependency semantics permit conservative but practical cascading staleness? How should partial changes, cycles, conflicting evidence and independent corroboration be handled?
7. **Representation.** What granularity, embedding model, source-coordinate convention and persistence backend best serve heterogeneous information? When should old vectors be rebuilt?
8. **Human and agent access.** Can shared navigation improve human understanding and correction as well as model performance? How should access permissions and privacy propagate to derived indexes?
9. **Transfer.** Does knowledge enriched by one intelligence measurably improve a different intelligence's future investigation or action? How much of that improvement is attributable to the graph rather than extra text?
10. **Reproducibility.** How can an experiment preserve authoritative sources, exact model/tool configurations and immutable evidence while allowing the knowledge representation itself to evolve?

These questions concern evaluation and improvement rather than prerequisites for a first implementation.

### 10.1 Weaknesses, deterministic maintenance, and what remains

Five practical weaknesses remain relevant when moving from the research prototype to a continuously used system. The table distinguishes proposed deterministic remedies from the questions that remain.

| Weakness | Possible remedy | Solution technologies / methods | Expected residual after deterministic maintenance |
|---|---|---|---|
| **Source positions and structural metadata can become stale when authoritative sources change.** | Run source-aware deterministic maintenance at the execution boundary: watch or receive source-change events, identify the affected structural units, refresh hashes and positions, and invalidate dependent derived knowledge. | Filesystem/API watchers, source-control change events, MCP/source adapters, AST or document parsers, content hashes, idempotent indexing workers. | **Largely disappears.** Mechanical currency becomes ordinary indexing/maintenance rather than an LLM responsibility. Semantic relationships still require qualification. |
| **Graph quality depends on the quality of captured semantic relationships.** | Preserve evidence, provenance, relation qualification and source-backed validation; reject or mark uncertain links rather than treating every inferred relationship as fact. | Qualified graph edges, provenance/evidence records, source-backed validation, NetworkX graph inspection, deterministic stale/dependency propagation, review/revalidation workflows. | **Remains as an ordinary knowledge-quality problem.** Deterministic maintenance can preserve and invalidate relationships, but it cannot guarantee that a semantic assertion was correct when first created. |
| **Retrieval boundaries and ranking require calibration as graph scale and topology change.** | Use graph-native retrieval such as Personalized PageRank / random walk with restart, explicit ego radius where appropriate, and transparent conservative/balanced/aggressive thresholds. Evaluate those policies against larger and noisier graphs rather than hardcoding a universal depth. | NetworkX, Personalized PageRank / random walk with restart, ego graphs, community detection when justified, centrality/attenuation metrics, lexical/vector rank fusion. | **Remains the principal open engineering question.** The mechanism exists; scale determines how its parameters should be tuned. |
| **Vector positions can become stale or incompatible when source text, encoder models or preprocessing change.** | Maintain the proximity slot deterministically. Use a compatible semantic encoder when available; otherwise materialize the existing deterministic lexical-hash fallback and explicitly label its vector space. Recompute only affected vectors when source or encoder identity changes. | Sentence Transformers or another compatible encoder, the existing `lexical-hash-512` fallback, NumPy cosine operations, model/version metadata, source-hash gates, vector re-index jobs. | **Largely mechanical.** Every item can retain a usable proximity position even without a semantic encoder. What remains is semantic-quality and cross-model compatibility, not absence of the vector slot. |
| **Capture can be skipped when persistence is merely an instruction to the model.** | Move capture to a deterministic application boundary: journal the real source/tool/session event, then invoke indexing and maintenance independently of whether the model elects to call a save tool. | Host hooks, MCP/app write boundaries, durable journals/queues, watchdog or self-update workers, idempotent checkpoints, optional embedded persistence such as LadybugDB. | **Largely disappears when that boundary exists.** The remaining questions concern host integration, authorization, retention and operational reliability rather than model cooperation. |

Source-position drift, vector currency and optional capture are primarily mechanical problems. If watchers, hooks or indexing workers reliably perform the proposed maintenance, these need not become recurring reasoning tasks. The deterministic lexical-hash fallback can preserve a labeled proximity position even when the semantic encoder is unavailable. Two substantial uncertainties remain: semantic relationships can be wrong, and retrieval and ranking require calibration at scale. These expected benefits depend on implementation and validation of the maintenance boundaries.

The theory requires source changes to trigger deterministic refresh of affected positions and invalidation of dependent knowledge. The reference library need not implement every filesystem watcher, provider event hook or deployment runtime; the surrounding application can supply those mechanisms.

The research question is whether this division of responsibility works: original sources retain authority, deterministic operations maintain location and currency, the graph preserves qualified relationships, and intelligence retrieves a small working set and contributes useful meaning. The public implementation and experiments test parts of that architecture, rather than a universal production deployment.

## 11. Conclusion [EKC:22]

We began with the cost of tokens and arrived at the cost of reacquiring knowledge. The distinction suggests a different engineering solution.

An intelligence can be given a navigable representation of information instead of the entire information collection. The representation points to original evidence, allows the intelligence to discover related concepts, and permits it to follow meaningful connections. The intelligence chooses the investigation; deterministic tools execute the selected operations.

The initial experiment answered our first feasibility question: a fresh model could navigate a 28-passage index, identify original evidence and answer from four requested passages. More interestingly, it changed its approach when the first two hits left part of the question unanswered. Later engineering work exposed two further distinctions: a single identity can carry several useful spans, and authentic evidence can still support an incorrect interpretation. Those findings changed what we thought the system needed to preserve and what an intelligence still needed to judge.

The next research question is whether an intelligence can leave behind useful, qualified knowledge that another intelligence can apply to do better work, while detecting changes to the underlying evidence. That requires measuring not only whether a later intelligence can retrieve a previous result, but whether it can use that result, recognize a useful alternative or ask a better question.

The ambition is an expansive knowledge environment that grows with the work. Original sources remain accessible, relationships become more useful, old conclusions remain inspectable, and intelligence remains free to explore.

We should not need to teach every new intelligence everything we have already learned. We should give it a reliable way to find out.

## References [EKC:23]

1. Lewis, P., et al. (2020). Retrieval-Augmented Generation for Knowledge-Intensive NLP Tasks. [arXiv:2005.11401](https://arxiv.org/abs/2005.11401).
2. Liu, N. F., et al. (2023). Lost in the Middle: How Language Models Use Long Contexts. [arXiv:2307.03172](https://arxiv.org/abs/2307.03172).
3. Packer, C., et al. (2023). MemGPT: Towards LLMs as Operating Systems. [arXiv:2310.08560](https://arxiv.org/abs/2310.08560).
4. Edge, D., et al. (2024). From Local to Global: A Graph RAG Approach to Query-Focused Summarization. [arXiv:2404.16130](https://arxiv.org/abs/2404.16130).
5. Xu, W., et al. (2025). A-MEM: Agentic Memory for LLM Agents. [arXiv:2502.12110](https://arxiv.org/abs/2502.12110).
6. Mowatt, A. (2026). [Knowledge Positions reference implementation](../README.md). GitHub repository, experimental version 0.1.0.
7. SQLite. [FTS5 Extension: External Content and Contentless Tables](https://www.sqlite.org/fts5.html#external_content_and_contentless_tables).
8. Mowatt, A. (2026). [Knowledge Asset Evolution: An OKF-Compatible Extension Profile, v1.6.3](../Knowledge-Asset-Evolution-Spec-v1.6.3.md).
9. Mowatt, A. (2026). [Knowledge Graph Relationships: The Useful 80%](../Knowledge_Graph_Relationships_and_Enrichment.md).
10. Garyu-tt. (2026). [Noosphere Lite MCP](https://github.com/Garyu-tt/noosphere-lite-mcp), including [Git drift R03](https://github.com/Garyu-tt/noosphere-lite-mcp/blob/main/docs/GIT_DRIFT_R03.md).
11. Google and contributors. [Open Knowledge Format specification](https://github.com/GoogleCloudPlatform/open-knowledge-format/blob/main/SPEC.md).

## Artifact availability and authorship note [EKC:24]

The reference implementation, reproducible GPS example, notebooks and evolving-knowledge companion are available in the repository. The companion indexes the original manuscript (`paper.md`), with section tags, versioned source spans and qualified relationships. It provides navigation, not independent validation of the research claims.

This manuscript was developed from the author's design discussions with AI assistance in drafting, source lookup and code/artifact inspection. This separate editorial version also uses AI-assisted prose revision. The author should review the manuscript, experimental claims, references and applicable disclosure requirements before submission. It has not been peer reviewed or accepted.

## 12. Follow-up: from a retrieval experiment to living knowledge [EKC:25]

Sections 12–15 are supplementary research and engineering notes. They trace work after the original cold-context pilot, including changes to the implementation, rather than attributing later capabilities to that trial.

### Stage 1 — Can an intelligence navigate knowledge it does not carry?

The original fresh-session experiment used a 28-passage fixture with 42 relationships; the model requested four passages. It demonstrated selective retrieval, not measured token savings or a continuously evolving knowledge base.

### Stage 2 — Can the library grow without becoming a prescribed reasoning system?

Subsequent work established a small Core: twelve ordinary relationship types, plus three positional slots (location, relation and proximity). An unknown vector has a separate status and a null value, not fabricated numeric coordinates. Deeper discoveries are enrichment.

Subsequent library development added explicit dependency-based staleness and deprecation, historical retrieval, source-verified vector completion, ten named native NetworkX graph views, open derived views, a hard three-touch semantic mutation budget and graph-theoretically bounded working-context retrieval. The investigator can select projections, relation filters, directions, costs and algorithms; the named views are conveniences rather than a closed graph language.

The implementation and regression tests are public in this repository. Historical test counts in earlier revisions describe those revisions; current claims should be checked against the current code and tests rather than copied forward as fixed totals.

### Stage 3 — Can the evolving paper navigate itself incrementally?

The public repository contains a section-scoped JIT index for the original manuscript, [`jit-index.json`](jit-index.json), generated and verified by [`jit_index.py`](jit_index.py). Each EKC section keeps a stable identity such as `paper.md#EKC:12`, an exact UTF-8 source span, a section-scoped SHA-256 version, searchable terms and structural relationships. Unchanged sections retain their identities and may retain compatible vector state when other sections change. The index describes `paper.md`, not this separate editorial copy.

The original manuscript is authoritative. A maintenance pass searches its derived JIT index, uses NetworkX relationships to inspect the relevant neighborhood and resolves the indicated original sections before making a change.

The paper eventually became its own experimental subject. During verification of its section-scoped index, JIT navigation surfaced two issues without requiring a full-paper reread: private case-study material remained in the public manuscript, and the cluster-level three-touch budget was not persisted through graph save/load. The private material was removed; the persistence defect received a regression test. This was a small instance of the proposed lifecycle operating on the work that described it. The navigation package led us to the relevant places, the original sources established what was wrong, and only the affected knowledge needed repair and refresh.

The public follow-up demonstrates how a manuscript, its implementation and its navigation artifact can evolve together. Section-scoped updates retain the original manuscript's authority without treating every edit as a whole-document re-enrichment event. This is narrower than a private live-work case study.

## 13. Architecture in motion [EKC:26]

We are indexing the working conversation so the next intelligence can pick up where the last one left off. The context window is a workspace, not the warehouse.

![Figure 5. The working conversational knowledge loop](figures/knowledge-loop.svg)

**Figure 5.** One source-backed identity, three positions, bounded working context, and qualified discoveries returned to persistent knowledge.

```mermaid
flowchart LR
  C[Original conversation] --> K[Core knowledge]
  K --> R[Graph-theoretically bounded retrieval]
  R --> W[Working context]
  W --> A[Investigation]
  A -->|Qualified findings| K
  R -.-> O[other: boundary references]
```

Working-context retrieval is bounded by the selected graph policy, not by a universal hop count; the underlying graph and dependency cascade are unrestricted. The default implementation uses Personalized PageRank / random-walk-with-restart attenuation with conservative, balanced and aggressive profiles; an explicit ego radius remains available when radius itself is the intended query. We can run the ten named views or calculate another structure. When original evidence changes, mark explicit dependents stale and clear the derived lookup cache. We learned the cascading mechanism from [Garyu-tt/noosphere-lite-mcp](https://github.com/Garyu-tt/noosphere-lite-mcp). Regression coverage includes working-context retrieval, graph views, lifecycle behavior and the enrichment mutation budget. Test totals are not treated as a fixed architectural fact. This is a library-cache result, not a claim about a model provider's internal cache.

The [four architecture views](ARCHITECTURE_VIEWS.md) extend the paper with information, graph, retrieval and runtime perspectives, including the actual ChatGPT deployment boundary and the roles of [SQLite](https://www.sqlite.org/) and [LadybugDB](https://docs.ladybugdb.com/). They also describe the chat-only scope, independent Git module direction and future security work.

Cross-knowledge connectivity does not require merging physical ownership. Original evidence stays in the owner's protected space; an authorized shared graph may retain permitted summaries and qualified references across domains. Private spaces may need distinct databases, not simply an owner label on graph nodes. A locator says *where*; an environment-specific resolver determines *whether this caller can actually reach it*. Discovery and read access do not grant write authority.

Our engineering assessment was that the library supplied roughly 95% of the basic JIT-memory mechanics, leaving architecture and execution work. This was a design judgment, not a measured percentage of performance or savings.

## 14. Getting started: from an empty graph to working knowledge [EKC:27]

The library supplies mechanics; the human supplies the purpose, source-access boundary and instructions for the work. Keeping those responsibilities separate allows the same library to support different workflows.

A new user should be able to use Knowledge Positions without access to the originating project repository, its conversation history or any particular model provider.

### The theoretical starting procedure

The starting state need not contain an archive, a precomputed ontology, or a fully enriched graph. An empty knowledge store and one accessible working conversation are sufficient to begin.

```mermaid
flowchart TD
  H[Human purpose and authorized sources] --> A[Intelligence investigates current work]
  L[Reusable library: positions and operations] --> A
  A --> C[Capture one useful source-backed discovery]
  C --> P[Core: location / relation / proximity]
  P --> S[Persist and verify]
  S --> Q[Next question: search and navigate]
  Q --> E[Retrieve original evidence]
  E --> A
```

The general method is simple:

1. **Establish a home.** Choose a persistent store and a compatible encoder, then create an empty graph or load an existing one. Original conversations remain at their original addresses.
2. **Begin with the work.** Select an accessible conversation, including the current one. Identify a useful decision, requirement, observation, or established relationship. The intelligence chooses the investigative path in service of the human's purpose.
3. **Position the discovery.** Assign one identity and the three Core slots: location, relation, proximity. Record source version and span when available, qualified edges where supported, and a compatible vector or an explicit unknown. A locator-only lead is not an original-source span. Do not invent missing evidence.
4. **Persist and verify.** Save the reviewed record, source hashes and relationships. Reuse unchanged knowledge; retain source ownership and access boundaries. The twelve Core relationship types are enough for a first pass. Enrichment can follow later.
5. **Use it again.** On the next question, discover candidates through source, graph or vector positions, navigate the selected structure, and retrieve the smallest useful original evidence. Save useful new discoveries as the work progresses. When evidence changes, invalidate the dependent knowledge and derived lookup results.

The library provides a practical realization of these steps: initialize, remember, link, verify, search, read, and retrieve a bounded working context. See the [library quick start](../README.md#quick-start--capture-working-conversations), [Core vocabulary](../CORE_VOCABULARY.md) and [capture implementation](../capture.py). The ten named graph views are available when needed; they do not dictate the investigation.

### One mechanism, different instructions

```text
  LIBRARY                         HUMAN / APPLICATION POLICY
  -----------------------------   --------------------------------
  positions and relationships     which knowledge matters
  source and version integrity    which sources may be accessed
  graph and vector operations     how the intelligence investigates
  save/load and invalidation      where and when it saves its work
                  \                 /
                   \               /
                    WORKING INTELLIGENCE
                            |
                    evolving knowledge
```

The current public research deployment keeps its derived JIT navigation artifact with this repository while original sources retain their own source/access boundaries. We chose a chat-oriented scope, Core-first capture, graph-theoretically bounded working-context retrieval, and reviewed write-back. Those are application decisions, not prerequisites for using the library.

The pilot used a prepared conversation fixture; the later public follow-up navigates the evolving original manuscript through a section-scoped JIT index and the public library's graph capabilities. Together they demonstrate starting small, retaining stable identities, retrieving targeted evidence and continuing work. They do not establish a controlled benefit for every independent session, a universal retrieval policy or measured token savings.

Begin with one useful discovery, make it navigable and add knowledge as the work develops. The intelligence needs human authorization and a meaningful task rather than permission from the library to investigate.


### The desk and the warehouse

```text
             THE CONTEXT WINDOW
          +-----------------------+
          |   Today's question.   |
          |   Today's evidence.   |
          |   Today's work.       |
          +-----------+-----------+
                      |
                   JUST IN TIME
                      |
           +----------+----------+
           |          |          |
        LOCATION   RELATION   PROXIMITY
           |          |          |
           +----------+----------+
                      |
             EVOLVING KNOWLEDGE
          .---o----o-------o---.
          |   |   / \      |   |
          o---o--o---o-----o---o
              |       \    |
              o--------o---o
                      |
               ORIGINAL SOURCES
```

**Figure 6. The desk is not the warehouse.** A working context carries the evidence needed now. The knowledge graph carries navigable positions and qualified connections. Original sources remain separate. The network is conceptual, not a plot of measured topology.

### Start with one useful thing

```text
  FIRST QUESTION       FIRST DISCOVERY       NEXT QUESTION
        ?                    [A]                   ?
        |                     |                    |
        v                     v                    v
  +----------+          +----------+         +----------+
  |   WORK   | -------> | [A]--[B] | ------> |  FIND A  |
  +----------+          |   \      |         |  READ B  |
                        |    [C]   |         |  ADD D   |
                        +----------+         +----+-----+
                                                  |
      <---- the knowledge grows through work -----+
```

**Figure 7. No grand ingestion ceremony.** Start with one useful discovery and connect more as evidence establishes relationships. The next investigation can use what the first leaves behind. The letters illustrate the method, not actual node identifiers. The original pilot and the current public section-scoped JIT artifact demonstrate the mechanics of this progression.


## 15. Execution-boundary capture: persistence cannot be an optional thought [EKC:28]

One of the most revealing failures occurred when the assistant completed its assigned work. It read AGENTS.md, Core Vocabulary and a network diagram, produced two images, and finished without capturing new knowledge. On a later question, it parsed graph.json and filtered edges directly in JavaScript instead of using NetworkX traversal. The library existed, the instructions existed and the work was done, yet the intended capture or navigation operation had been bypassed. These are observed incidents in our workflow, not an estimated failure rate across models.

That failure changed the design question. How can knowledge continue to evolve if its capture is optional at the moment the work occurs? A successful visible task may leave no reusable findings for the next context. Instructions can influence behavior, but cannot make an optional save call deterministic.

We hypothesize that capture becomes more reliable when it is an application transaction rather than a model choice. Where the host exposes session append, tool result, clear or stop events, a programmatic hook can persist the original event and then update Knowledge Positions with source coordinates and version hashes. Optional LLM interpretation can enrich relationships later. An MCP read/write interface provides access but cannot compel an optional call.

```text
              WORK HAPPENS
                   |
     session / tool / clear event
                   |
             HOST HOOK
         (not an LLM choice)
                   |
          DURABLE JOURNAL
                   |
     idempotent indexing worker
                   |
       KNOWLEDGE POSITIONS
     location / graph / vector
                   |
        VERIFIED CHECKPOINT
                   |
         MCP / APP RETRIEVAL
                   |
            NEXT CONTEXT
```

**Figure 8. The enforcement boundary.** This is a proposed integration, not an installed service. Observability can show the status of each stage, but telemetry alone cannot guarantee complete transcript capture. The hook must have access to real source events. Preserve user authorization, privacy, encryption, retention and redaction boundaries in the underlying journal, not a public Git repository.

The host records events; the library verifies, indexes and retrieves them; the intelligence qualifies meaning. Failures should remain visible and retryable. Retain idempotent event identities and visible failure records so recovery does not silently lose or duplicate knowledge.

**Optional persistent implementation.** Python can apply Knowledge Positions to parsed AST and portable OKF knowledge, then update an embedded [LadybugDB](https://docs.ladybugdb.com/) graph directly in a transaction—without an intermediate JSON export/import. Use stable item identities and independent source/annotation hashes to update only affected knowledge; retrieve bounded subgraphs into NetworkX and resolve originals only where authorized. Ladybug uses binary on-disk storage with logging/checkpointing, so logical knowledge records, not Git text diffs, describe incremental changes. This is a recommended **design**, not an installed Knowledge Positions backend. Persistence still does not compel an LLM to capture: that needs an actual execution boundary. See the [portable location/storage design](../LOCATION_ACCESS.md).

The next experiment must attach a real hook, perform normal work without any model-initiated save call, clear the context, and independently verify that source journal, graph and checkpoints advanced. It must also test a failed write and recovery. Our GPS and living-graph experiments established the navigation mechanics, **not** this enforcement guarantee. The [Runbook](../RUNBOOK.md#7-deterministic-capture-enforce-the-execution-boundary-not-the-prompt) defines the proposed integration contract. The observed cold-start failure is summarized here without linking private project material.

## Appendix A — Adoption phases [EKC:29]

**Phase 1 = Core/JIT foundation**

- identity
- location
- relation
- proximity/vector
- source/version integrity
- deterministic maintenance
- bounded retrieval
- basic qualified relationships

This phase supplies a small navigable knowledge system.

**Phase 2 = Enrichment/evolution layer**

A real application can then start using the richer mechanisms already described in:

- [Knowledge Asset Evolution: An OKF-Compatible Extension Profile, v1.6.3](../Knowledge-Asset-Evolution-Spec-v1.6.3.md)
- [Knowledge Graph Relationships and Enrichment](../Knowledge_Graph_Relationships_and_Enrichment.md)

- stronger provenance and qualification
- minimum enrichment fields
- contradiction/support relationships
- recurring-pattern detection
- human/machine ownership boundaries
- enrichment hash gates
- schema observation and evolution
- richer dependency/staleness propagation
- runtime event → knowledge projection
- promotion of frequently reused knowledge
- optional richer persistence such as LadybugDB





Phase 1 is intended to establish the ability to locate, relate, compare and selectively retrieve knowledge.

Phase 2 develops that knowledge progressively through qualified enrichment and maintenance without inflating or corrupting the Core.

