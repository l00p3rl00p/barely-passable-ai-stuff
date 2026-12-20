
For the logical architecture rather than this implementation inventory, see [Understanding JITK](jitk-architecture-and-ingestion.md). Ordinary deterministic operations are usable without a generative LLM; optional host background integration is distinct from installed library functionality.
---
type: MarkdownDocument
title: "UKC SDK component and capability map"
---
# UKC SDK component and capability map

**Purpose:** Package and expose existing capabilities under the [UKC/1 contract](../unified-knowledge-context.md). This is a **source inventory and integration map**, not a runtime, a new knowledge implementation, or a certification claim. No component changes authority merely by appearing here.

## Numbered architecture crosswalk

The [numbered architecture and environment view](jitk-architecture-and-ingestion.md#1-architecture--numbered-logical-responsibilities) is authoritative for logical responsibilities. This inventory distinguishes selected, candidate and observed components.

| Responsibility | Component or implementation status |
|---|---|
| 1 Universal Access | OpenDAL selected for Rust; integrated conformance requires evidence. |
| 2 Scanner / Parser | Rust and established native parsers including Tree-sitter where applicable. |
| 3 Neuron Connector / Emitter | Current target-native writing; target environment routes complete observations through Agent Gateway to existing destination MCP writers or individually scoped virtual MCP operations. Target integration remains unverified. |
| Native storage (unnumbered) | Ladybug current Rust target; other native destinations remain possible. |
| 4 KP Writer | Target-native Touch 0 admission. |
| 5 KP Utilization | Native search/traversal/computation; Semble is a named retrieval candidate, not a verified required dependency. |
| 6 Maintenance | Independent native reconciliation; no touch. |
| 7 Enrichment | Scheduled or on-demand Touch 1 assessment before accepted optional Touches 2/3. |

## Public contract and implementations

The [public operations](../contracts/public-operations.md) define the language-neutral behavior. Existing code has its **own** functions and identity rules; similarly named functions are **not automatically UKC/1-compliant**. The [UKC-ID-1 identity profile](../core/identity.md), [native-record mapping](../readers/native-to-common.md), and [conformance suite](../conformance/requirements.md) remain the test of compatibility.

| Component | Actual existing entry point | Exposed responsibility | Integration status |
|---|---|---|---|
| Python library | [`knowledge_positions.py`](../knowledge_positions.py), [`pyproject.toml`](../pyproject.toml) | `KnowledgePositions.add`, `link`, `neighbors`, `search`, `record_item_position`, `fill_vector`, `graph_view`, `core_algorithms`, `save`, `load`; source-backed graph and positions | Existing installable legacy compatibility/reference package; preserves historical admission-at-touch-1 semantics; **not a current or certified UKC/1 implementation** |
| Python graph/vector tools | [`core_operations.py`](../core_operations.py) | Existing NetworkX algorithms and vector analysis over existing graph data | Existing tool, not a new SDK service |
| Python capture workflow | [`capture.py`](../capture.py) | Reviewed-record capture, lexical-hash encoding, verification and CLI operations | Application workflow; not a required SDK transport |
| Historical Python OmniGraph adapter | [`research/omnigraph/adapter.py`](../research/omnigraph/adapter.py) | Map existing Knowledge Positions operations to native OmniGraph persistence and queries | Existing adapter; engine behavior remains the official OmniGraph skill's responsibility |
| Historical OmniGraph schema and queries | [`schema.pg`](../research/omnigraph/schema.pg), [`queries/kp.gq`](../research/omnigraph/queries/kp.gq) | Graph types, retrieval and mutations | Existing engine-specific artifacts, **not the common UKC schema** |
| Historical OmniGraph query encoder | [`encoder.py`](../research/omnigraph/encoder.py) | Scanner-compatible lexical vector calculation | Existing declared space; do not conflate with the different historical `capture.py` lexical-hash profile |
| Rust universal scanner and target kit | [Current inspected Rust sources](../languages/rust/README.md) | Native extraction, emitter, touch-0 writer, deterministic native grouping, accepted discovery, repair and replay demonstrated in isolated fixture at [08203ee](https://github.com/l00p3rl00p/quatrus-scratchpad/commit/08203ee191d641023e401855d360c5f13ca1d9cc); full logical hash gates, vector proximity and cross-version relinking not demonstrated | Separate development workspace; see source links and known gaps. Not UKC/1 certified. |
| Operational MCP (OmniGraph candidate) | [SDF MCP template and inspected implementation status](operational-mcp-template.md) | Destination-scoped operations, native status, scan and lifecycle orchestration | [6a69935](https://github.com/l00p3rl00p/quatrus-scratchpad/commit/6a699355a861eb4cdbc1a1dc5765e4d3a2ca855d) declares SDF 1.2.0 identity and 26 operations; canonical/legacy protocol tests and independent review passed. Native compilation and live conformance at that revision are pending. The 1.3.0 answer operation, complete OKF interchange, resonance activation/reinforcement, vector support and cross-version relinking remain unverified or unsupported. |
| TypeScript | [TypeScript language location](../languages/typescript/README.md) | Future language-idiomatic consumer of the same contract | No existing TypeScript SDK binding verified; do not advertise one |

## UKC/1 operation exposure versus existing Python code

| Contract operation | Existing related capability | Gap or caution |
|---|---|---|
| `capabilities()` | Existing methods and [location catalog](../knowledge_positions.py) | No demonstrated UKC/1 capability-descriptor endpoint |
| `admit(source, observations)` | `KnowledgePositions.add`, `ingest_python`; Rust scanning/admission separately | Python's historic hash differs from UKC-ID-1; no universal native-payload/OKF mapping demonstrated |
| `answer(question)` | Existing native lookup/traversal/aggregation primitives | Canonical deterministic-answer contract introduced in SDF 1.3.0; native conformance not yet demonstrated |
| `get(id)` | `KnowledgePositions.graph.nodes[id]`, adapter item query | Native graph node is not yet shown to contain the complete UKC common record |
| `resolve(id, principal)` | Original source-version/span checks in [GPS proof](../examples/gps/gps.py), capture verification | No common principal-aware, source-authorized UKC resolver verified |
| `neighbors(id, filters)` | `KnowledgePositions.neighbors`, graph queries | Filter/provenance parity requires conformance |
| `search(query, method, options)` | `KnowledgePositions.search`, graph views, OmniGraph search query | Different exposed methods are not yet one proven portable search interface |
| `put_vector(id, descriptor, values)` | `fill_vector` with existing encoder/model | No demonstrated general named-vector-profile UKC contract |
| `upsert_relation(edge, evidence)` | `KnowledgePositions.link` and adapter link | Evidence qualification, idempotence and identity parity need verification |
| `export_okf(ids)`, `import_okf(assets)` | Historic OpenKC proof (separate project) | Not implemented as a verified full UKC/1 round-trip interface here |
| `verify(ids)` | Capture verify and existing source checks | Not a complete common-record and cross-method conformance verifier |
| `rebuild(sources, accepted_findings)` | Existing scans, persisted sources, graph save/load | No verified UKC/1 recovery of all accepted qualified findings |

## Dependency direction

`UKC/1 contract → existing language/library functions and adapters → existing host/engine tools`.

This describes contract ownership, **not a required execution pipeline**. Consumers choose any supported structural/position, graph/relation or lexical/vector/proximity method independently or in combination, using the same logical knowledge identity wherever compatibility has actually been established.

Do not relocate, wrap, reimplement, or claim certification for existing implementations merely to complete this catalog. Package availability, behavior and cross-language identity equivalence must be demonstrated, not inferred from matching labels.
