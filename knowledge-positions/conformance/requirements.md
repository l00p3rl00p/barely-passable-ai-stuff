---
type: MarkdownDocument
title: "10. Mandatory conformance suite: no claims without execution"
---
## 10. Mandatory conformance suite: no claims without execution

[SDF guide](../SDF/README.md) · [Cookbook](../docs/implementer-guide.md) · [Known verification gaps](sdf-independent-review.md)

Every applicable checklist in the [mandatory register](README.md#mandatory-checklist-register) MUST be executed and reported; required unverified or failed checks block acceptance.

Implementations MUST publish a language-neutral fixture runner and real, inspectable outputs. Fixture input includes raw source bytes, source identity/version, parser observations, native attributes and observed edges. Output includes canonical ID input bytes/hash, logical records, relation lists, vector space, exact resolved source bytes and OKF-compatible representation fidelity verification.

| Test | Required behavior |
|---|---|
| **UKC-01 SAME ITEM** | Enter through a title/literal name, native structural selector, observed graph link, or available vector result for the same unit. Every path resolves **one exact canonical ID and the same known shared values** without converting one method's representation to another. |
| **UKC-02 TREE IS GRAPH** | Real parsed parent, child and sibling order are immediately traversable as observed edges. No invented semantic edges. |
| **UKC-03 LITERAL PRESERVATION** | Arbitrary native fields, Unicode, punctuation, source bytes and source hierarchy are preserved unchanged through admission, KP writing, reading and OKF-compatible representation. |

Every Knowledge Position MUST be constructed as an OKF v0.3-compatible logical record from inception, at KP Writer admission (Touch 0). Construct the recognized OKF fields and existing x-ukc extension directly, retaining Location, Relation, Proximity and Resonance and all unmapped native information (Other). No intermediate incompatible KP, subsequent KP-to-OKF translation stage, or mandatory Markdown/YAML physical storage is permitted. Native serialization and database storage preserve this logical record. Validate the first written record and readback against the pinned OKF representation and original native values; maintenance expands the same record without losing fields.
| **UKC-04 HONEST UNKNOWN** | Missing vector, missing title and unknown relation/location remain explicitly unknown; no defaults invented as facts. |
| **UKC-05 IMMEDIATE INGEST** | Admit without any LLM/encoder/network dependency; source/graph/lexical access works before vectors are computed. |
| **UKC-06 KNOWN EDGE** | A real input link or named relation is queryable immediately, with original direction, type and provenance. |
| **UKC-07 ENRICHMENT DELTA** | A verified later relation adds only the evidence-backed relation, leaves source/native fields intact and is idempotent. |
| **UKC-08 VECTOR PROFILE** | A single implementation rejects mismatched declared vector profiles and deterministically reproduces its own declared encoder output on identical input. When cross-language implementations are available, equivalent profiles must produce equivalent vectors; cross-language parity itself is assessed under UKC-12. |
| **UKC-09 IMPERFECT LEAD** | A candidate with no direct answer leads via neighbor and source location to precise evidence; this is an end-to-end investigation test. |
| **UKC-10 SOURCE CHANGED** | Changed source bytes refuse stale exact reads while preserving prior evidence and versions. |
| **UKC-11 RECONSTRUCTION** | Recreate graph/lexical/vector projections from original sources and accepted discovery records; no re-reasoning of previous discoveries. |
| **UKC-12 CROSS-LANGUAGE** | Independent language implementations consume identical fixtures and agree on IDs, fields, observed edges, source bytes and encoder-specific vectors. |
| **UKC-13 ACCESS** | Knowing a private locator does not grant read access; current authorization controls resolution. |
| **UKC-14 SOURCE AGNOSTIC** | Code plus an HTML, Markdown, prose or conversation source preserve their actual values in the same common-record contract, accessible by applicable methods without fabricated universal AST or separate position records. |
| **UKC-16 PARSER AND ON-TOUCH ENRICHMENT** | Admit Woburn fixture through unchanged generic CommonMark parser: full text/AST survives, but postal code and coordinates are not individually labeled. Touch the same record for a location task and run a separately declared location-aware parser or evidence-grounded LLM enricher: append the recognized existing location facts and any justified relationships to **that same ID**; do not rewrite original text, require full-corpus enrichment, or imply the original parser extracted those fields. A native location parser may capture the same fields immediately. Repeat enrichment without duplication. |
| **UKC-17 GENERAL SOURCE EXAMPLES** | Run the seven-source reference characterization against actual language-native parsers and its recorded bytes: code, two webpages, cookbook, chapter, CSV, opaque binary. All seven preserve one source identity, exact source position, observed containment/links and available lexical proximity input; queries select from the same records, with zero mandatory model calls or vector generation. |
| **UKC-18 COLD CONTEXT AND RECOVERY** | Hold sources and accepted findings constant, clear all derived indexes, reconstruct, ask an evidence-backed question twice in independent cold runs; verify useful evidence/identity recovery without asserting word-for-word answer identity. Then show an on-touch qualified discovery changes future knowledge while untouched sources and records remain unchanged. |
| **UKC-19 NATIVE PARSER FIDELITY** | For each declared fixture, record the **actual returned parser tokens/events/AST/rows**, the exact parser and version, source bytes/hash and coordinate system. Verify native fields and original bytes survive common-record mapping. Distinguish raw parser output from filesystem metadata, adapter extraction and on-touch enrichment. In particular: CommonMark chapter link is an inline child; HTMLParser is an event stream; CSV cells are strings; opaque binary needs no content parser. |
| **UKC-20 FIELD CROSSWALK AND GRAPH READINESS** | For each reader, compare real native parser fields to a declared versioned x-ukc crosswalk; preserve fields not directly searchable; verify source-vs-parser provenance and original coordinate units. Exercise twelve graph algorithms on source-backed topology using their mathematically correct detached views; record valid empty/no-path/cycle/not-applicable outcomes without fabricating edges or weights. Repeat against new-language implementation using the same fixture. |
| **UKC-15 ORIGINAL PROOFS** | Re-execute real OpenKC lossless translation/observed-edge proof and GPS source navigation replay, recording what was actually tested. |

For core certification, UKC-08 requires a declared and tested deterministic vector profile; vectors remain optional at ordinary admission and must not block non-vector retrieval.

**Single-language core certification requires UKC-01 through UKC-08, UKC-10, UKC-11, UKC-13, UKC-14, UKC-19 and UKC-20, tested against that implementation and the shared fixtures.** A second language implementation is not a precondition for single-language certification. Only advertise capabilities actually implemented and tested. UKC-09 and UKC-15 are required end-to-end demonstration evidence; do not substitute a mocked trace for the original recorded experiments. **UKC-12 is required to claim parity between two language implementations.** If the conformance fixtures/runner do not yet exist, this spec is a defined contract, **not a claim of certified SDK completion**.

Maintain portable actual fixtures, expected IDs, encoded hash input bytes, original blobs, expected relations, encoder outputs and test reports under a shared **conformance/** directory. A future language must run the same fixtures rather than invent new “equivalent” ones. No pinning of a specific language implementation is required.

### Invalid implementations, regardless of apparent usefulness

A claimed UKC SDK **fails** when:
- It maintains separate AST, graph and vector *interpretations* with unrelated IDs.
- It needs an LLM to turn already supplied parent/child/links into observed graph edges.
- It loses source-native values during “conversion.”
- It invents relationships from title similarity or embeddings and presents them as observed.
- It cannot trace a candidate through the same ID and relation to the original source.
- It forces embedding or corpus-wide enrichment before indexing a source.
- It aliases incompatible vector algorithms under the same space name.
- It requires all source types to become synthetic Python AST.
- It uses only a disposable graph store for hard-won prior discoveries.
- It passes an example but cannot pass the common conformance contract.
- It materially replaces, duplicates or bypasses a component designated as shared or settled in the approved architecture without explicit authorization. Routine fixes within authorized scope and independent implementation of components designated for that purpose remain permitted ([reuse rule](../SDF/IMPLEMENTATION-VERIFICATION-AND-LESSONS.md#non-negotiable-implementation-rule--reuse-settled-code-authorize-replacement)).


### Lifecycle and native-boundary checks for the updated SDF

Apply the existing IDs, not a replacement numbering scheme. For UKC-05 and UKC-19, verify native preservation and writer touch 0 with bounded queries, including malformed streams and oversized inputs. For UKC-02 and UKC-07, verify supplied native edges remain available, required block grouping reuses or improves native hierarchy with evidence, preserves original observations, and reports unsupported/not-applicable cases and later qualified deltas are idempotent. Verify touch 3 freezes the payload and reads do not consume the budget. For UKC-03 verify native input-to-written/read-back fidelity and the pinned OKF representation in the common-record contract; for UKC-10 and UKC-11 verify source-change rejection and recovery. Record the legacy reference-library behavior separately where it differs; do not claim an unexecuted transition passes.

Use separate fixtures for supplied parent/child edges immediately queryable at touch 0 and ungrouped Start/End observations whose supported derived block edges appear only at touch 1. Verify original events and evidence persist in both. Also exercise native already-grouped input and a justified additional grouping without replacing the original topology.

### Evolution and optional resonance conformance

Extend existing UKC-05/07/10/11/16 cases with the following native-kit assertions, using actual storage and the declared logical hash/ownership crosswalk:

- Repeat touch-0 admission; no duplicate identity, enrichment, resonance increment or overwrite of accepted discoveries.
- Apply a justified deterministic touch-1 delta, then repeat; no additional touch or write when unchanged. Preserve original native outputs and previously accepted intelligence.
- Verify touch-0 records are retrievable through available methods (and optional resonance callable) while background work on other records is incomplete. Exercise the shared enrichment-write boundary with target/version, delta and evidence; include the Evolution profile's discovery, critical insight and investigation categories, human-readable explanation and resolvable references, distinguish open questions from accepted facts, and verify author/source and prior accepted content remain intact; unauthorized direct consumer writes, stale/duplicate/unqualified requests, failed commits and retry must not bypass or double-increment the budget.
- At touches 2/3 (one opportunistic intelligence phase), admit distinct evidenced discoveries only; reject unsupported candidates, preserve unaffected records, freeze payload at three. Reads, no-op assessment, derived index maintenance and resonance must not advance the budget. Exercising eligible deltas in a conformance fixture does not impose an enrichment target in normal use; zero intelligence contributions is a valid outcome.
- Change one authoritative section; assess only affected evidence and preserve valid unaffected discoveries. Simulate a failed write only by exercising an actual native failure; verify no successful baseline or touch advance. Reconcile uncertain outcomes before retry. Verify machine-only and resonance-only writes do not wake their own enrichment.
- Rebuild disposable projections using unchanged source bytes and accepted discovery records; preserve identity/evidence and test stale source resolution rejection.

For deterministic enrichment and native maintenance, record the tested target capability, actual native operation or deliberate gap implementation, and expected/observed results under the existing IDs. In particular:

- UKC-02/07: native group traversal and evidence-backed relations, no duplicate topology when native structure suffices; additive grouping and no accepted-content rewrite. Repeat identical input and verify no native mutation or touch advance.
- UKC-02/07/08/10/16/18 (navigable enrichment): use two sources A and B. Verify canonical IDs across native access methods and honest unsupported cases. Accept a substantive finding for A after a deterministic delta or no-op; verify immediate native finding/link visibility, exactly one intelligence contribution and affected deterministic refresh without another touch. Retrieve it alongside untouched B without copying into B or fabricating an asserted relation. Rebuild the finding and qualified edges from retained evidence. Independently diagnose a deliberately missing expected edge or access value using actual native state and source-supported expected results; do not repair a mere fuzzy lead or legitimate orphan.
- UKC-08/16: compatible deterministic proximity and other supported access values from authoritative plus accepted-machine knowledge, with declared profile and input digest; unsupported/unknown values remain honest. Verify zero generative LLM calls.
- UKC-05/07/10/11/19 (source change and deterministic access): test a real changed source, an unchanged touched source, a partial/failed scan and an unchanged logical unit whose source version/coordinates change. Verify canonical ID/evidence, current-projection replacement or supersession, no-op equivalent access and verified replay/rebinding of retained findings; unresolved evidence must not become current. Where change events are used, test source versus projection event provenance and duplicate/coalesced signals; derived/operational-only changes must not self-trigger. A rule/encoder version change must affect only dependent access. Verify whole-source rescan is the default for the known write scope and admission is available before background processing completes. Only benchmark an incremental alternative if the kit explicitly elects to implement it; no runtime cost decision, universal watchdog or two stored hashes.
- UKC-05/07/10 (evolution profile): separate source/author and accepted-machine inputs, canonical logical digest, operational-state exclusion and independently successful assessment baselines. Test isolated changes and native concurrency/write failure. Do not confuse a native payload fingerprint with the logical knowledge gate.
- UKC-10/11/20: read-only native integrity/currency audit, then explicit scoped repair or rebuild of known derived state; preserve accepted knowledge and evidence, reject stale source resolution, keep touches unchanged. Test complete reset/reconstruction where advertised, retaining durable originals and accepted discoveries independently.
- UKC-02/07/10/11/20 (graph health): check actual native integrity, link/backlink or equivalent directed-reference consistency, unresolved evidence and connectivity as applicable; verify a native repair independently against source evidence or actual record/edge state. Do not treat a legitimate orphan as a defect. Test read-only audit, authorized unambiguous repair and no mutation of unrelated knowledge. Independently call graph/target status (including maintenance health) before and after a real change, verifying the live checks rerun and report current health/diagnosis without writes; an explicit operation-ID poll must not start another audit. Demonstrate a selected retrieval/enrichment scope can succeed without pre-enriching the rest of the admitted corpus.
- Record native capabilities used and limitations honestly; a generic example, dry-run-only grouping audit or mock backend does not establish target conformance. See [runtime example](../examples/native-lifecycle/README.md).

For optional resonance claims run the numerical fixture in [Resonance](../docs/resonance.md), with real persisted counts, independent retrieval and activation, no-op admission, invalid observations, independent reset and no self-reinforcement. Compare demonstrated profile results across languages only when both implementations have actually executed the fixture. These checks extend UKC/1; they do not create a new version or claim certification of untested native kits. Record pass, fail, blocked or unsupported per behavior.

### Framework identity verification

For SDF 1.1.0 and later, verify the [framework identity contract](../contracts/public-operations.md#framework-implementation-identity) independently of UKC record certification. Inspect each distributed component declaration and compare runtime capabilities and status with the actual installed implementation, pinned specification revision and destination. Exercise tool discovery and verify operation names/semantics against the shared catalog, including explicitly unsupported operations and native extensions. Confirm separately deployed scopes cannot be confused, and that an unknown or mismatched version does not silently claim compatibility. Verify reported evidence and requirement IDs against actual executions; untested behavior remains unverified. Report this check separately as SDF-ID-01; a native kit is not SDF-conformant if its identity or common operation semantics fail this check. This does not renumber UKC/1 tests or alter persisted records.

### MCP interface conformance

For SDF 1.2.0 and later, SDF-MCP-01 verifies the entire [public MCP contract](../contracts/mcp-operations.md). Discover actual tools and compare canonical names, required and optional common JSON fields/types, output envelope, operation availability, authorization and typed failures against the contract. Exercise supported calls against real native state, optional unsupported calls or declared absence, read-only behavior, scope isolation, reset confirmation and idempotent retries. Verify that native extensions are separately declared and cannot redefine canonical calls. Test the same common requests across independently available targets when feasible; report missing targets as unverified, not equivalent. No protocol-only or mock result proves native conformance.

### Deterministic answer conformance (SDF 1.3.0)

Apply UKC-05, UKC-09 and UKC-18 plus SDF-MCP-01 when exposed through MCP. On actual admitted source data, before background enrichment finishes, execute the public answer operation for a known count, record lookup, original span and observed neighbors as applicable. Use a corpus larger than the ordinary search limit; independently verify the exact count against the complete authorized selector, not the first page. Test zero matches, unsupported methods, incomplete coverage, source version changes and wrong-scope access. Verify answer values and evidence/lead identities agree with the corresponding primitives and no source/native write, touch or resonance increment occurs. No generative model is needed; do not require natural-language interpretation. If a target cannot demonstrate a required behavior, record fail, blocked or unsupported, not a pass.

### Native Capability Preservation (SDF-NATIVE-01)

Mandatory for every SDF implementation and each applicable native component boundary, independent of target, language, MCP or selected optional profile. Verify the [normative Native Capability Preservation rule](../docs/authority-and-evidence.md#10-native-capability-preservation-sdf-native-01).

- [ ] Inventory the actual native components, exact versions/configuration, relevant supported capabilities and native limitations; compare them with the behavior exposed by the implementation. Review actual dispatch, allowlists, explicit limits, validation, queues, transport and wrappers wherever applicable. Identify gaps and distinguish native limitations from implementation restrictions.

- [ ] Review Phase 1 implementation choices against ordinary native storage and computational capabilities. Where an applicable native facility fulfills the required behavior, use it; identify and remove unnecessary generic substitutes or artificial restrictions introduced for portability. Demonstrate equivalent required behavior, canonical identity and evidence through the actual implementation path. Distinguish justified complementary algorithms and genuine capability gaps from redundant substitutes. Do not require deeper target-specific performance optimization for Phase 1 acceptance, defer necessary correctness or ordinary native use to Phase 2, or remove existing useful native specializations. Phase 2 optimization remains subject to the same SDF contracts.

- [ ] Where independent knowledge domains are applicable, verify the required scope and independent lifecycle using the target's own ordinary native boundary (for example separate database files or native graph scopes), not another target's physical layout. Demonstrate that operations on one domain do not unintentionally affect another and that actual authorization and required recovery semantics hold. Demonstrate creation, independent maintenance and removal of a knowledge domain through the target's native mechanism, without affecting other domains or destroying authoritative sources or independently retained durable knowledge. Do not treat different native execution as optimization or require replacing an established conforming computational component solely for performance in Phase 1.
- [ ] Demonstrate supported native behavior through both the real native mechanism and the real implementation path using representative cases, including cases outside convenience defaults or implementation-maintained lists. Where available, exercise native capability discovery/detection. Relevant examples include valid content with unfamiliar/misleading file extensions, native read/write concurrency, bulk ingestion, retrieval/algorithm combinations and result continuation; select cases appropriate to the actual component, not a prescribed technology stack.
- [ ] For every additional implementation-imposed restriction on relevant native capability, record the actual purpose, scope, governing contract or measured operational constraint, why the control is proportionate, the chosen native/implementation mechanism, and its evidence. Demonstrate that a less restrictive valid alternative was considered where it matters. Preserve required security, authorization, integrity, compatibility and resource protection.
- [ ] Execute permitted and prohibited boundary cases and genuine unsupported inputs/operations. Verify valid native capabilities remain usable, restrictions fail honestly without unauthorized effects, and supported alternatives/continuations preserve evidence, scope, identity and lifecycle. Record exact reproducible commands/fixtures and observed outcomes; no documentation-only, mock or uncompiled pass.
- [ ] Record findings and corrections with before/after behavior, source/component revision and retest. Mark each required gap fail, blocked or unverified until adequate actual execution demonstrates compliance. Optional unrelated native features need not be exposed; account for genuine non-applicability. A single arbitrary suppression of relevant supported native behavior blocks SDF-NATIVE-01 acceptance.

Maintain ordinary good software and application engineering practices, including routine operational hygiene and regression prevention, without weakening or regressing SDF requirements. Such practices need not each be enumerated as separate framework requirements.

Use the implementation's existing capability matrix and evidence reports; no second registry, runtime metadata field, operation, or architecture is required. Prior verified evidence may be reused only when it applies to the exact tested components/configuration and the new requirement. This gate does not retroactively certify previously released implementations.

### Work Event Emission (SDF-MEASURE-01)

Mandatory for every SDF implementation from Phase 1, so that every later phase has a comparable baseline. Work produces information: these facts are emitted by the execution itself, through the implementation's existing operational log. No second store, report or reporting step is required. Measurement and analysis happen afterward, from the emitted events.

Implementations MUST emit each work event as an [OpenTelemetry span](https://opentelemetry.io/docs/specs/otel/trace/api/#span) through the existing instrumentation path. Use the span name and start/end timestamps for the operation and interval. Make the start observable through existing instrumentation when work begins, correlated with the eventual end by trace/span identity; a completed-span export alone cannot expose unfinished work. Preserve missing ends as unknown/open, including interrupted operations; never synthesize an end. Where a retrieval is also a tool call, record both roles on the same span or link the nested spans and attribute each cost once. Carry the remaining minimum fields as attributes or linked event data. Preserve trace and span identities across export and identify retries separately. Record the work outcome explicitly because span status alone cannot distinguish acceptance from rework. Use identifiers instead of source contents or credentials.

Native telemetry transport and export may use OpenTelemetry formats. If observations become knowledge assets, their knowledge interchange MUST follow the [pinned OKF representation](../contracts/common-record.md). No external collector or knowledge export is required.

**Event:** one bounded unit of execution. At minimum: each tool call, each knowledge retrieval, each test run, each session start and resume, and each work-item acceptance or rejection.

**Minimum fields per event:**

| Field | Meaning |
|---|---|
| Start time | UTC timestamp when the event began |
| End time | UTC timestamp when it ended; unknown/open until observed |
| Event kind | Tool call, retrieval, test, session start, resume, or work-item decision |
| Work item | Identifier of the unit of work the event serves |
| Work type | Label naming the kind of work, so comparable work can be compared |
| Outcome | Accepted, rejected, rework, failed or unknown. An event's outcome is not the work item's outcome; only a work-item decision event sets that |
| Cost | Tokens and calls where applicable; unknown if unavailable, never zero |
| Human intervention | Whether a human had to act for the event to complete |
| Retrieved knowledge | For retrievals, the returned knowledge identities |

**Derived, not emitted:** duration, overlap, lead time, active time (the union of event intervals, so overlapping events count once), wait time (gaps between events, including time the human was away), flow efficiency, throughput, first-pass yield, rework rate, cost per accepted unit, work in progress and intervention rate.

- [ ] MEASURE-01 Execute a real unit of work through the intended consumer. *(Verify: compare the actual run with the emitted OpenTelemetry spans. Every required event has its own span and all minimum fields in the existing operational log. If observations are written as knowledge assets, validate a sample against the pinned OKF version.)*
- [ ] MEASURE-02 Interrupt and resume the work. *(Verify: the resume emits its own event, and wait time is derivable from the gap.)*
- [ ] MEASURE-03 Make a cost unavailable. *(Verify: the event shows cost as unknown, not zero.)*
- [ ] MEASURE-04 Run two overlapping events. *(Verify: derived active time counts the overlap once and cost is not double counted.)*
- [ ] MEASURE-05 Derive lead time, active time, wait time and cost per accepted unit from the emitted events alone. *(Verify: values reproduced from the log without the implementer's account.)*
- [ ] MEASURE-06 Inspect the write paths. *(Verify: no separate timing file or auxiliary store, per OR-09.)*

Comparison across phases or planning increments (PIs) uses events with the same work type. An improvement claim needs a comparable earlier baseline; without one, record the claim as unverified. A measured difference shows a performance difference; it does not by itself establish that retrieved knowledge caused it.

### Operational sustainability (SDF-OPS-01)

Every implementation MUST demonstrate sustained operation within a declared workload. Before testing, record representative data sizes, concurrency, resource limits, latency and recovery criteria, and the intended consumer. Use the existing work events and native diagnostics. Report actual measurements, failures and coverage. A successful small example alone cannot establish acceptance at a larger scale. Apply the register’s evidence rule for any capability outside the component’s role. Record unsupported requirements and failed tests explicitly.

- [ ] OPS-01 Repeat cold and warm retrievals with a representative corpus and an individual source larger than a typical processing batch. Verify bounded resource use, time to first verified evidence and source completeness against the declared criteria. Report incomplete coverage explicitly.
- [ ] OPS-02 Exercise retrieval during ingestion and maintenance. Verify that supported work progresses, or that documented serialization and backpressure are visible and bounded. Confirm completed changes remain consistent.
- [ ] OPS-03 Induce a controlled resource or persistence failure in an isolated test. Verify an explicit failure, safe handling of pending writes, recovery within the declared bound and correct subsequent reads. Reconcile uncertain writes before retry. Confirm that acknowledged changes survive and retries introduce no duplicate effects. Check that unrelated authorized domains remain usable and unchanged where multiple domains are supported.
- [ ] OPS-04 Run a domain-wide request through the intended consumer. Verify discovery, retrieval, ranking where supported, and resolution to original evidence through the implementation’s declared operations. Check that the correct usable evidence is returned and resolve it against its original source; verify the selected domain. For a query with known source-backed evidence, PASS only when the correct answer or its usable supporting KPs appear in the actual consumer-visible results. Placement at rank 3, 5 or 10 is not a failure; record rank only as a diagnostic or when explicitly requested. For standard combined retrieval, verify at least four distinct complementary algorithms executed successfully and their results were combined with canonical identities and distinct evidence preserved. Record each algorithm, the returned evidence and any coverage limits; fewer than four successful executions fails standard-profile conformance. Verify direct or explicitly selected methods independently. Record retries and limitations. Client-side enumeration of individual documents cannot demonstrate domain-wide retrieval.

### Development reconciliation (SDF-RECON-01)

For a reconciliation of competing implementations, verify the actual branch/revision differences against applicable SDF requirements and recovered research, engineering decisions, prior evidence and lessons. Account for each useful compatible capability and established improvement from both sides; record its retention, equivalent realization or evidence-backed reason for supersession. Preserve intellectual discoveries and applicable evidence even when their implementation is discarded. When an implementation is off track, correct its direction against the governing architecture rather than optimizing the wrong outcome. Identify genuine engineering innovations, retain or reuse compatible mechanisms and tests at their proper boundary, and record exact code/evidence and disposition for each useful improvement. Do not preserve an incorrect feature merely because its implementation is technically sophisticated or tested. Distinguish demonstrated regression, intentional trade-off and unverified behavior. Match affected capabilities to builder evidence and run applicable existing checks when execution is required for acceptance. A conflict-free merge or minimum conformance alone is not proof of preservation. This is a development-process check, not an additional runtime feature. See [normative reconciliation](../docs/authority-and-evidence.md#10a-development-reconciliation-and-cumulative-intellectual-growth-sdf-recon-01).

### Whole-framework acceptance checklist

- [ ] Apply UKC-03 and UKC-11 at their distinct boundaries and the existing SDF-ARCH-01 and SDF-MCP-02 checks: native fidelity, ordinary reconstruction, source-only JSONL inventory and selective ordinary ingestion; no canonical KP export/import or projection restoration. Verify applicable shared Access and native domain lifecycle; preserve ordinary engineering hygiene. For reconciliation, apply SDF-RECON-01 to useful innovations without retaining incorrect architecture.

Use the normative contracts, not example fidelity or implementation labels, as the acceptance authority. Account for each applicable requirement ID and each of the following mission areas with actual execution evidence, including failures and justified non-applicability:

- Sustained operation, isolation and recovery under representative load (SDF-OPS-01).
- Work event emission from the start of Phase 1, so later phases have a comparable baseline (SDF-MEASURE-01).
- Framework identity and exact SDF/record/profile revision; roles and actual conformance (SDF-ID-01).
- Native Capability Preservation at every applicable implementation boundary, justified restrictions and actual execution evidence (SDF-NATIVE-01).
- Native parser and emitter preservation, immediate touch-0 KP, same identity through usable methods, no compulsory LLM (UKC-01–06, 14, 19, 20).
- Native deterministic access/grouping, controlled on-demand evidence-backed discoveries, immediate visibility, touch cap/freeze, independent optional resonance (UKC-07, 08, 16, 18 and lifecycle/profile checks).
- Native health plus independent verification, diagnosis and repair, fresh status, whole-source rescan, isolated reset and recovery from durable evidence (UKC-10, 11, 20).
- Deterministic answers plus evidence-backed investigation, current original-source authorization and portability (UKC-03, 05, 09, 10, 13, 18).
- All 27 canonical MCP operations accounted for, shared schemas, outcomes, scoped authorization, native extensions and configuration (SDF-MCP-01).
- Native implementation specification, one operational entry point/status/log, no unnecessary alternate store, representative performance, native regression evidence and independent review. No certification solely from protocol tests or examples.

For execution of the existing identity, recovery, retrieval and operational checks across targets, use the [installation/corpus/retrieval/agent-use evidence guidance](../SDF/IMPLEMENTATION-VERIFICATION-AND-LESSONS.md#cross-target-lesson-verify-the-actual-installation-corpus-retrieval-and-agent-use-separately). A connected transport or readable database does not by itself demonstrate current source-backed retrieval.

### Maintain compliance on every write

The [common-record minimum](../contracts/common-record.md) and the pinned OKF interchange version are ongoing requirements, not a one-time certification. Every writer and enricher MUST maintain the applicable logical record requirements on each write; every OKF-compatible knowledge representation MUST satisfy the pinned OKF version and producer extension. Validate storage independently from interchange and do not require YAML storage. Verify with the existing requirement IDs and target tests, reconcile input and output, and surface incomplete writes and compliance failures explicitly.

Before changing either the UKC/OKF version pin or a writer/enricher output shape, record the proposed change, compatibility consequences and verification in the existing change/handoff record. Do not silently change the identity tuple or migrate persisted records. Run applicable fixtures and report failures before claiming the revised implementation complies.

### SDF 1.4.0 additional mandatory checks

Execute [SDF-ARCH-01](single-source-checklist.md) and [SDF-MCP-02](mcp-operational-checklist.md) where applicable. No primitive MCP acceptance; no automatic lexical discovery fallback.

### SDF 1.5.0 mandatory installation acceptance

Execute [SDF-INSTALL-01](install-update-checklist.md) for every distributed kit. Routine compatible updates replace runtime files and skills, not the database.


### SDF 1.6.x evolving knowledge acceptance

Execute MCP-13 and MCP-14 in the [operational MCP checklist](mcp-operational-checklist.md#evolving-knowledge-and-continuation-sdf-160) where applicable; library-only targets exercise equivalent public retrieval/continuation and deterministic composition. Preserve source evidence, UKC/1 identity and lifecycle. New capability tests do not replace prior acceptance gates. Apply the 1.6.1 MCP-14 clarification to actual evidence and knowledge gain; do not certify intelligence from count/overlap arithmetic alone.

### Boundary verification practice

For multi-stage realization, trace a known source-backed attribute through actual implementation boundaries and read back the result. A controlled input is permitted; simulated downstream behavior is not proof. Repair the first broken boundary and repeat. Reuse existing native instrumentation for diagnostic events and observed execution times; derive intervals from observed events. Retain tests according to required architectural outcomes, not historical implementation parity. Distinguish verified boundary evidence from untested end-to-end acceptance; a successful serialization check alone does not prove delivery.

### SDF JITK application and repeatability checkpoints

Execute applicable checks against the actual target, not merely schema declarations, example code or successful commands. Automatic-integration checks apply to kits claiming that integration; report unsupported capabilities explicitly, not as passes. These supplement existing UKC-11/18 and native preservation checks. Record source versions, accepted discoveries, scope, prompts, method versions, native configuration, hardware, cold/warm conditions and actual evidence. Use comparable usefulness and fidelity, not a universal numerical threshold.

| ID | Checkpoint | Required evidence |
|---|---|---|
| JITK-APP-01 | Native readiness | Official capability/configuration examination and actual schema test: activate supported missing access after Touch 0 without redesign, duplicate identity or re-extraction of unchanged inputs. |
| JITK-APP-02 | Fast faithful admission | Fresh selected projection; verify original evidence, first acknowledged usable KP and full intake; measure time, throughput, bytes, memory, commits and zero required LLM calls. No enrichment barrier. |
| JITK-APP-03 | Automatic pre-knowledge | Submit a human prompt through the actual integration; capture the automatically delivered, explicitly supporting context packet before deliberate search; verify evidence, identity, authorization and useful associations, not a fabricated answer. |
| JITK-APP-04 | Neighborhood and composition | Test known-item and conceptual prompts, resonance where enabled, fuzzy/vector/structural/graph entry and scoped lexical refinement as supported; compare with corpus-wide lexical-first baseline, candidate counts, relevance and latency. Verify continuation and distinct method contributions; no silent lexical fallback. |
| JITK-APP-05 | Demand activation | Observe actual encounter selecting useful missing deterministic access without separate human/LLM enrichment request; verify native result and authorized write boundary, no optional-work barrier, no manufactured semantic findings or use; verify first-time Touch 1 work is owned by the authorized enricher, not Refresh. |
| JITK-APP-06 | Untouched control | Keep a declared unaccessed scope; verify no unnecessary first-time enrichment there; distinguish native integrity maintenance. Measure storage and work avoided. |
| JITK-APP-07 | Repeated access | Repeat comparable encounters; verify valid results reused, no unnecessary rewrites or touch increments, measure cold/warm latency and useful evidence. Distinguish persistent derived reuse from runtime cache warming; report absent or negative improvement. |
| JITK-APP-08 | Working knowledge | Where supported, combine native and external/transient computation over acquired canonical records, preserve evidence and distinct associations, avoid redundant reads and unauthorized cross-domain access; no second persistent graph required. |
| JITK-APP-09 | Scoped change | Change a declared source or method input; verify affected dependencies refreshed, unaffected work retained, stale evidence rejected, no invented touch or resonance. |
| JITK-APP-10 | Authorized clean reconstruction | Verify originals and accepted discoveries outside destruction scope; explicitly reset selected disposable projection and declared derived state, retain or explicitly reset independent resonance; reconstruct through same admission path without restoring old derived DB or re-reasoning accepted findings. |
| JITK-APP-11 | Repeatability | Repeat APP-02–07 after reconstruction with controlled inputs and conditions; compare identity/evidence/usefulness, admission and first/repeated access costs, and regained efficiency. Report discrepancies and whether comparable performance was demonstrated; no exact prose or wall-time equality requirement. |

For each checkpoint report PASS/FAIL/UNSUPPORTED/NOT RUN, observed versus expected, evidence locator, actual elapsed operation time separately from compilation/startup/infrastructure overhead (state unmeasured explicitly), resource costs and unresolved defects. A documentation update is not runtime acceptance. Do not claim a speedup without measured comparable results. A missing or unjustified mandatory outcome cannot be marked complete.
