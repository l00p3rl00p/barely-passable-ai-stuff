---
type: MarkdownDocument
title: "OmniGraph representation of Knowledge Positions"
---
# OmniGraph representation of Knowledge Positions

## Getting started

One-command installation: pending verification of the existing Rust/Cargo and Python installation. See [RUNBOOK.md](RUNBOOK.md) for the existing historical procedure. No new installer is introduced here.


**Knowledge = { Position. Relation. Proximity. Resonance. }**

This is a portable representation of the research, not a fork of OmniGraph or a new service. Native OmniGraph owns persistence, queries, ordinary writes, collaboration, history, branches and permissions. The canonical Knowledge Positions library owns capture rules. The adapter translates those rules to native writes.

- Position: verified source and within-source coordinates (AST where applicable).
- Relation: evidence-qualified directed graph relationships.
- Proximity: compatible supplied Model2Vec, existing lexical-hash-512 and native Nomic spaces; optional computation is separate from admission.
- Resonance: experienced importance determined by use; research only, no invented implementation.

OKF documents are human-readable Markdown with YAML frontmatter. The schema projects knowledge into OmniGraph; the source document remains authoritative. Domain is optional and explicit, not an access rule. Meaning is contributed by intelligence during work, not calculated at ingestion. This directory includes native deployment examples; the historical standalone adapter (`adapter.py`) is not the current Rust ingestion runtime, which is the [OmniGraph writer](writer/README.md). `schema.pg` and `queries/kp.gq` are the ones that writer needs; the adapter was made for their earlier version.

Start with [RUNBOOK.md](RUNBOOK.md) only to install or repair. The [independently installable skill](skills/knowledge-positions-omnigraph/SKILL.md) uses progressive disclosure: reuse, direct access, immediate relations, then discovery; never load the whole cookbook or graph by default. Keep original source documents, reviewed findings and evidence; the graph is a reconstructable projection only to the extent those materials survive. No bulk migration or destructive upgrade is included.

Canonical library: [knowledge_positions.py](../../knowledge_positions.py). The bundled copy in this folder is an unmodified distribution snapshot (source blob 3f6972980a669714dc359ca27df55c1a9e02cb9d), not a second maintained implementation. Refresh it from the canonical file when packaging a new release. The lexical encoder is the established scanner-compatible variant; it is not the distinct capture.py encoder with the same historical space name. Do not mix the two.

Status: package derived from existing code and native 0.15 CLI documentation; live acceptance requires the commands in the runbook on a machine with OmniGraph. No claim that this bundle has been executed against OmniGraph.

## Domain and maintenance choices

Use a new JITK graph/domain within the existing OmniGraph installation, preserving all unrelated graphs and work. Configure the shared bundle's OmniGraph destination, native [schema](schema.pg), query definitions and vector settings; do not create a second ingestion pipeline. For a full authorized reset, drop and recreate **only the selected graph/domain**, not the entire OmniGraph database or service. KP-only and enrichment-only resets retain their independent scope and use the same maintenance outcomes as Ladybug. A service stop/start affects the shared OmniGraph service and can interrupt other domains: do not confuse that scope with a domain reset. Preserve authoritative sources and durable accepted discoveries. The [runbook](RUNBOOK.md) describes the available configuration and operations; verify actual supported commands rather than assuming parity.

## Ingestion extension contract

**Every parser feeds the same Knowledge Positions representation. Adding support for a new file format requires adding a reader, not changing the ingestion architecture.**

**The architectural rule is: detect → select parser → extract → establish knowledge → persist.**

Parsing is not understanding. For example, an image reader can establish dimensions, format, metadata, source location and other mechanically observable characteristics without interpreting what the image depicts. Intelligence can interpret the image later, when needed, and contribute qualified findings through the existing knowledge contract. This distinction applies to every format: ingestion establishes discoverability and observable structure; contextual meaning emerges through use. No inference or semantic embedding is a prerequisite for admission.


Readers detect and extract source-native structure, exact locators, observable relationships and available content or metadata. All readers use the same canonical admission and representation contract: Position, Relation, Proximity; Resonance remains research. Parser-specific coordinates are expressed through the existing location fields, not a separate ontology. Deterministic proximity uses declared compatible spaces; preserve supplied semantic embeddings without forcing additional inference. Unsupported or unreadable assets remain discoverable by name, location, identity and available metadata; unknown information stays unknown. Archives may expose member listings and member coordinates without executing or extracting unsafe payloads. Rust is an independent ingestion utility; OmniGraph persists the resulting records through its native write interface. Adding a reader must not require modifying the graph schema, write adapter, orchestration, permissions or existing readers. A genuine change to the universal knowledge contract is a separate, deliberate research decision, not a parser addition.

## Deployment examples and Rust prerequisites

See [RUNBOOK.md](RUNBOOK.md#native-permission-configuration-and-embedding-readiness) for the three native permission YAMLs and provider-ready cluster examples. These illustrate the agreed role configuration; the universal representation remains permission-agnostic. See [Rust build prerequisites](rust-dependencies/README.md) for separate dependency preparation. The Rust ingestion implementation is independent of this bundle.

## Vector and embedding readiness (2026-12-26)

Architectural readiness is separate from execution. Keep Nomic (768), lexical-hash (512) and Model2Vec (256) schema spaces and existing values. Keep the existing Ollama Nomic provider configured; no `@embed` field generates vectors during native load. Model2Vec supplies compatible precomputed vectors at Touch 0; Touch 1 computes useful missing access only. Nomic embedding jobs and Nomic text-query calls are separate, explicitly selected work, not scan, admission, startup or routine maintenance prerequisites. A stopped/unavailable Ollama only affects Nomic operations; do not remove schema fields or provider configuration merely to defer computation. Do not run an automatic Nomic backfill or corpus sweep. Use native full-text/graph access or a matching already-computed query vector without requiring Nomic. Reuse valid values; no incompatible vector comparison. See the SDF lifecycle and the [native embedding documentation](https://github.com/ModernRelay/omnigraph/blob/v0.18.1/skills/omnigraph/references/search.md).
