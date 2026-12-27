# Xberg Touch-0 reference versus ingestion — paired writes

**2026-12-27. Outcome: shared construction passes; Ladybug persistence does not yet preserve all compared KP values across custody modes. OmniGraph was not executed.** This is the isolated experiment branch, not a change to PR #30's application behavior.

## Reproduce and inspect

- [Workflow run 52142733377](https://github.com/l00p3rl00p/barely-passable-ai-stuff/actions/runs/52142733377), job 161235229955, completed successfully.
- [Original evidence artifact 17989857175](https://github.com/l00p3rl00p/barely-passable-ai-stuff/actions/runs/52142733377/artifacts/17989857175): both physical databases, emitted observations, constructed positions and IDs, persisted KP and native readbacks, measurements for each pair.
- [Harness](examples/custody_pairs.rs): calls the actual Xberg access/parse and existing in-memory writer construction; the reference experimental path removes only the retained original text observation (ordinal -1) before direct native write. This bypasses MCP; it does not establish production MCP mode selection or retrieval conformance. Each mode starts from the same database fixture and writes the same original independently. The original source SHA-256s are recorded in the run.
- Release compilation: 7m51.110s wall time; paired writes/inspection step approximately 3.25s wall time, including fixture reset, database open, diagnostics and evidence output. No Docling comparison was run.

## Measurements

| Original | Mode | Access ms | Parse/emit ms | KP construction ms | Ladybug write ms | Readback ms | KPs | Edges | Mapped vectors | Physical DB bytes |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| paper-2.md | Ingest | 0.035 | 1895.558 | 3.860 | 74.359 | 138.247 | 285 | 284 | 17 | 3747840 |
| paper-2.md | Reference | 0.035 | 119.837 | 3.856 | 79.279 | 138.011 | 285 | 284 | 17 | 3620864 |
| sample.pdf | Ingest | 0.034 | 101.335 | 0.155 | 22.565 | 22.441 | 3 | 2 | 1 | 823296 |
| sample.pdf | Reference | 0.032 | 103.568 | 0.144 | 22.869 | 22.990 | 3 | 2 | 1 | 794624 |

Single measurements in fixed order; cold versus warm initialization was not isolated, so the Markdown parse timing difference is not evidence that reference parses faster. Mapped vector counts are construction measurements, not full vector readback equivalence.

## Actual differences — inspect the saved files

The parsed emitter JSON objects are exactly equal after JSON parsing (raw serialization ordering differs). Constructed KP position files and ID files are byte-identical for both original pairs. Persisted active ID sets match all expected IDs.

The saved Ladybug readback compared 13 fields keyed by canonical ID. Ten fields are identical in both modes: ID, kind, unitKey, startByte, endByte, lexical, version, touch, nativeId, name. The three differing fields:

| Field | Markdown KPs differing (of 285) | PDF KPs differing (of 3) | Difference |
|---|---:|---:|---|
| startChar | 182 | 2 | Computed in ingest, null in reference |
| endChar | 182 | 2 | Computed in ingest, null in reference |
| spanHash | 181 | 1 | Computed in ingest, null in reference |

Both modes retain one JNative observation and identical chunk counts (Markdown five, PDF one). The ingest observation additionally contains a source-text row; reference does not. The DB size savings were 126976 bytes (Markdown) and 28672 bytes (PDF), including native database overhead. Those sizes do not imply a general retention ratio. This proves an actual custody difference but not that all reference fields are preserved or that only custody differs at readback.

## Cause and engineering lesson

In [Ladybug writer](../../../research/ladybug/writer/lib.rs), `items(s)` computes original character coordinates and evidence span hashes using `source_text(s)`, which reads the retained observation row at ordinal -1. Removing the row to select reference therefore inadvertently disables derivation of these KP values. The experiment confirms that parsing and construction of the compared position data can be identical; the gap appears at destination persistence.

Calculate source-backed coordinates and hashes from the original while it is accessible during the shared Touch-0 construction/write boundary, independently of whether that original is retained. Persist the same KP values for either custody selection; retain the original only when ingestion is selected, with retrieval resolving the appropriate location. Reuse existing calculation; do not create another writer or database. This is a proposed correction, not an implemented fix.

**Remaining experiment:** inspect every relevant persisted field and vector/readback evidence after correction; verify actual answer/evidence resolution for both custody modes through the intended MCP when available; execute the same shared bundle against a configured OmniGraph instance. The successful job is not a successful complete experiment across both destinations, nor a proof that reference currently works offline. No production change was made by this report.
