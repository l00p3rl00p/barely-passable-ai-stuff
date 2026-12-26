# Knowledge writer

Access it. Parse it. Emit it. Write KP. Done.

```text
original -> native parser -> Arrow columns -> one publish per group of sources
```

An experiment. It is not wired into any runtime and has not been benchmarked. The 20% goal (writing
at most 1.2 times parsing) is an unproven target, not a result.

| Piece | Use |
|---|---|
| `writer.rs` (this crate) | Touch-0 writing for a destination that implements `Store` |
| `research/omnigraph/writer` | OmniGraph as a destination, through its native MCP |
| `research/ladybug/runtime/src/admit.rs` | The current writer, with a small repair of its unchanged skip |

## What it does

The caller supplies the sources in scope. The destination keeps one current record per authority and
key.

| Situation | Work done |
|---|---|
| Same bytes, same parser pin, record complete | Read and hash. No parse, no write |
| New, changed, different parser pin, or recorded as partial | Parse and publish the source's current rows |
| The parser delivered something and then failed | Stored as `partial_or_failed` |
| The parser delivered nothing | Failed; nothing written |
| No parser for the format | Identity and digest only, `complete`, parser `opaque`; the receipt says unsupported |
| Commit not acknowledged | Unknown, never replayed; the remaining sources are reported as not attempted |

`Store` says what must be true after a publish, not how to update: the source's current knowledge is
usable, and writing the same thing again creates no duplicates. The `adbc` feature is one
implementation, with its own three tables and one transaction per publish. It creates no indexes; add
them on `source_id`, and on authority and key, for a large store.

`native_id` is kept as a syntax-node observation. It differs between runs and is never used for
identity or matching. No vectors are written at admission.

## Limits

- One writer per destination at a time; the host must enforce that.
- One lookup per source happens before parsing starts.
- The queue is bounded by source count, not bytes, and `flush_bytes` is a target, not a maximum.
- A panic inside a parser ends the run.
- `ingest` does not notice removed sources.
- A format the extractor refuses with another message (RTF, legacy binary Office) is reported as
  failed, as in `admit.rs`.

## The current timing table does not support conclusions

- It is a **debug build**. The workflow ran `cargo test` without `--release`.
- It is the **fourth identical admission** of a 38-byte file.
- The file gives **two positions and one edge**, so it measures fixed cost per commit, not throughput.
- "Parse" also contained the OKF round trip, so it was not a parser-only baseline.
- Commit time ranged from about 0.07 ms to 137 ms between CI runs.

A usable measurement needs a release build, a real mixed corpus, several runs, and a baseline with the
same extractor, files and threads that discards its output.

## Libraries

| Need | Library |
|---|---|
| Typed columns | [arrow-rs](https://arrow.apache.org/rust/arrow_array/builder/index.html), used here |
| Bulk ingest without naming a database | [ADBC](https://arrow.apache.org/adbc/20/format/specification.html), used here |
| DuckDB | [Appender](https://duckdb.org/docs/current/clients/rust/data_import) |
| PostgreSQL | Binary [`COPY`](https://www.postgresql.org/docs/18/populate.html) |
| SQLite | `rusqlite` [`prepare_cached`](https://docs.rs/rusqlite/0.40.1/src/rusqlite/cache.rs.html) |
| Ladybug | [`COPY`](https://docs.ladybugdb.com/import) |
| Tree walking, hashing | Tree-sitter `TreeCursor`, [`sha2`](https://docs.rs/crate/sha2/0.11.1) |

## Checks run

`cargo build --release` (with and without `--features adbc`), `cargo clippy --all-targets` (with and
without `adbc`) and `cargo test --release` (8 tests) passed. The tests use an in-memory `Store`. The
ADBC adapter was also exercised once by hand with the SQLite driver; no other driver was tried.
