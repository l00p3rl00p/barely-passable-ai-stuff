# Comparative implementation reporting

**Status:** non-normative companion to [implementation verification](IMPLEMENTATION-VERIFICATION-AND-LESSONS.md). The SDF defines the required behavior, not identical internal implementations. Use stable scenario IDs and field names; do not force native parity or make a benchmark a certification requirement.

## A. Implementation profile

| Attribute | Result |
|---|---|
| Implementation name/version/commit | |
| Framework ID/version/exact revision | |
| Native engine/runtime versions | |
| OS, CPU architecture/cores, available RAM | |
| Engine memory configuration, storage type | |
| Installation time, required/optional external services | |

## B. Native capability matrix

| Capability | Native mechanism | Responsibility (native/implementation/hybrid) | Status | Evidence ID |
|---|---|---|---|---|
| Record storage | | | | |
| Structural / lexical / graph / vector retrieval (separate rows) | | | | |
| Deterministic grouping / relationships | | | | |
| Health / transactions / concurrency / persistence | | | | |
| Native physical maintenance / reclamation / index health | | | | |
| Independent logical knowledge health | | | | |
| Reconstruction / resonance / portability | | | | |

## C. Corpus profile and manifest

| Corpus | Revision | Tracked/eligible/excluded sources | Source bytes | File types | Admitted/failed | Coverage | Native observations | Touch-0 positions | Observed relationships |
|---|---|---|---|---|---|---|---|---|---|

Publish fixed, nested 1/10/100/full manifests (path, source hash, bytes, revision) before comparative runs, with documented deterministic selection and exclusion rules. Do not pad smaller corpora. Native position counts can legitimately differ with mapping; never treat position counts as source counts. Record actual coverage and exclusions. Any real corpus is suitable; no specific entity, repository, language or target is required.

## D. Ingestion

| Test | Source count | First retrievable (s) | Total ingestion (s) | Positions | Failures | LLM calls | Evidence ID |
|---|---:|---:|---:|---:|---:|---:|---|
| ING-01 | 1 | | | | | | |
| ING-02 | 10 | | | | | | |
| ING-03 | 100 | | | | | | |
| ING-04 | Full corpus | | | | | | |
| ING-05 | Second full corpus, if selected | | | | | | |
| ING-06 | Unchanged rescan | | | | | | |
| ING-07 | Modified source rescan | | | | | | |
| ING-08 | Retrieval during ingestion | | | | | | |

First availability requires an actual public retrieval, not an internal timestamp. Separate total completion, background work and failed/retry passes; disclose timing boundary and concurrency.

## E. Standard retrieval scenarios (entity-independent)

| ID | Scenario | Expected evaluation |
|---|---|---|
| RET-01 | Locate a named concept or definition | Exact evidence |
| RET-02 | Enumerate a documented finite set | Correct completeness |
| RET-03 | Locate a unit and its parent/children | Structural retrieval |
| RET-04 | Discover related knowledge | Observed evidence versus leads |
| RET-05 | Locate a named source unit | Exact identity |
| RET-06 | Investigate a behavior or assertion | Multi-source evidence |
| RET-07 | Test a relationship or claim | Evidence-backed reasoning |
| RET-08 | Find supporting or contradicting material | Source-to-evidence navigation |
| RET-09 | Count distinct matches under a defined selector | Exact count and coverage |
| RET-10 | Search for a predeclared absent identifier | Honest empty result |
| RET-11 | Repeat count before admission completes | Honest unknown/partial |
| RET-12 | Resolve one unit by applicable methods | Canonical identity |

The evaluator selects concrete corpus-specific instances before testing. Specify selectors, scope, granularity and semantics; distinguish occurrences, files and logical positions. If units differ across targets, compare common observable semantics rather than demand identical native counts. Do not manufacture a scenario unsupported by the corpus.

| ID | Question/selector | Correctness | Source resolution | Coverage | Positions examined | Latency (ms) | Reasoning required | Evidence ID |
|---|---|---|---|---|---:|---:|---|---|

## F. Five additional blind, randomly selected questions

