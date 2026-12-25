# Knowledge writer: efficiency advice and suggested replacement

**Status: suggestion. Nothing here has been compiled, tested or benchmarked.** `rustfmt` parsed both
Rust files; that is the only check run. The 20% goal is a target this design is built for, not a result.

Two pieces of code accompany this advice:

| Piece | Use |
|---|---|
| `writer.rs` (this crate) | Full replacement for touch-0 writing. Works with any destination that can append Arrow batches. |
| Patch to `research/ladybug/runtime/src/admit.rs` | Smallest useful repair of the current writer, if the replacement has to wait. |

## Conclusion

The write path should be:

```text
original -> native parser -> Arrow columns -> one bulk append per group of sources
```

Three changes matter more than all others:

1. **Skip a source already recorded with the same bytes and parser before parsing it.** The current
   writer parses and rewrites everything on every repeat.
2. **Append instead of upsert.** A position ID already contains the source version, so a changed source
   can only produce new IDs. There is nothing to search for, merge into or deactivate.
3. **Commit many sources together, while parsing continues.** One commit per small file cannot meet the
   goal: 20% of the reported 1.21 ms parse is 0.24 ms, less than most single commits in the CI logs.

## The timing table does not support the conclusions drawn from it

- It is a **debug build**. The workflow ran `cargo test` without `--release`; the log says
  `unoptimized + debuginfo`. Our Rust is slowed; the database engine is a prebuilt library.
- It is the **fourth identical admission** of a 38-byte file, so it times work that should not happen.
- The file gives **two positions and one edge**. It measures fixed cost per statement and per commit,
  not throughput.
- "Parse" also contains the OKF round trip, a clone, a sort and a comparison, so it is not a parser-only
  baseline.
- Commit time ranged from about 0.07 ms to 137 ms between CI runs. Single samples cannot rank changes.
- Adding the 512-value vector made no visible difference at two rows (KP write about 22/10/10/10 ms
  before and after). It will matter at scale, where it is about 96% of the values sent per position.

## 1. Which operations are necessary?

| Current operation | Verdict | Reason |
|---|---|---|
| Hash the original bytes | Keep, once | It is the source version, and it decides the skip |
| Native parse | Keep, only for new bytes or a new parser | |
| Preserve all parser output | Keep, encode once | From borrowed output, inside the parser callback |
| Convert to OKF, convert back, compare | **Delete** | It compares an identity conversion with itself. `SDF/STREAMING-INGESTION-DECISION.md` forbids unwrap-and-rebuild, and `okf.rs` already produces OKF on read |
| Clone, recursively sort and stringify the payload to hash it | **Delete** | The digest is not reproducible anyway: it includes Tree-sitter `native_id`, a process address |
| Wrap every JSON value in an 8-column typed struct | **Delete** | No query filters inside it; every reader fetches and decodes the whole value |
| Delete observation rows, then insert them | Only when the parser changed | The chunk delete filters on an unindexed column, so its cost grows with the database |
| Position ID (UKC-ID-1) | Keep | Required. The four constant parts are hashed once per source |
| Span, author, logical and edge hashes per position | Move to enrichment | Optional profile in the SDF; computable from stored rows |
| 512-value vector | Move to touch 1 | The SDF calls vectors optional at admission; `enrich.rs` already computes them. **Owner decision, below** |
| Character offsets | Derive on read | Parsers report bytes |
| Copy the text of every nested span | **Delete** | Text is stored once; positions hold byte ranges into it |
| Edge `MERGE` with a hashed key | **Delete** | A child has one containment parent: `parent_id` + `ordinal` is the edge |
| Read back after writing | **Delete** | The commit acknowledgement is the evidence |

## 2. Which duplicate the database?

Merge-by-key searching, delete-then-insert, per-row edge keys, the typed value encoding, per-source
transactions and post-write verification. A bulk append plus one transaction covers all of them.
Primary-key checking belongs in the destination as a safety net, not as the routine deduplication method.

## 3. Identity, unchanged, updates and bulk writes

`kp_source` is an append-only log: key, version, parser, sequence. It is read once per run.

| Situation | Work done |
|---|---|
| Same bytes, same parser, currently latest | Hash the file. No parse, no write |
| New source or changed bytes | Parse; append rows and one log row |
| Bytes return to an earlier version | One log row. No parse; the positions exist |
| Same bytes, different parser | Parse; delete that source version's rows, then append |
| Parse failed or was partial | Nothing written; the source is reported as failed |
| Commit not acknowledged | Reported as unknown, never replayed; the next run reads the log |

Current positions are those of the highest-sequence version per key. Deleting old versions is maintenance.

Parser threads feed one writer through a bounded queue. The writer commits everything that arrived
during its previous commit: a slow commit makes the next group larger, and an idle queue adds no delay.

## 4. Established Rust libraries

