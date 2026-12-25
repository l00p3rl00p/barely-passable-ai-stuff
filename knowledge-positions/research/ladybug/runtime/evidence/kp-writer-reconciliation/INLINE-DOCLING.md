# Inline Docling substitution — bootstrap MVP

Human direction: replace the existing document parser call with Docling, one parser at a time. No architecture transition. Keep the existing extractor entry point, callback, emitter, storage, writer, enrichment, gateway, service and installer entry point. Preserve existing source identity, bytes, native evidence, completion/error semantics and authorized access. No second parser invocation on a successfully substituted route, no silent fallback, no new service.

## Execute
- [ ] Use upstream Rust docling 2.114.0 (already downloaded and CLI compiled in Actions run 51701862711). Inspect actual pinned library API and hierarchical chunking API; do not guess signatures. Prefer linked Rust library, not a new CLI subprocess.
- [ ] Add the dependency to existing jitk-extractor Cargo.toml and update the existing lockfile using Cargo. Select necessary features only; no unrelated ML/network requirements for Markdown/HTML. Use existing installer/build command, not a new install.
- [ ] Start with Markdown in languages/rust/extractor/extract.rs extract(): replace MarkdownParser invocation with Docling. Keep input bytes and existing receive callback. Map native document structure into the existing output contract without manufacturing byte offsets or discarding native fields. Use native hierarchical grouping where compatible. If the existing callback cannot express Docling output losslessly, report the exact mismatch and make only the minimal necessary boundary adapter, not a downstream redesign. Do not disguise Docling output as pulldown events or PDF pages.
- [ ] Compile and run existing extractor and runtime tests; test actual Markdown source, compare native observations and KP count/content, verify original evidence and relationships. A lower count alone is not success.
- [ ] Repeat one route at a time for HTML (before Tree-sitter dispatch for HTML only) and PDF. Keep all other routes unchanged. Existing native parser routes remain for formats not yet substituted.
- [ ] Install using existing Rust installer in place; verify actual runtime version and parser invocation, ingest five authorized representative sources and inspect clean KPs and readback. Do not reset a live database without explicit approval.
- [ ] Report each item PASS/FAIL/BLOCKED with exact commit, logs and reason. No gateway changes or full OKF/Agent Gateway migration in this MVP.

Experiment branch experiment/okf-docling-real-parse commit 665874c922faf73e054fa73b16cc53291d6af848 corrects the test harness PDF renderer and CLI syntax. Previous failure was harness setup, not demonstrated parser failure. Actual parse/grouping still requires verification. Existing writer grouping corrections 81feeb7 and 8934a39 remain subject to compilation and tests.
