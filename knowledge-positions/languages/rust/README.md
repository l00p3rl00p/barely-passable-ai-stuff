---
type: MarkdownDocument
title: "Rust — existing native components"
---
# Rust — existing native components
[Back to the SDF guide](../../SDF/README.md) · [Implementation cookbook](../../docs/implementer-guide.md)

The target-independent extractor and serializer now live here. Scratchpad retains the historical development evidence, not the active shared source. Do not rebuild the universal scanner when adding a target. The universal extractor and emitter source links were inspected at quatrus-scratchpad commit [268605b](https://github.com/l00p3rl00p/quatrus-scratchpad/commit/268605b); they identify actual code, not claims of current installed binary versions. Writer and enricher sources were subsequently inspected at [60a751dc](https://github.com/l00p3rl00p/quatrus-scratchpad/commit/60a751dcfc3d0130c8523e9764aa94a90f96d378).

| Component | Actual source | Status at inspected revision |
|---|---|---|
| Universal extractor | [extract.rs](extractor/extract.rs), [Cargo.toml](extractor/Cargo.toml) | Target-independent native extraction. |
| Shared serialization | [payload.rs](serialization/payload.rs), [Cargo.toml](serialization/Cargo.toml) | Storage-independent native parser observation serialization. |
| OmniGraph emitter | [lib.rs](https://github.com/l00p3rl00p/quatrus-scratchpad/blob/268605b/jitk/rust-scanner/omnigraph-writer/src/lib.rs), [Cargo.toml](https://github.com/l00p3rl00p/quatrus-scratchpad/blob/268605b/jitk/rust-scanner/omnigraph-writer/Cargo.toml) | Native serialization and bulk writes. |
| KP writer | [binary](https://github.com/l00p3rl00p/quatrus-scratchpad/blob/60a751dcfc3d0130c8523e9764aa94a90f96d378/jitk/rust-scanner/omnigraph-writer/src/bin/kp-omnigraph-writer.rs), [kp.rs](https://github.com/l00p3rl00p/quatrus-scratchpad/blob/60a751dcfc3d0130c8523e9764aa94a90f96d378/jitk/rust-scanner/omnigraph-writer/src/kp.rs) | Touch 0; adaptive keyset pagination for reads; oversized serialized outputs remain unwritten and reported. |
| KP enricher | [binary](https://github.com/l00p3rl00p/quatrus-scratchpad/blob/60a751dcfc3d0130c8523e9764aa94a90f96d378/jitk/rust-scanner/omnigraph-writer/src/bin/kp-omnigraph-enricher.rs) | [enrich.rs](https://github.com/l00p3rl00p/quatrus-scratchpad/blob/60a751dcfc3d0130c8523e9764aa94a90f96d378/jitk/rust-scanner/omnigraph-writer/src/enrich.rs): deterministic touch-1 stack grouping and part-of edges exist for Markdown parser events; completeness and failure recovery remain open. |

See the [review evidence](../../conformance/sdf-independent-review.md) for verification limits and the [capture](../../contracts/common-record.md), [lifecycle](../../core/lifecycle.md), [operations](../../contracts/public-operations.md) and [conformance](../../conformance/requirements.md) contracts for expected behavior. The older [Rust workspace](https://github.com/l00p3rl00p/quatrus-scratchpad/tree/feature/omnigraph-schema-init-9d2d6b/experiments/evolving-knowledge-context/GPT/jitk-omnigraph) remains a historical development reference. No current install, build or live database run is claimed here.

Historical candidate update: [239ae8c](https://github.com/l00p3rl00p/quatrus-scratchpad/commit/239ae8c082ffa63de417a2a4208b04725d23d461) broadens grouping beyond Markdown and exposes a grouping dry-run audit; it is not complete deterministic enrichment or native maintenance. The logical hash/accepted-discovery gates, proximity, broader reconciliation and actual Rust/native target tests remain open. See [capability map](../../docs/component-and-capability-map.md) and [lifecycle](../../core/lifecycle.md).

Current published OmniGraph candidate: [6a69935](https://github.com/l00p3rl00p/quatrus-scratchpad/commit/6a699355a861eb4cdbc1a1dc5765e4d3a2ca855d), SDF 1.2.0 adapter and repair-only source changes; canonical and legacy protocol tests passed, native compile/runtime still pending for that revision. The earlier [08203ee](https://github.com/l00p3rl00p/quatrus-scratchpad/commit/08203ee191d641023e401855d360c5f13ca1d9cc) documented native isolated enrichment/retrieval/repair/replay and 16 passing Rust library tests. Do not extrapolate them to full conformance or SDF 1.3.0. See the [current capability inventory](../../docs/component-and-capability-map.md).

Historical source review of 60a751dc: the commit reports 75,986 writer records, 75,712 touch-1 records and 11,850 part-of edges from its own graph run, with three oversized outputs unwritten. This is reported evidence, not a fresh database run. Writer `kp.rs:232–246` returns success despite counted blocked oversized records. Enricher `enrich.rs:173–191` rebuilds a full row with empty legacy aliases and does not update the embedded UKC extension with new block and relation fields; `:195–210` can separate touch changes from edge writes across batches. Test preservation, restart recovery, idempotent relationship completion and complete admission before claiming conformance.


## Lessons learned — December 17, 2026: building Rust reliably

Historical control: [Ladybug 0.6.21](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/552395d1aaae41765004fe492c68616b8e5f5579). [macOS control run](https://github.com/l00p3rl00p/barely-passable-ai-stuff/actions/runs/50054409960) passed Python packaging and bytecode compilation, producing an artifact. It did not compile the separate native extractor. Its installer explicitly reuses an existing extractor and only builds from verified source when necessary. This is sound component reuse, not a shortcut.

Earlier PR22 build review measured Linux cold development 117s, unchanged 0.51s, parent-to-head 3.42s; cold release 228s, unchanged 0.26s, one-line release reversal 71.2s (636/637 units reused). Separate scratch targets repeated dependency work. Preserve development caches and reserve release optimization for release verification.

### Deep analysis (QDocker Compose deep-analysis skill)
| Method | Finding |
|---|---|
| 5 Whys | Missing native archive triggers source compilation. |
| Fishbone | Dependency acquisition, environment and orchestration dominate. |
| FMEA | Automatic source fallback creates avoidable failure. |
| Fault tree | Build failures do not establish application code defects. |
| Event tree | Missing archive cascades into OpenSSL 4 versus 3 conflict. |
| Pareto | Dependency acquisition and duplicate workflow configuration are immediate blockers. |
| Value stream | Recompiling unchanged components wastes time. |
| SIPOC | Dependency preparation and application compilation need distinct verified boundaries. |
| 8D | Preserve historical control and transfer successful practices. |
| Barrier analysis | Verify required native artifacts before application compilation. |

### Build practice
- Use official [Cargo workspaces](https://doc.rust-lang.org/cargo/reference/workspaces.html) and [build cache](https://doc.rust-lang.org/cargo/reference/build-cache.html). Independently buildable packages can share a target directory and link into one executable. Community reports of workspace reuse are consistent with this; no community timing is a guarantee.
- Reuse verified compiled native libraries; pin platform, architecture, dependency version, toolchain and compatible build configuration. Use existing libraries rather than rewriting them.
- Keep existing extractor and serialization package boundaries; Universal Access, Scanner, Neuron Connector, KP Writer, Deterministic Enricher, Maintainer, Retrieval and MCP runtime are functional responsibilities, not a mandate for eight new crates. Split further only when evidence warrants it.
- Prepare the official Ladybug engine before compiling the application. Match Cargo.lock; verify checksum; stop on missing or incompatible artifacts instead of silently compiling the engine from source. Source builds are an explicit separate operation.
- The previous review verified the Apple Silicon 0.23.1 archive SHA256 eded81f952d251e092fdf6b486f2db98db7e369a0731755166b7c9f2b0befb01, not execution on macOS. Consult the [locked build script](https://docs.rs/crate/lbug/0.23.1/source/build.rs) and [release](https://github.com/LadybugDB/ladybug/releases/tag/v0.23.1); these pages were inaccessible in the latest web check. Do not invent a cache layout.
- Keep one persistent compatible target directory. Build existing packages independently, then link the MCP using locked dependencies. Use development profile for iteration; record timings, verify unchanged rebuild, binary architecture, version and artifact. Preserve logs on failure. Do not claim operational acceptance from compilation alone.
- Current workflow duplicated LBUG environment keys and cache steps; remove duplicates. Actual earlier macOS build fell back after HTTP 404 and selected OpenSSL 4.1.1 where 3.x was required. No evidence that the historical native extractor was compiled by the control workflow.
- Preserve SDF behavior and existing names. No application redesign solely to fix build orchestration. Verify MCP discovery and real authoritative database behavior separately from build success.
