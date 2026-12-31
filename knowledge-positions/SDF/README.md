---
type: MarkdownDocument
title: "Knowledge Positions — Software Development Framework (SDF)"
---
# Knowledge Positions — Software Development Framework (SDF)

## Document authority — the three entry points (owner decision, 2026-12-30)

- **SDF: What must be true.** This entry point and its linked normative contracts, requirements and conformance register define the required outcomes, architecture and acceptance obligations. Update these when the owner changes a requirement; do not treat implementation details, handovers, research or experiments as new requirements.
- **[Roadmap: What remains to be done.](../ROADMAP.md)** Own the active backlog, priorities, defects, deferred work, status and completion evidence. Detailed linked registers are sections of that backlog, not independent task lists.
- **[Runbook: How to operate, build, install and verify it.](../RUNBOOK.md)** Own current operational procedures, including linked release and storage-specific procedures. Verify that the procedure applies to the selected revision, installation and provider rather than treating old examples as current instructions.

Preserve all original wording, historical evidence, source references, measured results, decisions and dispositions. Move or link material to its appropriate authority without discarding it; distinguish current instructions from historical checkpoints. Handoffs point to these three entry points and record the session's observations; do not create a competing permanent specification, backlog or operating procedure. Existing detailed contracts, registers, runbook chapters and evidence remain at their established paths. This organizational decision changes no SDF requirement, release authorization, or acceptance status.


[Knowledge Positions home](../README.md)

