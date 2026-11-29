---
type: MarkdownDocument
title: "11. Lifecycles, updates, concurrency, storage and performance"
---
## 11. Lifecycles, updates, concurrency, storage and performance

[SDF guide](../SDF/README.md) · Previous: [capture reference](../contracts/common-record.md) · Next: [implementation cookbook](../docs/implementer-guide.md)

**Sources and accepted discoveries are durable. Projections are disposable.** An implementation MAY use JSON, SQLite, LadybugDB, OmniGraph, NetworkX, Rust containers, distributed storage or a vector DB. Its physical layout is immaterial provided the logical record and observable operations remain exact.

### Authoritative touch lifecycle

| Stage | Touch | Required behavior |
|---|---|---|
| Native parse and emit | None | Independent of KP; native output is preserved. |
| Writer | 0 | Deterministic admission; preserve supplied observed edges and fields, no interpretation. |
| Deterministic enricher | 1 | Native location/grouping, relations and supported deterministic access/proximity; no manufactured facts. |
| Maintainer | None | Inspect and reconcile currency, integrity and derived access using target capabilities; no additional enrichment touch. |
| Intelligence enrichment | 2, 3 | Qualified later semantic deltas; after 3 freeze payload and grow outward through new knowledge and supported links. |

Reads, retrieval and reconstruction do not consume touches. A verified source-version change opens a new epoch. Existing native relations are available without additional enrichment. Grouping an incomplete event stream must not erase the admitted native observations. A cluster created during deterministic enrichment starts at touch 1; a mere admission grouping identifier is not itself enrichment. Preserve source-change rejection and evidence history. OKF interchange uses upstream lifecycle vocabulary; internal lifecycle representations may differ if stale source evidence cannot be treated as current. The legacy Python reference retains its historical admission/status behavior until an explicitly tested compatibility change; it is not proof of this updated lifecycle.

### Native evolution and ownership

The optional [knowledge asset evolution profile](../Knowledge-Asset-Evolution-Spec-v1.6.5.md) separates authoritative source/author fields, accepted intelligence discoveries, deterministic derived access metadata, and operational state. These are logical ownership domains on the same identity, not separate knowledge stores. A native database kit MUST NOT require Markdown sentinel headings or Python to implement them.

- **Touch 0:** initialize lifecycle and the optional empty resonance state; preserve native observations, existing accepted knowledge and existing operational state on repeat admission. No semantic enrichment or reinforcement.
- **Touch 1:** evaluate native structure, then add only missing supported structure and deterministic access values on the selected item. Record evidence and rule/version; retain supplied values, source bytes, native relationships and accepted AI discoveries. Compute proximity only where supported and useful; declare its profile and knowledge-input digest, excluding generated/operational data.
- **Touches 2/3:** admit only new, materially useful discoveries from actual relevant work, with source/version, provenance and qualification. Restating knowledge, refreshing derived indexes, reading and recording use are not enrichment. Advance a touch only on an accepted substantive delta, once, with its committed payload. The budget is a ceiling, not a schedule.
- **Evolution:** independently track author/source and machine discovery hashes at the declared logical unit/section granularity. A physical digest is source evidence, not the logical knowledge gate. A logical knowledge digest covers authoritative fields and accepted discoveries, excluding derived access metadata, gate state and resonance. Compare author baselines to current values, assess materiality, update only affected knowledge; preserve valid unaffected discoveries. Changed evidence that cannot be qualified stays explicitly unresolved. A verified source-version change starts a new epoch; never silently retain stale evidence as current.
- **Commit and recover:** atomically persist accepted deltas, associated evidence, touch state and successful assessment baselines (or use a coherent native transaction/serialization and recoverable reconciliation strategy). Failed/uncertain assessments do not advance the baseline or touch. Repeating unchanged input is a no-op; machine writes and reinforcement must not trigger their own enrichment. Derived projections may be rebuilt from original sources and retained accepted discoveries without re-reasoning.
- **Resonance:** independent optional learned-use metadata; activation is read-only and successful independent retrieval alone reinforces it. See the [profile](../docs/resonance.md).

The Wiki's exact section-level materiality gating and schema-evolution proposal remain separately qualified; these rules define the native-kit behavior, not proof that all proposed gates were implemented or certified.

### Native deterministic enrichment

A kit MUST assess the target's actual native capabilities before writing an enrichment layer. Prefer native hierarchy, paths, relation traversal, typed properties, joins, grouping, aggregation, lexical/vector search or indexes and native compute. If native structure already answers a question, expose/reuse it; do not persist a second representation solely to label it enrichment. Implement only missing capabilities against the same identity using source evidence, not a generic graph or parser layered over every store.

The independent post-admission deterministic worker has these responsibilities, where evidence and supported capabilities permit:

