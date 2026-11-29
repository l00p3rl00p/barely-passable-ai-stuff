---
type: MarkdownDocument
title: "Core Knowledge Vocabulary"
---
# Core Knowledge Vocabulary

[SDF guide](SDF/README.md) · [Capture reference](contracts/common-record.md) · [Graph contract](methods/graph-contract.md). This is vocabulary and algorithm guidance, not a second record definition.

The authoritative shared relationship ontology and enabling vocabulary for named references, graph structures, algorithms and vector operations. The relationship ontology is extensible, not a mandatory closed set, workflow or independent instruction system.

## 1. Relationships

The ontology defines shared relationship meanings between named references for Knowledge Positions, Wiki enrichment and other consumers. The original core is retained; extended relationships below belong to the same ontology. Independent Wiki schemas may add genuinely domain-specific predicates without redefining shared ones.

| Layer | Relationship | Direction and ordinary meaning |
|---|---|---|
| Structural hierarchy | is_a | subtype → broader type |
| Structural hierarchy | instance_of | instance → type |
| Structural hierarchy | part_of | part → whole |
| Practical context | has_property | entity → property or named value |
| Practical context | used_for | entity → purpose |
| Practical context | located_in | entity → location |
| Action and provenance | manufactured_by | product → manufacturer |
| Action and provenance | works_for | person or organization → employer |
| Action and provenance | competitor_of | competitor ↔ competitor |
| Process and logic | requires | dependent → prerequisite |
| Process and logic | causes | cause → effect |
| Process and logic | related_to | entity ↔ related entity |

Relations are directional unless their ordinary meaning is reciprocal. Reciprocal relationships may be represented by one undirected edge or explicitly paired directed edges in a derived view. Do not infer symmetry or transitivity for arbitrary relations. The labels retain their ordinary meanings; they do not introduce independent instructions, modify original human intent, or bypass verification and approval gates.

### Extended relationships

| Family | Canonical relationship | Direction and meaning | Purpose |
|---|---|---|---|
| Structural | contains | container → contained entity | Locate what exists; inverse of part_of only for actual composition. |
| Structural | defines | definition or container → defined entity | Locate declarations and definitions. |
| Structural | inherits | specific type → inherited type | Trace actual inheritance; narrower than is_a. |
| Software | calls | caller → callable | Trace execution routing. |
| Practical context | uses | consumer → used entity | Trace use without necessarily asserting a call or prerequisite. |
| Process | produces | activity → output | Connect work to results. |
| Information flow | reads | actor → information or artifact | Identify inputs. |
| Information flow | writes | actor → information or artifact | Identify side effects. |
| Engineering | implements | implementation → requirement or specification | Connect implementation with intent. |
| Evidence | tests | test → subject | Identify test coverage, not necessarily a passing result. |
| Evidence | verifies | verification or evidence → subject | Identify what was actually verified. |
| Knowledge | documents | knowledge asset → subject | Locate an explanation or documentation. |
| Knowledge | describes | description → subject | Describe a subject without necessarily documenting an implementation. |
| Knowledge | references | entity → referenced entity | Preserve directed explicit references. |
| Provenance | derived_from | assertion or knowledge record → originating source | Trace origin rather than merely support. |
| Software | overrides | child method → inherited method | Understand changed inherited behavior. |
| Software | decorates | decorator → decorated function | Understand wrapping and interception. |
| Software | reads_config | code → configuration | Trace configuration inputs; specialization of reads. |
| Software | writes_artifact | code → produced artifact | Trace externally visible effects; specialization of writes. |
| Software | launches_script | launcher → script | Trace execution across process boundaries. |
| Software | dispatches_to | command or flag → execution target | Determine actual command routing. |
| Software | wraps_module | wrapper → underlying module | Distinguish wrapper from implementation. |
| Software | registers_command | program → exposed command | Connect interface to available actions. |
| Planning | planned_in | feature or configuration → planning document | Connect implementation with planned intent. |
| Execution and intent | governs | intent or rule → activity | Keep purpose visible. |
| Execution and intent | proposes | actor → proposed action | Separate suggestion from authorization. |
| Execution and intent | authorizes | decision → permitted action | Record admission or permission. |
| Execution and intent | executes | action → execution | Distinguish planned action from execution. |
| Execution and intent | emits | execution → event | Connect execution to observed evidence. |
| Execution and intent | observes | sensor or source → event | Identify independent observations. |
| Evidence | corroborates | evidence → consistent evidence | Establish support across sources. |
| Evidence | contradicts | assertion or evidence → conflicting assertion or evidence | Retain disagreement. |
| Execution and intent | expected_by | expected event → requirement | Make missing expected events investigable. |
| Execution and intent | aligns_with | observed behavior → intended behavior | Record alignment with purpose. |
| Execution and intent | deviates_from | observed behavior → intended behavior | Record deviation from purpose. |
| Evaluation | evaluates | assessment → evidence or predicate | Make a conclusion inspectable. |
| Execution and intent | intervenes_in | corrective action → execution | Record redirection of behavior. |
| Execution and intent | stops | decision → execution | Record a stop outcome. |
| Execution and intent | continues | decision → execution | Record a continuation outcome. |
| Evidence | supports | evidence → claim | Distinguish substantiated claims from assertions. |
| Evidence | refutes | evidence → claim | Record evidence against a claim. |
| Human knowledge | assumes | conclusion → assumption | Identify what an answer depends upon. |
| Human knowledge | refines | new understanding → previous understanding | Preserve improvement and history. |
| Human knowledge | supersedes | current decision → earlier decision | Retrieve current decisions while retaining history. |
| Human knowledge | invalidates | evidence → previous conclusion | Expose knowledge that no longer holds. |
| Human knowledge | affects | change → impacted entity | Support impact analysis. |
| Knowledge | duplicates | entity ↔ equivalent duplicate entity | Record evidenced duplication, not similarity. |
| Provenance | cites | citing entity → cited source | Record citation without asserting derivation or support. |

