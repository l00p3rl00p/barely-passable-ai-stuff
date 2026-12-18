# Universal native extractor

Canonical, target-independent native extraction crate, `jitk-extractor`. Consumers implement their own emission/storage; this crate does not create KPs or select a database.

Relocated without alteration from the exact previously released native adapter source pin. A newer experimental revision is retained separately in Git history; it is not silently applied to the existing parser observation identity. The storage-independent [native serialization crate](../serialization/) is the companion, not a second extractor. Maintain parser source here only. Historical release builds retain their exact original source revisions and digests; see the [Ladybug runbook](../../../research/ladybug/RUNBOOK.md).

## Update 2026-12-09: newest revision promoted

Correction to the paragraph above: the newer revision is now applied. `extract.rs` is byte-identical to quatrus-scratchpad `cf670206:archive/jitk-native-source/extractor-review/extract.rs` (the newest revision; the coordinator checked it independently). What it adds:

- ODF packages (odt, ods, odp) through the office package path.
- `.dic` as text.
- Container signatures sniffed from the bytes before the filename is used: RTF, OLE compound, PDF, ZIP or office package, and images.
- Strictly decoded text under any extension. Unknown binary input stays explicitly unsupported.

Crate requirements are the newest releases, with no exact pins (user rule). `pdfium-render` uses `pdfium_8125` with its default features off, because the installed PDFium library is 8125. Moving to the newer 8179 binding needs that library downloaded.

The runtime records this revision as its parser identity (`runtime/src/admit.rs` PARSER). Sources whose stable observation digest is unchanged are re-admitted as `extractor_updated` and keep the identity they recorded.

The archive's `RED_TEAM.md` lists capability limits, not open defects; they still apply:

- Images: dimensions only.
- PDF: text only, no OCR.
- DOCX and office packages: XML parts only.
- The browser adapter has no hard deadline on the whole process.
