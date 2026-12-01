# Implementation verification and lessons learned

**Status:** non-normative evaluation and reporting guidance. The pinned SDF contracts and [conformance requirements](../conformance/requirements.md) remain authoritative. This guide neither adds runtime requirements nor changes certification criteria.

## Objective

Evaluate actual use, correct deficiencies, and preserve demonstrated knowledge. The SDF defines behavior; each independent target chooses its native machinery. Keep evidence in that target's own implementation folder.

Produce three human-readable reports and the companion machine-readable result:
- `LESSONS-LEARNED-AND-APPLIED.md`
- `OBSERVED-RUNTIME-EVIDENCE.txt`
- `REAL-CORPUS-TEST.md`
- `COMPARATIVE-RESULTS.json`

Existing evidence may be referenced if it is immutable, applicable to the tested revision/configuration, and clearly distinguished from new execution. Do not manufacture missing logs.

## 1. Lessons learned and applied

Record observations, evidence, confirmed root cause or hypothesis, lesson, implemented correction, before/after results, retest, remaining limitations and applicability. Include native capabilities, architecture, performance, operational behavior, knowledge quality, rejected experiments and independent red-team findings when meaningful. Do not call a proposed change applied or an untested change verified.

Classify each lesson as UNIVERSAL, NATIVE, IMPLEMENTATION or ENVIRONMENT. Only a demonstrated universal deficiency warrants a proposed surgical change to the exact normative document/section/requirement. Fix implementation mistakes within the implementation.

### Cross-target lesson: lossless operational batching is not knowledge grouping

The scanner is universal; the emitter and KP writer must exploit the selected destination's native ingestion and transaction efficiency. A reported independent OmniGraph reconstructed-layout experiment compared 33 small commits (4.05 MB) with one commit for the same change (0.37 MB); this illustrates potential transaction overhead, not a full-corpus or served-cluster result. The reported result is not independently reproduced here. Avoid imposing parser chunk sizes as database commit sizes. Streaming, bounded buffering, bulk writes, native transactions and backpressure can preserve the exact supplied data while changing only delivery and acknowledgement timing. Waiting for a ZIP end marker or committing a source in bounded chunks does not itself constitute knowledge grouping; grouping requires an evidence-based structural decision. Use existing native grouping as-is at admission; infer supported additional grouping during deterministic enrichment.

Evaluate native write paths with equivalent fixed inputs: compare actual commit/request counts, peak memory, first acknowledged retrievable KP, total admission duration, physical bytes before/after maintenance and unchanged-rescan behavior. Verify full fidelity, stable canonical IDs, ordering/provenance, no duplicate observations, and honest incomplete/failure outcomes across boundaries. Examples include native stream/bulk admission, one source per transaction where appropriate, or bounded byte/time batches for large sources; these are alternatives, not portable size prescriptions. Preserve immediate availability of acknowledged records and use the target's actual capabilities. The architectural clarification is in the [native ingestion contract](../contracts/native-ingestion.md) and [lifecycle](../core/lifecycle.md). Corrections and executed evidence belong to the independent implementation.

### Cross-target lesson: native storage maintenance is part of graph health

Logical correctness alone does not establish a healthy, economical knowledge store. A destination may retain obsolete versions, unused branches, transaction logs, free pages, stale indexes or fragmented files after the knowledge graph has been repaired. Use the destination's own supported maintenance lifecycle rather than implementing another storage engine inside JITK.

- **Level 1 — native system health:** inventory native capabilities and their actual operating state; use or verify engine-managed compaction, reclamation, checkpointing, index maintenance and consistency checks as applicable. Document what happens automatically and what requires a scheduled or authorized call. Do not force a maintenance operation the engine does not need.
- **Level 2 — independent knowledge health:** mechanically check canonical identity, current source coverage, evidence, relationships, orphaned or broken links, enrichment integrity and applicable retrieval access. Diagnose, repair through the destination's native mechanisms where available, and independently verify the result. Native storage health does not prove knowledge health, and vice versa.
- Status can report both levels without mutating data. Maintenance runs behind the admission/retrieval path; coordinate native locks, writers, active branches and retention policies. Preserve authoritative sources and durable accepted discoveries; derived projections remain rebuildable. A reset or reconstruction is a legitimate recovery option, not a failure of principle.

