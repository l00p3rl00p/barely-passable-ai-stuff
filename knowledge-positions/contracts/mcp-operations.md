# JITK SDF public MCP contract (1.3.0)

Normative for all MCP implementations claiming SDF 1.3.0 or later. SDF 1.2.0 has its own pinned 26-operation contract; 1.3.0 adds the read-only answer operation (27 total) without changing existing call meanings. [SDF](../SDF/README.md) · [Public operations](public-operations.md) · [Lifecycle](../core/lifecycle.md) · [Operational template](../docs/operational-mcp-template.md). This defines the interface, not the implementation. It does not require MCP for a library-only kit or change UKC/1.

## Architectural boundaries — application, work and native capabilities

**The MCP is an application consumer, not the permanent owner of a database.** Implement JITK-specific innovation; discover, configure and reuse established capabilities (SDF-NATIVE-01). This applies to software, libraries, frameworks, methodologies, applications and native engines.

| Boundary | Responsibility |
|---|---|
| MCP application | Authenticate, validate scope, invoke authorized capabilities, compose intended outcomes and return results. Retain configuration and identity, not idle database handles. |
| Native capability | Execute its own work using its established interfaces, including storage, transactions, concurrency, durability and maintenance. |
| Background work | Queue identifiers and arguments, not open handles. Acquire resources when execution starts, release them when execution ends, then report outcome. |
| Installer | Prepare, quiesce, close, upgrade in place and resume the application being replaced. Preserve its endpoint, configuration, credentials and registrations. |

A synchronous operation releases its acquired resources before returning its terminal result. An asynchronous submission releases the submission's resources; independently executing work may retain resources for its actual execution. Polling status does not extend the original connection lifetime. Idle applications and queued jobs must not hold databases open. Native engine constraints still apply; do not bypass native locks or transaction safeguards.

An MCP-only upgrade is not a database upgrade. Do not enumerate, copy, checkpoint, reset, migrate or stop databases or independent workers merely to replace the MCP. Quiesce only the application's own work, finish or safely suspend it at a native transaction boundary, release its resources, replace the application and resume. Use existing operating-system service management and native capability interfaces. Any actual database upgrade is a separate explicitly scoped operation.

These are application and operational boundaries, not changes to the Access → Parse → Emit → Write knowledge recording contract or to KP identity. Verify the boundaries by demonstrating that an idle MCP permits independent native access, completed work releases resources, and application replacement preserves existing data and client configuration.

## Identity and discovery

Server name is `just-in-time-knowledge-<destination>`; tool names are `<operation>_<destination>` with a stable ASCII lower-case destination slug (hyphens normalized to underscores for tools). Declare actual identity per the public operations contract. `capabilities` MUST enumerate every canonical operation below with availability (supported, unsupported, blocked), reason when unavailable, and separately named native extensions. Expose supported operations under their exact canonical names; unavailable optional operations may be absent or return typed `unsupported_operation`. Required operations absent or unsupported are explicit conformance gaps, not a certification. A native external tool may remain available, but the framework MCP retains the canonical call boundary (delegation is sufficient). No mandatory duplicate native engine.

