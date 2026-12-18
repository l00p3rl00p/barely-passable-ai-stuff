# JITK — Rust application capability specification
**Implementation handoff · December 16, 2026**

## 1. Purpose and authority

Deliver JITK as a working Rust application exposed through its MCP. The established Python application provides the minimum capability baseline, not a ceiling or an implementation blueprint. The current SDF governs implementation; Papers I, II and III provide the research context and evidence. The Rust application may deliver additional capabilities and improved architectures.

**Reading convention — requirements versus examples.** Only explicit application outcome requirements and applicable authoritative SDF requirements define required behavior. Text labeled Example, Analogy, Illustration or Engineering Reference is explanatory, not a requirement, prescribed mechanism, mandatory dependency, fixed test case, numeric target or acceptance gate. Do not promote examples into requirements, even when they contain concrete names, numbers, inputs or implementation details. This convention applies throughout this document.

Every requirement below describes an application outcome. The choice of algorithm, library, architecture, execution sequence and internal mechanism belongs to engineering, subject to actual SDF requirements and established owner decisions. No additional restrictions are created by this specification. The complete established capability inventory remains in scope even where the focused checklist below does not enumerate every feature.

### Immutable review baseline

- Python reference implementation: [main @ fc6c1ce](https://github.com/l00p3rl00p/barely-passable-ai-stuff/tree/fc6c1ce96b39ac890dbccb0c114ee5aafaee76fc/knowledge-positions/research/ladybug).
- Rust candidate: [PR #22 @ 993e921](https://github.com/l00p3rl00p/barely-passable-ai-stuff/tree/993e9210218cb4436890bdf2001a8a9a2a3dc871/knowledge-positions/research/ladybug/runtime). Its code declares SDF 1.7.1 at 4c2ea1a533b6d30b2c583c20bceb13e08a73de39. The PR is not a certified build.
- Governing direction: [merged SDF 1.8.0](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/fc6c1ce96b39ac890dbccb0c114ee5aafaee76fc/knowledge-positions/SDF/README.md), [retrieval §9](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/fc6c1ce96b39ac890dbccb0c114ee5aafaee76fc/knowledge-positions/methods/retrieval.md), [MCP operations](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/fc6c1ce96b39ac890dbccb0c114ee5aafaee76fc/knowledge-positions/contracts/mcp-operations.md), [Paper II](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/fc6c1ce96b39ac890dbccb0c114ee5aafaee76fc/knowledge-positions/research/paper-2.md).
- Apply the current mandatory checklist register in phase order; complete prerequisite checklists before advancing. Reconcile the pinned framework revisions against the merged requirements; do not simply change the version string. Python code is a behavioral reference, not authority for superseded lifecycle or security behavior.

## 2. Engineering reference — what the source comparison actually establishes

The observations and implementation details in this section are diagnostic references, not requirements to reproduce the mechanisms described.

| Capability | Python Ladybug main | Rust PR #22 | Observed parity opportunity |
|---|---|---|---|
| Independent search | Exact, lexical, structural, fuzzy, token overlap, vector, n-gram vector, semantic vector, ranked, graph, resonance, Semble, hybrid | Same except Semble | Semble capability absent in examined Rust source. |
| Hybrid | Tie-aware reciprocal rank, sum of rank contributions; default structural, n-gram vector, semantic vector, resonance | Same defaults and tie-aware algorithm | Both examined implementations already use reciprocal-rank fusion. The raw-score-only description is incorrect for current source. |
| Graph and working sets | Traversal, algorithms and deterministic working-set analysis | Graph/traversal and native working-set implementation exist | Runtime equivalence not established. |
| Semantic vector | Profile-aware query and coverage | Local Model2Vec Rust encoder exists, query/vector support exists; advertised profiles omit semantic in examined capability response | Runtime profile availability not established. Missing profiles are not proof of algorithm failure. |
| Structured answers | Count, list, get, resolve, neighbors; list forwards options, returns records and leads; supports vector count under complete coverage | Same answer kinds, but list forwards only limit, returns IDs and empty leads; count supports only exact/lexical/structural | Observable result and option gaps. |
| Continuation | Bounded transient search snapshots for ranked, hybrid, Semble; page-local verification in original-backed paths | Ranked snapshot, offset-based enumerable search; hybrid refuses cursors even when further fused candidates are already enumerated | Continuation gap. |
| Evidence acquisition | Candidate-only search or original-backed verification; explicit ranked can search originals | Ordinary search is admitted-only; ranked/resolve verify originals | Different discovery boundaries; current SDF governs. |
| Capability reporting | Advertises method availability, profiles, guidance and continuation | Methods and native inventory advertised; semantic profile and some operational details incomplete | Reporting gap. |

These are source-level observations. Runtime correctness, response quality, the reported ~263,000 pending semantic profiles, and build health have not been established by this review.

### Engineering reference — source anchors (diagnostic examples, not implementation requirements)
- [Python retrieval.py lines 347–509](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/fc6c1ce96b39ac890dbccb0c114ee5aafaee76fc/knowledge-positions/research/ladybug/retrieval.py#L347-L509): dispatch, method scores, fusion, graph expansion, candidate/original boundary; lines 470–483 prove tie-aware rank fusion.
- [Rust search.rs lines 225–383](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/993e9210218cb4436890bdf2001a8a9a2a3dc871/knowledge-positions/research/ladybug/runtime/src/search.rs#L225-L383): dispatch, fusion (317–327), graph expansion, continuation gap.
- [Python mcp_seam.py lines 1409–1459](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/fc6c1ce96b39ac890dbccb0c114ee5aafaee76fc/knowledge-positions/research/ladybug/mcp_seam.py#L1409-L1459) and [Rust ops.rs lines 278–361](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/993e9210218cb4436890bdf2001a8a9a2a3dc871/knowledge-positions/research/ladybug/runtime/src/ops.rs#L278-L361): deterministic answer comparison.
- [Python semble_retrieval.py](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/fc6c1ce96b39ac890dbccb0c114ee5aafaee76fc/knowledge-positions/research/ladybug/semble_retrieval.py): stock Semble dense + learned sparse, admitted verified spans, transient index, identity mapping, offline local models.
- [Rust similarity.rs](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/993e9210218cb4436890bdf2001a8a9a2a3dc871/knowledge-positions/research/ladybug/runtime/src/similarity.rs#L218-L298), [graph.rs](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/993e9210218cb4436890bdf2001a8a9a2a3dc871/knowledge-positions/research/ladybug/runtime/src/graph.rs#L339-L490), [mcp.rs](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/993e9210218cb4436890bdf2001a8a9a2a3dc871/knowledge-positions/research/ladybug/runtime/src/mcp.rs#L165-L197): existing implementations and advertised capabilities.



### Engineering principle — outcomes are not components; reuse before building

The capability checklist specifies observable outcomes, not a software decomposition. There is no one-to-one relationship between a requirement, test, tool, function, file, library or component. A single existing Rust library or integrated mechanism may satisfy many requirements; multiple mechanisms may satisfy one. **Analogy / illustrative example (not a requirement):** Rust Tree-sitter might satisfy seventeen distinct outcomes through one integration. Neither Tree-sitter nor seventeen is prescribed by this analogy. Credit each demonstrated outcome without creating seventeen implementations or wrappers. Individual acceptance tests establish coverage, not a mandate for individual implementation units.

Default to discovery and reuse of real, established Rust libraries and capabilities before writing new functionality. First identify what the existing application and its dependencies already provide; then investigate suitable actual Rust crates and native libraries, including their documented capabilities and compatibility. Prefer integrating, configuring or composing existing working functionality over recreating it. Evaluate a library against the outcomes it can satisfy collectively, not merely against a single checklist row. Custom implementation of functionality is the very last resort, when suitable existing capabilities and integrations cannot meet the outcome. Necessary integration code is not reinvention. Record the concrete capability gap that warrants custom implementation; do not invent a new component simply because a requirement has its own test. This is an engineering reuse principle, not an additional application acceptance gate or a prescribed architecture. Additional Rust capabilities remain welcome without limit.

## 3. Application capability checklist

The following outcomes apply to the Rust application. Existing SDF requirements retain their own authority and phase-specific acceptance criteria. The checklist does not prescribe internal realization.

| Capability | Required application outcome |
|---|---|
| Question and answer | The MCP must retrieve or produce an evidence-supported answer to the question and provide relevant additional Knowledge Positions that are traversable. The answer must address the question, not merely report hit counts or identifiers. When knowledge cannot support an answer, the MCP must communicate the limitation and provide grounded leads. |
| Strong answer | The application must support the SDF definition of a strong answer: more likely than not to be correct, with relevant additional knowledge sufficient for an informed answer. This is an evidence-supported judgment, not a calibrated probability. |
| Knowledge outcomes | The application must support immediate, expanded, generative, transferable and ephemeral knowledge, as defined by the SDF. |
| Independent retrieval | The application must provide the established exact, lexical, structural, fuzzy, token overlap, vector, n-gram vector, semantic vector, ranked, graph, resonance, Semble and hybrid capabilities. Each must be independently useful with appropriate inputs. Semble is an ordinary algorithm in this inventory. |
| Composable computation | The application must enable independently available retrieval, graph, mathematical and other computational capabilities to operate together on compatible knowledge and structured results. Results must be usable as inputs to further computations without requiring model inference between deterministic operations. |
| Hybrid retrieval | Search must support the established default and selectable combinations of retrieval capabilities, useful contribution visibility, canonical identity and relevant results. The application must support composition without requiring every method to participate. |
| Graph | The application must provide established traversal, relationship, path, connectivity and other graph outcomes, including the ability to explore positions returned by other operations. |
| Working sets | The application must provide established filtering, grouping, set comparison, aggregation and induced graph outcomes over selected canonical positions. |
| Structured answers | The MCP must provide established count, list, get, resolve and neighbor outcomes with actual values, supported selection options, evidence, coverage and reusable leads. Counts must distinguish complete results from partial or unknown results; bounded lists must not masquerade as complete results. |
| Semantic retrieval | Search must return useful semantic results over eligible knowledge. The application must distinguish unavailable, missing, stale or incompatible access profiles from a valid search with no matches and expose actual coverage. |
| Semble retrieval | Search must provide the established Semble retrieval capability, including useful dense and learned-sparse results, applicable code reranking and canonical KP mappings. A different algorithm mislabeled Semble does not establish this capability. |
| Continuation | The application must allow exploration of further available results with stable selection, truthful coverage and applicable continuation status, preserving the authorized scope and evidence path. |
| Evidence | The application must preserve source authority, identity, version, location, span and verification evidence. The MCP must distinguish candidate leads from verified originals and make relevant original evidence accessible through authorized operations. |
| Admission and lifecycle | The application must provide established parsing, emission, writing, admission, access-profile generation, lifecycle and touch outcomes in accordance with the current SDF. |
| Enrichment and resonance | The application must provide established enrichment and learned-use capabilities while preserving the SDF distinction between verified evidence, discovery, and experience-conditioned resonance. |
| Maintenance and coverage | The application must expose meaningful availability, progress, coverage, limitations and maintenance outcomes. |
| Domain and authorization | The application must preserve authorized access, canonical identity, independent domain management and isolation in accordance with the SDF. |
| Import and export | The application must provide established import/export outcomes, including applicable pinned OKF contracts. |
| Operational experience | The application must provide established installation, startup, public MCP access, status, error, recovery and resource-management outcomes under the applicable SDF operational requirements. |
| Measurement | The application must satisfy applicable SDF measurement requirements, including the established OpenTelemetry and OKF contracts. |
| Remaining established capabilities | The application must provide every other established Python capability identified in the actual implementation and public workflows, subject to current SDF requirements. |

## 4. Acceptance evidence

**Complete, executable feature checklist.** The application must retain every established Python feature. There is no target or maximum number of checklist entries, operations, algorithms or additional features. Additional Rust capabilities are encouraged. Do not lose the existing features while pursuing new ones.

The capability groups above are an index, not sufficient test granularity. The implementation's acceptance register must enumerate each established observable feature separately, including supported options and meaningful success, limitation and failure outcomes. Each entry identifies the application behavior, applicable preconditions, a concrete input or action, the expected observable result, and the actual result and evidence. User-story or given/when/then notation is acceptable; the format is not prescribed. A broad category cannot pass merely because one feature within it works. No feature may disappear through grouping or abstraction. The number of entries is determined by the actual feature inventory, not a quota. Test cases must not prescribe internal implementation mechanisms unless the governing SDF explicitly requires them.

**Examples — illustrative feature-level acceptance entries, not prescribed tests or additional requirements.** Actual tests are derived from the established Python inventory and applicable SDF. The inputs and fixtures below are examples only:

| Feature | Given / input | Expected application outcome |
|---|---|---|
| Question answering | Admitted authoritative knowledge supporting a question | The MCP returns an answer addressing that question. |
| Additional knowledge | A question with relevant adjacent knowledge | The MCP returns relevant additional canonical KPs. |
| Traversable results | A KP returned by the MCP | The MCP accepts that position in applicable exploration operations and returns the corresponding outcome. |
| Exact retrieval | A known admitted identifier or exact matching term | Search returns the applicable matching position. |
| Fuzzy retrieval | A known target with imperfect wording | Search returns the relevant target on a controlled fixture. |
| Semantic retrieval | A known relevant position with compatible profile and paraphrased query | Search returns relevant knowledge on a controlled fixture. |
| Semble | An admitted fixture with known relevant code or text | Search provides the established Semble outcome and canonical mappings. |
| Selected composition | Supported methods and compatible input | The application returns the composed outcome and usable evidence. |
| Complete count | A complete authorized selection with known cardinality | The MCP returns the correct count and complete coverage. |
| Incomplete count | A selection whose coverage cannot establish cardinality | The MCP distinguishes unknown/partial from an exact count. |
| Graph path | Two connected positions in a known graph | The application returns the applicable path outcome. |
| Set intersection | Two known overlapping working sets | The application returns their correct intersection. |
| Original resolution | A returned KP with accessible unchanged original | The MCP returns the corresponding verified original evidence. |
| Continuation | A result set exceeding one response page | The application exposes further available results with stable selection and truthful coverage. |

These examples do not replace the full inventory or constitute a fixed test suite. Every established feature receives its own testable outcome; new Rust features may be added without limit.

The existing SDF checklist register governs phase acceptance. Capability parity is a distinct implementation view of that register, not a competing framework. Each established capability is assessed against the actual Rust application: **can it do this?** Record the established capability, source evidence, applicable SDF reference, observable Rust outcome and verification status. Additional Rust capabilities are welcome and do not substitute for missing baseline outcomes.

Acceptance evidence comes from the actual public application boundary and relevant original sources, not solely from source inspection, unit tests, advertised tools or result counts. Comparable Python and Rust observations establish the capability floor; identical internal mechanisms or approximate rankings are not required. Existing valid evidence remains reusable under the SDF. Apply the actual SDF phase order and release criteria.

**Examples — illustrative acceptance questions and observations only.** These are not additional requirements, mandatory literal queries, prescribed test cases or execution sequences:

- What is the best way to access KPs? The MCP returns an evidence-supported answer and additional relevant KPs that can be explored.
- How many records satisfy a complete authorized selection? The MCP returns the computed count and coverage; incomplete evidence is distinguishable.
- How are two positions connected? The application returns the applicable graph outcome and explorable evidence.
- Can a result from one computation contribute to another? The application demonstrates compatible inputs and useful composed outcomes.
- Can knowledge be recovered, verified, enriched, maintained and accessed across the established lifecycle? The application demonstrates the corresponding established capabilities.
- Can the installed Rust application operate in its intended environment and recover from applicable failures? The application demonstrates the SDF operational outcomes.

Paper I provides the historical knowledge model and evidence baseline. Paper II provides composable computation and the three evidence streams: retrieval composition, mission-aligned cross-domain transfer, and temporal reconstruction/discovery. Paper III provides the execution and measurement context, including adaptive execution, critical-path decisions, bounded refinement and reuse of valid work. The current SDF, not this summary, determines applicable requirements.

## 5. Engineering reference and release status

The source comparison above is diagnostic evidence, not an implementation prescription. Engineering may reuse or improve existing mechanisms. The available Sonnet and Opus advisors are resources for the implementing agent; their use is not an application requirement or acceptance gate.

The Rust build is accepted against the established capability floor and applicable SDF requirements, with actual evidence of outcomes. Missing or unverified capabilities remain visible; additional capabilities are recorded separately. Existing release authorization is unchanged.

Review scope: the source comparison is pinned to the listed commits. Native JITK scope discovery timed out during the original review; live Python question-answer reproduction, Rust runtime behavior and complete independent review against all three papers remain unverified. This specification does not claim those checks have passed.
