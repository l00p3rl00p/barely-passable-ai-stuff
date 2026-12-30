# Branch reconciliation and administrative archival — 2026-12-30

**Owner direction:** Preserve completed reconciliations without repeating the work. One intended active JITK work branch: `release-3-any-storage`. Keep `main` and `release` as infrastructure. Exclude archival refs from routine desktop sync; queue verified closed refs for deletion after RC3 is accepted/released, but do not delete anything now. Do not act on unresolved refs or historical PRs in this tagging pass.

## Previous reconciliation recovered

- December 19 ChatGPT conversation: owner requested verification of 27 historical branches, literal tags `closed/previously-reconciled/<branch>`, and retirement; assistant reported all 27 administratively CLOSED and admitted no literal tags or deletions were performed. The branch-local CLOSEOUT.md and pinned register exist.
- December 26 ChatGPT integration review: 35 refs inspected, 27 prior exact closure tips confirmed, one extra archive contained in PR, two historical experiment workflow deltas, and four sources of work. [Preserved original report, byte-for-byte](2026-12-26-BRANCH-INTEGRATION-CHECKLIST.md); [original immutable source](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/459876a7aefb041bae65ddc62f66919c8085e101/knowledge-positions/research/ladybug/runtime/JITK-BRANCH-INTEGRATION-CHECKLIST.md). Relative links in the archival copy may resolve against its original location; use the immutable source where necessary. JITK lexical retrieval returned the original report with these findings. No historical branch re-review or whole-tree merge.
- December 30: PR 30 closed as superseded, exact tip 55742b66b8e1b0661314c1b51fbff0e6011faa29 transferred into RC3. RC3 acceptance still HOLD; closure of source consolidation is not release certification.

## Current remote snapshot and disposition

| Classification | Count |
|---|---:|
| Historical exact closeout pins | 27 |
| PR 30 consolidated and closed | 1 |
| Extra archive / contained tips (ancestry verified) | 3 |
| Finished RC3 trial branches (recorded in RC3 review, named tip verified) | 4 |
| Active RC3 | 1 |
| Unresolved, later disposition only | 16 |
| Main and release infrastructure | 2 |
| **Total remote branch refs** | **54** |

The 35 closed/completed/contained refs are marked **ARCHIVED — EXCLUDE FROM DESKTOP SYNC — DELETION ELIGIBLE AFTER RC3 RELEASE**, not active work. The 16 remaining refs are not automatically active development; they are preserved for separate minimal disposition. Existing closure of historical branches is not invalidated by ahead/behind counts, especially a branch-local administrative CLOSEOUT commit.

## Exact archival tag manifest

[Machine-readable manifest](BRANCH-ARCHIVE-MANIFEST-2026-12-30.json). All 35 lightweight tags were created locally at unchanged, exact remote branch tips. Actual remote tag publication failed: Git HTTPS push could not read a username; the authenticated GitHub connector does not expose a tag creation operation. Remote query returned zero archival tags. The table below is a verified tag **target manifest**, not a claim that remote tags exist. Do not recreate a branch named like a tag. When authorized tag-write access is available, publish only these exact tags, verify every remote ref and SHA, then record completion. Nothing was deleted or merged.

