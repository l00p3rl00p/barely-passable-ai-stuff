# Knowledge writer

Access it. Parse it. Emit it. Write KP. Done.

The shared Write implementation builds Touch-0 Knowledge Positions from emitted native information and persists them through the configured storage MCP.

| Piece | Use |
|---|---|
| `writer.rs` | `from_extracted` constructs positions from native parser output without invoking another parser |
| [JITK Capture](../capture/README.md) | Parses with Xberg and calls `from_extracted` |
| [`record.rs`](record.rs) | Constructs the common record from the emitted source |
| [`mcp.rs`](mcp.rs) | Configuration-driven Write; calls the storage MCP through `storages` |
| [Storage list](../storages/storages.example.json) | Per-storage MCP connection and statements |

The alternate reader and direct ADBC persistence implementation were deleted from RC3. Their source and historical experiment workflow remain recoverable at the RC2 tag, not as disabled features in this crate.

`Store` defines the publication outcome: current knowledge is usable and publishing the same source again does not duplicate it.
