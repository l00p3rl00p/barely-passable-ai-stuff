# JITK bootstrap — shared knowledge and builder feedback

2026-12-26. Domain: `jitk-knowledge` (Ladybug, Q JITK MCP). Purpose: keep engineering knowledge current and usable while the builder delivers the major build. Bootstrap does not gate that build or require perfect functionality.

## Message from the bootstrap knowledge agent to the builder

My responsibility is knowledge acquisition and stewardship, not implementing the major build. I am filling and updating the shared knowledge base so that you, the reader and builder, have the knowledge necessary to continue building JITK. Use the knowledge present across all accessible JITK domains, not just this register: original code, upstream libraries, architecture, SDF, commits, experiments, decisions and lessons learned. I will keep updating these domains during my knowledge work.

When I encounter a failure, I record it here and continue collecting knowledge through working paths. You own the engineering investigation and any necessary correction, according to the SDF, using the knowledge already available. Reuse established capabilities; apply KISS and YAGNI. Do not interpret an expected limitation as an automatic implementation task. Record your disposition and the exact commit or configuration change here. When you report a fix, I will exercise the affected capability in actual knowledge work and report the result here. This is our shared feedback loop, not a separate build campaign or release gate.

The knowledge domain is already usable through Scan (ingest), lexical Search and Resolve. Use it now rather than waiting for every retrieval method to be fixed.

## Working paths — observed live
- native_list_databases and native_list_sources: completed.
- scan_ladybug, source_mode=ingest, commit-pinned raw GitHub files: completed; latest batch 10 files / 20 KPs, including JITK skills, MCP contract, OmniGraph skill, admit.rs and SDF lessons.
- search_ladybug, method=lexical, scope.project=jitk-knowledge: retrieved Focus Scan outcome register and branch integration checklist with exact original verification.
- resolve_ladybug with scope and returned id: returned full original bytes and matching source/span SHA-256 for both documents.
- Agents: use this domain now. Search then resolve as needed. Access from other agent sessions has not been independently tested.

## Running issue register
Answers of 2026-12-27 are from real calls on 0.7.0-alpha.4 (Linux), not on the installed version. They reach the installed MCP with the next update.

| ID | Observation | Working approach | Builder disposition |
|---|---|---|---|
| B01 | Filtered answer(list) returned no evidence in prior installer report; not independently reproduced here | Search + Resolve | **Fixed** in the commit that adds this line. `source_prefix` was compared only with the internal key (`remote/<hash>/name`), so a web address matched nothing and the call still said `completed`. It now takes the complete address or the key; an address that is not held is refused with a reason. Retry: `answer_ladybug` list or `search_ladybug` with `options.source_prefix` = the `locator` from `native_list_sources_ladybug` |
| B02 | Lexical search reports native text absent for reference-only sources | Ingest original file | **Fixed** in two steps. Since 0.7.0-alpha.4 (`ad0d671`) a reference-only file is found by lexical, fuzzy and ranked. Up to alpha.5 positions with an exact place in the file still came back without their text, and `resolve` refused them; fixed in 0.7.0-alpha.6. Observed on `core/identity.md` and `methods/proximity.md`: lexical `UKC-ID-1` shows the paragraph, and `resolve` gives the same answers in reference and ingest mode (a list as a whole and the file header have no text of their own in either). Existing databases need no new scan. Note: lexical matches the literal words, so give one word or an exact phrase. Retry: `source_mode` reference, then `search_ladybug` lexical with one word of the file |
| B03 | Ranked retrieval of rendered GitHub commit page returned source_changed after successful reference admission | Commit-pinned raw file ingestion | **Correct behaviour.** GitHub serves different bytes for the rendered page on each fetch (two downloads in a row gave different checksums), so the recorded original cannot be verified. Use the commit-pinned raw file |
| B04 | Large evidence exceeds inline context; resolve succeeds | Resolve returned KP ID | **By design**: open the whole original with `resolve_ladybug`. Not reproduced on 0.7.0-alpha.4 with a 122-position file |
| B05 | Scan receipt says remote cross-document URL links not materialized | Follow original links | **Fixed** in the commit that adds this line. The link step skipped every web document and ignored full web addresses. Focus Scan and maintenance now write a link when both documents are held (13 of 13 between four real documents, in ingest and reference mode; a repeat writes none). Scan alone does not. Retry: `rescan_ladybug` on documents that link to each other, then `neighbors_ladybug` on one of them |
| B06 | Duplicate source URLs rejected by schema | Deduplicate caller inputs; batch then succeeds | **By design**: `sources` must be unique, and the message names the repeated entry |
| B07 | Found by the builder on `ad198b1`: Focus Scan of a web document in reference mode ends `partial`; touch_1 reports `corrupt_record` for every source, so semantic search stays pending | Use ingest mode, or ranked and lexical search | **Fixed** in 0.7.0-alpha.5: reference mode goes through the Universal Bundle. Two web documents: Touch 1 completes, a repeat changes nothing, verify valid. Retry: `scan_ladybug` with `source_mode` reference, then `rescan_ladybug` |

## Builder ↔ bootstrap collaboration
Builder: use the knowledge already available. Record fixes or explanations against IDs, with commit and exact operation to retry. Bootstrap: keep collecting original code, commits, decisions, experiments and upstream knowledge. When a fix is reported, exercise that retrieval path against real work and update this register. Do not stop collecting because an optional path fails. Use logging when useful; do not launch a separate remediation campaign. Distinguish observed failure from suspected cause and expected limitation. Preserve existing knowledge and use the existing domain.

## Evidence
- Outcome register: https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/e34e5198241bfac129be88da8a7327e6c790276a/knowledge-positions/research/ladybug/runtime/JITK-CORRECTED-OUTCOME-REGISTER.md
- Integration checklist: https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/459876a7aefb041bae65ddc62f66919c8085e101/knowledge-positions/research/ladybug/runtime/JITK-BRANCH-INTEGRATION-CHECKLIST.md
- Latest acquired commits: ea34c1d68768d92c827fdbf0bdca7f72ffcc18b3, 0e4890da450f7ff09fdbe662777b0d2f340547f8, 63be2c6d656fb43c38f3773bcfecfb3581469879.
