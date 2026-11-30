# Ladybug — lessons learned and applied

Target-specific report, not a normative framework change. See [comparative results](COMPARATIVE-RESULTS.json) and [real corpus report](REAL-CORPUS-TEST.md).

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