Illustrative native mechanisms (not prescribed implementations or claims of successful execution):

| Destination | Native maintenance examples | What the evaluator checks |
|---|---|---|
| OmniGraph 0.15.0 | `optimize` (compaction/index reconciliation); `cleanup` (obsolete unpinned versions and forks); branch-specific `index build` | Correct retention, maintenance execution, physical reclamation and live KP/edge retrieval; optimization alone does not perform version GC. Direct maintenance requires coordination with writers. |
| [SQLite](https://sqlite.org/lang_vacuum.html) | `VACUUM`, configured auto-vacuum | Free-page reuse versus actual file reclamation; preserved records and indexes. |
| [PostgreSQL](https://www.postgresql.org/docs/current/routine-vacuuming.html) | Autovacuum/routine `VACUUM`; selective full rewrite when necessary | Dead tuple reclamation, index/statistics health; distinguish reusable space from returned disk space and account for locking. |
| [Ladybug](https://docs.ladybugdb.com/cypher/transaction/) | `CHECKPOINT`; [configured checkpoint threshold](https://docs.ladybugdb.com/cypher/configuration/) | WAL consolidation and persistent availability; checkpointing alone is not evidence of physical compaction or shrinkage. Discover supported reclamation or rebuild mechanisms for the tested version. |
| [ClickHouse](https://clickhouse.com/resources/engineering/clickhouse-optimize-table-final) | Native background merges, configured lifecycle policies | Observe pending parts/merges and actual storage; avoid forced routine large merges merely to satisfy a checklist. |
| Human-readable Markdown/Obsidian vault | Native link-aware rename/move and backlink discovery; filesystem/history retention where configured | Links remain resolvable after change, orphan diagnosis agrees with independent checks; distinguish vault content from retained Git/history and application caches. |

Observed motivation: the [OmniGraph evaluation](https://github.com/l00p3rl00p/quatrus-scratchpad/tree/ae61e6eb33621aca015618c6407bc718a709da20/jitk/rust-scanner/omnigraph-writer) admitted 5,601,946 original bytes, but its shared test cluster contained multiple benchmark branches, disposable fixtures and history. The recorded final apparent footprint was 551,432,389 bytes; native optimize/cleanup were absent from its maintainer. This does not establish isolated corpus storage amplification or the amount reclaimable. The lesson is UNIVERSAL; repair and native execution evidence belong to the independent implementation. Do not label the correction applied until executed and verified.

### Cross-target lesson: routine Refresh belongs to the target owner

Routine maintenance first integrates with the target's existing autonomous maintenance, checkpoint, or supported maintenance trigger. If the target exposes no suitable trigger, agree a cadence with the user and use the existing owner/scheduler. An authorized consumer can also request the same operation on demand (human-facing **Refresh**). Reuse the current database owner and native mechanisms instead of introducing another owner or generic repair service. A routine refresh is neither first-time enrichment nor a reset: verify the deterministic scope and access of previously touched knowledge, apply existing deterministic repairs to verified recorded outcomes, and report remaining issues. Detecting a failure does not authorize an intelligence task or automatically send it to an LLM. Explicit investigations, source change/admission policy, first-time deterministic enrichment, and destructive resets retain their separate contracts. No additional role or credential is required merely because the routine trigger is remote when the same access is already authenticated and bound to the intended scope.

### Cross-target lesson: verify the actual installation, corpus, retrieval and agent use separately

**UNIVERSAL.** In the [Ladybug recovery evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/ce8615a4648eeececfb72276a79688b96c5a1b91/knowledge-positions/research/ladybug/IMPLEMENTATION.md), pinned dependencies did not suffice for startup: an engine extension download failed, and afterward the recovered database could return positions but not exact evidence until original source files were restored at their recorded locations. A current hybrid request also rejected an invalid method combination. Historical reviewer reports confused absent evidence, missing vector coverage and actual search quality. These are distinct failure domains, not an architectural deficiency.

Use the following execution sequence to apply existing SDF-ID-01, UKC-05/09/10/11/18, SDF-MCP-01/02 where applicable, and whole-framework acceptance. It is evidence guidance, not additional architecture, runtime stages, new operations or requirements.

| Check | Concrete execution and disposition |
|---|---|
| Installed identity | Record the actual executable/SDK/engine, source and spec revisions, configuration and authorized scope. Check live discovery from the intended client, not a manifest or an old process; restart/reconnect after upgrades and rediscover schemas. Mismatch is not evidence of current release behavior. |
| Runtime dependencies | Install through the documented existing entry point. Check native extensions, shared parser executable, transport environment, permissions, scope and storage binding. Diagnose actual startup errors; use exact official compatible dependencies. Never bypass a dependency, replace a shared parser, or silently switch to another engine or empty database. |
| Corpus and source access | Check intended scope/coverage through public operations; resolve exact version/span/hash from a known admitted source. When restoring, recover the same native store and authoritative source locators/revisions, including approved reference access. Refuse stale or inaccessible evidence; do not substitute newer bytes, a backup corpus, or a newly built unrelated database. Preserve accepted discoveries and resonance. |
| Retrieval | Execute a cold natural-language/imperfect-lead question and a known exact control via the actual public seam, with applicable ranked, structural, graph, proximity and resonance methods and explicit bounds. Use compound deterministic context when available. Observe actual method hits, evidence, partial coverage, missing enrichment and stale/unavailable sources; include a genuine negative control. No compulsory LLM or all-method pipeline. |
| Agent behavior | Use JITK first when relevant admitted knowledge is needed. Choose live schemas rather than guessing method names, paths or required prior state. Do not replace full discovery with detached algorithms over an arbitrarily selected subset. Git remains the authority for Git history, code for execution, and tests for behavior; independent ground truth may use original sources. Diagnose the intended knowledge path before using a fallback, and label its provenance. |
| Recovery and retest | Repair only the failed boundary in place; repeat the same request against the same recorded revision/scope and measure retrieval elapsed time and evidence verification. Distinguish startup, admission, discovery, source resolution and agent reasoning. Report actual failures/partial outcomes, not a single health label. An independent reviewer reproduces the applicable checks and records remaining limits. |

For Ladybug, native extensions and owner locks are concrete examples; for OmniGraph, verify actual graph/branch, registered scope, native service and index availability; for SQLite, actual database path, schema/runtime and optional native extensions; for ClickHouse, native server/database/table, authorization and configured access capabilities; for GraphRAG or other graph destinations, actual canonical identities, graph and source visibility and supported method prerequisites. These are illustrative checks, not claims that the other engines have exhibited or fixed the Ladybug failure. No new sidecar files, shadow indexes, database copies or compulsory infrastructure are authorized. Keep native storage and authoritative sources distinct; use references where the configured mode permits.

### Cross-target lesson: installing knowledge software is not creating or maintaining knowledge

**UNIVERSAL.** The Ladybug rollout exposed avoidable installer and agent mistakes. A successful package install, a successful MCP registration and a working connection to the intended knowledge domain are three different results. The following applies existing SDF-INSTALL-01, SDF-MCP-02 and lifecycle principles; it is not a new architecture.

| Failure pattern | Transferable correction and verification |
|---|---|
| An agent guessed a checkout, installer, database or client configuration from names found on disk. | Use the authoritative release entry point and the actual configured binding. Verify installed executable, release, native domain and source inventory before acting. Never substitute an empty store for the intended one. |
| The installer assumed a developer's private directory or account-specific connection. | Use package-manager dependencies and explicit configuration for external dependencies. No personal paths, credentials, private endpoints or personal database names in a distributed kit. Reuse the verified universal extractor; do not replace it because its checkout is unavailable. Test on a clean environment. |
| Installation, domain creation and MCP registration were coupled; an additional domain meant reinstalling everything. | One runtime installation; separate operator-directed domain creation and registration (CLI and MCP where supported). Use the target's native files, databases, schemas, graphs or branches. Give each connection a predictable name derived from its native domain. Do not create additional domains automatically or implement cross-domain search for this rollout. |
| Successive naming changes left duplicate MCP registrations or selected a different database. | Test clean install, repeated upgrade, and existing-name collisions. Show the exact domain and client registration; preserve unrelated configuration. Do not delete a legacy domain or merge databases based on filename alone. Verify existing source-backed retrieval after changing a binding. |
| A native busy/blocked response was treated as an invalid inventory and exposed an unrelated traceback. | Validate and propagate the actual native error. Distinguish the active owner, missing dependency, malformed output, layout mismatch and missing sources. Tell the operator which connection must be released; do not require every IDE to close, remove locks blindly or continue with an empty inventory. Exercise both blocked and successful paths. |
| Agents turned a simple installation into redesign, recovery planning or repeated approval requests. | Use the standard installer and settled components, carry out the requested operation, and diagnose only actual blockers. Preserve a source inventory on upgrade or whole-store reset as specified; do not create database backups, bespoke migration services or unnecessary side stores. Sources and accepted discoveries are durable; projections are disposable. |
| Reports treated registration, file existence or a passing synthetic test as complete operational readiness. | Run the installed client's actual MCP discovery and retrieve and resolve a known source-backed record against the intended domain. Exercise required dependencies, real corpus and repeated upgrade. Document exactly what passed, what failed and what remains unverified; do not generalize one engine's results to another. |
| User instructions and skills became stale during repeated fixes. | Update the existing README, runbook and target skill only where behavior or guidance changed. Keep release identity in its authoritative declaration, pin test evidence to the actual commit and keep private deployment details out of public history. |

Observed Ladybug evidence: [registration and PATH correction](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/385ceafc8a26b97ff7e3e4d95cfbd46f8334dfbb), [explicit database selection](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/62c7e46cde8ed0fbba2f4b12ff37a3c84f92612a), [independent domain management](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/c0137be650f130c7944c6392a7dfa47630ef8781), [canonical-name conflict](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/3c40572aa063ee25e7658a0131d8d7de894bd55e), and [inventory error propagation](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/81943e42d0334aa9d76a0885e75f61a69c356549). Linux tests exercised actual local MCP discovery, client registration, independent database creation, byte-preserving rename, and blocked/unblocked inventory. The Mac reported successful Rust adapter compilation and registrations followed by an inventory failure; the exact Mac lock cause was not independently confirmed. Full Mac upgrade, source-backed retrieval, rollback and full SDF acceptance remain unverified. The lessons transfer to other targets; the observed results do not certify those targets.

### Cross-target lesson: authenticate the caller, authorize the operation, verify the original source

**UNIVERSAL evaluation guidance; implementation-specific correction.** The Ladybug 0.6.21 incident demonstrated that a correctly authenticated, exactly database-bound remote MCP may still deny an ordinary source admission because its transport context is hard-coded as consumer-only. Other mutations already worked. A separate private-provider acquisition gap and a resource failure in the shared Office serializer appeared once the admission boundary was investigated. These were distinct failures, not evidence that the tunnel, MCP protocol or knowledge architecture needed replacement.

- Recover the existing authentication and authorization mechanisms and their historical security purpose. Evaluate network reachability, authentication, domain binding, operation-specific authorization and actual native tool availability independently. A valid token is not blanket administrative authority; a remote transport is not inherently read-only. Use the already-supported authorization mechanisms with explicit least privilege, negative controls, revocation and exact scope.
- Evaluate private source authorization separately from the MCP caller's grant. Reuse the authoritative provider access mechanism; preserve exact provider identity, revision and byte digest, and distinguish temporary source acquisition from persistent ingest. For reference mode, fail closed if original bytes cannot be verified or reconstructed; do not make private sources public or silently substitute an export, stale cache or another document.
- When the real extractor fails, diagnose the actual processing boundary. Resource bounds and lossless serialization/buffering corrections are not authorization to change parser output, knowledge identity or grouping. Compare actual complete native payloads and canonical digests before and after; treat incomplete/failed subprocess or transport as incomplete, not successful. Verify original document, native emission and writing, and reopened source-backed retrieval as distinct gates.
- Test the exact active runtime following deployment. A new gateway can support a native release without that release being installed. Observe actual runtime identity and grants, not configured expectations; reconcile interrupted operations via native receipts rather than blind replay. Keep production acceptance open if an actual required provider or runtime is inaccessible.

Evidence: [Ladybug 0.6.22 applied lessons](../research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#remote-source-admission-and-private-reference-fidelity-0621--0622-2026-12-01), [immutable native correction](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/ec798621c2503f8fd1d16eaa526fedc584b40bbc), and [runtime evidence](../research/ladybug/MCP-ACCEPTANCE.md#scoped-remote-source-admission--repair-investigation-2026-12-01). Actual native HTTPS admission and scoped denial passed; a privately authorized original Word document completed the established extractor/emitter/writer and reference reconstruction in a separate native instance. The actual deployed gateway remained connected to the older native runtime; direct provider-to-native authentication and production admission remained unverified. This is transferable evaluation guidance, not a prescribed authentication design, new normative requirement, universal performance claim or full certification.

## 2. Observed runtime evidence

Identify implementation and pinned framework revisions, native engine/runtime versions, configuration, machine/storage constraints and exact source revisions. For each test preserve command/public request, input, expected and actual output, timing, status, errors and evidence ID. Preserve actual output (or an immutable reference to it), redact secrets, and label summaries/excerpts. Separate test assertions from observed native results.

Cover installation and startup; admission and native parser fidelity; immediate touch-0 availability; deterministic and controlled intelligence enrichment; lifecycle/freeze and applicable resonance; retrieval and original source; maintenance, diagnosis, repair, verification; reset, rescan, reconstruction; identity; public operation/MCP behavior; applicable conformance and regression tests; independent red-team findings and retests. Native inspection and fault injection are legitimate for implementation verification, not a substitute for the consumer evaluation.

## 3. Real corpus evaluation

Use real authoritative collections with immutable revisions and fixed manifests; synthetic fixtures supplement but do not replace practical use. Choose corpora independently of entities or target engines. For cross-target comparisons use the same source revisions, manifests, selectors, questions and expected answers where feasible.

Install through the documented path, admit through public operations, retrieve during admission if supported, investigate real questions, resolve evidence, test canonical identity, accept qualified discoveries when warranted, exercise applicable lifecycle/resonance, maintain and independently verify, reset/reconstruct, and reopen in a fresh process. Verify MCP separately if exposed. An investigating LLM uses only documented public knowledge operations, not direct database or original source access. An independent evaluator may inspect authoritative source material to establish truth.

Record actual first available, total ingestion and enrichment separately; latency for applicable retrieval methods and deterministic answers; resolution, maintenance, recovery, storage and measured resource use. Include failures, retries, exclusions and coverage. Record both answer correctness and evidence quality, not just tool success.

Use the fixed generic scenarios and five-question blind procedure in [comparative reporting](COMPARATIVE-REPORTING.md). Preserve actual question, operation sequence, returned evidence, answer, expected answer, discrepancy, scoring and improvements.

## 4. Independent red team and disposition

Have an independent reviewer attempt to falsify claimed behavior against the pinned SDF, conformance requirements, actual native behavior and mission. Include negative tests, incomplete admission, stale sources, corrupted derived state, authorization and recovery as applicable. Apply corrections and rerun affected tests. Preserve original failures.

Account for every normative requirement using its original ID. PASS requires execution; FAIL contradicts required behavior; PARTIAL demonstrates only part; UNVERIFIED lacks evidence; BLOCKED identifies a concrete execution blocker; UNSUPPORTED identifies missing capability; NOT APPLICABLE requires a framework-supported reason. Unsupported required behavior is not a pass. Optional profiles and parity claims are assessed only as applicable under the normative contract. A passing regression suite or benchmark is not full conformance.

## 5. Publication

Recheck current authoritative revision without silently changing the tested pin. Confirm actual outputs and corrected regressions; document unsupported/unverified cases. Review concurrent changes, publish only authorized changes and verify commit/worktree. Provide commit and direct report links. The [comparative reporting format](COMPARATIVE-REPORTING.md) is a reporting protocol, not a new certification barrier.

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

## Cross-target operational lesson — readiness, freshness and database identity (2026-12-01)

The Ladybug case separates authenticated transport readiness, execution of real retrieval, exact evidence currency and complete admitted-corpus acceptance. An installer must not equate a truthful partial ranked result containing verified original spans with a failed connection, nor label that result complete coverage. A full fresh audit can be long-running; use the existing operation envelope and same-scope polling rather than cached health or a second writer. A file rename is not a native project-authority rename: path-bound service identity and canonical source authority must remain explicit. See the [actual Ladybug execution evidence](../research/ladybug/MCP-ACCEPTANCE.md#installed-owner-verification-and-source-freshness-2026-12-01) and [operational runbook](../research/ladybug/RUNBOOK.md#slow-status-and-database-naming--operational-acceptance). This is implementation evidence and a cross-target diagnostic lesson, not a change to canonical SDF operation semantics or a conformance certification.