- **Location:** group and expose supported native positions, hierarchy, membership and ordering; preserve original resolution and identifiers.
- **Relation:** retain observed native edges, discover explicit evidence-backed relationships and qualify only supported predicates. A similarity score is not semantic evidence. Do not manufacture an edge or rewrite an accepted relationship.
- **Proximity:** compute or reuse declared deterministic lexical/fuzzy/vector access on authoritative plus accepted machine knowledge only, where supported and useful. Identify the method, dimensions, normalization, input digest and compatibility space; unknown remains unknown. The vector profile for core certification is distinct from optional vectors at admission.
- **Evolution gating:** for kits implementing the evolution profile, independently hash authoritative/source logical units and accepted machine discoveries; compute a canonical logical knowledge digest that excludes derived access, gate state and resonance. Retain successful evaluation baselines separately from current digests; a change in one domain must not self-trigger another. A physical source version/span digest is not a logical knowledge digest. Declare granularity, canonicalization and profile/version; use target-native change detection where sound. Core kits still require deterministic identity, evidence and idempotence; this profile does not create a new UKC schema.
- **Ownership:** add only missing evidence-backed access values; do not delete, rewrite source/native observations, accepted findings or user content. Record provenance and rule/version. No-op on identical input. An initial accepted deterministic delta consumes touch 1 once; later maintenance of derived access does not consume another touch. Do not spend a touch merely to inspect already sufficient native structure.

Ordinary deterministic enrichment requires zero generative LLM calls. It may run asynchronously after acknowledged touch-0 admission, with independent work parallelized according to native limits and atomicity. Select affected items or verified pending units, not a recurring full-corpus semantic job. Report incomplete, unsupported and conflicting results; do not invent missing facts or mark unsuccessful work complete. The [native lifecycle example](../examples/native-lifecycle/README.md) illustrates the separation without prescribing a target library or language.

### Block grouping

A kit MUST support evidence-backed, navigable grouping of knowledge blocks where the source supports grouping. This is a framework requirement, not a prescription for a particular parser or database. The enricher at touch 1 evaluates native grouping first, reuses it where sufficient, and may improve or extend it deterministically when useful. Preserve the original hierarchy, ordering, values, identities and provenance; additional grouping must not overwrite them. Record the grouping rule and the evidence supporting its boundaries and relationships. Report unsupported/not-applicable cases honestly.

For Start/End event streams, a matched Start(tag)…End(tag) pair defines a candidate block; containers may contain blocks and inline events fold into the nearest applicable block. A reader declares its stable unit-key convention (Start sequence or verified byte range). An incomplete or unmatched block remains ungrouped until supported; all original events and diagnostics remain preserved. Do not fabricate groupings or delete ungrouped observations. Native AST, DOM or other already-grouped inputs need no redundant reconstruction, but may support useful additional groupings. Verify grouping and relationship behavior using actual observations and the common identity contract.

### Native maintenance

Maintenance is an independent target-specific operation, not another ingestion stage, an intelligence touch, or merely the enrichment command in dry-run mode. It checks the actual native store for coverage, source/version currency, identity and provenance integrity, grouping/link completeness, supported access values and ownership/hash consistency. Native constraints, integrity checks, change feeds, transactions, graph traversal, indexes, rebuilds, snapshots or equivalent target features are preferred to generic external shadow stores.

Provide inspect/audit without writes and explicit scoped reconcile/rebuild where supported. Report stale or unresolved evidence and distinguish missing, unsupported and conflicts. Rebuild disposable derived access from originals and retained accepted discoveries using native operations; only replace/remove derived entries with established ownership and only in an explicitly applied maintenance/reset operation. Never silently rewrite accepted knowledge, infer a missing finding, or revalidate a stale source claim. Preserve accepted discoveries and independent gate/resonance state unless an explicit reset selects those domains. All graph/projection state is disposable: a complete reset and reconstruction is a normal option, with originals and retained discoveries outside the destruction scope. Choose the simpler faster native reset/rebuild when appropriate; no compulsory branching, recovery service or incremental indexing algorithm.

Validate affected records and publish native results, use native atomicity/conditional writes or coherent serialization, and report incomplete outcomes. Ordinary audit, reconciliation and reset do not advance intelligence touches; re-admission starts at touch 0 and subsequent deterministic enrichment may run again. The examples and conformance checks demonstrate native behavior, not a universal mandated implementation.

Admission MUST be idempotent. A source version change must preserve evidence and supersession history and update only affected positions/edges. Concurrent writers must use transactions or a coherent serialization strategy, not silently overwrite accepted deltas. Unknown or ambiguous source read failures remain visible.

**Deterministic ingestion captures available knowledge once, not representations in sequence.** Use any faithful source-native reader to preserve naturally occurring values together in the common record, beside source evidence. Retrieval methods directly consume those fields; no AST→graph→vector or other staged translation. Missing computed values may be calculated independently from the common recorded inputs, if actually required, without reconstructing earlier methods. Compute expensive vectors or optional new relationships separately as needed. Reuse unchanged hashes, records and positions. A large folder scan is not a whole-corpus intelligence job. Rebuild indexes instead of designing expensive recovery machinery whenever source reconstruction is faster and preserves all accepted knowledge.

Do not invent a benchmark threshold: measure with real input size, wall time, memory, store size, and LLM-call count. The zero-required-LLM-call condition for ordinary ingestion, deterministic enrichment and routine maintenance is normative.

