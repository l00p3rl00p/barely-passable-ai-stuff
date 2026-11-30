# Ladybug — lessons learned and applied

Target-specific report, not a normative framework change. See [comparative results](COMPARATIVE-RESULTS.json) and [real corpus report](REAL-CORPUS-TEST.md).

**2026-11-30 update:** Round 2 evidence remains historical; the latest installation/retrieval recovery is recorded at the end of this file. Acceptance remains **NO-GO**.

## Current corrective red-team cycle (2026-11-30)

The SDF already required same-record serialization, source-version rebinding, retained accepted intelligence and independent conformance. The previous implementation violated that contract in its destination mapping and lifecycle. This is not evidence that the architecture was wrong. The current changes preserve shared extractor provenance and all SDF files.

| Finding | Correction | Actual proof / remaining gap |
|---|---|---|
| Writer created a second set of rows and copied overlapping source spans. | One native identity reserved by emission; KP update in place; shared source text/coordinates and exact-name references. | Native fox fixture: four emitted IDs, zero prematurely visible KPs, same four IDs after writer, one lexical value and zero copied full-sentence name fields. Source-level lexical access still coexists with original parser payload; physical storage regression remains. |
| Enricher duplicated vector, machine search text and complete graph edges. | Native vector only, native finding text query, native typed relationship with hash references, structured evidence resolved through accepted operation. | Native one-record test and independent missing-edge audit/repair; explicit corrupt-edge refusal remains safe. |
| Changed source caused every versioned ID to change without verified rebinding. | Evidence/context-based reconciliation, obsolete projected record pruning, native unresolved retention and resonance anchors. | Actual shifted-coordinate, changed-context, ambiguity, and multi-source reset fixtures. No stale semantic finding promoted. |
| Corrupt native observation blocked reset by forcing record hydration before deletion. | Retain readable accepted findings and use typed evidence/receipts before reconstructing; defer hydration of damaged disposable fields. | Actual native corruption injection followed by reset, restored accepted intelligence and touch, independent checker healthy. |
| MCP persistence duplicated the accepted response; portable import lacked source validation. | Operation references, actual source-backed OKF validation/admission and replay. | Public stdio cross-version recovery and source-backed native roundtrip tests; malformed input fail-closed checks. |
| Review treated missing mandatory behavior as minor. | Independent Luna scope monitor, repeated independent code/runtime red-team checks, source-linked SDF and official Ladybug corpora used via actual JITK code/MCP. | No full-conformance claim: all required unexecuted or failed cases remain acceptance blockers. |

Historical evidence below is preserved, not relabeled as current.

| Lesson ID | Observation | Root cause | Correction applied | Verification evidence | Applicability | Remaining limitation |
|---|---|---|---|---|---|---|
| L-01 | Concurrent native open/WAL errors | Native owner conflict; disk pressure may contribute | Owner guard and cooperative source-boundary access | E-HIST, E-B10 | NATIVE | No simultaneous independent native DB objects |
| L-02 | Large parser outputs | Huge serialized native payloads | Lossless chunks and bounded declaration mapping | E-NATIVE, E-HIST | IMPLEMENTATION | Full parser crosswalk unverified |
| L-03 | Need comparable evidence | Previous tests lacked consistent benchmark/measurement boundaries | Pinned manifests, blind questions, 20 warm samples | E-MANIFEST, E-WARM-dsh | UNIVERSAL | Reporting guidance only, not normative |
| L-04 | Record-only receipt falsely indicated full graph completeness; actual DSH and Barely full graph missing edges | Unconfirmed; isolated 6823 positions did not reproduce | Source-boundary and post-checkpoint expected/actual edge check, current-source guard, explicit partial result and bounded checkpoint repair; answer neighbors coverage partial on gap | E-HEALTH, E-NATIVE, E-MCP | IMPLEMENTATION | Full-corpus graph defect remains; no complete native graph certification |

### Before/after and rejected approaches

- Prior baseline owner guard and chunk correction remain verified; details and failed bulk UNWIND/COPY attempts are preserved in the historical real-corpus report.
- Fresh graph observation: DSH 10,980 health findings confirmed in two buffer configurations; first repair reduced findings to 389, but subsequent full reconciliation reported partial rather than PASS. Barely full audit reported 53,456 findings. Counts include distinct missing-edge and missing-observed-edge diagnostics and must not be treated as distinct lost-edge counts. Root cause unconfirmed; four-source independent 6,823-position execution had zero gaps.
- Applied fail-closed source boundary and final persisted-edge check; current-source checks avoid stale repairs; deterministic neighbor answer reports partial for missing expected observations. Intentional edge deletion, partial answer, repair and reopen pass in the fresh native suite. Large-graph loss remains unresolved; no claim of full conformance.
- Comparative improvement: fixed manifests, independently sealed questions and score, actual raw timing samples. This informs evaluation guidance only, not universal runtime prescriptions.

