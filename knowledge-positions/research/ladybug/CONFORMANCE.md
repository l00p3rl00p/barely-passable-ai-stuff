# Native conformance — Ladybug candidate (2026-11-29)

**Disposition: partial implementation, not UKC/1 core certified and not production stable.** Pin ef80c4049d0fecd153160aac1173fb20bae0d056. No mock target used. Runtime Python 3.12, real-ladybug 0.15.3.

**Latest rerun:** UKC-02 fails full-corpus observed-edge integrity; see [current comparative evidence](REAL-CORPUS-TEST.md). Prior results below are historical and not current certification.

## Requirement-by-requirement

| ID | Result | Actual evidence / residual gap |
|---|---|---|
| UKC-01 | Partial pass | Native location, heading exact name, lexical, relationship and native cosine return canonical IDs; test exercises common retrieval and original resolution, not every route against shared fixtures. |
| UKC-02 | Partial pass | Native AST/Markdown hierarchy materialized and real directed Markdown links observed. Missing independent Start/End touch-1 grouping suite, additional grouping and malformed stream cases. |
| UKC-03 | Incomplete | x-ukc YAML export and retained native observations exist; pinned OKF round-trip import and arbitrary metadata preservation not executed. |
| UKC-04 | Partial pass | Missing native name/span/vector explicitly null or unknown; unresolved relation locators not fully modeled. |
| UKC-05 | Pass on local fixture only | Two sources, 14 records at touch 0, no LLM/vector dependency, immediate search. Universal scanner integration, concurrent background accessibility, oversized inputs unverified. |
| UKC-06 | Partial pass | Markdown link observed immediately after both sources available; native direction and href evidence tested. No shared seven-source proof. |
| UKC-07 | Partial pass | Verified evidence quote, category, qualification and expected version; duplicate and conflict rejected, stage 2/3 then frozen; native evidence edge and searchable prose, same-ID replay. No semantic entailment proof or outward growth after freeze. |
| UKC-08 | Partial pass | Deterministic SHA-256 signed 512-vector profile, native array cosine and missing-vector repair. No external put_vector profile validation or cross-language parity. |
| UKC-09 | Partial pass | Lexical lead and directed neighbor resolution implemented; original historical investigation replay unavailable. |
| UKC-10 | Partial pass | changed-source stale exact read rejected; rescan marks prior version inactive and reports unresolved findings; no verified cross-version relocation or history preservation after full reset. |
| UKC-11 | Partial pass | Native scoped reset/rebuild restored same-version accepted discoveries and touch state. Full recovery/failure/concurrency suite incomplete. |
| UKC-12 | Unverified | No independent equivalent language/vector implementation tested. |
| UKC-13 | Partial pass | Actual mismatched root/authority rejected; path containment and OS boundary. Per-principal/source ACL and multi-tenant security not implemented. |
| UKC-14 | Partial pass | AST and CommonMark native readers plus CSV/text/JSON/opaque; full shared cross-source tests not executed. |
| UKC-15 | Blocked | Original OpenKC/GPS executable proof absent (SDF itself notes missing historical probe). |
| UKC-16 | Incomplete | Generic CommonMark and qualified enrichment demonstrated, but no specific Woburn location attribute crosswalk and exact fixture replay. |
| UKC-17 | Blocked / incomplete | Original seven-source runner absent; no HTML DOM, cookbook/web source characterization against shared fixture. |
| UKC-18 | Partial pass | On-disk reset/rebuild restored committed same-version discoveries, but no independent two-cold-run evidence question protocol. |
| UKC-19 | Partial pass | Actual native parser observations retained separately, basic byte offsets; no full native crosswalk fidelity proof across all types. |
| UKC-20 | Incomplete | Native adjacency and vector integrity checks executed; all 12 graph algorithms / cross-language detached graph views not exercised. |

## Independent red team

First pass observed scope leak with alternate root, missing link/title lookup, accepting an open question, conflicting operation-ID silently ignored, vector corruption invisible to audit, stale-source candidate, journal pre-commit ambiguity, resonance loss on knowledge reset. Corrected: scope binding and migration refusal, observed link+heading lookup, quote/qualification and duplicate conflict, native vector audit/repair, currency, durable commit marker and explicit reconciliation, preserve learned-use state. Second agent run confirmed root/authority, exact title, link, missing-vector repair, stale resolution, question rejection, quote-based finding/link, op conflict, reset/replay and resonance preservation. It also verified actual stdio MCP initialization and typed tool discovery in both host and consumer modes.

Further independent findings: link reconciliation after separate source scans, stale referenced discoveries in searchable access, pending journal diagnostics. Subsequent implementation now reconciles link targets after each scan and rescan, marks stale referenced findings unresolved during rescan, removes those explanations from access calculations, reports pending journal in live status and offers explicit admin native-outcome reconciliation. Repeated local lifecycle verification after these changes. These corrections are NOT a claim of comprehensive adversarial security, concurrency, or crash-fault certification.

Independent actual native uniqueness violation during an enrichment transaction rolled back projected findings and touch. Pending journal remained durable; explicit reconciliation is implemented. Full crash window suite not executed.

Numerical resonance independent test: query rust graph, A=0.6931471805599453 (2 today), B=-0.34657359027997275 (1 yesterday), C excluded; rust A=0.34657359027997253. Same-process explicit retrieval receipt and duplicate retry tested. Cross-session receipt and source-independence provenance unverified.

## Framework feedback

- Universal deficiency, not target-specific: SDF conformance/characterization.md, Reproduction status, explicitly says conformance/probes/shared_record_examples.py and conformance/probes/original_openkc_gps_probe.py absent. Restore original fixture/replay runners and portable expected outputs, without changing contracts. No framework edits in this candidate.
- Target/environment limitation: Ladybug Python binding parameter crash on long strings; HNSW extension URL inaccessible. Native cosine is available; no fallback database. Separate Rust extractor source accessible through GitHub but private checkout and Rust compiler unavailable. No replacement scanner claim.
- Target decisions: source scope bound to one DB, typed native property graph, exact native cosine, durable journal, explicit unresolved rather than speculative cross-version relocation; no daemon. Scope binding and durable journal are not proposed universal requirements.
- Remaining implementation obligations, not SDF defects: universal scanner integration, full grouping, OKF interchange round trip, cross-version rebind, native health breadth, source adapters, profile validation/assessment gates, admin schema reset, full portable fixtures and graphs.

## Regression

Existing framework tests: 20 passed, 2 skipped (pytest). Target fixture: 2 integrated unittests passed (multiple native assertions). No CI triggered. See RUNTIME.txt for captured output. Legacy schema independently executed on real Ladybug and returned its five tables. No original files or saved user DBs modified.

Third independent retest confirmed corrected separate-source link scan, stale referenced discovery exclusion and unresolved maintenance diagnosis, and status/reconciliation following the native duplicate-key failure. It identified duplicate journal acceptance on aborted operation-ID retry. Corrected by sequential attempt folding; added the actual native duplicate-PK failure/reconcile/retry regression verifying exactly one committed journal event.
