---
type: Guide
title: "PKA document rules"
description: "Authoring, normalization, preservation and maintenance of project documentation."
tags: ["documentation","writing-standards"]
status: draft
sources:
  - title: "Owner-adopted README template"
    resource: "https://github.com/l00p3rl00p/git-shared-workflows/blob/main/README.template.md"
  - title: "GitHub README guidance"
    resource: "https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/about-readmes"
  - title: "Keep a Changelog"
    resource: "https://keepachangelog.com/en/1.1.0/"
  - title: "Semantic Versioning"
    resource: "https://semver.org/"
  - title: "Google headings"
    resource: "https://developers.google.com/style/headings"
  - title: "Google procedures"
    resource: "https://developers.google.com/style/procedures"
x-repo-knowledge:
  schema_version: 1
  profile: guide
  topics: ["document normalization","document provenance","README","changelog"]
  aliases: []
---

# Document rules

**Preserve knowledge across the project, not merely within individual documents.** PKA organizes knowledge; it does not authorize its deletion. Distinguish knowledge that is incorrect, superseded or redundant from valid knowledge that is simply misplaced. PKA must move misplaced knowledge to its appropriate authoritative home, preserving meaning, evidence, provenance and relationships. Relocation is mandatory, not an optional recommendation. Create a new document only when no appropriate home exists and the knowledge warrants one. Update the YAML directory and affected references as needed. Verify the destination contains the knowledge before removing it from the original location. Compare the resulting project against the original knowledge inventory; a shorter source document is not evidence of knowledge loss or preservation by itself. Do not silently discard distinct knowledge; obtain explicit owner authorization for substantive deletion and respect protected-document boundaries. Preserve historical evidence and approved supersession under the existing rules.

- Assign each authoritative document one owning domain.
- Include the project or component name in authoritative document filenames except README.md.
- Update existing authoritative knowledge first. Surgically update only the smallest relevant passage needed to accomplish the requested outcome; preserve all unrelated prose, examples, arguments, qualifications, evidence, diagrams, tables, citations and metadata verbatim. Do not summarize, consolidate or reformat unrelated content as part of an update.
- Create a document only for distinct knowledge without an appropriate home.
- Chapterize by meaningful subject, not arbitrary length; preserve the original entry as an index and register chapters.
- Register every authoritative document in the project YAML.
- Reference another registered project document through its stable YAML entry; use genuine source references for external authorities and original evidence.
- Preserve one authoritative location; replace superseded knowledge rather than append corrections.
- Retire obsolete documents; preserve history through version control.
- Preserve component knowledge on extraction and the five top-level domains.
- Keep temporary activity in its original history unless durable discoveries warrant incorporation.

- Preserve approved content verbatim when saving, transferring or appending; authorization to save, extend or reorganize is not authorization to rewrite or discard knowledge.
- Treat mature authoritative documents designated by their owner as protected; obtain explicit approval for substantive changes before editing them.
- Verify requested changes against the original authoritative baseline and verify preservation of unrelated content, not merely against an intermediate rewrite.
- Recognize executable workflows, configurations and code as knowledge expressions; reference them rather than duplicate their contents in narrative documentation.
- Preserve proven environment-specific compositions and execution evidence where useful; discover and consume existing capabilities before recreating them.

