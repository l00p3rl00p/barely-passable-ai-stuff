# Ladybug — lessons learned and applied

## Installation and operational readiness (0.6.3–0.6.9)

This records the installation continuation, not full SDF certification. Earlier conformance research remains historical evidence on the [Ladybug implementation branch](https://github.com/l00p3rl00p/barely-passable-ai-stuff/tree/ladybug-sdf-1.2.0-conformance/knowledge-positions/research/ladybug). The portable lessons and their immutable correction links are in [SDF implementation verification and lessons](../../SDF/IMPLEMENTATION-VERIFICATION-AND-LESSONS.md#cross-target-lesson-installing-knowledge-software-is-not-creating-or-maintaining-knowledge).

| Classification | Observed issue | Applied correction | Verification / remaining limit |
|---|---|---|---|
| IMPLEMENTATION | Claude registration failed after compilation of the adapter and successful Codex registration: missing commandOrUrl. Executable directory was not on PATH. | Corrected CLI argument order and used uv's shell setup. | Actual Claude CLI registration and repeated Zsh PATH setup executed on Linux; subsequent Mac output confirmed registrations. |
| IMPLEMENTATION | Default database and pre-existing knowledge database were not the same file. | Explicit database selection; separate CLI/MCP creation and registration; one runtime. | Three independent native MCP connections tested on Linux; reset isolation tested. No native cross-domain search. |
| IMPLEMENTATION | Connection names and file names diverged; repeated naming changes left old registrations. | Canonical jitk-<name>.lbdb and jitk-<name> registration. Prefix is not doubled. | Actual registration and case-preserving database creation tested. Legacy client registrations are not automatically deleted. |
| IMPLEMENTATION | Existing legacy and canonical database files caused installer selection to abort. | Prefer canonical file, leave legacy file untouched; legacy-only selected file can be renamed when closed. | Byte preservation and locked rename protection tested; both-file selection tested. The contents of the user's two files were not independently inspected. |
| NATIVE / IMPLEMENTATION | Native one-owner guard can block source inventory; installer masked a structured failure as unrelated ValueError. | Propagate native failure and actionable busy message; no inventory substitute or reset. | Reproduced actual locked and unlocked CLI responses; successful export after lock release. Exact cause of the reported Mac failure is not independently confirmed. |
| ENVIRONMENT | Developer-specific checkout location was assumed for the shared extractor. | Reuse installed extractor or explicitly provided verified shared checkout. | Mac previously compiled the adapter; clean Linux installer verified MCP but lacked the extractor. Full clean source-admission install remains unverified. |

The published 0.6.6 installer executed in a clean Linux environment with 19 local MCP tools and client registrations for Codex, Claude and Antigravity; Claude connected. Antigravity configuration was verified, not its interactive source-backed retrieval. Later naming and inventory corrections were tested on isolated Linux environments; their complete published Mac install/retrieval sequence remains unverified. No full conformance claim.

## Shared ownership and exact default identity (0.6.10–0.6.11)

- Native Ladybug permits one read-write database object or multiple read-only objects, not independent concurrent read-write owners. Its [concurrency documentation](https://docs.ladybugdb.com/concurrency/) recommends a single database-owning API service for multiple read-write clients. JITK retains the protective lock and reuses its existing authenticated HTTP MCP; shared stdio clients forward MCP messages instead of opening databases. Two independent installed clients, reconnect, native scope, rejected unauthorized requests and second-owner rejection passed on an isolated real database.
- A legacy default literal survived in database selection even though documentation and registrations said `jitk-knowledge`. 0.6.11 makes `jitk-knowledge.lbdb` the exact default and fails closed on a legacy-only canonical selection. The keep-mode installer retains its closed-file migration; explicit absolute bindings remain exact. The regression test covers fresh state, legacy-only state, migration, both-file state and name conflicts.
- These are implementation and connection-boundary corrections, not changes to the extractor, emitter, knowledge schema, KP writer or SDF. The user's Mac, private cloud tunnel and populated corpus must be verified separately.

**Keep the objective:** Sources and accepted discoveries are durable. Projections are disposable. Use the existing installer and native capabilities; do not turn an upgrade into a redesign or a database-preservation project.

Current operational instructions: [README](README.md), [runbook](RUNBOOK.md), [target skill](skills/jitk-ladybug/SKILL.md).
