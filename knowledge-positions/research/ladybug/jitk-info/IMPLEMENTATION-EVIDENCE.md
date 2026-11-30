# Native implementation continuation — 2026-11-30

Baseline branch: 8422e40. Universal extractor and serializer retrieved unchanged from quatrus-scratchpad 619967b9df02cf71a56c8697f4e3fab1eccbfaf0. Rust release build succeeded. Ladybug Python SDK 0.23.1, Arrow 26.0.1. No new branch or CI invocation.

## Reproduction (fresh disposable projection only)

```sh
python -m pip install -r requirements.txt
bash native-adapter/build.sh /path/to/pinned/quatrus-scratchpad /absolute/path/to/build
export JITK_LADYBUG_EXTRACTOR=/absolute/path/to/build/target/release/jitk-ladybug-native-adapter
python native-adapter/test_bulk.py
python native-adapter/test_pipeline.py /path/to/actual/source-directory
```

Use the existing CLI/MCP entry point with a **fresh** derived database path; do not open the old database with this candidate. Preserve original sources and accepted discoveries. No migration of historical discovery IDs is claimed.

## Observed tests

- Native COPY test: exact 1 MiB string, Unicode, separately committed emitter and writer, exact edge after reopen.
- Existing CLI using the shared extractor: two actual files (Ladybug README and the new native_observations.py source), 5,347 input bytes; 1,181 touch-0 records in 1.145 s, zero mandatory LLM calls. Repeat 0.0053 s; unchanged identities; independent checker zero issues, including after close/reopen.
- Deterministic enrichment: initial lexical vector touch 1, unchanged repeat did not advance touch; native cosine retrieval returned the same canonical ID.
- Native disk accounting: 14,958,592 bytes for this two-source slice. This is unacceptable amplification, not evidence of a space-efficient full implementation. Native diagnostics identify JItem storage and primary-key index/relationship storage for further investigation.
- Native probe 30,000 nodes and 29,999 edges: COPY 0.742 s, explicit transaction 7.398 s, autocommit 11.765 s in second measured run; exact relationships verified. At 1,000 nodes, COPY overhead exceeded row-wise methods. No universal batch threshold claimed.
- DELETE + CHECKPOINT: file grew from 3,616,768 to 4,804,608 bytes; native free-space accounting reported 733,184 reusable bytes. Physical shrink not demonstrated.
- Separate native probe with 30,000 INT64 keys and null FLOAT[512] versus null FLOAT[] each occupied 2,428,928 bytes; null fixed vectors alone are therefore not an established cause.

## Mandatory no-go gaps

Full SDF conformance remains unestablished. The integrated path still uses per-source operational staging and materializes a source's complete observations in memory; prove bounded streaming and multi-source batching. The existing writer's JSON record shape duplicates native values and graph edge evidence; inspect typed native schema and compact key representation before deciding on changes. Markdown native link projection and touch-1 block grouping, other parser types including Office/PDF and rendered DOM, graph sibling order, accepted finding reconstruction, MCP runtime and all conformance fixtures still require execution. Native free-page reuse over repeated maintenance cycles and full real corpus storage/integrity are unverified. Prior tests and reports refer to the old implementation, not the new candidate.

The upstream checkout is private in this environment. Its exact source files were retrieved through authenticated GitHub reads for compiling, not recreated or committed here. The build script requires the existing upstream checkout.

## Research-driven second iteration

The exact upstream documentation repository at db6b7c5300831d0b999f18022a311cf0dedf45b7 was ingested through the real shared extractor. The source manifest records all upstream revisions and scopes. Lexical questions returned actual native record IDs and source byte spans, saved in documentation-recall.json.

| Actual document corpus | Source bytes | Sources | Positions | Seconds | Database bytes | Independent checker |
|---|---:|---:|---:|---:|---:|---|
| Per-source Parquet COPY, 256 MiB buffer | 1,221,341 | 156 | 38,246 | 26.606 | 371,310,592 | 0 issues |
| Bounded native Arrow COPY, 1 GiB buffer | 1,221,341 | 156 | 38,246 | 13.818 | 169,451,520 | 0 issues |

The same corpus batched at 256 MiB native buffer reported a committed transaction followed by checkpoint failure, with a native recommendation to checkpoint rather than replay. This failure is preserved in batch-256mb-failure.log. The new transaction boundary follows that native remedy once; it does not blindly repeat a committed write. More memory is not a substitute for bounded batches; the current 16-file / 2 MiB input bounds do not yet limit expansion of one very large parser output.

