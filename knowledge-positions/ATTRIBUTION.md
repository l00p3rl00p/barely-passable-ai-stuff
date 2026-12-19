---
type: MarkdownDocument
title: "Attribution"
---
# Attribution

This document credits intellectual contributions that shaped the design. Technical dependencies and components are documented in [Environment](ENVIRONMENT.md), not listed here as contributions.

## Google — Open Knowledge Format (OKF)

[Official specification](https://github.com/GoogleCloudPlatform/open-knowledge-format/blob/main/SPEC.md) · [Google's introduction](https://cloud.google.com/blog/products/data-analytics/how-the-open-knowledge-format-can-improve-data-sharing)

**Contribution:** The portable knowledge-asset format that underpins the project's design lineage: Markdown, frontmatter and portable knowledge structure. The project's knowledge lifecycle and three-position navigation build on this foundation. OKF is a format, not a graph engine. The current library uses JSON persistence and does not yet implement OKF interchange.

## Garyu-tt — Noosphere Lite MCP

[Upstream project](https://github.com/Garyu-tt/noosphere-lite-mcp) · [Git drift documentation](https://github.com/Garyu-tt/noosphere-lite-mcp/blob/main/docs/GIT_DRIFT_R03.md)

**Contribution:** Explicit cascading staleness/invalidation through knowledge dependencies. When a source changes, dependent knowledge can be marked for review while preserving history. This supplied the concrete mechanism missing from the initial Knowledge Positions design. No upstream code was copied; explicit dependency-based staleness and deprecation are implemented in Knowledge Positions. Upstream's current code is GPL-3.0-or-later.

## Python standard library AST — source-location traversal precedent

[Python AST documentation](https://docs.python.org/3/library/ast.html) describes the existing `ast.iter_fields`, `ast.get_source_segment`, line/column coordinates and hierarchical syntax nodes. Knowledge Positions originally used this traversal to establish Python source spans and containment. The new `item_location` metadata reuses its **method for ordering and positioning children within an item**, not the Python AST schema or parser as a universal knowledge format. The generic metadata API works with other deterministic parsers or explicitly qualified source observations. This is a standard-library facility, not third-party code copied into the project.

## Existing design lineage

The original [Knowledge Asset Evolution v1.6.3](Knowledge-Asset-Evolution-Spec-v1.6.3.md) and [Knowledge Graph Relationships](Knowledge_Graph_Relationships_and_Enrichment.md) retain their own sources and attribution. The independent GPS experiment critique is recorded in [Coverage](COVERAGE.md) as experimental feedback, not an upstream software dependency.

## Selective AgentFixes research and temporal precedents

- **Albert Mowatt — AgentFixes AST work:** source-grounded identity, qualified and unresolved relationships, selective evidence capture and reconciliation. [Original research](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/182fa86e75b8c0b40b9daf8c6a1fe24956111c87/knowledge-positions/research/AGENTFIXES-AST-SELECTIVE-MEMORY.md); [actual scanner](https://github.com/l00p3rl00p/AgentFixes/blob/e76d74e42bf685f523b756ee4eda19fffa7e5211/agent/codebase-graph/ast_scanner.py#L350-L382).
- **Consulted temporal research precedents, not implementation commitments:** [Zep/Graphiti](https://arxiv.org/abs/2501.13956) (validity versus observation time), [Wu et al.](https://www.vldb.org/pvldb/vol7/p721-wu.pdf) (time-respecting paths), [Oettershagen and Mutzel, TGLib](https://arxiv.org/abs/2209.12587) (temporal graph representations and algorithms).
