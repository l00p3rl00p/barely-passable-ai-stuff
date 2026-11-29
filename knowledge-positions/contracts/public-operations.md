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
| `roles` | Actual implemented roles, from scanner, emitter, writer, enricher, maintainer, retrieval, interchange, operational interface or other explicitly documented framework role. |
| `conformance` | Applicable requirement IDs with pass, fail, blocked, unsupported, unverified or justified not-applicable results and evidence references; no blanket certification from affiliation. |

Each public operation must map to this framework's logical operation and retain its semantics, inputs, evidence, authorization and failure boundaries; native extensions are declared separately and cannot silently redefine a common operation. Distinguish component conformance from whole-kit certification. Multiple deployments may share an implementation identity but must separately identify their actual target and scope in operational results. A version mismatch is explicit, never silently routed to another implementation or treated as proof of compatibility.

## Implementation runtime boundary

The framework is language-neutral; the declared implementation is not runtime-agnostic. Each kit MUST explicitly select its implementation language and enumerate its required runtime/toolchain and native destination dependencies. Its scan, emit, write, deterministic enrichment, maintenance, retrieval, resonance, reconstruction/relinking, lifecycle and exposed CLI/API/MCP operations MUST execute through the selected implementation and the target's native capabilities, without requiring an undeclared language runtime.

**Proof-of-concept isolation is mandatory.** Experimental artifacts demonstrate a method; they are not implementation components, integration contracts or runtime dependencies. An implementation MUST NOT import, invoke, link, wrap, spawn, install, bundle, control, delegate to, reference as an operational component, or otherwise depend directly or transitively on a proof-of-concept artifact. Preserve historical experiments as evidence only, outside the operational dependency closure. Implement proven semantics independently in the selected language and native target rather than adapting the experimental executable into production. The historical JavaScript reconstruction/relinking demonstrations are expressly covered by this rule.

For a Rust kit, no JavaScript/Node.js runtime, package, script, shim, CLI dispatcher, worker, reconstruction/relinking helper or MCP bridge may be an implementation dependency. The analogous rule applies to other chosen languages. JavaScript is allowed as an implementation language only when the operator explicitly selects a JavaScript implementation; even then, historical proof-of-concept executables are not production dependencies. Reading JavaScript source as knowledge, or a native browser executing a webpage's own content, is not a JavaScript implementation runtime dependency; a Node-based capture helper, however, is. Native database interfaces and native libraries remain permitted; do not recreate them merely to satisfy a language label.

Expose any chosen CLI, API or MCP surface over the same implementation operations, not a second experimental implementation or language bridge. The kit's declared runtime and installation path MUST be sufficient for every advertised operation. Verify this boundary under [SDF-RUNTIME-01](../conformance/requirements.md#implementation-runtime-verification). No change to UKC/1, touch semantics or MCP operation names follows from this requirement.

An SDK MAY use idiomatic names, but must supply a conformance adapter offering these logical operations:

| Operation | Observable contract |
|---|---|
| **capabilities()** | Report actual supported adapters, methods, vector profiles, source resolvers, storage, export/import and unsupported features. |
| **admit(source, observations)** | Deterministic idempotent admission: one common record containing all observed native values and relationships alongside source information; no method-to-method conversion and **zero compulsory LLM calls**. |
| **answer(question)** | Read-only deterministic answer to a supported, explicitly structured question, returning the actual computed value, evidence/coverage, and canonical leads for continued investigation. Exact counts cover the whole selected query, not a truncated candidate list. Unavailable methods or insufficient evidence return an explicit limitation and grounded leads; no generative LLM is required and no mutation or touch occurs. See the [retrieval contract](../methods/retrieval.md#deterministic-answer-boundary) and [MCP request contract](mcp-operations.md#deterministic-answer). |
| **get(id)** | Return the same complete logical record across any search route; explicit unknown positions. |
| **resolve(id, principal)** | Return exact original source span after source-version/integrity and current permission checks, otherwise typed failure. |
| **neighbors(id, filters)** | Return observed and qualified edges with original type, direction/order, evidence and canonical neighbor IDs. |
| **search(query, method, options)** | Support exact literal/structural, graph, lexical/fuzzy or vector access as advertised; results carry canonical IDs, method and source pointers. No mandatory semantic pipeline. |
| **put_vector(id, descriptor, values)** | Store a named vector position without changing the record identity or original edges. |
| **upsert_relation(edge, evidence)** | Idempotently add an observed edge or an admitted, qualified newly discovered edge; preserve provenance. New intelligence discoveries must pass the enrichment-write boundary below; this operation may delegate to it. |
| **enrich(target, delta, evidence)** | Controlled optional intelligence-enrichment write: target identity/expected source version, proposed substantive discovery, critical insight or investigation delta with human-readable explanation (and typed relations where established), supporting evidence and qualification. See the [Evolution content contract](../Knowledge-Asset-Evolution-Spec-v1.6.5.md#purpose-and-content-of-ai-enrichment). Bind caller authority and operation identity; validate current state, deduplicate and atomically admit an eligible delta with one touch. Reject stale, unqualified, frozen or unauthorized changes without advancing the touch; qualified outward growth follows existing lifecycle rules. No direct consumer mutation of record or counter. |
| **export_okf(ids)** | Portable OKF assets with complete x-ukc records and included/verifiable native payloads. |
| **import_okf(assets)** | Recreate same identities, fields, positions, relations, vector descriptors and source-backed payloads with no inference. |
| **verify(ids)** | Check integrity, source and edge references, vector-space coherency, version consistency and round-trip preservation. |
| **rebuild(sources, accepted_findings)** | Restore disposable indexes from original source and accepted evidence without rerunning an LLM to rediscover prior results. |

Typed failures include **unsupported_adapter, unsupported_method, source_inaccessible, source_changed, unresolved_location, incomplete_native_payload, invalid_identity, vector_space_mismatch, unqualified_relation, corrupt_record, duplicate_conflict, version_conflict**. Never turn a failed read into a fabricated successful result.

For the framework's 1.3.0 release, `answer` is an additive public operation; existing 1.2.0 declarations remain valid only against their pinned revision. For MCP exposure, the normative [public MCP contract](mcp-operations.md) defines the names, common input/output fields, availability and error semantics. Internal SDK methods remain idiomatic and privileged write methods are not consumer mutation paths.

The operations define **what** must happen, not **which package** implements it. An HTTP server, MCP plugin, CLI, UI, graph database, Python process or Rust binary is a deployment choice.

