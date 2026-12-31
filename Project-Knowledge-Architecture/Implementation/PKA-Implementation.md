---
type: Guide
title: "PKA implementation"
description: "Realization and acceptance of the project documentation architecture."
tags: ["implementation","verification"]
status: draft
x-repo-knowledge:
  schema_version: 1
  profile: guide
  topics: ["project structure","document validation"]
  aliases: []
---

# Implementation
Use this project itself as the initial realization: README, YAML directory, five domains and bounded documents. Do not create custom software for ordinary file organization. Acceptance: navigate without an LLM; discover documents via YAML; rename or move without inbound reference changes; resolve references deterministically; chapterize preserving entry point; extract components preserving knowledge; preserve five domains. Apply the verified native OKF frontmatter profile to authored knowledge documents, including PKA itself. Validate metadata against the owner's existing schema, check directory entries and logical references, and preserve the original content except where an approved change supersedes it. The repository-profile check is not full OKF or UKC conformance. Consult PKA.yaml#knowledge-graph for the applicable contracts and the identified repository-validator gaps; do not claim UKC conformance until its canonical fixture and real interchange checks pass. The existing implementation breakdown in other projects remains to be verified before migrating them.

## Open implementation backlog

Maintain pending work here until its outcome is verified. Record actual project-specific schema work in its owning project's existing implementation or maintenance backlog, not a second detailed PKA report.

| Status | Intended outcome | Next action / closure evidence |
|---|---|---|
| Next | Preserve a single authoritative home for the OKF–SDF harmonization findings. | Consolidate the standalone findings into the knowledgebase's existing schema guidance and schema-maintenance backlog; retain measured evidence and authority references, and retire the duplicate after verifying preservation. |
| Open | Bring the repository's OKF validator into alignment with its pinned native OKF and SDF interchange authorities. | Resolve the validator gaps identified in PKA.yaml#knowledge-graph through the owning schema backlog; prove the canonical fixture, historical-compatible data, known-field rejection and lossless round trips without silently changing the SDF. |
| Open | Establish empirical reliability of the PKA skill. | Run it on a real targeted documentation update, including a skill-maintenance case; verify correct authority lookup, minimal edits, preservation, routing and existing checks. Record only durable findings in their owning documents. |
| Open | Harmonize existing documentation practices into PKA. | Review legacy document standards, adopted templates and existing scripts for unique useful behavior or obsolete requirements; bring only needed behavior into the current PKA standard, not runtime dependencies on the older instructions. |

Do not reopen the JITK SDF or papers as a documentation maintenance action. Keep retrieval-quality testing separate from document-format validation.
