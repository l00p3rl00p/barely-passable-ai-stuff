---
type: MarkdownDocument
title: "Just-in-Time Knowledge — research manuscripts"
---
# Just-in-Time Knowledge — research manuscripts

**Working research manuscripts, not submitted or peer reviewed.**

[Shared bibliography — Papers I–III](bibliography.md): publication citations, version register, and source archive boundary.

- [Paper I — Just-in-Time Knowledge: Beyond the Context Window](paper.md): the knowledge representation, source-grounded identity and selective access foundation.
- [Paper II — Applying Intelligence with JITK](paper-2.md): applying learned intelligence and accumulated knowledge through composable mathematical operations, the exploratory 16-combination experiment, cross-field transfer and mission-aligned work.
- [Paper III — Executing with JITK](paper-3.md): value enabled through knowledge-informed work, examined through token-cost hypotheses, effectiveness evidence for the 49-entry orchestration catalogue, analytical comparisons and the exploratory four-graph analysis. No controlled live orchestration benchmark has been executed; this research does not add normative SDF requirements.

## Standing editorial standard — qualify evidence, not established knowledge (2027-01-02)

**Owner-approved screening criteria. Read and apply before editing Paper I, Paper II, Paper III or the SDF.** This is editorial guidance, not an authorization to rewrite locked manuscripts or specifications. Read the [original December 25 lesson](../SDF/IMPLEMENTATION-VERIFICATION-AND-LESSONS.md#lesson--qualify-evidence-not-established-decisions-2026-12-25).

| Writing pattern | Editorial action |
|---|---|
| Weakens an established definition | Remove or correct |
| Presents an approved decision as merely a proposal | Correct |
| Introduces exceptions without a substantive reason | Challenge |
| Repeatedly disclaims something the document never claims | Remove |
| Confuses an architectural principle with an experimental hypothesis | Separate |

### Permanent editorial lesson

> Established knowledge does not become speculative when applied in a new context. JITK builds on established mathematics, computer science, economics, project management and engineering. Evaluate the novel application and its actual outcomes, not the already-established foundation. Delete gratuitous disclaimers that manufacture uncertainty or reopen settled decisions. Preserve only qualifications that materially change the meaning, applicability, authority or evidentiary status of a claim. Repeatedly re-proving established foundations without a substantive reason is unnecessary work.

Distinguish definitions, established intellectual principles, approved decisions, implementation status, experimental hypotheses and empirical findings. State the first three directly at their proper scope; report the last three accurately and separately. Preserve genuinely material uncertainty, empirical bounds, negative results, comparators and necessary constraints. Do not introduce an unclaimed universal guarantee merely to deny it.

### Recognizable patterns — actual examples

The December 25 editorial review rejected the qualification describing the economics of work as “a conceptual proposition, not yet shown by a controlled experiment.” Economics of work is a concept; an empirical claim about the outcome of applying it requires its own evidence.

The following are actual phrases removed from the manuscripts on December 25. Screen for the underlying pattern, not only a literal string match.

| Pattern | Example of gratuitous qualification |
|---|---|
| Disclaim an invention no one claimed | “Their contribution to this investigation is not a claim of invention.” (Paper II) |
| Invent irrelevant alternatives to disclaim | “This describes a capability, not subjective consciousness, a sixth knowledge category or a new storage mechanism.” (Paper II) |
| Weaken established architectural guidance | “The following were proposed as architectural principles; the current SDF and application checkpoints define applicable implementation requirements, not proof that the research propositions have been demonstrated:” (Paper II; link labels rendered as text.) |
| Introduce unclaimed implementation obligations | “These research-derived architectural principles are reflected in the current SDF where explicitly adopted, not a claim of six implemented storage targets or a mandate to modify Ladybug Release 1.” (Paper II) |
| Deny unrelated claims | “This manuscript does not revise SDF, prescribe an execution architecture, or treat successful archival as proof of retrieval.” (Paper III) |
| Manufacture a universal guarantee to deny | “This is a proposed objective for practical work, not a claim that a globally optimal solution can always be computed.” (Paper III) |
| Disclaim discovery of a known discipline | “The present research is not a claim to have discovered management theory.” (Paper III) |
| Deny a calculation or invention not asserted | “This is a qualitative application of the principle, not a numerical value-of-information estimate or a new Bayesian algorithm.” (Paper III) |

Original changes: [Paper II removal commit](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/d4cc867b4938e57ff54472ed4a68821f9a997f6b), [Paper III removal commit](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/806e0151ae8b46ded2217bb9eb0dfe85c13f8b71). These are examples of already-resolved editorial issues, not forbidden strings regardless of context.

### The rain test — Albert Mowatt, 2027-01-02

> It is raining outside. The ground is wet. I bet if I go outside without an umbrella, I will get wet.

Unhelpful responses:

- “You likely will, though we have not yet proven you will be soaked.”
- “Your hypothesis that you will get wet hasn't yet been tested because you haven't stepped outside.”

The first introduces a different claim (being soaked); the second treats applying familiar knowledge as though the underlying principle must be established anew. Neither improves the original argument. An experiment about how wet a person becomes under specified conditions is a different question. The analogy transfers to research: establish the new finding, not the already-established foundation.

### Editorial method — preserve voice and put the contribution first

- Retire the Humanizer workflow. Use conventional editing: correct grammar and punctuation, improve active phrasing where helpful, and address formulaic AI lead-ins, comparisons and argumentative patterns.
- Read the authoritative original, the intended scholarly genre, and the author's voice. Preserve clear cross-domain analogies, humor, intellectual reversals, deliberate emphasis, findings and source evidence. Do not sanitize the writing.
- Examine sequencing before removing words. Do not delete content in a first sequencing pass. Move the actual contribution and supporting evidence forward so a knowledgeable reader immediately understands why this work merits attention. Avoid burying the lede beneath familiar motivations, background or disclaimers.
- Screen using the five criteria and examples above. Identify the claim being qualified, ask whether the qualification materially changes it, and remove unnecessary qualifications only within the authorized editorial scope. Do not turn untested applications into empirical results.
- Compare every proposed revision directly against the authoritative original, not against an intermediate editorial draft. Preserve manuscript locks and obtain authorization before modifying the canonical texts.

**Reading the papers together.** Paper I predates the current framework. Its first save is Touch 0 today. Its Source, Graph and Vector correspond to Location, Relation and Proximity. Experience can inform all three through Resonance. The optional profile records eligible uses. See the [shared glossary](../README.md#shared-glossary) and [touch lifecycle](../core/lifecycle.md).

Paper III follows Papers I and II. Its current title is *Executing with JITK* (formerly *From Knowledge Description to Value Enablement*). The [orchestration chapter](../SDF/TOKEN-NOMICS-OF-AGENTIC-ORCHESTRATION.md) provides application guidance. In the papers, transfer between subject areas means cross-field application. Retrieval across separately managed collections means cross-domain retrieval.

The navigation and replay artifacts below apply to Paper I only. Papers II and III are separate research manuscripts; neither revises Paper I, the current SDF or Release 1.
- [Current section-scoped JIT index](jit-index.json) — derived navigation over the evolving paper; stable EKC identities, exact section spans/hashes, structural relationships
- [JIT index tool](jit_index.py) — build, verify, search, read and inspect section neighbors without treating the whole paper as one mutable knowledge item
- [Historical Evolving Knowledge Context](evolving-knowledge-context.json) — retained whole-document navigational artifact; not the authority for the evolving theory
- [Experiment evidence and replay](EXPERIMENT.md)
- [Historical whole-paper index generator](build_companion.py) — retained for comparison, not the incremental method
- [Incremental Markdown AST + OKF alpha](alpha/README.md) — executable two-section test and actual generated concept examples

## Current JIT maintenance, historical index and incremental alpha

**Incremental source-version caution:** this manuscript has received surgical updates after the earlier whole-paper companion was generated. Its historical whole-document hash and byte offsets must not be mistaken for current original-source coordinates. The current [section-scoped JIT index](jit-index.json) covers all EKC sections with stable section identities and exact current spans/hashes. The [two-section alpha](alpha/README.md) separately demonstrates richer Markdown AST + OKF delta processing; it is still only a two-section alpha.

**Enrichment policy:** parsing and locating a large corpus is structural ingestion, not LLM interpretation. The standard architecture enriches only work-touched, already-read material and applies a hard three-touch mutation budget to a node or explicit cluster: admission is touch 1, touches 2 and 3 may revise semantic payload, then the core freezes until verified source mutation starts a new epoch. Later knowledge grows outward by relationship. Retrieval is independent and graph-theoretically bounded rather than fixed to a magic hop count. The current alpha demonstrates caller-supplied annotations, not an automatic read-event hook.

The `evolving-knowledge-context.json` companion below is the earlier **whole-document-version index**. It rewrites node identities across document versions, so it is *not* the maintenance method we standardize. The current `jit-index.json` is the lightweight full-paper navigation artifact: all 29 EKC sections have stable IDs, exact current spans and section-scoped hashes. The [alpha](alpha/README.md) goes deeper on only two sections with real Markdown AST syntax, source-addressed paragraphs, portable OKF concept documents, separate section-content and annotation hashes, and stable section identities.

## Paper I: one evolving manuscript; navigation artifacts are derived

Paper I is the manuscript authority for the original theory; Paper II explores applying intelligence. Paper III examines how that work creates value. Each manuscript is authoritative for its own text. Stable EKC section tags provide source-relative anchors. Historical companions may contain exact spans, hashes, vectors and editorial/navigation relationships for the source revision from which they were generated, but they are derived navigation artifacts—not parallel authorities and not current coordinates after the paper changes.

The historical whole-paper companion can still be reconstructed with the supplied Python script to replay that earlier representation. Current maintenance should update only affected knowledge and verified source locations through the section-scoped/incremental method; unchanged knowledge keeps its identity and existing vectors. Editorial section links are navigation, not empirical facts.

## Reproduce

From this directory, after installing the parent library:

```bash
python -m pip install ..
python jit_index.py verify
python jit_index.py search "enrichment retrieval"
python jit_index.py neighbors EKC:12
python jit_index.py read EKC:12
```

The historical whole-paper companion remains reproducible separately with `python build_companion.py build`; use it only when intentionally replaying that historical representation.

`jit_index.py` does not require a semantic embedding model. It materializes the same deterministic `lexical-hash-512` fallback used elsewhere in Knowledge Positions, labels that vector space explicitly, and preserves compatible unchanged vectors section-by-section. A compatible semantic encoder may replace the fallback when desired. Use `python build_companion.py build --semantic` only to replay the historical companion with semantic embeddings; it requires model access and is not part of normal incremental maintenance.

If the paper changes, do not silently reuse old source positions. Re-resolve and update the affected source locations and relationships through the current incremental method. Rebuild the historical whole-paper companion only when intentionally replaying that historical artifact.

## Review boundaries

The paper presents a single exploratory trial, not a controlled benchmark. It reports source bytes, not token savings. Related work is intentionally limited to relevant precedents and contributions. Private drafting notes and unrelated project discussions are excluded. The research branch has been merged into main; the manuscript and companion now live with the canonical library. No automatic publishing/submission is included.

## Follow-up: living public knowledge

The manuscript preserves the original cold-context experiment and adds [Section 12](paper.md#12-follow-up-from-a-retrieval-experiment-to-living-knowledge-ekc25), documenting subsequent public library growth and the current section-scoped JIT maintenance proof. The historical whole-paper companion remains evidence about its own revision and does not become the authority for later paper changes. `jit-index.json` is the current lightweight navigation artifact; `paper.md` remains the theory authority.

## Architecture in motion

[Section 13](paper.md#13-architecture-in-motion-ekc26) adds the working-conversation scope and the new architecture figure. [Four architecture views](ARCHITECTURE_VIEWS.md) includes Mermaid diagrams, an ASCII representation, and the runtime/network boundary. The [figure](figures/knowledge-loop.svg) is an actual SVG. Historical companion counts describe the revision that produced them; they are not a requirement or authority for incremental paper updates.

## Getting started: theory and application

[Section 14 (EKC:27)](paper.md#14-getting-started-from-an-empty-graph-to-working-knowledge-ekc27) describes the reusable bootstrap method, distinguishes library mechanics from human/application policy, and connects it to the original GPS pilot and living GPT case study. Earlier experimental claims and sections remain preserved in the manuscript and Git history; incremental updates do not require regenerating the historical whole-paper companion.

## ASCII figures

The manuscript's Section 14 now includes Figures 6 and 7: the context window as a desk rather than the warehouse, and the growth of knowledge from one useful discovery. Both are conceptual illustrations, not measured graph topology. Historical companion hashes/counts remain evidence about the revision that generated them, not a current-paper maintenance contract.

## Execution-boundary finding

[Section 15 (EKC:28)](paper.md#15-execution-boundary-capture-persistence-cannot-be-an-optional-thought-ekc28) records the observed cold-start failure: the model read instructions and a network overview but skipped capture, then used JSON directly rather than the Python graph library. The proposed host hook / durable journal / indexing worker / MCP retrieval boundary is **not deployed**; see the [Runbook integration contract](../RUNBOOK.md#7-deterministic-capture-enforce-the-execution-boundary-not-the-prompt). Current updates maintain the evolving paper and affected navigation/source positions incrementally; the historical whole-paper reconstruction is not required for section-scoped work.

## Paper II — reusable algorithm and method register (2026-12-06)

This is a navigation record for the project's developed computations and combinations, not a new specification, implementation plan, novelty claim, or release gate. **Knowledge** is the capability; JITK Knowledge Positions supply common source identity, evidence and relations. An AST, code graph, vector index, database or other suitable memory system can also supply inputs. Choose a computation by what it can do with the available evidence, not its original domain or label. No new KP dimension or persisted graph is implied.

### Retrieval mathematics and combinations

The detailed derivations, precedents and results are in [Paper II §§3–5](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/003cfbc18d6aa136bc79790cf3c580e47104629a/knowledge-positions/research/paper-2.md). The [executable retrieval candidate](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/40214fb92850fc800e3f8b18b461b5246f634bb0/knowledge-positions/research/paper-2-prototype/retrieval.py) and [replay and controls](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/40214fb92850fc800e3f8b18b461b5246f634bb0/knowledge-positions/research/paper-2-prototype/README.md) preserve the implemented variants.

| Method | Computation and reusable role |
|---|---|
| A — median of independent lexical sketches | Compare median(cos(q₀,x₀), cos(q₁,x₁), cos(q₂,x₂)) from three salted 170-dimensional signed feature hashes against one 512-dimensional hash. A project adaptation of sketching; not a semantic embedding or a proof of the CountSketch estimator's guarantees. |
| B — verified candidate exact rescoring | On the vector shortlist, compute sparse token-count cosine q·x/(‖q‖‖x‖). Corrects approximation for that representation, not retrieval completeness or semantic truth. Keep independently discovered candidates. |
| C — score-aware fusion | Combine 0.5 × normalized ranked lexical score + 0.5 × positive vector cosine rather than sum of reciprocal ranks 1/r. Missing channel contributions are zero for fusion, not negative evidence; retain channel values separately. |
| D — provenance-preserving diversity | Group equal trimmed passage text for presentation, keep every member identity and source; no persistent deletion or assertion of independent corroboration. |
| Factorial and group-aware evaluation | Evaluate all 2⁴ subsets against fixed evidence, labels and limits; distinct-text gain (2^grade − 1)/log₂(rank + 1), divided by ideal DCG. Compare evidence sufficiency, diversity, costs and omissions separately. |

The initial 182-passage JITK trial reported baseline nDCG@10 0.4637, A+B+D 0.5298 and all four 0.5098. The 123-passage external-source replay reported baseline 0.4357, C 0.4925 and all four 0.4707; D had no effect on that unique-text corpus. Neither is independent relevance ground truth or native production latency. More methods do not necessarily improve the result. See the original evidence and replay constraints, not these numbers alone.

### Temporal and structural graph mathematics

[Shared corrected temporal candidate](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/40214fb92850fc800e3f8b18b461b5246f634bb0/knowledge-positions/research/paper-2-prototype/temporal.py) and [main research pilot](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/003cfbc18d6aa136bc79790cf3c580e47104629a/knowledge-positions/research/temporal_research.py); full methods, evidence and change-impact boundaries in [the existing Paper II working note](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/003cfbc18d6aa136bc79790cf3c580e47104629a/knowledge-positions/research/A2A-PAPER-II-TEMPORAL-IMPLEMENTATION.md).

| Method | Computation and reusable role |
|---|---|
| Provenance-bounded source delta | Verify full source blob identity and actual ancestry receipt, then compare nonblank line multisets: additions = sum((B−A) positive counts); removals = sum((A−B) positive counts). Explicit observed presence/absence across sampled versions, not semantic equivalence. |
| Evidence-qualified temporal recurrence | Traverse observed, predicate-matched DAG edges at a known-at cutoff. State (node, observed-absence flag, earliest feasible time); arrival at next node = max(previous feasible time, next interval lower endpoint), admissible only through its upper endpoint. Return a complete present→absent→present witness with edge evidence, or qualified unknown/conflict. Earlier arrival dominates later arrival for the same state. Do not infer absence from missing evidence, or confuse event time, known-at and ancestry. |
| Scoped structural differencing | Align unique explicit correspondence keys; compare nodes, typed edges and attributes as added/removed/retained/changed only under the relevant coverage, otherwise unknown/ambiguous. Identity remains separate from correspondence. |
| Main-path counts | On a verified, sufficiently covered observed lineage DAG, forward and backward path counts; edge weight f(u) × b(v). Standard DAG path arithmetic applied to evidence-grounded lineage, not a measure of conceptual importance. |
| Mission/implementation comparison | Join exact requirement version and scoped implementation projection; evaluate declared syntactic/graph predicates and classify a candidate correction or deviation. Not a general semantic or runtime verifier. |

The joint branch records 28 corrected temporal controls and 13 retrieval controls; the native-working-set adapter joins resolved original source positions to historical source proofs. The main pilot and working note preserve additional lifecycle, structured graph and cross-domain investigations. These are research demonstrations, not a deployed general runtime. The recurrence method and cutoff-safe actual evidence join are transferable to non-code domains without imposing a persistent temporal record on each KP.

### Cross-method composition and pre-acceptance proof

[Evidence convergence and exploratory divergence](OBSERVATION-EVIDENCE-CONVERGENCE-AND-EXPLORATORY-DIVERGENCE.md) records a separate observation: distinct evidence neighborhoods can support the same answer and different useful next investigations. Compare evidence-set overlap (|A∩B|/|A∪B| for Jaccard) separately from answer sufficiency; do not claim every divergence useful or every agreement correct. Combine retrieval, graph traversal, temporal evidence and deterministic predicates against the same scoped original identities. This is a working method rather than an obligatory pipeline.

**Knowledge-based pre-acceptance proof (source-local dry pass):** use an existing requirement and the exact candidate revision to retrieve a sufficient evidence set; use native graph, structural, lexical, vector or other methods as appropriate to discover and resolve dependency/call/decision evidence. Choose a bounded, deterministic predicate or enumerate feasible decision states; report conformance or contradiction only within the evidenced scope, otherwise unverified. A finite decision function can be checked over its supported input states without exercising the deployed system or generating permanent test scaffolding. The December 6 pilot exercised a source-local Boolean decision and found agreement across 24/24 valid combinations; no claim of executing the application or passing release gates. This is a transient, context-specific check before accepting work, not a new persistent test suite or an alternative to hard-coded regression, security or runtime verification. The reusable thing is the composition method, not necessarily the individual check. Record the specific evidence/receipt through the existing assurance workflow.

Proven working code, hypotheses, experimental evidence and borrowed mathematics are distinguished above. No independent novelty or universal performance claim is made; existing Paper I, Paper II, pinned prototype and applicable assurance records remain the authorities for their own evidence.

## Deferred research/specification maintenance — 2026-12-06

- **Paper II traceability:** Paper I uses stable `[EKC:nn]` section identities, a section-scoped index with exact spans/hashes, and source-versioned resolution. Paper II currently uses ordinary section headings and lacks the equivalent stable tracking/locking convention. Apply the proven Paper I convention to Paper II when its document maintenance is undertaken; preserve existing Paper I identifiers and authority. This is a recorded follow-up, not a request to clean up, reorganize, or rewrite either paper now.
- **Specification continuity:** use the existing [UKC/SDF specification](../unified-knowledge-context.md) and [Knowledge Asset Evolution profile](../Knowledge-Asset-Evolution-Spec-v1.6.5.md) as the established exemplars for structure, conventions, terminology, authority, source traceability, and verification. Extend established requirements and conformance mechanisms where evidence supports it; do not silently replace working conventions, invent a parallel specification architecture, or realign Paper I, Paper II and existing specifications merely for consistency with a new idea. If an established mechanism does not meet the demonstrated need, identify the precise deficiency, evidence, affected contracts and compatibility/verification implications, and recommend the smallest justified change for human consideration before replacing it. Research observations and proposed operations do not themselves change released specifications. No new specification, release, implementation, or architecture migration is authorized by this note.

- **Research application — preventable rework:** The human's broader mission is to reduce mistakes and unnecessary rework caused by failing to discover/apply relevant knowledge that was available or reasonably discoverable at the decision point. Technical debt is the engineering application, not the limit of the principle. Paper II's composable operations can support equivalent work in research, fiction, cooking, gardening and other knowledge-dependent activities. Distinguish a promising transferable application from demonstrated outcome evidence; legitimate revision, experimentation and novel discovery remain valuable. JITK is one enabling capability, not the mission itself. Retain this as a research direction for the eventual Paper II review; no new requirement, release, or claim of cross-domain proof.


## Empirical evidence and reproducibility — cross-paper companion (2026-12-25)

Paper I remains locked. Its subsequent empirical evidence is maintained here rather than changing the manuscript. Papers II and III link their own relevant observations. Historical reported measurements below are not new executions; reproduce from the pinned source and original artifacts, never substitute a different corpus or claim current release acceptance.

| Paper | Observation and result | Reproduction / limitation |
|---|---|---|
| I | Original GPS replay: 28 nodes, 42 edges, 2,270 source bytes, 288 retrieved span bytes; four exact passages verified. | [Original hashes, IDs and protocol](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/6cc9ec6daf9e994c3385712c407c3ef84afd355c/knowledge-positions/research/EXPERIMENT.md); original archive required for exact replay; public maintained example is distinct. Original model trace/token count missing. |
| I | Cross-language reconstruction: 29 common records, 15 unchanged historical sections, 15 matching lexical vectors, 38 observed structural and 8 qualified historical editorial relations. | [Example and commands](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/6cc9ec6daf9e994c3385712c407c3ef84afd355c/knowledge-positions/SDF/examples/README.md), [shared test](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/6cc9ec6daf9e994c3385712c407c3ef84afd355c/knowledge-positions/tests/test_paper_reconstruction.py). Lexical hashes are not semantic embeddings. |
| II | Eight known-item questions on 35,155 verified text spans: Semble 4/8 hit@1, 5/8 hit@20, 3.670 ms mean warm median; Potion 8M 3/8, 4/8, 5.864 ms. | [Acceptance evidence and run references](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/6cc9ec6daf9e994c3385712c407c3ef84afd355c/knowledge-positions/research/ladybug/COMPOSITE-DISCOVERY-ACCEPTANCE.md). Copied database text projection, not live native hybrid; exact snapshot access required, not established publicly reproducible. Native hybrid and BFS/DFS failures retained. |
| III | OmniGraph 13-file, 119,697-byte corpus: 5,505 KPs, 148.558 s admission, 435.713 s enrichment, 31.388 s no-op replay. Physical size 20,083,990 bytes after admission, 119,146,434 after enrichment, 68,563,156 after cleanup. | [Pinned report](https://github.com/l00p3rl00p/quatrus-scratchpad/blob/edac5b7cea74aeb7cd3900625c5652daff0b1f01/jitk/rust-scanner/omnigraph-writer/ONE-RECORD-CONFORMANCE.md), [original commands and receipts archive](https://github.com/l00p3rl00p/quatrus-scratchpad/blob/edac5b7cea74aeb7cd3900625c5652daff0b1f01/jitk/rust-scanner/omnigraph-writer/one-record-evidence.zip). Storage acceptance failed; not a current target benchmark. |
| III | Same 300 records: 128-item writer 11.598 s versus 512-item one-commit experiment 25.804 s. | Same OmniGraph evidence archive; batching tradeoff, not universal batch-size recommendation. |
| III | 91 architecture comparisons, 39 paired comparisons, 32 retrieval additions; mean baseline success difference +0.242 pp at 2.975× token ratio; retrieval additions +1.375 useful passages. | [Pinned inputs, scripts and results](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/6cc9ec6daf9e994c3385712c407c3ef84afd355c/knowledge-positions/research/experiments/orchestration-quadrants/README.md); run node experiment.js and node reanalyze.js in that directory. Secondary data, dependent observations, not live switching. |
| III | Native concurrency correction: steward verify >45 s timeout and writer 41.3145 s; retest 3.1256 s and 4.0947 s; duplicate replay still 24.7528 s. | [ORT report](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/6cc9ec6daf9e994c3385712c407c3ef84afd355c/knowledge-positions/research/ladybug/ORT_REPORT.md), [trace](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/6cc9ec6daf9e994c3385712c407c3ef84afd355c/knowledge-positions/research/ladybug/ORT_TRACE.json). Scoped candidate, production HTTP 502 blocked release. |

For future evidence use the existing [SDF comparative reporting](../SDF/COMPARATIVE-REPORTING.md) and [verification guidance](../SDF/IMPLEMENTATION-VERIFICATION-AND-LESSONS.md). Record exact revision, source hashes/custody, commands, dependencies, environment, raw results, expected/observed outcomes, negative results, elapsed operation versus compilation/startup/infrastructure (unknown explicitly), resource costs and reproduction status. Keep private source data private; mark unavailable artifacts and do not replace them with synthetic data. Link the relevant paper claim to original evidence and separate historical observation, reproduced result and untested hypothesis.

Coverage is an initial evidence reconciliation, not an exhaustive inventory of all historical branches, local runs or conversations. The [branch closeout register](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/6cc9ec6daf9e994c3385712c407c3ef84afd355c/knowledge-positions/BRANCH-CLOSEOUT.md) and [Rust capability register](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/6cc9ec6daf9e994c3385712c407c3ef84afd355c/knowledge-positions/RUST-CAPABILITY-RECONCILIATION.md) are further evidence discovery paths. The full automatic JITK clean-reconstruction performance experiment remains NOT RUN.


### Experimental narrative and disposition

For every research claim, distinguish the original proposition, original process and comparator, observed evidence, discovery or interpretation, actual change (if any), subsequent process and measured result, reproduction instructions and scope of applicability. Preserve chronology; do not infer causation from a later design decision. Classify each proposition as SUPPORTED WITHIN TEST SCOPE, CONTRADICTED WITHIN TEST SCOPE, AMBIGUOUS/INCONCLUSIVE, or NOT TESTED. A successful operation is not automatically support for the broader theory.

| Experiment | Proposition and process change | Evidence-based disposition |
|---|---|---|
| GPS replay | Can withheld source passages be located using a navigation map? Replay original IDs and resolve exact spans. | SUPPORTED for four recorded passages; model effectiveness and token savings NOT TESTED. |
| Cross-language reconstruction | Can source-backed identities and deterministic descriptions survive a change of implementation? Rebuild using independent Python/JavaScript implementations. | SUPPORTED within tagged-paper fixture; arbitrary parser/semantic equivalence NOT TESTED. |
| Retrieval profile comparison | Does one method consistently dominate or does method choice matter? Compare profiles on the same verified spans and eight questions. | AMBIGUOUS for general superiority; observed differences are local. Native hybrid acceptance failed; complementary live retrieval remains unproven. |
| OmniGraph batching | Does fewer commits necessarily mean faster admission? Change 128-item writer to 512-item one-commit experiment on same 300 records. | CONTRADICTED within this comparison: 11.598 s versus 25.804 s. No universal batch size inferred. |
| OmniGraph enrichment | Is full upfront computation economical? Measure admission, full enrichment, unchanged replay and cleanup. | Observed high cost and failed storage acceptance; motivates selective computation. Demand-driven alternative and reconstructed speed equivalence NOT TESTED in this experiment. |
| Ladybug concurrency | Can independent verification scheduling reduce queue delay? Retest after scheduling correction. | SUPPORTED within scoped retest; production generalization AMBIGUOUS (gateway 502, remaining replay delay). |
| Orchestration analysis | Do more expensive arrangements reliably improve outcomes? Reanalyze fixed published observations with task-block sensitivity. | AMBIGUOUS overall; direction sensitive to task mixture. Universal benefit not established; live adaptive switching NOT TESTED. |

Use the preceding immutable evidence links for each row. Missing original comparator, command, raw artifact or timing must remain explicitly missing; do not reconstruct a fictitious history. This table classifies existing reported evidence, not fresh experimental execution.


### Evidence reconciliation limits and corrected revision

Paper III's original repeatability appendix commit is [2a5cabd](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/2a5cabdd6fced384217213cc99c6d8a6c6d8ba23). The evidence register is not exhaustive; historical branch and capability registers are discovery leads, not evidence that every experiment has been recovered. Reproduction requires original inputs and actual commands; private snapshots and unavailable execution environments remain blocked, not substituted. The batching comparison changed batch size and commit count together; it contradicts a universal fewer-commits claim but does not isolate commit count causally.
