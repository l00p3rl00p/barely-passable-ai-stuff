# Ladybug JITK — Rust MCP conformance specification

**Owner directive:** Bring the Ladybug MCP and the application logic it executes into conformance with the existing SDF, in Rust. Replace the Python runtime implementation, not merely its transport. This is an implementation correction, not a revision of the SDF.

**Goal:** speed, clarity and low overhead. Preserve actual knowledge and useful capabilities. If speed genuinely conflicts with an SDF requirement, speed takes precedence **after consultation and a decision from the human**. Identify the precise clause and trade-off; never silently weaken the SDF or describe an exception as conformance.

This document records **KNOWN violations and defects; more likely exist.** The complete existing SDF remains authoritative. The implementer owns conformance and no-regression verification; do not introduce a separate checklist, cross-check process or acceptance framework.

## 1. Architecture and authorized scope

- **SDF:** language-, engine- and implementation-agnostic. It defines identity, common records, positions, relations, access methods, lifecycle, interchange and public operations. It does not prescribe Rust, Python or Cypher.
- **Phase 1 — general implementation:** the original general Ladybug application implements the SDF. Every component must satisfy all applicable SDF responsibilities before further specialization.
- **Phase 2 — deliberate specialization:** subsequent Ladybug-specific Cypher, native algorithms and the specialized operational gateway intentionally depart from general implementation portability. They need not transfer to other targets, but must still satisfy the SDF. Preserve successful existing specializations; do not introduce generic translation layers to make them portable.
- **Rust is the authorized implementation direction for this Ladybug MCP/kit runtime.** Convert the substantive Python execution paths behind its public operations, including affected record handling, admission, retrieval, enrichment, maintenance, routing and interchange. No Python runtime dependency or Python subprocess implementing the MCP's operational logic. Reuse the existing Rust extraction and serialization components and native adapter under `languages/rust/` and `research/ladybug/native-adapter/`. Use native LadybugDB and Cypher where appropriate; retain existing engine capabilities. Build/install shell scripts are not the MCP runtime. Do not rewrite the shared SDF, storage engine, unrelated tools or settled components unnecessarily.
- Maintain one logical knowledge record and canonical identity across methods. No parallel knowledge store, duplicate engine, compulsory method pipeline, or new gateway solely to mask an existing defect. Preserve public MCP semantics, authorization and scope boundaries, existing database ownership and integrations.

Authority: [SDF guide](../../SDF/README.md), [Public operations §8](../../contracts/public-operations.md), [MCP contract](../../contracts/mcp-operations.md), [SDF-NATIVE-01][native], [reuse rule][reuse], [authorized replacement directive][replacement]. This directive expressly authorizes replacement of the Python Ladybug MCP runtime; it does not authorize unrelated material replacements. Consult the human only for an actual unresolved material design choice or SDF exception.

## 2. Component maturity

Phase 1 and Phase 2 are binary: **YES** or **NO**. A component has reached Phase 1 when its applicable SDF conformance is established, not merely because it runs. Phase 2 requires a deliberate conforming target specialization. Existing specialized code does not prove Phase 2 maturity.

| Actual implementation component | Phase 1 achieved | Phase 2 achieved |
|---|---|---|
| Universal scanner | NO | N/A — universal |
| Target emitter | NO | NO |
| Target KP writer | NO | NO |
| Target KP enricher | NO | NO |
| Retrieval | NO | NO |
| Target KP maintainer | NO | NO |
| Interchange | NO | NO |
| Operational interface / MCP | NO | NO |

**Recorded review baseline: Phase 1: 0/8 achieved. Phase 2: 0/7 applicable achieved.** This is the disposition of the review at the evidence revision below, not a current live assessment or a claim that every component is broken. Use subsequent verified acceptance results where available. Phase 1 acceptance across all applicable components is the handoff prerequisite for Phase 2. A valid handoff starts Phase 2 immediately; an absent, failed or invalid handoff stops Phase 2. Return the specific deficiency to Phase 1 rather than completing Phase 1 under the Phase 2 assignment. Do not undo working specialized mechanisms to satisfy that sequencing.

### Phase 2 specialization execution review

