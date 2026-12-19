# Branch closeout register

Snapshot: 2026-12-18. Compared every existing branch against main using GitHub ancestry. This register records integration separately from build and acceptance. A zero-ahead branch is fully contained in main; it is not evidence of a successful build. Historical branches with unique commits may be superseded, but require SDF-RECON-01 disposition before closure. Do not repeat reconciliation of a recorded closed branch unless its tip changes or new contradictory evidence appears.

## Reconciliation procedure — contribution-first (2026-12-18)

Before inspecting any outstanding branch, enumerate exact current tips and unique commit sets against main. Subtract already reconciled contributions at their pinned revisions; identify shared commit sets across remaining branches and inspect their effective deltas only once. Work oldest outstanding contribution first (author chronology of actual divergent commits, not branch label or behind count). If a branch is an ancestor of another, close the smaller branch when its shared contributions are resolved, then review only the descendant's additional changes. Check later overrides/reverts before inheriting a disposition; a shared SHA is evidence of common history, not proof of unchanged final behavior. Compare against current Python reference first, then Rust/SDF/research, and link existing user stories or add missing outcomes. Preserve transferable engineering lessons with actual source code examples and immutable evidence; do not bulk-copy obsolete benchmarks or reports. Commit only missing material, verify readback, and record each branch's disposition once. No new builds without joint approval.

Initial deduplication of the 13 outstanding pinned branches: 132 branch-commit occurrences, 90 distinct commit SHAs (42 repeated occurrences removed from review scope). The 13 commits ending at `37842cbdbc11680ece57bfe92ef413763cebc6b9` (fix/semble-reuse-prepared-index) are shared by fix/beasts-document-parsers and fix/paper-one-ripgrep-lexical. The next 16 ending at `4e30062d3f64507a6056dfc53e0c2f0a9c32d4eb` are shared by beasts and ripgrep; ripgrep alone adds 782ef789 and 332c6e24. Review the three as one incremental contribution chain, with individual closeouts. Other outstanding sets have no exact SHA overlap in this snapshot; equivalent behavior may still be present in main. Recheck tips if changed.

## Integration closed — merged or otherwise fully contained

| Branch | Integration | Build acceptance |
|---|---|---|
| fix/jitk-public-source-policy | Contained in main (0 unique commits) | Not verified in this audit |
| ladybug-touch1-discovery | Contained in main (0 unique commits) | Not verified in this audit |
| maintenance/retire-30-reference-tests | Contained in main (0 unique commits) | Not verified in this audit |
| native-concurrency | Contained in main (0 unique commits) | Not verified in this audit |
| pi01/public-https-acquisition | Contained in main (0 unique commits) | Not verified in this audit |
| pi01/public-https-hardening | Contained in main (0 unique commits) | Not verified in this audit |
| pi01/source-access-diagnostics | Contained in main (0 unique commits) | Not verified in this audit |
| pi01/workspace-route-profile | Contained in main (0 unique commits) | Not verified in this audit |
| release-1 | Contained in main (0 unique commits) | Not verified in this audit |
| retire-scratchpad-extractor | Contained in main (0 unique commits) | Not verified in this audit |
| rust-source-access-checker | Contained in main (0 unique commits) | Not verified in this audit |

## Outstanding disposition

| Branch | Unique commits | Status |
|---|---:|---|
| archive/ladybug-2026-12-16 | 4 | Reconciliation and build applicability/evidence not closed |
| docs/sdf-otel-okf-work-evidence | 1 | Reconciliation and build applicability/evidence not closed |
| fix/beasts-document-parsers | 29 | Reconciliation and build applicability/evidence not closed |
| fix/dropbox-ingest-mode | 4 | Reconciliation and build applicability/evidence not closed |
| fix/paper-one-ripgrep-lexical | 31 | Reconciliation and build applicability/evidence not closed |
| fix/rust-kp-read-mcp | 29 | Reconciliation and build applicability/evidence not closed |
| fix/semble-reuse-prepared-index | 13 | Reconciliation and build applicability/evidence not closed |
| paper-2-native-temporal-candidate | 1 | Reconciliation and build applicability/evidence not closed |
| paper-2-research-prototype | 8 | Reconciliation and build applicability/evidence not closed |
| research/arrow-access-monte-carlo | 5 | Reconciliation and build applicability/evidence not closed |
| research/ladybug-0621-control | 1 | Reconciliation and build applicability/evidence not closed |