[Shared glossary](../README.md#shared-glossary) · [Acceptance register](../conformance/README.md#mandatory-checklist-register)

## Architecture at a glance — when JITK becomes operational

**Source discovery (human, host or LLM) → Universal Access → Universal Scanner (Parse) → Neuron Connector (Emit selected knowledge and required OKF metadata) → KP Writer (Construct and Write, Touch 0) → knowledge available for use.**

Universal Access is the source-facing capability preceding parsing: open, navigate, enumerate, read, stream or seek the authoritative resource through its natural access interface. Discovery may use intelligence to identify or recover a source; once identified, access and parsing can proceed deterministically. Parse against the accessible original or its ordinary transient viewer/reader representation rather than requiring a separately retained source replica. Preserve source identity and resolvable native positions. Access can continue on demand during parsing and resolution. Reuse established native access libraries before building new ones; Apache Arrow Object Store (Rust), HTTP clients, browser DOM, PDF viewers and native application/database interfaces are examples, not prescribed dependencies. This is explanatory source-access guidance under existing native capability and source authority rules, not an additional ingestion function, retention requirement or framework version change. See [Universal Access](../contracts/native-ingestion.md#universal-access--source-facing-boundary).

The emitter faithfully exposes selected native knowledge and required metadata, preserving the evidence necessary for complete positions. The KP Writer constructs OKF-compatible Knowledge Positions from the collective emitted results, in memory or through lossless streaming/batching, then writes them using native storage. All selected knowledge and required OKF metadata must survive in the common representation; excluded parser values go to diagnostics per the [2026-12-29 decision](../contracts/native-ingestion.md#architectural-decision--2026-12-29-select-knowledge-before-okf); no mandatory intermediate native write, duplicate persistence or parallel writes of the same information. Independent sources may progress concurrently through the same logical path; native publication uses the destination's efficient supported operations. See [concurrent source processing](../contracts/native-ingestion.md#concurrent-source-processing). Each acknowledged Touch-0 admission is immediately usable. The KP Enricher and KP Maintainer are independent downstream responsibilities, never prerequisites for retrieval. No whole-corpus completion or LLM inference is required. Missing access values remain honest; optional resonance starts empty.


**One JITK Capture path (Touch 0).** Access, Parse, Emit and KP construction use the same shared path and common record for every destination. The destination switch selects the native persistence/configuration boundary of Touch 0 (Ladybug, OmniGraph, or another implementation); it must not change what is emitted or construct a different KP. JITK's own implementation aims to realize every applicable JITK capability. Other implementations may use their existing storage and schema or add an isolated compatible schema: explicitly identify any unsupported storage, position, vector, custody or operation and its effect on functionality. Do not silently discard values or redefine the common contract to fit the destination. See the [native-ingestion contract](../contracts/native-ingestion.md#knowledge-positions-boundary) and [current Rust Capture implementation](../languages/rust/capture/README.md).

### JITK Capture — architectural naming decision (2026-12-29)

**Capture** is the common source-to-knowledge outcome, whether the source is referenced or ingested. **JITK Capture** coordinates the existing independently callable Access → Parse → Emit → Write responsibilities. It is not another extractor, a separate ingestion path, a per-storage implementation, or an additional production owner. The four responsibilities remain distinct and reusable. Reference and ingestion retain the same KPs and differ only in the storage location of native parsed information.

The Rust Capture application is `jitk-capture` (`languages/rust/capture/`, with `capture.env` for its settings). The former application name is retired, not an alias or a second application. The extractor/parser remains a constituent capability. Write is the single shared implementation in [`knowledge-writer`](../languages/rust/knowledge-writer/README.md), with storage-specific settings and native storage MCPs. Read remains a separate logical capability; the current Capture executable also exposes the existing `read-mcp` command. Packaging does not introduce an additional architectural responsibility. This is a naming and ownership clarification, not a new implementation or a claim of runtime acceptance.

### Architectural responsibility owners

The seven logical production owners are:

| Owner | Responsibility |
|---|---|
| Universal Access | Execute authorized source acquisition within the selected scope: open, enumerate, navigate where supported, read and stream. |
| Parse (Universal Scanner) | Faithfully observe native source information using the applicable parser. |
| Emit (Neuron Connector) | Losslessly expose complete supplied native observations to the KP Writer; no compulsory intermediate persistence. |
| Write (KP Writer) | Construct and admit source-backed canonical KPs at Touch 0, publish acknowledged source/version state, and own the controlled record-write boundary. |
| Deterministic enrichment (Touch 1) | Add missing useful, evidence-backed deterministic access values and relationships without overwriting supplied information. |
| Intelligence/semantic enrichment (optional Touch 2/3) | Qualify and submit useful discoveries from actual intellectual work through the controlled write boundary; not a mandatory batch or stage of admission. |
| Maintenance | Detect and reconcile source currency, supersession, tombstoning, cascading dependency staleness/invalidation, derived access integrity, authorized repair and cleanup. |

**Retrieval is a read/computation operation over available knowledge and native capabilities, not an eighth production owner. Lifecycle is the shared state/evolution contract governing the seven owners, not a separate owner.** Maintenance owns lifecycle reconciliation; the writer owns admission and controlled record commits. Retrieval respects the existing lifecycle state without taking ownership of lifecycle mutation. These are logical responsibilities, not required separate processes, services or storage engines. No enrichment or maintenance prerequisite may delay availability of acknowledged Touch-0 knowledge.

For automatic JITK integrations, the human prompt triggers supporting pre-knowledge retrieval; the encounter can independently activate authorized, useful missing deterministic computation. Initial delivery is not blocked on optional work. See [retrieval](../methods/retrieval.md#automatic-pre-knowledge-versus-deliberate-investigation), [lifecycle](../core/lifecycle.md#application-lifecycle-and-reconstruction-readiness--normative-clarification) and [acceptance checkpoints](../conformance/requirements.md#sdf-jitk-application-and-repeatability-checkpoints). This is application of the existing responsibilities, not an additional ingestion stage.

### Separation of work: JITK and the storage

There is one Touch 1, one Touch 2/3 and one maintenance contract. None of them belongs to a storage: there is no Ladybug, OmniGraph, ClickHouse or Postgres Touch 1. There is just-in-time knowledge, and there is a storage that executes.

| JITK's work, the same for every storage | The storage's work, its own |
|---|---|
| Which knowledge is current, missing, outdated or written by an old rule | How values are stored, indexed and searched |
| The rules and values of each touch, their versions and evidence | Running the statements it is given, inside its own engine and transactions |
| What maintenance has to achieve, and checking that it did | Its own upkeep: compact, index, clean up, checkpoint, integrity, repair |

1. **General first, then specific.** In [Phase 1](#implementation-phases) every touch and maintenance duty is defined once, as shared code or as a recipe in a general query language (SQL, Cypher). It MUST NOT name a storage product or depend on a function or table that only one product has. Specialization for a product is Phase 2 work and never changes the general definition.
2. **One way across.** JITK reaches a storage only through that storage's own MCP, configured by settings. JITK's shared code contains no storage driver, product name or product statement.
3. **When that MCP does not expose something the storage can do,** supply a companion MCP with only the missing pieces. It lives in that storage's own folder, is installed separately, and calls the storage's supported interface (server API, command line or library) instead of reimplementing it. It contains nothing of JITK, and does not repeat what the storage's MCP already offers. Destructive operations keep their explicit authorization.
4. **What the separation buys.** When a storage is updated, replaced or switched off, nothing in JITK changes. At most its settings or its companion MCP need a small correction, and usually not even that. When the storage's own MCP gains the missing operation, point the settings to it and remove the companion.
5. **When the storage itself cannot do something,** report it as unavailable. Do not rebuild a storage engine's function in JITK.

**Check:** search the shared code for product names, drivers and product statements, and state what was searched; it must find none. Then update or switch off one storage and show that the others, and JITK itself, still work.

### Reference versus ingestion — choosing custody

**Identity and resolution:** KP identity, original source identity/version, native observation identity (where implemented), and source position have distinct responsibilities. A Native ID resolves the associated native observation and retained information when ingested; it is not the KP's own ID. Reference resolves the original or referenced location. Ingestion resolves the JITK-designated stored location. Do not substitute a KP ID for a native lookup key or require retained payload for reference. Fix resolution failures toward these responsibilities rather than merely satisfying a missing-ID error. Existing identifiers and native access mechanisms should be reused; no additional identifier or table is mandated.

**Architectural decision — 2026-12-27: Native custody and retrieval.** Native exists to provide the JITK-designated stored retrieval location for ingested information. Reference retrieves from the original or referenced location; ingestion retrieves from the JITK-designated stored location. The same KPs point to the same relevant parts of the original source, with unchanged identity, provenance and coordinates. Only the retrieval location differs. Native is a logical custody role, not a mandated table, format, second write or physical medium: memory, disk, graph, database or other supported storage are valid. Use existing native capabilities and avoid duplicating information. Both modes are human-selectable features without a framework preference or volume restriction. For example, reference an operational PostgreSQL, Ladybug or wiki graph; ingest stable documentation for repeated fast access or offline local LLM computation. These are examples, not defaults. This decision confirms the historical intent of Native by explicit human authority; see the [older OmniGraph writer](https://github.com/l00p3rl00p/quatrus-scratchpad/blob/303f74cc43849dd194f1c8ebf30429339386732a/jitk/rust-scanner/omnigraph-writer/src/kp.rs) and [schema](https://github.com/l00p3rl00p/quatrus-scratchpad/blob/303f74cc43849dd194f1c8ebf30429339386732a/experiments/omnigraph-installation/schema.pg) for supporting historical evidence.

**<ins><ins>Reference: retrieve from the original or referenced location. Ingestion: retrieve from the JITK-designated stored location. Only the retrieval location differs.</ins></ins>**

The Knowledge Positions in both modes point to the same relevant parts of the original source and remain identical, including original identity, provenance and coordinates. JITK may store the ingested information in memory, on disk, in a graph, a database or any other supported storage mechanism. Retrieve it from wherever JITK designates it as stored; exploit efficient native access and search where available. Custody must not alter KP construction, representation or the retrieval outcome.

Both modes serve the same Knowledge Positions model and consumer outcomes. Reference means access without requiring a retained source replica; ingestion means retaining native information under the applicable storage and retention policy. Choose by preservation intent, offline needs, source availability, fidelity and measured resource cost, not file extension or domain alone. A domain may contain both modes. Reference does not waive native-ingestion fidelity when native ingestion is selected, and neither mode guarantees byte-exact reconstruction unless that capability is established.

**Analogy (not a requirement):** a 3 MB presentation returns as a 120 MB presentation after nine pictures and other additions. If the goal is to find and use its knowledge while the authoritative presentation remains accessible, reference may be preferable to retaining its large media payload. If offline access, preservation or reconstruction matters, ingestion may be preferable. A manuscript may merit ingestion while external SDK documentation or temporary work research may merit reference. A disposable domain can be removed in either mode, subject to authorized retention boundaries.

The benefits are reciprocal operating trade-offs: reference avoids unnecessary duplication and bulk acquisition, preserves source locality and can reuse existing knowledge; ingestion trades retained storage and acquisition cost for independent availability, offline operation, preservation and potentially lower repeated-access latency. Ownership alone is not a reason to ingest. An already accessible local file may be referenced locally. Neither mode requires loading an entire large source into RAM: use supported native selective access, streaming or bounded reads, including local SSD access. Distinguish source location, retained custody, working memory and knowledge representation.

**Additional analogies (not requirements):** reference an owned Google Drive document during connected work, or ingest it for independent offline use on an airplane. Reference a 10 GB video or geospatial dataset to avoid duplicating its payload, or ingest it when local availability and repeated access justify the storage cost. These examples do not assert implemented media or geospatial parser support. Reference another database, including another JITK instance, through supported native access to existing canonical knowledge rather than duplicating KPs unnecessarily; cross-database capabilities and identity preservation must be established for the actual implementation. The size of a source does not determine the size of its useful knowledge representation.

**Human preference and temporary investigation:** reference and ingestion are equally legitimate choices. Humans may establish preferences and override them for individual sources or domains, or delegate a choice to intelligence using advertised capabilities and trade-offs. No dedicated recommendation engine or mandatory UI is implied.

**Analogy (not a requirement):** an enterprise provisions a temporary investigation domain over distributed security logs, using suitable native storage and compute (for example, object storage and database services). It references authoritative logs, creates usable KPs, and repeatedly combines deterministic access and computation with intelligence-directed investigation. Original logs remain unchanged. Before releasing temporary resources, preserve accepted findings and the relevant canonical knowledge identities, source authority, versions, coordinates and evidence needed for later resolution. Retain actual evidence where required for independent reproducibility, source-loss protection or applicable investigation retention obligations. Ensure preserved references do not depend solely on deleted temporary indexes. Release disposable projections and working resources within authorized scope without deleting original sources or required evidence. This illustrates a temporary knowledge capability, not a prescribed deployment topology or a claim of benchmark superiority.

Compare the actual modes using time to first usable Touch 0, admission throughput, retained bytes (including KP metadata, indexes and enrichment), peak working memory, source transfer bytes, cold/warm retrieval latency, offline coverage, source-loss behavior and reconstruction fidelity where required. Measure rather than assume that reference is always faster or smaller; both modes incur knowledge representation costs, and reference may require later source access. No fixed ratio or universal mode preference is prescribed. Preserve source identity, version and evidence; unavailable referenced content must remain explicitly unavailable, not be fabricated or silently substituted.


See [native ingestion](../contracts/native-ingestion.md), [architecture](../docs/jitk-architecture-and-ingestion.md), and [operational readiness](../core/lifecycle.md).

## Rule 1 — every checklist is mandatory

All normative SDF requirements and every applicable checklist MUST be executed and accounted for. The [mandatory checklist register](../conformance/README.md#mandatory-checklist-register) is the single starting point for acceptance. A conditional check requires documented evidence of non-applicability; failure, blocked or unverified required checks are no-go. Do not certify by selective testing or by reading only one document. New requirements must have acceptance checks; if a relevant checklist is missing, add it before claiming completion.

### Creating checklists and conformance tests

A checklist is the executable verification expression of its governing requirements, not a second specification or an architectural design. Derive each applicable check from the authoritative requirement and intended behavior. Write checks that can be executed against the actual implementation, with observable expected results and evidence sufficient for an independent acceptance decision. Define the measurement boundary before execution; measure the checks and the complete journey, including the cost of verification itself, where relevant to the requirement. Reuse existing checks and tests before introducing new ones. Add or change a check when a requirement, uncovered behavior or demonstrated regression warrants it, not merely because a new implementation or research idea exists.

Use the [checklist and test authoring guidance](../conformance/README.md#creating-checklists-and-executable-tests). Mandatory checks belong in the existing register; non-normative application reviews are explicitly scoped and do not create universal implementation obligations.

### Implementation phases

**Phase 1 — general implementation:** implement the applicable SDF requirements and establish acceptance through the existing conformance checks. Emit work events per SDF-MEASURE-01 from the first session, because later phases can only show improvement against a captured baseline.

**Phase 2 — native specialization:** pick up the accepted Phase 1 implementation and improve it using relevant native capabilities while maintaining SDF conformance. Apply the [general Phase 2 implementation checklist](../conformance/phase-2-specialization-checklist.md). Do not rerun Phase 1; fix any actual missing or defective prerequisite, retest affected behavior and continue. The phases are target-, language- and engine-independent. Target-specific choices belong to the implementation, not the framework checklist.

**Phase 3 — applying intelligence and orchestration:** apply knowledge and intelligence to real work through the intended consumer. Reuse the applicable Phase 1 and Phase 2 checks in the [register](../conformance/README.md#mandatory-checklist-register). Record evidence of the work and its accepted outcome. The [application guidance](TOKEN-NOMICS-OF-AGENTIC-ORCHESTRATION.md#application-verification-guidance-phase-3) illustrates how to collect evidence. Phase 3 adds no separate checklist or release gate. Orchestration supports all three phases.

## Rule 2 — Native Capability Preservation

An implementation MUST NOT impose arbitrary restrictions on the capabilities of its underlying native components. Discover what the native component can do; expose and use that capability where relevant. Retain justified security, integrity and resource safeguards; document and verify any additional restriction. This is a whole-framework obligation, not a parser-specific rule. See the [normative rule](../docs/authority-and-evidence.md#10-native-capability-preservation-sdf-native-01) and [mandatory conformance check SDF-NATIVE-01](../conformance/requirements.md#native-capability-preservation-sdf-native-01).

**Generic does not mean avoiding native capabilities.** The framework's requirements are independent of the technology that fulfills them. In Phase 1, use the selected storage engine's ordinary native functionality to satisfy the SDF; do not execute, use or write generic substitutes for functionality it already provides that fulfills the same required behavior. Do not hobble or artificially constrain the target's capabilities for the sake of portability. The SDF neither requires nor approves that restriction. Avoid premature or excessive optimization until Phase 2, which is deliberate target specialization and optimization—not the first permission to use native functionality. See the [normative phase distinction under SDF-NATIVE-01](../docs/authority-and-evidence.md#10-native-capability-preservation-sdf-native-01).

Paper I's historical knowledge-adoption phases (Core/JIT foundation and enrichment/evolution) are related but are not the implementation-phase labels above. Orchestration can accompany implementation throughout the phases; see [Orchestration using JITK](../docs/jitk-orchestration.md).

**Rule 3 — Reconciliation:** [SDF minimum and cumulative intellectual growth (SDF-RECON-01)](../docs/authority-and-evidence.md#10a-development-reconciliation-and-cumulative-intellectual-growth-sdf-recon-01).

**Receiving-release ownership — owner clarification, 2026-12-30.** Every item integrated into a receiving release belongs to that release, including capabilities, options, code, configuration, applicable tests, decisions, defects and limitations. Preserve provenance and established behavior without runtime references to historical releases. Do not deliberately or inadvertently regress it; justify any expressly authorized supersession and verify affected conformance. Historical experiments may be kept as evidence without restoring obsolete implementation. Ownership and source consolidation do not certify conformance or close an unrelated defect. Apply the existing SDF-RECON-01 and applicable checks; this clarification does not change release identity or establish runtime acceptance. See the [consolidation lessons](IMPLEMENTATION-VERIFICATION-AND-LESSONS.md#lesson--consolidation-is-ownership-not-certification-2026-12-30).

## Framework release: 1.9.0

SDF 1.9.0 formalizes mandatory development reconciliation (SDF-RECON-01). The record and runtime operation contracts were unchanged by this release. The subsequent 2026-12-27 [construction/concurrency clarification](../contracts/native-ingestion.md#knowledge-positions-boundary) governs new work. Existing implementation conformance claims remain pinned to their verified specification revisions.

<a id="framework-release-180"></a>

### Previous framework release: 1.8.0

SDF 1.8.0 formalizes mandatory [Work Event Emission](../conformance/requirements.md#work-event-emission-sdf-measure-01) from Phase 1 using OpenTelemetry spans, adds [operational sustainability checks](../conformance/requirements.md#operational-sustainability-sdf-ops-01) and clarifies the three implementation phases. Operational telemetry may use its native transport. Knowledge assets written from it follow the pinned OKF contract. The common record (UKC/1) and public operations are unchanged.

<a id="framework-release-171"></a>

SDF 1.7.1 clarifies the existing opportunistic Touch 2/3 principle: no enrichment objective, target or obligation to fill the budget. No change to the touch ceiling, evidence qualification, accepted-discovery durability, UKC record, native operations or implementation pins.

SDF 1.7.0 adds mandatory Native Capability Preservation (SDF-NATIVE-01) across all implementation components. It requires discovery, justified restrictions and real execution evidence; it does not prescribe a language, engine, architecture, mandatory optional feature, or a new record/wire operation.


SDF 1.6.1 clarifies evidence identity versus canonical KP identity and the existing MCP-14 adaptive-investigation acceptance: distinct evidence and demonstrated understanding, not just retrieval counts. No new operation, field, data store, required model or runtime compatibility gate. SDF 1.6.0 makes evolving-knowledge investigations and bounded retrieval continuation explicit in the [retrieval contract](../methods/retrieval.md#evolving-knowledge-and-result-continuation), [MCP contract](../contracts/mcp-operations.md#search-continuation-and-evolving-knowledge) and operational checks MCP-13–14. Default search return is 50 KPs; the maximum is 200 in one response, subject to advertised evidence/transport bounds. It does not prescribe a method sequence, add a persistent knowledge representation, or advance a touch merely for reading. SDF 1.5.0 adds the mandatory [installation and update contract](../conformance/install-update-checklist.md): one packager and installer/updater per distributed kit. It retains SDF 1.4.0 mandatory checklist accountability, the single-source architecture regression and operational MCP acceptance. The existing logical record and canonical operation semantics remain unchanged.

Stable framework identifier: `jitk-kp-sdf`. The 1.8.0 release superseded SDF 1.7.1 (preceding specification snapshot `20865923519d9d2daf7f47e996591f91c3a59492`). Existing implementations retain their actual previously verified revision and conformance status until independently tested against this release; they MUST NOT claim SDF 1.8.0 conformance merely because the framework documents changed. The UKC/1 record, pinned OKF interchange version, Evolution profile and research paper retain their independent versions. No record migration is implied.

Every SDF implementation and component must declare its framework affiliation, exact specification revision, role, implementation revision and actual conformance status. See the normative [implementation identity contract](../contracts/public-operations.md#framework-implementation-identity) and [verification requirements](../conformance/requirements.md#framework-identity-verification). The [public MCP contract](../contracts/mcp-operations.md) defines the shared wire interface; the operational template is assembly guidance. New compatible requirements increment the SDF minor version; corrections increment patch; incompatible contract changes require a major version. Pin the actual immutable specification revision in every implementation; do not claim compatibility solely from a name or version number.

### Implementation boundary: retrieval, composition and enrichment

Implement independently callable, composable capabilities over canonical identities and verified evidence. Preserve useful additional context and distinct associations, support bounded temporary working sets, and allow consumers to select or refine methods without a prescribed sequence. Verify actual contributions, coverage and evidence rather than result counts. See [retrieval](../methods/retrieval.md) and [MCP-14 acceptance](../conformance/mcp-operational-checklist.md#evolving-knowledge-and-continuation-sdf-160).

**Combinatrix** is the existing [composition contract](../methods/retrieval.md#combinatrix--composable-retrieval-and-computation), not a new runtime component. External search and native or caller-side computation may be composed within authorized scope; verify actual supported operations and original evidence.

Touch 2/3 is one optional intelligence-enrichment phase. Retain only authorized, evidence-qualified useful discoveries; no quota, schedule, mandatory reflection or new touch. At the touch ceiling, qualified outward links remain possible under the [lifecycle](../core/lifecycle.md#native-evolution-and-ownership). Temporary working knowledge need not be persisted.

The SDF is self-contained for implementation: normative contracts specify behavior, conformance specifies observable acceptance, and guidance explains implementation choices. Research papers explain theory and evidence; they are not prerequisites, additional requirements or proof of conformance. Do not implement intuition, concept blindness, exaptation or orchestration as compulsory components merely because research discusses them. Preserve the supported capability outcomes and existing scope.

## Start here

You do not need to read every Markdown file. Pick the task you want to complete and follow only that path.

| I want to… | Start with one document |
|---|---|
| Understand the method | [First Law](../contracts/first-law.md) |
| Build or improve a kit | [Implementation cookbook](../docs/implementer-guide.md) |
| Know what data to capture | [Complete capture reference](../contracts/common-record.md) |
| Expose target-specific operational tools | [Normative MCP contract](../contracts/mcp-operations.md); [assembly template](../docs/operational-mcp-template.md) |
| Check a kit or its implementation status | [Conformance](../conformance/requirements.md) |
| Report practical tests and compare implementations | [Verification and lessons](IMPLEMENTATION-VERIFICATION-AND-LESSONS.md); [comparative reporting](COMPARATIVE-REPORTING.md) (non-normative) |
| Find the existing Rust components | [Rust component guide](../languages/rust/README.md) |
| Run a native deterministic enrichment/maintenance example | [Native lifecycle example](../examples/native-lifecycle/README.md) |
| Run other examples | [Examples](../examples/README.md) |
| Use JITK as an agent | [JITK skill](../skills/jitk/README.md) |
| Organize intelligent work and its token expenditure toward the outcome | [The Token-nomics of Agentic Orchestration](TOKEN-NOMICS-OF-AGENTIC-ORCHESTRATION.md) |
| Read the research | [The research papers (I, II and III)](../research/README.md) |

JITK makes knowledge available when needed. Knowledge Positions (KP) represents each item through three positions — Location (Source), Relation (Graph) and Proximity (Vector). Resonance is accessible through all three. An [optional learned-use profile](../docs/resonance.md) records eligible uses by activity. UKC is the common record contract. OKF governs faithful knowledge representation at the applicable boundary, not database export or restoration. The [research papers](../research/README.md) develop the ideas behind the framework. Wherever source scanning applies, reuse the [universal scanner](../contracts/native-ingestion.md#architecture) across languages and storage destinations under the [shared reuse rule](IMPLEMENTATION-VERIFICATION-AND-LESSONS.md).

## Authoritative framework (not examples)

The [complete specification index](../unified-knowledge-context.md#contract-sections) leads to the normative contracts, core lifecycle, retrieval/method requirements, reader fidelity and conformance. The cookbook, generic runtime examples, research and target implementation inventories are separately labeled guidance or evidence; they cannot replace the requirements. A framework release identifies this entire set, not only this folder or the MCP contract.

## Build a kit: read in this order

Each step has one primary document. Follow its supporting links only when needed. Stop when the question you are answering is resolved; do not read research to discover mandatory requirements.

| Step | Open | Done when |
|---|---|---|
| 1. Understand | [First Law](../contracts/first-law.md) | You understand one identity, one logical record and independent access methods. |
| 2. Capture | [Common record](../contracts/common-record.md) | You can list required/conditional fields and unknown-value behavior. |
| 3. Process | [Lifecycle](../core/lifecycle.md) | You can distinguish touch 0–3, deterministic access enrichment and independent native maintenance; native ingestion is independently defined in the [native ingestion contract](../contracts/native-ingestion.md). |
| 4. Assemble | [SIPOC cookbook](../docs/implementer-guide.md) | You know the supplier, input, process, output, customer, native capabilities and checks for each selected component. |
| 5. Verify | [Conformance requirements and whole-framework checklist](../conformance/requirements.md) | You can account for every applicable requirement with actual pass, fail, blocked, unsupported or unverified results. |

## Reference map — open only as needed

**Framework ownership:** `contracts/`, `core/` and `CORE_VOCABULARY.md` define the language-neutral foundation. `methods/` and `conformance/` support that framework, and `docs/` provides implementation guidance. **Kit ownership:** `readers/`, `adapters/` and `languages/` contain native mappings and implementations; target-specific requirements must not silently redefine the framework. Reuse JITK Capture through KP construction; configure the selected destination's native persistence, enrichment, maintenance and optional MCP integration. Keep documentation, shared application and distribution resources distinct; see the [contribution guide](../../CONTRIBUTING.md). Binding rule: [reuse settled code; authorize replacement](IMPLEMENTATION-VERIFICATION-AND-LESSONS.md#non-negotiable-implementation-rule--reuse-settled-code-authorize-replacement).

The installed Python package is **legacy compatibility/reference only** for the historical API and research proofs. It does not implement the current touch-0 admission / touch-1 deterministic access lifecycle. Do not model a new kit on its mutation defaults; use the lifecycle contract and cookbook instead.


| Folder | First document | Purpose |
|---|---|---|
| Contracts | [Contracts guide](../contracts/README.md) | Normative record, ingestion and operations. |
| Core | [Core guide](../core/README.md) | Identity, lifecycle, relationships and recovery. |
| Methods | [Methods guide](../methods/README.md) | Applicable retrieval, graph and proximity methods. |
| Readers | [Reader guide](../readers/README.md) | Native parser fidelity and field mappings. |
| Implementation guidance | [Docs guide](../docs/README.md) | Cookbook, authority and component inventory. |
| Conformance | [Conformance guide](../conformance/README.md) | Requirements, evidence and review checklists. |

For the complete section-by-section normative index, see [UKC specification](../unified-knowledge-context.md). For what is actually implemented, see the [capability map](../docs/component-and-capability-map.md). Normative requirements are distinct from implementation guidance, optional host profiles, historical experiments and research.

### Knowledge-domain isolation (implementation guidance)

**Same SDF requirement, different native execution — Phase 1, not optimization.** Independent knowledge domains illustrate this distinction: Ladybug can use independent native database files; OmniGraph can use distinct native graphs or another demonstrated independent native boundary in one installation. Neither target must emulate the other's physical layout. Use the simplest ordinary native mechanism that meets the same required domain behavior. Replacing a settled conforming computational method solely to exploit a faster target-native equivalent belongs to Phase 2, not initial installation. See [SDF-NATIVE-01](../docs/authority-and-evidence.md#10-native-capability-preservation-sdf-native-01).

A knowledge domain is an independently addressable, operator-selected boundary for knowledge, retrieval, maintenance and recovery. A kit may combine subject areas in one native store or isolate them in independently managed domains. Choose the destination's native mechanisms so that a domain can be cleared, dropped or reconstructed independently where supported, without disturbing unrelated domains or authoritative sources. Preserve source locators and any required durable intelligence according to the existing lifecycle and recovery contracts.

A **field** is a subject area. Cross-field application transfers a method between fields, for example from physics to traffic analysis. **Cross-domain retrieval** accesses separately managed knowledge boundaries and requires authorization for each one. Both fields may be represented in a single domain.

For implementations where separate stores are inexpensive to create and reconstruct, such as SQLite and Ladybug, multiple small, independent database files are often the simplest and most useful approach. PostgreSQL deployments, including Supabase, may similarly use native database or schema boundaries when appropriate. More complex or enterprise deployments, such as ClickHouse, SQL Server and OmniGraph, may provide native databases, schemas, tables, graphs, branches or slices with their own operational, isolation and maintenance characteristics. Prefer the simplest native boundary that meets the operator's requirements, rather than replicating a file-based design or adding a custom management layer.

For example, an operator isolating engineering and novel-writing knowledge could choose:

| Destination | Illustrative native domain mechanism | MCP binding |
|---|---|---|
| Ladybug | `jitk-knowledge.lbdb` and `jitk-NovelWriting.lbdb` in one installed kit | Register each database by its filename without the extension. |
| OmniGraph | Separate native graphs (or an appropriate native graph slice), such as `knowledge` and `NovelWriting` | Register the selected graph as the domain, rather than creating another installation. |
| ClickHouse | Separate native databases, such as `knowledge` and `NovelWriting`, or appropriate table boundaries | Bind each connection to its intended native database or table scope. |

Maintain or reconstruct only the selected domain using the destination's supported native operations. The shared maintenance outcomes are: clear and reconstruct KPs; clear and reconstruct enrichment independently of base KPs; or recreate the entire selected JITK domain. Start and stop also have the same intent, but their native operational scope can be different from a domain's data scope. For Ladybug, a full reset can recreate the selected database file; for OmniGraph, drop/recreate the selected JITK graph, **not the whole shared database/service**. A native OmniGraph service stop may affect all its graphs, while stopping an independent Ladybug owner need not affect other owners. See [lifecycle](../core/lifecycle.md#native-maintenance). These are illustrative target designs, not claims of completed MCP registration or isolation support in every kit.

These examples are illustrative, not a classification of database engines by scale or a mandatory storage layout. The operator may keep all knowledge together or split it into any number of domains. Evaluate independent recovery, corruption impact, access control and maintenance using the actual native capabilities; logical isolation does not necessarily provide the same failure isolation as physically independent stores. One shared kit installation can serve multiple independent domains when its native target supports that arrangement. Separate Ladybug/SQLite files are inexpensive; check memory, open owners and file descriptors as their number grows (e.g. 10–20 is a point to review resources, not a cap). In shared PostgreSQL/Supabase, ClickHouse or OmniGraph deployments prefer isolated native namespaces/graphs over creating another running server per domain. Git may also be a storage destination: an independent repository can be recreated; record layout and selective reset behavior are implementation decisions, not assumptions.

A bound MCP connection must not be assumed to search other domains. **Cross-domain retrieval, federation and automatic routing are explicitly outside the current rollout; their absence is not an implementation gap.** Independently replaceable domains and shared record/operation contracts preserve the opportunity for future interoperability across engines without requiring co-location. Any future cross-domain retrieval is a separate human-authorized architectural decision. Report the actual bound domain and limitations. See the [Ladybug implementation example](../research/ladybug/README.md) for its current boundary.

**The database is replaceable. The knowledge is not.** [Sources and accepted discoveries are durable. Projections are disposable.](../core/lifecycle.md) This applies no matter how the human chooses to organize their domains.

Do not spend more time protecting, backing up, migrating or repairing a database than it would take to reconstruct it. If rescanning is faster, rescan. Preserve the sources and accepted discoveries, not the database for its own sake. Both humans and AI must remember: JITK exists to use knowledge, not to maintain databases.

**When preserving, migrating or recovering the derived database becomes more important than retrieving, applying and evolving the knowledge it represents, the implementation has lost sight of JITK's purpose.**

### Source inventory, representation and reconstruction — distinct boundaries

Access resolves authorized source references using the shared Access architecture; Parse observes native information; Emit delivers all observations to construction; KP Write constructs and preserves them in the common logical record at the selected native destination. Every Knowledge Position MUST be constructed as an OKF v0.3-compatible logical record from inception, at KP Writer admission (Touch 0). Construct the recognized OKF fields and existing x-ukc extension directly, retaining Location, Relation, Proximity and Resonance and selected native information needed to use and resolve those positions. Unmapped parser output goes to diagnostics, not Other; required OKF metadata is preserved. No intermediate incompatible KP, subsequent KP-to-OKF translation stage, or mandatory Markdown/YAML physical storage is permitted. Native serialization and database storage preserve this logical record. Validate the first written record and readback against the pinned OKF representation and original native values; maintenance expands the same record without losing fields. OpenTelemetry work-event emission remains an independent operational instrumentation concern.

The sole JITK knowledge-domain export is a read-only JSONL inventory of source references. A human or agent may select any subset and submit it through ordinary authorized Access and ingestion into a chosen domain. There is no corresponding import operation. Reconstruct disposable projections from authoritative sources and independently durable accepted discoveries (UKC-11); do not require a prior database export, KP transfer or OKF restoration. Native storage, indexes and runtime environment are target-specific; domain lifecycle and access authorization remain independent. Research representation examples do not establish production export/import requirements.

This clarification supersedes legacy `export_okf`/`import_okf` production interface requirements. Existing implementations must reconcile their actual exposed operations and tests; documentation changes alone do not establish runtime conformance.

### Existing higher-order specifications

These existing specifications extend the practical guidance beyond the introductory paper and core method; neither is rewritten or treated as a new foundational identity:

- [Knowledge Asset Evolution — OKF-compatible extension profile](../Knowledge-Asset-Evolution-Spec-v1.6.5.md): independent source/author/machine/schema hash gates, controlled enrichment, and lifecycle/event boundaries (proposal status in the existing document). The native-kit [lifecycle](../core/lifecycle.md), [enricher recipe](../docs/implementer-guide.md#recipe-d--target-kp-enricher) and [resonance profile](../docs/resonance.md) carry the portable behavior and validation; the Wiki file layout is not a kit requirement.
- [Knowledge Graph Relationships and Enrichment](../Knowledge_Graph_Relationships_and_Enrichment.md): useful directional relationship families, evidence distinctions, and qualified enrichment. Its vocabulary is descriptive, not a compulsory universal ontology.

The framework points to the specifications as authored; it does not collapse their separate rules into a rewritten summary or claim that all proposals are implemented.

The stages above are **a reading path**, not a required runtime pipeline. Location, relation, and proximity are addressable values of the **same record**; no sequential conversion between separate knowledge objects is prescribed.

## Paper and framework

- **Research:** [Paper I](../research/paper.md) establishes knowledge access, shared identity and reconstruction; [Paper II](../research/paper-2.md) investigates recognition, composition and application; [Paper III](../research/paper-3.md) investigates execution, orchestration and repeatable economics. Each is independently readable; their research propositions and bounded evidence are not implementation certification.
- **Normative trace:** Paper I → [common record](../contracts/common-record.md) and [lifecycle](../core/lifecycle.md); Paper II → [retrieval and composition](../methods/retrieval.md) and [resonance](../docs/resonance.md); Paper III → [application lifecycle](../core/lifecycle.md#application-lifecycle-and-reconstruction-readiness--normative-clarification) and [mandatory conformance](../conformance/requirements.md#sdf-jitk-application-and-repeatability-checkpoints). These are complementary responsibilities, not three separate systems or mandatory sequential stages.
- **Framework reference:** Existing [conceptual](../core/), [contract](../contracts/), and [method](../methods/) documents. These define and explain the shared-identity method without prescribing a programming language.
- **Reference code and practical experiments:** The repository includes an installable [Python implementation](../knowledge_positions.py), [examples](../examples/), and [research experiments](../research/). Other language guides describe their actual status; they are not promises of completed implementations.
- **Generic skill:** The [JITK skill](../skills/jitk/SKILL.md) belongs conceptually with this framework: it describes how an agent uses available knowledge capabilities, independent of any one agent host. Provider-specific skill packaging and integration are practical examples rather than framework requirements.

The folder layout is intentionally **not** a new set of copied concepts, contracts, or examples. Links point to their existing authoritative files so that organizational cleanup does not fork the framework or disturb the working package.

## Existing outlier to review

The existing `research/` directory contains more than the manuscript: it also holds runnable connector and storage integration experiments (including OmniGraph and LadybugDB work). Those are practical demonstrations, not part of the paper's prose. They are **left where they are for now** rather than moved speculatively or treated as a third conceptual pillar.

## What this does not change

This navigation does **not** rename the Python package, rewrite or relocate the paper, declare additional conformance, or change runtime code, packaging, tests or configuration. Approved contract clarifications are owned by their linked normative sections. Any future physical moves should preserve links and test entry points and be made only when the move itself adds value.

## Reconstructed Knowledge Positions — executed, cross-language paper proof

[Run the complete current-paper reconstruction](examples/README.md) in Python or JavaScript. Both implementations read the existing public paper and archived companion without modifying them. In the latest verified execution, they produced **29 current `ukc/1` common records**, found **15 unchanged historical sections**, reproduced **15 matching lexical vectors**, and reconstructed **38 source-observed structural relations plus eight hash-qualified historical editorial navigation relations**. Another 22 historical editorial links remain inactive because the underlying source version changed.

This is the language-neutral shared-record method in actual use: one canonical source-backed identity per section, available Location/Relation/Proximity values, honest native structural metadata, verified original-byte resolution, and portable records using the current `x-ukc` interchange spelling. The [shared regression test](../tests/test_paper_reconstruction.py) can be executed locally with `python tests/test_paper_reconstruction.py`. Existing [three-touch tests](../tests/test_enrichment_budget.py) separately establish that semantic payload mutation freezes after the third touch while qualified outward relationships remain possible. No historical per-edge touch attribution is claimed.

The public example is intentionally **EKC-anchored Markdown only**; it does not claim full CommonMark AST fidelity or complete source-agnostic SDK certification. The original manuscript and historical index remain intact. This is a technical reproduction of the current paper, not a retroactive amendment to its original research.

## Implementation quick starts

Each target has a README with its single verified installation command under Getting started, and a RUNBOOK for operation, upgrade, status, retrieval and recovery. Use established target-native packaging tools. A placeholder is not an advertised working installer.

| Target | Getting started | Runbook |
|---|---|---|
| Ladybug | [README](../research/ladybug/README.md) | [Runbook](../research/ladybug/RUNBOOK.md) |
| OmniGraph | [README](../research/omnigraph/README.md) | [Runbook](../research/omnigraph/RUNBOOK.md) |
| SQLite | [README](../research/sqlite/README.md) | [Runbook](../research/sqlite/RUNBOOK.md) |
| ClickHouse | [README](../research/clickhouse/README.md) | [Runbook](../research/clickhouse/RUNBOOK.md) |
| GraphRAG | [README](../research/graphrag/README.md) | [Runbook](../research/graphrag/RUNBOOK.md) |
| OpenTelemetry | [README](../research/opentelemetry/README.md) | [Runbook](../research/opentelemetry/RUNBOOK.md) |


## Application lifecycle and repeatable performance — 2026-12-25 clarification

Implement [automatic pre-knowledge retrieval](../methods/retrieval.md#automatic-pre-knowledge-versus-deliberate-investigation), [schema readiness](../contracts/common-record.md#architectural-readiness-for-demand-driven-access) and [application lifecycle](../core/lifecycle.md#application-lifecycle-and-reconstruction-readiness--normative-clarification). Apply the [JITK-APP mandatory applicable checkpoints](../conformance/requirements.md#sdf-jitk-application-and-repeatability-checkpoints). The goal is fast, repeatable useful knowledge, not preserving a disposable database for its own sake. This additive clarification does not change the declared rollout scope or certify an implementation.


### Specification revision disposition — 2026-12-25

The JITK-APP checkpoints clarify existing outcomes but also introduce explicit applicable acceptance obligations for automatic integrations. Under the existing versioning rule, this is a compatible requirements increment, not merely editorial. The human approved this documentation update on 2026-12-25 as the SDF 1.10.0 candidate checkpoint. This approval does not relabel installed kits or certify a runtime release; the existing release/version register and applicable acceptance gates remain required. Existing declared rollout scope is unchanged.

### Specification revision disposition — 2026-12-28

[Retrieval acceptance](../methods/retrieval.md#retrieval-acceptance--normative) and [OPS-04](../conformance/requirements.md) now require the needed knowledge within the first five results, not at first place. The owner directed this change on 2026-12-28. It is a compatible requirements increment; it does not relabel installed kits or certify a runtime release.
