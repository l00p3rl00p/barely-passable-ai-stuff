# Ladybug real-corpus acceptance and lessons — 2026-11-29

This is target-specific execution evidence, not a change to the SDF. Framework pin: restored SDF 1.3.0 at 1e9a3a88dd721d3dad9e617f1cbaf831260ec034 (same specification tree as 29ab4d1). Implementation 0.3.0. Python 3.12, real-ladybug 0.15.3, native Tree-sitter grammars. No JavaScript runtime or historical proof-of-concept dependency.

## Corpus and observations

Authoritative Git checkouts, not synthetic fixtures:
- barely-passable-ai-stuff: 29ab4d1b7e0730b422e9bbe736ae4498166a0046, 189 tracked files.
- qdev-dsh-plugins: 33a54dd9bbeaf8388d4bba4e1a792e4d4bd88f96, 194 tracked files.

Initial simultaneous full scans terminated with native segmentation faults at approximately 75–83 seconds. Attempting an independent CLI search while a writer owned the database raised a native WAL error. The incomplete derived projections failed native WAL recovery; the original sources remained unchanged. No recovery flags bypassed native integrity. The corrected full DSH scan persisted 194/194 sources, 26,866 positions, no failures, 196.554 seconds, zero LLM calls. A previous reader-only run completed 194 sources and 19,258 positions but did not parse JS/TS, so it is not a substitute for the corrected run.

The generated DSH client (681,895 source bytes) produced a 57.7 MB serialized tree under the initial overly granular position mapping. It was successfully admitted under the corrected declaration-unit mapping and lossless compressed native storage in 39.109 seconds, 3,272 positions, zero LLM calls; reopening and reading the native observation recovered the exact 681,895-byte root and 3,271 units in 5.55 seconds. Native observation contains all emitted syntax-tree nodes and their coordinates/flags/field labels, while the positions represent chosen useful declarations. Do not interpret the position count as the native syntax node count.

## LLM investigation through the public CLI only

No direct database queries, MCP transport, direct source-file reads or external proof-of-concept execution were used in the knowledge investigation. The initial three-file code investigation located exact named functions `createDetector`, `emit`, and `startMeasurement`, traversed observed contains edges, resolved exact original code and recovered the core-independence test assertions. Touch was 0. The source evidence supports synchronous and asynchronous consumer isolation in emit; actual SOUP tests were not executed, so no claim about their runtime result.

The LLM submitted a qualified two-source discovery about the consumer-isolation boundary through enrich; receipt touch 2, two evidence references, immediately searchable, two derived_from edges, selected verification valid. These facts are based on the actual source and test assertions, not LLM-generated source. No new knowledge was written into either original repository. A subsequent public reset_knowledge of the three original sources completed in 2.47 s: 582 old positions removed, 148 rebuilt under the corrected declaration mapping, one durable finding retained and relinked, no unresolved findings or failures. The exact same emit identity restored touch 2 and selected verify returned valid in 1.01 s. In a public JSON-lines session without MCP, lexical and native vector retrieval both returned that identity, exact source resolution took 0.005 s, explicit resonance reinforcement registered count 1, activation returned the same ID, and touch remained 2. First session search took 0.643 s, subsequent vector search 0.043 s. Reachability and evidence are verified, not semantic embedding quality.

Full DSH independent native health audit completed (26,866 active records, zero issues, 36.260 s); the former per-position-query audit did not return within 20 s. The replacement downloads a single native graph snapshot and independently compares source/parser observations, records, vectors, and relationships. Full DSH count query `onDrift`, lexical: 13 distinct admitted position identities, coverage complete for 194 source receipts (zero missing, absent, stale or unreadable sources), 1.264 s. Exact name `emit` returned three distinct source pointers in 2.06 s, including drift.mjs; resolving the drift function took 1.154 s. A count on a three-file partial project reports unknown total with observed matches and missing 191 sources, rather than a falsely exact count.

The SDF README was ingested individually (138 positions, 1.373 s, zero LLM) and its SDF 1.3.0 release and First Law navigation recovered at touch 0. The MCP operations contract was retrieved through public CLI and used to implement the new answer operation.

## Lessons applied

