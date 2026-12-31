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
