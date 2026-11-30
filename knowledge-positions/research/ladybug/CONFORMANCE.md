# Current acceptance report — 2026-11-30

**NO-GO for full SDF certification.** SDF 1.3.0, authoritative main revision `d976840c8b8ff406a2ba8a60cdec73fb702e25af`. Actual Ladybug 0.23.1; pinned universal Rust extractor reused unchanged. Existing branch only. Independent red team and separate scope monitor reviewed corrections. No replacement architecture, parser, shadow knowledge store or CI run. Historical findings below are not current certification.

**[2026-11-30, c6d0eaa] Two rows below are superseded in part:** OR02 "Partial" and OR07 "docs footprint regression". Read the "Addendum 2026-11-30 — c6d0eaa" at the end of this file.

## Executed acceptance checklist

| Requirement | Result and evidence |
|---|---|
| SDF-ID-01 | Pass: actual identity and discovery pin. |
| SDF-MCP-01 | Partial: 27 operation declarations and actual stdio tests; full reader coverage and user's installed MCP unverified. |
| UKC-01 | Partial: exact canonical retrieval and source resolution; not all shared fixtures. |
| UKC-02 | Partial/no-go: SDF and documentation graph audits zero findings; original comparative runs did not complete. |
| UKC-03 | Partial: exact source-backed Unicode Tree-sitter and Markdown OKF native roundtrip, touch and evidence preserved; forged relation denied before admission. Full shared interchange not executed. |
| UKC-04 | Partial: unknown locations and unsupported formats represented explicitly; all fixtures not executed. |
| UKC-05 | Partial: immediate touch-0, zero mandatory LLM on actual corpora; largest original runs incomplete. |
| UKC-06 | Partial: observed and repaired native links; shared proof incomplete. |
| UKC-07 | Partial: accepted findings, idempotence, stage 3 freeze, evidence and touch preservation across verified reset/rescan. |
| UKC-08 | Partial: deterministic native vector, missing-vector repair, profile checks; cross-language parity unverified. |
| UKC-09 | Partial: SDF/Ladybug investigation via MCP and Kit; historical original proof not completed. |
| UKC-10 | Partial: currency, unique structural/span evidence rebinding; ambiguous/stale evidence retained without promotion. |
| UKC-11 | Partial: scoped reset/rebuild reattached accepted enrichments and learned-use state, including corrupt projection; physical reclaim unresolved. |
| UKC-12 | Unverified: independent cross-language parity. |
| UKC-13 | Partial: actual scope/authority and typed authorization tests. |
| UKC-14 | Partial: actual code, HTML, Markdown, text, Word and PDF; not every reader. |
| UKC-15 | Blocked: historical OpenKC/GPS proof runner absent. |
| UKC-16 | Unverified: exact Woburn fixture. |
| UKC-17 | Blocked: original seven-source runner absent; CSV and opaque unsupported by pinned parser, no substitute. |
| UKC-18 | Partial: independent two-database native recovery and exact source replay; not full shared cold-run protocol. |
| UKC-19 | Partial: actual native parser exact readback in tested formats; all native variants not exercised. |
| UKC-20 | Partial: 12 detached NetworkX graph algorithms against actual native topology; every-reader and cross-language crosswalk unverified. |

## Scanner-emitter checklist (1–21)

| # | Disposition |
|---|---|
| 1 | Partial: actual supported formats; unsupported variants fail closed. |
| 2 | Pass on tested native outputs: exact fields/readback. |
| 3 | Pass on tested native outputs: order, coordinates including Unicode. |
| 4 | Pass on tested native relationships; original full-corpus proof incomplete. |
| 5 | Partial: real Word embedded PNG metadata; all binary members not exercised. |
| 6 | Partial: actual malformed Python and PDF runtime failure diagnostic; all variants not exercised. |
| 7 | Partial: native oversized chunk roundtrip; original large corpus scaling fails. |
| 8 | Pass on tested canonical IDs and same physical item. |
| 9 | Pass on tested repeat scans, revised rescans, scoped reset and evidence rebind. |
| 10 | Pass: unchanged pinned Rust adapter compiled. |
| 11 | Pass on executed tests; complete shared suite unavailable. |
| 12 | Pass: actual native Ladybug transactions and reads. |
| 13 | Partial: native failure and authorization tests; all failure cases not executed. |
| 14 | Unverified: actual retryable native failure protocol. |
| 15 | Unverified: uncertain-outcome failure injection; no blind replay in emitter. |
| 16 | Pass on tested native emission: single explicit native transaction per batch; no separate confirmation write. |
| 17 | Pass on tested runtime: no emitted report/shadow payload file. |
| 18 | Pass: receipt belongs to KP writer, not emitter. |
| 19 | Pass on tested boundary: emitter reserves physical native identity only, KP writer updates same row. |
| 20 | Partial: actual timing, storage, RSS measured; no full repeated benchmark distribution. |
| 21 | Documentation updated to distinguish observed behavior and unresolved cases. |