| Observation | Target correction | Evidence / remaining boundary |
|---|---|---|
| Native concurrent open is unsafe | POSIX exclusive ownership guard; competing CLI receives typed database_busy | Reproduced blocked response; no second database object created. Native docs: https://docs.ladybugdb.com/concurrency/. Cooperative CLI released the owner after each source: actual second process retrieved first contract in 0.662 s while seven-source scan remained active; completed in 3.124 s. No concurrent database instances. Standard noncooperative scan/MCP cannot publish across processes until owner releases. |
| Native WAL/checkpoint errors at corpus scale | Bounded buffer pool, two native threads, checkpoints at source and relation boundaries and before completion; no WAL bypass | Full DSH scan succeeded and reopened; Barely Passable initial full receipt did not reopen. A separate later write failure coincided with /tmp at 100% capacity; failed derived projections moved to a larger volume. The engine may not be solely at fault; the original sources are intact. Native bulk UNWIND edges and native COPY experiments were rejected after crashes/regressions; no unverified bulk path retained. https://docs.ladybugdb.com/cypher/transaction/ |
| Real JS/TS code was previously opaque | Native Tree-sitter parsing with actual source-coordinate observations, full emitted syntax tree retained; no Node execution | Exact named code retrieval and source resolution at touch 0. |
| Large observations caused enormous native query payloads | Lossless compressed chunk representation within native Ladybug tables, hash and ordinal checks, cleanup on reset | Actual 681,895-byte generated source, chunk round-trip test. Physical chunking is not a second logical record or store. |
| Repeated whole-graph read/reparse was expensive | Restrict link reconciliation to candidate inline records and receipts; exact search filters native candidates; selected verify scopes selected IDs; cache per-source parser verification in maintenance | Native regression tests; selected real-code verification about 1.1 s. Full DSH native health audit passed; full Barely Passable health audit remains unverified. |
| 1.3.0 adds deterministic answers | All 27 operations declared; answer uses existing public primitives/native count and preserves evidence/coverage. CLI request and MCP use the same seam | Exact count, bounded list including declared limit, zero, no-op read, stale and unknown coverage tests; actual full DSH query. Receipt counts are independently compared to active native position counts. |
| Runtime independence | Python-only installation in fresh virtualenv with no Node on PATH, only runtime files and declared pinned dependencies | Native, CLI session and stdio integration tests passed. No historical proof-of-concept artifacts installed or invoked. This is implementation evidence, not a new universal framework requirement. |

## Full Barely Passable corpus recovery and reopen

The final full scan admitted all 189 source receipts and 65,083 positions, but exhausted the buffer pool during final native relationship reconciliation. With JITK_LADYBUG_BUFFER_MB=1536, a repeat public admin scan recognized all 189 receipts as unchanged, completed reconciliation in 58.12 seconds with zero failures and zero LLM calls, and checkpointed without a pending WAL. A fresh public CLI process reopened the database and returned an exact lexical First Law count of 68; coverage was complete for 189/189 expected sources with zero missing, absent, stale, unavailable or native count mismatch sources. The initial admission took approximately 449 seconds; total admission plus reconciliation was approximately 507 seconds. This is not a successful one-pass latency estimate, nor proof of full graph health or crash durability.

## Independent red team after real-corpus corrections

Independent native tests verified pre-scan unknown count, complete exact counts and empty results, bounded lists, unknown vector population at touch 0, stale-source coverage, exact large chunk round trip after reopening, missing chunk corruption rejection, native count mismatch detection, and concurrent separate-process cooperative reads while a five-source scan was still active. No proof-of-concept runtime dependency was found. Reviewer identified standalone cooperative scan missing an admin guard; corrected and independently retested before native database creation. Latest independent audit retest injected missing edge/vector and corrupted native parser payload; fresh status reported the issues, authorized repair restored the edge/vector, post-repair verification passed without touch advance, and corrupted payload remained explicitly invalid.

## Current disposition

SDF-ID-01 passes pinned identity checks after the final current-spec rerun. The 27-operation seam tests and targeted native regressions pass. Whole SDF-MCP-01 and UKC certification remain unverified; universal scanner coverage, optional import/privileged operations, general crash recovery, full Barely Passable maintenance, inbound structured relationship admission and simultaneous access during an individual source write are not certified. Cooperative source-boundary availability is demonstrated. Raw source ingestion and independent target operation are distinct from deployment of the native engine or any external runtime. Do not claim conformance from method demonstration alone.

## Reproduce

Install only requirements.txt in Python 3.12. Clone each authoritative repository, choose a separate database outside source root, and execute:

    python jitk_ladybug.py --db /tmp/project.lbdb --root /absolute/project --authority project --admin scan
    python jitk_ladybug.py --db /tmp/project.lbdb --root /absolute/project --authority project request '{"operation":"answer","args":{"scope":{"project":"project"},"question":{"kind":"count","query":"onDrift","method":"lexical"}}}'
    python test_ladybug.py
    python test_mcp_seam.py

Set JITK_SCAN_PROGRESS=1 for per-source progress on stderr. For cooperative mode, add --admin --cooperative before scan; waiting public CLI readers use --wait-lock. Use a durable filesystem with sufficient free capacity for database, WAL and shadow checkpoints. The source directory remains authoritative. Preserve durable discovery journal; rebuild disposable projections on an unrecoverable native failure rather than bypass integrity checks.