| Branch | Exact tip | Tag | Basis |
|---|---|---|---|
| `archive/kp-writer-before-lifecycle-split` | `2b343946da5df81934fda45010ebd4f6cf670eb9` | `closed/contained/archive/kp-writer-before-lifecycle-split` | Exact tip contained in RC3 history |
| `archive/ladybug-2026-12-16` | `d053c91e7a742b503f9a5c0f5999210b20856bcf` | `closed/previously-reconciled/archive/ladybug-2026-12-16` | Verified exact administrative closure SHA |
| `claude/writer-efficiency-advice` | `9655c9356e51aba6842296bca227713304e99db5` | `closed/contained/claude/writer-efficiency-advice` | Exact tip contained in RC3 history |
| `codex/reconcile-rust-kp-writer` | `55742b66b8e1b0661314c1b51fbff0e6011faa29` | `closed/consolidated/codex/reconcile-rust-kp-writer` | PR 30 closed and preserved in RC3 |
| `codex/remove-ladybug-access` | `e42711e5614dc597a1f843c06bd4295efbba1a35` | `closed/previously-reconciled/codex/remove-ladybug-access` | Verified exact administrative closure SHA |
| `docs/scanner-emitter-conformance-checklist` | `8b5936722a0f2525c890755227a66f28bfe73392` | `closed/previously-reconciled/docs/scanner-emitter-conformance-checklist` | Verified exact administrative closure SHA |
| `docs/sdf-otel-okf-work-evidence` | `5e264d0d2af124e96b4d032b91ee944168067c68` | `closed/previously-reconciled/docs/sdf-otel-okf-work-evidence` | Verified exact administrative closure SHA |
| `fix/beasts-document-parsers` | `e9d116dffe04d0db658e17265ed743a6ee18450d` | `closed/previously-reconciled/fix/beasts-document-parsers` | Verified exact administrative closure SHA |
| `fix/dropbox-ingest-mode` | `55d85ebd7b5bbfae5baf77bd3cf3c51f51628f1e` | `closed/previously-reconciled/fix/dropbox-ingest-mode` | Verified exact administrative closure SHA |
| `fix/jitk-public-source-policy` | `94d4a79a2836cf096e2ffd56fa595f31c39dc094` | `closed/previously-reconciled/fix/jitk-public-source-policy` | Verified exact administrative closure SHA |
| `fix/paper-one-ripgrep-lexical` | `b4d3a8a74d86c73aa2bb8eebcb2877c4e3602e13` | `closed/previously-reconciled/fix/paper-one-ripgrep-lexical` | Verified exact administrative closure SHA |
| `fix/semble-reuse-prepared-index` | `79e51af4a4d4e4a4630598b6a414ea37afe2dfcc` | `closed/previously-reconciled/fix/semble-reuse-prepared-index` | Verified exact administrative closure SHA |
| `ladybug-0.6.31-candidate` | `6ecf964f0fff23be54646a34bcb7eb00d2dc44bf` | `closed/previously-reconciled/ladybug-0.6.31-candidate` | Verified exact administrative closure SHA |
| `ladybug-sdf-1.2.0-conformance` | `d1b08676c30895a314412c3f7b8f8e355f175ae6` | `closed/previously-reconciled/ladybug-sdf-1.2.0-conformance` | Verified exact administrative closure SHA |
| `ladybug-touch1-discovery` | `d9cb64fc658c159bae8fb29953833dfab8a75375` | `closed/previously-reconciled/ladybug-touch1-discovery` | Verified exact administrative closure SHA |
| `maintenance/retire-30-reference-tests` | `96748a274a5defded139971fdfd33260123b01d2` | `closed/previously-reconciled/maintenance/retire-30-reference-tests` | Verified exact administrative closure SHA |
| `native-concurrency` | `676529b176af5f8dca00b932ba97fb42b0c6b9a0` | `closed/previously-reconciled/native-concurrency` | Verified exact administrative closure SHA |
| `paper-2-native-temporal-candidate` | `8ae5e646e1489dd4297dae0d4651d01370031198` | `closed/previously-reconciled/paper-2-native-temporal-candidate` | Verified exact administrative closure SHA |
| `paper-2-research-prototype` | `3b556361a9172cff2ec9d4147db2eec9b74466c3` | `closed/previously-reconciled/paper-2-research-prototype` | Verified exact administrative closure SHA |
| `pi01/public-https-acquisition` | `a60ecfe065f54c38463d82995c84d2988dbe3304` | `closed/previously-reconciled/pi01/public-https-acquisition` | Verified exact administrative closure SHA |
| `pi01/public-https-hardening` | `33dba5b611a7d7059c2d30c5a76a5841a6cc4a02` | `closed/previously-reconciled/pi01/public-https-hardening` | Verified exact administrative closure SHA |
| `pi01/source-access-diagnostics` | `6bf6aa2b071608a6afa1fcd09e8ae273cefddfe4` | `closed/previously-reconciled/pi01/source-access-diagnostics` | Verified exact administrative closure SHA |
| `pi01/workspace-route-profile` | `71f1f277599359d0baf170b91dffd3113b36b17d` | `closed/previously-reconciled/pi01/workspace-route-profile` | Verified exact administrative closure SHA |
| `release-1` | `9a921386891794d1809c749713edac98f61d6fec` | `closed/previously-reconciled/release-1` | Verified exact administrative closure SHA |
| `research/agentfixes-ast-selective-memory` | `bd70462167e06dcc8220165e7000f5be1d11858d` | `closed/previously-reconciled/research/agentfixes-ast-selective-memory` | Verified exact administrative closure SHA |
| `research/arrow-access-monte-carlo` | `b86de5bf6224217060c00986a78faa684434c0f7` | `closed/previously-reconciled/research/arrow-access-monte-carlo` | Verified exact administrative closure SHA |
| `research/ladybug-0621-control` | `c371c771133e9aa3af76d41baac7c8ed178c954c` | `closed/previously-reconciled/research/ladybug-0621-control` | Verified exact administrative closure SHA |
| `retire-scratchpad-extractor` | `3428c527a8549e97a53c214a949dbc8a7172dc28` | `closed/previously-reconciled/retire-scratchpad-extractor` | Verified exact administrative closure SHA |
| `rust-source-access-checker` | `296081a4d4571901eae011c786b058f81fed6723` | `closed/previously-reconciled/rust-source-access-checker` | Verified exact administrative closure SHA |
| `spec/unified-knowledge-context-sdk-20261120` | `bbf95eee7adf0138a3d2715dcabf0bc69ec7e68a` | `closed/previously-reconciled/spec/unified-knowledge-context-sdk-20261120` | Verified exact administrative closure SHA |
| `wip-r3-ci` | `ba30eaea93f26ad4bee47d85fbeedbf2794fa947` | `closed/completed-trial/wip-r3-ci` | RC3 review: finished branches/trials preserved; no runtime acceptance claimed |
| `wip-r3-lbmcp` | `be9578b1298734c62e68f923159ceed7db95be40` | `closed/completed-trial/wip-r3-lbmcp` | RC3 review: finished branches/trials preserved; no runtime acceptance claimed |
| `wip-r3-lbstore` | `4e6899b869226e325b7a5619609985105a0e7053` | `closed/contained/wip-r3-lbstore` | Exact tip contained in RC3 history |
| `wip-r3-methods` | `baaf6f2059e9258afb6eb6a3ea39d027bd626afd` | `closed/completed-trial/wip-r3-methods` | RC3 review: finished branches/trials preserved; no runtime acceptance claimed |
| `wip-r3-mvp` | `ab250bc68bb756751b07c12f9350613d2f61cf18` | `closed/completed-trial/wip-r3-mvp` | RC3 review: finished branches/trials preserved; no runtime acceptance claimed |