The Rust SDK source files connection.rs, database.rs and query_result.rs yielded 17,028 positions, zero checker issues. The Python SDK source files connection.py, database.py and query_result.py initially encountered native overflow corruption; a fresh 1 GiB Arrow batch for the same three files admitted 16,790 positions, zero checker issues. No root cause is asserted. This is a selected SDK source scope, not the whole SDK.

The native Arrow parameter interface eliminates per-batch Parquet staging. Actual node and relationship COPY and exact 1 MiB string, Unicode, separate transactions and reopen were retested. The Markdown grouping fixture proved a touch-1 qualified part_of edge from matched native Start/End events, rerun unchanged, checker zero issues. Cross-source observed links are still unverified.

### Storage investigation

The typed native projection probe reused actual 38,246 documentation records, 38,090 relations, and all 156 native observations, and measured **31,993,856 bytes** versus 169,451,520 bytes. Canonical IDs and counts matched. The probe is not the production layout or proof of lossless logical reconstruction: native value references and typed relation evidence must be reconstructed through the established interface and verified. It demonstrates that physical representation, not only checkpointing, is the major remaining optimization opportunity. It does not authorize disabling the primary key or replacing the logical identity.

The previous no-go gaps remain wherever not explicitly resolved by these tests. Full SDF certification and user-installed MCP are not claimed.

## Integrated typed layout and actual lifecycle execution

The earlier typed projection probe is superseded by the integrated candidate. Native typed columns hold common record fields; only extra dynamic fields use JSON. Immutable native observations are retained once; ordered containment and native values are recovered deterministically. Typed relationships hold containment fields. The existing public logical interface remains unchanged.

All 38,246 canonical record IDs and complete logical records from the documentation corpus were compared against the prior JSON-heavy implementation: zero differences. The integrated full scan admitted 156 files (1,221,341 input bytes), 38,246 positions, zero mandatory LLM calls, in 11.3825 s. Native database size was 53,194,752 bytes, versus 167,981,056 bytes for the prior equivalent layout and 371,310,592 bytes for the first per-source attempt. Independent checking reported zero issues. See documentation-typed-scan.json, documentation-typed-verify.json and typed-roundtrip.json.

Native maintenance uses scoped set operations, bulk edge repair and vector updates in one transaction. An isolated copy of the full documentation database was reset: native counts became zero nodes/edges; file size remained 53,194,752 bytes. Rebuild restored 38,246 positions and 38,090 edges in 10.495 s; file grew to 60,219,392 bytes, zero checker findings. Native free-page telemetry is preserved in maintenance-cycle.json. Physical shrink is not demonstrated and must not be claimed.

The existing CLI and real stdio MCP suite ran against the integrated layout: ten tests passed, including independent corruption detection, multi-evidence behavior, stale-edge exclusion, reset, OKF roundtrip, 27 MCP operation declarations and real stdio. See typed-maintenance-tests.log. This is not verification of the user's installed MCP.

The Rust SDK src directory scan admitted 14 files / 69,341 positions in 12.916 s with zero checker issues and a 49,819,648-byte database. Actual deterministic position recall is retained in full-sdk-typed.jsonl. The Python SDK selected three-file scan passed as previously recorded; whole SDK source admission has not been established. Community research is source-linked Q&A, not a full raw community corpus ingestion. Other parser formats, prior DSH/Barely Passable comparative corpora, native physical reclamation, complete mandatory SDF acceptance, and the user's installation remain open. This candidate uses a fresh derived database, not an in-place migration.

## Update 2026-11-30 — c6d0eaa

The database sizes above are earlier measurements. Current: c6d0eaa stops decoding binary sources as text (docs corpus 82,337,792 to 42,827,776 bytes, measured by the round-2 fix agent), corrects the `extract.rs` pin and names a missing extractor. Mandatory failures remain (duplicated source text, large DSH corpus at the kit's 1024 MB buffer pool, no physical reclamation); PDF/Office untested; acceptance **NO-GO**. Details: [Round 2 lessons](../LESSONS-LEARNED-AND-APPLIED.md).

## 0.6.0 native structure boundary

See [Round 4 lessons](../LESSONS-LEARNED-AND-APPLIED.md#round-4--native-storage-not-serialized-knowledge-containers-060)
and [current evidence](../CONFORMANCE.md#addendum--060-native-typed-correction-2026-11-30).
The fox source is physically stored once in JNative.sourceText; logical positions
use spans. Direct native Tree-sitter structs materially improve the generic typed
mapping on a 10,000-node sample. Full real-corpus acceptance is no-go.
