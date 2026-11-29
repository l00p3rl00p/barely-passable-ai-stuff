---
type: MarkdownDocument
title: "Rust — existing native components"
---
# Rust — existing native components
[Back to the SDF guide](../../SDF/README.md) · [Implementation cookbook](../../docs/implementer-guide.md)

The active native Rust implementation lives in a separate development workspace. Do not rebuild the universal scanner when adding a target. The universal extractor and emitter source links were inspected at quatrus-scratchpad commit [268605b](https://github.com/l00p3rl00p/quatrus-scratchpad/commit/268605b); they identify actual code, not claims of current installed binary versions. Writer and enricher sources were subsequently inspected at [60a751dc](https://github.com/l00p3rl00p/quatrus-scratchpad/commit/60a751dcfc3d0130c8523e9764aa94a90f96d378).

| Component | Actual source | Status at inspected revision |
|---|---|---|
| Universal extractor | [extract.rs](https://github.com/l00p3rl00p/quatrus-scratchpad/blob/268605b/extractor-review/extract.rs), [Cargo.toml](https://github.com/l00p3rl00p/quatrus-scratchpad/blob/268605b/extractor-review/Cargo.toml) | Target-independent native extraction. |
| OmniGraph emitter | [lib.rs](https://github.com/l00p3rl00p/quatrus-scratchpad/blob/268605b/jitk/rust-scanner/omnigraph-writer/src/lib.rs), [Cargo.toml](https://github.com/l00p3rl00p/quatrus-scratchpad/blob/268605b/jitk/rust-scanner/omnigraph-writer/Cargo.toml) | Native serialization and bulk writes. |
| KP writer | [binary](https://github.com/l00p3rl00p/quatrus-scratchpad/blob/60a751dcfc3d0130c8523e9764aa94a90f96d378/jitk/rust-scanner/omnigraph-writer/src/bin/kp-omnigraph-writer.rs), [kp.rs](https://github.com/l00p3rl00p/quatrus-scratchpad/blob/60a751dcfc3d0130c8523e9764aa94a90f96d378/jitk/rust-scanner/omnigraph-writer/src/kp.rs) | Touch 0; adaptive keyset pagination for reads; oversized serialized outputs remain unwritten and reported. |
| KP enricher | [binary](https://github.com/l00p3rl00p/quatrus-scratchpad/blob/60a751dcfc3d0130c8523e9764aa94a90f96d378/jitk/rust-scanner/omnigraph-writer/src/bin/kp-omnigraph-enricher.rs) | [enrich.rs](https://github.com/l00p3rl00p/quatrus-scratchpad/blob/60a751dcfc3d0130c8523e9764aa94a90f96d378/jitk/rust-scanner/omnigraph-writer/src/enrich.rs): deterministic touch-1 stack grouping and part-of edges exist for Markdown parser events; completeness and failure recovery remain open. |

See the [review evidence](../../conformance/sdf-independent-review.md) for verification limits and the [capture](../../contracts/common-record.md), [lifecycle](../../core/lifecycle.md), [operations](../../contracts/public-operations.md) and [conformance](../../conformance/requirements.md) contracts for expected behavior. The older [Rust workspace](https://github.com/l00p3rl00p/quatrus-scratchpad/tree/feature/omnigraph-schema-init-9d2d6b/experiments/evolving-knowledge-context/GPT/jitk-omnigraph) remains a historical development reference. No current install, build or live database run is claimed here.

Current candidate update: [239ae8c](https://github.com/l00p3rl00p/quatrus-scratchpad/commit/239ae8c082ffa63de417a2a4208b04725d23d461) broadens grouping beyond Markdown and exposes a grouping dry-run audit; it is not complete deterministic enrichment or native maintenance. The logical hash/accepted-discovery gates, proximity, broader reconciliation and actual Rust/native target tests remain open. See [capability map](../../docs/component-and-capability-map.md) and [lifecycle](../../core/lifecycle.md).

Source review of 60a751dc: the commit reports 75,986 writer records, 75,712 touch-1 records and 11,850 part-of edges from its own graph run, with three oversized outputs unwritten. This is reported evidence, not a fresh database run. Writer `kp.rs:232–246` returns success despite counted blocked oversized records. Enricher `enrich.rs:173–191` rebuilds a full row with empty legacy aliases and does not update the embedded UKC extension with new block and relation fields; `:195–210` can separate touch changes from edge writes across batches. Test preservation, restart recovery, idempotent relationship completion and complete admission before claiming conformance.
