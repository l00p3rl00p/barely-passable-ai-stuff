---
type: Specification
title: "PKA minimum knowledge graph"
description: "Native OKF metadata and stable directory conventions for lightweight knowledge discovery."
tags: ["okf","knowledge-graph"]
status: draft
sources:
  - title: "Open Knowledge Format 0.3"
    resource: "https://github.com/open-knowledge-format/open-knowledge-format/blob/527e81aff55992be21507e97004286789126f88c/SPEC.md"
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
- Split growing content by meaningful subject, retain context and preserve original knowledge and authority. Do not require an enrichment hash, retrieval-specific extension, graph engine or manually maintained inter-document edges.

Registered native profiles: repository, topic, concept, entity, specification, requirement, code, configuration, schema, test, evidence, guide, cookbook, decision, project, log, source, data, asset, unknown. Select the one that matches the knowledge. The owner's existing repository knowledge schema remains authoritative for its extension; use the public OKF specification for native format details.

## Human organization and discovery

Keep the project YAML strictly a directory: stable keys with exactly name, description and path. Use short general descriptions. Reference the YAML entry, never the target document path. Preserve keys across filename, location and purpose changes. For a key rename, replace exact references deterministically and verify resolution. Use plain-text PKA.yaml#key (a logical identifier, not a claim that GitHub renders YAML anchors).

Use ordinary text search for tags, topics, context, headings and references. The document hierarchy and native OKF metadata constitute the lightweight hybrid knowledge structure. Do not maintain extra graph inventories, backlinks or inferred relationships. Source provenance is distinct from an internal graph edge.

Origin: [Open Knowledge Format 0.3 specification](https://github.com/open-knowledge-format/open-knowledge-format/blob/527e81aff55992be21507e97004286789126f88c/SPEC.md).