1. An independent LLM/evaluator uses the authoritative pinned corpus, not target outputs. Record the eligible sampling frame, predeclared seed and PRNG/selection procedure. Sample five source units or scenario strata without replacement; document exclusions before sampling. Select a meaningful answerable question from each sampled unit, including varied reasoning/evidence requirements where possible. Do not redraw because a target struggles.
2. Before any target query, seal the exact questions and an answer key containing expected facts, acceptable alternatives, source paths/spans and completeness criteria. Record a hash/commit of the sealed key. Reuse the same five questions and expected answers for every target in the comparison.
3. The investigating LLM receives questions only, not the answer key or sampled source paths unless part of the question. Use public knowledge operations only. Preserve every query, returned lead/result, evidence and final answer; do not bypass missing retrieval with original source or direct database.
4. Reveal the key only after answers are recorded. Independently grade factual correctness, original-source evidence and coverage/uncertainty. Score each dimension 0 (incorrect/missing), 1 (partial), 2 (complete/accurate); report raw scores and rationale separately. Unsupported or blocked cases remain explicit; an honest unknown may score well for uncertainty but not for correctness. No target runtime LLM dependency is implied.
5. Preserve failures; if corrections are applied, report before/after runs separately. A five-question sample is practical evidence, not statistical proof of general quality.

| ID | Question | Expected answer | JITK-supported answer | Correctness /2 | Evidence /2 | Coverage /2 | Evidence ID | Discrepancy |
|---|---|---|---|---:|---:|---:|---|---|
| BLIND-01 | | | | | | | | |
| BLIND-02 | | | | | | | | |
| BLIND-03 | | | | | | | | |
| BLIND-04 | | | | | | | | |
| BLIND-05 | | | | | | | | |

## G. Lifecycle

| ID | Scenario | Expected | Actual | Status | Evidence ID |
|---|---|---|---|---|---|
| LIFE-01 | Initial admission | Touch 0 retrievable | | | |
| LIFE-02 | Deterministic enrichment | No required LLM | | | |
| LIFE-03 | Qualified discovery | Evidence-backed acceptance | | | |
| LIFE-04 | Discovery retrieval | Immediate availability | | | |
| LIFE-05 | Invalid discovery | Defined rejection | | | |
| LIFE-06 | Repeated enrichment | Idempotence/touch rules | | | |
| LIFE-07 | Frozen knowledge | Freeze enforced | | | |
| LIFE-08 | Resonance activation | Applicable profile | | | |
| LIFE-09 | Resonance reinforcement | Controlled reinforcement | | | |
| LIFE-10 | Resonance reset | Applicable reset boundary | | | |

## H. Maintenance and recovery

| ID | Scenario | Expected | Actual | Duration (s) | Status | Evidence ID |
|---|---|---|---|---:|---|---|
| REC-01 | Clean graph | Accurate health | | | | |
| REC-02 | Missing derived edge | Detected | | | | |
| REC-03 | Missing vector | Detected if applicable | | | | |
| REC-04 | Corrupt derived record | Detected | | | | |
| REC-05 | Authorized repair | Repair or explicit failure | | | | |
| REC-06 | Independent post-repair verify | Actual health | | | | |
| REC-07 | Changed source | Reconciled | | | | |
| REC-08 | Deleted source | Reconciled | | | | |
| REC-09 | Knowledge reset | Durable discoveries preserved | | | | |
| REC-10 | Enrichment reset | Correct boundary | | | | |
| REC-11 | Full reset | Authorized correct boundary | | | | |
| REC-12 | Reconstruction | Durable inputs rebuilt | | | | |
| REC-13 | Fresh process reopen | Persistent availability | | | | |
| REC-14 | Interrupted ingestion | Honest recovery/coverage | | | | |

Use disposable projections for destructive/fault-injection tests. Never destroy authoritative sources.

## I. Performance

| Metric | Corpus | Observed value | Unit | Sample count | Evidence ID |
|---|---|---:|---|---:|---|
| First knowledge / total ingestion | | | s | | |
| Source / position throughput | | | /s | | |
| Cold retrieval / warm median / warm p95 | | | ms | | |
| Structural / lexical / graph / vector / deterministic answer | | | ms | | |
| Original-source resolution | | | ms | | |
| Maintenance / independent verification / reconstruction | | | s | | |
| Original source bytes (fixed manifest) | | | bytes | | |
| Database footprint before native maintenance | | | bytes | | |
| Database footprint after native maintenance | | | bytes | | |
| Storage amplification after native maintenance | | | ratio | | |
| Peak RSS | | | bytes | | |
| Compulsory LLM calls | | | count | | |

For short repeatable operations target one fresh-process call (not necessarily cold OS cache) and 20 warm calls using identical requests. Preserve raw samples, median, nearest-rank p95 (n=20 is descriptive), timing boundary and environment. For expensive operations report individual runs. Report unmeasured as null, not zero. Do not rank unlike environments without qualification.

