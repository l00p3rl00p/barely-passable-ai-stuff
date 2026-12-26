# Universal native extractor

The `jitk-extractor` crate: source bytes in, native parser output out. It creates no KPs and chooses no database. It is used by the [JITK runtime](../../../research/ladybug/runtime/README.md), the [knowledge writer](../knowledge-writer/README.md) and the [serialization crate](../serialization/README.md). The [universal bundle](../universal-extractor/README.md) parses with Xberg instead.

It reads code (Tree-sitter), documents (Docling), Office and ODF packages, images, RTF and plain text. Container signatures are checked before the file name, and unknown binary input is reported as unsupported.

## Limits

- Images: dimensions and metadata only.
- PDF: text only, no OCR.
- DOCX and other Office packages: XML parts only.
- Web page capture has no hard deadline on the whole process.

The runtime records this extractor's identity with each source (`PARSER` in `research/ladybug/runtime/src/admit.rs`); change it there when the output changes.
