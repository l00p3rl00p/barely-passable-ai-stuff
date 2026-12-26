# JITK Release 1 — first usable engineering release

**2026-12-02 · Release 1, normal main installer; maintenance update 2026-12-06.**

The mission is to give intelligence expansive, source-backed just-in-time knowledge: immediate, surrounding, generative, transferable and ephemeral knowledge that strengthens task-specific intuition. The human prompt supplies the initial direction. Retrieval, methods, relationships and algorithms can be combined to discover unexpected structure and enable principled exaptation; premature filtering can hide useful connections. The universal extraction/emission/deterministic-write/enrichment boundaries and native destination capabilities remain the architecture, not commitments to one database or one writer.

## Package

| Component | Release identity |
|---|---|
| Ladybug runtime and MCP | 0.6.33, corrected remote-reference refresh release [099955f](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/099955f0b9c7459cd6b95ce62f03b98130a34534) (merged [PR #10](https://github.com/l00p3rl00p/barely-passable-ai-stuff/pull/10); tested tree `b529f2279956c92ed79cd56a4964cfe4b308aa2a`). Original 0.6.32 runtime evidence: [cdb9aca](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/cdb9aca0fa507ec0dd6cbb43123df70febce1195). The installer prints the exact current package revision. |
| Native dependencies | Ladybug 0.23.1, Arrow 26.0.1, Python 3.12; exact pinned native extractor/PDFium and dependency declarations in the existing installation path |
| Q JITK gateway | 0.6.17, hosted source revision `ac3d7fad96b8f8144572a7eb9bd13a12b027e63b`; archived in the operator-owned private scratchpad; original hosted gateway remains the deployment authority |
| Skills | [Generic JITK](skills/jitk/SKILL.md) and [native Ladybug](research/ladybug/skills/jitk-ladybug/SKILL.md) shipped with the existing installer; gateway MCP descriptions preserve expansive use and combinations |
| SDF | Implementation explicitly pins SDF 1.6.1 at `130d03f67ddc59285b6e9f19b17d13367ba60c3b` / UKC/1. The independently evolving [main SDF 1.8.0](SDF/README.md) is not silently substituted for that tested pin. |

Normal release selection is now `refs/heads/main`; `refs/heads/release-1` remains the frozen named source ref. The actual resolved Git commit identifies the exact package; no installer hard-coded commit is added. The package retains the same entry point, same native dependencies, same source/evidence and transaction semantics, no extra database or service, and no new parser or gateway deployment. It does not include personal knowledge, credentials or provider configuration.

## Install only if needed

Current 0.6.33 users do not need to reinstall. Upgrade from 0.6.32 to obtain the remote-reference refresh fix. New installation and upgrades use the same entry point:

This command installs the older Python server, which is not maintained on this branch. The Rust server is updated with [upgrade-q-jitk-workspace.sh](research/ladybug/runtime/upgrade-q-jitk-workspace.sh); see [Native Ladybug Rust deployment](../AGENTS.md#native-ladybug-rust-deployment).

```bash
bash <(curl -fsSL https://raw.githubusercontent.com/l00p3rl00p/barely-passable-ai-stuff/main/knowledge-positions/research/ladybug/install.sh)
````

Choose 1 (Upgrade — preserve existing databases and configuration). KEEP preserves existing selected databases and authorization configuration. The installer prints the actual commit and validates the installed version, and can optionally verify an independently supplied expected revision. The current native runtime identity is 0.6.33; the frozen release-1 ref retains the original 0.6.32 evidence. For an interruption after stopping owners, repeat this same KEEP installation, check per-owner service status and inspect logs if needed; never reset to fix an installation failure. See [Ladybug runbook](research/ladybug/RUNBOOK.md#1-install-or-reinstall).

### Public packaging and source retirement — 2026-12-03

The universal extractor and native serialization code have moved into [the canonical public Rust sources](languages/rust/README.md), eliminating the private checkout requirement. The four previously released source blob IDs are unchanged; runtime package identity stays **0.6.32**. Build and verify the bundled native adapter before stopping owners or a confirmed clean erasure. The initial empty ordinary install creates the default domain; existing or explicitly selected missing domains are not silently overwritten. The [first document walkthrough](research/ladybug/RUNBOOK.md#first-local-document-no-ai-required) requires no AI.

Exact packaging acceptance candidate: [44130a162e7b643f0abff077d1b5bdd85cae540c](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/44130a162e7b643f0abff077d1b5bdd85cae540c). Two independent static reviews passed after corrections; six independent chaos/failure cases preserved all pre-existing fixture bytes (including confirmed clean with missing Cargo and explicit extractor override). A clean isolated Linux installation fetched this public revision, compiled the native adapter in 72 seconds, validated PDFium, installed the exact runtime and both packaged skills, created the default domain and registered Codex/Antigravity. End-to-end: 101.967 seconds, exit 0. Actual installed MCP admitted 7 KPs, searched and resolved the original source digest (0.157 / 0.533 / 0.036 seconds); ordinary read-only CLI returned four candidates. Both historical OmniGraph Rust consumer lockfiles resolved their public pinned dependencies. No production data or private gateway changed. Mac fresh install and OmniGraph runtime execution were not tested; this is public packaging acceptance on Linux, not full SDF certification.

### Post-promotion acceptance — ordinary public install and first real document (2026-12-03)

**PASS** on isolated Linux, using the ordinary public main installer rather than a candidate ref or release override. Exact selected source: [cd56da73869b53242475abf555eb3159b7916036](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/cd56da73869b53242475abf555eb3159b7916036). New HOME, no existing JITK database or private checkout, KEEP installation path (choice 1); the host already had Rust/Cargo and a public crate cache. Native compilation completed in 68 seconds, runtime 0.6.32 installed, 23 MCP tools reported, default domain created and selected, packaged skills installed, Codex and Antigravity registrations succeeded.

| Observed operation | Result |
|---|---|
| Default public installer, end to end | 102.238 s, exit 0 |
| Admit the actual [Release 1 document at the tested commit](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/cd56da73869b53242475abf555eb3159b7916036/knowledge-positions/RELEASE-1.md) | 183 KPs, 1.595 s |
| Ordinary read-only lexical lookup | 0.985 s |
| Resolve returned KP against original admitted bytes | 1.129 s; source and span SHA-256 verified |

Reproduction: follow the [first-document walkthrough](research/ladybug/RUNBOOK.md#first-local-document-no-ai-required) with the exact pinned document above in the fresh default domain's sources directory. Use the installed CLI's admin scan, then ordinary read-only search and resolve requests. Query: `eliminating the private checkout requirement`; lexical limit 10. The resolved passage describes the move of the universal extractor and native serialization code into the canonical public Rust sources. The original document Git blob is `b6f96daa7db87c1e3449797815bbe54ce6d12554`; SHA-256 is `ecf408f756b9427af011de66cb2b0174b53b5328d2079d824774138e60593b1f`. Returned test KP: `ukc:v1:9ec082fc742975961fc7b486097da48ff338be56e543e19180d081e14c209a64` (specific to the admitted source identity). The test checked both source and exact returned-span digests, not merely a search hit.

Lesson applied: candidate-level assurance does not replace the actual public default installation and first-use journey after promotion. The observed real-document read closes this Linux public packaging check. It is not a fresh macOS install, remote-client end-to-end test, throughput benchmark, or whole-SDF certification. No existing production data or private gateway was changed. No runtime or installation change follows from this test.

## Actual evidence and independent review

- 86 actual six-monkey calls, 172 checks, zero failures across 12 sessions and three owners; distinct native ordinary writes and independent source acquisition demonstrated, native bulk COPY conflicts constrained at the actual publication boundary.
- Seven independent installed Linux suites passed; subsequent five actual-engine stabilization suites and seven gateway unit cases passed. Receipt replay 0.009 s while another acquisition was held; native interrupted read released its permit, subsequent ingestion succeeded; terminal receipt write failure preserved the durable intent and source rather than replaying a mutation.
- Live authenticated native 0.6.32 and three named database inventory observed by an independent operations red team. No new live writes, synthetic source admission, data reset or gateway publication in this release review.
- Runtime red team: GO for named first useful release, no new runtime changes justified; identity, durable receipt/digest, transaction and error/reconciliation boundaries preserved. Operations red team: GO for named release, no silent default promotion; package version guidance and installation recovery corrected. See [ORT report](research/ladybug/ORT_REPORT.md), [MCP acceptance](research/ladybug/MCP-ACCEPTANCE.md) and [lessons](research/ladybug/LESSONS-LEARNED-AND-APPLIED.md).

### 0.6.33 scoped maintenance acceptance — 2026-12-06

The initial candidate `4c95e255` was rejected by independent review; it is historical defect evidence, not the release identity. The corrected exact tree passed three independent Chaos Monkey reviews and red-team review, including interrupted reference publication/reconciliation, unavailable dependent originals and encoded immutable commit selectors. The actual Proof grader returned three RED-to-GREEN claims. Actual Guardian initially checked zero candidate files with its original path selection; a temporary scoped selection exposed one pre-existing finding and no introduced findings. The existing KEEP installer was exercised on two populated disposable Linux databases with explicit refresh and repeat installation. No extra installer, schema, database or gateway change was required.

The operator subsequently reported completion of the ordinary Mac KEEP upgrade; native capability discovery returned 0.6.33, still pinned to SDF 1.6.1. This is installed-runtime identity confirmation, not full populated-domain integrity, full install-byte verification or whole-SDF certification. Existing unresolved audit limitations remain separate. No further installation is required for this scoped release.

## Known limitations / deliberately separate claims

The live full knowledge-domain health audit returned an invalid JSON response on polling. Ordinary read envelopes and native capabilities remained available. In a controlled 7,504-position stale-source audit, 795 KB of distinct findings produced 3.32 MB wire output. The duplication is demonstrated; the actual failure cause and global health are not established. Before altering response shape or timeout, correlate actual owner/gateway logs and resource measurements. Do not discard findings, mark stale evidence exact, or reset data. This remains an operational defect to investigate, not a reason to redo the architecture.

**Release 1 is a usable engineering distribution, not formal whole-SDF certification or full target acceptance.** The [implementation manifest](research/ladybug/implementation.json) retains its unverified/blocked entries (including UKC-15/17), and the SDF mandatory checklist stays mandatory. Full target install-byte, Mac/Cloudflare audit, and intended-client acceptance remain open. The operator explicitly approved default promotion; this does not claim full live health or simultaneous native COPY commits.

## 2026-12-14 — scoped maintenance acceptance on the owner Mac

Ordinary main installer revision [8077896](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/8077896d3fb0866bc5e193d2e711918c655be934), native runtime 0.6.34rc5, is observed installed successfully with existing Knowledge/Handar owners and registrations retained. Corrected dependency provisioning (Semble 0.9.0), bound-owner authority, installer selection and diagnostic errors. Local ranked retrieval: five exact excerpts, 246/251 sources searched, partial source_changed. Actual Handar-to-Knowledge route and subsequent ChatGPT source inventory verified 251 admitted sources with zero operation errors. No gateway version change or new service; full corpus, buffer exhaustion and Semble quality acceptance are not established. This dated maintenance observation does not replace the frozen Release 1 baseline or promote a new SDF version. See [operational evidence](research/ladybug/MCP-ACCEPTANCE.md#2026-12-14--actual-mac-pr-23-recovery-and-gateway-acceptance) and [applied lessons](research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#2026-12-14--pr-23-installation-recovery-exact-owner-exact-dependencies-actual-user-journey).

## Next

Feature engineering is settled at the Pareto milestone. Use JITK, pursue Mission UI, and address demonstrated serious defects through ordinary maintenance. Preserve original sources, canonical identities and evidence, actual native abilities, and portable architecture. Do not optimize solely because another native capability exists.
