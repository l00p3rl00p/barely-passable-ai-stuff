---
type: MarkdownDocument
title: "3. One logical record: the representation contract"
---
## 3. One logical record: the representation contract

**Authoritative KP schema:** this document is the single implementation-neutral construction and validation reference. See §3.3 for the consolidated field definitions and cross-paper coverage.

**Construction examples:** [Knowledge Position Writer Cookbook](../docs/kp-writer-cookbook.md) — generic Python/Rust examples, parser fidelity and first-write acceptance; the schema remains normative.

[SDF guide](../SDF/README.md) · Next: [lifecycle and grouping](../core/lifecycle.md) · Build: [writer recipe](../docs/implementer-guide.md#recipe-c--target-kp-writer)

**Lightweight by design.** The active knowledge record stores the identity, source/version locator, existing positional values and native relationships—not a duplicate of the source body or an exhaustive set of inferred connections. Deterministic capture is cheap; **on-touch enrichment** is selective. Untouched items remain lightweight. When an investigation reveals a useful, evidence-backed relation or attribute, it is added to the same identity. Existing native edges remain available; unrelated items are not enriched merely because one item was touched.

Every successfully admitted knowledge item has **one common logical knowledge record** under a stable identity. Record the available source-native navigational values once with a resolvable pointer to the authoritative original. The common record is an addressable map of knowledge, **not a requirement to duplicate the source body or precompute every future relationship**. Any separately retained source copy is optional for normal JITK access and has its own retention policy. The fields provide the data on which structural, relational, lexical and vector methods operate; the SDK MUST NOT require three separately filled position objects. If a value needed by a particular method is unavailable, that method reports the missing value rather than blocking admission, constructing an alternate representation or launching a conversion chain. A single source can contain many items. The natural grain is source-adapter-defined: file, symbol, AST/DOM node, document section, message, event, paragraph, observed relation or qualified finding.

**Complete capture reference.** The following table and capture rules are the authoritative checklist for a writer. Detailed identity, vocabulary and reader documents explain their respective mechanisms; they do not create additional hidden capture obligations.

**Minimum UKC/1 logical fields** (not a mandated programming-language struct or physical DB schema):

| Field | Data type | Requirement | Value and storage definition |
|---|---|---|---|
| **schema** | See §3.4 | Required | Required string: `ukc/1`; Framework constant. |
| **id** | See §3.4 | Required | Required canonical string, shared by all methods; [UKC-ID-1](../core/identity.md): compact UTF-8 JSON of the ordered six strings (schema, authority, source key, observed source version, native kind, native unit key), SHA-256, existing `ukc:v1:` prefix. Preserve recoverable native unit key and producer normalization version; retain legacy_id aliases for historical records and logical-unit aliases/supersession links when available. Compare exact bytes and digest. |
| **source** | See §3.4 | Required | Required mapping: authority/owner, source key, observed version/digest; preserve available route, realm and access requirements; Source resolver; verify source version and current authorization separately from identity. |
| **kind** | See §3.4 | Required | Required honest native item kind; Parser or source adapter; never impose a universal AST. |
| **location** | See §3.4 | As applicable; see §3.4 | Known source and internal structural coordinates, basis, version, verification and units; unknown/not applicable otherwise. Preserve verified alternate coordinates, paths, parent paths, depth and sibling order when supplied.; Native parser/resolver. Exact UTF-8 byte spans are zero-based/end-exclusive; other systems declare units. Unresolved locator is a lead, not exact evidence. |
| **relations** | See §3.4 | As applicable; see §3.4 | Zero or more observed or qualified relations with subject, predicate, target ID or unresolved locator, origin, qualification, evidence, native direction/order/attributes. Known empty differs from unknown.; Native source or qualified delta; [vocabulary](../CORE_VOCABULARY.md) and [relation rules](../core/relations-and-enrichment.md). |
| **proximity** | See §3.4 | As applicable; see §3.4 | Available lexical/fuzzy inputs; zero or more vectors tagged with compatible space and explicit status. For a declared vector profile, retain space ID, dimensions, encoder algorithm/version, tokenization/Unicode/preprocessing, stop words, sign convention, input policy, normalization, numeric representation and source-content digest where applicable. Unknown values never invented.; Native values or declared encoder; no compulsory encoder or LLM. |
| **values** | See §3.4 | As applicable; see §3.4 | Mapping of supplied names, titles, literal typed fields, attributes, flags, and order; preserve casing and precision.; Parser/source metadata; compare values and provenance. |
| **native** | See §3.4 | As applicable; see §3.4 | Faithful native structural metadata and source/version reference; preserve all supplied fields, diagnostics, ordering and payload (or verified lossless reference).; Actual parser output; verify unindexed fields too, report limited direct query support. |
| **evidence** | See §3.4 | As applicable; see §3.4 | Source version, available original byte/span digests, parser identity/version, coordinates, accepted finding/event provenance.; Reader with actual bytes computes digests at admission or deterministic enrichment; declare stage; never fabricate. |
| **lifecycle** | See §3.4 | As applicable; see §3.4 | Admission 0; deterministic and intelligence enrichment per [lifecycle](../core/lifecycle.md).; Verify repeated admission, transition and budget. Logical requirement, not an added mandatory physical column. |
| **resonance** (optional profile) | See §3.4 | Optional | Empty at touch 0; independently observed activity/day counts, not an inferred importance score. Preserve the same ID and existing state on re-admission.; [Resonance profile](../docs/resonance.md); no increment on admission or activation; excluded from knowledge hashes and touch budget. |
| **OKF compatibility** | See §3.2 | Required | When represented as OKF, nonempty type and pinned upstream representation; optional metadata obeys upstream rules when present.; See §3.2; validate representation fidelity. Native storage may use its own types. |

Reader-specific crosswalks belong in [reader mappings](../readers/native-to-common.md). Preserve already supplied native edges and values at touch 0. The [grouping requirement](../core/lifecycle.md#block-grouping) governs deterministic touch-1 enrichment; it does not change canonical identity inputs.

Use **one shared logical record**, even if runtime performance calls for multiple physical indexes. A graph table row and a vector-index entry referencing the same ID are not independent bodies of knowledge. They are materializations over the record. A consumer can read all **recorded** positions without another AI inference or a second admission, and can resolve the original source on demand when authorized. Native edges and factual structure can be present immediately; unknown semantic relationships remain unknown until evidenced enrichment is admitted.

**Custody and identity:** the source identity/version and coordinates remain the same for reference and ingestion. A native observation identifier, where implemented, identifies the associated observation/retained information rather than the KP itself. Reference resolves the original or referenced location; ingestion resolves the JITK-designated stored location. Neither mode changes the logical KP or requires duplicate storage. See the [Native custody decision](native-ingestion.md#architectural-decision-native-custody-and-retrieval).

### 3.1 What “complete” means

**Entry-point invariance (mandatory):** Given identical source-backed observations, whether an adapter first encounters a node through a title, an AST node, a relationship, or a vector result, it MUST resolve the same canonical knowledge identity and expose the same known common-record values. No entry route may generate a distinct knowledge record or require rebuilding fields through its own retrieval engine. The source-native name, relation, path and numeric value remain individually labeled, with original precision and provenance preserved. **Record once; label deterministically; read through any applicable method.**

Record the **available positional, native structural and identifying values** faithfully at the input boundary; do not require exhaustive extraction of all content or speculative relationships. Never add a title, causal edge, actor, location or meaning not supplied. Missing fields stay unknown. Preserve native path, child order, UTF-8 offsets, explicit attributes and any source-specific field actually admitted, even if no current search method needs them. The **original source remains authoritative outside the index**; a source reference and version/digest suffice for normal source-resolvable JITK use. Where native ingestion or offline retention is required, preserve the applicable native information through the existing authorized retention mechanism. Do not copy every source into every active knowledge record or introduce a projection backup requirement.

The SDK does not impose a universal AST schema. A deterministic adapter describes source-native structure; UKC records it.

### 3.2 OKF-compatible construction

Every Knowledge Position MUST be constructed as an OKF v0.3-compatible logical record from inception, at KP Writer admission (Touch 0). Construct the recognized OKF fields and existing x-ukc extension directly, retaining Location, Relation, Proximity and Resonance and all unmapped native information (Other). No intermediate incompatible KP, subsequent KP-to-OKF translation stage, or mandatory Markdown/YAML physical storage is permitted. Native serialization and database storage preserve this logical record. Validate the first written record and readback against the pinned OKF representation and original native values; maintenance expands the same record without losing fields.

Pinned upstream: [OKF v0.3 SPEC.md at 527e81aff55992be21507e97004286789126f88c](https://github.com/open-knowledge-format/open-knowledge-format/blob/527e81aff55992be21507e97004286789126f88c/SPEC.md). The framework requires compatibility at initial construction, not a particular physical storage schema. An OKF concept representation has nonempty type, YAML mapping without duplicate keys, and the producer extension; optional sources, generated, verified, status and stale_after follow upstream definitions. Bundle roots, path resolution and index metadata follow the pinned upstream spec. Do not invent an unavailable resource path or verification event. On interchange, map internal current to stable, deprecated to deprecated and source-changed to stable plus stale_after at the detection instant; the latter does not make the original evidence current. Retain draft where warranted by actual status. Internal lifecycle and access checks remain authoritative.

UKC records MUST have a **valid OKF-compatible representation** at the knowledge representation boundary. Use upstream-recognized OKF fields correctly, plus a producer-defined **x-ukc** extension for identity, positions, original native values, evidence and optional sidecar references. The original source body and its exact bytes must remain recoverable **from the authoritative source or a specifically retained copy** when exact reconstruction is claimed; ordinary knowledge records may carry verified references rather than inline bodies. Unknown YAML keys, native fields and unrelated OKF content must survive writing, reading and representation without being silently discarded.

**OKF is the common construction vocabulary and representation, not a semantic extraction service.** Translating observed parser values to an equivalent OKF field/extension is a copy or deterministic mapping; it does not make an LLM think about their meaning. If a destination representation cannot express a native source value, preserve it losslessly in a native extension or sidecar and report limited direct query support. Do not manufacture equivalent meaning.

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

| Field | Data type | Requirement | Value and storage definition |
|---|---|---|---|
| schema | string, exactly one | As applicable; see §3.4 | Literal ukc/1. |
| id | string, exactly one | As applicable; see §3.4 | UKC-ID-1, recompute from six identity inputs below. |
| source | mapping, exactly one | As applicable; see §3.4 | authority, key and version are nonempty strings; preserve native source identifiers, verified digest, original locator, retrieval routes, realm and access requirements when available. Version denotes the observed original, not ingestion time. |
| kind | string, exactly one | As applicable; see §3.4 | Honest source-native unit kind, not an invented universal AST type. |
| native unit key | string, exactly one | As applicable; see §3.4 | Recoverable stable source-adapter unit key, plus producer normalization version. May be carried in native metadata or identity metadata. Legacy aliases and stable logical-unit/supersession mappings are preserved where available. |
| location | mapping or equivalent native values | As applicable; see §3.4 | Status, basis, version, coordinate units, original source and internal positions. Preserve all supplied spans, native paths, parent paths, depth, sibling order, anchors, offsets and alternate verified coordinates. |
| relations | zero or more relation records | As applicable; see §3.4 | Subject, predicate, target ID or unresolved locator, origin, qualification, evidence, native direction/order/attributes. Retain multiplicity and native label. Known empty is distinct from unknown coverage. |
| proximity | available lexical/fuzzy descriptors and zero or more vector records | As applicable; see §3.4 | Literal inputs or resolvable references; declared compatible spaces and status; vectors only when actually computed or supplied. Additional mathematical descriptors may be retained with profile, input evidence and provenance. |
| values | mapping | As applicable; see §3.4 | Preserve native names, titles, literal typed values, attributes, flags and order; accepted explanatory knowledge may be represented in the governed discovery payload. Do not discard unfamiliar fields. |
| native | mapping | As applicable; see §3.4 | Parser/source adapter identity and version, full supplied native structure, ordering, diagnostics, attributes and payload or verified lossless reference. Preserve native identifiers but distinguish process-local IDs from durable identity. |
| evidence | mapping | As applicable; see §3.4 | Original source/version, available source and span SHA-256, verification basis and coordinates, parser identity/version, accepted observation/finding provenance and qualification. Distinguish observed evidence, mathematical leads, interpretation, and authorized decisions. |
| lifecycle | logical state | As applicable; see §3.4 | Admission stage 0; assessment and accepted changes per rules below; current/stale/deprecated state and historical evidence retained or recoverable. No physical column requirement. |
| evolution | conditional profile | As applicable; see §3.4 | Author/source and machine-owned discoveries, logical digest, successful independent assessment baselines, granularity, canonicalization and profile versions. Preserve accepted deltas, evidence and ownership. Existing native mappings are valid. |
| temporal | available native values and relations, optional additive profile | Optional | Observed event/validity/revision times and units, time zone or explicit uncertainty, sequence, revision/parent references, supersession, derivation, invalidation and provenance when supplied. Distinguish event time, observation time, recording time and effective validity. Do not infer occurrence identity from time/author alone. No new mandatory temporal store or index. |
| resonance | optional learned-use profile | Optional | Independent state keyed by the same ID, initially empty, activity cue and dated eligible observations; profile and scoring metadata where applicable. |
| extensions | optional namespaced additive mappings or native equivalents | Optional | Preserve unknown values on read/write/interchange. Extensions cannot replace, redefine, restrict or discard any canonical field, identity, relationship meaning, ownership rule or available source-native observation. |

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
10. Interchange: pinned OKF v0.3 at 527e81aff55992be21507e97004286789126f88c. Nonempty type, valid YAML mapping without duplicate keys, standard optional metadata according to upstream, x-ukc for the common logical record. Preserve unknown keys and native values across round trip. Exact source evidence must remain resolvable from the authoritative source or an authorized retained copy. Map current to stable, deprecated to deprecated, source-changed to stable plus stale_after at detection, and draft where warranted. Native storage does not have to be YAML.

### Paper and framework coverage (not additional schemas)

| Authority | Coverage in this record |
|---|---|
| [Paper I](../research/paper.md) | One identity, independent location/relation/proximity, source evidence, selective retrieval, qualified discoveries, reconstruction, optional experience and capture-boundary evidence. |
| [Paper II](../research/paper-2.md) | Composable computation over common IDs and available descriptions; immediate, expanded, generative, transferable and ephemeral value; temporal reasoning, cross-domain application and qualified transfer. Computation and transient investigation are not new records unless admitted as source-backed knowledge. |
| [Paper III](../research/paper-3.md) | Mission, intent, planning, execution, verification, dependencies, actual events and resource measurements can be source-native knowledge items using existing typed values and qualified relations. Critical path, orchestration and intelligence allocation are not compulsory storage structures. |
| [SDF](../SDF/README.md) | Native capability preservation, source access, admission, enrichment, maintenance, public operations, conformance and operational evidence. |
| [SDF implementation chapter](../SDF/IMPLEMENTATION-VERIFICATION-AND-LESSONS.md) | Stable evidence rather than process-local IDs; distinguish source access from corruption; preserve native observations and retrieval profiles; independently verify actual record identity, coverage, health and method outcomes. |

### Acceptance of one complete KP

A reviewer MUST be able to reconstruct the identity from its six inputs; resolve the exact authorized original and verify its version/span; recover every supplied native field and its order/types; distinguish known from unknown values; traverse recorded relationships without inventing targets; consume available lexical/vector descriptions with declared compatible profiles; distinguish source facts and accepted findings from candidate scores; verify applicable lifecycle and integrity gates; verify OKF-compatible representation without losing values or unknown extensions; and reach the same canonical identity through each supported access method. Test actual stored data, not merely successful commands or presence of columns. Report unsupported methods, missing evidence, incomplete coverage and uncomputed vectors explicitly. A record is not required to have every conceivable descriptor, edge or optional profile to be complete. Completeness means faithful capture of all available applicable values and honest missing-state reporting, not exhaustive extraction or a mandatory enrichment pass.

Physical implementations may add indexes, typed fields, native relationships, partitions, caches and domain-specific extensions. They MUST NOT introduce a replacement logical KP schema or make a target-specific field compulsory for all UKC/1 implementations. Any incompatible change to the shared contract requires explicit authorized schema evolution, not a silent implementation choice.


## 3.4 Canonical logical data structure (normative)

This section fixes the portable field names, nested value types, representations and validation semantics of the logical KP. It is part of the same UKC/1 schema, not a second schema. A physical implementation may use any lossless native representation. An existing interface with equivalent field names or split fields MUST provide a deterministic mapping to these logical values; it need not rewrite its database. This section does not assert existing implementations already provide all mappings.

### Type notation and universal encoding

- String = Unicode scalar sequence, serialized as UTF-8; Nonempty = string with at least one non-whitespace character. Preserve case and Unicode exactly unless a declared normalization explicitly applies.
- ID = string matching ^ukc:v1:[0-9a-f]{64}$; Digest = exactly 64 lowercase hexadecimal SHA-256 characters, without a prefix. SourceVersion = nonempty opaque string; SHA-256-based source versions use sha256: followed by Digest.
- UInt = nonnegative integer, exact; Int = signed integer, exact. Bool = true or false. Number = finite numeric value with declared precision; no NaN or Infinity in portable numeric arrays. Decimal and arbitrary precision integers must remain exact.
- Date = Gregorian ISO 8601 YYYY-MM-DD; Instant = RFC 3339 timestamp including offset, preserving available precision. Native time without a verified offset retains its original literal and basis; do not fabricate a UTC instant.
- T? means T or null. T[] is an ordered sequence, including empty; Map<T> is a mapping of unique string keys to T. A field marked R is required in the canonical logical projection; O is optional and omitted when unavailable. Null denotes unavailable/unknown only where allowed. Null supplied as a literal native value is not an unavailable field. Explicit status accompanies nullable position/observation values when interpretation matters. Missing optional fields do not imply false, zero, empty or not applicable.
- NativeValue = null, bool, exact integer, finite real, string, ordered sequence of NativeValue, mapping of string keys to NativeValue, or lossless typed value. A type not directly represented by the transport is encoded with an explicitly identified native type and lossless value, e.g. binary as base64 bytes, arbitrary precision decimal as exact decimal string with scale, non-string-keyed maps as ordered typed key/value pairs, and nonfinite native floats as identified typed literals. Do not interpret an arbitrary source mapping as a type tag merely because its keys resemble one; the type descriptor is part of the transport mapping. Preserve ordering where source-native; do not round-trip numeric values through a lossy generic float. No universal native parser payload format is imposed.
- In the tables below, a named structure is defined by its own table; Map<NativeValue> deliberately accepts source-native attributes and registered extensions, not undocumented substitutes for core fields. Unknown fields from an existing record or OKF asset survive losslessly. Known core field names retain their meanings. Arrays maintain order, and duplicate logical observations are not removed just because their values match.

### KP root

| Field | Data type | Requirement | Value and storage definition |
|---|---|---|---|
| schema | string | R | Exactly ukc/1. |
| id | ID | R | Recomputed from source.authority, source.key, source.version, kind, unit_key and schema. |
| source | Source | R | Authority and exact source revision; not a derived-index locator in place of the original. |
| kind | Nonempty | R | Native unit kind; source, heading, function, event etc. are examples, not an exhaustive enum. |
| unit_key | Nonempty | R | Stable adapter-defined unit key, recoverable for identity recomputation. |
| normalization | Nonempty | R | Producer normalization profile/version for the identity inputs. |
| location | Location | R | Exact observed positions, or explicit unavailable state. |
| relations | Relation[] | R | All recorded relations in the represented record scope; empty does not imply exhaustive coverage. |
| relations_truncated | Bool | O | True if this response is paginated or otherwise bounded. Omission is not proof of complete relation coverage; a full-record validator requires confirmed coverage. |
| proximity | Proximity | R | Available descriptions and computed profile state. |
| values | Map<NativeValue> | R | Native named literal values, e.g. name, title, lexical, attributes, flags and order; preserve original labels/types. |
| values_status | Status or Nonempty | O | Describes availability/coverage of values, not the truth of the values. Existing documented status strings may be mapped. |
| native | NativeObservation | R | Complete supplied native payload or verified reference. |
| evidence | Evidence | R | Source and span integrity, and verification provenance. |
| lifecycle | Lifecycle | R | Authoritative stage and source currency information. |
| findings | Finding[] | O | Accepted intelligence discoveries only; empty if established none. Unaccepted proposals remain separately qualified. Existing equivalent governed payload mapping allowed. |
| evolution | Evolution | O | Conditional ownership-sensitive profile; required when claiming that profile. |
| temporal | Temporal | O | First-class temporal position; retain available observed times in native fields or this typed profile, without duplication. |
| resonance | Resonance | O | Optional learned-use profile. |
| legacy_id | Nonempty or Nonempty[] | O | Historical alias(es), never mislabeled as UKC-ID-1. |
| extensions | Map<NativeValue> | O | Producer-qualified additive data only. |

Status for portable missing-state fields: known, recorded, unknown, unavailable, not_applicable, partial, or not_recorded. For computed vectors also allow queued, failed, absent and stale. The existing absent/not_recorded states are not actual zero or empty. Producer-specific status may be retained alongside a deterministic mapping to these meanings; if unmappable report unknown and preserve the original. Lifecycle currency and finding qualification have separate types.

### Source

| Field | Data type | Requirement | Value and storage definition |
|---|---|---|---|
| authority | Nonempty | R | Stable owning namespace, independent of temporary storage or connection name. |
| key | Nonempty | R | Normalized source identity within authority; preserve original native identity separately if different. |
| version | SourceVersion | R | Observed exact version used for identity; never replace with latest at resolution. |
| locator | Locator? | O | Original resolvable address; may derive from authority/key through declared resolver. |
| routes | Locator[] | O | Alternate authorized routes to the same source/version, not substitutes. |
| realm | Nonempty | O | Native access realm or namespace. |
| access | Map<NativeValue> | O | Source-native requirements and restrictions, not credentials or a grant. |
| native_id | NativeValue | O | Original source identifier, if distinct from key. |
| attributes | Map<NativeValue> | O | Original source metadata. |

**Locator**

| Field | Data type | Requirement | Value and storage definition |
|---|---|---|---|
| url | Nonempty | O | Actual original URL. |
| path | Nonempty | O | Actual original path. |
| native_id | NativeValue | O | Source-native address or identity. |
| resolver | Nonempty | Conditional | Declared resolver when needed to interpret address or native ID. |
| authority | Nonempty | O | Owning namespace. |
| key | Nonempty | O | Source identity within authority. |
| version | SourceVersion | O | Exact observed revision. |
| realm | Nonempty | O | Actual access realm. |
| mode | Nonempty | O | Declared source custody/access mode. |
| status | Status or documented native status | Conditional | Explicit unresolved status when only a clue is known. |
| attributes | Map<NativeValue> | O | Preserve native locator attributes. |

A known locator must contain a usable address or native identity with a resolver. An unresolved locator may retain only the observed clue and explicit unresolved status. Source authority/key and configured resolver can suffice for local originals. Never serialize credentials.
### Location and coordinates

| Field | Data type | Requirement | Value and storage definition |
|---|---|---|---|
| status | Status | R | known requires at least one verified coordinate or anchor; unknown/unavailable/not_applicable cannot claim verified coordinates. |
| basis | Nonempty | O | Native parser, source anchor, verified span or other declared basis; required for an asserted coordinate, whether in this field or coordinate metadata. |
| unit | Nonempty | O | Unit of primary span, required when span is present; utf8-byte is the standard byte unit. |
| span | [UInt, UInt]? | O | Exactly two offsets, start inclusive/end exclusive for UTF-8 bytes; start <= end; check against source bounds. Other coordinate conventions explicitly declare boundary semantics. |
| spans | Coordinate[] | O | Alternate or multiple verified ranges, preserve exact order and meaning. |
| path | NativeValue[] | O | Ordered native structural address, no invented hierarchy. |
| parent_path | NativeValue[]? | O | Native parent's path when supplied. |
| depth | UInt | O | Observed native depth, basis declared. |
| sibling_order | UInt | O | Native sibling ordinal, base declared. |
| anchors | Locator[] | O | Original structural anchors, source-bound. |
| version | SourceVersion | O | Coordinate version; defaults to this record's source.version only for coordinates on that same source. |
| verification | Verification | O | Actual verification of positions, not a promise. |
| attributes | Map<NativeValue> | O | Native positional metadata including columns, page/region, DOM and time coordinates. |

**Coordinate**

| Field | Data type | Requirement | Value and storage definition |
|---|---|---|---|
| unit | Nonempty | R | Actual coordinate unit; utf8-byte for exact byte offsets. |
| basis | Nonempty | R | Native parser, source anchor or verified coordinate basis. |
| version | SourceVersion | R | Exact source revision to which coordinates apply. |
| status | Status | R | Actual availability and verification state. |
| range | Two-element ordered array of exact native values | Conditional | Start/end in declared units; required if range is the chosen representation. UTF-8 byte ranges use UInt and are half-open. |
| anchor | Locator | Conditional | Actual anchor when anchor is the chosen representation. |
| values | Map<NativeValue> | Conditional | Native coordinate values when native coordinates are the chosen representation. |
| boundary | Nonempty | O | Declared boundary semantics, e.g. half-open. |
| ordinal_base | UInt | O | Actual ordinal base. |
| source | Source or Locator | O | Source if distinct from containing record. |
| verification | Verification | O | Actual coordinate verification. |
| attributes | Map<NativeValue> | O | Native coordinate metadata. |

At least one of range, anchor or values is required for a known coordinate. Verified ranges declare ordering and units. Preserve line/column, page rectangles, time spans and native structural range types. Character positions declare Unicode code points, UTF-16 code units or other actual basis; never equate them silently.
### Relation

| Field | Data type | Requirement | Value and storage definition |
|---|---|---|---|
| subject | ID | R | Canonical subject. |
| predicate | Nonempty | R | Shared predicate or faithfully retained native label. |
| target | ID? | R | Canonical object if resolved; null only when an unresolved target_locator is present. |
| target_locator | Locator | O | Actual source/native clue when unresolved; may coexist with verified target. |
| origin | Nonempty | R | Native observation, deterministic derivation, accepted discovery or other identified producer; preserve exact origin. |
| qualification | Nonempty | R | Observed, derived, accepted/verified or other explicitly declared epistemic status. Candidate/proposed/disputed are distinct from accepted facts; preserve native qualification. |
| evidence | RelationEvidence | R | Actual supporting source/version, reference, observation or finding; no fabricated evidence. |
| direction | directed or undirected | O | Default directed subject to target when no contrary native declaration; reciprocal views are not a second factual assertion. |
| order | UInt? | O | Native ordinal, nullable if unknown. |
| native_predicate | Nonempty | O | Original label before proven canonical normalization. |
| attributes | Map<NativeValue> | O | Native edge fields, weights, order basis and multiplicity information. |
| edge_key | Nonempty | O | Stable native relation identity when supplied; do not collapse parallel relationships. |

**RelationEvidence**

| Field | Data type | Requirement | Value and storage definition |
|---|---|---|---|
| source_version | SourceVersion | Conditional | Actual source revision supporting relation. |
| source | Source | O | Supporting original source. |
| child_key | Nonempty | O | Native child unit key. |
| href | string | O | Original observed link literal. |
| references | EvidenceRef[] or verified reference mapping | O | Resolvable supporting evidence. |
| operation_id | Nonempty | O | Accepted operation identity. |
| actor | Nonempty | O | Actual actor. |
| observed_at | Instant | O | Actual observation time. |
| verification | Verification | O | Actual verification result. |
| attributes | Map<NativeValue> | O | Retained native evidence. |

**EvidenceRef**

| Field | Data type | Requirement | Value and storage definition |
|---|---|---|---|
| id | ID | Conditional | Existing referenced KP identity. |
| source | Source | Conditional | Original source/version for reference. |
| location | Location | Conditional | Source-bound evidence coordinates where applicable. |
| locator | Locator | Conditional | Verified original source locator. |
| span_sha256 | Digest | O | Digest of actual original evidence span. |
| qualification | Nonempty | O | Evidence qualification. |
| role | Nonempty | O | Role of evidence in observation or finding. |

A qualified relation requires at least one actual resolvable supporting observation/reference. Native child_key plus source_version in a source-bound relation is valid evidence. EvidenceRef requires an existing ID, source/version with location, or verified locator. Unsupported candidates remain leads, not accepted graph facts.
### Proximity

| Field | Data type | Requirement | Value and storage definition |
|---|---|---|---|
| status | Status | R | Availability of recorded proximity descriptions, not semantic correctness. |
| lexical | NativeValue? | O | Actual literal lexical input/descriptor or verified reference; can map to values.lexical without duplication. |
| fuzzy | Map<NativeValue> | O | Native fuzzy descriptors with declared algorithm/profile and input basis. |
| profiles | VectorProfile[] | O | Zero or more named compatible vector profiles, independent of each other. |
| candidate_input | Nonempty | O | Recorded binding to the input/knowledge digest and profile; never fabricate from output alone. |
| deterministic_assessment | Nonempty | O | Actual rule/version and completed assessment if available. |
| attributes | Map<NativeValue> | O | Additional declared mathematical descriptions or native values. |

VectorProfile:
| Field | Data type | Requirement | Value and storage definition |
|---|---|---|---|
| method | Nonempty | R | e.g. vector, ngram_vector, semantic_vector; extensible. |
| space | Nonempty? | R | Exact compatible space ID; null only for an unavailable/unconfigured profile. |
| status | Status | R | recorded means actual values or verified lossless reference exist; absent, queued, stale, failed etc. explicitly distinct. |
| dimensions | UInt? | R | Positive count for recorded vectors; null when unknown, never fabricated. |
| values | Number[] | O | Ordered finite values in declared numeric representation; length equals dimensions. |
| values_ref | Locator | O | Verified lossless vector reference if values not inline. |
| values_sha256 | Digest? | R | Digest of declared canonical numeric serialization when recorded and digest applicable; record serialization/profile. |
| descriptor | VectorDescriptor | O | Required for a recorded space, inline or resolved from the exact immutable declared profile registry. |
| descriptor_ref | Locator | O | Verified immutable profile definition when descriptor not inline. |
| source_content_sha256 | Digest | O | Actual digest of source/knowledge input where applicable. |
| input_binding | Nonempty | O | Profile's declared input binding; preserve actual original/accepted knowledge basis. |

**VectorDescriptor**

| Field | Data type | Requirement | Value and storage definition |
|---|---|---|---|
| space | Nonempty | R | Exact compatible vector-space identifier. |
| dimensions | positive UInt | R | Actual number of components. |
| encoder | Nonempty | R | Algorithm/model identity. |
| encoder_version | Nonempty | R | Exact release or immutable artifact identity. |
| tokenization | Nonempty or Map<NativeValue> | R | Exact tokenization behavior. |
| unicode | Nonempty or Map<NativeValue> | R | Unicode normalization/case handling. |
| preprocessing | NativeValue[] or Map<NativeValue> | R | Ordered steps or declared exact mapping. |
| stop_words | string[] or immutable reference | R | Exact stop word set; empty if none. |
| sign_convention | Nonempty | R | Exact sign behavior. |
| input_policy | Nonempty or Map<NativeValue> | R | Exact selected inputs and composition. |
| normalization | Nonempty | R | Actual normalization, including none. |
| numeric_representation | Nonempty | R | Numeric type and precision. |
| serialization | Nonempty | R | Exact numeric serialization for integrity. |
| model_digest | Digest | O | Actual model artifact digest. |
| attributes | Map<NativeValue> | O | Additional declared profile parameters. |

Declare not_applicable for inapplicable descriptor properties. Unavailable profiles need not have complete descriptors. Compare only compatible spaces and descriptor semantics. Existing top-level vectors.profiles/candidate_input/deterministic_assessment map to these logical fields without duplicating values.
### Native observation

| Field | Data type | Requirement | Value and storage definition |
|---|---|---|---|
| parser | Nonempty? | R | Actual parser/adapter identity, null only if unknown. |
| parser_version | Nonempty | O | Exact version if not already included in parser identity. |
| observation_id | Nonempty? | O | Reference to retained observation, not necessarily a second KP. |
| storage | Nonempty | R | Declared physical/logical representation or mapping (inline, verified_reference, native typed storage etc.); not a mandated engine. |
| value_status | Nonempty | R | Actual availability/coverage, including known partial or not expanded; map documented native statuses. |
| value | NativeValue | O | Faithful complete supplied payload, including null where actually supplied. |
| payload_ref | Locator | O | Verified lossless reference when payload is not inline. |
| payload_asset | Nonempty? | O | Exact portable bundle path, if carried. |
| payload_sha256 | Digest | O | Actual digest of declared canonical payload serialization. |
| completion | complete or partial_or_failed or unknown | O | Real adapter completion state, not guessed. |
| diagnostic | NativeValue | O | Original diagnostics, preserve type and sequence. |
| attributes | Map<NativeValue> | O | Native metadata, ordering, identifiers, types, fields, and available structural observations. |

When the adapter supplies an ordered stream, retain its event order, kinds, original ordinals and payloads exactly (for example parser/payload/completion/diagnostic with payload entries kind/ordinal/payload). No universal AST or event representation is mandated. A complete stored native observation must be recoverable through value or a verified payload reference; a bounded response is not full evidence of preservation.

### Evidence, verification and findings

**Evidence**

| Field | Data type | Requirement | Value and storage definition |
|---|---|---|---|
| source_sha256 | Digest? | R | SHA-256 of actual original bytes; null when unknown. Do not hash a version label as substitute. |
| span_sha256 | Digest? | R | SHA-256 of exact original span bytes; null when unknown. |
| source_version | SourceVersion | O | Observed source revision. |
| references | EvidenceRef[] | O | Actual evidence references. |
| verification | Verification | O | Observed verification state. |
| parser | Nonempty | O | Actual parser identity. |
| parser_version | Nonempty | O | Exact parser version. |
| observations | NativeValue[] | O | Original observed evidence. |
| attributes | Map<NativeValue> | O | Native provenance and metadata. |

**Verification**

| Field | Data type | Requirement | Value and storage definition |
|---|---|---|---|
| status | verified, unverified, failed, unavailable, partial, not_applicable | R | Actual verification state. |
| method | Nonempty | Conditional | Actual method; required for verified claim. |
| version | Nonempty | O | Exact rule/version. |
| checked_at | Instant | O | Actual check time. |
| actor | Nonempty | O | Actual verifier. |
| evidence | EvidenceRef[] | Conditional | Actual evidence required for verified claim. |
| digest | Digest | O | Actual digest checked. |
| details | Map<NativeValue> | O | Native verification details. |

Verify digests whenever original bytes and applicable span are available; missing time/actor remains unknown.
Finding:
| Field | Data type | Requirement | Value and storage definition |
|---|---|---|---|
| operation_id | Nonempty | R | Stable operation identity for accepted delta and retry deduplication. |
| category | discovery or critical_insight or investigation | R | Existing contribution category, or documented mapping from native category. |
| explanation | Nonempty | R | Human-readable substantive knowledge, not only an edge or score. |
| structured_delta | NativeValue | O | Additional typed useful knowledge. |
| evidence | EvidenceRef[] | R | At least one actual supporting source reference. |
| qualification | Nonempty | R | Accepted qualified observation/interpretation, not unreviewed proposition. |
| source_version | SourceVersion | R | Expected target source version, must match at admission. |
| actor | Nonempty | R | Bound by authorized writer, not assumed from text. |
| accepted_at | Instant | O | Actual acceptance time when recorded. |
| relations | Relation[] | O | Supported associated relationships, same schema. |
| attributes | Map<NativeValue> | O | Original finding metadata; existing equivalent native representations retained. |

Finding scope is the containing KP unless another explicit target ID is recorded. Multiple categories may be preserved as additional typed values. A bare unresolved question is not automatically an accepted finding. An independently addressable qualified finding uses the same KP root when materialized as a distinct knowledge item.

### Lifecycle and evolution

**Lifecycle**

| Field | Data type | Requirement | Value and storage definition |
|---|---|---|---|
| touch | integer enum 0, 1, 2, 3 | R | Actual writer-controlled lifecycle stage. |
| status | current, source_changed, stale, deprecated, historical, draft or documented native equivalent | O | Actual currency/status; never claim stale evidence is current. |
| deterministic_assessment | Verification or declared rule/result mapping | O | Actual deterministic assessment, including no-op. |
| supersedes | ID[] | O | Earlier canonical identities superseded. |
| superseded_by | ID[] | O | Later canonical identities superseding this record. |
| epoch | SourceVersion or Nonempty | O | Actual source-version epoch. |
| attributes | Map<NativeValue> | O | Native lifecycle state. |

A verified changed source starts a new epoch; only accepted substantive delta advances intelligence touch. Separate status exposure is allowed if losslessly mapped.

**Evolution**

| Field | Data type | Requirement | Value and storage definition |
|---|---|---|---|
| profile | Nonempty | R | Declared ownership-hash profile. |
| author_sha256 | Digest | R | Actual authoritative projection digest. |
| machine_sha256 | Digest | R | Actual accepted machine payload digest. |
| logical_sha256 | Digest | R | Actual combined logical digest. |
| author_baseline_sha256 | Digest | O | Last successful author assessment digest. |
| machine_baseline_sha256 | Digest | O | Last successful machine assessment digest. |
| logical_baseline_sha256 | Digest | O | Last successful logical assessment digest. |
| granularity | Nonempty | O | Declared unit/section granularity. |
| canonicalization | Nonempty | O | Exact serialization profile. |
| attributes | Map<NativeValue> | O | Native ownership and gate metadata. |

Required fields apply when claiming the optional ownership-hash profile. Its immutable definition specifies exact canonical bytes, ordered inputs, exclusions, hash algorithm and granularity. Baselines are last successful assessments; empty machine state hashes the declared empty representation, never fabricated zero bytes. UKC-ID-1 is independent. Report unsupported profiles explicitly.
For the existing sorted-JSON logical digest pattern, recursively sort mapping keys by Unicode code-point order, preserve array order, use compact UTF-8 JSON with literal non-ASCII and standard escaping, and use the profile's declared exact numeric formatting. Hash the authoritative unit projection and accepted machine payload independently with SHA-256, then hash the compact JSON array of their two lowercase hex digests in author/machine order. An implementation-specific profile must identify the precise projections; this pattern does not silently change an existing producer's canonicalization or machine hash inputs.

### Temporal and resonance

**Temporal**

| Field | Data type | Requirement | Value and storage definition |
|---|---|---|---|
| event_at | Instant? | O | Actual event occurrence time. |
| observed_at | Instant? | O | Actual observation time. |
| recorded_at | Instant? | O | Actual recording time. |
| valid_from | Instant? | O | Verified effective start. |
| valid_until | Instant? | O | Verified effective end; unknown is not proven infinite. |
| native_time | NativeValue | O | Original native time literal/representation. |
| time_basis | Nonempty | O | Actual time basis, zone or uncertainty. |
| sequence | UInt or exact native ordered value | O | Actual event order. |
| revision | Nonempty | O | Actual native revision. |
| parents | ID[] or native source revision references | O | Actual parent revisions. |
| attributes | Map<NativeValue> | O | Native temporal metadata. |

Preserve original precision, zone and meaning; comparable validity bounds must be ordered. Do not merge events by timestamp alone. Temporal relations use Relation; measured work events and plans use ordinary KPs. Preserve start and end as distinct observed events correlated by activity identity; a missing end is unknown/open. Retain native time basis and sequence. Derive durations and interval metrics rather than requiring redundant persisted values.

**Resonance**

| Field | Data type | Requirement | Value and storage definition |
|---|---|---|---|
| profile | Nonempty | R | Declared learned-use profile. |
| observations | Map<Map<UInt>> or losslessly equivalent native events | R | For daily-bucket-v1: nonblank activity cue -> UTC Date -> positive count; initially empty. |
| attributes | Map<NativeValue> | O | Native learned-use metadata. |

Required fields apply when supporting the optional profile. Preserve repeat admission, reject future observations relative to scoring date, increment only eligible independent retrieval. Scoring is declared profile behavior, not truth or a touch. Other profiles declare exact observation and scoring representation.
### Complete minimal fixture (canonical projection)

The fixture below is deliberately a single source-unit KP with no available parser, vectors, or relationships; it tests honest missing-state and exact identity rather than falsely claiming all access methods were exercised. The source fixture is the exact three ASCII bytes abc (no newline). The version and both digests are SHA-256 of those bytes. For this fixture the full source is a native source unit, its byte span is known, and the literal text is supplied. The reference resolver is the accompanying fixture bytes. No optional profile is asserted.

```json
{
  "schema": "ukc/1",
  "id": "ukc:v1:b6a24e8f13474a46caae3c8dd7e7fddba50b5232c9cb4b12251255db423cb8f5",
  "source": {
    "authority": "repo:fixture",
    "key": "abc.txt",
    "version": "sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
  },
  "kind": "source",
  "unit_key": "source",
  "normalization": "fixture-literal-v1",
  "location": {"status":"known","basis":"original-bytes","unit":"utf8-byte","span":[0,3]},
  "relations": [],
  "relations_truncated": false,
  "proximity": {"status":"unknown","profiles":[]},
  "values": {"name":"abc.txt","lexical":"abc"},
  "native": {"parser":null,"storage":"inline","value_status":"recorded","value":"abc"},
  "evidence": {
    "source_sha256":"ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
    "span_sha256":"ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
  },
  "lifecycle": {"touch":0},
  "findings": []
}
```

The identity must equal SHA-256 of the compact JSON array ["ukc/1","repo:fixture","abc.txt","sha256:ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad","source","source"], prefixed with ukc:v1:. For OKF representation wrap this mapping in x-ukc, with nonempty type (e.g. SourceUnit) and original evidence retrievable. This fixture does not demonstrate semantic, graph, parser or full runtime conformance; use actual populated records for those tests.

### Validation procedure (normative)

1. Parse with duplicate-key rejection. Check the root, nested types, cardinality, required fields, finite numbers and declared native encodings. Preserve unknown/additive fields; reject any extension that overwrites canonical semantics.
2. Recompute ID from exact six-string tuple and normalization. Verify source/version and coordinate bounds with authoritative source bytes and current access. Check digest equality against actual bytes. A version mismatch is source_changed, not a successful read.
3. Compare actual supplied native observations, order, types, diagnostic and references against stored/recovered values. Distinguish unavailable data from corrupt retained data. Verify native payload integrity and completeness where applicable.
4. For each relation check canonical subject, resolved target or honest unresolved locator, evidence, native direction/order and qualification. Verify completeness separately from truncated retrieval. Compare actual traversals against known stored edges; never infer semantic meaning from similarity.
5. Validate each recorded vector's exact descriptor compatibility, dimensions, numeric encoding, input binding and values digest. Compute comparison using actual recorded vectors, not generated placeholder values. Unavailable profiles remain unavailable without blocking other access.
6. Verify stage and optional ownership/evolution/resonance profiles against actual state. Reject invalid advances or unauthorized changes. Verify repeat admission is idempotent, source changes handled explicitly, and independently retained accepted findings remain recoverable.
7. Verify portable OKF round trip including unknown extensions, native references and available vector values. Confirm every supported access route returns the same canonical identity. Report unavailable operations as such; presence of a field or a schema declaration alone is not conformance.

### Extension permanence

The canonical field definitions above are the common contract for all present and future compatible implementations. An extension may add descriptions, measurements, types, relationship vocabulary or optional capabilities without changing the canonical values or their meaning. It MUST declare its own producer-qualified identifier and version and round-trip independently. It cannot redefine an existing shared predicate or field, substitute another identity, impose an alternate mandatory representation, or make a target-specific extension necessary for ordinary KP access. Incompatible evolution requires explicitly authorized change to the common contract and a documented compatibility/migration path, not an implementation-local replacement.



### Architectural readiness for demand-driven access

The schema should establish architectural readiness while not interfering in future immediate computational readiness. A valid Touch-0 record need not have every optional vector, token index, graph materialization or resonance value populated. For each supported access capability, preserve sufficient canonical identity, authoritative inputs, evidence and compatible method/profile metadata to compute or reuse it when needed, distinguish missing/unsupported/stale from available values, and resolve results to the same identity. Use native schema/configuration and existing logical fields; this clarification adds no mandatory physical columns or second record. Verify activation after admission without redesign or loss of original evidence, reuse on unchanged inputs, and scoped invalidation when actual dependencies change. See the [application lifecycle](../core/lifecycle.md#application-lifecycle-and-reconstruction-readiness--normative-clarification).
