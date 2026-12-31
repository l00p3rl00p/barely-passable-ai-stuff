# Architecture
Use README.md as the human entry point and PKA.yaml as the directory. Establish five domains: Mission (intent), Architecture (design and rules), Environment (conditions and dependencies), Implementation (actual realization), Runbook (operation). Organize implementation by meaningful functional boundaries. Allow independently meaningful components to recursively adopt the same structure inside Implementation; do not impose it on every code folder. Reference shared knowledge rather than duplicate it. Preserve component knowledge on extraction. Consult PKA.yaml entries document-rules and knowledge-graph for governing conventions.

Require a foundational document for each of the five domains, even when its content is brief. Establish mission before organizing implementation. Express architecture visually using a simple diagram (Mermaid or ASCII) alongside necessary prose. Preserve native implementation paths required by existing tools; do not relocate assets merely for structural conformity.

```text
README.md → PKA.yaml (stable document directory)
             ├── Mission
             ├── Architecture
             ├── Environment
             ├── Implementation (including independent component projects when warranted)
             └── Runbook
```

## Runbook domain
Define the foundational Runbook as a concise, actionable path to getting the system up and running as intended. Include necessary installation, configuration choices and their rationale, startup and verification of intended operation. Finish when the system is operational as intended.

Organize the broader Runbook domain around people about to act with, within, or to the system to achieve its intended outcomes. Include cookbooks for specific tasks (such as upgrades, database updates, maintenance or recovery), executable procedures and supporting operational documentation where warranted. Keep these distinct from the tight foundational Runbook; do not turn it into a comprehensive manual.

Treat pure documentation as a medium of knowledge expression across all five domains, placing it according to its purpose rather than creating a separate documentation domain.
