# Architectural realization and bootstrap recovery

Status: engineering direction; not release acceptance. Preserve PR #30, its original Python functional reconciliation (47 behaviors and 207 unassessed entries), Red Team findings and exact engineering evidence. Merge as an engineering checkpoint only when explicitly authorized; release remains blocked. Architecture is unchanged; component realization failed its intended contract.

## Invariant architecture
1. Universal Access: authorized source identity and provenance.
2. Parse: native structured observations.
3. Emit: lossless OKF-compatible common representation, recognized mappings plus all unmapped information inside OKF extensions (Other). No semantic filtering, intermediate persistence requirement or whole-corpus barrier.
4. Native Structure stores: database, graph, text or memory; native admission immediately.
5. Deterministic processing: construct KP directly in OKF-compatible logical form.
6. Write KP: Location/lexical, Relation, Proximity, Resonance; preserve available values and construct applicable values using existing capabilities, never invent missing evidence.
7. Closure: emission complete, admission complete, outstanding processing complete, KPs written. Touch 0 complete. Processing runs concurrently with incoming information. Touch 1 deterministic enrichment and optional touches 2/3 are independent.
UKC-03 fidelity; UKC-05 immediate ingestion; UKC-11 disposable projections and durable sources/discoveries; UKC-13 authorization; SDF-NATIVE-01 native capabilities; SDF-OPS-01 operations; SDF-RECON-01 reconciliation.

## Environment matrix
| Capability | As-is | To-be / reference | Owned code |
|---|---|---|---|
| Access | existing access | [OpenDAL](https://github.com/apache/opendal) and native access | authorization and invocation |
| Parse | native extractor | [Docling](https://github.com/docling-project/docling.rs) primary; [Tree-sitter](https://github.com/tree-sitter/tree-sitter), [Playwright](https://github.com/microsoft/playwright)/Chromium, ZIP/image and Rust text decoding supplementary where needed | selection and calls |
| Emit | custom serializer/emitter | [OKF Core](https://github.com/W4G1/okf), [RMCP](https://github.com/modelcontextprotocol/rust-sdk) when destination receives MCP; otherwise native interface | lossless mappings and delivery coordination |
| Route | existing gateway | [Agent Gateway](https://github.com/agentgateway/agentgateway) optional | configuration, no new routing engine anticipated |
| Store/process/write | current Rust Ladybug implementation | native destination capabilities; common SDF cookbook | transformation rules, reference statements, smallest missing native capability |
| Diagnostics | existing controls | [tracing](https://github.com/tokio-rs/tracing), supplementary MCP where needed | reusable diagnostics interface |
| Closure | existing receipts | common closure contract | coordination |

External libraries are not owned code; configuration is distinct from writing code. Owned orchestration calls independently upgradeable components through stable contracts; functions callable independently, concurrency preserved, no mandatory separate processes. Compose existing destination MCP and supplementary missing capabilities rather than fork/rebuild; optional gateway unifies interfaces, respecting native ownership and authorization. Generic code is shared. Initial destinations Ladybug, ClickHouse, SQLite, OmniGraph; others may implement their own realizations. SDF cookbook supplies tested SQL, Cypher, Rust recipes and common fixtures; adapt dialect only as necessary. Do not claim native vector support means proximity is implemented.

## Transformation and bootstrap sequence
Each transformation links as-is, to-be, necessary critical path, MVP milestone, risk and response. Preserve original checklist IDs and disposition: resolved (executed evidence), superseded (equivalent outcome proven), outstanding, not applicable (justification); human available to discuss. No silent exclusion. Do not optimize obsolete mechanisms.
- B0 / bootstrap read: existing Rust runtime and intended jitk-knowledge domain. Compare identical desktop/direct HTTP/gateway read probes, exact evidence resolution and timings. Diagnose actual failure boundary; gateway is transport, no Ladybug-specific processing. Risk: confounded environments; record versions, route, domain and errors. Smallest correction then repeat. No substitute DB/service. Bootstrap requires actual read and evidence, not tool listing.
- B1 / cleaner current ingestion: retain extractor, native observation storage, existing writer and runtime. Current admit.rs units() creates a KP per native AST/XML node, Markdown event or other output; existing branch has preliminary Markdown grouping. Review native grouping and representative unit selection before IDs; preserve all observations and exact source bytes, no arbitrary filtering. Fix full block spans and stable parent links, verify lexical values, use native tree hierarchy for AST/XML, preserve meaningful units and diagnostics. Do not assume every native node is a KP or remove native evidence. Start with five actual sources selected from authorized source inventory; compare before/after KP counts, structural coherence, exact readback and retrieval relevance, ingestion time, errors. Use same intended test scope; destructive reset requires explicit approval and source inventory export first. No invented success thresholds or claim that grouping alone fixes gateway. Risk: loss of evidence or identity; verify complete native observation preservation and stable repeat admission. Compile/test before claiming improvement.
- M1 / parse: actual Docling PDF/HTML/Markdown parse, supplementary native capabilities, fidelity and speed. Existing experiment branch experiment/okf-docling-real-parse; inspect actual CI outputs, do not assume successful parse.
- M2 / serialization: OKF Core direct representation and Other, exact native readback; no intermediate incompatible KP or full KP export/import.
- M3 / delivery: RMCP to existing destination MCP if supported, otherwise native interface; optional Agent Gateway; measure throughput and acknowledgements.
- M4 / native admission: use native storage and transaction semantics, independent processing; verify partial failure and closure.
- M5 / cookbook and KP: reusable rules and executable native recipes, all four positional categories, stable identities, clean retrieval, touch 1 independent. Preserve useful existing engineering.
- M6 / portability: Ladybug first, then ClickHouse, SQLite, OmniGraph; reuse generic code, only implement proven missing capabilities. Each destination executes common conformance fixtures. No four-destination prerequisite for bootstrap.
Release requires independent Red Team and functional acceptance; checkpoint is not certification. Record exact commits, test outputs and unresolved findings. Source inventory JSONL only for domain export; ordinary authorized reingestion, no projection backup.

## Immediate code review evidence
PR branch runtime/src/admit.rs units() already includes a preliminary Markdown grouping change: matched non-Start events are skipped as independent units; native observations remain stored. records() still derives lexical text from each retained unit's span, so verify Start-event spans cover complete blocks before treating this as a fix. AST/XML remain per-node; other outputs per observation. This is a candidate mechanism for fragmentation, not proven cause of live retrieval failures. No new runtime change or test result asserted by this document.

## Streaming implementation decision

The governing implementation rationale and production acceptance criteria are in [Streaming ingestion](STREAMING-INGESTION-DECISION.md). Apply them to Parse, Emit and KP Write; no independent intermediate persistence layer. Verify actual parser memory behavior, bounded transport, native acknowledgments and deferred maintenance before claiming MVP.