## Document expression and maintenance
- Invoke the PKA documentation update skill when creating, modifying, normalizing or maintaining project documents, including this standard and the skill itself; use the current PKA method and only the owning document's applicable rules. Preserve native executable and skill formats rather than forcing OKF onto them. Treat earlier methods as historical provenance, not instructions to execute.
- Route unresolved work to the existing Implementation backlog with the intended outcome, next action and closure evidence; keep conversation summaries and interim handoffs out of permanent documentation.
- Treat this document standard as authoritative. Templates are convenient expressions of its requirements, not independent sources of requirements. Construct compliant documents directly from the applicable rules below; use templates as optional shortcuts and reconcile any divergence before completion.
- Keep the README a storefront: answer what this is and how to install or begin using it first. Put the actual quick start or a clear route to it near the top; keep developer detail elsewhere.
- Select existing document types and formatting patterns by purpose; use descriptive headings, a logical reading order, appropriate tables, diagrams, examples and a contents list when it helps navigation. Do not force irrelevant template sections or arbitrary length limits.
- Read the owning document before editing. Check new knowledge for redundancy and contradiction; update the relevant section in place, preserve distinct perspectives and reconcile contradictions against authority. Move content without silent discard; verify references and original knowledge after changes.
- Preserve native executable artifacts and source evidence; do not duplicate them as narrative merely to satisfy a template. Keep routine operational receipts and temporary logs distinct from durable findings.
- Respect existing protected-document markers, locked contracts, approved mission and decision records. Record material changes and supersession explicitly; do not reinterpret prior intent or edit historical evidence to conceal divergence.
- Consult only the applicable document standard and native OKF profile (PKA.yaml#knowledge-graph). Use existing adopted standards and deterministic validation rather than duplicating them. Keep PKA's organizing rules separate from project-specific build governance.
- Apply PKA.yaml#sdf-authoring when writing a governing Software Development Framework (SDF).


## Editorial completion

**Definition of done — mandatory semantic comparison:** Before declaring any PKA document revision complete, the executing LLM must read and directly compare the original document and the final revised document, including verified relocation destinations where applicable. Inspect actual content for changed meaning, not merely missing text: obligations, permissions, conjunctions, alternatives, conditions, scope, qualifications and relationships. Correct unintended semantic changes and repeat the comparison. Report unresolved discrepancies or inability to compare as incomplete; do not declare done or append the editorial completion marker until this gate passes. A diff, formatting check or readability score alone is insufficient.


- Make surgical revisions. Change only what is necessary for structural placement, accuracy, or editorial expression. Preserve unrelated content verbatim. Do not wholesale rewrite, delete, compress or summarize away distinct knowledge.
- Before editorial revision, compare the structurally revised project against its original authoritative baseline and verify every distinct item of knowledge remains present or has been relocated to a verified authoritative destination. Resolve omissions before proceeding.
- After editorial revision, repeat the knowledge-preservation comparison against both the pre-editorial version and the original baseline, including relocated knowledge, qualifications, evidence, references and relationships. Use diffs and inspect substantive changes; word counts and readability scores alone cannot establish preservation. Restore any unintentionally lost knowledge before declaring completion or adding the editorial completion marker.


- Follow PKA.yaml#runbook for the common workflow, including the mandatory editorial completion gate using PKA.yaml#editorial-standard. Apply the existing source standard across document types; do not duplicate or rewrite it.
- Allow drafts to develop freely until the owner signals readiness. Use the dated final-line marker defined in the runbook as the document's completion indicator, not a separate registry.

## Protected papers and governing specifications

- Discover the project's existing protections and authoring conventions for papers, specifications, SDF chapters, and other specialized documents. Do not edit, rewrite, summarize, rebalance headings, normalize metadata, reorganize or migrate protected documents under a general documentation update, release review or PKA invocation. Read/reference them as necessary; place related findings, implementation gaps and proposed amendments in existing owning records.
- Require explicit owner authorization identifying the protected document and the specific change before modifying it. Within that scope, surgically update only the authorized passage; preserve everything unrelated verbatim and verify against the original baseline. Treat approval of a general document task or schema harmonization as insufficient authorization. Never treat an implementation defect as permission to change its governing requirement.
- Apply the same preservation discipline to other approved papers, specifications, evidence and protected contracts. Use the research-paper or SDF writing pattern for new documents and explicitly authorized modifications, not retroactive normalization of a mature manuscript.

## Representative writing patterns

Use the applicable pattern, not every pattern. Normalize incoming documents into this form while preserving substantive information, evidence, authority and context. Reorganize instead of summarizing away distinct knowledge; retain diagrams, tables, examples and citations where they convey information.

| Document | Representative structure |
|---|---|
| README | Project name; concise promise and explanation; immediate install/getting started (or explicit no-install action); prerequisites as needed; capabilities, status and navigation; project reference. Use informative badges and visual hierarchy only if useful. |
| Architecture | Purpose and boundaries; visual architecture and explanation; responsibilities and interfaces; decisions and constraints; applicable verification. |
| Architecture update | Approved intent, stable decision identifier, date, rationale, status, supersession and implementation evidence when available; preserve the decision and distinguish approval from realization. |
| Standards deviation | Affected standard, explicit approved exception, date, rationale, scope, status and review or permanent disposition; place in Architecture or Environment according to the affected standard. Record unapproved nonconformance as open implementation work. |
| Evidence | Intended outcome or requirement, actual check, observed result, source and applicable measurement; distinguish failure, unverified and passed checks. |
| Backlog | Intended outcome, outstanding gap, next action, status and closure evidence; use the existing implementation home. |
| Runbook | Intended operational state; necessary prerequisites; installation, configuration, startup and verification in actionable order. Stop when the system works as intended. |
| Cookbook | Specific task and outcome; prerequisites; ordered actions; expected result and recovery where applicable. |
| Operational procedure | Purpose, entry conditions, roles and authority; coordinated actions, controls, verification and recovery as applicable. |
| Other / specialized documents (including papers) | Find and follow the applicable contribution guide, authoring instructions or existing approved document of the same type as the representative pattern. Preserve the document's content, existing conventions and protections. Do not impose a generic template. |
| SDF | Apply PKA.yaml#sdf-authoring for new frameworks or specifically authorized changes; keep governing intent, requirements, chapters and verification traceability intact. |
| Changelog | Unreleased; version and ISO date; applicable Added, Changed, Deprecated, Removed, Fixed, Security groups; meaningful changes, not a commit dump. Apply semantic versioning when the project has a versioned public contract: MAJOR incompatible, MINOR compatible additions, PATCH compatible fixes. |

Use a single H1 and meaningful, nested headings; avoid skipped levels and irrelevant template sections. Express architecture visually alongside prose. Start procedural instructions with action verbs. Use native OKF metadata for knowledge documents, including their own standards and templates where those are knowledge documents.

### README construction standard

- Center the project name (single H1), bold short promise, and one-sentence description in a GitHub-compatible HTML div.
- Place one informative flat-square badge row beneath the description. Use verified facts and real destinations; omit inapplicable badges. Order Platform, Configuration, Technology, License where applicable. Use FF1744 for Platform/Harness, 8B5CF6 for Configuration by default, 00D6C2 for Code/Technology, F59E0B for License by default. Other informational accents may use 1677FF, 8B5CF6, F59E0B, DB2777, 16A34A, EA580C, 0891B2 or 0D9488. Preserve readable contrast.
- Add bold Explore the project and navigation badges in the centered block. Use for-the-badge style; Getting Started uses EAF2EF (including labelColor), remaining navigation uses 233C40. Order Getting Started, Architecture, Environment, Runbook, Components, Roadmap; omit inapplicable destinations. Link Getting Started to #getting-started and others to actual relevant destinations. Close the div and add a horizontal divider.
- Follow with a meaningful purpose heading and editable explanatory prose. Use an optional approved project image only when relevant and authorized for repository visibility; if used, place it in a 34% image / 66% editable text table, image centered, approximately 260 pixels wide, with meaningful alt text. Omit the entire image table otherwise; do not repeat the heading.
- Include What you need with a dependency table (classification, dependency, purpose), distinguishing required and optional prerequisites where applicable.
- Include Getting started with exact verified commands or an explicit no-install action. Preserve necessary operational constraints and distinguish unverified commands from confirmed ones.
- Include a meaningful system or architecture section with one authoritative readable diagram or component listing; do not duplicate it with cards. Use Mermaid when appropriate.
- End the substantive README with Project reference, a Question / Authoritative source table linking verified existing documents and the project YAML directory when present. Do not invent destinations or project facts.
- Verify rendered Markdown, heading hierarchy, badge style and colors, navigation order and destinations, applicable sections, and preservation of original knowledge before editorial completion. Use the actual README.md format, not a text surrogate.
- Use the owner-adopted README template as a convenient implementation of these rules, not a substitute for them.

### Specialized document construction

- Use the representative patterns above as construction requirements appropriate to each document purpose. For Environment, establish operating context, required and optional dependencies, versions, configuration, access boundaries and verification. For Mission, establish purpose, intended outcomes and scope. For research papers, use the applicable scholarly genre and approved authoring conventions; distinguish established knowledge, novel contribution, method, evidence, findings and material limitations, and preserve citations. Apply PKA.yaml#editorial-standard at editorial completion across all types. For knowledge documents, apply PKA.yaml#knowledge-graph and its native OKF profile. For SDF, apply PKA.yaml#sdf-authoring. Do not invent facts or override protected documents.
- Keep readability measurements as iterative feedback, not mandatory grade-level thresholds; choose audience-appropriate targets and preserve substantive knowledge.

### Origins

- README: [GitHub README guidance](https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/about-readmes); [owner-adopted README template](https://github.com/l00p3rl00p/git-shared-workflows/blob/main/README.template.md) (purpose, quick start, visual navigation and project reference).
- Headings and instructions: [Google heading guidance](https://developers.google.com/style/headings); [Google procedure guidance](https://developers.google.com/style/procedures).
- Changelog and release versions: [Keep a Changelog](https://keepachangelog.com/en/1.1.0/); [Semantic Versioning](https://semver.org/).

Use these origins to resolve ambiguity; do not make reading the complete external guidance a prerequisite for ordinary authoring.
