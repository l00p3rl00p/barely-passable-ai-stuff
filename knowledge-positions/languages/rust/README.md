---
type: MarkdownDocument
title: "Rust — existing native components"
---
# Rust — existing native components
[Back to the SDF guide](../../SDF/README.md) · [Implementation cookbook](../../docs/implementer-guide.md)

To write knowledge from a file or web address, start with the **[universal bundle](universal-extractor/README.md)**.

| Component | What it does |
|---|---|
| [Universal bundle](universal-extractor/README.md) | One command: access, parse (Xberg), write KPs to OmniGraph or Ladybug |
| [Knowledge writer](knowledge-writer/README.md) | Builds touch-0 KPs for any destination |
| [OmniGraph writer](../../research/omnigraph/writer/README.md) | OmniGraph as a destination |
| [Ladybug writer](../../research/ladybug/writer/lib.rs) | Ladybug as a destination |
| [JITK runtime](../../research/ladybug/runtime/README.md) | Reads Ladybug: search, touch 1, MCP server |
| [Universal extractor](extractor/README.md) | The older native parsers, used by the runtime and the writers' own command lines |
| [Serialization](serialization/README.md) | Parser output to JSON |

Expected behaviour is in the [capture](../../contracts/common-record.md), [lifecycle](../../core/lifecycle.md), [operations](../../contracts/public-operations.md) and [conformance](../../conformance/requirements.md) contracts. Earlier verification limits are in the [review evidence](../../conformance/sdf-independent-review.md). No component here claims full conformance.

## Building

- Build each package with `--locked` where it has a `Cargo.lock`, and keep the `target` folder: a first build is slow.
- Prepare the official prebuilt Ladybug engine that matches `Cargo.lock` first. If it is missing, stop rather than silently compile it from source.
- A successful build is not proof that the program works: check it against a real database.