### Naming, aliases and interchange

Use lower snake case for shared canonical predicates. Case variants of a defined predicate refer to the same predicate. `depends_on` is an alias of `requires` when it expresses an actual prerequisite. `implemented_by`, `tested_by`, `verified_by` and `supported_by` are inverse presentations of `implements`, `tests`, `verifies` and `supports` respectively; normalize direction, not just spelling. Do not treat derivation as support, a reference as reciprocal relatedness, or inheritance as an arbitrary classification. Preserve native labels, direction, attributes and evidence; normalize only where equivalence is established. Unknown or domain-specific predicates remain valid source observations, not forced matches.

The [UKC record contract](contracts/common-record.md) defines the qualified representation in `x-ukc.relations`; standard OKF Markdown links provide portable references, with optional application-defined typed labels. These are representations of the same logical relationship, not independent assertions. OKF itself does not define this ontology. The [Knowledge Graph Relationships](Knowledge_Graph_Relationships_and_Enrichment.md) companion explains how to use it; the [Knowledge Asset Evolution profile](Knowledge-Asset-Evolution-Spec-v1.6.3.md) governs ownership and enrichment. A similarity lead is not an established cause, dependency or factual relationship.

## 2. Graph structures

| Core term | Meaning |
|---|---|
| Node / vertex | Named reference, with common identity and source position |
| Edge / relation | Connection between two nodes, with type, direction and optional evidence |
| Directed / undirected | Whether the edge has an orientation |
| Weighted / unweighted | Whether a numeric edge attribute is used by an algorithm |
| Simple / multigraph | At most one edge per pair, or multiple distinct relationships per pair |
| Path / walk | Connected sequence of vertices and edges; a path does not repeat vertices |
| Tree / forest | Connected acyclic undirected graph / collection of trees |
| DAG | Directed acyclic graph |
| Bipartite graph | Two vertex sets with edges only across sets |
| Connected component | Maximal connected group; directed graphs distinguish weak and strong connectivity |
| Subgraph / projection | Selected nodes, edges or relationship types; explicitly state any direction, weight or edge-collapse transformation |
| Neighborhood | Nodes adjacent to a reference; expansion may include a selected number of hops |

A weighted graph and a DAG are properties/views, not separate mandatory stores. The target exposes an appropriate native graph view; the investigator chooses the view. Never discard direction or parallel evidence accidentally.

## 3. Core graph algorithms

Use the target’s native graph algorithms where available. The NetworkX column below is an example from the existing Python reference, not a required dependency.

| Algorithm | Python/NetworkX example | Use over our work |
|---|---|---|
| Depth-first search | nx.dfs_preorder_nodes | Follow a chain of relationships |
| Breadth-first search | nx.bfs_tree | Explore nearby knowledge level by level |
| Topological sort | nx.topological_sort | Order a DAG; reverse dependent→prerequisite edges to put prerequisites first |
| Union-find | nx.utils.UnionFind | Group connected references incrementally |
| Cycle detection | nx.find_cycle | Find circular dependencies or cyclic graph paths |
| Connected components | nx.connected_components / weakly_connected_components / strongly_connected_components | Identify connected groups and isolated knowledge |
| Bipartite check | nx.is_bipartite | Test whether a selected graph admits two partitions |
| Flood fill | nx.node_connected_component or descendants | Expand from a seed through permitted edges |
| Minimum spanning tree/forest | nx.minimum_spanning_tree | Connect an undirected weighted view at minimum total cost |
| Shortest path | nx.shortest_path | Find a route by hops or justified nonnegative edge cost |
| Ancestors / descendants | nx.ancestors / nx.descendants | Trace impact or prerequisites along explicit dependency direction |
| Neighborhood / subgraph | nx.ego_graph / G.subgraph | Select a working knowledge neighborhood |

