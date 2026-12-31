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

## Four-part architecture — documentation, knowledge and outcomes

### 1. Knowledge administrivia — the schema
Organize project information predictably; establish where knowledge belongs; format documents for human readability; maintain references and document identities; prevent duplication, uncontrolled growth and knowledge loss; protect authoritative documents; apply Open Knowledge Format (OKF) metadata where appropriate for discovery and reuse. Define how knowledge is correctly written, organized and maintained, not how software must be built.

### 2. Organized project and operational documentation — the structure
Organize the correctly expressed knowledge within the five project domains. Make it navigable for understanding and actionable for people about to use the system. The General Documentation domain contains the foundational Runbook, cookbooks, operational procedures and general use documentation; other subject-specific knowledge remains in its owning domain.

### 3. Substantive knowledge and engineering doctrine — the material
Write the actual knowledge that populates the organized structure in part 2, following the schema in part 1. Include applicable human outcomes, architecture, specifications, engineering doctrine, implementation knowledge, acceptance criteria, evidence and operational knowledge. Treat project-specific methods such as the Human SDK and Software Development Framework (SDF) as knowledge assets, not mandatory documentation-administration rules. Use SDF authoring guidance as instructions for that document type, not as a demand to adopt a particular framework.

### 4. Knowledge application and outcomes — the value
Enable humans and intelligence to discover, select, understand, reuse and apply the correctly written knowledge in part 3, organized through part 2 according to part 1. Realize intended outcomes through action and verify actual results; do not equate well-written documentation with an achieved outcome. A Just-in-Time Knowledge (JITK) skill or deterministic Doctrine Loader can support knowledge application without owning the documentation schema or structure.

```text
1. Knowledge administrivia — schema
              │ governs expression and organization
              ▼
2. Organized project and operational documentation
              ▲
              │ populated with
3. Substantive knowledge and engineering doctrine
              │ correctly expressed and organized, then applied
              ▼
4. Knowledge application and outcomes
```

Keep these four responsibilities distinct. Part 1 governs how to express and maintain parts 2 and 3; part 2 provides the organized home for part 3; part 4 is the value realized by applying part 3. The documentation schema does not prescribe the substantive engineering doctrine or the mechanisms used to retrieve and apply it.
