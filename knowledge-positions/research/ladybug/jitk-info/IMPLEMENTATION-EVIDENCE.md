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