A topological sort is valid only for a DAG; a cycle is a result to investigate, not silently remove. Union-find, bipartite and spanning tree operations use explicit undirected views. Unit costs are a valid demonstration, not measured strength. A similarity score is not a path cost; define the transformation before using weights. Flood fill follows selected connectivity, not arbitrary semantic similarity. [NetworkX algorithms](https://networkx.org/documentation/stable/reference/algorithms/index.html).

## 4. Core vector vocabulary

| Core term | Meaning / operation |
|---|---|
| Embedding | Numeric representation of a knowledge item produced by a named model and preprocessing |
| Dimension | Number of coordinates; not a measure of truth or importance |
| Embedding space | Vectors from a compatible model, revision and preprocessing |
| Normalize / norm | Scale a nonzero vector to unit length; handle zero vectors explicitly |
| Dot product | Sum of coordinate products; equals cosine similarity for unit vectors |
| Cosine similarity / distance | Angular similarity; distance = 1 − cosine similarity |
| Euclidean distance | Straight-line distance in the embedding space |
| Nearest neighbors / top-k | Rank candidates by an explicitly chosen similarity or distance |
| Threshold | Select candidates meeting a specified criterion; calibrate to the corpus |
| Centroid | Mean representation of a selected group, optionally normalized |
| Cluster | Group similar vectors using a selected method; a candidate grouping, not established knowledge |
| Similarity graph | Nodes connected by a declared neighbor/threshold rule; edges are discovery leads, not facts or dependencies |

Sentence Transformers supplies semantic embeddings; NumPy supports basic vector operations. The current library implements cosine top-k; the other operations can be performed directly on its vectors. Compare only compatible vector spaces; lexical hashed vectors are not semantic embeddings. Do not interpret a vector score as confidence in truth. Clustering may use an appropriate external algorithm if the investigator needs it; no mandatory clustering dependency.

## 5. Working rule

Choose the graph, relationship types, direction, weights and algorithm that answer the question. Use vector discovery to find candidates, graph operations to investigate connections, and source positions to verify original evidence. Save useful qualified discoveries; preserve history and deprecate outdated knowledge. No custom graph engine, closed mandatory ontology, or new database is required.

## First pass: Core + three required positions

The [complete capture reference](contracts/common-record.md) owns the required record fields and missing-value behavior. The [positions contract](contracts/positions.md) explains location, relation, proximity and the optional resonance extension profile. The shared ontology above includes the original twelve core relationships and the extended relationships; only source-supported or appropriately qualified relationships may be recorded.

**Location is not access or ownership.** A source record retains its owner, observed version and verified coordinates separately from possible access realms/routes. Current discover/read/write rights must be checked by the current environment; a graph reference to a private provider chat or an SSH-only source is not an access grant. See the [portable location guidance](LOCATION_ACCESS.md). Structural indexing may cover many sources cheaply, but **LLM enrichment is performed only when work has already touched and read relevant source content**. The [touch lifecycle](core/lifecycle.md) governs admission and enrichment. After touch 3 its payload freezes until verified source mutation starts a new epoch; later discoveries link outward as new knowledge/relationships.

### Item-internal structural position

An item's **source position** (owner/source/version/span) and its **internal structural position** (ordered node path, parent path, depth, sibling index) answer distinct questions. The library can attach a source-version-scoped `item_location` using a native structural path, stable anchor or exact line/byte coordinate from a deterministic reader, or an explicitly qualified observer. It selects methods in the [standard priority order](LOCATION_ACCESS.md#shared-location-method-selection-source-agnostic), preserving other verified coordinates; new locator conventions are provisional and recorded for consistent future reads. Python AST uses its *existing traversal method*, not an AST requirement for every source. Webpage paragraph placements described by an LLM are `locator_only` until a trusted source adapter can resolve them. Structural metadata can inform retrieval and optional embedding input; merely storing a path does not recompute or improve existing vectors. The library updates this metadata independently of source node IDs or content hashes, and a host/watchdog may invoke it when files are read.

### Capture knowledge that enables graph algorithms

Do not merely project whatever edges happen to exist. When work establishes a prerequisite, source derivation, or meaningful workflow ordering, retain that information at the appropriate source/version/event identity. Core `requires` records the dependent → prerequisite direction; reverse it in a prerequisite-first DAG for topological ordering. Enrichment may add qualified derivation or execution relationships. Distinguish an actual experiment, its evidence, and a later note documenting it; a note about a paper is not the original experiment. Check the selected DAG for cycles and investigate conflicts rather than deleting legitimate relationships. The full knowledge graph may contain cycles; only a graph intended to encode acyclic precedence must satisfy this invariant. Do not invent prerequisites or timestamps to make an algorithm succeed.

## Named graph capabilities — out of the box

See the [Python reference-library graph views](docs/python-library-guide.md#named-graph-capabilities--out-of-the-box) for the existing implementation. Other targets use their native equivalents.

## Working-context retrieval

See the [Python reference-library retrieval example](docs/python-library-guide.md#working-context-retrieval). This is an implementation profile, not a mandatory framework algorithm.