### Native maintenance and storage comparability

Record the native maintenance mechanism, mode (automatic/manual), policy and scope, operation receipts, duration, status, and independent logical health/retrieval checks before and after. Measure an isolated equivalent corpus projection with the same declared retention and index policy; include the database, necessary indexes, WAL/sidecars and retained versions consistently. Disclose separately temporary artifacts, shared branches, unrelated fixtures, caches, and apparent versus allocated bytes. Do not attribute a shared cluster's footprint to a single corpus or compare it to an isolated database.

| Corpus/scope | Source bytes | Pre-maintenance database bytes | Native mechanism/policy | Post-maintenance database bytes | Reclaimed bytes | Post-maintenance amplification | Health verified | Evidence ID |
|---|---:|---:|---|---:|---:|---:|---|---|

Reclaimed bytes = pre-maintenance minus post-maintenance bytes (negative if growth occurred); amplification = post-maintenance footprint / admitted original source bytes. Report null when unavailable, incomparable, or the denominator is zero; do not estimate a missing measurement. When no manual action is needed, verify the engine's native automatic maintenance and measure its settled state. Record a clean reconstruction separately if used to distinguish live-record representation overhead from retained history. Do not require shrinkage as a universal pass criterion.

In machine-readable `performance`, use the metric names in the preceding table, bytes or ratio units, corpus revision, scope, measurement basis (apparent/allocated), native maintenance status/policy and evidence references. Preserve before/after logical integrity checks under `recovery_tests` as supplemental evidence, without changing the normative scenario IDs. The [native maintenance lesson](IMPLEMENTATION-VERIFICATION-AND-LESSONS.md#cross-target-lesson-native-storage-maintenance-is-part-of-graph-health) lists illustrative native mechanisms.

## J. Evidence sample (illustrative, not execution)

    Evidence ID: ING-01-E01
    Test: Single-source admission
    Framework revision: [immutable revision]
    Source revision: [immutable revision]
    Public operation: [actual target operation]
    Input: [actual request]
    Expected: Source admitted and retrievable at touch 0
    Actual output: [actual output or immutable reference]
    Duration seconds: [measured]
    Result: [status]

## K. Lessons and conformance

| Lesson ID | Observation | Root cause | Correction applied | Before | After | Verification evidence | Applicability | Remaining limitation |
|---|---|---|---|---|---|---|---|---|

| Requirement ID | Requirement | Applicability | Expected behavior | Observed behavior | Initial status | Final status | Evidence ID |
|---|---|---|---|---|---|---|---|

Use actual normative IDs and statuses defined in the companion guide. Optional/privileged scope and parity claims are evaluated as applicable. Do not remove failed requirements.

| MCP operation | Implemented | Input verified | Output verified | Authorization verified | Failure verified | Native execution verified | Final status | Evidence ID |
|---|---|---|---|---|---|---|---|---|

Account for all canonical operations of the pinned version, explicitly separate native extensions. Presence is not execution.

## L. Machine-readable results

`COMPARATIVE-RESULTS.json` shared top-level fields:

```json
{
  "implementation": {}, "framework": {}, "environment": {},
  "corpora": [], "native_capabilities": [], "ingestion_tests": [],
  "retrieval_tests": [], "blind_questions": [], "lifecycle_tests": [],
  "recovery_tests": [], "performance": [], "conformance": [],
  "mcp_operations": [], "lessons": [], "evidence": [], "red_team_findings": []
}
```

Each applicable test record includes ID, corpus revision, expected, observed, status, measurements with units, and evidence references. Use null for unknown/unmeasured; zero only when observed. Preserve raw output and additional target-specific fields without redefining shared meanings. JSON must parse and agree with human reports.

Illustrative comparison layout (not results):

| Metric | Target A | Target B |
|---|---:|---:|
| Eligible sources admitted | — | — |
| First retrievable (s) | — | — |
| Total ingestion (s) | — | — |
| Original source bytes | — | — |
| Database bytes before native maintenance | — | — |
| Database bytes after native maintenance | — | — |
| Post-maintenance storage amplification | — | — |
| Blind correctness /10 | — | — |
| Blind evidence /10 | — | — |
| Blind coverage /10 | — | — |

Dashes mean not supplied, not failure. Comparable evidence, not identical machinery, is the objective.