**Acquisition-method discovery.** For implementations exposing source acquisition, `capabilities` MUST advertise the actually supported Universal Access methods and accepted source-selection forms, separately identified from knowledge retrieval methods: individual resource reads, native collection enumeration (including recursive enumeration where supported), explicit source lists and supported compositions. Identify any applicable configuration, authorization, scope and genuine capability limits; advertise optional web navigation with its supported scope/depth only if available. An unsupported web-crawling capability is not a conformance gap. These are descriptions of available acquisition methods callable through the existing authorized operation boundary, not new mandatory MCP tools or an obligation to implement a crawler. Do not advertise documented dependency capabilities as implemented without verifying the actual configured access path. The source-scope semantics are defined in [Native ingestion — Acquisition scope and method](native-ingestion.md#acquisition-scope-and-method).

### Application boundary and single-source skill publication

A JITK MCP is an application serving intended outcomes through authorized native capabilities, not merely an order-taking list of operations. Public operations are the contract, not an obligation for callers to orchestrate every internal step. Advertise actual supported outcomes, bounded composition, prerequisites, scope and native skills; execute useful deterministic work at the appropriate native boundary rather than forcing repeated primitive calls. Keep authorization, evidence and typed limitations intact. When more is needed, the first step is to requery with specificity, using the names, terms, kinds, sources and IDs of the positions returned; the original stays open at any time. Requerying and evidence resolution are useful when they advance the outcome; do not force redundant retrieval once sufficient evidence is available.

Publish the common JITK skill and actual target-specific skills through the existing capability discovery and addressable resources or native skill operation. Advertise identity, release revision or digest, dependencies and access location. Maintain the common operational wording once, in the [canonical skill appendix](../skills/jitk/jitk.md), applying the [economics of work and JITK critical path](../SDF/TOKEN-NOMICS-OF-AGENTIC-ORCHESTRATION.md#the-jitk-critical-path). Embedded or installed copies are generated release artifacts; verify them against that definition. Where storage is switchable, the advertised skills follow the switch: offer the active engine's official skill, by link rather than as a changed copy, and never another engine's. Target-specific skills and gateway descriptions explain native differences and point to common guidance, not independently restate it. Reuse a loaded matching digest; fetch only relevant missing or changed guidance. No additional canonical operation, server-side LLM, mandatory planning stage or new orchestration layer is implied.

## Common wire conventions

MCP tools declare JSON object input schemas and structured JSON object results. The table lists **required** fields and optional fields marked `?`; omission is distinct from null. Unless specified, IDs, names, versions, cues, URIs and operation IDs are nonempty strings; IDs are canonical KP IDs where referring to knowledge. Lists are JSON arrays; objects are JSON objects; limits are positive integers. Scope is an object with required `project` (stable inventory identifier) and optional `partition` (native working scope identifier). Scope is required for every call except capabilities and list_projects. Scope resolves only within the server's destination; never infer another target. A source selection is an array of authoritative source locator strings; omission means the complete explicitly selected scope where allowed, never the whole server. Empty selections are not implicit wildcards.

Every result contains `operation` (canonical unsuffixed name), `destination`, `scope` (object or null for unscoped discovery), `outcome` (completed, no_op, accepted, running, partial, failed, blocked, unsupported, unknown), `data` (object), `errors` (array of objects with string code and message), and `operation_id` (string or null). Data contains the operation-specific fields on completed/no_op; failures report available evidence without inventing success. Async receipts identify the job; status polling returns its actual state. Each mutation accepts optional `request_id` (stable retry key); repeated acknowledged requests must not duplicate effects. An uncertain mutation requires reconciliation before retry. Principal/authorization is derived from the authenticated execution context, never a caller-supplied name alone.

**Cancellation control.** Every running operation MUST expose a usable stop mechanism to the authorized caller, consistent with [public operation control](public-operations.md). Advertise the supported cancellation method in capabilities and associate cancellable work with its request or operation ID, including asynchronous jobs after the original call returns. Expose the existing operation's full applicable control surface, including its native stop/cancel command or control argument. Reuse and configure native protocol or target cancellation facilities where they actually stop the work; do not disable or omit supported controls when adapting the interface. Use the same operation command or its existing companion control where supported; an equivalent control is required only where the native interface lacks one. Do not duplicate native behavior. Status MUST distinguish cancellation requested from actual termination and report completed and unfinished scope. Closing the MCP connection or ceasing to poll is not sufficient. This is a mandatory cross-cutting capability, not a new lifecycle owner or prescribed duplicate cancellation engine.

## Canonical calls

In addition to common scope and mutation request_id, the following inputs and successful result data fields are required unless marked optional. Field names and types are shared, not language-specific. R = required for a full operational kit; C = conditional on advertised applicable capability; A = privileged adapter/administrative call, never exposed to unprivileged consumers. The existing public operations and lifecycle contracts govern exact records, evidence, ownership and behavior.

| Operation | Class | Inputs | Successful data |
|---|---|---|---|
| capabilities | R | none | identity (object), operations (object keyed by canonical name with availability and reason?), extensions (array), methods (array), profiles (array) |
| list_projects | R | none | projects (array of scope objects) |
| status | R | operation_id? | identity (object), status (object: actual state, health, freshness, coverage, checked_at for fresh scope audit; job state for poll) |
| scan | R | sources? | receipt (object: emitted/admitted counts, source completion and failures; terminal admission outcome at Touch 0) |
| rescan | R | sources? | receipt (object: changed, unchanged, removed, completion, unresolved findings; scoped admission, applicable Touch-1 assessment/enrichment and final maintenance outcomes) |
| enrich_deterministic | R | ids? (array), sources? | receipt (object: affected counts, access coverage, no-op and failures) |
| enrich | R | target (object: id, expected_source_version), delta (object: category, human-readable explanation, proposed facts/relationships or investigation), evidence (array of resolvable references/qualification objects) | receipt (object: accepted/no-op/rejected, id, touch, evidence, visibility) |
| maintain | R | apply? (boolean, default false) | health (object), findings (array), repairs (array), verification (object) |
| reset_knowledge | R | confirm (boolean), sources? | receipt (object: scope, removed/rebuilt counts, retained/relinked/unresolved findings) |
| reset_enrichment | R | confirm (boolean), ids? (array) | receipt (object: scope, removed derived state, retained knowledge/discoveries, resonance effect) |
| reset_all | R | confirm (boolean) | receipt (object: scope, cleared counts/state, retained sources and durable findings) |
| reset_schema | C/A | confirm (boolean) | receipt (object: affected resources, native schema state and recovery) |
| answer | R | question (object; see [deterministic answer](#deterministic-answer)) | answer (object), evidence (array), leads (array), coverage (object) |
| get | R | id | record (UKC logical record object) |
| resolve | R | id | source (object: original span, locator, version and integrity evidence) |
| neighbors | R | id, filters? (object: relation types?, direction?, limit?) | edges (array of qualified/observed edge objects with canonical IDs and evidence) |
| search | R | query (string), method (string from advertised exact/structural/graph/lexical/fuzzy/vector methods), options? (object: limit?, cursor? where advertised, method-specific documented parameters?) | results (array of objects: id, method, source pointer, evidence/score where applicable), coverage? and pagination? as advertised |
| export_sources | R | selected domain scope | source inventory (JSONL source references, with available identity/version and provenance; no KP payloads or projections) |
| verify | R | ids (array) | findings (array), valid (boolean) |
| rebuild | R/A | sources (array), accepted_findings (array of durable evidence-backed discovery records), confirm (boolean) | receipt (object: reconstructed counts, preservation and unresolved evidence) |
| admit | C/A | source (object), observations (array of native observations) | receipt (object: canonical IDs, admitted counts, native preservation) |
| put_vector | C/A | id, descriptor (object: declared vector profile), values (array of numbers) | receipt (object: id, profile, outcome) |
| upsert_relation | C/A | edge (object), evidence (array) | receipt (object: canonical edge identity, provenance, outcome) |
| resonance_activate | C | cue, date? (UTC ISO date; default current UTC date), limit? | results (array: id, location, winning cue, count, score) |
| resonance_reinforce | C | id, cue, retrieval_id (independent successful retrieval evidence identifier) | receipt (object: id, UTC date, cue, count) |
| resonance_reset | C | confirm (boolean), ids? (array) | receipt (object: cleared learned-use state, unchanged knowledge) |

Scan and Rescan have different completion boundaries under the [source lifecycle contract](../core/lifecycle.md#scan-and-rescan--distinct-completion-boundaries). Scan completes at acknowledged Touch-0 admission; Rescan (Focus Scan) requests complete deterministic processing and maintenance of the selected scope, whether fresh or previously admitted. Scan prepares selected knowledge for immediate use at Touch 0. Focus Scan is not the recommended path for routine bulk admission; it completes only after all applicable Touch-1 assessment/enrichment and backend maintenance have finished or reported explicit unresolved outcomes. An omitted source selection must not silently expand to the entire domain if no working scope is established. The MCP capability description must advertise that a large Focus Scan (such as an entire GitHub repository) can take a substantial time, especially for fresh data; the calling intelligence must communicate this advisory to the human before initiating such work and recommend ordinary Scan for bulk admission. The intelligence may ask the human whether to continue after this advisory; an informed instruction to proceed is sufficient, subject to existing authorization requirements. Reuse existing asynchronous receipts and status polling where appropriate. Focus Scan admits fresh sources as necessary; only standalone Maintenance with no existing projection has no work to perform. Never reject unrelated eligible targets because one target fails.

Arrays of IDs and sources in deterministic enrichment are scope restrictions; when both are supplied both apply. Optional resonance operations follow the [profile](../docs/resonance.md) without affecting touches. Privileged calls are only exposed if legitimately supported and access-controlled; internal writer calls need not be made public. Consumers submit intelligence only through enrich, not privileged low-level writes. Confirmation must be true for destructive calls and never replaces actual authorization. Reset-all clears projections, not original sources or separately durable accepted discoveries; their disposal is not implicit. Maintenance apply requires explicit authorization. A fresh status is read-only unless polling existing jobs, which is also read-only. No LLM call is compulsory for any operation.

**Concurrent source processing (existing MCP boundary).** Independent authorized source requests and sources in a multi-source Scan/Focus Scan MUST be eligible to progress concurrently where native capabilities and resources permit. Reuse the application's existing execution, request/receipt, cancellation and status mechanisms and established library/native concurrency; do not add a tool or coordination layer merely to achieve concurrency. Preserve source/version ordering where dependent, native transaction boundaries, idempotence, authorized scope and per-source outcomes. A single-writer destination may serialize native commits without serializing unrelated acquisition, parsing or KP construction. Advertise actual supported behavior and genuine limits; asynchronous acceptance alone is not evidence of concurrent source processing. See [native ingestion](native-ingestion.md#concurrent-source-processing). Implementation and validation are roadmapped, not claimed complete.

## Deterministic answer

The `answer` operation returns the result of a supported question without requiring a generative model. Its required `question` object is one of:

| kind | Required fields | Optional fields | Result value |
|---|---|---|---|
| count | kind, query (string), method (advertised method) | options (documented method parameters; no limit) | Nonnegative integer count of distinct matching canonical IDs across the entire selected scope |
| list | kind, query (string), method | options (documented method parameters including limit) | Array of matching canonical IDs with recorded values or pointers needed for the question |
| get | kind, id | none | Same logical record as get |
| resolve | kind, id | none | Same exact verified original-source span as resolve |
| neighbors | kind, id | filters (same fields as neighbors) | Same evidence-backed relationships as neighbors |

All variants are scoped and authorized like the corresponding primitive. The target may use direct native computation or compose existing supported read operations; it is not required to implement natural-language parsing or another retrieval engine. Free-form question interpretation is a consumer capability or separately advertised extension. An unsupported method/question returns a typed failure, not an invented answer.

Successful data has `answer:{kind,value}` (the value type above), `evidence` (array of evidence references or actual query/aggregation provenance), `leads` (array of canonical IDs with source pointers and applicable method/evidence; empty when none), and `coverage:{complete:boolean,limitations:array}` (limitations are strings; a bounded list declares its bound). Return an exact count only when the full matching set is known; otherwise use partial/unknown and explain the limitation, never extrapolate or count a top-k result as the complete population. Leads are not asserted facts. A genuinely empty complete query is a valid answer; absence of access is not a zero result. Reads do not advance touches or reinforce resonance implicitly.

Generic illustrative request (not runtime evidence):

```json
{"scope":{"project":"documents"},"question":{"kind":"count","query":"turkey recipes","method":"lexical"}}
```

## Failure semantics and extension rules

Use existing UKC typed failures plus `unsupported_operation`, `invalid_input`, `invalid_scope`, `unauthorized`, `confirmation_required`, `operation_conflict`, `native_failure`, and `unknown_outcome` when applicable. Return explicit partial/unknown state, never fabricate successful data or switch destination. Native error details may be included without exposing secrets.

Target-specific extension tools use `native_<extension>_<destination>` and are listed with schemas, purposes and effects in capabilities. Additional optional fields may extend common objects without changing existing meanings or required fields; incompatible wire changes require a major SDF version. The framework dictates the public contract; native queries, languages, schema, concurrency, storage layout and execution mechanism are implementation choices.

## Generic request example

For a target slug `example`, call `scan_example` with:

```json
{"scope":{"project":"documents"},"sources":["file:///documents/notes.md"],"request_id":"scan-001"}
```

An illustrative synchronous successful result (not native execution evidence):

```json
{"operation":"scan","destination":"example","scope":{"project":"documents"},"outcome":"completed","data":{"receipt":{"emitted":1,"admitted":1,"sources_completed":1,"failures":[]}},"errors":[],"operation_id":"scan-001"}
```

The same request shape applies to any destination. Actual runtime results and supported native capabilities must be verified under SDF-MCP-01.

## SDF 1.4.0 operational requirement

The [mandatory operational MCP checklist](../conformance/mcp-operational-checklist.md) extends acceptance without removing or changing existing canonical calls. Compatible documented method-specific parameters may compose bounded methods, traversal and ranking in a single request. Capability discovery must describe real supported algorithms and prerequisites; lexical discovery is an explicit last resort, not an automatic fallback.


## Search continuation and evolving knowledge

SDF 1.6.0 (clarified in 1.6.1) extends the existing search contract compatibly in shape; it does not introduce a new canonical operation or UKC field. For pageable retrieval, capabilities MUST describe supported methods, page default (50) and maximum (200), applicable bounds, cursor lifetime, source currency policy, and a self-contained initial/poll/next-page example. All search results MUST respect the caller's limit and maximum of 200 KPs. Explicitly report lower native/transport bounds.

- Initial: `search(query, method, options:{limit:50, ...selection}, scope)`. If slow, return `outcome:running`, an operation ID and advertised polling handle; no empty completed result.
- Page/poll: use the same scope, query and method, unchanged selection/ranking options and the advertised opaque cursor (for example `options.cursor`). An implementation may support changing page size between ready pages. Ready data identifies matching count where computed, positions returned, offset/remaining or equivalent, next cursor and exhaustion; coverage describes the sources searched independently of page size. Report truncation/candidate bounds rather than claiming corpus completeness.
- Handles bind the exact authorized result set, tenant/domain and source versions. Repeat of the same page is stable, does not advance hidden state, and never starts a new search. A missing/expired/changed/mismatched handle returns a typed failure. Do not persist originals or a parallel knowledge representation for continuation. Verify selected evidence freshness at its declared time; a fresh independent resolve still uses the original.
- Discovery describes expansive outcomes: immediate, expanded, generative, transferable and ephemeral working knowledge. Enable recognition of structural correspondence, new questions and concept blindness, including intuition (a promising direction before a question has formed); do not imply guaranteed coverage or persistence of temporary context. The human's prompt supplies the initial question, hypothesis or direction. Combining two, three, four or more available methods and algorithms can increase task-specific intuition by revealing previously unrecognized connections and possibilities. Premature filtering can reduce success by excluding the evidence that would prompt a new insight; preserve useful expansive context and focus when appropriate. No combination or order is mandatory.
- Discovery descriptions MUST make supported capabilities, obtainable outcomes and composition apparent. Callers MAY invoke them at any time to expand, combine, filter, investigate clusters or outliers and reuse returned KPs for later questions. Explain structural transfer and the evidence boundary, not fixed use-case prescriptions.
- Publish actual combinations and native deterministic operations for evolving investigations. The caller may use retrieved canonical IDs, original evidence coordinates/digests and its own deterministic computation to determine its next lookup; no fixed retrieval sequence. Keep identity membership, distinct evidence and method contribution separate; do not infer improved knowledge or resonance from a hit count. A native ID-only set operation need not re-read original evidence; the caller can compare already returned verified spans. The application's search cursor is inside its typed operation result/options; it does not redefine MCP protocol list pagination, progress or negotiation. Verify the actual negotiated protocol revision separately. Persist only qualified enrichment through the existing controlled operations. As optional caller guidance, intelligence may choose to retain a useful, qualified observation naturally noticed during substantial work; intelligence decides what counts as substantial, and zero discoveries is valid. This is a recommendation, not a time trigger, mandatory call, count or new wire requirement. See [the retrieval contract](../methods/retrieval.md#evolving-knowledge-and-result-continuation) and [MCP-13–14](../conformance/mcp-operational-checklist.md#evolving-knowledge-and-continuation-sdf-160).
