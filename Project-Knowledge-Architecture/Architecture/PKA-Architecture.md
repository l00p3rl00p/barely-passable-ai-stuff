---
type: Specification
title: "PKA architecture"
description: "Five project domains and six layers of knowledge organization and realization."
tags: ["architecture","project-documentation"]
status: draft
x-repo-knowledge:
  schema_version: 1
  profile: specification
  topics: ["knowledge standards","human-organized documentation","knowledge application"]
  aliases: []
---

# Architecture
Use README.md as the human entry point and PKA.yaml as the directory. Establish five domains: Mission (intent), Architecture (design and rules), Environment (conditions and dependencies), Implementation (actual realization), General Documentation (use and operation). Organize implementation by meaningful functional boundaries. Allow independently meaningful components to recursively adopt the same structure inside Implementation; do not impose it on every code folder. Reference shared knowledge rather than duplicate it. Preserve component knowledge on extraction. Consult PKA.yaml entries document-rules and knowledge-graph for governing conventions.

Require a foundational document for each of the five domains, even when its content is brief. Establish mission before organizing implementation. Express architecture visually using a simple diagram (Mermaid or ASCII) alongside necessary prose. Preserve native implementation paths required by existing tools; do not relocate assets merely for structural conformity.

```text
README.md → PKA.yaml (stable document directory)
             ├── Mission
             ├── Architecture
             ├── Environment
             ├── Implementation (including independent component projects when warranted)
             └── General-Documentation
```

## General Documentation domain
Define the foundational Runbook as a concise, actionable path to getting the system up and running as intended. Include necessary installation, configuration choices and their rationale, startup and verification of intended operation. Finish when the system is operational as intended.

Organize the broader General Documentation domain around people about to act with, within, or to the system to achieve its intended outcomes. Place the project Runbook first. Use a Cookbooks/ folder for proven recipes for specific tasks (such as upgrades, database updates, maintenance or recovery); use Operational-Procedures/ for more involved, coordinated or controlled activities, not ordinary recipes. Include other general user-facing documentation where warranted. Keep these distinct from the tight foundational Runbook; do not turn it into a comprehensive manual.

Treat pure documentation as a medium of knowledge expression across all five domains, placing it according to its purpose rather than treating General Documentation as a catch-all for all documents.

## Knowledge ownership
Treat the five domains as mandatory foundations, not a limit on the number of documents. Recognize established document types by their purpose; preserve their names and knowledge where appropriate.

| Knowledge | Owning domain |
|---|---|
| User outcomes, mission and success signals | Mission |
| Design, governing specification, approved architecture updates, architectural standards deviations | Architecture |
| Runtime conditions, dependencies, configuration and environmental standards deviations | Environment |
| Realization, delivery roadmap, changes, testing and evidence of actual implementation | Implementation |
| Runbook, cookbooks, complex operational procedures and other general use documentation | General Documentation |

Keep approved intent distinct from realized behavior. Preserve decision identities and supersession, and identify implementation evidence without rewriting the governing specification to match the implementation. Assign standards deviations to the affected domain; preserve the approved exception and rationale.

## Six-layer architecture — knowledge organization and realization

### 1. Knowledge standards — the schema
Define how to write, format, normalize and maintain knowledge consistently: metadata, headings, tags, references, meaningful sections, document identity and source provenance. Make it useful, findable, human-readable and usable across authors and agents. Preserve authoritative knowledge without duplication, uncontrolled growth or information loss.

### 2. Human-organized project documentation — the structure
Organize the correctly expressed knowledge in the five project domains. Prioritize human navigation and reading; the hierarchy, YAML directory and document metadata also support machine discovery. General Documentation is the home for the foundational Runbook, cookbooks, operational procedures and other use documentation.

### 3. Substantive knowledge — the material
Write the actual knowledge that populates layer 2 using layer 1: human outcomes, papers, specifications, architecture, engineering doctrine, acceptance criteria, evidence and operational knowledge. Treat the Human SDK and SDF as substantive knowledge assets where applicable; use SDF authoring guidance for the document type rather than imposing a specific framework.

### 4. Knowledge application — the use
Discover, select, understand, reuse and apply the substantive knowledge to a question, decision, design, experiment or action. A deterministic document loader or other access mechanism may assist without owning the documentation standards.

### 5. Implementation — the realization
Physically realize the applied knowledge when warranted, for example in code, configuration, workflows or operational practice. Preserve the distinction between what is specified and what is actually implemented.

### 6. Outcomes — the value
Observe and verify the results of knowledge application and implementation against the intended human outcomes. Do not confuse good documents or delivered artifacts with achieved outcomes.

```text
Knowledge organization
  1. Knowledge standards ── govern expression ──┐
  2. Human-organized project documentation ◄─────┤
  3. Substantive knowledge ── populates 2 ────────┘
                           │
                           ▼ when applicable
Knowledge realization
  4. Knowledge application
  5. Implementation (where warranted)
  6. Outcomes
```

The first three layers establish useful, consistent and organized knowledge; the latter three describe its potential realization. A paper or specification can be complete without a physical implementation. This is an architecture of responsibilities, not a mandatory six-stage workflow.