## Operational requirements OR01–OR09

| ID | Disposition |
|---|---|
| OR01 | Partial: native operation boundaries and exact source preservation exercised. |
| OR02 | Partial: same physical item before/after writer, source-span lexical/name references. Root lexical text still overlaps original compressed parser observation where parser supplies it; not a proof of zero duplication for every format. |
| OR03 | Partial: unchanged admission and mapping, no duplicate edge/touch on tested retries; large original comparisons incomplete. |
| OR04 | Partial: single native vector, relation keys and native relationships, multi-evidence ref compaction, actual lossless roundtrip. |
| OR05 | Partial: canonical source-position, lexical, graph and vector retrieval on actual corpora; all readers not tested. |
| OR06 | Partial: independent read-only detection of corrupt native projection/missing edge and authorized repair; all failure cases not exercised. |
| OR07 | **Fail:** docs footprint regression and original comparative corpus noncompletion; no 50 GB proof. |
| OR08 | Partial: independent code review of native boundary, schema, ownership and persistence; no alternate retained dataset or parser, no mandatory LLM; bulk/scale gaps remain. |
| OR09 | Pass on exercised runtime: no auxiliary persisted ingestion or intelligence payload. |

Independent final combined suite: **24/24 passed in 44.636 seconds** (actual extractor, PDFium8125 and native Ladybug). MCP-specific suite 6/6 in 29.945 seconds; final local rerun after caching the unchanged source digest passed 24/24 in 51.424 seconds. Rust adapter unit tests 8 pass, 1 ignored (Chromium). See [corpus evidence](REAL-CORPUS-TEST.md), [MCP evidence](MCP-CONFORMANCE.md), and [implementation](IMPLEMENTATION.md). These are measured results, not an acceptance waiver.

---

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

First pass observed scope leak with alternate root, missing link/title lookup, accepting an open question, conflicting operation-ID silently ignored, vector corruption invisible to audit, stale-source candidate, legacy pre-commit ambiguity, resonance loss on knowledge reset. Corrected: scope binding and migration refusal, observed link+heading lookup, quote/qualification and duplicate conflict, native vector audit/repair, currency, native atomic acceptance, preserve learned-use state. Second agent run confirmed root/authority, exact title, link, missing-vector repair, stale resolution, question rejection, quote-based finding/link, op conflict, reset/replay and resonance preservation. It also verified actual stdio MCP initialization and typed tool discovery in both host and consumer modes.

Further independent findings: link reconciliation after separate source scans, stale referenced discoveries in searchable access, legacy persistence diagnostics. Subsequent implementation now reconciles link targets after each scan and rescan, marks stale referenced findings unresolved during rescan, removes those explanations from access calculations, reports native finding integrity in live status. Repeated local lifecycle verification after these changes. These corrections are NOT a claim of comprehensive adversarial security, concurrency, or crash-fault certification.

Independent actual native uniqueness violation during an enrichment transaction rolled back projected findings and touch. The current implementation uses native atomic acceptance with no auxiliary persisted payload. Full crash window suite not executed.

Numerical resonance independent test: query rust graph, A=0.6931471805599453 (2 today), B=-0.34657359027997275 (1 yesterday), C excluded; rust A=0.34657359027997253. Same-process explicit retrieval receipt and duplicate retry tested. Cross-session receipt and source-independence provenance unverified.

## Framework feedback

- Universal deficiency, not target-specific: SDF conformance/characterization.md, Reproduction status, explicitly says conformance/probes/shared_record_examples.py and conformance/probes/original_openkc_gps_probe.py absent. Restore original fixture/replay runners and portable expected outputs, without changing contracts. No framework edits in this candidate.
- Target/environment limitation: Ladybug Python binding parameter crash on long strings; HNSW extension URL inaccessible. Native cosine is available; no fallback database. Separate Rust extractor source accessible through GitHub but private checkout and Rust compiler unavailable. No replacement scanner claim.
- Target decisions: source scope bound to one DB, typed native property graph, exact native cosine, native accepted findings, explicit unresolved rather than speculative cross-version relocation; no daemon. Scope binding and native accepted findings are not proposed universal requirements.
- Remaining implementation obligations, not SDF defects: universal scanner integration, full grouping, OKF interchange round trip, cross-version rebind, native health breadth, source adapters, profile validation/assessment gates, admin schema reset, full portable fixtures and graphs.

