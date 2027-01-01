---
type: MarkdownDocument
title: "Just-in-Time Knowledge II: Applying Intelligence with JITK"
tags: [jitk, paper-2, applied-intelligence, concept-blindness, intuition, exaptation, structural-correspondence, composable-computation]
---

# Just-in-Time Knowledge II: Applying Intelligence with JITK

> **Reading note.** Paper I predates this paper and the current framework. Its first save is now Touch 0. Source, Graph and Vector correspond to Location, Relation and Proximity. The optional learned-use profile implements one aspect of Resonance. See the [touch lifecycle](../core/lifecycle.md), [SDF](../SDF/README.md) and [shared glossary](../README.md#shared-glossary) for current terms. A field is a subject area. A knowledge domain is an independently addressable, operator-selected boundary for knowledge, retrieval, maintenance and recovery.

**Albert Mowatt — Working research manuscript, December 3, 2026**  
Research draft; not submitted or peer reviewed. Author review and approval required before submission.

**Companion to:** [Just-in-Time Knowledge: Beyond the Context Window](paper.md)

## Composition of established capabilities — research proposition

We propose that new capabilities emerge through the composition of established capabilities rather than their unnecessary reinvention. Here, a capability means an established means of achieving an outcome, including software, software libraries, frameworks, methodologies, applications, algorithm implementations, services, native storage engines and other existing means (for example, AST parsing, graph traversal, fuzzy matching, vector similarity, or positional lookup). We propose seeking to discover, configure, reuse and compose existing means before recoding or reinventing them. We propose concentrating original development on the innovation rather than recreating these established functions, and preserving accumulated engineering knowledge unless compelling evidence supports replacement.

## Abstract

Knowing what a capability was designed to do does not exhaust knowing what it can do. This paper investigates applying intelligence with JITK: whether an artificial intelligence can recognize, test and use knowledge and capabilities beyond their learned or conventional purposes, drawing on both its own learned knowledge and accessible accumulated experience rather than waiting for a human to identify the opportunity. The proposed application method deliberately elicits learned cross-field knowledge against the current work, rather than relying exclusively on spontaneous recognition.

The first Just-in-Time Knowledge (JITK) paper examined access to knowledge beyond the context window. Its Knowledge Positions supply common source-backed identities with complementary descriptions usable by structural, relational, lexical, proximity and other computations. Paper II investigates how those descriptions, composed mathematical methods and accumulated intellectual experience can support recognition, transfer and application. Exaptation through structural correspondence is a candidate mechanism for overcoming concept blindness; intuition is the recognition of a promising possibility before its application is fully articulated.

Three lines of exploratory evidence examine the proposition: combinations of ordinary retrieval computations, mission-alignment and cross-field transfer in engineering work, and temporal reconstruction and discovery through an independently operated search interface. These cases demonstrate bounded computational and application feasibility and expose failures of individual methods and conventional-use assumptions. They do not establish spontaneous AI intuition, general performance superiority or causal effects. The central proposed evaluation is whether an intelligence recognizes, tests and successfully applies a useful correspondence without requiring a human to prescribe the transfer.

**Keywords:** applied intelligence, intuition, concept blindness, exaptation, structural correspondence, just-in-time knowledge, knowledge positions, composable computation, intellectual agency.

## 1. From possessing knowledge to using it

Knowledge is not valuable merely because it has been stored, represented, indexed, retrieved or cited. Its value becomes apparent through use.

The original JITK investigation began with the cost of repeatedly reconstructing knowledge across AI sessions. It developed toward preservation of intellectual work and the ability to retrieve that work when needed. Paper I describes a context window as a temporary workspace rather than the total extent of accessible knowledge. Knowledge Positions describe how multiple methods can reach and operate against common source-backed identities.

**Guiding principle (Albert Mowatt): “I don't care about what it's supposed to do. I care about what it can do and can deliver.”**

This paper shifts the question from representation to applied intelligence. Knowing a capability and being able to use it conventionally are not sufficient: an intelligence can fail to recognize a valid alternative application even when all the relevant knowledge is accessible. We call this functional limitation concept blindness. The research ambition is for AI to actively challenge such standard-use assumptions and recognize opportunities for transfer, rather than merely execute unconventional solutions specified by a human. Concept blindness describes observable functional behavior; the effectiveness of methods for overcoming it is evaluated separately.

Gick and Holyoak (1980) [11] gave participants a fictional story containing a solution based on convergence, then presented Duncker's radiation problem: how could a tumor be targeted without harming surrounding tissue in a hypothetical problem? The transferable idea was to combine individually weak inputs at one target. As the authors reported again in 1983 [13, p. 3], approximately 30% produced that solution without a hint to consider the story, compared with approximately 75% when prompted and about 10% without a relevant analogy. The participants could have the relevant knowledge and still fail to recognize its use. This is specific empirical precedent for concept blindness in human problem solving, not proof that language models share the mechanism or that those rates generalize to AI.

```text
Convergence solution produced (approx.)

No relevant analogy   10% |##
Analogy, no hint      30% |######
Analogy, with hint    75% |###############

                    # = about 5 percentage points
```

**Conceptual illustration — The recognition gap.** Results summarized by Gick and Holyoak (1983, p. 3) from their earlier human experiments [11, 13]; rounded percentages, not AI measurements.

An illustrative distinction is a child taught to sweep with a broom who later recognizes, without being instructed, that its length can help reach an otherwise inaccessible object. The achievement is not improved sweeping or even the acquisition of a better tool; it is recognizing and applying an existing capability outside its taught purpose. The analogy is illustrative, not developmental evidence or a claim that AI cognition is equivalent to that of a child.

Gould and Vrba (1982) [14] used feathers to illustrate exaptation: under the evolutionary scenario they discussed, feathers initially served insulation before being co-opted for flight. A feather's utility in flight need not explain why feathers originally emerged. Similarly, a graph-differencing capability created to investigate software history can be examined for another use, such as tracking evolving relationships in an application (Section 6.4). The biological scenario illustrates the distinction between origin and later utility; the precise evolutionary history is not required for the engineering proposition, nor does it establish a mechanism of AI learning.

Consider a crowd at a concert. From ground level it looks like people dancing, colliding and moving around. Seen from above, some groups move in a circle. Researchers Silverberg, Bierbaum, Sethna and Cohen [10] found that a model of moving particles could reproduce important patterns of collective motion in mosh and circle pits. They did not need to treat people as literally identical to physical particles. They identified a useful similarity in the way the participants move and interact, and tested it. A method from one discipline became useful in another.

Gentner (1983) [12] illustrated structure mapping using the historical planetary model of the hydrogen atom: the relevant correspondence was between the sun and nucleus, planet and electron, and relationships involving attraction and orbital motion, not the sun's color or the planet's composition. The analogy is not an accurate literal description of quantum electron behavior. Its instructive feature is that a connected set of relationships, rather than surface attributes, supplies a candidate mapping. Likewise, the moshpit study transferred a model of interacting particles to crowd motion because the relevant interactions could be modeled and tested, not because people resembled particles.

```text
Historical solar-system analogy

  Sun       <--- attracts ---> Planet
   |                             |
   | structural correspondence   |
   v                             v
  Nucleus   <--- attracts ---> Electron

  Sun's color ------------------ no mapping
```

**Conceptual illustration — Map the relationships, not the objects.** Gentner's historical example [12], simplified to show relational correspondence rather than literal physical equivalence.

The same possibility exists in engineering and management. A specialist can be assigned a specific task without restricting the knowledge from which it may discover a solution. A lesson about congestion in one field might help explain a queue in another; the intelligence must establish that the relevant conditions actually correspond. The originating discipline is a starting point, not a boundary on usefulness. The method may transfer even when its original conclusion does not.

The research ambition is not merely to give the specialist access to the world's information. It is to make accumulated, source-backed knowledge and useful capabilities discoverable across authorized domains at the point of work, including where the human has not prescribed the connection. The task and the authority to act remain bounded.

The orchestration investigation supplied a further example. The author recognized familiar principles of organizational management and team dynamics in the results without being able to name the particular studies or perform the Bayesian computation himself. The assistant had performed the Bayesian analysis without being taught the method in the task, but had not recognized the management correspondence until the author pointed it out. The subsequent comparison with organizational research is discussed in Paper III §7.1. Neither participant needed complete knowledge of the other's discipline. This is an observed human–AI composition and a negative observation about the assistant's initial recognition, not a demonstration of an independently discovered transfer by AI.

There is a distinction between knowing that a potentially useful body of knowledge exists, recognizing its relevance, and possessing the detailed knowledge or capability to apply it. In ordinary work, partial knowledge can be enough to recognize an opportunity and investigate it. A language model already has extensive learned cross-field knowledge and can apply methods it has not been taught in the current interaction. This is not identical to lived experience, nor does it imply complete or reliably recoverable knowledge of its training material. It should not be necessary to provide the model with an explicit description of everything that exists or prescribe each possible connection. The purpose of JITK is to make additional, recoverable experience, evidence and established findings from actual work available when useful, not to replace the model's learned capabilities or compel external retrieval for every thought. The research question is whether intelligence can recognize and exploit relevant relationships between what it already knows, what it encounters and what is available through JITK. Verify consequential applications against the appropriate evidence and assumptions, without making complete knowledge or a separate introspective exercise a prerequisite to execution.

The corresponding observable distinction in AI work is between recalling an instruction, applying it when explicitly requested, independently recognizing when it is useful, and recognizing an unprompted application in another context. The human should not have to repeatedly prescribe a retrieval method, knowledge domain, or tool combination. However, habitual tool use alone is not evidence of intuition: choosing not to use a familiar tool can also be intelligent.

Supporting questions include:

- How can descriptions already possessed by the knowledge system be used mathematically?
- Can different computations produce useful investigative paths without producing competing authoritative knowledge?
- Can a consumer recognize knowledge in one field that is useful to work in another?
- Can the intelligence check or improve its own work using the mission, requirements and evidence it already has access to?

Paper I's treatment of evolving knowledge, exaptation and intuition motivates this research. Paper II makes the recognition and demonstrated application of capabilities the center of investigation.

Consider an agent with access to a repository's implementation, its mission and the engineering methods applicable to it. The desired outcome is not a list of matching passages. It may be a determination that the application is off mission, an evidence-grounded account of why, a plan to repair it, and ultimately a better application. The knowledge provides the means; the consumer performs the work. A graph, vector or rank is not the outcome.

### 1.1 What we are and are not claiming

The broom example is deliberately simple. In engineering work, the corresponding distinction is whether an intelligence can recognize that an existing operation has another useful application, establish that the governing relationships transfer, and test the result. It is not enough to retrieve a description of the operation, or to perform the transfer after the human has already explained it.

The contribution of this paper is an investigation of that distinction using ordinary computation over accessible knowledge. Feature hashing, rank fusion, graph traversal, provenance and temporal analysis are established methods. We do not claim to have invented them, or to have established a general theory of model cognition. The exploratory computations demonstrate feasibility and expose limitations; reported engineering cases illustrate potential application. Neither demonstrates that the intelligence consistently recognizes an opportunity without human direction.

The measure of success must ultimately be the usefulness and correctness of the work, including unexpected discoveries, rather than the number of retrievals, available algorithms or stored relationships. An intelligence need not inventory categories of known and unknown knowledge before acting. Accessible experience should help it recognize when the familiar approach is sufficient, when another method would remove unnecessary work, or when an apparently simpler path would cause a downstream problem. The purpose is useful application at the moment of work, not compulsory introspection or reconstruction of everything the model might know.

## 2. Intellectual agency and the five forms of value

A knowledge worker may have a need to know, a right to access and an ability to apply knowledge. These are distinct conditions. Rights and legitimate source restrictions remain in force; a system should not introduce avoidable barriers by assuming in advance what an authorized person or application will find useful. Timely access matters because knowledge arriving after the opportunity to use it can have little practical value.

JITK distinguishes five interacting forms of knowledge value:

| Form | Value in use | Example |
|---|---|---|
| Immediate | Answers the present question or enables the next action. | Find the exact implementation of a required behavior. |
| Expanded | Improves understanding of its surrounding subject. | Discover the dependencies and decisions that explain the behavior. |
| Generative | Reveals a question or possibility not previously considered. | Notice an untested lifecycle transition. |
| Transferable | Applies a useful relationship or method to another problem or discipline. | Apply a release-assurance procedure developed in one project to another. |
| Ephemeral | Organizes complexity into temporary working understanding. | Construct an investigative subgraph or compare two candidate plans without persisting either. |

These forms are not ordered stages, fixed weights, quotas, or separate classes of persistent records. The same retrieved evidence may have several forms of value at different times. A useful question may emerge from adjacent or unexpected evidence rather than the strongest match to the initial query. Conversely, further discovery may be unnecessary when a settled fact permits work to proceed.

```text
Source: release check
  |
  +-- Immediate ---- Find the failed check
  +-- Expanded ----- See its dependencies
  +-- Ephemeral ---- Trace a temporary working set
  +-- Generative --- "Huh. What else might fail?"
  +-- Transferable -- Reuse the check in another project
```

**Conceptual illustration — Five forms of value from one discovery.** An illustrative work episode, not a set of obligatory steps. Any form may arise independently or interact with the others; the working set need not persist.

The informal "Huh. I wonder..." moment refers to recognizing a promising direction before its question has been fully formed. It may yield an "Aha!" or nothing at all. Intuition here is the functional recognition of a promising possibility; evaluate its contribution through subsequent investigation and application.

**Sufficiency of an answer does not exhaust the value of the knowledge returned.** In ordinary development work, a correct answer often permits the next action; an additional piece of knowledge already encountered can prompt "Huh, what is that?" and reveal a better solution than the accepted one. This is not a demand for endless investigation. Proceed when the evidence is sufficient, without dismissing useful knowledge simply because it was not part of the original question. The opportunity may arise through interaction between human and machine intelligence. [Paper III, §6.3](paper-3.md#63-the-economics-of-work) examines why recognition of a better alternative can eliminate rather than merely accelerate work.

Bates (1989) [20] distinguished evolving information needs from improving a fixed query: a scholar following a paper's references or searching later papers that cite it may encounter evidence that changes the question itself. Makri and Blandford (2012) [21, §5.2] documented a striking example in interviews with 28 interdisciplinary researchers. An architecture researcher, designing a building to bring two faculties together, happened to hear about the symbiosis of deep-sea tubeworms on a television program. She recognized its relevance to the design, sketched spaces that could sustain one another, and reported that the discovery ended her search for a design approach. The unexpected relationship, not an answer about architecture retrieved by exact terminology, changed the work. This is an observed, interview-reported example of generative and transferable value and potential work avoided; the building's performance was not experimentally validated.

For example, "Who was the 14th U.S. president?" has the same immediate answer, Franklin Pierce, whether the requester is preparing a history of presidents and warfare, studying the antecedents of the Civil War, or examining racial ideologies and American expansionism. The surrounding subject changes which knowledge would make that answer useful. Context is therefore knowledge that informs the discovery and interpretation of evidence, not a reason to silently presume the requester intends only one subject or to exclude alternatives.

```text
Question: Who was the 14th U.S. president?
                     |
              Franklin Pierce
                     |
      +--------------+---------------+
      |              |               |
 Military history  Civil War      Racial ideology
                   antecedents    and expansionism
      |              |               |
 Different KP     Different KP    Different KP
 neighborhoods    neighborhoods   neighborhoods
```

**Conceptual illustration — Same correct answer, different contextual value.** The branches are illustrative research interests, not findings about Pierce's positions or a requirement to conduct three searches. Context may guide discovery and presentation without being imposed as an assumed filter.

Teevan, Dumais and Horvitz (2005) [18, §4.2] tested this phenomenon even when the entity and stated intent agreed. Three participants all sought information about the Microsoft corporation. Of fifty returned URLs, thirty-one were considered relevant or highly relevant by at least one participant; only six of those thirty-one had agreement from more than one on their rating, and only the corporate homepage received the identical rating from all three. Finding the correct entity did not settle which surrounding information was useful. The Pierce example illustrates that same distinction between an answer and its use.

Applied intelligence is the overarching aim; intuition is the recognition of a promising alternative application before it is fully articulated. Exaptation through structural isomorphism is specifically interesting here. A tool, method or relationship that served one purpose may serve another where the governing structure and assumptions correspond. A loose analogy is a lead; a verified correspondence supports transfer. The system should make transferable knowledge available without requiring a central ontology to anticipate every eventual use.

### 2.1 Deliberate application of learned knowledge

JITK makes knowledge available at the point of use, throughout intellectual work. Its knowledge positions are source-backed descriptions, not a stage of reasoning. The proposed application method adds a deliberate question to the intelligence's ordinary use of that knowledge:

> Using your vast internal knowledge, what knowledge from other fields can you bring forward to help execute or improve this plan?

For an exploratory conversation, the question concerns the current thoughts or emerging question rather than a necessarily defined plan. The distinction is application before a presumption of relevance: asking whether another discipline is needed before considering it can exclude a useful correspondence the intelligence has not yet recognized. The method explicitly elicits relevant learned knowledge, not a compulsory novel discovery or a claim of exhaustive internal access. An ordinary model can discover a correspondence spontaneously; this method deliberately exercises that capability.

Organize the current work or thoughts, apply learned cross-field knowledge, investigate and understand useful associations, and incorporate what transfers. Reapply the question to the changed work. Use JITK, original evidence and other authorized investigative capabilities at any point, including to validate the applicability of a method. It is the inquiry and work that evolve; no new or repeated admission of knowledge positions follows automatically. A useful transfer can also connect capabilities by compatible inputs and outputs without further inference at each interface. The historical [Neuron Connector experiment](neuron-connector/README.md) illustrates the narrower technical receive–map–emit idea; it is not a prerequisite or a current native-ingestion contract.

The method is insertable in an existing work loop and can return a finding, an unchanged approach or revised work. A caller can invoke a compact, bounded refinement, pass the revised work back into the inquiry, and stop when the approach is good enough. Deterministic evidence and established checks can suffice without another inference. The mission or exploratory purpose remains a continuous reference. Planning and execution are distinct activities; ordinary execution and local realignment do not require replaying the intellectual refinement. Work naturally produces knowledge, and knowledge can change the remaining work. The intended behavior, including explicit application of learned knowledge, is described in [Paper III §6.2](paper-3.md#62-the-jitk-critical-path) and the [SDF application chapter](../SDF/TOKEN-NOMICS-OF-AGENTIC-ORCHESTRATION.md). The method's contribution to overcoming concept blindness remains an empirical question.

### 2.2 Pre-knowledge, recognition and application

*Framework cross-reference: [SDF §9 — Automatic pre-knowledge](../methods/retrieval.md#automatic-pre-knowledge-versus-deliberate-investigation).*

The **economics of work** (defined in [Paper III](paper-3.md#63-the-economics-of-work)) is the relationship between value accomplished and total resources expended. The contribution of intelligence is not limited to optimizing an existing operation: recognition and application of available knowledge can establish that an operation is unnecessary, already accomplished or satisfiable through an existing capability. Knowledge availability, discovery, comprehension and application to execution are distinct achievements. Retrieval of a relevant principle alone does not demonstrate economically improved execution.

A human prompt can initiate automatic JITK retrieval before the intelligence formulates a deliberate search. The returned packet is explicitly additional, source-backed pre-knowledge, not the answer or a replacement for judgment. Resonance can recall consequential experience; fuzzy and vector proximity can locate a promising neighborhood; structural, graph and lexical operations can refine or expand it. A precise lexical query remains useful when the intelligence knows what it seeks. The initial context is a starting point, not the boundary of inquiry. The research question here is whether intelligence recognizes and applies the relevant knowledge, including unexpected cross-field correspondences, rather than merely whether retrieval succeeds.

For example, an engineering prompt may surface a prior failure and a proven mechanism before a plan is formed. Intelligence must recognize their relevance, verify that the conditions correspond and decide how to apply them. A current market-data request may surface a useful research method, but current quotes still require current evidence. Evaluate recognition, successful transfer, false activation and realized work, separately from retrieval latency. Paper III examines the execution economics and repeatability of this same mechanism; Paper I establishes the source-backed identity and resonance foundations.

## 3. Architecture: computation over descriptions

*Framework cross-reference: [SDF §9 — Combinatrix](../methods/retrieval.md#combinatrix--composable-retrieval-and-computation).*

### 3.1 Common identity, multiple computations

In [*Beyond the Context Window*, §2](paper.md#2-knowledge-context-and-the-three-positions-ekc04), the same knowledge identity could be reached through different positions. Here we extend that idea: the value of a common identity is not only that different methods can find it, but that their computations can be combined to discover something neither method would reveal alone.

No single retrieval method is universally superior. Preserve the useful capability of each existing method over the common knowledge representation rather than discarding it because another method answered the immediate question. Choosing a particular search method or introducing a presumptive scope also determines what it may overlook. Discover across complementary available perspectives within authorized boundaries; bound the evidence returned to what the consumer can use, retain access to additional evidence and continuation, and distinguish a bounded return from an unnecessarily bounded opportunity for discovery. This is the retrieval counterpart of [Paper III, §1.2](paper-3.md#12-architecture-realization-and-allocation): compose capabilities around the nature of the work, not the work around a fixed composition.

**How the positions graduated.** The change was driven by questions that the original three perspectives could not reliably answer on their own. These are dated milestones in the research, not claims that all six perspectives were fully implemented together on those dates.

| Milestone | Access perspective | Why preserve it? |
|---|---|---|
| [November 11](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/1159be9bc2e3317e3c2ac91628be1563694f3c5e) | Location, Proximity (Vector), Relation (Graph) | Find the original passage, find similar knowledge and follow its connections without losing its identity. |
| [November 15](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/14aeb071a8de61a5fc4450d69228b45b2293fa22) | Resonance | A lesson from a prior task may be consequential to the present task even when its vocabulary and immediate subject differ. Find applicable experience, not merely similar content. Paper I §2.4 left its classification and validation open. |
| [December 3](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/d58e272f) | Temporal | Find what changed, when a proposition held, and whether it recurred. A recent result is not necessarily more relevant. The [executed temporal pilot](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/d1ff2d2ddcca23af8fb4ba80166efa15348e4a8b) computed over existing source histories; it did not require another obligatory record or index. |
| Present in the original FTS5 experiment; [December 18 recovery record](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/71de7c8980192ddaeb6ade5e00c653915ae39625) | Lexical (independently usable) | Exact names, words, identifiers or commands can be decisive even when vector similarity or graph relationships do not rank the evidence highly. Preserve literal access rather than treating it as interchangeable with semantic proximity. The later native whole-word access resolves to the same KP. |

```text
Original positions             Additional perspectives recognized
Location  (where?)             Resonance (what experience applies?)
Proximity (similar to what?)   Temporal  (when / what changed?)
Relation  (connected to what?) Lexical   (what is literally present?)
             \                         /
              +-- same knowledge identity --+
```

Adding Resonance and Temporal to the three original dimensions yields five; distinguishing Lexical from Proximity yields six separately named access perspectives. The distinction between a knowledge description, a retrieval method operating on that description and a mandatory stored field matters: these counts are not competing requirements for six compulsory fields, and they are not the five forms of value in §2. In particular, the original lexical capability predates its later independent treatment; the first formal introduction of a dedicated lexical field is not established by the cited artifacts.

**The vector representation graduated too.** Paper I §2.2 used a deterministic 512-dimensional lexical hash because a semantic encoder was unavailable. The [December 2 engineering experiment](ladybug/TOUCH1-DISCOVERY-CANDIDATE.md) compared a 512-dimensional weighted lexical feature hash with actual 256-dimensional Model2Vec semantic embeddings. On 65 selected lifecycle lines, a paraphrased question about discovering facts before background processing completed ranked the authoritative Touch 0 passage first in the semantic space and a different passage first in the hashed space. Warm median encoder-only times were 3.51 ms and 35.33 ms respectively; these are not end-to-end retrieval or recall measurements. Section 4 subsequently explores one 512-component sketch versus three independent 170-component sketches. By December 26, [the architecture recorded three distinct compatible spaces](https://github.com/l00p3rl00p/quatrus-scratchpad/blob/998363fa8b7f333a48bb9cc9999d1e365a90aff3/experiments/omnigraph-installation/ARCHITECTURE.md): 256-dimensional Model2Vec, 512-dimensional lexical hashing and a 768-dimensional Nomic provider space. This is evidence for retaining complementary representations under one identity, not a documented linear 256-to-512 semantic upgrade or evidence that wider vectors are always better.

Let an admitted knowledge position be represented abstractly by

```text
K = (identity, source and version, coordinate/evidence,
     available position, relation, proximity, literal, temporal and experience descriptions)
```

This notation is an abstract research view, not a new wire schema. Use the actual [common-record contract](../contracts/common-record.md). A position may have only a subset of supported descriptions. Its source-backed identity and evidence do not depend on possessing every optional representation.

A mathematical operation can act on an authorized working set of identities, their available descriptions, an inquiry and a declared method profile. Outputs may include selected identities, rankings, distances, sets, graph paths, grouped evidence, derived measures or bounded temporary structures. Another operation can consume those outputs.

```text
Authorized sources
       |
Native parse / emit --> source-backed KP admission (Touch 0)
                                |
                       optional deterministic
                       access enrichment (Touch 1)
                                |
                     Canonical knowledge identities
                                ^
                                | evidence, positions, relations, proximity
                                v
              independently usable mathematical operations
              (native engine, adapter, library or caller)
                                ^
                                | composable working sets and results
                                v
                      Human / application / intelligence
                        inquiry, judgment, application
```

**Figure 1.** The same knowledge can be addressed and used by different computations. A consumer may select and compose the operations that the work requires. This is a logical architectural view, not an additional obligatory process, database or service. Native emission and writing remain distinct from retrieval and interpretation. A query can invoke mathematics as soon as its needed data is available. Determinism is a property of a computation, not an instruction to execute it only at ingestion.

A derived score is not a fact about the subject, and a graph edge inferred from similarity is not an observed relationship. Use source evidence and distinguish discovery, hypothesis, validation and accepted enrichment. Missing or unevaluated values are distinct from observed zero scores. Keep provenance and method configuration with outputs so a result can be verified, refined or rejected.

### 3.2 Where mathematics executes

| Logical responsibility | Example computation | Execution placement |
|---|---|---|
| Native extraction/emission | Native hierarchy, observed structural metadata | Existing native parser and emitter; no speculative query interpretation. |
| Touch 0 | Deterministic admission and preservation of supplied descriptions | Native KP writer; immediately usable. |
| Touch 1 | Optional reusable encodings, derived structure and access values | Native deterministic enricher, using compatible profiles and useful native capabilities. |
| Retrieval | Similarity, traversal, ranking, exact rescoring, fusion, set operations | Native engine where available; otherwise an authorized adapter, application library or caller. |
| Working knowledge | Cluster analysis, candidate comparison, diversity, temporary graphs, computation across authorized knowledge collections | Native query or temporary application computation, with no mutation required. |
| Touch 2/3 | Optional retention of an evidence-qualified new discovery | Existing intelligence enrichment phase; by-product, never the objective of inquiry. |
| Maintenance | Source currency and dependent derived access refresh | Native maintainer; not another enrichment touch. |

There is no prescribed sequence of mathematical methods. Neither Touch 1 nor a particular proximity representation is a prerequisite for available Touch 0 access. A computation can be exact or approximate, transient or backed by an economical derived representation. A computational result that is useful once need not increase database size forever.

Architectural readiness does not require computational completion at admission. Actual encounters can select useful missing deterministic access for immediate or background computation; reuse valid results on subsequent encounters. Native corpus computation and transient computation over acquired working knowledge complement one another. Neither requires a second persistent store or indiscriminate whole-corpus enrichment. The schema should establish architectural readiness while not interfering in future immediate computational readiness. The [SDF lifecycle](../core/lifecycle.md) defines the distinct authorization, touch and maintenance boundaries.

Touch 2 and Touch 3 are treated as one opportunistic intelligence phase. Sustained intellectual work may naturally produce some observations worth retaining, or none. No time trigger, mandatory discovery count or automatic promotion of computed associations is proposed.

### 3.3 Portability and access

Graph, relational, vector, document, file and in-memory storage are illustrative physical arrangements, not mandatory target classifications. A graph engine may execute a traversal and vector distance natively; a relational engine may execute joins, aggregates and distances; a file-based application may use sparse arrays and graph libraries. The mathematical meaning of an operation is independent of the physical place where it runs.

The existing [SDF](../SDF/README.md) distinguishes framework contracts from native implementation and requires preservation of native capabilities. The existing [retrieval](../methods/retrieval.md), [proximity](../methods/proximity.md) and [MCP](../contracts/mcp-operations.md) specifications already support aspects of this view.

The proposed extension for a future SDF version is to make composable computation explicit. Advertise actual supported operations and compatible profiles; expose them through existing retrieval, capability and working-set interfaces where appropriate, with directly usable structured inputs and outputs for non-LLM consumers. No new tool is necessary merely because another formula is implemented. No identical library, language or engine is required across targets. Portable behavior, evidence resolution, parameter meaning, coverage, and justified resource bounds are the contract.

A native operation or caller-side algorithm must not be represented as an available production feature until it is actually exposed and verified on that implementation.

## 4. Four candidate mathematical improvements

Consider a search for an implementation requirement. A relevant passage, an earlier question repeating the same words, and a badge containing those words may all be close under a lexical representation. The distance is a legitimate computed value; the three passages are not therefore equally useful. A consumer can compare the candidates, inspect their evidence, remove repeated material from its working set, or follow a relationship to the implementation itself. The underlying knowledge does not need to be rewritten for any of these operations.

The following interventions explore an enabling mechanism: composing ordinary retrieval mathematics to broaden the evidence available for applied intelligence. They are examples, not a canonical list or mandatory pipeline; improved ranking is neither the paper's objective nor evidence of intuition by itself.

### A. Multiple feature-hash sketches with a median estimator

A signed feature hash maps token counts into a bounded vector by adding each count with a deterministic sign into its assigned bucket. Collisions can introduce spurious similarity. CountSketch research [2] motivates comparing independently seeded sketches and using a median estimator to reduce sensitivity to exceptional collision errors.

The pilot compared one 512-dimensional signed SHA-256 feature hash with three independently salted 170-dimensional sketches. Its experimental score was the median of the three individual sketch cosine similarities. This is inspired by, but not mathematically identical to, the paper's inner-product estimator; the published variance bounds are not claimed for this experimental normalized-cosine score. Both alternatives represent lexical features, not learned semantic meaning. Their raw dimensional totals (512 versus 510) are comparable, but actual storage, index overhead, CPU cost and search latency require measurement.

Reusable encodings may belong at Touch 1 if justified; the corresponding comparison is a retrieval-time operation. Declare the encoder profile, input, seeds, dimensions, numeric type and normalization, and compare only compatible representations.

### B. Exact candidate rescoring

For a non-zero sparse query count vector q and candidate count vector x, exact lexical cosine is the dot product q·x divided by the product of the two vector norms. Recompute it from the selected candidate's verified input when an approximate lexical hash yields a lead.

This removes approximation error for that representation within the candidate set; it does not establish semantic relevance, source truth or completeness outside that set. Do not use exact lexical similarity to veto evidence independently discovered through graph, semantic or other methods. Use original evidence and distinguish a failed score computation from negative evidence.

### C. Score-aware fusion

Pure rank fusion discards differences in score magnitude. In the current research comparison, reciprocal ranking assigns contributions of 1/r to method ranks r beginning at one. A weak single-method result can therefore appear strong merely because it ranks first on that method.

The pilot compares it with a fixed convex combination, 0.5 times the normalized ranked text score plus 0.5 times the positive vector score. Bruch, Gai and Ingber [3] provide relevant empirical analysis of convex combination and reciprocal rank fusion. Their findings motivate experimentation, not an assumption that the same result applies to JITK or that equal weights are optimal.

Retain underlying contributions separately so missing methods, weak signals and disagreement remain interpretable. Do not present a fused score as a probability of truth. Weights and scales depend on the methods and use case.

### D. Diversity and redundancy

Multiple positions can point to identical or overlapping evidence. Repeating a badge, reference, paragraph or citation is not independent corroboration. An investigator may want a diverse presentation or may specifically need all occurrences.

The pilot groups by exact trimmed passage text and returns the highest-ranked occurrence in each group for the diversity view. It does not collapse the actual source records. In a portable implementation retain group membership, distinct canonical identities, versions, spans and source authority; provide a way to recover all supporting positions. Text equality does not by itself establish identical meaning, provenance or authority.

Different selection or diversity measures can serve different purposes. Preserve unusual but grounded leads rather than equating low popularity, weak proximity or an uncommon relationship with uselessness. Diversity is a temporary selection/analysis operation, not persistent deletion.

## 5. Exploratory experiment: combinations, diminishing returns and different outcomes

### 5.1 Actual method and scope

On December 3, 2026, a live JITK hybrid query for "AST code graph deterministic relations calls imports semantic edge evidence" returned many repeated PyPI badges. In a read-only repeat, 14 of the 20 returned positions were badge positions, and lexical and token-overlap channels made no contribution. This motivated the experiment, not a claim that all searches exhibit the failure.

A local Python replay used a frozen pool of 182 verified evidence passages across 63 sources, assembled from native hybrid retrieval for the queries below and additional passages within an already resolved, relevant original research note. The additional paragraphs are derived test passages, not newly admitted canonical KPs. Unresolved evidence was excluded rather than substituted. The experiment operated on an explicit evidence working set; it was not a full-corpus production search, and no database or release was modified.

The question was whether the same evidence could yield more useful working knowledge through different combinations of existing mathematical operations. The controlled element was the shared pool and evaluation procedure, not a comparison between production search engines.

The three inquiries were:

1. AST code graph deterministic relations calls imports semantic edge evidence.
2. What happens to dependent knowledge when the original source changes?
3. Wildcard node tree sitter query matches any named node.

The local baseline approximates, rather than exactly reproduces, native retrieval. For reproducibility of the calculation, case-folding in the pilot was Python lowercasing followed by word-token extraction with the regular expression `\w+`. The vector input was source key plus passage text; the ranked channel used passage text alone. Each token's SHA-256 digest determined a bucket using its first four bytes interpreted big-endian and a sign bit from the fifth byte. The alternative sketches prefixed each token with one of `countsketch:0:`, `countsketch:1:`, `countsketch:2:`. Ranked text scoring summed, over matching distinct query terms t, (1 + ln(1 + term frequency)) × (1 + ln((N+1)/(1+document frequency))). N was the number of passages. Both channels supplied up to 40 candidates; exact rescoring, when enabled, operated on the selected vector shortlist. Non-positive method contributions were omitted. For score fusion, ranked scores were divided by the maximum selected ranked score; positive vector cosine retained its natural scale. Rank fusion used reciprocal rank without an offset. Ties used fixed passage ordering. The final limit was 20 per inquiry.

Each passage received an investigator judgment: 2 for direct evidence, 1 for adjacent useful evidence, 0 for unrelated material or mere query echo. These are assistant-assigned exploratory judgments, not independent human ground truth. The custom group-aware nDCG@10 gave repeated exact text no additional gain, using gain 2^grade − 1 and logarithmic rank discount against the ideal distinct-group ordering within the pool. Distinct useful and direct counts are per inquiry then summed. A badge diagnostic counted short passages matching a PyPI badge pattern. It was not a generalized noise detector. The original code and working inputs were run in the research session; the private evidence pool is not published here, so the reported replay is not yet an independently reproducible public benchmark.

### 5.2 Results

All 16 combinations were evaluated. A, B, C and D refer to the four interventions in Section 4. Each configuration uses the same pool, queries, grades and limits.

| Methods enabled | Mean group-aware nDCG@10 | Distinct direct | Distinct useful | Badge hits | Repeated text |
|---|---:|---:|---:|---:|---:|
| None | 0.4637 | 6 | 20 | 4 | 6 |
| D | 0.4645 | 7 | 23 | 1 | 0 |
| C | 0.4857 | 7 | 23 | 1 | 7 |
| C+D | 0.4866 | 7 | 25 | 1 | 0 |
| B | 0.5075 | 7 | 22 | 1 | 4 |
| B+D | 0.5091 | 7 | 24 | 1 | 0 |
| B+C | 0.4834 | 7 | 22 | 1 | 8 |
| B+C+D | 0.4843 | 7 | 24 | 1 | 0 |
| A | 0.5279 | 7 | 20 | 1 | 4 |
| A+D | 0.5284 | 7 | 22 | 1 | 0 |
| A+C | 0.5042 | 7 | 23 | 1 | 8 |
| A+C+D | 0.5052 | 8 | 26 | 1 | 0 |
| A+B | 0.5285 | 7 | 22 | 1 | 5 |
| A+B+D | **0.5298** | 7 | 25 | 1 | 0 |
| A+B+C | 0.5088 | 8 | 23 | 0 | 9 |
| A+B+C+D | 0.5098 | **8** | **26** | **0** | **0** |

The combined methods yielded 30% more distinct useful passages and approximately 9.9% higher mean nDCG@10 relative to the local baseline. But A+B+D achieved the highest ranking score, not the full four-method combination. A+C+D yielded as many distinct useful passages as all four, with one badge result remaining. These are descriptive results, not statistically established superiority or significance.

**Illustrative sufficient-retrieval proposition (80% assumption).** Suppose each of six discovery methods — location, temporal graph, proximity, graph, resonance and lexical — has an 80% probability of including the needed evidence in its first five results. If the success events were independent, the probability that at least one succeeds would be 1 − (1 − 0.8)^6 = 99.9936%; for two methods it would be 96%, for three 99.2%, for four 99.84%, and for five 99.968%. This is a hypothetical probability calculation, not an observed JITK hit rate, a Pareto claim, an acceptance threshold, or a prescribed result limit. The real methods may have correlated errors, so measure overlap and conditional contributions rather than infer independence. The point is that useful individual retrieval need not be perfected before composition becomes valuable.

```text
Method             Illustrative top-five evidence
Location           A  B  C  D  E
Temporal graph     A  F  G  H  I
Proximity          A  C  J  K  L
Graph              A  M  N  O  P
Resonance          A  Q  R  S  T
Lexical            A  B  C  U  V

Convergence: A       Divergence: B through V
```

**Conceptual illustration — Convergent answers, divergent discoveries.** All six hypothetical methods locate A; their combined output contains 21 other distinct identities, not necessarily 21 useful results. Their relevance and contribution must be assessed in context. Convergence can support the immediate answer when the evidence adds independent support; divergence gives the intelligence an opportunity for expanded, generative, transferable and ephemeral value. The objective is not six mandatory searches, thirty returned items or higher confidence from duplicate evidence.

The actual results above distinguish those outcomes: the baseline yielded six direct and twenty distinct useful passages, A+B+D yielded seven and twenty-five, and all four yielded eight and twenty-six. [Paper III, §7.1](paper-3.md#71-exploratory-experiment-when-a-different-operation-may-be-useful) reanalyzes the configurations as thirty-two paired additions: twenty-two increased distinct useful evidence, three reduced it and seven tied. These are measured differences in the particular fixture, not six-method top-five probabilities or proof that every added result will generate insight.

Independent information retrieval research established this phenomenon decades earlier. Katzer et al. (1983) [15] had four experienced searchers each investigate 52 questions in a psychology database using four representations: controlled descriptors, abstract words, title words and indexer-selected phrases. Traditional performance measures differed comparatively little, yet relevant-result overlaps were low. Their Table 4 shows how adding each representation increased the accumulated relevant evidence:

```text
Representation added          Cumulative relevant documents
Controlled descriptors            871
+ Abstract words                1,302  (+431)
+ Title words                   1,489  (+187)
+ Indexer-selected phrases      1,615  (+126)
```

**Empirical illustration — Complementary discovery in Katzer et al. (1983), Table 4.** Counts are the study's cumulative retrieved relevant documents across its questions, not total corpus recall. The best initial representation still left substantial useful evidence for the others to find. The paper was recognized in SIGIR's [2017 Test of Time special issue](https://sigir.org/forum/issues/july-special-issue-2017/).

Pao and Worthen (1989) [16] compared term-based and citation-based retrieval on a common database, using subject-expert relevance judgments. The methods retrieved different relevant sets. Pao's subsequent field study (1993) [17] replicated the central result in health-sciences library searches: citation searching increased recall by an average of 24% over conventional subject retrieval, while records found through both MEDLINE and SCISEARCH had substantially greater relevance odds. This directly supports complementary discovery and useful convergence; the five forms of knowledge value extend the question from retrieving relevant documents to what an intelligence can accomplish with them.

| Inquiry | Baseline nDCG@10 | All four | A+B+D |
|---|---:|---:|---:|
| AST | 0.1444 | 0.3101 | 0.3193 |
| Source change | **0.4602** | 0.4275 | 0.4483 |
| Parser wildcard | 0.7865 | 0.7917 | **0.8217** |

A vector-only diagnostic on the AST query also found 12 badge hits for the single sketch and one for the median-of-three sketch, among their top 20. Exact full-pool cosine yielded one badge hit. This supports the possibility of reducing accidental lexical overlap from hashing, while showing that collision removal alone is not a universal relevance solution.

The AST ranking still placed passages repeating the wording of the earlier failed query above substantive AST evidence. This is an important counterexample: mathematically correct textual similarity may be intellectually unhelpful. The source-change question also ranked better under the baseline than the combined interventions. Thus mathematical improvement cannot be evaluated by one aggregate metric, by more methods, or by stronger scores alone.

The contrast is more useful than a single winning score. The baseline performs best on the source-change inquiry, while the AST inquiry benefits from the selected interventions. Across the pool, the configuration with the highest ranking score is not the configuration with the fewest badge results. What constitutes a better result depends on what the intelligence is trying to accomplish.

### 5.3 Interpretation and limitations

The exercise supports feasibility of independently composing different computations over existing evidence. It suggests non-additive interaction, diminishing returns and query-specific trade-offs; it does not prove these interventions improve native JITK generally. The sample is small, selected through prior retrieval, augmented with relevant passages, and judged by the same assistant involved in the investigation. Recall outside the pool is unknown. Two unresolved source results were not evaluated. The selection and judgment procedure may favor the tested queries and methods. No independent benchmark, production latency, disk amplification, network cost, semantic recall or comparative product result follows from it.

A useful next experiment would repeat the factorial approach across held-out realistic inquiries and multiple approved storage targets, independently assess judgments and actual work outcomes, include cases with lexical retrieval disabled and cases requiring transfer between fields, measure speed and resource use, and test whether unexpected useful leads survive. Stop when marginal benefit no longer justifies its cost for the actual work; do not make a fixed numeric score or method count the objective.

## 6. Practical value: checking work against a mission

### 6.1 The question is about application

A different observation came from a repository alignment exercise. The human did not ask the agent to prevent all future drift, enforce a new mission, or redesign the application. The intent was to use knowledge already available to check the current implementation against the current mission and roadmap, identify discrepancies, and establish a practical path to the current user outcomes.

The supplied instruction asked the agent to establish a dedicated domain for the repository, select other relevant domains for support, inventory code and documentation against the mission, distinguish what was aligned, missing, incorrect or unnecessary, and prepare an alignment plan. It distinguished the eventual mission from the current roadmap: deliver the current promised outcomes, not everything the product might eventually become.

An important aspect of this test was not simply whether the agent recalled its own earlier engineering decisions. It was whether it recognized which external knowledge could help it do the work.

### 6.2 Observed cross-domain selection and application

The agent's resulting report identified three applied knowledge collections:

| Collection | Reported contribution |
|---|---|
| Dedicated repository knowledge | Current requirements, source code, architecture, tests and evidence from a specific repository revision. |
| JITK engineering knowledge | A mission-aware intellectual partnership lesson: respect settled decisions while investigating actual discrepancies. |
| Release-assurance knowledge | Adapted engineering and verification practices supporting planned implementation and acceptance. |

It also examined a separate collection containing a technology it judged insufficiently relevant to justify bringing it into this application. This is useful evidence of selection at the point of use, rather than a rule that all available knowledge must be loaded or applied.

The report identified the distinction between implemented interfaces and completed user outcomes and proposed bounded work packages against the current roadmap. It reported no changes to the application at that stage. Runtime acceptance and deployed configuration remained unverified; some sources had not been admitted or refreshed successfully. The human subsequently reported using this approach to direct repairs of another off-mission implementation, with the intelligence recognizing the problem. That subsequent work was ongoing when reported; its completed repairs and acceptance have not independently been verified here.

The reported decision and plan constitute evidence of an applied workflow worth further testing, not an independent demonstration that JITK caused a better outcome than an unaided agent would achieve. Nor does it prove an entire application was autonomously repaired.

The reported case can be read as three contributions to the same investigation rather than three mandatory stages: evidence about the application, prior knowledge about the mission, and engineering knowledge that can help correct a discrepancy. The ability to recognize when each is useful is the subject of the research. Merely providing all three collections to a model would not establish that ability.

### 6.3 Computational contribution and judgment

The mission is an evidence-backed comparison boundary, not a filter forbidding inquiry outside the mission. Implementation, tests, requirements and decisions can be located and related using available descriptions. Deterministic computation can, where supported, compare sets of requirements or functions, find existing call chains, expose incomplete edges, and produce compact working sets. This can be done without asking an LLM to inspect each record individually. An unresolved path is not necessarily an error, and a located path does not prove runtime behavior. The consumer interprets what is missing, intended, irrelevant or genuinely divergent.

The resulting work might proceed from inspection, to a plan, to authorized changes, to operational verification and comparison with the mission. That is an illustrative workflow, not a prescribed search sequence or an automated permission to edit. The mission and roadmap remain human-controlled authority. Reviews and runtime checks must verify the actual implementation and user outcomes.

In this example, cross-domain selection means drawing on separately managed knowledge collections. Knowledge from one collection can change what the consumer can do in another while the collections remain separate and the original sources stay in place. Apply access restrictions independently, retain the identity and source of each contribution, and avoid loading unrelated knowledge because it happens to be available.

In this case the key research question is: can an intelligence recognize and apply a previously established lesson or method, at the moment when it can improve work, without the human having to repeat it or manually insert that method into the instruction? That is the difference between a stored lesson and a lesson applied.

### 6.4 When an investigative capability becomes an application capability

The purpose for which knowledge or an algorithm was originally developed need not determine what it can accomplish in a new context.

In a subsequent repository-alignment exercise, an intelligence used two existing temporal research modules to investigate how a project's implementation evolved. The human introduced the modules and invited investigation of whether their temporal capability might also be useful **inside the application being developed**. The intelligence's work then identified a plausible correspondence grounded in the code: the same changing relationships that made software history intelligible could make the application's own long-lived records intelligible. A method for tracing the work became a candidate method for improving the thing being worked on.

The intelligence retrieved and resolved existing knowledge positions, explored recorded relationships and used a bounded working set. It verified original source content and ancestry, then imported the general research functions into a temporary workspace. Across five sampled revisions and six source files, graph differencing and source-delta analysis showed that a sharing constraint had been corrected in one interface before the connected interfaces adopted it. The later revision retained those corrections. A separate time-dependent relationship rule remained unchanged across all five sampled revisions, although it confused the date of a referenced object with the date of the actual experience. The recurrence computation found no evidenced interruption in that rule; the sampled ancestry graph had one path, and recorded intellectual-lineage coverage was insufficient for a broader main-path claim. These are bounded source observations, not a runtime demonstration or evidence that missing relationships never existed.

The new application insight was to treat time as a property of relationships and events, not just as a chronological list or an attribute of referenced objects. Separate event time, recording time, subject history, and the validity of an applicable authorization. The resulting proposed design could support rediscovery and evolving connections while respecting access restrictions; it could also correct the observed conflation of different time dimensions. The proposal applies a demonstrated mathematical capability to a different structure of events and relationships in another field. The application-specific mapping, live behavior and implementation remain unverified.

**Why this matters for JITK.** Immediate knowledge helped trace the work; expanded knowledge exposed a cross-component dependency and a surviving mismatch; ephemeral computation organized evidence; generative knowledge revealed a new design question; transferable knowledge suggested a different use for the same capability. They interacted in the course of ordinary work, rather than being prescribed stages. Experience is valuable not only as a remembered answer, but because it can inform recognition of a governing relationship in a different problem. Intuition is the moment of noticing that the method already in use might solve something else. Insight is the useful, testable connection that follows.

The human prompted the transfer in this observed case. It therefore does not demonstrate spontaneous LLM discovery.

```text
Observed investigation             Proposed application
Software revisions                 Application records
       |                                  |
       v                                  v
 changing dependencies             changing relationships
       |                                  |
       +-- temporal graph differencing --+
                                 |
                     test domain assumptions
```

**Conceptual illustration — One capability, two applications.** The research case established the investigative use and identified the application opportunity; the application itself was not implemented or validated. The research goal is broader: an intelligence may itself recognize such a possibility during the work, including when the human has not explicitly requested that application. Evaluate whether it notices and tests the relevant correspondence, not who supplied the initial knowledge or whether the capability was created for this use. Human initiation does not diminish the value of the transfer; it limits the autonomy claim that the evidence supports.

The question is not only “what was this knowledge meant to do?” but “what can this knowledge enable here?” This is exaptation through structural correspondence, not permission to force a fashionable technique into every problem. A promising possibility must be tested against the assumptions of the new field and the mission, evidence, cost and authorization of the proposed use. There is no obligation to seek a transfer at every step. No application change, new persistent KP, or native temporal capability was required for this investigation. See the [bounded temporal research case](A2A-PAPER-II-TEMPORAL-IMPLEMENTATION.md#10-cross-domain-exaptation-from-investigation-to-application).

A related engineering case suggests that what is transferable may be an operation, not merely a conclusion. The December 3 [release-assurance evidence](https://github.com/l00p3rl00p/quatrus-scratchpad/blob/0b33bac459a7ac2805ea1154a069f3432cf1df96/jitk/release-assurance/EVIDENCE.md) records the use of actual source bodies recovered from JITK as inputs to existing search and code-relationship applications. A subsequent clean-copy execution composed source packets, search, call-graph operations, regression checks and a lessons executor without requiring an LLM between the applications. Independent runtime review found defects and prompted corrections and retests. The useful connection was between the information one operation could supply and the input another operation could use. It was not necessary to move the knowledge into a new authoritative representation or ask a model to reinterpret it at each boundary.

The distinction extends the application example above: intelligence may use knowledge to answer a question, recognize that an existing capability can be applied elsewhere, or recognize that several capabilities can accomplish something together. The composition itself may then become reusable. The evidence establishes a bounded composition and its reported execution, not that the intelligence independently conceived the composition, that it works for every source, or that it saved a measured number of model tokens. The further insight is that experience may inform recognition of useful input–output relationships across fields, including where no further model inference is needed.

## 7. Evaluation: measure the work, not just retrieval

Gick and Holyoak (1983) [13, Experiment 4] compared stories including a fictional oil-well fire addressed with multiple hoses and a fire-fighting story using a bucket brigade. Participants who compared two relevant examples could abstract the convergence principle and apply it to the unrelated radiation problem; the quality of the abstraction predicted transfer. In Experiment 6, providing a diagram with two analogs increased initial solution frequency from 37% to 57% and total solution frequency from 79% to 92%. The added value was not simply two more facts about fires: the comparison could reveal a relationship useful in a different domain. This provides specific precedent for evaluating generative and transferable value together, while whether JITK enables those outcomes remains an empirical question.

```text
Oil-well fire             Bucket brigade
  multiple hoses            multiple buckets
           \                 /
            \               /
             Common relationship
           contributions combine
                at one target
                    |
                    v
             Radiation problem
           (hypothetical lab task)
```

**Conceptual illustration — A relationship emerges from comparison.** Simplified illustration of the analogical relationship studied by Gick and Holyoak [13], not medical guidance.

A knowledge system can return many accurate hits while providing little practical benefit. It can return a single useful passage that changes how an intelligence approaches a problem. Evaluate computation as an enabling mechanism, and applied intelligence as the outcome. Distinguish human-directed transfer, independent selection of a known method, and independently recognized nonconventional application. For the latter, record the task and prior experience available to the intelligence, whether the human supplied the correspondence, the proposed governing relationship, the actual test and outcome, and a plausible conventional-use alternative. Novelty for its own sake, memorized instructions, increased tool calls, and invalid analogies are not success. An independently recognized opportunity that fails a test is evidence about recognition, not successful application.

| Dimension | Observable checks |
|---|---|
| Immediate utility | Correct, source-supported answer or completed current task; discrepancies actually found and corrected when authorized. |
| Expanded understanding | Relevant dependencies, constraints, contradictions and surrounding facts identified; useful evidence the initial query did not express. |
| Generative/transferable utility | Subsequent useful questions, verified cross-field transfer, or reused methods that changed a decision or action. |
| Ephemeral utility | Work accomplished with bounded temporary sets, calculations or graphs; no requirement to persist the intermediate analysis. |
| Evidence integrity | Original source/version/span verified; repeated evidence not counted as independent support; hypotheses and unresolved paths marked. |
| Mission alignment | Current intended user outcomes mapped to implementation and acceptance evidence; scope not silently expanded. |
| Economics | Time to usable knowledge, query and compute latency, CPU/RSS, persistent and peak disk growth, context/evidence bytes actually consumed, and measured or explicitly estimated token and human-effort costs. |
| Consumer agency | A human, application or agent can choose methods, trace results, change investigative direction and use an alternate compatible environment. |

A further controlled comparison should distinguish ordinary model application, JITK access without deliberate cross-field elicitation, and JITK with the proposed elicitation method. Measure useful transfers, invalid associations, missed opportunities, accepted outcomes and the cost of the inquiry itself. This separates the proposed method from retrieval access and ordinary spontaneous reasoning; it has not yet been executed.

For the mission-alignment research, compare matched repository snapshots and identical current objectives under controlled conditions: an agent using conventional source inspection; an agent using repository KPs; and an agent additionally able to select relevant cross-field knowledge and compose supported computations. Randomize or counterbalance tasks; control model, permission, available time and evaluation conditions; separate observed behavior from claims in agent reports. Have independent reviewers grade evidence, actual changes and acceptance outcomes. Measure whether methods deliver the work, including false findings, unnecessary changes, missed defects, reduced re-reading and useful discoveries that were not originally asked for. Compare context volume to explicit alternative source-reading assumptions rather than claiming savings from unavailable telemetry.

Mathematical retrieval experiments should include configurations that add, remove or combine methods, not just a favored hybrid. Count effective contributions and noise, not prescribed method quotas. Preserve access to unfiltered evidence and compare the cost of optional representations against demonstrated value. Use different question types, independently judged held-out examples and repeatable evidence snapshots. No single metric captures all five forms of value, and no observed similarity, path, rank or resonance establishes truth.

### 7.1 Research experiment: reconstructing the evolution of understanding

Temporal intelligence is not merely a date filter. The research question is whether a consumer can reconstruct how an idea developed, branched, encountered contrary evidence, was abandoned, reappeared or transferred into a different problem. Time provides ordering and validity constraints; it does not itself explain an intellectual change or make older knowledge inferior. A return to an earlier idea is not a reversal of time.

Temporal graphs describe changing relationships; graph differencing describes changes between states; provenance connects an observation to the evidence and activities from which it arose. Main path analysis provides a particularly relevant precedent: Hummon and Doreian [5] reconstructed important pathways through the citation network of DNA theory. W3C PROV [6] distinguishes derivation, revision and invalidation; issue-based argumentation [7] distinguishes competing positions, arguments and resolutions. Research on semantic change [8] motivates comparing differently worded or evolving concepts, without equating proximity with intellectual influence. The OpenAI Cookbook's Temporal Agents example [9] provides a complementary agent-directed, multi-hop temporal knowledge-graph retrieval precedent, including hypothesis-oriented planning and evidence aggregation; it is an engineering reference, not validation of JITK or evidence about ChatGPT's internal conversation retrieval. These are research precedents, not adopted schemas or dependencies.

**Hypothesis.** Combining existing source-backed positions with deterministic graph comparison and path analysis can help a consumer reconstruct intellectual evolution more accurately, economically or expansively than a chronological list alone. The useful result may be a small evidence-backed map of branches, reversals, unresolved alternatives and rediscoveries, rather than a single timeline or a permanently stored graph.

**Existing capability and limits.** In a preliminary read-only exercise, six dated AgentFixes references already contained in a resolved JITK source were ordered and three selected by a date range without admitting new KPs. A caller-side comparison on 30 actual repository commits and 29 parent edges found identical time-bounded reachability for breadth-first search and chronological edge traversal; at the final cutoff they examined 18 and 29 edges respectively. This is a bounded example, not a latency or semantic-evolution benchmark. A related native traversal from the AgentFixes research source position found 538 containment relationships but no returned derivation/support/contradiction/dependency/supersession edges under the chosen bounds and filters. That is evidence of a gap in the selected neighborhood, not proof that the whole domain lacks such relationships. Explicit, historically tested dependency invalidation in the earlier Python library is not proof of identical behavior in the current native implementation.

A further exact-text comparison examined three successive versions of the research-branch roadmap ([351565c](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/351565c8907f3ab078b363dfa805c934c3ff9280/knowledge-positions/ROADMAP.md), [d58e272f](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d58e272f/knowledge-positions/ROADMAP.md), and [d56798c8](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d56798c8/knowledge-positions/ROADMAP.md)). Exact distinct-line set differences found eight added and zero removed lines in the first transition and two added and three removed in the second. The explicit temporal roadmap proposal was absent, present, and then absent; selective-memory and knowledge-branching proposals remained in the final state. Temporal research subsequently appeared in this manuscript. The results demonstrate a change in documentary status, not disappearance of the underlying idea or proof of its causal history. The comparison used original Git versions outside native JITK temporal traversal; the case was already known to the investigator and is not a held-out validation.

Graph differencing can distinguish additions, removals and retained connections only when comparable states and their coverage are established. Version-qualified occurrences remain distinct; anchor or semantic correspondence is an evidence-qualified mapping rather than an identity merge. For a verified acyclic intellectual-lineage projection, main-path edge weights may be computed as the product of source-to-origin and destination-to-sink path counts using topological dynamic programming. Recurrent ideas may be identified across nonadjacent states, provided intervening absence and correspondence are established. Association cycles, sparse or missing lineage, and overlapping source passages limit what these computations can establish. Similarity and centrality do not prove influence, intent or truth.

An application of this hypothesis is mission alignment: a current mismatch may reflect a historical implementation that once satisfied its operative requirements, a deviation from a contemporaneous requirement, or insufficient evidence to establish either. Comparing contemporaneous source versions and their recorded relationships can improve the consumer's reasoning without creating a new authoritative history. The empirical question is whether these methods, independently or composed, add useful verified milestones, alternative explanations and actionable insight beyond ordinary retrieval under comparable evidence and resource budgets. The preliminary examples establish feasibility of limited operations, not a demonstrated advantage for main-path analysis, semantic recurrence or temporal mission assessment. No new persistent KP, temporal index, schema or native runtime capability is implied.

### 7.2 Exploratory case: improving an external search through composable discovery

An investigation of a previously inaccessible engineering conversation provided a different application of the same computations. An existing authorized conversation-search interface accepted natural-language requests and returned relevance-selected historical observations, sometimes dated and attributed, rather than an enumerated transcript. The investigator did not control its index, ranking, query execution or underlying data model. The objective was to recover useful prior work, not replace that search engine.

**Method.** A temporary working set was constructed from ordinary search responses, preserving each returned observation and its query provenance. SQL, Boolean, structured-filter and Cypher query expressions were tested as alternative ways of communicating search intent. Date and speaker constraints sometimes narrowed the results; contradictory predicates and nonsequential offset results showed that native SQL/Cypher execution and stable pagination could not be assumed. A direct graph-edge lookup also failed. The existing Paper II prototype's lexical scoring, signed feature hashing, median-of-three sketches, exact cosine reranking, rank/score fusion, exact-text grouping, and DAG validation were executed over caller-supplied observations. A provisional chronological projection located gaps; distinctive terms, artifact references, adjacent decisions and speaker roles supplied subsequent external queries. The graph's connections represented candidate time order, not verified message adjacency, derivation or causation.

**Observed contribution.** The replay processed 274 returned textual observations, with 174 distinct provisional timestamp/author pairs across relevant and irrelevant conversations. A topic/time-selected projection had 22 candidate groups and 20 time-order connections. The first five gap-directed external searches recovered seven previously unseen timestamp/author pairs, of which five were judged directly relevant to the target engineering conversation. Later testing revealed that distinct conversation observations can share a timestamp and author, and that differently worded summaries can refer to a common apparent occurrence; neither exact-text grouping nor timestamp/author alone establishes canonical identity.

In a subsequent, small exploratory comparison, three broad natural-language inquiries produced no new timestamp/author candidates directly relevant to the selected historical implementation interval (despite useful context elsewhere); three evidence-guided inquiries combining time, lexical anchors, semantic intent and candidate graph paths produced three such candidates. Three additional frontier-directed inquiries produced three more provisional candidates relative to the preceding search history. The latter recovered intermediate decision rationale and an implementation inconsistency that had not appeared in earlier results. The broad searches also rediscovered the investigator's own recent summary, illustrating the danger of treating recursive retrieval as independent corroboration. One cannot infer precision, recall or statistically significant superiority from these selected, nonrandomized queries. The information source's internal mechanics, completeness, original message IDs, exact wording, and underlying conversation relationships remained unverified; no canonical conversation records were admitted.

**Interpretation.** The useful capability was the composition of ordinary mathematical and investigative operations over available knowledge to improve subsequent use of an existing search capability, not a novel individual formula or a replacement search engine. The search experiment is a medium for investigating applied intelligence and overcoming standard-use assumptions, not an inquiry into search efficiency as an end in itself. The human suggested the transfer and several query-language analogies; the assistant subsequently composed and executed methods. This is evidence of human-directed exaptation and adaptive application, not proof of independently initiated intuition. Rather than asking for an unsupported next page, an investigator can prioritize unexplored anchors, query their neighborhood from varied perspectives, compare returned sets, and direct further retrieval toward useful gaps or emerging questions. This is a form of capability exaptation: the outcome of the computations becomes an input to another search system. This applies equally to a conventional lexical search, semantic retrieval service, authorized API or other source discovery tool when their actual interfaces support the relevant query intent. It need not entail an additional persistent index or a particular query language. The principle is expansive discovery, not constraining every result to an existing hypothesis.

A future evaluation should compare matched query budgets, ordinary query reformulation and combined methods using independent task judgments, validated original identities where obtainable, measured costs and checks for feedback contamination. Record useful discoveries, overlap, noise, zero contributions, unverified relationships and diminishing returns. Multiple calls are justified only by realized value; no fixed count, mandatory combination, automated unbounded probing, new persistent records or claim of exhaustive recovery follows. The existing retrieval and evidence contracts remain authoritative.

The earlier factorial experiment also suggests why the intelligence's ability to choose is as important as the availability of methods. Four methods together returned more distinct useful evidence than the local baseline, but three obtained a higher mean ranking score, and the baseline remained better on the source-change inquiry. There was no single best composition for every purpose. A related observation arises in [Paper III](paper-3.md#5-relationship-to-existing-work-and-empirical-findings): additional coordination and more prescriptive instructions did not consistently improve the outcomes of the studied agentic systems. These experiments concern different operations and are not a common benchmark. Their structural correspondence is that a component's usefulness depends on what it contributes to the composition and to the actual task. An additional method can reveal a missed relationship, repeat evidence already available, or introduce a misleading lead. An additional agent can similarly contribute a different judgment, duplicate an investigation or propagate an error.

Recognition of useful alternatives therefore includes recognizing when an available method is unnecessary or when an initially promising correspondence does not hold. The task-level reanalysis in Paper III §7.1 illustrates a possible source of concept blindness: an overall score can hide a useful difference in how a method contributes to a particular task. Evidence that draws attention to a consequential pattern is a reason to examine it, not a reason to accept an explanation without testing. Repeated calculations over the same observations do not produce independent corroboration. This is not a new form of knowledge or a rule to minimize discovery. It is part of applied intelligence: select, combine, reject or revisit capabilities in light of what the work reveals. Evaluate whether the choice improved the work, including discoveries that were not anticipated at the outset.

A recent local development episode reported by the author distinguishes two failures: an initially narrow inquiry returned no answers because retrieval was defective; after correction it returned the expected answer; after the author asked the intelligence to remove its preconceptions, the inquiry recovered multiple correct findings and supported a richer review. Restoring retrieval made the wanted evidence accessible; removing presumptive restrictions widened the opportunity for discovery. The exact run and counts for this three-step episode have not been independently recovered for this manuscript update. The measured external-search comparison above and Section 5 supply separate, inspectable observations of additional useful discoveries; do not attribute their numerical results to this episode. Humans and machines alike use assumptions to focus inquiry. The concern is not the use of assumptions but their unexamined conversion into restrictions that prevent recognition of other useful knowledge.

Wason's classic experiment (1960) [19] provides a concrete precedent. Participants were given 2, 4, 6 and asked to discover the underlying rule. Testing further even numbers spaced two apart could repeatedly confirm a narrow hypothesis, while the actual rule only required three numbers in increasing order. Only six of the twenty-nine participants identified the correct rule on their first announced hypothesis. The important distinction is that evidence can be correct yet incomplete as a basis for the conclusion. In retrieval, an assumed vocabulary or domain may similarly yield correct hits while withholding evidence that could expose a wider interpretation. Wason studied human hypothesis testing, not a JITK retrieval implementation.

### 7.3 Relationship to existing work and open questions

The preceding cases use established methods for different purposes.

| Work | Relevant contribution |
|---|---|
| CountSketches and feature hashing [2] | Candidate methods for reducing sensitivity to hash collisions. |
| Hybrid retrieval fusion [3] | Alternative ways to combine rankings and scores over a common set of candidates. |
| Citation-network analysis [5] | Investigating paths of intellectual development through recorded relationships. |
| PROV-DM [6] | Distinguishing derivation, revision and invalidation. |
| Design argumentation [7] | Distinguishing competing positions and the reasoning used to assess them. |
| Diachronic word embeddings [8] | Motivating inquiry into changing meaning, without identifying similarity with influence. |
| Temporal Agents example [9] | An engineering precedent for time-qualified retrieval and hypothesis-directed investigation. |

What remains open is whether different methods improve work beyond the examples already examined, whether the consumer independently recognizes useful transfers, and what additional information and computation cost. In particular, the experiments do not establish that a successful transfer was caused by JITK rather than the model's prior knowledge or the human's direction. A future comparison must distinguish those explanations and report failed or misleading transfers alongside successful ones.

### Additional empirical application evidence — December 2026

A subsequent same-text comparison tested stock Semble and existing retrieval profiles on 35,155 byte-verified nonempty spans from a copied 196,819-record database. Across eight known-item questions Semble achieved 4/8 hit@1 and 5/8 hit@20 (3.670 ms mean warm median); Potion 8M achieved 3/8 and 4/8 (5.864 ms). The native composite replay encountered buffer exhaustion, partial vector contributions and failed BFS/DFS. These observations support investigating complementary capability selection, not adopting a universal winner. The copied text projection was not the live native hybrid corpus. See [pinned acceptance evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/6cc9ec6daf9e994c3385712c407c3ef84afd355c/knowledge-positions/research/ladybug/COMPOSITE-DISCOVERY-ACCEPTANCE.md) for the other profiles, exact scope and run references; exact snapshot availability is not established publicly. No new run was performed for this manuscript update. See the [cross-paper evidence companion](README.md#empirical-evidence-and-reproducibility--cross-paper-companion-2026-12-25).

### Interpretation of experimental outcomes

The retrieval profile comparison above is inconclusive about general method superiority; it supports only the observed differences within the eight-question fixture. Failed native hybrid execution is a failed operational test, not a disproof of mathematical composition. The cross-paper [experimental narrative and disposition](README.md#experimental-narrative-and-disposition) distinguishes supported, contradicted, ambiguous and untested propositions. Recognition and successful transfer must be evaluated independently of retrieval success.

### 7.4 Conceptual synthesis: expansive intelligence and application

The following preserves the fuller conceptual exposition formerly embedded in implementation guidance. It develops the research rationale, not additional mandatory mechanisms. The current SDF retains the operational consequences. Original wording is retained except for relative link repair; overlapping formulations document the distinction between the conceptual overview and retrieval-specific implications.

#### Conceptual overview and application

[Original exposition](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/5315ad8c8f2e8dd8474910731243e5b4928cd9a8/knowledge-positions/SDF/README.md)

**Principled exaptation through structural isomorphism:** reuse a capability outside its original purpose when the governing relationships and assumptions transfer; verify the correspondence rather than equating similar outcomes. JITK is expansive working knowledge: combine accessible capabilities to discover connections, clusters and outliers, then focus on selected evidence as needed. A KP that does not answer the immediate question may inform a later question or a new hypothesis; retain its identity in bounded task context when useful. No prescribed method, order or usage quota.

Different retrieval methods can reach the same answer while exposing different related items. These differences can expose concept blindness when they reveal a possibility we had never thought to investigate. Intuition can suggest a connection. Before applying a method in a new field, verify that its assumptions hold there.

Five forms of working knowledge can interact. **Immediate** knowledge answers the question. **Expanded** knowledge supplies context. **Generative** knowledge raises new questions. **Transferable** knowledge supports exaptation when the same relationships hold elsewhere. **Ephemeral** knowledge brings the pieces together for the task at hand. These are possible outcomes of using knowledge, with no required sequence or additional storage obligation. See [Paper I, §4](paper.md) for the underlying argument.

**Strong answers and expansive knowledge are fundamental outcomes of Knowledge Positions.** A strong answer is supported by evidence and by context that helps distinguish plausible interpretations. Context is knowledge that helps intelligence interpret the question, discriminate between plausible answers and qualify uncertainty; it is not merely additional retrieved text or a source pointer. For example, knowing that something has four wheels and moves forward admits a car, van, truck, go-kart or golf cart; knowledge of its purpose, setting or relationships can make one interpretation more likely. Beyond this immediate benefit, different retrieval methods may independently support equally strong answers while exposing different additional KPs. Those positions can reveal relationships and possibilities the intelligence would not otherwise consider, expanding its understanding and the depth of its answer. This is why composable retrieval over a common knowledge representation matters, rather than merely improving the ranking of the direct answer. See the [retrieval contract](../methods/retrieval.md#9-retrieval-and-investigative-loop) and [MCP-14 acceptance](../conformance/mcp-operational-checklist.md#evolving-knowledge-and-continuation-sdf-160).

**Capability exaptation — experience informing intuition.** What a capability was made for does not exhaust what it can do. A consumer investigating one problem may recognize that an operation it is already using can address a structurally corresponding problem in another context, including within the application under development. Enable that reuse where appropriate, validate its assumptions and outcomes, and distinguish a proposed use from a verified intervention. Human-suggested and independently recognized transfers are both valuable; do not mistake the former for evidence of the latter. See the [worked temporal case](paper-2.md#64-when-an-investigative-capability-becomes-an-application-capability) and [cross-target evaluation guidance](../SDF/IMPLEMENTATION-VERIFICATION-AND-LESSONS.md#cross-target-lesson-experience-intuition-and-capability-exaptation). This is explanatory guidance, not a new SDF operation or mandatory check.

**Combinatrix — composable retrieval and computation.** Independently callable capabilities and interchangeable algorithms may be composed into reusable outcome-directed methods, distinct from their implementation and exposure. See the [authoritative Combinatrix definition](../methods/retrieval.md#combinatrix--composable-retrieval-and-computation).

**Composition can improve the use of other search capabilities.** Existing retrieval results, temporary working sets, relational/temporal computations and evidence comparisons may inform subsequent inquiries against an independently authorized external search interface. An external query language or result format does not establish native execution, completeness, source identity or relationship truth; use actual supported controls, verify originals when available, and qualify unresolved leads. Evaluate useful new knowledge and work outcomes against the cost and noise of additional searches, not a prescribed combination or number of calls. See [Paper II's external-search exploratory case](paper-2.md#72-exploratory-case-improving-an-external-search-through-composable-discovery). This is explanatory guidance under existing retrieval and evidence requirements; no new normative requirement, runtime capability, persistence obligation or framework version is implied.

**Enrichment is a by-product of intellectual work, not its objective.** Touch 2/3 is one opportunistic intelligence-enrichment phase, not two required activities or a target to reach. An ordinary useful, evidence-qualified observation or connection may be worth retaining; it need not be remarkable. There is no minimum number, quota, schedule or required search for discoveries. The intelligence decides what constitutes a substantial work period. After a few days of intensive work, it may naturally recall one or two observations worth retaining, or none. That is an optional prompt for reflection, not a time threshold, required review, expected count, enrichment schedule or obligation to call MCP. Preserve only genuinely useful, evidence-qualified discoveries when authorized; routine work and retrieval need no enrichment. At the touch ceiling, useful growth may continue outward through another knowledge position and supported links without advancing the frozen record. Leaving temporary working understanding unrecorded, forgetting a connection and revisiting the same original material when needed are normal, not failures. Preserve qualified discoveries that have actually been accepted according to the existing lifecycle and recovery rules; do not preserve every inference or manufacture enrichment to fill a touch budget. See the [normative Touch 2/3 lifecycle](../core/lifecycle.md#native-evolution-and-ownership) and [Evolution profile](../Knowledge-Asset-Evolution-Spec-v1.6.5.md#purpose-and-content-of-ai-enrichment).

#### Retrieval-specific implications

[Original exposition](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/5315ad8c8f2e8dd8474910731243e5b4928cd9a8/knowledge-positions/methods/retrieval.md)

**Principled exaptation through structural isomorphism:** reuse a capability outside its original purpose when the governing relationships and assumptions transfer; verify the correspondence rather than equating similar outcomes. JITK is expansive working knowledge: combine accessible capabilities to discover connections, clusters and outliers, then focus on selected evidence as needed. A KP that does not answer the immediate question may inform a later question or a new hypothesis; retain its identity in bounded task context when useful. No prescribed method, order or usage quota. Evaluate both immediate evidence-supported answers and useful subsequent inquiries, including delayed value, unexpected relationships and justified enrichment. Compare representative randomized scenarios and answer/effort trade-offs where useful; do not treat graph degree, proximity, hit counts or an isolated result as proof of relevance or irrelevance. Context is bounded, not permanent memory; reuse canonical IDs to recover evidence.

JITK's true value is expansive intelligence through principled exaptation and structural isomorphism, not merely narrowing or strengthening an answer. It enables **immediate knowledge** (answers the current question), **expanded knowledge** (understands the surrounding subject), **generative knowledge** (reveals questions not previously considered), **transferable knowledge** (governing relationships enable a different use), and **ephemeral knowledge** (temporary working understanding brings order to complexity). Together these help illuminate known knowns, unknown knowns, known unknowns, unknown unknowns and concept blindness; discovery is bounded, not a guarantee of completeness. Ephemeral working knowledge is not another persisted record or a promise of permanent context.

**Intuition — the “Huh…” moment.** The five forms of working knowledge interact rather than form a prescribed sequence. Their expansive value can help intelligence recognize a promising possibility before a question or hypothesis is articulated. Structural correspondence can suggest a direction; exaptation can make it useful. Explore such emergent directions, familiar patterns and surprising outliers when valuable, even without a predetermined destination. Treat the emerging recognition as a lead, not evidence: verify it before asserting a fact or accepting enrichment. Combining two, three, four or more available methods and algorithms can increase task-specific intuition by revealing previously unrecognized connections and possibilities. Premature filtering can reduce success by excluding the evidence that would prompt a new insight; preserve useful expansive context and focus when appropriate. No combination or order is mandatory.

#### Experience and recognition of transferable capability

[Original exposition](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/5315ad8c8f2e8dd8474910731243e5b4928cd9a8/knowledge-positions/SDF/IMPLEMENTATION-VERIFICATION-AND-LESSONS.md)

**A capability is not limited to the purpose for which it was created.** While using a graph algorithm to investigate software, an intelligence may notice that the same relationship operation could solve a problem in the application it is developing. The prior use supplies experience of the operation's governing structure; intuition recognizes a possible correspondence; insight turns that possibility into a testable alternative application. This is transferable and generative knowledge working together, not merely retrieving another fact or recalling an earlier solution. It may arise from the human, the intelligence, or their interaction.

## 8. Architectural implications and current SDF boundary

The architectural principles are:

1. Operate against shared canonical identities and resolvable original evidence; preserve authorized source boundaries.
2. Expose useful native compute and documented compatible profiles. Unsupported or not-yet-evaluated capabilities must be distinguishable from successful computation.
3. Enable independent selection and composition of available methods with structured outputs usable by applications, scripts, humans and intelligences without mandatory model inference.
4. Keep read-time computation outside the touch count. Store additional deterministic descriptors only where useful, compatible, and economical. Preserve original source evidence and accepted discoveries independently of disposable projections.
5. Separate mathematical relationships, candidate scores, evidence, interpretation and authority. Keep distinct sources and occurrences recoverable under grouping or diversity.
6. Do not require all targets to support identical optional algorithms or a fixed pipeline. Specify semantics, capability reporting, correctness and observable results; exploit the target's native functions or compatible libraries.
7. Evaluate both computational behavior and realized use, including negative findings, zero contributions, uncertain coverage, cross-field transfer, reconstruction and resource costs.

The currently released native implementation and its actual advertised capabilities remain distinct from research candidates. Versioning and conformance decisions belong to the SDF, not this manuscript.

## 9. Conclusion

The purpose of describing knowledge is to enable its use. The purpose of mathematics over that description is not to establish a universally correct search method; it is to make more useful operations possible over the knowledge already accessible to the consumer.

The experiments progress from composable computations to their application in mission alignment, temporal understanding and external discovery. They show that an ordinary capability can become useful in a context other than its conventional use, while also exposing the limits of similarity, evidence coverage and human-directed transfer. The research ambition is not to make an intelligence retrieve more, but to help it recognize what it could do that neither its initial problem framing nor a prescribed tool workflow makes obvious. The five interacting forms of knowledge value support that ambition.

Deliberately eliciting and reapplying learned cross-field knowledge against changing work is a proposed means of exercising intelligence already available, not a new form of intelligence or a requirement to find a novel connection. The research proposition is that an intelligence with access to composable, source-grounded knowledge can actively recognize, challenge and test applications beyond conventional purpose, supporting intuition and becoming a more useful intellectual partner at the moment of work, without requiring every discovery to be persisted, each computation to be performed by an LLM, or each storage system to become a universal engine. This remains a proposition to be evaluated by applied outcomes, costs and independent evidence, particularly opportunities recognized without an explicit human instruction to make the transfer.

## References and research boundaries

[Shared bibliography for Papers I–III](bibliography.md).

1. Mowatt, Albert. (2026). [Just-in-Time Knowledge: Beyond the Context Window](paper.md). Working research manuscript. Foundation for the knowledge identity, positioning, lifecycle and intellectual value propositions.
2. Larsen, Kasper Green; Pagh, Rasmus; Tětek, Jakub. (2021). [CountSketches, Feature Hashing and the Median of Three](https://arxiv.org/abs/2102.02193). arXiv:2102.02193. Mathematical motivation for the multi-sketch experiment, not a claim that its proof applies unchanged to the pilot's median cosine.
3. Bruch, Sebastian; Gai, Siyu; Ingber, Amir. (2022; revised 2023). [An Analysis of Fusion Functions for Hybrid Retrieval](https://arxiv.org/abs/2210.11934). arXiv:2210.11934. DOI: [10.1145/3596512](https://doi.org/10.1145/3596512). Motivation for comparing rank and score fusion.
4. JITK [Mission](../MISSION.md), [SDF guide](../SDF/README.md), [lifecycle](../core/lifecycle.md), [retrieval and investigative loop](../methods/retrieval.md), [proximity](../methods/proximity.md), and [public MCP operations contract](../contracts/mcp-operations.md). Existing project authority for implementation boundaries, distinct from this research proposal.

5. Hummon, Norman P.; Doreian, Patrick. (1989). [Connectivity in a citation network: The development of DNA theory](https://doi.org/10.1016/0378-8733(89)90017-8). Social Networks 11(1), 39–63. Precedent for tracing intellectual pathways through recorded relationships.
6. W3C. (2013). [PROV-DM: The PROV Data Model](https://www.w3.org/TR/prov-dm/). Derivation, revision and invalidation distinctions; consulted, not adoption of a new provenance schema.
7. Fischer, Gerhard; Lemke, Andreas C.; McCall, Raymond; Morch, Anders I. (1991). [Making Argumentation Serve Design](https://l3d.colorado.edu/wp-content/uploads/2016/04/1991-Making-Argumentation-Serve-Design-HCIJ.pdf). Human–Computer Interaction 6, 393–419. Issue/position/argument relationships and design deliberation.
8. Hamilton, William L.; Leskovec, Jure; Jurafsky, Dan. (2016). [Diachronic Word Embeddings Reveal Statistical Laws of Semantic Change](https://web.stanford.edu/~jurafsky/pubs/paper-hist_vec.pdf). Motivation for investigating semantic drift; no claim that the present lexical-hash profiles measure semantic change.

9. OpenAI Cookbook (partner example). [Temporal Agents with Knowledge Graphs](https://developers.openai.com/cookbook/examples/partners/temporal_agents_with_knowledge_graphs/temporal_agents). Engineering precedent for temporal statement extraction, invalidation, task- and hypothesis-oriented retrieval planning, and multi-hop evidence aggregation; not a peer-reviewed result or an adopted JITK dependency.

10. Silverberg, Jesse L.; Bierbaum, Matthew; Sethna, James P.; Cohen, Itai. (2013). [Collective Motion of Humans in Mosh and Circle Pits at Heavy Metal Concerts](https://doi.org/10.1103/PhysRevLett.110.228701). *Physical Review Letters* 110, 228701. Published May 29, 2013. Example of tested cross-field modeling; not a demonstration of autonomous AI transfer.

11. Gick, M. L., & Holyoak, K. J. (1980). [Analogical Problem Solving](https://doi.org/10.1016/0010-0285(80)90013-4). Cognitive Psychology, 12, 306–355.

12. Gentner, D. (1983). [Structure-Mapping: A Theoretical Framework for Analogy](https://doi.org/10.1207/s15516709cog0702_3). Cognitive Science, 7, 155–170.

13. Gick, M. L., & Holyoak, K. J. (1983). [Schema Induction and Analogical Transfer](https://doi.org/10.1016/0010-0285(83)90002-6). Cognitive Psychology, 15, 1–38.

14. Gould, S. J., & Vrba, E. S. (1982). [Exaptation—a Missing Term in the Science of Form](https://doi.org/10.1017/S0094837300004310). Paleobiology, 8, 4–15.

15. Katzer, J., Tessier, J., Frakes, W., & Das-Gupta, P. (1983). [A Study of the Overlap Among Document Representations](https://doi.org/10.1145/511793.511809). SIGIR '83, 106–114. [Original paper reprinted in the 2017 Test of Time special issue](https://sigir.org/wp-content/uploads/2017/06/p026.pdf).

16. Pao, M. L., & Worthen, D. B. (1989). [Retrieval Effectiveness by Semantic and Citation Searching](https://doi.org/10.1002/%28SICI%291097-4571%28198907%2940%3A4%3C226%3A%3AAID-ASI2%3E3.0.CO%3B2-6). Journal of the American Society for Information Science, 40(4), 226–235.

17. Pao, M. L. (1993). [Term and Citation Retrieval: A Field Study](https://doi.org/10.1016/0306-4573%2893%2990026-A). Information Processing & Management, 29(1), 95–112.

18. Teevan, J., Dumais, S. T., & Horvitz, E. (2005). [Beyond the Commons: Investigating the Value of Personalizing Web Search](https://www.microsoft.com/en-us/research/publication/beyond-the-commons-investigating-the-value-of-personalizing-web-search/). PIA 2005 Workshop. [Full paper](https://www.microsoft.com/en-us/research/wp-content/uploads/2016/08/PIA2005-final.pdf).

19. Wason, P. C. (1960). [On the Failure to Eliminate Hypotheses in a Conceptual Task](https://doi.org/10.1080/17470216008416717). Quarterly Journal of Experimental Psychology, 12(3), 129–140.

20. Bates, M. J. (1989). [The Design of Browsing and Berrypicking Techniques for the Online Search Interface](https://pages.gseis.ucla.edu/faculty/bates/berrypicking.html). Online Review, 13(5), 407–424.

21. Makri, S., & Blandford, A. (2012). [Coming Across Information Serendipitously — Part 1: A Process Model](https://doi.org/10.1108/00220411211256030). Journal of Documentation, 68(5), 684–705. [Accepted manuscript](https://discovery.ucl.ac.uk/id/eprint/1309396/).

**Artifact and authorship note:** This manuscript records author-directed research, assistant-executed exploratory computations and an author-reported application scenario. The aggregate experimental data and methodology are present above. Underlying private project evidence is not reproduced. No independent peer review, published benchmark, implementation conformance change or completed repair outcome is claimed. This draft was prepared with AI assistance and requires author review before submission.
