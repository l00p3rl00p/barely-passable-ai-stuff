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