## Regression

Existing framework tests: 20 passed, 2 skipped (pytest). Target fixture: 2 integrated unittests passed (multiple native assertions). No CI triggered. See RUNTIME.txt for captured output. Legacy schema independently executed on real Ladybug and returned its five tables. No original files or saved user DBs modified.

Third independent retest confirmed corrected separate-source link scan, stale referenced discovery exclusion and unresolved maintenance diagnosis, and status/reconciliation following the native duplicate-key failure. It identified duplicate acceptance on aborted operation-ID retry. Current native duplicate-PK failure/retry regression verifies exactly one accepted finding.

## Addendum 2026-11-30 — c6d0eaa (applies to the current acceptance report above)

**Still NO-GO.** Detail, evidence labels and who checked: [Round 2 lessons](LESSONS-LEARNED-AND-APPLIED.md).

| Item | Change to the report above |
|---|---|
| OR07 | Still **Fail**. The "docs footprint regression" part is **superseded**: [M] 82,337,792 to 42,827,776 bytes after withholding invented binary text. Still failing: DSH at the kit's configured 1024 MB buffer pool (`jitk_ladybug.py:43`; not Ladybug's default), no physical reclamation, no 50 GB proof. |
| OR02 | **Fail** per the independent red team's and round-2 reading (supersedes "Partial" above): Markdown source text is stored in both `JNative.payload` and `JItem.lexical`; non-UTF-8 sources store per-child text copies (12x on `sorttable.js`). Mandatory. |
| Tests | [M] 25/25 unittest, `test_bulk`, `test_grouping` on c0361a2 plus the patch whose diff equals c6d0eaa (red team). Not re-run after this documentation change. |
| Not tested | PDF and Office after the c6d0eaa change. The 24/24 PDFium run above predates it. |

## Addendum — 0.6.0 native typed correction (2026-11-30)

**NO-GO for full SDF certification.** The architecture and upstream extractor
remain unchanged. Existing SDF 1.4.0 revision remains pinned. New evidence:

| Gate | 0.6.0 evidence |
|---|---|
| Native value roundtrip | Passed explicit typed fox, nested heterogeneous and unsigned Tree-sitter-shaped supplied values; exact semantic observation hashing. |
| OR-02 | Fixture passed one stored source text, same emitted identities and enrichment; real corpus and every native kind unverified. |
| OR-09 | No auxiliary knowledge file in new path; no JSON extension load/install. Explicit interchange/wire codecs unchanged. |
| Native COPY | Actual engine 1 MiB Unicode payload, edge, separate transactions and reopen passed. |
| Lifecycle | Three existing boundary tests, native finding atomicity/reset and fresh-database durable finding/resonance replay passed. |
| MCP | Actual stdio initialize, 15 consumer tools, implementation version 0.6.0, ranked evidence and lexical search over admitted boundary fixture passed; empty contract and retry metadata passed. |
| Physical size | Independent 10,000 node shaped synthetic boundary: 454,656 bytes direct typed, 487,424 previous compressed, 3,215,360 generic typed; real corpora and 50 GB memory bounds not verified. |
| Actual installed update | Not performed; actual host/corpus unavailable. Clean rebuild command provided; old-to-new installed cutover not verified. |
| Current full scanner/emitter & testing checklists | Not established: shared extractor executable unavailable here; verified pinned upstream source blobs were recovered but locked dependency build blocked by network 403. No substitute parser or conformance claim. |

The historical checklist entries above remain historical. The current full
acceptance gate stays closed until actual shared extractor scan, complete
native outputs, original comparative corpus, lifecycle and MCP installation
are independently verified. Source-span comparison and generic unknown values
are logical roundtrip checks, not a guarantee of byte-identical wire formatting.

Full candidate suite attempted: 32 tests; 11 passed, 6 skipped, 5 failures,
10 errors. The remaining admission-dependent paths could not execute without
the exact extractor executable. The actual full suite is not passing.
