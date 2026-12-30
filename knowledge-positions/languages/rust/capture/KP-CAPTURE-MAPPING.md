> Historical RC2.1 experimental mapping; not the active RC3 Capture selection. Reproduce against the tagged RC2.1 source, not the RC3 shared path.

# Xberg → Knowledge Positions capture mapping

**Architecture decision — December 29, 2026 (RC2.1).** Save-everything was a successful discovery phase. Now select knowledge deliberately at the structured Xberg boundary, before the in-memory OKF translation. Select known knowledge, retain required OKF metadata, and route everything else to diagnostics. Keep the executable mapping in Rust (`select_knowledge` in [src/lib.rs](src/lib.rs)); this document explains it, not a separate mapping configuration.

## Initial mapping

| Native input | Knowledge destination / purpose |
|---|---|
| Access evidence (authority, source locator/key, original digest, version), MIME and extraction method | Identity, source, provenance, lifecycle, resolution |
| Native content before the OKF wrapper | Source lexical value; actual extracted text. Source evidence remains retrievable in its designated location |
| Chunks: content, kind, embedding and compatible profile | Group KP lexical/vector; bind vector to its actual input |
| Chunk positions, order, heading hierarchy, page spans, node and image IDs | Location / relationships; distinguish original byte positions from extracted-text, page and bounding-box coordinates |
| Structured document nodes, typed text/attributes, hierarchy, annotations, source IDs | Native-unit identity, lexical, location, containment and observed links |
| Code structure, signatures, names, symbols, imports, exports, comments, docstrings, body and line/byte spans | Code KPs, lexical, AST/location, graph, dependency and algorithmic traversal |
| Code chunk metadata, context, symbols, errors affecting structure | Location, graph and evidence; duplicate content is not a second authoritative representation |
| Table cells, pages, elements, formulas, form fields, image/annotation data where supplied | Native type, values, coordinates, relationships and resolution |
| Archive children, URIs and revisions | Containment, source identity, relation, temporal evidence |
| Source-authored metadata, titles, names, timestamps, language, version, schema, format-specific source coordinates and relationships | Core metadata, lexical, temporal and provenance |
| Existing recorded use observations, relationship/revision evidence and retrieval feedback | Resonance and algorithmic traversal; no invented use history or trace dependency |
| OKF required fields and UKC extension | In-memory exchange only, do not store a second copy |
| Complement: parser warnings, counts, timings, metrics, redundant representations, unmapped fields | Existing diagnostic tracing only; no normal knowledge storage |

The first code mapping covers common structured fields and an initial set of format-specific fields from the pinned [Xberg 1.1.0 document type](https://docs.rs/xberg/1.1.0/xberg/types/extraction/struct.ExtractedDocument.html), [metadata](https://docs.rs/xberg/1.1.0/xberg/types/metadata/struct.Metadata.html) and [chunk metadata](https://docs.rs/xberg/1.1.0/xberg/types/extraction/struct.ChunkMetadata.html), plus the actual code-intelligence payload from [run 52622734319](https://github.com/l00p3rl00p/barely-passable-ai-stuff/actions/runs/52622734319). Format-specific coverage is a starting point, not verified complete. New or omitted values go to diagnostics until inspection supports promotion. Selected structure that does not yet appear in actual KPs is a writer mapping gap, not evidence of completion.

## Real experiment

Run the existing JSON destination for Markdown, Rust, TypeScript, Python and Word (DOCX). Remove both legacy observation payloads from this experiment before construction. Record each actual input's selected knowledge, diagnostic remainder, actual positions, vectors and stage timing in the experimental JSON output. The selected input and remainder are inspection evidence only; they are not additional persistent production representations. Compare fields and identify values in the remainder that should become KPs, or selected input that the current writer has not projected. Adjust the executable mapping and repeat.

The old full JSON parser result was 7,850 bytes for a 49-byte Rust source, with the same 256-dimensional vector also on a group. Its second hex payload was the original 49 bytes. Hex encoding is reversible, not hashing. Do not retain these encoded payloads merely to support OKF. The actual cryptographic source version, canonical ID and any necessary verification/profile digests have different purposes; assess the need to store or derive each before removing them.

**Implementation scope:** JSON experiment first, normal native storage unchanged until consumers such as resolve, enrichment, native observation, link planning, maintenance and resonance read the required evidence from KPs/designated retrieval location. Do not count trace as knowledge. The real JSON experiment does not prove native read or search non-regression. No new production JSON store, parser, mapper service or tracing switch.
