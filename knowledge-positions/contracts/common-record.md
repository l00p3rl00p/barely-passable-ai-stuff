---
type: MarkdownDocument
title: "3. One logical record: the representation contract"
---
## 3. One logical record: the representation contract

**Authoritative KP schema:** this document is the single implementation-neutral construction and validation reference. See §3.3 for the consolidated field definitions and cross-paper coverage.

[SDF guide](../SDF/README.md) · Next: [lifecycle and grouping](../core/lifecycle.md) · Build: [writer recipe](../docs/implementer-guide.md#recipe-c--target-kp-writer)

**Lightweight by design.** The active knowledge record stores the identity, source/version locator, existing positional values and native relationships—not a duplicate of the source body or an exhaustive set of inferred connections. Deterministic capture is cheap; **on-touch enrichment** is selective. Untouched items remain lightweight. When an investigation reveals a useful, evidence-backed relation or attribute, it is added to the same identity. Existing native edges remain available; unrelated items are not enriched merely because one item was touched.

Every successfully admitted knowledge item has **one common logical knowledge record** under a stable identity. Record the available source-native navigational values once with a resolvable pointer to the authoritative original. The common record is an addressable map of knowledge, **not a requirement to duplicate the source body or precompute every future relationship**. Any separately retained source copy is optional for normal JITK access and has its own retention policy. The fields provide the data on which structural, relational, lexical and vector methods operate; the SDK MUST NOT require three separately filled position objects. If a value needed by a particular method is unavailable, that method reports the missing value rather than blocking admission, constructing an alternate representation or launching a conversion chain. A single source can contain many items. The natural grain is source-adapter-defined: file, symbol, AST/DOM node, document section, message, event, paragraph, observed relation or qualified finding.

**Complete capture reference.** The following table and capture rules are the authoritative checklist for a writer. Detailed identity, vocabulary and reader documents explain their respective mechanisms; they do not create additional hidden capture obligations.

**Minimum UKC/1 logical fields** (not a mandated programming-language struct or physical DB schema):

| Field | Logical form and capture requirement | Origin / check |
|---|---|---|
| **schema** | Required string: `ukc/1` | Framework constant. |
| **id** | Required canonical string, shared by all methods | [UKC-ID-1](../core/identity.md): compact UTF-8 JSON of the ordered six strings (schema, authority, source key, observed source version, native kind, native unit key), SHA-256, existing `ukc:v1:` prefix. Preserve recoverable native unit key and producer normalization version; retain legacy_id aliases for historical records and logical-unit aliases/supersession links when available. Compare exact bytes and digest. |
| **source** | Required mapping: authority/owner, source key, observed version/digest; preserve available route, realm and access requirements | Source resolver; verify source version and current authorization separately from identity. |
| **kind** | Required honest native item kind | Parser or source adapter; never impose a universal AST. |
| **location** | Known source and internal structural coordinates, basis, version, verification and units; unknown/not applicable otherwise. Preserve verified alternate coordinates, paths, parent paths, depth and sibling order when supplied. | Native parser/resolver. Exact UTF-8 byte spans are zero-based/end-exclusive; other systems declare units. Unresolved locator is a lead, not exact evidence. |
| **relations** | Zero or more observed or qualified relations with subject, predicate, target ID or unresolved locator, origin, qualification, evidence, native direction/order/attributes. Known empty differs from unknown. | Native source or qualified delta; [vocabulary](../CORE_VOCABULARY.md) and [relation rules](../core/relations-and-enrichment.md). |
| **proximity** | Available lexical/fuzzy inputs; zero or more vectors tagged with compatible space and explicit status. For a declared vector profile, retain space ID, dimensions, encoder algorithm/version, tokenization/Unicode/preprocessing, stop words, sign convention, input policy, normalization, numeric representation and source-content digest where applicable. Unknown values never invented. | Native values or declared encoder; no compulsory encoder or LLM. |
| **values** | Mapping of supplied names, titles, literal typed fields, attributes, flags, and order; preserve casing and precision. | Parser/source metadata; compare values and provenance. |
| **native** | Faithful native structural metadata and source/version reference; preserve all supplied fields, diagnostics, ordering and payload (or verified lossless reference). | Actual parser output; verify unindexed fields too, report limited direct query support. |
| **evidence** | Source version, available original byte/span digests, parser identity/version, coordinates, accepted finding/event provenance. | Reader with actual bytes computes digests at admission or deterministic enrichment; declare stage; never fabricate. |
| **lifecycle** | Admission 0; deterministic and intelligence enrichment per [lifecycle](../core/lifecycle.md). | Verify repeated admission, transition and budget. Logical requirement, not an added mandatory physical column. |
| **resonance** (optional profile) | Empty at touch 0; independently observed activity/day counts, not an inferred importance score. Preserve the same ID and existing state on re-admission. | [Resonance profile](../docs/resonance.md); no increment on admission or activation; excluded from knowledge hashes and touch budget. |
| **OKF interchange** | On export/import, nonempty type and pinned upstream representation; optional metadata obeys upstream rules when present. | See §3.2; validate round trip. Native storage may use its own types. |

Reader-specific crosswalks belong in [reader mappings](../readers/native-to-common.md). Preserve already supplied native edges and values at touch 0. The [grouping requirement](../core/lifecycle.md#block-grouping) governs deterministic touch-1 enrichment; it does not change canonical identity inputs.

Use **one shared logical record**, even if runtime performance calls for multiple physical indexes. A graph table row and a vector-index entry referencing the same ID are not independent bodies of knowledge. They are materializations over the record. A consumer can read all **recorded** positions without another AI inference or a second import, and can resolve the original source on demand when authorized. Native edges and factual structure can be present immediately; unknown semantic relationships remain unknown until evidenced enrichment is admitted.

### 3.1 What “complete” means

**Entry-point invariance (mandatory):** Given identical source-backed observations, whether an adapter first encounters a node through a title, an AST node, a relationship, or a vector result, it MUST resolve the same canonical knowledge identity and expose the same known common-record values. No entry route may generate a distinct knowledge record or require rebuilding fields through its own retrieval engine. The source-native name, relation, path and numeric value remain individually labeled, with original precision and provenance preserved. **Record once; label deterministically; read through any applicable method.**

Record the **available positional, native structural and identifying values** faithfully at the input boundary; do not require exhaustive extraction of all content or speculative relationships. Never add a title, causal edge, actor, location or meaning not supplied. Missing fields stay unknown. Preserve native path, child order, UTF-8 offsets, explicit attributes and any source-specific field actually admitted, even if no current search method needs them. The **original source remains authoritative outside the index**; a source reference and version/digest suffice for normal source-resolvable JITK use. An implementation **may** retain a full payload in a content-addressed sidecar for offline operation or lossless interchange. If it advertises a **self-contained, lossless export**, that package must actually contain or resolve all claimed source/native bytes; a dangling external pointer does not meet that stronger guarantee. Do not mistake this export requirement for a rule to copy every source into every active knowledge record.

The SDK does not impose a universal AST schema. A deterministic adapter describes source-native structure; UKC records it.

### 3.2 OKF-compatible interchange

Pinned upstream: [OKF v0.3 SPEC.md at 527e81aff55992be21507e97004286789126f88c](https://github.com/open-knowledge-format/open-knowledge-format/blob/527e81aff55992be21507e97004286789126f88c/SPEC.md). The framework requires this representation at interchange, not a particular physical storage schema. A concept export has nonempty type, YAML mapping without duplicate keys, and the producer extension; optional sources, generated, verified, status and stale_after follow upstream definitions. Bundle roots, path resolution and index metadata follow the pinned upstream spec. Do not invent an unavailable resource path or verification event. On interchange, map internal current to stable, deprecated to deprecated and source-changed to stable plus stale_after at the detection instant; the latter does not make the original evidence current. Retain draft where warranted by actual status. Internal lifecycle and access checks remain authoritative.

UKC records MUST have a **valid OKF-compatible representation** on export and import. Use upstream-recognized OKF fields correctly, plus a producer-defined **x-ukc** extension for identity, positions, original native values, evidence and optional sidecar references. The original source body and its exact bytes must remain recoverable **from the authoritative source or a specifically retained copy** when exact reconstruction is claimed; ordinary knowledge records may carry verified references rather than inline bodies. Unknown YAML keys, native fields and unrelated OKF content must round-trip without being silently discarded.

**OKF is the common translation vocabulary and portable packaging, not a semantic extraction service.** Translating observed parser values to an equivalent OKF field/extension is a copy or deterministic mapping; it does not make an LLM think about their meaning. If a destination representation cannot express a native source value, preserve it losslessly in a native extension or sidecar and report limited direct query support. Do not manufacture equivalent meaning.

An illustrative asset (not a normative upstream OKF schema, and digest placeholders are intentionally not executable fixtures):

~~~yaml
---
type: SourceUnit
title: Example
x-ukc:
  schema: ukc/1
  id: "ukc:v1:<computed-digest>"
  source:
    authority: repo:example
    key: docs/example.md
    version: "sha256:<source-bytes-digest>"
  kind: heading
  values: {title: Example}
  location:
    status: known
    basis: parser
    path: ["document", "heading[0]"]
    spans: [{unit: utf8-byte, start: 0, end: 10}]
  relations: []
  proximity: [{space: "lexical-hash-512/rust-scanner-v1", status: unknown, vector: null}]
  native: {storage: inline}
  evidence: {source_sha256: "<source-bytes-digest>"}
---
# Example
~~~

A “knowledge graph” with an OKF note containing only a generated summary but not the original supplied structure does not meet this contract.


## 3.3 Authoritative KP schema — consolidated construction and validation reference

This is the single normative logical KP schema (UKC/1) for Papers I–III, the SDF and its implementation chapter. The earlier capture table and the following expanded definitions are one contract. No language, database, graph engine, parser, encoder, orchestration mechanism or physical layout is prescribed. Other documents elaborate methods and conformance; they do not establish parallel KP schemas. Research hypotheses do not become implementation requirements merely by appearing in a paper.

### Logical types and cardinality

A record is a mapping. Text is Unicode; integers and real numbers preserve source precision; native typed values retain their type (including binary, decimal, time, ordered collections and null). An implementation can use native columns, edges, indexes or keyed records, provided it can expose the same logical record. Field names below describe logical meaning, not compulsory column names. Existing equivalent mappings remain valid. Required identity fields cannot be null. For other fields preserve observed values; distinguish unknown, unavailable, not applicable, known empty and actual zero. Absence must never be made into a factual claim. Do not use placeholder coordinates, fabricated hashes or zero vectors.

| Logical field | Type / cardinality | Construction and validation |
|---|---|---|
| schema | string, exactly one | Literal ukc/1. |
| id | string, exactly one | UKC-ID-1, recompute from six identity inputs below. |
| source | mapping, exactly one | authority, key and version are nonempty strings; preserve native source identifiers, verified digest, original locator, retrieval routes, realm and access requirements when available. Version denotes the observed original, not ingestion time. |
| kind | string, exactly one | Honest source-native unit kind, not an invented universal AST type. |
| native unit key | string, exactly one | Recoverable stable source-adapter unit key, plus producer normalization version. May be carried in native metadata or identity metadata. Legacy aliases and stable logical-unit/supersession mappings are preserved where available. |
| location | mapping or equivalent native values | Status, basis, version, coordinate units, original source and internal positions. Preserve all supplied spans, native paths, parent paths, depth, sibling order, anchors, offsets and alternate verified coordinates. |
| relations | zero or more relation records | Subject, predicate, target ID or unresolved locator, origin, qualification, evidence, native direction/order/attributes. Retain multiplicity and native label. Known empty is distinct from unknown coverage. |
| proximity | available lexical/fuzzy descriptors and zero or more vector records | Literal inputs or resolvable references; declared compatible spaces and status; vectors only when actually computed or supplied. Additional mathematical descriptors may be retained with profile, input evidence and provenance. |
| values | mapping | Preserve native names, titles, literal typed values, attributes, flags and order; accepted explanatory knowledge may be represented in the governed discovery payload. Do not discard unfamiliar fields. |
| native | mapping | Parser/source adapter identity and version, full supplied native structure, ordering, diagnostics, attributes and payload or verified lossless reference. Preserve native identifiers but distinguish process-local IDs from durable identity. |
| evidence | mapping | Original source/version, available source and span SHA-256, verification basis and coordinates, parser identity/version, accepted observation/finding provenance and qualification. Distinguish observed evidence, mathematical leads, interpretation, and authorized decisions. |
| lifecycle | logical state | Admission stage 0; assessment and accepted changes per rules below; current/stale/deprecated state and historical evidence retained or recoverable. No physical column requirement. |
| evolution | conditional profile | Author/source and machine-owned discoveries, logical digest, successful independent assessment baselines, granularity, canonicalization and profile versions. Preserve accepted deltas, evidence and ownership. Existing native mappings are valid. |
| temporal | available native values and relations, optional additive profile | Observed event/validity/revision times and units, time zone or explicit uncertainty, sequence, revision/parent references, supersession, derivation, invalidation and provenance when supplied. Distinguish event time, observation time, recording time and effective validity. Do not infer occurrence identity from time/author alone. No new mandatory temporal store or index. |
| resonance | optional learned-use profile | Independent state keyed by the same ID, initially empty, activity cue and dated eligible observations; profile and scoring metadata where applicable. |
| extensions | optional namespaced additive mappings or native equivalents | Preserve unknown values on read/write/interchange. Extensions cannot replace, redefine, restrict or discard any canonical field, identity, relationship meaning, ownership rule or available source-native observation. |

### Exact construction rules

1. Identity: take the ordered six strings ["ukc/1", authority, source key, observed source version, native kind, native unit key]. Encode compact UTF-8 JSON with no spaces and literal non-ASCII Unicode, escaping JSON quotes, backslashes and control characters. SHA-256 the exact bytes; prepend ukc:v1: to the lowercase hexadecimal digest. Declare adapter normalization/version; never derive identity from a temporary path, database row ID or process-local parser ID. Preserve existing legacy aliases; source revision changes the canonical identity even where logical unit content remains unchanged. Do not conflate evidence-span equivalence with identity.
2. Source and location: preserve original evidence and permission boundary. Exact UTF-8 byte ranges are zero-based, end-exclusive. Other ranges declare basis, unit, version, and verification. Verify bounds and digest against actual original bytes; preserve native hierarchy and alternate coordinates. Unverified clues are unresolved leads. A locator is not an access grant; check current authorization separately. Original sources remain authoritative; a retained source body is optional and must not be repeated merely to fill each KP.
3. Native structure and values: faithfully capture all supplied observations, including parser diagnostics, native IDs and attributes, order, typed values and original links. Preserve native data losslessly inline or by verified reference. A summary is not a substitute for actual observations. Keep the parser's real kind and unit grain; a source can have multiple KPs. Do not require AST, graph and vector copies as separate bodies of knowledge.
4. Relation record: subject canonical ID, predicate, target canonical ID or unresolved locator, origin, qualification, evidence, and available direction, ordinal, native attributes, source version, actor/time and provenance. Record observed native containment, references and links at admission; preserve distinct parallel edges. Canonical shared predicates and meanings are in [Core Vocabulary](../CORE_VOCABULARY.md), including contains, part_of, references, derived_from, supports, contradicts, supersedes, invalidates, requires, implements, tests, verifies, governs, authorizes, executes, emits, observes, aligns_with and deviates_from. Normalize only proven equivalence, including inverse direction; preserve unknown native predicates. Similarity is a candidate, not proof of causality, equivalence or dependency. No invented endpoint or edge to satisfy a completeness quota.
5. Proximity record: identify each space with nonempty ID, dimensions, exact encoder algorithm/version, tokenization/Unicode/preprocessing, stop words, sign convention, input policy, normalization, numeric representation and source-content/input digest where applicable. Preserve actual vector values or a lossless compatible reference and explicit status. Validate dimensionality, finite values, declared normalization, profile compatibility and digest. Unknown/not computed is not a zero vector. Lexical/hash, n-gram, semantic and other descriptors may coexist; none blocks other access routes. Never compare incompatible spaces, even if dimension or historical name matches. Return candidates with canonical IDs and original evidence route. Read-time mathematical outputs can remain ephemeral.
6. Evidence and evolution: use actual source/version/span bytes for integrity. Independent author/source and accepted machine discovery digests track ownership; a logical digest covers authoritative fields and accepted discoveries, excluding derived access, gate state and resonance. Declare canonicalization, algorithm, granularity and profile/version; retain successful assessment baselines separately. Do not equate physical byte hash with logical knowledge hash. Accepted discovery content includes explanatory knowledge, evidence references, qualification and actor/provenance; retain durable findings independently of disposable projections. Distinguish established observations, accepted qualified interpretation, proposals, open questions and contradictions.
7. Lifecycle: native parse/emit is independent. Writer admits at touch 0, preserving observed values and existing state on repeat admission. Deterministic enrichment adds supported structure/access at touch 1 only if useful; assessment may be a no-op. Accepted substantive intelligence deltas occupy touches 2 and 3 through the controlled writer boundary; first eligible delta may follow a no-op deterministic assessment. The writer owns stage transitions; after 3 freeze core and grow outward. Reads, computation, retries, no-ops, maintenance and resonance do not spend touches. Commit accepted delta, evidence, links and stage atomically; reconcile uncertain writes; source change opens a new epoch. Mark affected declared dependents stale, not false; do not cascade through similarity by default. Preserve accepted discoveries and source history through reconstruction.
8. Temporal and execution observations: capture actual native events, decisions, intended outcomes, requirements, plans, dependencies, actions, traces, results, measured usage, verification and changes using the same identity/source/kind/values/relations/evidence contract when those are the source-native items. Preserve distinct occurrences, chronology and competing evidence. A workflow template is not a run; proposal is not authorization; execution is not acceptance. Record unavailable usage as unknown, not zero; retain native units, accounting basis and provider semantics. Temporal graphs, graph differences, critical-path computations, routing, statistical inference and execution control are methods over records or external native state, not required KP fields or persistent representations.
9. Resonance, if supported: initialize empty; preserve on re-admission; activation is read-only; reinforce only genuinely successful independent retrieval, not resonance-only retrieval, admission or periodic increments. The daily-bucket-v1 profile retains activity cue and UTC date with positive count, rejects invalid/future observations and declares scoring/tokenization/tie rules. Keep experience independent of truth, hashes and touch budget. See [profile](../docs/resonance.md).
10. Interchange: pinned OKF v0.3 at 527e81aff55992be21507e97004286789126f88c. Nonempty type, valid YAML mapping without duplicate keys, standard optional metadata according to upstream, x-ukc for the common logical record. Preserve unknown keys and native values across round trip. A self-contained lossless export must carry or resolve its claimed native/source bytes. Map current to stable, deprecated to deprecated, source-changed to stable plus stale_after at detection, and draft where warranted. Native storage does not have to be YAML.

### Paper and framework coverage (not additional schemas)

| Authority | Coverage in this record |
|---|---|
| [Paper I](../research/paper.md) | One identity, independent location/relation/proximity, source evidence, selective retrieval, qualified discoveries, reconstruction, optional experience and capture-boundary evidence. |
| [Paper II](../research/paper-2.md) | Composable computation over common IDs and available descriptions; immediate, expanded, generative, transferable and ephemeral value; temporal reasoning, cross-domain application and qualified transfer. Computation and transient investigation are not new records unless admitted as source-backed knowledge. |
| [Paper III](../research/paper-3.md) | Mission, intent, planning, execution, verification, dependencies, actual events and resource measurements can be source-native knowledge items using existing typed values and qualified relations. Critical path, orchestration and intelligence allocation are not compulsory storage structures. |
| [SDF](../SDF/README.md) | Native capability preservation, source access, admission, enrichment, maintenance, public operations, conformance and operational evidence. |
| [SDF implementation chapter](../SDF/IMPLEMENTATION-VERIFICATION-AND-LESSONS.md) | Stable evidence rather than process-local IDs; distinguish source access from corruption; preserve native observations and retrieval profiles; independently verify actual record identity, coverage, health and method outcomes. |

### Acceptance of one complete KP

A reviewer MUST be able to reconstruct the identity from its six inputs; resolve the exact authorized original and verify its version/span; recover every supplied native field and its order/types; distinguish known from unknown values; traverse recorded relationships without inventing targets; consume available lexical/vector descriptions with declared compatible profiles; distinguish source facts and accepted findings from candidate scores; verify applicable lifecycle and integrity gates; export/import without losing values or unknown extensions; and reach the same canonical identity through each supported access method. Test actual stored data, not merely successful commands or presence of columns. Report unsupported methods, missing evidence, incomplete coverage and uncomputed vectors explicitly. A record is not required to have every conceivable descriptor, edge or optional profile to be complete. Completeness means faithful capture of all available applicable values and honest missing-state reporting, not exhaustive extraction or a mandatory enrichment pass.

Physical implementations may add indexes, typed fields, native relationships, partitions, caches and domain-specific extensions. They MUST NOT introduce a replacement logical KP schema or make a target-specific field compulsory for all UKC/1 implementations. Any incompatible change to the shared contract requires explicit authorized schema evolution, not a silent implementation choice.