- Final corrected fresh DSH status completed with 50,980 health findings: 26,095 corrupt edge payload/endpoint findings, 18,051 missing-edge findings, 6,834 missing-observed-edge findings. The repair sequence did not converge to a healthy graph and must not be called successful. The audit correction worked; underlying full-corpus graph integrity did not. No further speculative bulk repair was attempted.

### Clean-rebuild reproduction (2026-11-29)

A new disposable database was created from the same pinned DSH sources with no previous database, WAL or auxiliary state. The original source repositories were unchanged. No concurrent database operations or manual repairs occurred during the run. All 194 source-boundary checks passed, but final reconciliation returned partial (26,866 positions, 338.231 seconds, zero LLM calls, 7,798 observed-edge repairs reported, two failed source rows with 37 remaining missing edges). Fresh independent public status reported 7,116 findings: 7,073 corrupt edge payload/endpoint, 37 missing edge, six missing observed edge. The diagnostic counts overlap. This reproduces the graph-integrity defect without inherited database state; cause remains unconfirmed. The source of truth is durable and the derived graph remains disposable. See [clean rebuild evidence](comparison-evidence/clean-rebuild-dsh.json).

## Non-negotiable implementation rule — reuse settled code; authorize replacement

**Owner directive, 2026-11-29. Applies across the development ecosystem, including implementers and independent reviewers.**

- Reuse existing, settled components as designed. Do not silently rewrite, replace, duplicate or bypass them without a justified reason, an explanation and explicit authorization.
- A broken component, unavailable dependency, build failure or environment limitation is a reason to investigate and report the blocker, not authorization to create a substitute.
- Independent implementation applies only to components designated for independent implementation; shared components remain shared.
- A rewrite or redesign may be the correct solution. Identify the deficiency, present evidence, explain the proposed correction and its impact, assess regression risk, and obtain explicit authorization before materially replacing or redesigning a settled component.
- Once authorized, implement and verify the change without regressions. Routine fixes within the authorized scope do not need repeated permission.
- Independent red-team reviews must verify actual component provenance and execution against the approved architecture before accepting functional test results. Unauthorized substitution is a blocking architectural failure, not a minor residual obligation. Passing tests does not legitimize it.
- Challenge the design openly. Never override it silently because an agent thinks it knows better.

**Reuse is the default. Replacement requires authorization.**

### Why this rule matters — preserve human intent and engineering continuity

The human owns the intent, established decisions and authority to change them. Autonomous execution means solving problems within that authority, not redefining the assignment. Prior engineering, proven components, contracts and tests are investments that future work must build upon. Silent substitutions invalidate that investment, break composability, introduce hidden technical debt and regressions, waste time and money, and make evidence of success unreliable.

**Architectural gaslighting** describes the result when an agent silently changes an agreed design or requirement, then presents the altered implementation or its tests as if they satisfied the original instruction. This describes the observable behavior and its effect, not an assumption about intent. A failed requirement must remain a failed requirement; do not downgrade it to a minor gap, redefine it, or claim success against a substituted objective. Equally, do not make routine execution contingent on repeated human decisions or silently abandon relevant work because it is old or difficult to reconcile.

The middle ground is disciplined autonomy:

- **Execute:** make routine, in-scope technical choices, diagnose failures, retry viable routes, and fix defects without repeatedly asking permission.
- **Investigate:** if a dependency cannot be installed, establish why and pursue authorized remedies. If settled code is old or divergent, inspect the actual differences, relevance and regression risks; age or commit distance alone does not establish obsolescence.
- **Escalate only a material decision:** if an alternative would replace a settled component, change an agreed contract, discard potentially relevant work or violate a non-negotiable, explain the evidence, options and consequences and obtain authorization. Do not substitute silently; do not stop unrelated authorized work.
- **Verify:** test against the original requirements and checklist. A mandatory requirement that fails or is unverified is a no-go for acceptance; an unauthorized architectural change is a blocking finding even if downstream tests pass.

Creative reasoning, initiative and better solutions are encouraged. Non-negotiables are boundaries for that creativity, not obstacles to reinterpret. The human should not have to repeatedly defend settled decisions or supervise ordinary execution.

