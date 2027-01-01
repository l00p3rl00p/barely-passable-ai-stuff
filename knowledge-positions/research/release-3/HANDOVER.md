# JITK Release 3: handover

> **Authority consolidation — 2026-12-30:** Preserve this entire handover as session evidence, including older instructions and measured results. Active requirements are under the [SDF](../../SDF/README.md), outstanding work under the [Roadmap](../../ROADMAP.md), and operational/build/install/verification procedures under the [Runbook](../../RUNBOOK.md). The Roadmap incorporates the detailed review and defect register by reference; this handover is not another active work queue. The text below is unchanged.

> **Latest checkpoint — 2027-01-01:** [Lifecycle red team: PARTIAL / HOLD](#2027-01-01--rc3-lifecycle-orientation-challenged-against-sdf). Read this before interpreting earlier status statements.


Written 2026-12-29, 07:05 UTC, by the coordinator, so anyone can continue without asking.
Add newer entries at the top of "Log"; leave older ones.

**Outcome wanted:** JITK reads and writes through each storage's own MCP, separate from the code,
with the least custom code, shown working on Ladybug and OmniGraph with live searches on the Mac.

**State: PARTIAL** (updated 2026-12-29, about 11:20 UTC). Writing, reading back, vectors and searches work on the
Mac on throwaway stores. The newest entry in "Log" replaces older statements in the sections below.

## SESSION CLOSEOUT — 2026-12-30 — consolidation complete; RC3 active

**Start here.** [PR 30](https://github.com/l00p3rl00p/barely-passable-ai-stuff/pull/30) is CLOSED (superseded, not merged to main). The published consolidation [55742b6](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/55742b66b8e1b0661314c1b51fbff0e6011faa29) has both parent histories and exact verified tree `561e8274ffc0dadb7251301808e3c5fc9300cf40`. PR 30 and `release-3-any-storage` pointed at this same revision at closeout. The receiving branch is the **only intended active JITK development branch**. Do not resume development on the archived PR branch; do not merge to main, tag or install RC3 as a release on this evidence. Other historical branch refs were not retired or re-reconciled in this session.

**Branch administration:** [Main closeout register and reports](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/eacb5a2fdf75e2a68556b1bf12862c64b0932afa/knowledge-positions/BRANCH-CLOSEOUT.md) records the 35 archived/completed/contained refs and their exact archival tag targets; mark them excluded from ordinary desktop sync and eligible for retirement only after RC3 release. Local tags were created, remote tag creation is pending authorized Git write access, and desktop exclusion was not applied. No branch deletions; 16 unresolved refs and PR cleanup remain in a separate pass. Do not reopen the 27 previously reconciled branch reviews.

**Outcome and disposition:** RC2.1 changes, experiments, decisions and measured baselines were reconciled against RC3's architecture rather than restored by file parity. RC3 owns all transferred capabilities, good or bad, including their known defects. Preserve functioning behavior and prevent regressions; retire obsolete mechanisms only with justified disposition. Separate an innovation from a defect fix: only direct closure with actual conformance counts. All 12 Section E gates remain OPEN; RC3 release remains HOLD. Locked Clippy and test-target compilation succeeded; executable tests, provider-specific live Wire, comparative retrieval and release/install acceptance were not performed.

**Resume necessary RC3 work, not another reconciliation:**
1. Read [Section E and owner dispositions](REVIEW-2026-12-29.md#owner-dispositions-and-prioritization--2026-12-30), [Technical Debt](../../TECHNICAL-DEBT.md#rc3-consolidation-closeout--2026-12-30), and the [retrieval incident](RETRIEVAL-INCIDENT-2026-12-30.md). Apply the existing SDF and [lessons](../../SDF/IMPLEMENTATION-VERIFICATION-AND-LESSONS.md#lesson--consolidation-is-ownership-not-certification-2026-12-30).
2. Integrate the three independent hybrid compositions at the current Capture/native-provider boundary. `hybrid_3` is wired in source but still needs internal native bindings; options 1/2 remain scratch, not executable presets. Use actual native algorithms/libraries; do not call a prior release, invent aliases or algorithms, guess the two original compositions, or pick a winner/default before actual comparative tests. Preserve native continuation and distinct knowledge/provenance. Report gaps rather than claiming availability.
3. Focus on material functional failures and the established defect list. When authorized to investigate the retrieval incident, distinguish the interrupted Ladybug call, empty JITK OmniGraph project inventory, native OmniGraph zero-row search and agent failure to open the found files. Do not assume a common root cause or current RC3 regression; the installed JITK versions are not checked. Owner deferred OmniGraph diagnosis and the 64 KiB Writer budget investigation, not the need to resolve them.
4. Reuse established logging/tracing libraries and existing controls; operational diagnostics stay separate from returned knowledge, raw payload observation is legitimate when explicitly tracing. Retain temporal/operational Trace/Core knowledge. Do not start a context-size optimization exercise or discard legitimate evidence.
5. Retest applicable behavior using actual intended native stores and source-backed questions; separate compile/installation/infrastructure time from operation time. Use the definition in [Token-nomics chapter](../../SDF/TOKEN-NOMICS-OF-AGENTIC-ORCHESTRATION.md#the-jitk-critical-path) to shape necessary work. No new questions for consolidation; ask the owner before unresolved architectural choices that could cause regression.

The historical checkpoints below are preserved as evidence, not the current status. Use this closeout and the current defect register if wording or sequencing conflicts.

## Mandatory stop gate — 2026-12-30

Before continuing RC3 development, complete the [RC2.1 → RC3 defect reconciliation, Section E](REVIEW-2026-12-29.md#e-rc21--rc3-defect-reconciliation--mandatory-stop-gate-owner-direction-2026-12-30). This supersedes older next-step ordering where it conflicts. Reuse working library calls, implementations and tests when they satisfy the RC3 architecture; transfer evidence and decisions even where the old implementation was retired. Keep all three intended hybrid compositions selectable for later comparative testing. Do not restore obsolete runtime machinery, write custom retrieval algorithms or claim closure without actual conformance evidence.

## RC2.1 merge execution checkpoint — 2026-12-30

The controlled source merge is recorded in [Section E, execution checkpoint](REVIEW-2026-12-29.md#rc21--rc3-execution-checkpoint--2026-12-30). It transfers applicable RC2.1 code and evidence without restoring retired architecture. The third selectable hybrid is `hybrid_rc21` in Capture Read; native provider-specific calls and comparison are still outstanding. All twelve mandatory gates remain open. Do not treat the source merge as a build or release.

## Five-team review of the RC2.1 merge — 2026-12-30

**REJECTED / HOLD.** See the [release-team matrix, corrections and owner questions](REVIEW-2026-12-29.md#five-team-release-review--2026-12-30-merge-checkpoint-not-rc3-acceptance). The third option has a source-level inbound MCP seam, not a verified configured hybrid. Complete the owner decisions on native recipes, source-level lexical, and operational logging/error presentation before continuing those implementation changes. Do not advance RC3 release gates on the strength of a local merge or source-only fixes.

## Owner dispositions — 2026-12-30

See [owner dispositions and prioritization](REVIEW-2026-12-29.md#owner-dispositions-and-prioritization--2026-12-30). Every integrated item belongs to RC3, good or bad, with its defects and limitations; preserve established behavior and evidence, do not introduce deliberate or inadvertent regressions, and record any explicitly approved supersession. The hybrid options are just one application; active third option is now `hybrid_3`, with no legacy release reference. The two earlier scratch options and complete internal native bindings remain to be integrated. Preserve the existing trace libraries and explicit diagnostic observation; separate operational diagnostics from returned knowledge. Register the 64 KiB write budget for later investigation without changing it. Record the reported “Economics of Action” and “Just-in-Time Execution” lookup failures as future retrieval acceptance cases; defer the OmniGraph diagnosis as directed. The [owner-supplied Claude incident report](REVIEW-2026-12-29.md#retrieval-incident-evidence--owner-supplied-claude-report-2026-12-30) separates the interrupted Ladybug call, zero-row OmniGraph search and agent failure to open discovered source files. Continue the integration; all E gates remain open.

## Owner-directed Write cleanup (2026-12-29)

- Owner directed deletion of the unused legacy reader and direct ADBC implementations from the shared Write crate. Both features and their dependencies are removed, not disabled. The RC2-based experiment workflow using the reader is retired; the historical experiment can be recovered from RC2. The active MCP Write and emitted-record construction remain.

- One shared Write implementation in `languages/rust/knowledge-writer/mcp.rs`; no writer crate in a storage research directory.
- Delete the two former storage-specific writer directories; RC2 remains the recoverable baseline.
- Remove source-location delegation and the count-based post-write verification. No fallback to the RC2 scanner.
- Ladybug's Write configuration is unfinished; do not invent a separate Write implementation.
- Owner approved retiring the legacy `jitk-ladybug` Rust executable in RC3. Its source, build, package and installer targets are removed; RC2 and historical evidence remain intact.
- Owner named the shared orchestrator **JITK Capture**: `jitk-capture`, `languages/rust/capture/`, `capture.env`. See the [SDF naming decision](../../SDF/README.md#jitk-capture--architectural-naming-decision-2026-12-29). The shared Read command remains available under the renamed executable. This is a paused source cleanup, not a release or runtime acceptance claim.

## STOPPED on the owner's word, 2026-12-29, 14:25 UTC: read this first

**Review for the owner, with all decisions and the proposed Release 3 checklist:** [REVIEW-2026-12-29.md](REVIEW-2026-12-29.md).
**All workers have stopped** (their reports are in). Library search result, unfinished: [TOUCH-1-WRITER.md](TOUCH-1-WRITER.md).

Outcome wanted, unchanged: JITK reads and writes through each storage's own MCP, separated from the code, with the
least custom code, shown by running the wire on Ladybug and OmniGraph with live searches on the Mac.

| Piece | State | Where |
|---|---|---|
| Ladybug MCP in Rust | DONE, checked on this Mac (15 of 15) and in CI. Not installed | `languages/rust/ladybug-mcp`, 1a34f6cc |
| One emit, same KPs and vectors in both stores | Shown on throwaway stores with the old Ladybug writer | log below |
| Rule: separation of work | In the SDF | `SDF/README.md`, "Separation of work"; ee7c88b0 |
| General Touch 1 (agent:r3-touch1) | HALF DONE, never run. The program does not compile yet: `universal-extractor/src/main.rs:68` on the paused historical WIP branch (port to `capture` when resumed), fix in `TOUCH-1.md`. Rule and version decide, not the touch number | `wip-r3-touch1`, `TOUCH-1.md`, board `cmt-r3-touch1-*` |
| Library to reach many databases (agent:r3-writerlib) | Stopped early; see how far it got | `TOUCH-1-WRITER.md` if present, `cmt-r3-writerlib-01` |
| Ladybug by settings (agent:r3-lbstore) | HALF DONE, just begun. JITK cannot write to Ladybug by settings yet | `wip-r3-lbstore`, `cmt-r3-lbstore-*` |
| OmniGraph companion MCP for upkeep | NOT STARTED | goes in `research/omnigraph/` |
| Older live rows (96,515) | UNCHANGED. No live row was written by Touch 1 | groups `repo:quatrus`, `export:jitk-omnigraph-source` |
| Acceptance on the Mac | NOT STARTED | conformance, run the wire, Guardian; not by the builder |

Next, in this order:

1. Read the last board comments of the three workers (issue `iss-r3-06-one-writer`) and the three `wip-` branches.
2. Finish the general Touch 1: records in, changes out, no product named. Show it on the 3,052 real records.
   Run the SDF's check: search the shared code for product names, drivers and product statements.
3. Settle how changes reach a store, from the library finding. It is a new dependency, so the owner decides.
   Only then the store settings for Touch 1.
4. Finish Ladybug as a storage-list entry: schema form first, then each statement by itself, then the real writer.
   Watch `truncated`: the writer's `rows()` does not look at it, so a cut answer would lose data silently.
5. OmniGraph companion MCP. First find out which upkeep the running server accepts; `optimize` does by its `--help`.
   `cleanup` deletes old versions for good: ask the owner each time.
6. Live fill on branch `r3-touch1` of graph `knowledge`: blanks counted before and after, no KP lost, then merge.
   Links point at the whole-source KP, which Touch 1 adds where it is missing (`cmt-r3-rescan-10`).
   45 `quatrus` sources (29 changed, 16 absent) cannot be fixed by Touch 1; they need the parity step.
7. Acceptance on the Mac. The installer has not been shown on a Mac either.

Rules the owner gave today, on top of those further down:

- The coordinator orchestrates only; workers do the work. At most 3 Sonnet workers.
- General first, then specific. No Touch 1, 2 or maintenance per product.
- A touched row is not automatically done: compare the value and the rule version. Nothing changed means no write.
- One fixed test store per backend, reused: Ladybug in `~/.local/share/jitk/test-stores/`; OmniGraph the
  `r3scratch` domain on branch `r3-test`, never merged. Build no new ones.
- OmniGraph refuses schema changes while branches are open: `kp-working`, `r3-rescan`, and `r3-test` or `r3-touch1`
  if they were made. Agents cannot delete branches.

## Start here

1. OmniGraph, graph `dev`, branch `main`: epic `epic-r3-any-storage`, tasks `iss-r3-01` to `iss-r3-11`.
   The board is newer than this file. The rules are in comments `cmt-r3-outcome-02` (the owner's words)
   and `cmt-r3-path-04` (order of work). Earlier background: issue `iss-handover-2026-12-29`.
2. Git, branch `release-3-any-storage`. Unfinished work: branches `wip-r3-ci`, `wip-r3-mvp`,
   `wip-r3-methods`. The workers were asked at 07:03 UTC to push there after every step;
   a branch that is missing means nothing was pushed to it yet.
3. Take the first open item in "Next".

## Done, and how it was checked

| What | Evidence |
|---|---|
| Agents may merge into OmniGraph `knowledge` main | Applied live; plan showed 1 change; `access` confirms it. Agents still cannot write to or delete from main directly |
| Vector setting named in `bundle.env` (93504a34) | CI run 52468084110: proof 11 passes and reads the vector back. Not shown on the Mac |
| Write and read back on the Mac, commit 0b30167c | Throwaway databases: Ladybug 236 KPs, 215 vectors, 234 edges; OmniGraph 236 KPs, 16 vectors. Original bytes came back |
| Linux CI jobs, separate and cached | `proofs` and `ladybug-mcp` pass in run 52468626300. The `tests` job fails; see below |
| `ladybug-mcp` branch | Its folder equals Release 3; nothing to merge |

## Not done, or not shown

- **Word search and vector index in Ladybug on the Mac.** The extensions could not load. Fix 1ec4e334
  exports the engine's symbols; the Mac job of run 52468626300 tests it (still running at 07:03 UTC).
  Plain cosine, literal word match and graph queries already work without them.
- **`status` with an operation id.** Restored in 3cb8064b; run 52468702678 was queued, so not shown yet.
- **Other failing server tests**, sorted in `iss-r3-04`: links (2) and findings-follow-a-changed-block are
  real faults of the old writer and belong to `iss-r3-06`; refusals has an old fixture; the
  spec_revision pin is out of date and was deliberately left alone.
- **`jitk-ladybug` itself:** 10 of its 39 tools, search among them, answer "not yet implemented", because
  the custom retrieval was deleted. Searches go through the storage's own MCP.
- **Links between documents:** `scan` and `rescan` record none; only `reset_knowledge` does.
- **A question as text to a vector:** the encoder exists in the extractor but no tool offers it.
  Start from a stored vector meanwhile.
- **The live `knowledge` graph** cannot take a Release 3 write: its schema lacks 4 properties.
  `kp-working` has 82,534 items and no vectors, and is not merged.

## Next: only what the outcome needs (2026-12-29, 13:40 UTC)

The owner asked whether all remaining work is necessary, by the economics of work (`research/paper-3.md`, 6.3:
necessity before optimization, reuse, native capability). This list replaces the older one under it.

1. **Ladybug MCP** in Rust: DONE, commit 1a34f6cc. See the log.
2. **Ladybug as a storage-list entry** (agent:r3-lbstore, running, `wip-r3-lbstore`), so one writer serves both stores and the old Ladybug writer goes. The
   Ladybug form of the same schema is part of that entry (`research/ladybug/schema.cypher` has the main tables).
3. **Touch 1** (agent:r3-touch1): fill the blanks, vectors and search terms, in the older live groups, in place.
   Corrected by the owner at 14:02 UTC; see "Older rows" below. Other maintenance is by settings.
4. **OmniGraph companion MCP** (agent:r3-ogmcp, starts when one of the three worker places is free): only the
   upkeep that OmniGraph's own MCP lacks. No JITK in it. Cleanup is destructive and needs a yes each time.
5. **Acceptance on the Mac**, by someone other than the builder: relevant conformance, run the wire, Guardian.

| Taken off the list | Why it is not needed |
|---|---|
| Rescan of the two older live groups (96,515 rows) | Touch 1 fills their blanks and keeps their ids; a rescan also triggers maintenance. Re-ingest only if Touch 1 does not fix it |
| Fixing the old Ladybug writer (4 of the 5 failing tests, 32 sections without words) | Item 2 removes that writer |
| A separate universal schema task (`iss-r3-07`) | It is the same schema written in the store's language: part of item 2 |
| More resonance work | Optional in the SDF, and an empty learned-use state is valid. What a store cannot do is reported as unavailable |
| Vectors for tables, lists and quotes without words; the 25 missing originals | Not shown to block a search. Not Release 3 |
| Chasing GitHub for a Mac machine | The Mac programs from 83d696ce already ran here. The installer check comes with the next Mac build |

## Maintenance: what we supply, what the store does

From `core/lifecycle.md` (Native maintenance; Source change detection; Source lifecycle) and
`contracts/mcp-operations.md`. Test for any item: could a new store have it without a change to our code?

| Question | Answered by | How |
|---|---|---|
| Which version is current? | We supply it | The writer marks it at admission; superseded rows leave normal search at once. Exists: `settle` in the storage list |
| Retire a source or KP that is gone | We decide, the store does it | Exists: `retire` in the storage list. A missing file is "unknown", never proof of removal |
| Keep accepted discoveries | We supply it | Kept outside anything rebuilt; rebound only where the evidence still matches |
| Is a vector out of date? | We supply the values | A refresh is upkeep, not a touch, so enriched rows may have it. The writer refuses that today; Touch 1 is being written to do it |
| Rebuild or repair? | The SDF: rebuild | The projection is disposable; whole-source rescan is the default, over fine-grained repair |
| Shrink, compact, index, checkpoint, integrity | The store | Its own operations, started by its own schedule. Never rebuilt in our code. JITK does not wait for it |
| When does it run? | The store's own trigger first | Otherwise a cadence agreed with the owner, on the existing scheduler |
| May it apply changes? | The owner | Checking is always read-only; applying needs authorization |

This table is a start, not the whole of maintenance. Owner, 14:03 UTC: "Regular maintenance is extensive."
The full list of duties is to be taken from the SDF, line by line, before any maintenance is built.

Per store, only settings: the statement for each row above that the store can run through its MCP.

- **Ladybug:** through `maintain` of its MCP, once built.
- **OmniGraph 0.18.1:** its MCP has no upkeep tool. `optimize`, `index` and `cleanup` are operator commands, run
  directly on the store with the server stopped (official skill). So JITK reports them as not available there.
  **Decided by the owner, 14:22 UTC:** we make a companion MCP for the missing pieces, in `research/omnigraph/`,
  installed separately, so an OmniGraph update breaks nothing on our side. The rule is in `SDF/README.md`,
  "Separation of work". CORRECTION: "server stopped" is not true for all of them. The installed 0.18.1 command
  `optimize` also takes server targets (its `--help`, not yet run). Which others do is the first thing to find out.

**Touch 1 is defined by the SDF, not by the blanks we noticed** (owner, 14:03 UTC: "Touch 1 is extensive").
The first brief to `agent:r3-touch1` covered only terms and vectors; that was too narrow. It was told to first list
every Touch 1 duty in the SDF, with who does it (the store, the emit, existing code, or missing), in
`TOUCH-1.md` in this folder, then build only what is missing. No live row is written before that list exists.

**Older rows: Touch 1 first, then parity** (owner, 14:02 UTC; now in `core/lifecycle.md`, Native maintenance).
The SDF assumes the right things were done. If they were not, the store is brought up to parity.

1. Run Touch 1 on the two older groups to fill their blanks. No rescan.
2. If that does not fix it: re-reference, re-ingest, or drop and rebuild the domain, whichever costs least.

CORRECTION: the coordinator wrote here that these rows have no recorded words. That was wrong. Their `terms`
(the word index) and vector are blank, but the rows looked at hold their text (`values_json`, `native_json`),
and 96,169 of the 96,237 enriched ones have an exact start and end in the original. That is what Touch 1 needs.
Every current row is at touch 0 or 1, so no intelligence discovery is at stake.

## Next, older list (replaced by the one above)

1. `iss-r3-10-mvp`: each method by itself on both storages: word, graph (one that fits and 3 others),
   vector, structure. Questions and expected KPs: `cmt-r3-10-02`, `-03`. Mostly KPs with the expected one
   in the first five means done, go on. Otherwise requery once, note it, go on.
2. `iss-r3-08-retrieval`: the two combinatrixes, as an order of the calls that worked. Search: vectors,
   then the others in parallel, then word search last. Resonance: in parallel. Duplicate KPs become one.
3. `iss-r3-06-one-writer`: continue branch `vectors-steps` at 73522408; first the 3 `values_json`
   differences. Leave out its `ci-tmp`, `wire.yml` and workflow deletions when landing.
4. `iss-r3-07-universal-schema`, then `iss-r3-09-acceptance` on the Mac: the relevant conformance items,
   run the wire and Guardian, by someone other than the builder, showing what was checked.

## Rules that are easy to miss

- Before fixing: is it a setting, and does RC2 (the installed `jitk-knowledge` MCP) already do it?
  New code needs the owner's yes, asked with a one-line reason.
- Workers message each other directly; nobody waits for a coordinator.
- Leave alone: RC2, its database, and the checkout with someone else's uncommitted work.
  Do not install Release 3 on the Mac, and do not compile there; CI builds.
- Avoid ranked search on RC2: it takes about 2 minutes and holds a lock.
- No tokens in Git or on the board. No pull requests.
- A touched row is not done (owner, 2026-12-29). Touch 1 asks of each duty: is the value there, and did the
  current rule and version write it? Blank, old rule or no recorded rule: compute again. Replace only values
  Touch 1 itself derives; a run that would change nothing writes nothing; a row at touch 1 stays at 1.
- Tests reuse one fixed store; build no new stores or servers, and delete none of the old ones. OmniGraph:
  the `r3scratch` domain, on the one branch `r3-test` of graph `knowledge`, never merged into main. Ladybug:
  the one database in `~/.local/share/jitk/test-stores/`.

## Waiting for the owner (none of it stops the work above)

- (Answered: the live schema upgrade was approved and is done.)
- Does "dirty" KPs mean everything the custom Rust code wrote?
- May `~/.lbdb/extension/0.24.0` be deleted? A worker created it by mistake.

## Live OmniGraph settings

`live-omnigraph-config/` is the source of what runs now, rebuilt from the deployed files, with the merge
rule. Apply from here, always `cluster plan` first. Do not apply from `~/.omnigraph/cluster`: its schema
is old. `research/omnigraph/graph.policy.yaml` is a different policy from the live one. The API key in
`cluster.yaml` is a variable name, not a value.

## Log

### 2027-01-01 — RC3 lifecycle orientation challenged against SDF

**Status: PARTIAL / HOLD.** Independent source-backed challenge of the status assessment, not a fresh runtime test or full release certification. Exact candidate [`fa7684bb`](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/fa7684bbfc3a268e4ab043b562ba8822e4ad9310); installed runtime observed through Q was RC2.1. Preserve existing installation and databases. The owner wants an installable RC3 Write/Read candidate and will provide the next method; do not start a rewrite or additional implementation before that direction. The [current technical-debt checkpoint](../../TECHNICAL-DEBT.md#rc3-lifecycle-red-team--2027-01-01) records the specific source findings against the existing Section E gates.

**What actually works:** [CI run 52921635967](https://github.com/l00p3rl00p/barely-passable-ai-stuff/actions/runs/52921635967) at `5a2ef611` passed and produced artifact `jitk-capture-macos-arm64` (ID 18312545481). [Latest run 53024824204](https://github.com/l00p3rl00p/barely-passable-ai-stuff/actions/runs/53024824204) at the candidate passed the Linux tests (15 total) and real native MCP wire; Mac build job was cancelled, not a demonstrated compile failure. Only workflow configuration changed between those revisions. Reuse the already-built artifact for authorized isolated investigation rather than rebuild unchanged code; not installation acceptance. One local plain-text fixture: 3 unique KPs, 2 vectors, original text, lexical lookup, native output and identical repeat; 6.412 s total wire, 3.373 s Capture, 0.760 s unchanged repeat, individual reads 18–21 ms. Not representative corpus performance or full KP fidelity. [Wire source](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/fa7684bbfc3a268e4ab043b562ba8822e4ad9310/knowledge-positions/languages/rust/capture/tests/wire.py).

| Lifecycle | Evidence-based status |
|---|---|
| Access / Parse | PARTIAL — one local plain-text path proven; broader authorized sources, collection acquisition and parser fidelity unverified. |
| Emit / Write (Touch 0) | NONCONFORMING — duplicate persistence/full native output instead of approved field selection; reference/ingestion distinction and full KP fidelity not established. Shipped embedding path can block admission. |
| Read | Native transport and named native retrieval demonstrated; graph, vector fidelity/retrieval, resonance, canonical evidence resolution and three complete hybrid presets unverified. No question-only retrieval required for the owner-defined initial connectivity MVP. |
| Touch 1 | Shared deterministic enrichment not verified. |
| Touch 2/3 | One opportunistic intelligence enrichment phase; planned, never quotas or admission prerequisites. |
| KP data maintenance | Shared lifecycle currency, integrity, rules and reconstruction unverified; maintenance does not consume a touch. |
| Native database maintenance | Separate storage-owned upkeep; existing native maintain tool available on one storage; companion MCP for four missing commands configured via CallPact/Agent Gateway remains unverified. Do not implement upkeep in JITK. |
| Installation | Capture archive exists; separate native MCP, schema/configuration and actual install/update/rollback acceptance remain unverified. No RC3 release or live installation claim. |

Do not equate a working transport with SDF-conformant KPs. The updated assessment recommends prioritizing clean faithful Touch 0, usable native Read, and the actual installation path; retain all open defects and existing release gates. This is not an owner-approved change in roadmap or sequencing. Keep the SDF and protected papers intact. The independent review was static, not a full knowledge-backed call-chain/ORT: the exact candidate was absent from the engineering knowledge inventory, and no new runtime tests were executed.

- 2026-12-29, 14:20 UTC: LADYBUG MCP DONE. `languages/rust/ladybug-mcp` 0.2, commit 1a34f6cc: tools `read`, `write`,
  `maintain`; stateless, specification 2026-07-28; nothing of JITK in it. 705 lines of source.
  - Checked by the coordinator, not only by its builder: CI run 52538914007 passed on Linux and Mac for that
    commit, and `tests/check.py` passed 15 of 15 on this Mac, with real processes and throwaway databases.
  - Not shown: a real MCP client application, large data, a kill in the middle of a write, and the time limit on
    index builds. `read` refuses writes, but it is not a security boundary.
  - The first start needs the network, to fetch Ladybug's search extensions.
  - Not installed. The Mac file is an artifact of that CI run.
- Same time: TOUCH 1. Every duty the SDF gives it is listed in `TOUCH-1.md`. Two needed new shared code, block
  grouping and links between sources; both are being built. Links point at the whole-source KP, which the older
  groups lack, so Touch 1 adds it (`cmt-r3-rescan-10`). No live row changed yet.
- The old Ladybug writer stays until item 2 is proven. `research/ladybug/runtime` still depends on it.

- 2026-12-29, 13:17 UTC: DECIDED BY THE OWNER, replacing the `ladybug-mcp` question in the entries below.
  Ladybug gets a real MCP application in Rust: stateless, to the newest MCP specification (2026-07-28), tools
  read, write and maintain, using the full power of Ladybug's own Rust library (`lbug`). The Python
  `mcp-server-ladybug` is the blueprint. Nothing storage-based is attached to our code, and nothing of JITK is in
  the MCP. It is built in place in `languages/rust/ladybug-mcp` by agent:r3-lbmcp (`cmt-r3-06-13`,
  `cmt-r3-lbmcp-01` onward; unfinished work on `wip-r3-lbmcp`). Then Ladybug becomes a storage-list entry.
  - Do not ask the owner about this again. The two older live groups (`cmt-r3-rescan-05`) were answered at 13:24:
    let the SDF decide, as the case for general maintenance. See "Maintenance" above.

- 2026-12-29, about 12:05 UTC: RESONANCE, PARTIAL. Throwaway stores on the Mac, same 236 ids, queries only.
  - Ladybug: overlap, jaccard and tversky run as plain Cypher. Both stores: cosine over the KPs found, and a
    one to two hop walk from them, return the same KPs in both.
  - OmniGraph's query language cannot express overlap, jaccard or tversky (no string splitting, list
    intersection or arithmetic); two attempts each, errors in `resonance/queries.log`. Its schema also has
    nowhere to record learned use. Until the owner says otherwise these count as not available there; no
    substitute was built.
  - Learned use: no recorded uses in either throwaway store, so those methods returned nothing. `lucid_core`
    is a Rust library that neither store can call. The RC2 resonance tools were not run for comparison.
  - N-gram on Ladybug works on stored values: `wip-r3-mvp`, `ladybug/results-search-order.txt`, expected KP
    1st for both questions. The values are absent in a scan that has only had touch 0.
  - Fault of the present Ladybug writer: 32 sections have words in OmniGraph (`terms`) but an empty `lexical`
    in Ladybug (worker's count). It belongs to `iss-r3-06`; one writer would remove it.
  - Details: `cmt-r3-res-01` to `-04`. Scripts and raw output are now in `resonance/` and `live-rescan/`.
  - Mac job of run 52500020082: attempts end with "not acquired by Runner" (GitHub capacity); attempt 5 queued.
  - What is left needs the owner: `ladybug-mcp` rows and parameters (`cmt-r3-06-12`), and the two older live
    groups (`cmt-r3-rescan-05`). `iss-r3-07` and `iss-r3-09` follow from the first.

- 2026-12-29, about 11:50 UTC: LIVE RESCAN, PARTIAL. 3,190 of 102,141 current rows on `knowledge` main have a
  vector (before: 0). Merged from branch `r3-rescan`; counts checked again on main by the coordinator.
  - 57 sources rescanned. The worker's id-by-id comparison found no KP row added, removed or emptied; it did
    not cover the vectors or the enrichment text (enrichment was compared per source during the run).
  - No vector yet: `repo:quatrus` 75,989 and `export:jitk-omnigraph-source` 20,526 current rows. The older
    extractor wrote them, 96,237 are enriched, and the writer gives an enriched row no vector. Their source
    keys differ, so a rescan is expected (read from code and keys, not run) to add a second copy of each KP.
    464 of 509 originals are still here with identical bytes.
  - Also none: 2,044 rows (25 sources) whose original was not found, and 389 others in `jitk-knowledge`, among
    them tables, lists and sections. Three tables were looked at: they have no recorded words at all. Whether
    their words are held by other KPs is not checked.
  - WAITING FOR THE OWNER: rescan the two older groups with the Release 3 writer and mark their old rows
    deprecated (nothing deleted; the new rows start without the old enrichment), or leave them as they are.
  - `r3-rescan` and `kp-working` (now behind main) must go before another schema change.
  - Details: `cmt-r3-rescan-01` to `-04`. Scripts, on this Mac only, temporary:
    `/private/tmp/claude-501/s/523216809936/scratchpad/r3rescan/`.

- 2026-12-29, about 11:30 UTC: SEARCH ORDER RUN ON BOTH STORES; LADYBUG WRITE BY SETTINGS ALONE FAILED.
  - Same 236 ids, same question vector, throwaway stores on the Mac. Place of the expected KP, the same on
    OmniGraph and Ladybug: vector 1st (question 1) and 2nd (question 2); word search last, only within the
    22 to 25 KPs found, 1st and 1st. Graph along recorded edges ran on both; all edges are `contains`, so
    one hop from a paragraph gives its source document. Details: `cmt-r3-lb-01`, `-03`.
  - Fuzzy matched 60-70% of all KPs when seeded with a hit's words, so it did not narrow anything as run.
    N-gram: not run on OmniGraph; `ngramVec` was empty on all 236 KPs in this touch 0 Ladybug database.
  - Ladybug write: the shared writer reads only `structuredContent` (`research/omnigraph/writer/lib.rs`,
    `Writer::call`); `ladybug-mcp` answers with text only. Checked in the code by the coordinator. The first
    step stops with "step held: the answer has no list of rows at /rows"; nothing was written.
    Details: `cmt-r3-lb-02`, `-04`.
  - WAITING FOR THE OWNER: may `ladybug-mcp` return rows as structured data and accept parameters (worker's
    estimate 40-60 lines)? It is needed for one writer, but not shown to be enough: `schema.cypher` also lacks
    4 things the writer stores, and the writer's single load step may not fit Cypher.
    Until then Ladybug keeps its present writer, which already stores the same vectors.

- 2026-12-29, about 11:20 UTC: ONE EMIT GIVES BOTH STORES THE SAME VECTORS (f4d43f49, fixed by 83d696ce).
  - On the Mac, with the binaries CI built from 83d696ce, throwaway stores, before touch 1: 236 KPs in each,
    same ids; 215 with a vector in both (OmniGraph had 16); largest difference 0.0; rescan changed nothing.
  - Search in the owner's order on the throwaway OmniGraph, two questions. Place of the expected KP: question
    vector 1st and 2nd; word search last, only within the 21 and 24 KPs found, 1st and 1st. The "graph" step
    there was neighbours in document order, not relationship edges; edges are still to be run, and so is
    the same order on Ladybug.
  - CI run 52500020082: `proofs` and `ladybug-mcp` pass; `tests` 55 passed, 5 failed (the set in `iss-r3-04`).
    f4d43f49 alone broke 7 more tests; do not use its binary. The Mac job built its binaries, then failed in
    the installer step (403 fetching the engine digest); attempt 4 is queued. The installer's storage-list
    change has therefore not run on a Mac.
  - One writer for Ladybug: `ladybug-mcp` takes query text only. Whether that needs new code is NOT settled:
    the storage list has `${name}` for such tools, `research/ladybug/schema.cypher` has the KnowledgeItem
    tables, and `cmt-vectors-07` wrote a page as plain query text. Settings are tried first.
  - Started next: rescan of the live rows without vectors (owner: "Set the rescan running"), two documents
    first; and Ladybug: search order, then the settings-only write.
  - Scripts, on this Mac only: `/private/tmp/claude-501/s/523216809936/scratchpad/r3cmp/`.

- 2026-12-29, 05:12 local time: LIVE SCHEMA UPGRADE DONE, with the owner's yes. The live OmniGraph `knowledge`
  graph can now take a Release 3 write, vectors included. This replaces every "not applied" further down.
  - All five branches were merged into `main` first; nothing was dropped. `main` has 237,908 rows, the same
    before and after the upgrade. The branches are now `main` and `kp-working` (new, from `main`).
  - Why `jitk-exp` and `jitk-proof` would not merge: they were an earlier scan of the same documents.
    OmniGraph refuses the same id with different content on two branches (`divergent_insert`), and
    `generated_at` alone makes every rescan differ. What worked: load the newer version of the shared items
    onto the older branch (`load --mode merge`, with explicit nulls, files of 14 MB), then merge.
    To avoid it: do not scan the same documents on two branches that were cut separately from `main`.
  - Backups: `~/.local/share/omnigraph/backups/2026-12-29-before-release-3-schema`; `files` is the state
    before, `files-after-merge` the state after the merges and before the upgrade.
  - Search, the owner's words: word search runs last and only against the KPs already found; graph runs from
    KPs that vectors found and brings what is connected; the same passage under two ids is a feature.
- 2026-12-29, later:
  - First Release 3 search on the Mac. The Mac link fix 1ec4e334 works: `ladybug-mcp` (run 52468702678) loads
    word search and the vector index. On 236 KPs from two documents, the owner's order (vectors, others,
    word search last) gave the expected KP 1st for one question; for the other, 2nd in vectors and 1st in
    n-gram and word search. Calls and output: branch `wip-r3-mvp`, folder `release-3/ladybug/`.
  - Not good: nearest to a stored vector put the expected KPs 34th and 11th; graph neighbours did not find
    the expected KP. Resonance is not in Release 3 yet.
  - A question becomes a vector by scanning it with the existing writer into a throwaway database.
  - Search is one order of calls; the storage is only where the KPs live. Do not build one per storage.
    The owner's own question on both live stores: `cmt-r3-08-02`.
- 2026-12-29 07:15 UTC:
  - OmniGraph results (throwaway server, branch `wip-r3-methods`, `cmt-r3-10-m01` to `-m12`): word search
    puts the expected KP 1st twice; structure 2nd and 3rd after one requery; vector 3rd and 10th on
    substitute questions; graph did not find it (no link from a section to its paragraphs). The first
    search combinatrix put it 13th, because it ordered by a count of calls. The owner's order is vectors,
    the others in parallel, then word search last.
  - After a rescan OmniGraph has vectors on 16 of 236 KPs, Ladybug on 215. By the owner's rule that is a
    fault in the single emit, for `iss-r3-06`. The worker's lead: Ladybug's count is after a second
    enrichment step that OmniGraph does not have.
  - Ladybug: do not wait for the Mac build. Use an already built Ladybug on a copy of the database.
  - Live schema upgrade: the owner approved it at 07:08 UTC. NOT applied; the live graph is unchanged.
    Backup made: `~/.local/share/omnigraph/backups/2026-12-29-before-release-3-schema` (file copy, opens
    with all 6 branches, and an export of each). The plan only adds: 4 properties, 2 indexes. OmniGraph
    refuses it while branches other than `main` exist. Merging `kp-working` is a clean fast-forward.
    `jitk-exp` and `jitk-proof` are identical; `jitk-proof2` has about 20,500 items that are not in
    `kp-working`. Removing those branches was blocked by the permission check and needs the owner's
    explicit yes. Afterwards create `kp-working` again from `main`. Steps: `cmt-handover-08`.
- 2026-12-29 07:05 UTC: first version.
