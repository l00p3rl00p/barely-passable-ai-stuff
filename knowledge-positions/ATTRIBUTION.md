---
type: MarkdownDocument
title: "Attribution"
---
# Attribution

A running credit log: source → what it contributed. Technical dependencies belong in [Environment](ENVIRONMENT.md).

## Design contributions

- **Google — Open Knowledge Format (OKF):** portable Markdown/frontmatter knowledge-asset design lineage; not a graph engine. [Specification](https://github.com/GoogleCloudPlatform/open-knowledge-format/blob/main/SPEC.md) · [Introduction](https://cloud.google.com/blog/products/data-analytics/how-the-open-knowledge-format-can-improve-data-sharing).
- **Garyu-tt — Noosphere Lite MCP:** cascading staleness and invalidation through explicit knowledge dependencies, preserving history; implemented in the earlier Python library, no upstream GPL-3.0-or-later code copied. [Project](https://github.com/Garyu-tt/noosphere-lite-mcp) · [Git drift](https://github.com/Garyu-tt/noosphere-lite-mcp/blob/main/docs/GIT_DRIFT_R03.md).
- **Python standard library AST:** source spans, containment and deterministic child ordering informed generic `item_location`; not adoption of the AST schema as a universal format. [Documentation](https://docs.python.org/3/library/ast.html).
- **Albert Mowatt — AgentFixes AST work:** selective evidence capture, source-grounded identity, containment, reconciliation and explicit uncertainty; recovered selectively for JITK research. [Research note](research/AGENTFIXES-AST-SELECTIVE-MEMORY.md).
- **Earlier design lineage:** original sources and attributions are retained in [Knowledge Asset Evolution v1.6.3](Knowledge-Asset-Evolution-Spec-v1.6.3.md), [Knowledge Graph Relationships](Knowledge_Graph_Relationships_and_Enrichment.md), and the independent GPS experiment critique in [Coverage](COVERAGE.md).

## Research precedents (consulted; not implementation commitments)

- **Zep / Graphiti:** distinguish when a fact held from when the system learned it; validity lives on relationships rather than requiring duplicated knowledge. [Paper](https://arxiv.org/abs/2501.13956).
- **Huanhuan Wu et al.:** time-respecting paths and efficient chronological edge-stream traversal. [Paper](https://www.vldb.org/pvldb/vol7/p721-wu.pdf).
- **Lutz Oettershagen and Petra Mutzel — TGLib:** efficient temporal graph representations and path-analysis algorithms; a comparison/reference library. [Paper](https://arxiv.org/abs/2209.12587).