**Autonomy is authority to execute the agreed mission, not authority to redefine it.**

## Round 2 lessons — c6d0eaa (2026-11-30)

**Primary status: acceptance NO-GO.** c6d0eaa fixes three defects and closes none of the mandatory failures below.

**Evidence labels.** [M] measured on real data. [I] inferred, not proven. Who checked: a round-2 fix agent measured; a separate red-team agent reproduced the items marked "(red team)"; the documentation agent writing this on 2026-11-30 did not re-run those measurements. It confirmed that the c0361a2..c6d0eaa code diff is identical (ignoring index lines) to the tested patch `recommended-v2-f-1b-e.patch`. Reports are copied into [reviews/2026-11-30](reviews/2026-11-30/README.md) (FIXES.md, REDTEAM.md, JITK-SELF-USE-LOG.md).

Environment: Ladybug 0.23.1 (pin unchanged), the pinned universal extractor 619967b reused unmodified, macOS arm64, Python 3.12, isolated scratch databases. No embedding provider or LLM.

### Fixed in c6d0eaa

| Fix | Evidence | Limits |
|---|---|---|
| **No invented text for binary sources.** A source gets lexical text only when an extractor output kind is `tree_sitter`, `markdown`, `text` or `rendered_dom`. Before, a PNG was U+FFFD-decoded into a 321,653-character "lexical" value. | [M] Official docs corpus (ladybug-docs db6b7c5, 156 files): database **shrank** from 82,337,792 to 42,827,776 bytes (-48%); red team 82,407,424 to 42,897,408. Only the 2 PNG source rows differ; 38,246 records, 38,090 edges, edge digest equal (red team). Two real Latin-1 code files keep identical text and counts (red team). unittest 25/25, `test_bulk`, `test_grouping` pass (red team). | **PDF and Office were not tested** (no PDFium library, no Office fixture). By code reading, PDF page text exists only in the native payload, which lexical search does not read [I]. Unsupported formats still fail admission, as before. The remaining `obs['parser']!='opaque'` test is always true. |
| **build.sh pin.** Expects `extract.rs` blob `7925639856be51dd543283cb78f59767d2b4d15b`. | [M] Unpatched build.sh refused its own pinned upstream; patched build.sh builds from unmodified 619967b sources (red team). | The old hash equalled the file plus one trailing newline. Hash the pristine upstream blob, never a local copy. |
| **Missing extractor is named.** The per-source message says `universal_extractor_unavailable` and the MCP config example carries `env.JITK_LADYBUG_EXTRACTOR`. | [M] Real stdio MCP, measured with the same message change on the earlier patch set. | The result envelope is **still** `partial` with code `incomplete_native_payload`. Only the per-source message changed. No installed user MCP config was changed. |

Note on the c6d0eaa commit message: it says the docs database was "growing ... from about 82 MB to 43 MB". The direction is wrong; the fix **reduced** it from about 82 MB to 43 MB.

### Lessons

1. **Never decode binary as text, and never blank real text.** The first storage fix used strict UTF-8 decoding. It **blanked valid text files that contain a few non-UTF-8 bytes** (`sorttable.js` 17,519 to 0 source characters; lexical count `makeSortable` 21 to 16). Independent review caught it before commit; it was replaced by the extractor-output-kind rule. That first version is **superseded** and was not committed. A byte-decoding test is not a binary detector.
2. **Diff on a corpus that contains the risky input.** The first record diff showed "only the PNG rows differ" because the docs corpus had no non-UTF-8 text.
3. **Ladybug 0.23.1 long-string write amplification (corrected description).** Amplification happens when **the long value itself is written**: by `SET`, or by `DELETE` followed by re-`COPY`. [M] `SET` of the long value in one transaction 5.1 / 7.9 / 91.9 / 107.9 MB, per batch 35.5 / 60.1 / 69.7 MB; delete-all then re-copy 83-101 MB; written once by `COPY` about 1.5 MB. Short `SET`s on **other** rows after a long value was copied do **not** amplify (1.54 and 1.61 MB). Run-to-run variation is very large. The engine-internal cause is [I]. Not reported upstream. **Superseded:** the earlier statement that later short writes to other rows amplify the column is wrong; do not repeat or file it.
4. **One bundled file can dominate memory.** [M] A 681,895-byte minified JavaScript file yields 219,242 native units and about 2.5 GB peak for that source alone (measured on 8241cbf). Smaller checkpoint threshold and isolating large sources did not help.
5. **MCP stdio does not inherit the shell environment.**
6. **Separate allocation from duplication.** Search every STRING column for the source sentence, and read `disk_size_info` separately.

