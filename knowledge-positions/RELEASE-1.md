# JITK Release 1 — first usable engineering release

**2026-12-02 · Named Release 1 baseline.**

The mission is to give intelligence expansive, source-backed just-in-time knowledge: immediate, surrounding, generative, transferable and ephemeral knowledge that strengthens task-specific intuition. The human prompt supplies the initial direction. Retrieval, methods, relationships and algorithms can be combined to discover unexpected structure and enable principled exaptation; premature filtering can hide useful connections. The universal extraction/emission/deterministic-write/enrichment boundaries and native destination capabilities remain the architecture, not commitments to one database or one writer.

## Package

| Component | Release identity |
|---|---|
| Ladybug runtime and MCP | 0.6.32, exact tested runtime source [cdb9aca](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/cdb9aca0fa507ec0dd6cbb43123df70febce1195); the Release 1 named ref adds documentation and corrects evidence pointers only |
| Native dependencies | Ladybug 0.23.1, Arrow 26.0.1, Python 3.12; exact pinned native extractor/PDFium and dependency declarations in the existing installation path |
| Q JITK gateway | 0.6.17, hosted source revision `ac3d7fad96b8f8144572a7eb9bd13a12b027e63b`; archived in the operator-owned private scratchpad; original hosted gateway remains the deployment authority |
| Skills | [Generic JITK](skills/jitk/SKILL.md) and [native Ladybug](research/ladybug/skills/jitk-ladybug/SKILL.md) shipped with the existing installer; gateway MCP descriptions preserve expansive use and combinations |
| SDF | Implementation explicitly pins SDF 1.6.1 at `130d03f67ddc59285b6e9f19b17d13367ba60c3b` / UKC/1. The independently evolving main SDF 1.7.0 is not silently substituted for that tested pin. |

Release selection: `refs/heads/release-1` (frozen named source ref; the actual resolved Git commit identifies the exact package, no installer hard-coded commit added). The package retains the same entry point, same native dependencies, same source/evidence and transaction semantics, no extra database or service, and no new parser or gateway deployment. It does not include personal knowledge, credentials or provider configuration.

## Install only if needed

Current 0.6.32 users do not need to install anything. New/reinstallation uses the same installation entry point:

```bash
JITK_DATABASE_ACTION=keep JITK_RELEASE_REF=refs/heads/release-1 \
  bash <(curl -fsSL https://raw.githubusercontent.com/l00p3rl00p/barely-passable-ai-stuff/main/knowledge-positions/research/ladybug/install.sh)
````

KEEP preserves existing selected databases and authorization configuration. The installer prints the actual commit and validates the installed version, and can optionally verify an independently supplied expected revision. Do not run the bare main default to downgrade 0.6.32 (main still selects 0.6.30). For an interruption after stopping owners, repeat this same KEEP installation, check per-owner service status and inspect logs if needed; never reset to fix an installation failure. See [Ladybug runbook](research/ladybug/RUNBOOK.md#release-1--ordinary-installation-and-recovery).

## Actual evidence and independent review

- 86 actual six-monkey calls, 172 checks, zero failures across 12 sessions and three owners; distinct native ordinary writes and independent source acquisition demonstrated, native bulk COPY conflicts constrained at the actual publication boundary.
- Seven independent installed Linux suites passed; subsequent five actual-engine stabilization suites and seven gateway unit cases passed. Receipt replay 0.009 s while another acquisition was held; native interrupted read released its permit, subsequent ingestion succeeded; terminal receipt write failure preserved the durable intent and source rather than replaying a mutation.
- Live authenticated native 0.6.32 and three named database inventory observed by an independent operations red team. No new live writes, synthetic source admission, data reset or gateway publication in this release review.
- Runtime red team: GO for named first useful release, no new runtime changes justified; identity, durable receipt/digest, transaction and error/reconciliation boundaries preserved. Operations red team: GO for named release, no silent default promotion; package version guidance and installation recovery corrected. See [ORT report](research/ladybug/ORT_REPORT.md), [MCP acceptance](research/ladybug/MCP-ACCEPTANCE.md) and [lessons](research/ladybug/LESSONS-LEARNED-AND-APPLIED.md).

## Known limitations / deliberately separate claims

The live full knowledge-domain health audit returned an invalid JSON response on polling. Ordinary read envelopes and native capabilities remained available. In a controlled 7,504-position stale-source audit, 795 KB of distinct findings produced 3.32 MB wire output. The duplication is demonstrated; the actual failure cause and global health are not established. Before altering response shape or timeout, correlate actual owner/gateway logs and resource measurements. Do not discard findings, mark stale evidence exact, or reset data. This remains an operational defect to investigate, not a reason to redo the architecture.

**Release 1 is a named usable engineering distribution, not formal whole-SDF certification or final automatic-default acceptance.** The [implementation manifest](research/ladybug/implementation.json) retains its unverified/blocked entries (including UKC-15/17), and the SDF mandatory checklist stays mandatory. Full target install-byte, Mac/Cloudflare audit, and intended-client acceptance remain open. No claim of full live health, simultaneous native COPY commits, or default main promotion follows.

## Next

Feature engineering is settled at the Pareto milestone. Use JITK, pursue Mission UI, and address demonstrated serious defects through ordinary maintenance. Preserve original sources, canonical identities and evidence, actual native abilities, and portable architecture. Do not optimize solely because another native capability exists.