## Individually reconciled branches

### spec/unified-knowledge-context-sdk-20261120 — FINISHED — SUPERSEDED, KNOWLEDGE PRESERVED

- Inspected tip: [66f22a3b1d3a207f91a344c8cffe6e51cec74dce](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/66f22a3b1d3a207f91a344c8cffe6e51cec74dce). Original purpose: executable shared UKC/1 record and native Rust OmniGraph ingestion candidate; [PR #5](https://github.com/l00p3rl00p/barely-passable-ai-stuff/pull/5). First unique commit 2026-11-21 00:14:13 UTC; 37 unique commits, 11 net changed files, divergence at fe3abff3a03972e0f93b81325e4579cc6dc8230b. Reviewed unique commit chronology/messages, net source, tests, workflow and specification structure.
- Covered and recoverable: common identity, native parser capture, source evidence, graph/proximity, GPS field crosswalk and selective enrichment in current SDF contracts and Python reference; OKF roundtrip in current Rust. Historical SDK code/tests remain available at the pinned tip and are referenced in the Rust capability register. No old crate, workflow, mandatory vector computation, Touch-1 admission, debug-string serialization or NDJSON sidecar reinstated.
- Missing evidence recovered into main: literal GPS fixture and three original verification probes under conformance/fixtures and conformance/probes. All four restored blobs verified identical to historical tip. Integration commits 83864568892f5d9bad85b7906527e2782d208b55, 058ecde4c17acbd8b07c449c1a394db3e05b8931, 171bf90a9da43a8750a73075b2b95c6d9d973ea6, 5eec79070d90b5225922d99cc63650ff87414b66. Evidence text corrected in readers/native-parser-fidelity.md, conformance/characterization.md, docs/authority-and-evidence.md (ed034d2, c41db71, b8b7e96).
- Retained outcomes and acceptance references: [Rust capability register](RUST-CAPABILITY-RECONCILIATION.md#historical-sdk-reconciliation--pr-5-tip-66f22a3), integration commit 07c2dc550e593c2c6603ca92b25b15fca4bec41b. Added P001–P003 and O049–O050, including independent performance-target/completion reporting, complete native observations, opaque file discovery, labeled-field evidence and authoritative publication verification; existing stories linked to sources. No new architecture.
- Build applicability: no application build required for historical probe restoration and documentation; no build dispatched or test executed. Historical results remain characterization; Python probes require original dependencies and GPS requires original Scratchpad code. Current Rust acceptance remains open under the existing conformance register, including mixed-format parser fidelity and field crosswalk. No claim of current runtime acceptance or demonstrated new regression. Branch integration disposition is superseded, not literally merged. Keep branch; do not reopen without changed tip or contradictory evidence.

### docs/scanner-emitter-conformance-checklist — FINISHED — EQUIVALENT ALREADY IN MAIN

- Inspected tip [fc84cc41d57b2b84ce0279092af5b850466006f4](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/fc84cc41d57b2b84ce0279092af5b850466006f4), first and sole unique commit 2026-11-27 16:24:26 UTC, merge base 05080566b259e26a07e3c432173a8279a943599a; 659 commits behind inspected main f7b39a6. Associated [PR #7](https://github.com/l00p3rl00p/barely-passable-ai-stuff/pull/7). Original checklist purpose already represented by conformance/scanner-emitter-checklist.md and mandatory checklist register; actual outstanding commit changes six Markdown files only.
- All individual contributions covered and recoverable: Touch 0 writer, Touch 1 deterministic enrichment, Touch 2/3 intelligence in core/lifecycle.md (agent-contribution.md delegates to it); Python deterministic_enrichment.py and MCP seam retain reference mechanism. OKF v0.3 pin 527e81a and x-ukc spelling in contracts/common-record.md, public-operations.md and UKC-20; Python jitk_ladybug.py exports x-ukc, Rust export.rs/import.rs use it. Reader crosswalk now delegates to common record; source-mappings.md explicitly labels x_ukc examples as historical and current x-ukc spelling. No need to overwrite historical evidence or evolved documents.
- Missing functional/intellectual content: none identified from complete sole-commit diff. Existing Rust stories and verification conditions cross-referenced in RUST-CAPABILITY-RECONCILIATION.md, integration commit [872c2ee02f2811b2638f83b4fb06dc5bbd4a86b6](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/872c2ee02f2811b2638f83b4fb06dc5bbd4a86b6), verified by readback. No duplicate SDF or story added.
- Build applicability: documentation only, no application build or test required for branch disposition; no build/test triggered. Existing runtime acceptance remains separately governed by conformance. No regression attributable to the branch identified by source comparison. JITK hybrid lookup returned no evidence with incomplete reference lexical coverage; authoritative original files inspected directly. No unresolved branch-specific contribution; not literally merged.

### codex/remove-ladybug-access — FINISHED — SUPERSEDED, KNOWLEDGE PRESERVED

- Inspected [tip 23f820fce2abe50e17453b00b665c56cd23916af](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/23f820fce2abe50e17453b00b665c56cd23916af), 32 unique commits beginning 2026-11-29 21:20:14 UTC, merge base 55fdf7c9c9f2a4d287a6ef83e7502c28707471c3; 109 changed paths. [PR #8](https://github.com/l00p3rl00p/barely-passable-ai-stuff/pull/8) was closed as superseded. Actual scope includes initial native Ladybug implementation, retrieval, lifecycle, packaging and red-team investigation; final commit removes ACCESS.md.
- Native typed observations, batching, source admission, ranked retrieval, scope coverage and lifecycle mechanisms remain in Python reference and evolved implementation; old packaging/skills superseded by current release paths. Reuse authorization and one-record/auxiliary-payload rules already in SDF and OR-01–09. No ACCESS.md restoration, old runtime or rejected patch adopted.
- Owner-approved disposition: preserve transferable lessons with actual code examples and immutable original evidence, not bulk historical benchmark/report copies. [Engineering lessons integration](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/a4e275fd031636954e7759a8fea35576d2def10d) and [Rust acceptance crosswalk](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/a9c213cce8bdb729efa3687c67d6fa374b102b94) retain resource limit diagnosis, physical vs logical duplication, parser classification, edge integrity and worst-case source expansion. Historical evidence and code recoverable at pinned tip; local-only scratch artifacts not claimed recoverable.
- Build applicability: documentation only; no new application build required, no build/test triggered. Historical candidate NO-GO is preserved, not converted to current acceptance. Existing Rust verification remains open; branch is superseded rather than merged. No branch deletion. JITK ranked retrieval returned partial coverage with exact evidence leads; original Git files and history inspected directly.

### ladybug-sdf-1.2.0-conformance — FINISHED — EQUIVALENT ALREADY IN MAIN

- Inspected [tip ef609d926d73ce7d6dc799348c4d6e008c58f123](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/ef609d926d73ce7d6dc799348c4d6e008c58f123). 34 unique commits starting 2026-11-29 21:20:14 UTC; comparison to completed codex/remove-ladybug-access tip 23f820fce2abe50e17453b00b665c56cd23916af gives common ancestor f4130d297553bf7cbff7733b7313a05610fd61b5 (31 shared unique commits), three additional commits on this branch, one on the other. Shared implementation, research and evidence reconciled in prior closeout c17976e15b4cd83f2efa48f011d3789b7cdf5178; do not duplicate.
- Three additional commits f462eac3 (remove ACCESS.md package inventory), db46c309 (reverse removal), ef609d92 (replace ACCESS.md with short public-safe note). Net branch-specific diff is ACCESS.md only. Current README.md and RUNBOOK.md already provide private operator configuration, installation, client registration, separate authorized source access and existing owner boundaries; installed generic and native skills are verified in install.sh, with current skill guidance at skills/jitk-ladybug/SKILL.md. Original code and note recoverable at pinned tip. No obsolete ACCESS.md or package inventory restored; no new user stories necessary.
- Integration evidence: inherited code-backed lessons and Rust story crosswalk a4e275fd031636954e7759a8fea35576d2def10d / a9c213cce8bdb729efa3687c67d6fa374b102b94; current original files inspected. No branch-specific missing capability or new regression identified. Build applicability: net documentation-only, intermediate package change reverted; no new build/test required or triggered. Historical and current runtime acceptance remain separate; not literally merged.

### ladybug-0.6.31-candidate — FINISHED — EQUIVALENT ALREADY IN MAIN

- Inspected tip [04b99966bd231e10a655aaf7c363b7622ca61512](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/04b99966bd231e10a655aaf7c363b7622ca61512), two unique commits (starting 2026-12-02 02:09:15 UTC), 13 changed paths. Scope: native snapshot concurrency, finalization/cancellation/receipt corrections, ORT, and exact release selection. No overlap with other outstanding SHA sets.
- All contributions already covered and recoverable. Actual Python jitk_ladybug.py read_snapshot, mcp_seam.py native_worker and publication/read gates evolved in main; install.sh retains exact ref selection, fail-closed expected revision and installed identity verification. Existing test_install_release_selection.py, ORT-ARCH.json and ORT_TRACE.json match historical blobs exactly; test_request_concurrency.py retains the real source-delivery, snapshot, publication and cancellation tests. README/RUNBOOK/implementation manifest evolved; no historical release pin or default reinstated.
- Actual code examples and observed before/after results already preserved in research/ladybug/LESSONS-LEARNED-AND-APPLIED.md, MCP-ACCEPTANCE.md and ORT_REPORT.md. Historical isolated 0.6.31 engineering GO/default live promotion BLOCK is not current acceptance. Existing release-selection regression and historical real installer execution are recoverable. No bulk evidence restoration.
- Integration: existing Rust stories O024–O035/O048 linked to acceptance; added O051 for exact authorized release installation with no fallback, preserve configuration and actual entry-surface verification, commit [e544cb776f536eedc9fb7447db7c284a13fbeef4](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/e544cb776f536eedc9fb7447db7c284a13fbeef4), verified. No missing runtime code identified; no application build needed for documentation-only cross-reference. No new build/test triggered; historical acceptance is version-scoped and current Rust acceptance remains open. Branch equivalent, not literally merged.

### research/agentfixes-ast-selective-memory — FINISHED — SUPERSEDED, KNOWLEDGE PRESERVED

- Inspected tip [182fa86e75b8c0b40b9daf8c6a1fe24956111c87](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/182fa86e75b8c0b40b9daf8c6a1fe24956111c87), four unique commits starting 2026-12-03 17:20:03 UTC; three changed documents, no runtime code. Intermediate temporal roadmap proposal reverted. Original selective research note remains recoverable at exact tip.
- Existing graph relationship vocabulary, evidence qualification, bounded working sets, structural transfer and iterative retrieval already in main. Automatic cross-file resolution/structural-signature matching and native knowledge branching remain exploratory, not established capabilities or new requirements. Historical retrieval noise and old session failure observations are investigation leads, not current runtime proof.
- Preserved missing attribution and consulted research precedents in ATTRIBUTION.md (f3e79c8c468eb81aabaa443b4480232a01e474ef); deferred research and selective capture/reconciliation lessons in ROADMAP.md (c7cd5a5b7225a198104bcf37ce7d239ca9bf665e); actual historical AgentFixes scanner excerpt independently fetched from pinned original, with evidence/uncertainty acceptance cross-reference in RUST-CAPABILITY-RECONCILIATION.md (80385c4fb9703cb9b74c0ecb6ce60dd08915b0df). Preserve intellectual growth and pinned original links, not near-verbatim conversation dump or old scanner. Existing user stories cover transferable outcomes; no new mandatory features.
- Documentation-only disposition; no application build or test needed or triggered. Research hypotheses remain unverified; no runtime acceptance claimed. No branch deletion or literal merge.

## New Rust build branch gate

HOLD. Do not create the new branch until all outstanding branches have an evidence-backed disposition and applicable build evidence is established. Documentation-only and retired research branches must have explicit build applicability recorded rather than fabricated build success. No automatic builds; obtain joint approval before triggering builds. No branch deletion authorized by this register.