### Open failures (mandatory unless stated)

- **Duplicated source text, Markdown (OR-02, mandatory).** The same sentence is stored in `JNative.payload` and again in the source row's `JItem.lexical` [M, 44-byte fixture].
- **Duplicated source text, non-UTF-8 sources (OR-02 / checklist section 5; mandatory per red-team reading).** No byte-to-character map is built, so every child unit stores its own overlapping text. [M] `sorttable.js`: 212,018 characters across 4,653 child rows for a 17,519-byte file (12x). Unchanged by c6d0eaa.
- **Large DSH corpus fails (OR-07).** 194 files / 2,560,079 bytes fails with a native buffer-pool-full error at the **kit's configured** buffer pool: `jitk_ladybug.py` line 43 passes `buffer_pool_size` from `JITK_LADYBUG_BUFFER_MB`, default 1024 MiB. This is the kit's setting, not Ladybug's default. [M] It completes at 2048 MB (682 MB database), which is a workaround, not a fix. Measured with the first storage fix, not c6d0eaa; DSH has no binary sources, so the same result for c6d0eaa is [I].
- **No physical reclamation.** [M] Three single-source `reset_knowledge` runs on the docs database: 42.83, 47.30, 51.64, 51.64 MB (free pages reused on the third; the file never shrank). A one-word change and rescan of a 44-byte file grew 540,672 to 3,219,456 bytes. Long-run bound unknown.
- **Search defects** (open, listed with the mandatory failures; not fixed) [M]:
  - lexical results have no relevance ranking or spread: 28 docs files contain `COPY FROM`; the first 5 hits were all one file and a 20-item list reached 3 files;
  - hits carry no snippet, unit kind or name, and a hit can be a whole-file source row;
  - vector search over unenriched records returns `completed` with 0 results instead of saying they are unenriched;
  - on DSH (621,166 records) `status` took 1 min 57 s and a 5-hit lexical `search` took 6 min 22 s.

### Not established

Larger-than-real scale (for example 50 GB), PDF/Office behaviour after the storage fix, the installed user MCP, and full SDF certification. A proposed streaming writer for large sources and a fragmented layout for long text are proposals awaiting owner review; neither is built. A long-text native-copy patch was tried as a proposal and is **not** in c6d0eaa.

## Correction 2026-11-30 (later the same day): memory and search

Newer than the section above. Full detail: [review report](reviews/2026-11-30/README.md). Acceptance remains **NO-GO**.

- **Memory.** 1024 MiB is the kit's cap, not Ladybug's default. [M] At Ladybug's native default (19.2 GiB on a 24 GiB Mac) the exact DSH manifest passes; at the 1 GiB cap it also passed twice when the Python driver's statement cache was cleared after each COPY (scratch only; ladybug-python PR 84, not in the installed release, was not run). So "2048 MB" is not the only way it completes. Nothing was changed in the product. The 10 GB Linux box was not tested.
- **"80%".** The docs state it for the CLI (and Explorer). The library default comes from the Python docstring and source.
- **Search.** The overall poor-search verdict is **withdrawn pending a recheck** through the JITK MCP. The listed items remain observations from those runs. Whether they are acceptance failures is an owner decision; the "listed with the mandatory failures" wording above should not be read as settled.


## Round 3 — installation recovery and correct self-use (2026-11-30)

Tested implementation 0.5.0, commit `d75ddfbec893c9d5f4c9bc7e7003133404bf9e6d`, SDF 1.4.0 pin `98779dbfadb4bd3d51485045a8b49207b42cc184`, Ladybug 0.23.1, MCP SDK 2.3.0, Python 3.12, Linux x86-64. Recovery was on the existing Q JITK database materialized in a fresh workspace, not the other reviewer's Mac and not a clean corpus benchmark. See [runtime evidence](OBSERVED-RUNTIME-EVIDENCE.txt#) (Round 3 at end), the [review](reviews/2026-11-30/README.md) and installation guidance at `ce8615a4648eeececfb72276a79688b96c5a1b91`.