## Desktop sync / later deletion

Archival tags and a register do not themselves exclude Git fetches or free disk space. The desktop clone is not accessible from this session, so no desktop setting or local cleanup was performed. Configure its normal branch fetch selection to `main`, `release`, and `release-3-any-storage` only; retain on-demand access to historical refs and avoid automatic tag fetching. Verify the actual desktop clone, uncommitted work, unpushed local branches and existing objects before any local ref pruning or storage reclamation. Do not delete desktop work or remote refs in this pass. Defer remote branch retirement until RC3 is accepted/released and each tip is still unchanged, tagged remotely, and no open work depends on it. No automatic build, release or change to runtime.

## Unresolved references — next separate pass, not active branch proliferation

| Branch | Exact remote tip |
|---|---|
| `ci-linux-unproven` | `5158daf29d50da5faf05901bd4572fba1b4cb12a` |
| `claude/gracious-einstein-qqkz32` | `dab74088aad9461fe93c8936eaeca53c60516f44` |
| `codex/deployed-ee2-gateway-write` | `18a113713b0acaf552ae568169c5742a1337f8d6` |
| `codex/experiment-custody-pairs` | `4711f5feb93127cdd1fc45b020cbeed8301864f9` |
| `docs/gentle-intelligence-v3-red-team` | `74bf37303ef6e45076e6523f457f7253643d1c86` |
| `experiment/flat-ladybug-storage-20261220` | `df8e59cc439f509920fb75469050b4604851e2ef` |
| `experiment/okf-docling-real-parse` | `665874c922faf73e054fa73b16cc53291d6af848` |
| `fix/reference-custody` | `2ddba88dee117d2f0247913aa2071a5950885e45` |
| `fix/rust-kp-read-mcp` | `f16c7f9b762a3ffadc3100dbccf485e493d2068b` |
| `ladybug-mcp` | `2f4d96bd9fe54d9d4e25c8c2dbbfc73cc774115d` |
| `probe-ladybug-mcp` | `5f90344a1b0d3ab74fed86031bbe4d06fd003741` |
| `retrieval-zero` | `d0197c08c6522aa45e4c796a4450d11ec006b1ba` |
| `retrieval-zero-2` | `7d24977c3924c4cc6b0c0ac15870165719227d6e` |
| `vectors-steps` | `73522408d6eceac2629ded8eec5509908973badc` |
| `wip-r3-touch1` | `b63303462c864a29d56e290d71a1a13cb943bc9a` |
| `work-setup-skill` | `f0c602ce80049beb4bef1485748bf29eff25bb71` |


PRs #25 and #26 remain open on already-reconciled historical pins according to the prior review; leave their administrative closure for the separate PR pass. RC2.1 runtime installation is documented at 7e6b46d; the remote RC2.1 tag is absent and release branch diverges. Release record correction is independent of archival tagging; do not overwrite release history.

**Evidence:** [Branch closeout register](../../BRANCH-CLOSEOUT.md) (December 2026 entries), [RC3 review](../release-3/REVIEW-2026-12-29.md), [PR 30 closeout](https://github.com/l00p3rl00p/barely-passable-ai-stuff/pull/30). Archive status is administrative, not a runtime conformance claim.
