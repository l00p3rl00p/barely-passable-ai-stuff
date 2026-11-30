# Ladybug JITK engineering knowledge

**Current candidate 0.6.0:** native typed storage replaces serialized storage containers; see [current evidence](IMPLEMENTATION-EVIDENCE.md), [lessons](../LESSONS-LEARNED-AND-APPLIED.md#round-4--native-storage-not-serialized-knowledge-containers-060), and [upgrade](../MCP-UPGRADE.md#060-clean-rebuild-upgrade). Historical research artifacts below are evidence, not runtime inputs, payload stores or an installation path. Do not create a new auxiliary knowledge store.

This directory is the durable source-linked investigation record. `questions.jsonl` is directly queryable by ID or text, with stable source links and evidence classes. It contains research-derived answers, actual full documentation and Rust SDK source-directory admission/recall evidence, and selected Python SDK admission evidence. Community posts are leads; official source and actual native execution establish behavior.

## Reproduce
```sh
python -m pip install ladybug==0.23.1 pyarrow==26.0.1
python jitk-info/native_probe.py 1000
python jitk-info/native_probe.py 30000
python jitk-info/recall.py checkpoint
```

The probe creates isolated disposable databases, compares autocommit, explicit transaction and Parquet COPY, verifies exact edges and contents, deletes half the rows, checkpoints, and reopens. It is engine evidence, not SDF conformance. It uses generated benchmark rows rather than the real JITK corpus.

## Architecture constraints

- Shared extractor and serializer: quatrus-scratchpad revision `619967b9df02cf71a56c8697f4e3fab1eccbfaf0`. No local duplicate parser may be substituted. The adapter is a transport seam, not a replacement extractor.
- Use native COPY for large fresh batches; native set-based updates for changed items. Evaluate small transaction overhead independently. No per-event commits or forced checkpoints. Scope and byte bounds are explicit; operational batching is not knowledge grouping.
- Native emission ends with native acknowledgement. KP writer independently projects stored output, including source and observed hierarchy. No readback/receipt/repair belongs to the emitter. Pass-0 independent checker compares exact native payload, ordered graph endpoints and canonical IDs.
- Enrichment and maintenance independently use native graph, text and vector capabilities where verified. Touch 0 is immediately usable, no mandatory embeddings. Maintain author / accepted-machine hash gates and touch budgets. Native disk_size_info and fsm_info expose allocation and reusable pages; checkpoint is not a vacuum promise.
- Current branch remains nonconformant until actual universal extractor integration, writer, independent checker, enrichment, maintenance and real corpus checks pass. The candidate adapter is wired to the existing CLI Kit; real stdio MCP tests passed; the user-installed MCP is not verified. No previous local-reader fallback remains. See IMPLEMENTATION-EVIDENCE.md for executed tests and no-go gaps.
