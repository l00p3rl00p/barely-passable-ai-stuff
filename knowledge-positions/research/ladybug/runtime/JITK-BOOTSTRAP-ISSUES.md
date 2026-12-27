# JITK bootstrap — shared knowledge and builder feedback

2026-12-26. Domain: `jitk-knowledge` (Ladybug, Q JITK MCP). Purpose: keep engineering knowledge current and usable while the builder delivers the major build. Bootstrap does not gate that build or require perfect functionality.

## Working paths — observed live
- native_list_databases and native_list_sources: completed.
- scan_ladybug, source_mode=ingest, commit-pinned raw GitHub files: completed; latest batch 10 files / 20 KPs, including JITK skills, MCP contract, OmniGraph skill, admit.rs and SDF lessons.
- search_ladybug, method=lexical, scope.project=jitk-knowledge: retrieved Focus Scan outcome register and branch integration checklist with exact original verification.
- resolve_ladybug with scope and returned id: returned full original bytes and matching source/span SHA-256 for both documents.
- Agents: use this domain now. Search then resolve as needed. Access from other agent sessions has not been independently tested.

## Running issue register
| ID | Observation | Working approach | Builder disposition |
|---|---|---|---|
| B01 | Filtered answer(list) returned no evidence in prior installer report; not independently reproduced here | Search + Resolve | Open |
| B02 | Lexical search reports native text absent for reference-only sources | Ingest original file | Open |
| B03 | Ranked retrieval of rendered GitHub commit page returned source_changed after successful reference admission | Commit-pinned raw file ingestion | Open |
| B04 | Large evidence exceeds inline context; resolve succeeds | Resolve returned KP ID | Known limitation, not necessarily defect |
| B05 | Scan receipt says remote cross-document URL links not materialized | Follow original links | Known limitation |
| B06 | Duplicate source URLs rejected by schema | Deduplicate caller inputs; batch then succeeds | Expected validation, not necessarily defect |

## Builder ↔ bootstrap collaboration
Builder: use the knowledge already available. Record fixes or explanations against IDs, with commit and exact operation to retry. Bootstrap: keep collecting original code, commits, decisions, experiments and upstream knowledge. When a fix is reported, exercise that retrieval path against real work and update this register. Do not stop collecting because an optional path fails. Use logging when useful; do not launch a separate remediation campaign. Distinguish observed failure from suspected cause and expected limitation. Preserve existing knowledge and use the existing domain.

## Evidence
- Outcome register: https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/e34e5198241bfac129be88da8a7327e6c790276a/knowledge-positions/research/ladybug/runtime/JITK-CORRECTED-OUTCOME-REGISTER.md
- Integration checklist: https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/459876a7aefb041bae65ddc62f66919c8085e101/knowledge-positions/research/ladybug/runtime/JITK-BRANCH-INTEGRATION-CHECKLIST.md
- Latest acquired commits: ea34c1d68768d92c827fdbf0bdca7f72ffcc18b3, 0e4890da450f7ff09fdbe662777b0d2f340547f8, 63be2c6d656fb43c38f3773bcfecfb3581469879.