**Purpose:** improve the existing conforming Ladybug implementation through native capabilities. The [existing SDF checks](../../conformance/README.md#mandatory-checklist-register) remain the acceptance authority. This is an execution checklist for specialization, not a repeat of Phase 1.

- [ ] **Accept the handoff.** Receive the accepted Phase 1 implementation and its existing acceptance result. Check that the handoff applies to the implementation being specialized and that no known unresolved Phase 1 failure prevents starting. If valid, start Phase 2 immediately. If absent, invalid, incomplete or known nonconforming, fail the handoff and stop Phase 2. Report the specific missing or failed prerequisite and recommend a targeted correction to Phase 1. Do not reopen, rerun or complete Phase 1 as part of Phase 2.
- [ ] **Measure.** Record the existing behavior, elapsed time, resource use and applicable token expenditure. Begin measuring the entire specialization and verification effort; reuse comparable baseline measurements where available.
- [ ] **Find the opportunity.** Inspect each applicable component's actual code and native capabilities. Identify generic processing, repeated calls or work that a native operation can improve. Retain working specializations. If no worthwhile change is found, record that result and move on.
- [ ] **Implement the improvement.** Use the relevant native Ladybug operation or Cypher capability in the existing execution path. Reuse existing code and remove only the superseded work. Do not rewrite unrelated components or add portability layers.
- [ ] **Run the changed operation.** Through the intended consumer, compare the actual result and measured cost with the baseline. Verify the existing SDF requirements affected by the change, including relevant dependent operations. Reuse valid results for unaffected checks.
- [ ] **Handle discovered nonconformance.** Identify the exact SDF clause, affected component and observed failure. If the deficiency invalidates the incoming Phase 1 handoff, stop Phase 2 and return the finding and recommended fix to Phase 1. If the specialization introduced the regression, correct the Phase 2 change and retest affected behavior only. If attribution is uncertain, stop the affected acceptance decision and diagnose the changed boundary; do not reopen the entire Phase 1 suite. Preserve valid work. Obtain the human's decision for any genuine SDF exception or unauthorized design change; do not claim conformance for an exception.
- [ ] **Accept the component.** Independently verify the changed behavior, applicable regression results and actual benefit. Record Phase 2 YES or NO with evidence, unresolved issues and measured costs for each applicable component. Universal scanner: N/A. Rust conversion or code presence alone is not Phase 2 evidence.

Phase 2 consumes the accepted output of Phase 1; it does not produce that output. Resume a failed handoff only when a corrected, accepted Phase 1 implementation is handed over. Do not repeat a successful check merely because another phase has begun. Existing required independent verification remains applicable to the changed behavior; reuse valid evidence for unaffected work.

## 3. Required behavior and known violations

Evidence revision: `4c2ea1a533b6d30b2c583c20bceb13e08a73de39` (main, rc5 application). Links below identify the reviewed code and exact SDF clauses, not a runtime version pin. Live client evidence was observed on rc3 on December 8, 2026; rc5 deployment is not established.

### 3.1 Preserve available knowledge at admission — confirmed SDF violation

**SDF:** [First Law §0][first], [Common record fields][fields], [§3.1 entry-point invariance][complete]; UKC-01, 14, 19.

**Code:** [Kit.save][save] and [bulk admission][bulk] clear lexical values and Markdown names for references, losing already recognized navigational inputs.

**Required:** faithfully record available identifying, native structural, positional and applicable access values once, with labels and provenance. All methods expose the same known values and identity. A reference is knowledge, not a null placeholder for a future full-source read. The original remains authoritative; copying every source body is not required. Never invent absent fields.

### 3.2 Get and Resolve are different operations — confirmed SDF violation

**SDF:** [Public operations §8 Get/Resolve][operations], [typed read failures][failures], [Common record §3.1][complete], [MCP Get/Resolve][mcp-read].

**Code:** [Kit.get][get] → [unpack_row][unpack] → [read_observation][read] reconstructs original content; [MCP Get invokes Resolve][mcp-get]. The existing [source-access test][source-test] failed on both baseline and rc5: an inaccessible original prevents returning the admitted record.

**Required:** Get returns recorded knowledge independently of the original. Resolve obtains and verifies selected original evidence when explicitly required. Retain recorded facts and provenance on source-access failure; report unavailable, changed, stale or unknown evidence honestly, separately from record existence or integrity.

### 3.3 Ordinary search must not load the corpus — confirmed SDF violation

**SDF:** [Retrieval §9 answer/navigational boundary][retrieval-intro], [independent methods and deterministic answers][retrieval-methods]; [MCP-07/08/09/10][mcp-check].

**Code:** [default hybrid][hybrid] includes ranked original-content acquisition; [ranked traversal][ranked] and [source reads][acquire] iterate sources; [candidate mode][candidate] is opt-in. Rc5 speeds up original acquisition rather than removing the unnecessary acquisition.

**Required:** ordinary discovery, identity lookup and navigation use the admitted database, including available lexical, structural, graph and vector values. Return the best supported answer or qualified leads. Retrieve selected original evidence only when the task needs it. Explicit original-content ranked search remains a legitimate independent capability, with honest, bounded coverage. No compulsory traversal of all retrieval methods or downloads of originals just to supply navigation.

### 3.4 Graph navigation must use recorded relations — confirmed SDF violation

**SDF:** [Public operations §8 Neighbors][operations], [Retrieval §9 independent operations][retrieval-methods]; UKC-02/06, MCP-07/09.

**Code:** [MCP Neighbors calls Get][neighbors]; [default graph traversal verifies originals][graph] despite the existing [native stored neighbor operation][native-neighbors].

**Required:** read native recorded relations directly, preserving provenance and unresolved leads. Evidence verification is separate when needed. Reuse the existing native graph, not another graph store.

### 3.5 Ordinary counts/lists must not audit unrelated sources — confirmed logic/overhead defect

**SDF:** [Retrieval §9 deterministic answer boundary][retrieval-methods], [public answer operation][operations], [Lifecycle §11 maintenance][maintenance].

**Code:** [answer coverage][answer] calls [admission_coverage][coverage], enumerating and hashing admitted local originals for ordinary counts/lists; remote freshness is treated differently.

**Required:** answer the actual authorized selector from recorded values. Distinguish coverage, count limits and original-source freshness. Do not implicitly audit or retrieve unrelated sources. Never present returned-result count as total matches without evidence.

### 3.6 Capabilities must actually be callable — confirmed operational integration defect

**SDF:** [MCP-02/06/11][mcp-check], [public capabilities][operations].

**Evidence:** live rc3 capabilities advertised semantic/n-gram and candidate verification; the connected search schema omitted these methods and `options.verification`.

**Required:** expose the actual supported native operations and options via the established MCP/gateway; capabilities, callable schemas and guidance must agree. Advertise the actual enrichment call and its use: during long-running sessions, enrich knowledge touched when justified by new evidence or discovery, as the existing lifecycle permits. Do not force an LLM, invent findings or make enrichment a prerequisite for retrieval. Scope and permissions remain intact.

## 4. Source changes and offline behavior

Authority: [Common record §3.1][complete], [Public operations §8][operations], [Lifecycle §11 source changes][relocation]; UKC-10/11/18.

**Missing source does not mean missing knowledge or database corruption.** Ordinary retrieval works against admitted knowledge while disconnected, without promising text that was never retained.

1. **Passage moved, source exists:** use the recorded position/identity to find a candidate; verify the selected current span before claiming current evidence. Do not mislabel a stale canonical ID as current.
2. **Source missing or inaccessible:** retain and return known recorded facts, qualify source availability, and quickly locate alternative admitted knowledge using existing methods. Return a grounded alternative if available.
3. **No alternative found:** retain the known historical/unresolved record and its evidence. Say what cannot be verified; do not fabricate missing text or destroy the original knowledge.

Maintenance reconciles changes independently. Where rebuilding a disposable projection is faster, preserve source registrations, durable accepted discoveries and evidence, resonance and deferrals as required by the existing lifecycle. A deliberate destructive reset is distinct from normal maintenance; missing originals alone are not permission to erase knowledge.

## 5. Remaining performance and operational issues

- **Touch 1 preparation — concern, not established SDF violation:** [Worker.prepare][prepare] reads and reconstructs the whole source, units and grouping before a bounded write batch. The SDF permits whole-source parsing and required grouping ([Lifecycle native admission][admission], [deterministic enrichment][enrichment], [block grouping][grouping]). Avoid redundant reconstruction, duplicated native hierarchy and unnecessary blocking. Preserve immediate Touch 0 retrieval. Grouping itself is not proven responsible for CPU or hangs; do not remove useful grouping on that assumption.
- **Status/maintenance responsiveness — reported unresolved:** status and source listing previously stalled on a disposable server after rebuild/restart. [Lifecycle maintenance][maintenance] and [MCP status][mcp-status] require accurate independently callable status. Make service availability, progress, source accessibility and actual integrity distinct. No established current corruption or proven root cause.

- **Gateway lifecycle coupling — reported upgrade defect:** During the rc5 upgrade, the Handar listener was released while the database lock and managed service remained held; the operator reports that stopping Agent Gateway is now needed for the upgrade to proceed. The exact outstanding request or worker is not established. The [ordinary installation runbook](RUNBOOK.md#ordinary-internal-mcp-upgrade-and-tool-refresh) establishes independent transport and managed owner lifecycles. The [native shutdown path](mcp_seam.py#L1835-L1866) drains workers and jobs before checkpointing. **Required:** an ordinary Ladybug upgrade must succeed with Agent Gateway still running. Stop accepting work at the Ladybug owner boundary, safely finish or cancel outstanding operations, release the owner and database lock, and allow the existing gateway/client to reconnect after restart. Preserve authorized access and committed data; do not require the operator to stop an independent gateway or kill unrelated processes. Verify the cause rather than assuming gateway ownership of the lock.

## 6. Preserve the rc5 corrections

PRs #15–19 were consolidated and merged as [rc5](https://github.com/l00p3rl00p/barely-passable-ai-stuff/pull/18). Preserve the actual fixes, not the old Python architecture:

- Staged rebuild retains accepted discoveries, learned use and deferrals; missing sources cannot publish a destructive partial rebuild.
- Grouped audit and stable native observations reduce false corruption reports; maintain correct failure tags and independent read access.
- Path-word crowding correction, qualified previous-compatible profiles during migration, consistent ranking/fusion and explicit coverage. Do not invalidate all usable compatible profiles simply for migration.
- Bounded remote acquisition, exact pagination/continuation, routing and database identity safeguards.
- Local root binding and scoped directory scans, with collision and escape checks.

The prior isolated review found 52/53 non-live suites passing versus 44/45 on baseline; the same Get/source-access failure remained, and three live tests were skipped. Neither that merge nor this document establishes full SDF conformance or live readiness. PR #9 clarified authorized reuse/replacement; it did not change runtime behavior.

## 7. Deliverable

Implement the Rust Ladybug MCP and its affected application runtime on a branch from current main. Bring all applicable components to Phase 1 SDF conformance; retain the valid existing specializations and capabilities. Correct the known issues above and any other actual SDF violations found during implementation. Use the existing SDF conformance contracts/fixtures and regression coverage; no substitute checklist or invented acceptance levels. Preserve existing knowledge, operations, client compatibility and database semantics. Submit a pull request against main stating actual changes, remaining violations or human decisions, and real verification results. No live installation, database reset or deployment as part of the PR.

[native]: https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/4c2ea1a533b6d30b2c583c20bceb13e08a73de39/knowledge-positions/docs/authority-and-evidence.md#L23-L29
[reuse]: https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/4c2ea1a533b6d30b2c583c20bceb13e08a73de39/knowledge-positions/conformance/requirements.md#L43-L55
[replacement]: https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/4c2ea1a533b6d30b2c583c20bceb13e08a73de39/knowledge-positions/SDF/IMPLEMENTATION-VERIFICATION-AND-LESSONS.md#L141-L153
[manifest]: https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/4c2ea1a533b6d30b2c583c20bceb13e08a73de39/knowledge-positions/research/ladybug/implementation.json
[first]: https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/4c2ea1a533b6d30b2c583c20bceb13e08a73de39/knowledge-positions/contracts/first-law.md#L9-L21
[fields]: https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/4c2ea1a533b6d30b2c583c20bceb13e08a73de39/knowledge-positions/contracts/common-record.md#L21-L27
[complete]: https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/4c2ea1a533b6d30b2c583c20bceb13e08a73de39/knowledge-positions/contracts/common-record.md#L35-L41
[save]: https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/4c2ea1a533b6d30b2c583c20bceb13e08a73de39/knowledge-positions/research/ladybug/jitk_ladybug.py#L476-L482
[bulk]: https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/4c2ea1a533b6d30b2c583c20bceb13e08a73de39/knowledge-positions/research/ladybug/jitk_ladybug.py#L666-L675
[operations]: https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/4c2ea1a533b6d30b2c583c20bceb13e08a73de39/knowledge-positions/contracts/public-operations.md#L33-L39
[failures]: https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/4c2ea1a533b6d30b2c583c20bceb13e08a73de39/knowledge-positions/contracts/public-operations.md#L46-L48
[mcp-read]: https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/4c2ea1a533b6d30b2c583c20bceb13e08a73de39/knowledge-positions/contracts/mcp-operations.md#L33-L35
[get]: https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/4c2ea1a533b6d30b2c583c20bceb13e08a73de39/knowledge-positions/research/ladybug/jitk_ladybug.py#L451-L454
[unpack]: https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/4c2ea1a533b6d30b2c583c20bceb13e08a73de39/knowledge-positions/research/ladybug/jitk_ladybug.py#L378-L409
[read]: https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/4c2ea1a533b6d30b2c583c20bceb13e08a73de39/knowledge-positions/research/ladybug/jitk_ladybug.py#L566-L578
[mcp-get]: https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/4c2ea1a533b6d30b2c583c20bceb13e08a73de39/knowledge-positions/research/ladybug/mcp_seam.py#L1379-L1381
[source-test]: https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/4c2ea1a533b6d30b2c583c20bceb13e08a73de39/knowledge-positions/research/ladybug/tests/test_source_access.py#L114-L125
[retrieval-intro]: https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/4c2ea1a533b6d30b2c583c20bceb13e08a73de39/knowledge-positions/methods/retrieval.md#L7-L13
[retrieval-methods]: https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/4c2ea1a533b6d30b2c583c20bceb13e08a73de39/knowledge-positions/methods/retrieval.md#L29-L43
[mcp-check]: https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/4c2ea1a533b6d30b2c583c20bceb13e08a73de39/knowledge-positions/conformance/mcp-operational-checklist.md#L7-L18
[hybrid]: https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/4c2ea1a533b6d30b2c583c20bceb13e08a73de39/knowledge-positions/research/ladybug/retrieval.py#L24
[ranked]: https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/4c2ea1a533b6d30b2c583c20bceb13e08a73de39/knowledge-positions/research/ladybug/retrieval.py#L163-L183
[acquire]: https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/4c2ea1a533b6d30b2c583c20bceb13e08a73de39/knowledge-positions/research/ladybug/retrieval.py#L220-L239
[candidate]: https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/4c2ea1a533b6d30b2c583c20bceb13e08a73de39/knowledge-positions/research/ladybug/retrieval.py#L347-L361
[neighbors]: https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/4c2ea1a533b6d30b2c583c20bceb13e08a73de39/knowledge-positions/research/ladybug/mcp_seam.py#L1387-L1393
[graph]: https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/4c2ea1a533b6d30b2c583c20bceb13e08a73de39/knowledge-positions/research/ladybug/retrieval.py#L33-L51
[native-neighbors]: https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/4c2ea1a533b6d30b2c583c20bceb13e08a73de39/knowledge-positions/research/ladybug/jitk_ladybug.py#L1313-L1320
[maintenance]: https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/4c2ea1a533b6d30b2c583c20bceb13e08a73de39/knowledge-positions/core/lifecycle.md#L112-L120
[answer]: https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/4c2ea1a533b6d30b2c583c20bceb13e08a73de39/knowledge-positions/research/ladybug/mcp_seam.py#L1394-L1412
[coverage]: https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/4c2ea1a533b6d30b2c583c20bceb13e08a73de39/knowledge-positions/research/ladybug/jitk_ladybug.py#L1413-L1429
[relocation]: https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/4c2ea1a533b6d30b2c583c20bceb13e08a73de39/knowledge-positions/core/lifecycle.md#L124-L134
[prepare]: https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/4c2ea1a533b6d30b2c583c20bceb13e08a73de39/knowledge-positions/research/ladybug/deterministic_enrichment.py#L202-L217
[admission]: https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/4c2ea1a533b6d30b2c583c20bceb13e08a73de39/knowledge-positions/core/lifecycle.md#L25-L30
[enrichment]: https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/4c2ea1a533b6d30b2c583c20bceb13e08a73de39/knowledge-positions/core/lifecycle.md#L58-L70
[grouping]: https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/4c2ea1a533b6d30b2c583c20bceb13e08a73de39/knowledge-positions/core/lifecycle.md#L98-L102
[mcp-status]: https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/4c2ea1a533b6d30b2c583c20bceb13e08a73de39/knowledge-positions/contracts/mcp-operations.md#L23
