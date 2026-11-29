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
| Enricher | 1 | Deterministic block grouping, structure and supported evidence-backed fields; no manufactured facts. |
| Intelligence enrichment | 2, 3 | Qualified later semantic deltas; after 3 freeze payload and grow outward through new knowledge and supported links. |

Reads, retrieval and reconstruction do not consume touches. A verified source-version change opens a new epoch. Existing native relations are available without additional enrichment. Grouping an incomplete event stream must not erase the admitted native observations. A cluster created during deterministic enrichment starts at touch 1; a mere admission grouping identifier is not itself enrichment. Preserve source-change rejection and evidence history. OKF interchange uses upstream lifecycle vocabulary; internal lifecycle representations may differ if stale source evidence cannot be treated as current. The legacy Python reference retains its historical admission/status behavior until an explicitly tested compatibility change; it is not proof of this updated lifecycle.

### Native evolution and ownership

The optional [knowledge asset evolution profile](../Knowledge-Asset-Evolution-Spec-v1.6.3.md) separates authoritative source/author fields, accepted intelligence discoveries, deterministic derived access metadata, and operational state. These are logical ownership domains on the same identity, not separate knowledge stores. A native database kit MUST NOT require Markdown sentinel headings or Python to implement them.

- **Touch 0:** initialize lifecycle and the optional empty resonance state; preserve native observations, existing accepted knowledge and existing operational state on repeat admission. No semantic enrichment or reinforcement.
- **Touch 1:** evaluate native structure, then add only missing supported structure and deterministic access values on the selected item. Record evidence and rule/version; retain supplied values, source bytes, native relationships and accepted AI discoveries. Compute proximity only where supported and useful; declare its profile and knowledge-input digest, excluding generated/operational data.
- **Touches 2/3:** admit only new, materially useful discoveries from actual relevant work, with source/version, provenance and qualification. Restating knowledge, refreshing derived indexes, reading and recording use are not enrichment. Advance a touch only on an accepted substantive delta, once, with its committed payload. The budget is a ceiling, not a schedule.
- **Evolution:** independently track author/source and machine discovery hashes at the declared logical unit/section granularity. A physical digest is source evidence, not the logical knowledge gate. A logical knowledge digest covers authoritative fields and accepted discoveries, excluding derived access metadata, gate state and resonance. Compare author baselines to current values, assess materiality, update only affected knowledge; preserve valid unaffected discoveries. Changed evidence that cannot be qualified stays explicitly unresolved. A verified source-version change starts a new epoch; never silently retain stale evidence as current.
- **Commit and recover:** atomically persist accepted deltas, associated evidence, touch state and successful assessment baselines (or use a coherent native transaction/serialization and recoverable reconciliation strategy). Failed/uncertain assessments do not advance the baseline or touch. Repeating unchanged input is a no-op; machine writes and reinforcement must not trigger their own enrichment. Derived projections may be rebuilt from original sources and retained accepted discoveries without re-reasoning.
- **Resonance:** independent optional learned-use metadata; activation is read-only and successful independent retrieval alone reinforces it. See the [profile](../docs/resonance.md).

The Wiki's exact section-level materiality gating and schema-evolution proposal remain separately qualified; these rules define the native-kit behavior, not proof that all proposed gates were implemented or certified.

### Block grouping

A kit MUST support evidence-backed, navigable grouping of knowledge blocks where the source supports grouping. This is a framework requirement, not a prescription for a particular parser or database. The enricher at touch 1 evaluates native grouping first, reuses it where sufficient, and may improve or extend it deterministically when useful. Preserve the original hierarchy, ordering, values, identities and provenance; additional grouping must not overwrite them. Record the grouping rule and the evidence supporting its boundaries and relationships. Report unsupported/not-applicable cases honestly.

For Start/End event streams, a matched Start(tag)…End(tag) pair defines a candidate block; containers may contain blocks and inline events fold into the nearest applicable block. A reader declares its stable unit-key convention (Start sequence or verified byte range). An incomplete or unmatched block remains ungrouped until supported; all original events and diagnostics remain preserved. Do not fabricate groupings or delete ungrouped observations. Native AST, DOM or other already-grouped inputs need no redundant reconstruction, but may support useful additional groupings. Verify grouping and relationship behavior using actual observations and the common identity contract.

Admission MUST be idempotent. A source version change must preserve evidence and supersession history and update only affected positions/edges. Concurrent writers must use transactions or a coherent serialization strategy, not silently overwrite accepted deltas. Unknown or ambiguous source read failures remain visible.

**Deterministic ingestion captures available knowledge once, not representations in sequence.** Use any faithful source-native reader to preserve naturally occurring values together in the common record, beside source evidence. Retrieval methods directly consume those fields; no AST→graph→vector or other staged translation. Missing computed values may be calculated independently from the common recorded inputs, if actually required, without reconstructing earlier methods. Compute expensive vectors or optional new relationships separately as needed. Reuse unchanged hashes, records and positions. A large folder scan is not a whole-corpus intelligence job. Rebuild indexes instead of designing expensive recovery machinery whenever source reconstruction is faster and preserves all accepted knowledge.

Do not invent a benchmark threshold: measure with real input size, wall time, memory, store size, and LLM-call count. The zero-required-LLM-call condition for ordinary ingestion is normative.

