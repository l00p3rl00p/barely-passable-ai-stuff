# Opus handoff — resumable native Ladybug database rebuild

**Base:** main `d3c74d4da5acab1c2b96d2479c11e47622224c23`, installed 0.6.34rc3. Proposed 0.6.34rc4. Work in this PR/branch; do not deploy or operate the live Mac.

## Problem and observed evidence (2026-12-07)

- Knowledge had 191 registered reference-only original locators: 189 admitted, two pending. Both Knowledge and Handar services reported ready.
- The rc3 physical refresh failed all-or-nothing on two original-access errors: `remote/4739a20ec5d93b4eaa9e044f1699d03121513f90507f72f4c708b144b6fdb261/lessons-learned-connect-a-to-b.md` and `remote/b39d12db3e30db11209032ccdb7f6c0a42f356c3e3c80b0334bfae77cf70a9e9/deterministic-session-recording.md`. These were previously admitted sources, not the original two pending. Exact originals were available through GitHub connector, but that does not establish Mac owner access.
- User explicitly discarded the derived database, interrupted re-admission after 63 printed successes; the native inventory showed 64 admitted. MCP subsequently admitted 11 more (10-source call took 116 seconds): **75/191 admitted, 116 not yet registered at last observed readout**. Later live state is unverified. Manual repetition was needed because rc3 had no durable native rebuild authorization/schedule. Reusing the old manifest for another physical reset correctly refused the changed inventory.
- Both owner audits previously reported `native_buffer_pool_exhausted`; this is separate and not proof that either database is corrupt. No new live scans, resets or installs performed for this patch.

## Architecture and fix

Originals remain authoritative; derived KPs are disposable. Capture exact source references and rebuild from those originals, not exported content, old KPs or backup databases. A physical refresh must commit every source registration and scoped admin rebuild intent into the fresh native database before publication. Use the existing MCP-owner maintenance loop, one source per step, with native receipt-derived progress and per-source retry backoff. A dead/restarted client or owner must not lose the plan or redo completed work. An inaccessible source remains registered/pending and does not prevent unrelated sources from being processed.

Patch implements this in `source_inventory.py`, `rebuild_recovery.py`, `jitk_ladybug.py`, `mcp_seam.py`, `workspace.py`, `deterministic_enrichment.py` and `entrypoint.py`. Existing native owner reads the authorized scope; normal consumer permissions are unchanged. No new process, provider, content copy or second knowledge store. Explicit deletion cancels pending authority. Ordinary repeated refresh resumes a pending plan instead of erasing progress. Status summary and native source listing expose the pending state.

## Review and acceptance

Review the PR for native identity/ownership, transaction and source receipt boundaries, crash between admission and progress update, resource bounds/fairness, source identity, explicit deletion, and credentials scoped to the selected owner. Check install upgrade packaging and direct command lifecycle; do not create a separate installer. If you cannot run the actual adapter or Mac, fix/review blind, report that honestly, and commit suggestions/tests on this PR branch (or a PR targeting this branch). Do not merge or deploy on assumption.

Tests run locally against actual Ladybug 0.23.1 disposable databases, no mock receipts:
- `python tests/test_rebuild_recovery.py`: passed native registration, reopen, repeated refresh, failure isolation/backoff, permission, reset, actual hosted owner auto-resume. Optional positive real-extractor test skipped here: native adapter unavailable.
- `python tests/test_lifecycle_chaos.py`: all 17 passed, including physical refresh and owner/file locking.
- `python tests/test_workspace.py`, `python tests/test_mcp_personas.py`, `python tests/test_operational_inventory.py`: passed.

Before release, run the optional positive test with `JITK_LADYBUG_EXTRACTOR` pointing to the actual built adapter; test real remote reference-only intake/access including initial failure, restart, subsequent success, and unchanged preceding receipts. Verify fresh physical database starts with all registered sources, owner resumes without a client scan, repeated refresh does not reset progress, and status distinguishes service readiness from corpus completeness. Check actual Mac selected-owner start/stop and verify Handar is unchanged. No fabricated fixtures standing in for real provider access.

## Operator recovery (after reviewed upgrade only)

Do not wipe the live partial Knowledge database again. Use the user-approved local owner operation to recover the full source registration list without discarding the sources already admitted:

```bash
JITK_DB=jitk-knowledge jitk-ladybug rebuild-database --confirm --resume-inventory "$HOME/jitk/jit-ladybug/databases/jitk-knowledge/backups/jitk-knowledge-sources-20261207T204815959996Z.bak"
```

Validate the actual inventory and current native source bindings first. The command refuses mismatched database/root/authority/registered identities, persists only source references and intent, restarts the selected owner; the owner performs intake. Inspect `list_sources_ladybug` and `status_ladybug` summary `deterministic_enrichment.source_rebuild`. Acceptance is 191 registered references, all available originals admitted, explicitly reported blocked originals (if any), and exact evidence retrieval for “How can I install Mission UI Agent?” when its originals are available. No invented answer or fallback evidence.

Future ordinary rebuild (not for the current partial recovery): `JITK_DB=jitk-knowledge jitk-ladybug rebuild-database --confirm`.

**Out of scope:** PR #14 search/ranking/routing improvements and semantic path-word crowding; audit buffer-pool exhaustion; changing provider credentials; Agent Gateway; reinstallation or other databases. No redesign of the knowledge model.

## Status at 0.6.34rc4 (2026-12-08)

Reviewed and merged into the consolidated rc4 release. The positive real-extractor test passed with the adapter built from this release. Real remote reference-only recovery on the operator's machine was **not** run. The "Operator recovery" counts above describe 2026-12-07; check the live inventory before using that command.