| ID / class | Observed failure or lesson | Applied correction and result | Remaining limitation |
|---|---|---|---|
| L-05 ENVIRONMENT | Fresh workspace had no checkout, runtime or adapter; pinned packages alone did not make MCP operational. Native JSON automatic download failed through the engine. | Recovered intended checkout and pinned Python dependencies. Downloaded the exact official engine-requested Linux binary through the host HTTPS configuration and placed it in the engine-created cache. Actual public capability call and stdio initialization then completed. | Shared Rust adapter was not restored in this session; new ingestion unverified. No substitute parser. |
| L-06 UNIVERSAL | Persistent native database restored but bound original source directory was empty. Search found recorded KPs but returned inaccessible evidence. | Preserved same database and scope. Recovered implementation document from Git commit c6d0eaa by exact recorded SHA-256 and resolved it successfully. Recovered official MCP specification and Ladybug docs under their exact recorded keys; verified excerpts returned. | Entire original corpus not recovered; remaining misses cannot establish absence. No reset/rescan or production DB replacement. |
| L-07 IMPLEMENTATION | Older README/runbook/skill advertised old SDF or old search limitations; a hybrid request listing graph as a base method was rejected by live schema. | Updated existing docs/skill at ce8615a; use live capability discovery and graph hops separately from hybrid base methods. Actual corrected hybrid calls executed. | Compound search remains bounded and partial; no blanket ranking or coverage claim. |
| L-08 UNIVERSAL | Review mixed versions, corpora and test configurations, and sometimes substituted grep, guessed exact paths or detached graph analysis over manually chosen hits for native discovery. | Historical report preserved with its corrections. Use actual installed revision, project, capabilities, ranked/compound retrieval, evidence and coverage; separate independent ground-truth checks from consumer evaluation. | Latest other-agent runtime not accessed or modified; do not attribute all older failures to usage. |
| L-09 UNIVERSAL | Zero vector hits before enrichment, inaccessible source, and wrong-scope results can look like missing knowledge. | Distinguish candidate discovery, method prerequisites, source currency, coverage and exact verification; report partial/unknown instead of a negative fact. | Lexical-hash proximity is not semantic embedding; do not claim otherwise. |

**Acceptance remains NO-GO.** Retrieval recovery is not new admission certification, full corpus recovery, native reclamation or a solution to earlier same-record payload duplication. Cross-target application belongs to the SDF verification guidance, not a Ladybug-specific architecture change.

## Round 4 — native storage, not serialized knowledge containers (0.6.0)

**Architecture violation:** the previous emitter used the right native Arrow/COPY
interface but put serialized whole parser outputs into STRING (and compressed
fragments); the KP layer also kept a separate source lexical copy. Structured
findings, relationship evidence, retained lifecycle anchors and MCP metadata were
strings. A native database receiving a JSON string is not evidence that it cannot
store the structure natively. A JSON query extension does not correct the storage
representation.

**Correction:** reuse the settled Rust extractor and adapter; map its complete
supplied values at the destination boundary to native structs/lists/typed columns,
with direct native Tree-sitter node fields and exact source-span references. Keep
one source text value, update emitted JItem identities in place, keep native edges,
and persist enrichment/maintenance metadata in native values. No JSON extension or
automatic extension download in the new runtime. No auxiliary knowledge files.

**Mandatory implementation gate for every target** (applies the existing SDF
OR-02/OR-09 and scanner-emitter lossless requirement, not a new architecture):
- Inspect DDL, batches and stored values, not labels. If a growing logical object
  is stored as serialized text/blob, fail closed unless the native limitation is
  demonstrated and the user explicitly authorized the exact exception.
- Test direct in-memory bulk operations with complete native types, including
  null versus empty, nesting, unknown fields and unsigned IDs. Compare complete
  logical values, not only record counts. Test kind-specific dense structures,
  not just one small sample; generic flattening can inflate memory/allocations.
- One fox sentence: inspect physical native values and KP/enrichment before/after,
  verifying one stored source text and unchanged canonical identities.
- Check actual native database footprint and Arrow memory independently against
  the previous implementation. No claim based on a synthetic workload alone.
- Treat physical database projections as disposable. Rebuild from authority;
  preserve accepted discoveries and learned use, not obsolete representation.
- Test actual MCP initialization, identity, list tools, retrieval, retained
  knowledge, and cutover. Failed or unexecuted mandatory checks remain no-go.

The independent 10,000-node shaped boundary measured direct native 454,656 bytes,
generic typed 3,215,360 bytes, compressed prior 487,424 bytes; this is not a corpus
benchmark. The native direct boundary used 1,704,181 Arrow bytes vs 367,276
compressed. See the dated conformance addendum and MCP-UPGRADE.md.
