---
type: MarkdownDocument
title: "8. Public SDK operations — required semantics, arbitrary language syntax"
---
## 8. Public SDK operations — required semantics, arbitrary language syntax

[SDF guide](../SDF/README.md) · [Retrieval and optional MCP recipe](../docs/implementer-guide.md#recipe-e--retrieval-and-optional-mcp) · [Conformance](../conformance/requirements.md)

## Framework implementation identity

Every artifact released as part of JITK/KP SDF MUST be identifiable without consulting another kit or a central registry. Each independently distributed component, kit, executable, library, MCP, CLI or API declares the same machine-readable identity in its package/repository documentation or metadata. A running kit MUST return its declaration through its existing `capabilities()` operation and include it in operational status; component-only distributions declare it in their metadata. Related components may share one kit manifest with explicitly identified roles. No new service, database table or duplicate ingestion path is required.

Required declaration fields:

| Field | Meaning |
|---|---|
| `framework_id` | Fixed value `jitk-kp-sdf`. |
| `sdf_version` | Exact SDF release implemented (see [SDF entry point](../SDF/README.md)). |
| `spec_revision` | Immutable Git commit of the authoritative SDF used. |
| `record_contract` | Actual UKC contract supported (currently `ukc/1`); record independent OKF/profile versions where applicable. |
| `implementation_id` | Stable, globally distinguishable producer-qualified identifier, e.g. repository plus component path; never an instance name alone. |
| `implementation_version` | Actual build/release revision; independently versioned from the SDF. |
| `destination` | Stable native target slug; `universal` for genuinely target-independent components only. |
| `roles` | Actual implemented component/capability roles, such as access, scanner, emitter, writer, enricher, maintainer, retrieval, interchange and operational interface. These distribution/advertisement labels do not introduce architectural production owners; retrieval is an operation and lifecycle is a shared contract. See [the seven architectural responsibility owners](../SDF/README.md#architectural-responsibility-owners). |
| `conformance` | Applicable requirement IDs with pass, fail, blocked, unsupported, unverified or justified not-applicable results and evidence references; no blanket certification from affiliation. |

Each public operation must map to this framework's logical operation and retain its semantics, inputs, evidence, authorization and failure boundaries; native extensions are declared separately and cannot silently redefine a common operation. Distinguish component conformance from whole-kit certification. Multiple deployments may share an implementation identity but must separately identify their actual target and scope in operational results. A version mismatch is explicit, never silently routed to another implementation or treated as proof of compatibility.

An SDK MAY use idiomatic names, but must supply a conformance adapter offering these logical operations:

| Operation | Observable contract |
|---|---|
| **capabilities()** | Report actual supported adapters, methods, vector profiles, source resolvers, storage, source inventory export and unsupported features. |
| **admit(source, observations)** | Deterministic idempotent admission: one common record containing all observed native values and relationships alongside source information; no method-to-method conversion and **zero compulsory LLM calls**. |
| **answer(question)** | Read-only deterministic answer to a supported, explicitly structured question, returning the actual computed value, evidence/coverage, and canonical leads for continued investigation. Exact counts cover the whole selected query, not a truncated candidate list. Unavailable methods or insufficient evidence return an explicit limitation and grounded leads; no generative LLM is required and no mutation or touch occurs. See the [retrieval contract](../methods/retrieval.md#deterministic-answer-boundary) and [MCP request contract](mcp-operations.md#deterministic-answer). |
| **get(id)** | Return the same complete logical record across any search route; explicit unknown positions. |
| **resolve(id, principal)** | Return exact original source span through the original/referenced location (reference) or JITK-designated stored location (ingestion), after source-version/integrity and current permission checks; otherwise typed failure. Custody does not change the KP's original identity or coordinates. |
| **neighbors(id, filters)** | Return observed and qualified edges with original type, direction/order, evidence and canonical neighbor IDs. |
| **search(query, method, options)** | Support exact literal/structural, graph, lexical/fuzzy or vector access as advertised; results carry canonical IDs, method and source pointers. Default 50, at most 200 returned KPs; advertise continuation where enumerable and explicit coverage/bounds. The caller can compose methods in evolving investigations, including deterministic computation over selected KPs and their distinct original evidence spans. Canonical identity count and independent evidence are not interchangeable. No mandatory semantic pipeline or automatic enrichment. |
| **put_vector(id, descriptor, values)** | Store a named vector position without changing the record identity or original edges. |
| **upsert_relation(edge, evidence)** | Idempotently add an observed edge or an admitted, qualified newly discovered edge; preserve provenance. New intelligence discoveries must pass the enrichment-write boundary below; this operation may delegate to it. |
| **enrich(target, delta, evidence)** | Controlled optional intelligence-enrichment write: target identity/expected source version, proposed substantive discovery, critical insight or investigation delta with human-readable explanation (and typed relations where established), supporting evidence and qualification. See the [Evolution content contract](../Knowledge-Asset-Evolution-Spec-v1.6.5.md#purpose-and-content-of-ai-enrichment). Bind caller authority and operation identity; validate current state, deduplicate and atomically admit an eligible delta with one touch. Reject stale, unqualified, frozen or unauthorized changes without advancing the touch; qualified outward growth follows existing lifecycle rules. No direct consumer mutation of record or counter. |
| **export_sources(scope)** | Read-only JSONL inventory of source references in the selected domain, with available identity/version and provenance. Human or agent selects references for ordinary authorized ingestion; no separate import operation. |
| **verify(ids)** | Check integrity, source and edge references, vector-space coherency, version consistency and round-trip preservation. |
| **rebuild(sources, accepted_findings)** | Restore disposable indexes from original source and accepted evidence without rerunning an LLM to rediscover prior results. |

Typed failures include **unsupported_adapter, unsupported_method, source_inaccessible, source_changed, unresolved_location, incomplete_native_payload, invalid_identity, vector_space_mismatch, unqualified_relation, corrupt_record, duplicate_conflict, version_conflict**. Never turn a failed read into a fabricated successful result.

For the framework's 1.3.0 release, `answer` is an additive public operation; existing 1.2.0 declarations remain valid only against their pinned revision. For MCP exposure, the normative [public MCP contract](mcp-operations.md) defines the names, common input/output fields, availability and error semantics. Internal SDK methods remain idiomatic and privileged write methods are not consumer mutation paths.

**Operation control — mandatory.** Every running public operation MUST be stoppable by the authorized caller or human operator, including synchronous calls, asynchronous jobs and coordinated lifecycles. Reuse and configure native cancellation and execution controls wherever available. Public adapters MUST preserve and expose the operation's applicable execution controls, not only its start command; use the native command, argument or companion control rather than reimplementing it. Propagate a stop request to the actual work, including outstanding child operations; cease scheduling further work and stop at the earliest safe boundary without corrupting state. Preserve valid committed work and abort uncommitted work where supported; report completed, cancelled and unfinished scope accurately. A stop request is not proof of termination: expose cancellation pending until execution actually stops, and report failure to stop honestly. An acknowledged stop must not leave the operation running invisibly. Advertise the available control and how to invoke it. A disconnected client or interrupted display alone is not cancellation. Existing authorization applies; no new production owner or duplicate engine is required.

The operations define **what** must happen, not **which package** implements it. An HTTP server, MCP plugin, CLI, UI, graph database, Python process or Rust binary is a deployment choice.

