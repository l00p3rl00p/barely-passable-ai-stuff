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
