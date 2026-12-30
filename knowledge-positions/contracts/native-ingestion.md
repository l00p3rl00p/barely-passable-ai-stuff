---
type: MarkdownDocument
title: "Native ingestion contract — Parse → Emit"
---
# Native ingestion contract — Parse → Emit

[SDF guide](../SDF/README.md) · Build: [scanner/emitter recipes](../docs/implementer-guide.md#recipe-a--universal-scanner) · Verify: [scanner/emitter checklist](../conformance/scanner-emitter-checklist.md)

For the full newcomer explanation, architecture and runtime diagrams, Knowledge Positions boundary, and LLM-independent background operation, see [Understanding JITK](../docs/jitk-architecture-and-ingestion.md).

## Architectural decision: Native custody and retrieval

**Architectural decision — 2026-12-27: Native custody and retrieval.** Native exists to provide the JITK-designated stored retrieval location for ingested information. Reference retrieves from the original or referenced location; ingestion retrieves from the JITK-designated stored location. The same KPs point to the same relevant parts of the original source, with unchanged identity, provenance and coordinates. Only the retrieval location differs. Native is a logical custody role, not a mandated table, format, second write or physical medium: memory, disk, graph, database or other supported storage are valid. Use existing native capabilities and avoid duplicating information. Both modes are human-selectable features without a framework preference or volume restriction. For example, reference an operational PostgreSQL, Ladybug or wiki graph; ingest stable documentation for repeated fast access or offline local LLM computation. These are examples, not defaults. This decision confirms the historical intent of Native by explicit human authority; see the [older OmniGraph writer](https://github.com/l00p3rl00p/quatrus-scratchpad/blob/303f74cc43849dd194f1c8ebf30429339386732a/jitk/rust-scanner/omnigraph-writer/src/kp.rs) and [schema](https://github.com/l00p3rl00p/quatrus-scratchpad/blob/303f74cc43849dd194f1c8ebf30429339386732a/experiments/omnigraph-installation/schema.pg) for supporting historical evidence.

## Architectural decision — 2026-12-29: select knowledge before OKF

The previous design captured everything the native parser produced. That was deliberately implemented and examined, including the actual RC2.1 JSON write experiment (run [52622734319](https://github.com/l00p3rl00p/barely-passable-ai-stuff/actions/runs/52622734319)). The owner now supersedes the requirement to persist every parser value or emit every field into OKF. Retain full parser capability; specialize the output, not the parsing.

At the structured Xberg output boundary, positively select the fields necessary to construct complete Knowledge Positions (core, location, graph, lexical, vector, resonance, algorithmic traversal, temporal/evidence and necessary OKF metadata). Classify the complement as diagnostics. Keep the mapping in code, not a separately maintained JSON configuration. Use the existing diagnostic tracing controls, not new switches. OKF translates the selected knowledge in memory; Write persists the KPs once in their directly usable native form. Reference and ingestion differ only in the location from which native parsed information is retrievable. Do not create another persistent parser representation or retain the same payload twice. Unknown excluded fields can be reconsidered in maintenance; do not automatically promote them or claim unverified parser coverage.

See the [initial Xberg mapping and experiment](../languages/rust/universal-extractor/KP-CAPTURE-MAPPING.md). The decision supersedes statements in earlier contracts and historical examples that require blanket retention of all parser output; the existing knowledge, source fidelity and access obligations remain. Migration of native read consumers and runtime conformance are separate from the decision.

## Purpose and scope

JITK makes existing information available for discovery, retrieval and intelligent use. Original sources are authoritative; database representations are reconstructable projections. This contract describes native ingestion when an application uses a Scanner and a Neuron Connector. It does not make ingestion infrastructure a requirement of the standalone Knowledge Positions SDK.

## Architecture

```text
Scanner ────────> Neuron Connector ────────> KP Writer ────────> Storage
 Parse                  Emit                 Construct + Write     Acknowledge
```

- **Scanner:** universal, destination-independent. Scans sources, parses using established native parsers and supplies everything the parser produces.
- **Neuron Connector:** shared lossless emission boundary. The emitter itself, not a container for a separate mapper, writer or receiver. Emits selected knowledge and required OKF metadata faithfully in an interoperable representation; excluded parser fields go to diagnostics. Emission is an in-memory information boundary, not an obligatory persistence operation.
- **KP Writer:** constructs the common OKF-compatible Knowledge Positions from all emitted results and persists them through native storage operations.
- **Storage:** stores information using its native capabilities and acknowledges its own writes.

The JITK bundle shares Access, Parse, Emit and KP construction before the destination-specific native write at Touch 0. Where a native serialization interface differs, adapt only the persistence boundary; do not change the supplied observations or canonical KP construction. The calling host may supply a file, collection of sources, directory, repository or configured full-source scope through the same scan entry point; native watchdogs or host write events can aggregate/deduplicate requests without an LLM. The scanner accepts the requested source scope and faithfully parses it, rather than investigating which knowledge positions a consumer changed. Batch/scope selection belongs to the application; it is not a new ingestion stage.

## Universal Access — source-facing boundary

Source discovery (human, host or LLM) identifies the authoritative resource; Universal Access exposes that resource to the Scanner through its natural interface. Access is logically before parsing and may continue on demand during parsing or later resolution. It is not a third ingestion function or a required separate process. An LLM may investigate an unavailable source and identify an authoritative alternative with explicit provenance; ordinary opening, enumeration, reading, streaming, seeking and parsing need no generative inference.

For reference-oriented access, parse the accessible original or its ordinary transient browser, viewer, stream or native reader representation; do not require a separately retained source replica. Preserve native identity, version where available and resolvable positions. Ordinary temporary buffering is permitted. This guidance does not change the lossless native-ingestion contract below or the optional retention policy of the common knowledge record. Reuse established access libraries and native interfaces before writing substitutes. Examples (not requirements): Arrow Object Store in Rust for remote/local objects, HTTP clients, browser DOM, PDF document objects, native office interfaces and database drivers. Their actual interoperability and resource costs require experimental evidence.


### Acquisition scope and method

The human, host or intelligence determines the intended source scope and may express it in any supported form: a single source locator, a selected storage root or collection, an explicit list of locators, or a composition of these. The caller need not enumerate individual members when a native collection operation can do so. Equally, the caller may enumerate sources itself when that is the appropriate way to establish the intended knowledge boundary. Preserve the selected scope, acquisition method, source identities and available version/provenance so the operation can be understood, repeated and reconciled. This is an outcome contract, not a prescribed wire schema, provider list or mandatory discovery algorithm.

- **Storage:** a selected file, folder, repository, bucket, root or other native collection establishes a bounded acquisition scope. Use its ordinary authorized enumeration and read capabilities to acquire all selected members, recursively where applicable. Do not impose an arbitrary traversal-depth restriction on storage enumeration.
- **Individual web resources:** read the supplied authoritative webpage or explicit collection of webpages. A hyperlink observed in a page is not by itself an instruction to expand the acquisition scope. When semantic judgment is needed to identify the intended collection, the human, host or intelligence may discover and select its locators before submitting them to Access.
- **Optional navigation:** bounded hyperlink navigation may be used where an existing authorized access capability or configuration supports it, with explicit scope and depth where applicable. Web crawling was considered, is not implemented at this juncture as part of the shared Access contract, and is not a requirement to implement. Do not build a crawler merely to add a depth parameter.

**Example, not a dependency requirement:** Apache OpenDAL exposes a common interface for storage and individual resource access. Its configured operators have a storage root, listing and recursive streaming enumeration where supported, and read/stat operations; its GitHub service uses the repository Contents API, while its HTTP service exposes read/stat rather than hyperlink crawling. Reuse these or equivalent established native capabilities, verify the actual configured backend's supported operations, source revision selection and authorization, and compose them with other existing access capabilities only where necessary. OpenDAL's documented capabilities do not by themselves establish that a particular JITK implementation has integrated or verified them. See [OpenDAL Rust API](https://docs.rs/opendal/latest/opendal/struct.Operator.html), [GitHub service](https://opendal.apache.org/services/github/) and [HTTP service](https://opendal.apache.org/services/http/).

**JITK's Rust runtime:** OpenDAL is the access library its owner selected (December 20, 2026), as one realization of this contract and not a requirement of it. The host's own configuration supplies routes, scope and limits, and binds existing environment variables or keyring items as credentials; the scanner names no provider. It is off until configured, and no private provider has been verified. See [Universal Access (Rust)](../languages/rust/access/README.md).

Intelligence specifies what to acquire and how to express the acquisition scope; Universal Access executes that selection through existing capabilities; the Universal Scanner parses the acquired sources. No additional ingestion stage is introduced.

## Functional contract: Parse → Emit

There are two ingestion functions: parse and emit. Serialization, when needed, is inherent in emitting, not a separate transformation stage. The Neuron Connector is a pass-through, not a knowledge processor. Emit MUST preserve every selected knowledge property and required OKF metadata, without alteration, and hand the selected result to the KP Writer. Route the complementary fields to optional diagnostics rather than knowledge storage.

Preserve relevant supplied values, types, structure, ordering, relationships, coordinates, provenance and binary information. Do not truncate, summarize, normalize away, interpret, infer or enrich selected information. Use native serialization where available; any representation change must preserve the supplied information. Do not substitute debug strings or original source copies for information lost in serialization. Do not claim fidelity for information the native interface cannot expose.

## Runtime

```mermaid
sequenceDiagram
    participant S as Scanner
    participant N as Neuron Connector
    participant W as KP Writer
    participant D as Storage
    S->>S: Parse
    S->>N: Complete native parser output
    N->>W: All emitted observations
    W->>W: Construct OKF-compatible KPs
    W->>D: Native write
    D-->>W: Native acknowledgement
    Note over W,D: Touch 0 available
```

On successful native acknowledgement, the operation ends. No read-back, verification query, extra confirmation write, admission record, separate receipt report or acknowledgement processor belongs in this path. Ordinary exception handling applies only when required: handle native errors (including a failed final flush when the chosen native interface buffers output); retry when the destination establishes that the prior write had no effect and is retryable; do not blindly replay an unknown outcome. Preserve the destination's authorization boundaries.

Use the destination's established efficient native write mechanisms. Do not introduce per-record requests or commits when native batching can preserve the same information. Performance is an implementation acceptance concern, not an additional runtime stage.

**Operational batching is not knowledge grouping.** The emitter may stream, buffer losslessly, apply backpressure, and bound batches by bytes, record count, elapsed time, source completion or native capacity. A transport chunk is not necessarily a database transaction; choose native bulk/streaming and commit boundaries for the actual destination, not the parser's event boundaries. Batching merely delays or combines delivery of unchanged observations; it must not classify, consolidate, discard, infer or alter the supplied data, identities, ordering or provenance. For example, waiting for a ZIP parser's end-of-source output before admitting fully constructed KPs is operational buffering, not interpreting the archive as a knowledge group. A supported streaming construction/write may admit independently complete units sooner. Do not require a whole corpus to finish before committing independently available sources; bound memory and latency and disclose partial availability honestly. No universal batch size, per-source transaction requirement or fixed commit interval is prescribed.

## Knowledge Positions boundary

**Emit is not persistence.** The KP Writer MUST construct OKF-compatible Knowledge Positions from the collective results of all applicable emitters for the source or independently complete unit. Construction may take place in memory or through lossless streaming/batching. Collectively the resulting KPs MUST preserve every selected knowledge-bearing value, type, structure, order, relation, coordinate and required metadata item. Preserve selected values in the corresponding KP fields or directly addressable native fragments; exclude diagnostic-only and unmapped parser output from the knowledge representation. Persist the constructed KPs using the destination's native operations; a second native write, intermediate persisted parser output, parallel write of the same information, or duplicate dataset is NOT required. If native storage requires fragments, these belong to the same logical representation and must not duplicate its payload. An independently requested native-only retention outcome is a separate use case, not a prerequisite to KP admission. The KP Enricher and Maintainer operate independently after acknowledged Touch 0.

The intended result is the same canonical KPs for the same original source/version and coordinates whether referenced or ingested, and across destinations. Custody selection changes only where original evidence is retrieved. For a destination that cannot represent or retrieve part of the shared result, explicitly report the unsupported capability and affected information; do not claim full preservation or silently change the common record. JITK's own implementation aims to realize all applicable benefits; partial implementations of the framework are possible but must identify their limitations. A storage configuration or safely isolated schema is preferred to an additional code path.

### Concurrent source processing

Independent sources MUST be eligible for concurrent Access, Parse, Emit and KP construction; one source's work need not wait for another unrelated source. Preserve dependencies within each source or independently complete unit. The existing application/MCP may submit a multi-source selection or independent requests through the same interface and reuse established library/host concurrency and the destination's native batching, transactions and concurrency limits. Use one logical write path; native commits may serialize, batch or run concurrently where supported. No fixed thread count, extra MCP operation, new scheduler, duplicate payload write, or whole-scope barrier is required. Make acknowledged KPs available immediately, preserve version/identity and authorization, and report each source's actual outcome. Measure achieved concurrency, memory and elapsed time; do not claim support from asynchronous dispatch alone.

## Different perspectives, one architecture

| Perspective | Description |
|---|---|
| Architecture | Scanner → Neuron Connector → KP Writer → Storage |
| Functional | Parse → Emit |
| Runtime | Parser output → Emitted observations → KP construction → Native write → Storage acknowledgement |
| Runbook | Execute the Scanner with the appropriate Neuron Connector and destination. |
| Environment | Where the Scanner, Neuron Connector and destination are installed, configured and invoked. |
| Implementation | Native parsing, lossless serialization and native writes. |

A command, MCP tool or host integration can invoke the same capability; these are execution paths, not new ingestion architectures.

ETL and ELT are useful industry comparisons, but neither precisely describes this ingestion contract. Retire “Parse → Transform → Emit” and “Receive → Map → Emit” as functional descriptions of this path. Receiving and serialization are inherent in emitting. Do not introduce a separate mapper, intermediate persisted dataset or duplicate native writer into emission; KP construction and native admission belong to the established KP Writer.

## Permanent mission

Speed beats everything. Sources are durable. Projections are disposable. Losing the database should be an inconvenience, not a disaster. If rescanning is faster than recovery, rescan. The database is a map of the knowledge, not the knowledge itself. Ingestion should be so fast and ordinary that the human never needs to think about it.

**Parse → Emit.**

## Status

This is the agreed architecture contract, not a claim that a particular installed Scanner, Neuron Connector or database deployment conforms to it. Implementation and conformance evidence must be established separately. Historical examples of direct SDK capture or native-to-common projection remain distinct from this native ingestion path.
