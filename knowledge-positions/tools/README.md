---
type: MarkdownDocument
title: "SDK validation tools"
---
# SDK validation tools

The current installable library is the existing Python `knowledge_positions` package. This directory contains a **portable smoke test** for that package and a reference to the separate, language-neutral UKC/1 conformance contract.

## Smoke check: existing Python implementation

From `knowledge-positions/`, after `python -m pip install .`:

```sh
bash tools/check-sdk.sh
```

[`check-sdk.sh`](check-sdk.sh) checks Python syntax and executes [the first-use example](../examples/sdk_first_use.py), which asserts its expected output. It requires no configured OmniGraph target, LLM provider, original private source corpus, or local machine-specific path.

## Full conformance is distinct

See [UKC/1 conformance requirements](../conformance/requirements.md). The shared test contract covers canonical identities, complete native records, lossless OKF exchange, source authorization, vector compatibility, and cross-language parity. The smoke check above **does not** certify any of those unimplemented or untested conditions.

The historical characterization documents currently record missing standalone probes on `main`; do not claim a successful run of unavailable tests.

## Regenerate the documentation knowledge graph

The [documentation graph](../index.md) is a deterministic view of the existing Markdown, not a separate UKC or OKF record store. Active documents themselves can carry native OKF headers. The scanner uses the same CommonMark parser family as the existing alpha reader and preserves source bytes. It lists native Markdown links and backlinks without semantic inference. Existing malformed YAML is reported, not silently fixed.

From `knowledge-positions/`:

```sh
python -m pip install markdown-it-py ruamel.yaml networkx
python tools/graph-docs.py --write
python tools/graph-docs.py
```

The second command checks that regeneration is stable. For a graph consumer, pass `--graph-json /tmp/kp-docs-graph.json` to export a disposable derived graph; the documents remain authoritative. The graph is document-level and does not claim typed semantic relationships or UKC/OKF conformance.

### Native OKF concept adoption

The converter uses the pinned [OKF v0.3 specification](https://github.com/open-knowledge-format/open-knowledge-format/blob/527e81aff55992be21507e97004286789126f88c/SPEC.md), §§3.2, 4.1 and 8.1, not a new knowledge ontology. To verify or apply minimal frontmatter on active Markdown:

```sh
python tools/graph-docs.py --adopt-okf
python tools/graph-docs.py --adopt-okf --write
python tools/graph-docs.py --adopt-okf
```

The first and last commands are read-only drift checks. The write command prepends a generic producer-chosen `type: MarkdownDocument` and the actual parsed heading when present; it preserves existing metadata and the exact original body bytes. It does not invent descriptions, provenance, semantic edges or UKC records. Archives, skill packages, locked research manuscript and alpha evidence fixtures/outputs are excluded from conversion. Two pre-existing malformed YAML skill manifests are reported unchanged; the physical root cannot yet claim strict OKF bundle conformance. The generated index declares the pinned version and preserves an existing root header.

The native link graph uses NetworkX; its counts, connected components, isolates and concept-only native-link edges are reported independently of OKF certification. Ordinary Markdown links resolve in both relative and bundle-root form. The graph is a derived document-level view, not a complete OKF consumer (path-field edge traversal is not implemented; local Markdown heading/explicit anchor references are checked as observations).
