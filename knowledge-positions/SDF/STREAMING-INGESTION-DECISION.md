# Streaming ingestion — architecture decision and implementation rationale

## Decision
Access → Parse → Emit (OKF-compatible in-memory stream) → KP construction → native destination writes → acknowledged source completion. Maintenance and enrichment are independent of the write critical path. Preserve native fields and provenance in the destination, not in a separate intermediate store.

## Why
Earlier JSON/JSONL/XML staging caused disk churn and repeatedly became a de facto database when agents preserved or depended on supposedly temporary files. Do not recreate that architecture. Source inventory JSONL is a distinct human-facing export, not staging. Authoritative sources remain recoverable; failed ingestion can be recomposed from them.

## Implementation
- Inspect actual parser input/output behavior: incremental reading, whole-document requirements, output callbacks, allocation and release. Do not pretend that chunking output makes a whole-document parser incremental. Never split arbitrary bytes where parser semantics require context.
- Emit is a pipe, not a repository. Reuse Arrow in-memory record batches/streaming where compatible; use Agent Gateway for remote routing where needed, not storage. Avoid redundant serialization, copying and disk writes.
- Consume completed batches immediately; preserve order and source identity. Distinguish batch completion, parser source completion, emitter drain, writer drain and native commit acknowledgment. Failure is not completion.
- Bound in-flight memory across concurrent producers and consumers. Use actual available memory and measured allocations; leave approximately 20% of available headroom at admission (human example: 10 GiB available permits up to 8 GiB additional work). Reevaluate dynamically, pause producers under pressure and resume when capacity returns. Account for shared buffers and concurrent reservations; do not impose arbitrary source-size caps. Investigate parser allocations that cannot be governed incrementally.
- Write continuously using native supported batches/transactions; no intermediate observation persistence transaction solely for staging. Preserve necessary native information as part of destination admission. Native commit-required work remains synchronous; defer optional maintenance/indexing only where the native engine supports it. Completion triggers eligible independent maintenance, not a synchronous cleanup requirement.
- Reuse existing build artifacts and test binaries when unchanged; compile changed code incrementally.

## Acceptance: production breadcrumb and operational reality test
Trace actual source → parser → emitter → writer → native readback, including batch and source completion, native payload fidelity, position values, and acknowledgments. Exercise multiple batches, slow consumer/backpressure, failure before completion, four identical admissions, changed source and independent maintenance. Prove no staging files/store and no false completion; disconnect a boundary and require failure. Measure start/end events, first write, final acknowledgment, peak memory, disk writes and maintenance separately. Use actual native engine behavior; report unsupported capabilities and unverified assumptions. Do not claim completion from isolated library tests.

Status: architectural decision confirmed by human; implementation and runtime acceptance pending.

## Writer realization: extend OKF Core, do not recreate it
OKF Core is the foundation of the KP writer, not merely a serialization dependency. Reuse its in-memory Document, Frontmatter, ConceptId, source/provenance, temporal, link, heading and section capabilities where applicable. Map existing native parser values directly; preserve all remaining fields in extensions. Supplement only missing JITK positional semantics, deterministic identity, missing vector computation, resonance and native destination admission. Never recompute supplied values or parse an already structured record again merely to satisfy a local representation. No mandatory Markdown/YAML files or bundle directory. Library lifecycle/diff facilities are candidates for independent maintenance, not the write critical path.

Implementation acceptance: inventory actual pinned library APIs and current custom functions; classify each as reuse, supplement or necessary destination adapter, with exact code evidence. Carry the structured OKF object forward rather than unwrap it into the original payload and rebuild it. Verify native readback, fidelity, all applicable positions, completion and failure through the production breadcrumb/ORT. Measure parse-only and parse-start-to-final-ack elapsed time separately; target total <= 1.2 × parse-only elapsed time, with fixture size and transaction overhead disclosed. Reuse build artifacts. No claim of runtime acceptance until executed.
