---
type: MarkdownDocument
title: "Rust — existing native components"
---
# Rust — existing native components
[Back to the SDF guide](../../SDF/README.md) · [Implementation cookbook](../../docs/implementer-guide.md)

To write knowledge from a file or web address, start with the **[universal bundle](universal-extractor/README.md)**.

| Component | What it does |
|---|---|
| [Universal bundle](universal-extractor/README.md) | One command: access, parse (Xberg), emit, write KPs through the configured MCP |
| [Knowledge writer](knowledge-writer/README.md) | Builds touch-0 KPs and writes them through the configured storage MCP |
| [Storage list](storages/storages.example.json) | Storage-specific MCP configuration and statements |
| [Native Ladybug MCP](ladybug-mcp/Cargo.toml) | Storage engine access, no JITK Write logic |
| [JITK runtime](../../research/ladybug/runtime/README.md) | Reads Ladybug: search, touch 1, MCP server |
| [Universal extractor](extractor/README.md) | The older native parsers, used by the runtime and the writers' own command lines |
| [Serialization](serialization/README.md) | Parser output to JSON |

Expected behaviour is in the [capture](../../contracts/common-record.md), [lifecycle](../../core/lifecycle.md), [operations](../../contracts/public-operations.md) and [conformance](../../conformance/requirements.md) contracts. Earlier verification limits are in the [review evidence](../../conformance/sdf-independent-review.md). No component here claims full conformance.

## Building

- Build each package with `--locked` where it has a `Cargo.lock`, and keep the `target` folder: a first build is slow.
- Dependencies follow the newest release; storage engine versions are never pinned ([rule](../../../CONTRIBUTING.md#dependency-versions)). Use the newest official prebuilt Ladybug engine and check it against the digest its release publishes. If it is missing, stop rather than silently compile it from source.
- An engine older than the database's storage version cannot open it. Release 0.7.0-rc.2 was first built with engine 0.23.1 (storage 53) and could not read databases at storage 55. The installer now checks this before it stops the running MCP.
- To install on a Mac: commit, push, then run [`upgrade-q-jitk-workspace.sh`](../../research/ladybug/runtime/upgrade-q-jitk-workspace.sh) with `JITK_INSTALL_MODE=local` and the commit hash. Its build is the compile check: about 30 to 50 seconds with one kept `target` folder and the development profile. Do not run a separate check or release build first.
- A successful build is not proof that the program works: check it against a real database.
