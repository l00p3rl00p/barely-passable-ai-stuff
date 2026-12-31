---
type: Specification
title: "PKA minimum knowledge graph"
description: "Native OKF metadata and stable directory conventions for lightweight knowledge discovery."
tags: ["okf","knowledge-graph"]
status: draft
sources:
  - title: "Open Knowledge Format 0.3"
    resource: "https://github.com/open-knowledge-format/open-knowledge-format/blob/527e81aff55992be21507e97004286789126f88c/SPEC.md"
  - title: "SDF 1.8.0 common record — OKF interchange and canonical UKC schema"
    resource: "https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/869d3a493fd35a126f0d52044a7cd1257aa5cc00/knowledge-positions/contracts/common-record.md"
  - title: "Knowledge Asset Evolution 1.6.5 — optional document lifecycle profile"
    resource: "https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/869d3a493fd35a126f0d52044a7cd1257aa5cc00/knowledge-positions/Knowledge-Asset-Evolution-Spec-v1.6.5.md"
x-repo-knowledge:
  schema_version: 1
  profile: specification
  topics: ["frontmatter","document directory","knowledge discovery"]
  aliases: ["Open Knowledge Format"]
---

# Minimum knowledge graph

## Native document format

Use Open Knowledge Format (OKF) 0.3 and the established native repository knowledge profile v1. Write a YAML frontmatter mapping between exact `---` lines, followed by human-readable Markdown with meaningful headings and context. Use the applicable profile, not a new PKA schema.

```yaml
---
type: Guide
title: Project maintenance guide
description: How to maintain the project documentation.
tags: [documentation, maintenance]
status: draft
x-repo-knowledge:
  schema_version: 1
  profile: guide
  topics: [document maintenance, project organization]
  aliases: []
---
```

- Include `type` (the only universally required OKF field), title, description, discriminating tags and accurate status for authored PKA knowledge documents.
- Use `x-repo-knowledge.schema_version: 1`, the applicable registered `profile`, relevant `topics` and genuine `aliases`.
- Use `resource` and/or `sources` for actual provenance when applicable. Each structured source has a real `resource`, with optional `id`, `title`, `author`, `usage_count` or `last_modified` where known. Use `superseded_by` only for actual supersession. Preserve unknown fields and do not fabricate metadata.
- Select status from draft, stable or deprecated. Use meaningful tags and topics; no minimum count or compulsory vocabulary.
- Preserve native OKF `generated`, `verified`, `stale_after` and `usage_window` when supplied; use the pinned specification's field shapes, timestamps and trust/freshness semantics. Do not invent verification, authorship or review dates.
- Split growing content by meaningful subject, retain context and preserve original knowledge and authority. Do not require a graph engine or manually maintained inter-document edges for ordinary authored PKA documents. Preserve existing extension fields, authored content, enrichment boundaries and gate state; never strip them during normalization.

Registered native profiles: repository, topic, concept, entity, specification, requirement, code, configuration, schema, test, evidence, guide, cookbook, decision, project, log, source, data, asset, unknown. Select the one that matches the knowledge. The owner's existing repository knowledge schema remains authoritative for its extension; use the public OKF specification for native format details.

## Harmonized scope and preservation

| Authority | Responsibility |
|---|---|
| Pinned OKF 0.3 | Native document shape, source attribution, trust, lifecycle, paths and interchange vocabulary. |
| Native repository profile v1 | Local classification, discovery topics and aliases, authoring and repository validation. These are useful additions, not replacements for native OKF. |
| JITK SDF 1.8.0 / UKC/1 | Authoritative logical knowledge record and its OKF interchange rules. A genuine UKC export/import requires `x-ukc`; ordinary authored OKF does not. Preserve existing identity, location, relations, proximity, native values, evidence, lifecycle and unknown extensions. |
| Knowledge Asset Evolution 1.6.5 | Optional governed/enriched document lifecycle; apply its actual sentinel, ownership, independent hash gates and approval rules when the selected profile requires them. Do not invent completed gate state or mandate enrichment on first write. |
| PKA | Human organization, consistent authorship and discovery through its existing logical directory. |

Do not change a protected JITK contract to fit a document profile. Do not treat the local JSON Schema as a complete UKC validator. On 2026-12-31, the SDF canonical fixture was found to use a proximity mapping which the repository schema's array-only definition rejects. The local schema also does not fully validate the upstream trust/freshness field shapes. Keep these as repository-validator harmonization findings, not changes to SDF semantics. Historical KAE examples using `status: seed` or scalar source lists are not current OKF 0.3 authoring patterns.

Preserve explicit observed relations and source provenance already present; PKA authors need not create additional internal graph links. For a declared native Wiki bundle, use the existing root-index version-marker convention and validate its scope; do not create a second manually maintained project document directory. Validate ordinary documents at their applicable level, and UKC interchange and enrichment against their stronger existing contracts when invoked.

## Human organization and discovery

Keep the project YAML strictly a directory: stable keys with exactly name, description and path. Use short general descriptions. Reference the YAML entry, never the target document path. Preserve keys across filename, location and purpose changes. For a key rename, replace exact references deterministically and verify resolution. Use plain-text PKA.yaml#key (a logical identifier, not a claim that GitHub renders YAML anchors).

Use ordinary text search for tags, topics, context, headings and references. The document hierarchy and native OKF metadata constitute the lightweight hybrid knowledge structure. Do not maintain extra graph inventories, backlinks or inferred relationships. Source provenance is distinct from an internal graph edge.

Origin: [Open Knowledge Format 0.3 specification](https://github.com/open-knowledge-format/open-knowledge-format/blob/527e81aff55992be21507e97004286789126f88c/SPEC.md).
