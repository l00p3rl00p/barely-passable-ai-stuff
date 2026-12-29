# Knowledge writer

Access it. Parse it. Emit it. Write KP. Done.

```text
original -> native parser -> Arrow columns -> one publish per group of sources
```

The shared Write implementation builds touch-0 Knowledge Positions and persists them through the configured storage MCP. There is no per-storage writer in RC3.

| Piece | Use |
|---|---|
| `writer.rs` (this crate) | `ingest` parses with the [extractor](../extractor/README.md); `from_extracted` takes a result that is already parsed |
| [Universal bundle](../universal-extractor/README.md) | Parses with Xberg and calls `from_extracted` |
| [`record.rs`](record.rs) | Constructs the common record from the emitted source |
| [`mcp.rs`](mcp.rs) | The one configuration-driven Write implementation; calls the storage MCP through `storages` |
| [Storage list](../storages/storages.example.json) | Per-storage MCP connection and statements; not per-storage Rust code |

## What `ingest` does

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
identity or matching. No vectors are computed here; vectors a parser already made are passed on.

## Limits

- One writer per destination at a time; the host must enforce that.
- One lookup per source happens before parsing starts.
- The queue is bounded by source count, not bytes, and `flush_bytes` is a target, not a maximum.
- A panic inside a parser ends the run.
- `ingest` does not notice removed sources.
- A format the extractor refuses with another message (RTF, legacy binary Office) is reported as
  failed, as in `admit.rs`.
- Speed has not been measured in a way that supports conclusions.
- The `adbc` store was tried once by hand, with the SQLite driver only.
