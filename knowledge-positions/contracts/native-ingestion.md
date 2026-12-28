---
type: MarkdownDocument
title: "Native ingestion contract — Parse → Emit"
---
# Native ingestion contract — Parse → Emit

[SDF guide](../SDF/README.md) · Build: [scanner/emitter recipes](../docs/implementer-guide.md#recipe-a--universal-scanner) · Verify: [scanner/emitter checklist](../conformance/scanner-emitter-checklist.md)

For the full newcomer explanation, architecture and runtime diagrams, Knowledge Positions boundary, and LLM-independent background operation, see [Understanding JITK](../docs/jitk-architecture-and-ingestion.md).

## Purpose and scope

JITK makes existing information available for discovery, retrieval and intelligent use. Original sources are authoritative; database representations are reconstructable projections. This contract describes native ingestion when an application uses a Scanner and a destination-specific Neuron Connector. It does not make ingestion infrastructure a requirement of the standalone Knowledge Positions SDK.

## Architecture

```text
Scanner ────────> Neuron Connector ────────> Storage
 Parse                  Emit                  Store
```

- **Scanner:** universal, destination-independent. Scans sources, parses using established native parsers and supplies everything the parser produces.
- **Neuron Connector:** destination-specific. The emitter itself, not a container for a separate mapper, writer or receiver. Serializes supplied information losslessly as required by the destination's native interface and emits it.
- **Storage:** stores information using its native capabilities and acknowledges its own writes.

Different destinations can use different Neuron Connectors with the same Scanner. The calling host may supply a file, collection of sources, directory, repository or configured full-source scope through the same scan entry point; native watchdogs or host write events can aggregate/deduplicate requests without an LLM. The scanner accepts the requested source scope and faithfully parses it, rather than investigating which knowledge positions a consumer changed. Batch/scope selection belongs to the application; it is not a new ingestion stage.

## Universal Access — source-facing boundary

Source discovery (human, host or LLM) identifies the authoritative resource; Universal Access exposes that resource to the Scanner through its natural interface. Access is logically before parsing and may continue on demand during parsing or later resolution. It is not a third ingestion function or a required separate process. An LLM may investigate an unavailable source and identify an authoritative alternative with explicit provenance; ordinary opening, enumeration, reading, streaming, seeking and parsing need no generative inference.

For reference-oriented access, parse the accessible original or its ordinary transient browser, viewer, stream or native reader representation; do not require a separately retained source replica. Preserve native identity, version where available and resolvable positions. Ordinary temporary buffering is permitted. This guidance does not change the lossless native-ingestion contract below or the optional retention policy of the common knowledge record. Reuse established access libraries and native interfaces before writing substitutes. Examples (not requirements): Arrow Object Store in Rust for remote/local objects, HTTP clients, browser DOM, PDF document objects, native office interfaces and database drivers. Their actual interoperability and resource costs require experimental evidence.

## Touch 0 — ingest versus reference

**Ingest:** Store native parsed information in a retrievable storage location. **Reference:** Leave native parsed information retrievable at its original location. Native means information produced by the native parser. Everything else at Touch 0 remains identical.

## Functional contract: Parse → Emit

There are two ingestion functions: parse and emit. Serialization is part of emitting, not a separate transformation or mapping stage. The Neuron Connector is a pass-through, not a knowledge processor.

If the scanner supplies ten properties, all ten must reach storage. Preserve supplied values, types, structure, ordering, relationships, coordinates, diagnostics, metadata and binary information. Do not filter, truncate, summarize, normalize away information, interpret, infer, enrich or choose which properties matter. Use native serialization where available; any representation change must preserve the supplied information. Do not substitute debug strings or original source copies for information lost in serialization. Do not claim fidelity for information the native interface cannot expose.

## Runtime

```mermaid
sequenceDiagram
    participant S as Scanner
    participant N as Neuron Connector
    participant D as Storage
    S->>S: Parse
    S->>N: Complete native parser output
    N->>D: Native write
    D-->>N: Native acknowledgement
    Note over N,D: Ingestion complete
```

On successful native acknowledgement, the operation ends. No read-back, verification query, extra confirmation write, admission record, separate receipt report or acknowledgement processor belongs in this path. Ordinary exception handling applies only when required: handle native errors (including a failed final flush when the chosen native interface buffers output); retry when the destination establishes that the prior write had no effect and is retryable; do not blindly replay an unknown outcome. Preserve the destination's authorization boundaries.

Use the destination's established efficient native write mechanisms. Do not introduce per-record requests or commits when native batching can preserve the same information. Performance is an implementation acceptance concern, not an additional runtime stage.

**Operational batching is not knowledge grouping.** The emitter may stream, buffer losslessly, apply backpressure, and bound batches by bytes, record count, elapsed time, source completion or native capacity. A transport chunk is not necessarily a database transaction; choose native bulk/streaming and commit boundaries for the actual destination, not the parser's event boundaries. Batching merely delays or combines delivery of unchanged observations; it must not classify, consolidate, discard, infer or alter the supplied data, identities, ordering or provenance. For example, waiting for a ZIP parser's end-of-source output before committing the supplied entries is operational buffering, not interpreting the archive as a knowledge group. A supported streaming native write may receive those entries sooner. Do not require a whole corpus to finish before committing independently available sources; bound memory and latency and disclose partial availability honestly. No universal batch size, per-source transaction requirement or fixed commit interval is prescribed.

## Knowledge Positions boundary

The KP Writer independently creates representative Knowledge Positions from the native parsed information, whether retrievable at its original location or in a storage location. The KP Enricher independently maintains and enriches those records. Neither participates in native ingestion; ingestion does not wait for either. The SDK's shared-identity, location, relation and proximity contracts apply to the knowledge representation, not as a filter on native parser output.

## Different perspectives, one architecture

| Perspective | Description |
|---|---|
| Architecture | Scanner → Neuron Connector → Storage |
| Functional | Parse → Emit |
| Runtime | Parser output → Native write → Storage acknowledgement |
| Runbook | Execute the Scanner with the appropriate Neuron Connector and destination. |
| Environment | Where the Scanner, Neuron Connector and destination are installed, configured and invoked. |
| Implementation | Native parsing, lossless serialization and native writes. |

A command, MCP tool or host integration can invoke the same capability; these are execution paths, not new ingestion architectures.

ETL and ELT are useful industry comparisons, but neither precisely describes this ingestion contract. Retire “Parse → Transform → Emit” and “Receive → Map → Emit” as functional descriptions of this path. Receiving and serialization are inherent in emitting. Do not introduce a separate mapper or writer into ingestion.

## Permanent mission

Speed beats everything. Sources are durable. Projections are disposable. Losing the database should be an inconvenience, not a disaster. If rescanning is faster than recovery, rescan. The database is a map of the knowledge, not the knowledge itself. Ingestion should be so fast and ordinary that the human never needs to think about it.

**Parse → Emit.**

## Status

This is the agreed architecture contract, not a claim that a particular installed Scanner, Neuron Connector or database deployment conforms to it. Implementation and conformance evidence must be established separately. Historical examples of direct SDK capture or native-to-common projection remain distinct from this native ingestion path.