| Need | Library | Note |
|---|---|---|
| Typed columns, one owned copy | [arrow-rs](https://arrow.apache.org/rust/arrow_array/builder/index.html) | Used here |
| Bulk ingest without naming a database | [ADBC](https://arrow.apache.org/adbc/20/format/specification.html) (`adbc_core`, [`adbc_driver_manager`](https://docs.rs/adbc_driver_manager)) | Used here, optional feature |
| DuckDB | [Appender](https://duckdb.org/docs/current/clients/rust/data_import) with Arrow batches | Its documented fast path for rows generated in Rust |
| PostgreSQL | Binary [`COPY`](https://www.postgresql.org/docs/18/populate.html) | Almost always faster than `INSERT`, even prepared and batched |
| SQLite | `rusqlite` [`prepare_cached`](https://docs.rs/rusqlite/0.40.1/src/rusqlite/cache.rs.html), one transaction | |
| Lance | [`merge_insert`](https://docs.lancedb.com/tables/update), or plain append here | |
| Delta | [Application transaction IDs](https://docs.delta.io/2.0.2/delta-streaming.html) | Makes a retried commit safe |
| Tree walking | Tree-sitter `TreeCursor` | |
| Hashing | [`sha2`](https://docs.rs/crate/sha2/0.11.1) | Uses CPU SHA instructions when present |

No library supplies the position model itself, and none is needed for queues or threads: the standard
library is enough.

## 5. What stays specialized

Position identity, the choice of which parser nodes become positions, names and containment, the map
from parser output to observation rows, and the source log rules. Everything else is a database or library.

**A fidelity gap matters more than speed here.** The current writer has no Docling mapping, so every
Markdown, PDF or Office document processed by Docling yields two positions: the source and one blob for
the whole document. Headings, paragraphs and tables are stored but cannot be addressed. `writer.rs`
publishes each Docling item with its own reference, label, text and parent.

## Decisions for the owner

1. **Vectors at touch 0.** `writer.rs` omits them. The breadcrumb test and commit `85ce85f` require
   them, so the `admit.rs` patch leaves them in. Recommended: compute them at touch 1.
2. **Tree-sitter `native_id`.** Omitted: it is an address, meaningless after the process ends, and it
   makes identical input look different. This departs from a literal "every field" reading of the contract.
3. **Ownership hashes.** Moved to enrichment. `enrich.rs` currently verifies them and must compute
   missing ones instead.
4. **Syntax trees as one Arrow IPC value per source.** Compact and typed, but not queryable node by node
   in the database. No current query does that.
5. **Damage repair.** Repeating an unchanged source no longer rewrites its rows, so missing rows are no
   longer restored by accident. Maintenance must detect them.

## Execution list

Do these in order. Do not run `cargo clean` or delete `target`.

1. **Compile `writer.rs`** with and without `--features adbc`; fix signature errors only. Run its two
   tests, then compare its IDs with the UKC-ID-1 fixtures under `conformance/`.
2. **Compile the `admit.rs` patch** and run the breadcrumb test. `emit_okf` and `native_fields` then have
   no callers: delete them and the `okf-probe` feature. `extractor_change_readmits_unchanged_source` and
   `writer_acceptance` describe skip behavior removed in `f3c5504`; bring them in line with the table above.
   Unsupported files (`extractor = "opaque"`) are still rewritten each time by this patch.
3. **Add one destination.** Use `AdbcStore` where a driver exists. Otherwise implement `Store`: read
   `kp_source`, and append three batches in one transaction. Reuse one connection and its prepared
   statements. A graph destination loads its containment relationship from `parent_id` and `ordinal`.
   For Ladybug, `COPY` is the [documented bulk path](https://docs.ladybugdb.com/import), but it
   forces a checkpoint at commit when automatic checkpoints are on. Measure where it overtakes a prepared
   `UNWIND ... CREATE`, and use it only for groups above that size.
4. **Run the benchmark below.** Stop if the goal is met.
5. **Move readers** (`obs_stream.rs`, `tools.rs`, `okf.rs`, `enrich.rs`) to the three tables, then delete
   the old write path. Do not keep both.
6. If the goal is missed, profile first. Likely next steps are 32-byte binary IDs instead of 71-character
   text, and building secondary indexes after the load.

## Benchmark that can answer the 20% question

- Release build, a real mixed corpus, at least five runs, median and spread.
- **Baseline:** the same extractor, files and thread count, with a receiver that discards its output.
- **Measured:** `ingest` wall time from first read to last acknowledged commit.
- **Pass:** measured is at most 1.2 times the baseline for a first load, and for a load of changed files.
- Report unchanged files separately. They should cost less than parsing.
- Repeat into a database already holding 10 and 100 times the corpus. Time per source should stay flat.
- Record position count and stored bytes beside every time, so a faster run cannot hide lost information.

Because parsing and writing overlap, the goal holds only when the writer sustains at least the combined
speed of the parser threads. If it cannot, the writer sets the total time, and more parser threads will
not help.

## Limits of this version

- One writer per destination at a time; the host must enforce that.
- The queue is bounded by source count, not bytes. Very large originals raise peak memory.
- A panic inside a parser ends the run. Committed groups stay valid, and a repeat run skips them.
- `ingest` does not notice sources that were removed. The host must record those.
- Office archives and images get one position per native output, as today.
