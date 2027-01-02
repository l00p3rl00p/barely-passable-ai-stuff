---
type: Guide
title: "PKA runbook"
description: "Steps to establish and verify a usable PKA project."
tags: ["runbook","project-documentation"]
status: draft
x-repo-knowledge:
  schema_version: 1
  profile: guide
  topics: ["project setup","operational readiness"]
  aliases: []
---

# Runbook

Get a project organized and usable under PKA.

## Apply PKA — common workflow

- Establish README, project YAML and the five domains defined in PKA.yaml#architecture.
- Identify existing authoritative knowledge and register it without unnecessary relocation or rewriting.
- Enforce the definition of done: the executing LLM must read and directly compare the original and final revised documents (and any relocation destinations) for semantic equivalence before declaring completion. Correct unintended changes in meaning and recheck; if comparison cannot be completed or discrepancies remain unresolved, report incomplete. Refer to the document rules for the mandatory semantic comparison gate.
- Perform surgical changes throughout. Preserve unrelated content verbatim; never summarize away or wholesale delete distinct knowledge.
- Establish the original authoritative baseline. Before editorial revision, compare the structurally revised project with that baseline, verify all distinct knowledge and relocated destinations, and correct omissions. After editorial revision, repeat the comparison against both the pre-editorial version and original baseline; inspect diffs for lost meaning, evidence, qualifications, relationships and references. Restore omissions before marking editorial completion. Do not treat word counts or readability scores as proof of preservation.
- Identify misplaced knowledge across the authorized scope; PKA must move it to the appropriate authoritative home, verify preservation at the destination, and update affected YAML entries and references before removing the original occurrence. Distinguish relocation from deletion; do not discard distinct knowledge to achieve structural or editorial conformance.
- Establish the five foundational documents and retain native implementation paths.
- Apply the native OKF metadata and writing pattern for each authored knowledge document.
- Verify unique identifiers, registered files and resolvable references; navigate from README to each foundation.
- Develop and populate documents using PKA.yaml#document-rules; allow working drafts to evolve without repeated editorial polishing.
- Apply PKA.yaml#editorial-standard to each in-scope document when the owner signals readiness. Treat a request to apply PKA to a repository or collection as authorization to complete this workflow for ordinary in-scope documents; preserve protected documents and obtain specific authorization before editing them.
- Compare the edited document directly with its authoritative baseline; verify knowledge preservation, structure and references. Use the existing native research measurement capability where applicable; do not optimize scores at the expense of knowledge or claim unverified results.
- Append `Editorial standards applied — YYYY-MM-DD.` as the final line of each document after the editorial pass and verification. Remove the marker when substantive development resumes; restore it with the actual date after the next completed pass.
- Finish when the project knowledge is accessible, maintainable and editorially complete for the authorized scope. Identify any protected, unfinished or unverified items rather than marking them complete.

For ongoing maintenance, consult PKA.yaml#maintenance-cookbook. For governing rules, consult PKA.yaml#document-rules and PKA.yaml#knowledge-graph.
