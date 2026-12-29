---
type: MarkdownDocument
title: "Rust — existing native components"
---
# Rust — existing native components
[Back to the SDF guide](../../SDF/README.md) · [Implementation cookbook](../../docs/implementer-guide.md)

To write knowledge from a file or web address, start with **[JITK Capture](capture/README.md)**.

| Component | What it does |
|---|---|
| [JITK Capture](capture/README.md) | One command: access, parse (Xberg), emit, write KPs through the configured MCP |
| [Knowledge writer](knowledge-writer/README.md) | Builds touch-0 KPs and writes them through the configured storage MCP |
| [Storage list](storages/storages.example.json) | Storage-specific MCP configuration and statements |
| [Native Ladybug MCP](ladybug-mcp/Cargo.toml) | Storage engine access, no JITK Write logic |
| [Extractor](extractor/README.md) | Earlier native parser library, separate from Capture |
| [Serialization](serialization/README.md) | Parser output to JSON |

Expected behaviour is in the [capture](../../contracts/common-record.md), [lifecycle](../../core/lifecycle.md), [operations](../../contracts/public-operations.md) and [conformance](../../conformance/requirements.md) contracts. Earlier verification limits are in the [review evidence](../../conformance/sdf-independent-review.md). No component here claims full conformance.

## Building

- Build each package with `--locked` where it has a `Cargo.lock`, and keep the `target` folder: a first build is slow.
- Dependencies follow the newest release; storage engine versions are never pinned ([rule](../../../CONTRIBUTING.md#dependency-versions)). Use the newest official prebuilt Ladybug engine and check it against the digest its release publishes. If it is missing, stop rather than silently compile it from source.
- An engine older than the database's storage version cannot open it. Release 0.7.0-rc.2 was first built with engine 0.23.1 (storage 53) and could not read databases at storage 55. The RC2 installer addressed this before stopping its running MCP.
- A successful build is not proof that the program works: check it against a real database.

The old RC2 `jitk-ladybug` Rust application is retired in RC3. Build Capture and storage-native MCPs independently; no RC2 installation or database is changed by this decision.
