# Comparative and self-ingestion runs — 2026-11-30

**0.6.0:** real-source comparative reruns have not been completed. The 10,000-node direct typed result (454,656 bytes) is a synthetic boundary test, not corpus storage or retrieval performance. Prior corpus measurements below are preserved as historical evidence and must not be attributed to 0.6.0. See [current conformance](CONFORMANCE.md#addendum--060-native-typed-correction-2026-11-30).

Actual Ladybug 0.23.1, universal extractor unchanged. All measurements below are from native execution, not estimates. **Full comparative acceptance remains no-go.**

**2026-11-30, c6d0eaa:** the docs size regression reported below (82,477,056 bytes, 55.05% larger) is **superseded**; see "Round 2 measurements" at the end. The original figures are kept as history. Acceptance remains **NO-GO**.

| Corpus | Input bytes | Files | KP | Native relationships | Native DB bytes | Scan seconds | Checker issues |
|---|---:|---:|---:|---:|---:|---:|---:|
| Authoritative SDF and paper, main d976840 | 581,849 | 55 | 35,753 | 35,966 | 40,157,184 | 16.006 | 0 |
| Official Ladybug docs, db6b7c5 | 1,221,341 | 156 | 38,246 | 38,090 | 82,477,056 | 16.433 | 0 |
| DSH, exact original manifest | 2,560,079 | 194 | — | — | — | — | Not completed: killed |
| Barely Passable, exact original manifest | 3,041,867 | 189 | — | — | — | — | No complete receipt observed |

SDF baseline prior to corrections: 42,090,496 bytes, 9.408 s; revised storage -4.59%. Docs prior integrated typed result 53,194,752 bytes; current 82,477,056 is **55.05% larger**, approximately 67.53x input. Not an efficiency pass. Peak docs RSS 1,287,968 KiB. Native space telemetry: JItem 52,547,584; JEdge 9,089,024; JNative 4,411,392; free 4,722,688 bytes. Single-source reset/rebuild grew the file to 86,822,912 bytes; physical reclamation remains unverified. DSH was terminated with exit 137; Barely Passable had no complete receipt and an approximately 141 MiB partial file. No claims of original full-corpus integrity, speed or capacity. Source checksums matched original manifests.

## Self-improvement through the actual implementation

The 55-file authoritative SDF/paper corpus was ingested and queried via public stdio MCP. Exact lexical queries returned evidence on unchanged access rebinding (4), single vector storage (8), auxiliary payload prohibition (4), verified replay/rebinding (6). Actual source resolution, neighbors, deterministic selection, vector search and reinforcement/activation were exercised; public verification returned true. The 156 official Ladybug docs were ingested and queried through MCP for checkpoint, free space, COPY, transactions and maintenance; actual code performed subsequent native admission, reset and independent checks. No separate knowledge payload files were added. Twelve detached graph algorithms ran against the actual graph projected by the existing Kit; no alternate persisted graph.

One-record exercise: the fox sentence produces four native units (source, Start, Text, End), four reserved identities, zero visible before KP writing and the same four identities afterward. Native parser observation remained exact (457 serialized bytes); one lexical property, no duplicate name, no checker findings. Native allocated bytes at checkpoints: blank 65,536; emitter 258,048; writer 540,672; deterministic enrichment 1,871,872; accepted enrichment 3,026,944. These are allocation changes, not per-record data sizes.

Actual Word, two-page PDF with matching PDFium ABI, HTML, malformed Python, Markdown and text readback passed. CSV and opaque not supported by pinned parser; no substitute. Live Chromium web path unexecuted. Exact full original comparisons remain acceptance blockers.

---

# Ladybug comparative rerun — 2026-11-29

**Disposition:** real source ingestion and five blind investigations succeeded; **full native graph integrity failed**. The corrections prevent falsely complete observed-graph receipts and missing-neighbor coverage, but do not establish large-corpus stability. SDF 1.3.0 normative pin remains 1e9a3a8; reporting-only guidance at 55fdf7c. No normative contract changes. Baseline runtime 5ad64ab; corrected code and test hashes in [comparative JSON](COMPARATIVE-RESULTS.json).

This addendum supersedes the prior clean graph-health observation for the new runs only; historical evidence below remains unaltered.

## Implementation and corpus profile
| Attribute | Observed value |
|---|---|
| os | Linux-6.18.57-x86_64-with-glibc2.41 |
| architecture | x86_64 |
| logical_cpus | 9 |
| ram_bytes | 10451423232 |
| native_engine | real-ladybug 0.15.3 |
| python | 3.12.14 |
| buffer_mb | {'full': 1536, 'subset': 512} |
| storage | workspace filesystem |
| installation_seconds | — |
| required_external_services | [] |
| peak_rss_bytes | — |

| Corpus | Revision | Tracked | Admitted | Source bytes | Positions | Scan s | Failed admission receipts | Mandatory LLM calls |
|---|---|---|---|---|---|---|---|---|
| barely | 29ab4d1b7e0730b422e9bbe736ae4498166a0046 | 189 | 189 | 3041867 | 65083 | 485.851 | 0 | 0 |
| dsh | 33a54dd9bbeaf8388d4bba4e1a792e4d4bd88f96 | 194 | 194 | 2560079 | 26866 | 196.154 | 0 | 0 |

Exact source manifests and hashes: [Barely](comparison-evidence/manifest-barely.json), [DSH](comparison-evidence/manifest-dsh.json). Lexicographically ordered tracked source prefixes were selected before the small tests; file types and resource details are in the machine-readable report. No exclusions from the full corpus. Blind selection separately excludes certain file categories, as documented in the sealed evaluation.

## Ingestion performance
| ID | Sources | First public retrieval s | Total s | Positions | Failed receipts | LLM calls | Status | Evidence |
|---|---|---|---|---|---|---|---|---|
| ING-01 | 1 | 1.065 | 1.065 | 91 | 0 | 0 | PASS | E-B1 |
| ING-02 | 10 | 3.896 | 6.991 | 1039 | 0 | 0 | PASS | E-B10 |
| ING-03 | 100 | — | 231.118 | 30251 | 0 | 0 | PASS | E-B100 |
| ING-04 | 189 | — | 485.851 | 65083 | 0 | 0 | PARTIAL | E-SCAN-barely, E-HEALTH |
| ING-05 | 194 | — | 196.154 | 26866 | 0 | 0 | PARTIAL | E-SCAN-dsh, E-HEALTH |
| ING-06 | — | — | 0.41 | — | — | — | PASS | E-B10 |
| ING-07 | — | — | 1.121 | — | — | — | PASS | E-B10 |
| ING-08 | — | — | — | — | — | — | PASS | E-B10 |

Single and ten-source runs used cooperative mode. The ten-source first result was returned while the writer was active; the one-source read followed writer exit. Hundred and full runs used normal mode. Full-run ingestion measurements were on the baseline before graph safeguard; the later DSH reconciliation is separately recorded. Concurrent independent benchmark runs competed for resources, so durations are not hardware-neutral rankings. No first-availability time was observed for the normal full runs.

## Retrieval performance
| Corpus | Fresh-process ms | Warm n | Median ms | p95 ms |
|---|---|---|---|---|
| dsh | 989.671 | 20 | 91.564 | 106.361 |
| barely | 1077.5 | 20 | 90.891 | 112.763 |

Count queries: DSH onDrift and Barely First Law, actual identical requests and all 20 sample envelopes retained. Fresh process does not imply cold OS cache. Short vector phrase had no results; using full original text as query returned the lexical/structural/exact canonical ID at cosine 0.999400258. This is identity evidence, not semantic recall quality.

## Entity-independent retrieval scenarios
| ID | Expected | Observed | Status | Evidence |
|---|---|---|---|---|
| RET-01 | Locate named concept and source | Lexical Knowledge Positions returned README, exact source resolved | PASS | E-GENERIC |
| RET-02 | Enumerate documented finite set | No explicit finite set independently checked | PARTIAL | E-GENERIC |
| RET-03 | Locate unit and hierarchy | Structural root and 26 observed edges from selected unit | PASS | E-GENERIC |
| RET-04 | Related knowledge | Native neighbors returned 26 observed edges; deterministic neighbors completed | PASS | E-GENERIC |
| RET-05 | Exact source unit | Exact ID and location returned same canonical item | PASS | E-GENERIC |
| RET-06 | Multi-source investigation | Blind Q1 original README and architecture resolved; actual answer independently graded | PASS | E-BLIND |
| RET-07 | Evidence backed claim | Blind Q3 ownership from authoritative specification, not runtime claim | PASS | E-BLIND |
| RET-08 | Supporting or contradicting evidence | Architecture corroborates delivery requirement; no deliberate contradiction test | PARTIAL | E-BLIND |
| RET-09 | Exact count under defined selector | Native 5 position matches with complete subset coverage, not independently enumerated | PARTIAL | E-GENERIC |
| RET-10 | Absent identifier | Exact lexical count zero with complete subset admission | PASS | E-GENERIC |
| RET-11 | Incomplete corpus count | Before subset scan: null total, admitted_matches=0, missing sources explicit | PASS | E-B10 |
| RET-12 | Identity across applicable retrieval | Lexical, exact, structural and full-text vector returned same canonical ID; short vector query empty | PASS | E-GENERIC, E-VECTOR |

## Five randomly selected blind questions

Independent author sampled five from 233 eligible files using Python Random seed 20261130. Questions and key were sealed before any answerer query; key SHA-256 9d787c3c24bee27d7e7f3dfbcc6b84c1c013698d347f9917c1c68f026e0be8c3. The investigating LLM used public JSON-lines CLI search/get/resolve only and did not inspect the key or original files. Answers sealed SHA-256 6a34561e168a96a34f7ba4c1d24fba87e10a28c3af74b0f2247d4d54dcd8208f. Independent grader verified actual public resolution bytes and hashes against pinned Git blobs.

| ID | Question | Expected answer | JITK-supported answer | Correctness /2 | Evidence /2 | Coverage /2 |
|---|---|---|---|---|---|---|
| BLIND-01 | In the SOUP drift integration, what native event must be observed to count a Gentle Mentor message as successfully delivered, and which seemingly successful signals are explicitly insufficient? | Successful delivery requires a native agent/inbox/spliced session event confirming SOUP-authored message entered receiving agent inbox. A request to agent.inject(...), a drift log, or a pending delivery record are not equivalent evidence. | Successful delivery requires the native agent/inbox/spliced session event confirming that a SOUP-authored message entered the receiving agent inbox. An agent.inject(...) request, drift log, pending delivery record, and the intervention decision alone do not prove delivery. | 2 | 2 | 2 |
| BLIND-02 | During the independent SDF improvement review, what was the reported before/after change in directed native document links, weak components, and isolates, and why do those statistics not establish complete SDK certification? | Directed native document links increased 406→417; weak components fell 7→5; isolates fell 4→2. These distinguish existing source relationships, native OKF headers, and derived navigation view and do not certify SDK, complete OKF path-field traversal, or semantic correctness. | The review used the same 106 documents and same updated native link parser. Directed native links rose 406 to 417; weak components fell 7 to 5; isolates fell 4 to 2. These are observed link/document graph statistics, not complete SDK certification, full OKF path-field traversal, or semantic correctness. The review explicitly leaves shared runnable fixtures, Rust grouping, oversized admission and live OKF round-trip validation open. | 2 | 2 | 2 |
| BLIND-03 | Under Telemetry V2, how is ownership divided between the reusable emission library and the DSH plugin? Name at least three responsibilities of each and two things the library must not own. | Library owns common observation interfaces, producer/observation definitions, emission APIs, native emitter/transport adapters, config parsing/validation, capability discovery, compatibility metadata, structured diagnostics, on-demand probing, reuse of SDKs/services; it must not own DeepSeek plugin registration, Cordis registration, Settings page, UI, Collector pipelines, durable storage, or independent OTLP. Plugin owns native DSH/Cordis registration, DI, native config persistence, lifecycle, Settings page, inspection UI, Ping/Refresh, operational status and integration of library capabilities; imports rather than copies library; releases independent. | The standalone library owns common observation/producer definitions, simple emission APIs, native emitter and transport adapters, configuration parsing and validation, capability discovery, compatibility metadata, diagnostics and on-demand probing. It does not own DSH/Cordis registration, settings page/UI, Collector pipelines, durable storage or an independent OTLP stack. The native plugin owns registration, Cordis service and injection, native configuration persistence, lifecycle, settings/inspection UI, Ping/Refresh, status and chosen capability integration; it imports the tested library rather than reimplementing it and releases independently. | 2 | 2 | 2 |
| BLIND-04 | What did the Knowledge Positions historical roadmap propose for unstructured-source discovery and repeated retrieval: which text index strategy preserves external originals, when can previously unindexed sources be scanned, and on which retrieval is promotion planned? Is this implemented core functionality? | Build contentless FTS5 discovery indexes without duplicating originals; on-demand scans for previously unindexed sources; promote frequently retrieved knowledge on sixth retrieval. Explicitly planned, not current core functionality. | The historical roadmap proposed contentless FTS5 discovery indexes, retaining external original sources rather than duplicating them, with source-specific extraction mapped to common coordinates. Previously unindexed sources may be scanned on demand. Promotion is planned on the sixth retrieval. The unstructured-source path is explicitly planned, not current core functionality. | 2 | 2 | 2 |
| BLIND-05 | For the mandatory native-to-common reader crosswalk, what must be published before advertising a reader, how must unindexed native fields be treated, and why must an HTMLParser event stream not be called a DOM tree? | Publish the reader field crosswalk into same UKC common-record vocabulary before declaring support; all native fields preserved even where only subset directly indexed, missing recognized field unsupported/unknown rather than invented; Python HTMLParser returns event stream (handle_starttag, attrs, handle_data, getpos), not DOM, separate DOM parser may produce hierarchy but must declare which produced it. | Before advertising support, each declared reader/parser must publish a field crosswalk into the same UKC common-record vocabulary at the input boundary. Preserve all native fields, even those not directly indexed; missing recognized fields must be unsupported or unknown, never invented. Publish parser identity/version, actual returned fields and coordinate basis, mapping rules and lossless unindexed-field round-trip verification. HTMLParser returns start/data/end events, attributes and event positions, not a DOM tree; any hierarchy from another parser must explicitly identify its actual producer. | 2 | 2 | 2 |

**Independent totals: correctness 10/10; evidence 10/10; answer coverage 10/10 (30/30).** Coverage is completeness of the sampled answers, not full graph coverage. Full resolved source files, not minimally retrieved spans, were used. See [sealed questions, expected answers, actual source excerpts and grading](comparison-evidence/blind-evaluation.json) and [public query trace](comparison-evidence/public-query-trace.json). The five samples do not prove universal retrieval quality or underlying source implementation behavior.

## Native health and recovery
| Run | Records | Issues before | Issues after | Health |
|---|---|---|---|---|
| dsh-health.json | 26866 | 10980 | — | issues |
| dsh-health-repeat.json | 26866 | 10980 | — | issues |
| dsh-repair.json | — | 10980 | 389 | — |
| dsh-health-final2.json | 26866 | 50980 | — | issues |
| barely-health-final.json | 65083 | 53456 | — | issues |

Corrective DSH unchanged scan: 247.445 s, outcome partial, 95 failed source rows. The actual observed-edge repair could not establish a healthy persisted graph. Post-reconciliation public DSH status exited 1 with JSONDecodeError (Expecting value at line 1 column 1). The audit now diagnoses malformed edge or record payloads explicitly; verified on intentional edge corruption. The corrected fresh DSH status completed with 50,980 findings (26,095 corrupt edge payload/endpoint findings, 18,051 missing-edge findings, 6,834 missing-observed-edge findings). This is a failed graph-integrity result, not a repaired graph. The final guard is verified on isolated injection/reopen, not on a clean full build. The preliminary reconciliation version did not yet include the final current-source scope guard; no claim of a successful full final runtime run.

## Native capability matrix
| Capability | Mechanism | Responsibility | Status |
|---|---|---|---|
| storage | Ladybug node/relationship tables | native | PASS |
| structural | source-key selector | hybrid | PASS |
| lexical | native CONTAINS | hybrid | PASS |
| graph | native JEdge traversal | hybrid | FAIL |
| vector | native array cosine; deterministic lexical hash | hybrid | PASS |
| grouping | parser-derived hierarchy | hybrid | PARTIAL |
| relationships | native edges plus evidence validation | hybrid | PARTIAL |
| health | native snapshot and independent source comparison | hybrid | PARTIAL |
| transactions | native transaction (historical result) | hybrid | PARTIAL |
| concurrency | POSIX owner guard; cooperative scan | implementation | PARTIAL |
| persistence | native checkpoint/reopen | native | PASS |
| reconstruction | source + durable accepted discoveries | hybrid | PARTIAL |
| resonance | native JUse plus scoring | hybrid | PARTIAL |
| portability | OKF export only | implementation | PARTIAL |

## Lifecycle
| ID | Expected | Observed | Status | Evidence |
|---|---|---|---|---|
| LIFE-01 | touch 0 | Local runtime assertions and full public admission | PASS | E-NATIVE, E-MCP |
| LIFE-02 | deterministic enrichment | Native fixture touch 1 and repeat no-op | PASS | E-NATIVE, E-MCP |
| LIFE-03 | qualified evidence | Two-source discovery accepted | PASS | E-NATIVE, E-MCP |
| LIFE-04 | immediate finding | Unique structured term retrieved | PASS | E-NATIVE, E-MCP |
| LIFE-05 | invalid discovery | Bad second quote rejected | PASS | E-NATIVE, E-MCP |
| LIFE-06 | repeat enrichment | Idempotence and conflict | PASS | E-NATIVE, E-MCP |
| LIFE-07 | freeze | Fourth touch rejected | PASS | E-NATIVE, E-MCP |
| LIFE-08 | resonance activation | Score assertion | PASS | E-NATIVE, E-MCP |
| LIFE-09 | reinforcement | Explicit receipt and duplicate no-op | PASS | E-NATIVE, E-MCP |
| LIFE-10 | resonance reset | Selected reset wire test | PASS | E-NATIVE, E-MCP |

## Recovery
| ID | Expected | Observed | Status | Evidence |
|---|---|---|---|---|
| REC-01 | clean native health | Isolated tests pass; full-corpus health/repair not clean | PARTIAL | E-HEALTH, E-NATIVE, E-MCP |
| REC-02 | missing edge | Prior independent injection and repair | PASS | E-NATIVE, E-MCP, E-HIST |
| REC-03 | missing vector | Fresh native injection and repair | PASS | E-NATIVE, E-MCP, E-HIST |
| REC-04 | corruption | Fresh native payload injection and verification false | PASS | E-NATIVE, E-MCP, E-HIST |
| REC-05 | repair | Isolated tests pass; full-corpus health/repair not clean | PARTIAL | E-HEALTH, E-NATIVE, E-MCP |
| REC-06 | verify repair | Isolated tests pass; full-corpus health/repair not clean | PARTIAL | E-HEALTH, E-NATIVE, E-MCP |
| REC-07 | changed source | Fresh stale rejection and rescan | PASS | E-NATIVE, E-MCP, E-HIST |
| REC-08 | deleted source | Fresh stdio rescan | PASS | E-NATIVE, E-MCP, E-HIST |
| REC-09 | knowledge reset | Fresh replay touch preserved | PASS | E-NATIVE, E-MCP, E-HIST |
| REC-10 | enrichment reset | Fresh selected reset | PASS | E-NATIVE, E-MCP, E-HIST |
| REC-11 | full reset | Fresh chunk deletion and wire test | PASS | E-NATIVE, E-MCP, E-HIST |
| REC-12 | reconstruction | Fresh second DB durable finding replay | PASS | E-NATIVE, E-MCP, E-HIST |
| REC-13 | fresh reopen | Fresh native reopen and public DSH count | PASS | E-NATIVE, E-MCP, E-HIST |
| REC-14 | interruption | Historical native transaction abort recovery; general crash recovery unverified | PARTIAL | E-NATIVE, E-MCP, E-HIST |

## Conformance
| ID | Expected | Observed | Status | Evidence |
|---|---|---|---|---|
| UKC-01 | Enter through a title/literal name, native structural selector, observed graph link, or available vector result for the same unit. Every path resolves **one exact canonical ID and the same known shared values** without converting one method's representation to another. | See historical requirement-by-requirement gaps and fresh targeted regression; full shared fixture certification not established. | PARTIAL | E-HIST, E-NATIVE, E-MCP |
| UKC-02 | Real parsed parent, child and sibling order are immediately traversable as observed edges. No invented semantic edges. | Full-corpus expected observed relationships missing after checkpoint; correction reports partial, root cause unresolved | FAIL | E-HEALTH, E-NATIVE |
| UKC-03 | Arbitrary native fields, Unicode, punctuation, source bytes and source hierarchy survive OKF export→import unchanged. | See historical requirement-by-requirement gaps and fresh targeted regression; full shared fixture certification not established. | FAIL | E-HIST, E-NATIVE, E-MCP |
| UKC-04 | Missing vector, missing title and unknown relation/location remain explicitly unknown; no defaults invented as facts. | See historical requirement-by-requirement gaps and fresh targeted regression; full shared fixture certification not established. | PARTIAL | E-HIST, E-NATIVE, E-MCP |
| UKC-05 | Admit without any LLM/encoder/network dependency; source/graph/lexical access works before vectors are computed. | See historical requirement-by-requirement gaps and fresh targeted regression; full shared fixture certification not established. | PARTIAL | E-HIST, E-NATIVE, E-MCP |
| UKC-06 | A real input link or named relation is queryable immediately, with original direction, type and provenance. | See historical requirement-by-requirement gaps and fresh targeted regression; full shared fixture certification not established. | PARTIAL | E-HIST, E-NATIVE, E-MCP |
| UKC-07 | A verified later relation adds only the evidence-backed relation, leaves source/native fields intact and is idempotent. | See historical requirement-by-requirement gaps and fresh targeted regression; full shared fixture certification not established. | PARTIAL | E-HIST, E-NATIVE, E-MCP |
| UKC-08 | A single implementation rejects mismatched declared vector profiles and deterministically reproduces its own declared encoder output on identical input. When cross-language implementations are available, equivalent profiles must produce equivalent vectors; cross-language parity itself is assessed under UKC-12. | See historical requirement-by-requirement gaps and fresh targeted regression; full shared fixture certification not established. | PARTIAL | E-HIST, E-NATIVE, E-MCP |
| UKC-09 | A candidate with no direct answer leads via neighbor and source location to precise evidence; this is an end-to-end investigation test. | See historical requirement-by-requirement gaps and fresh targeted regression; full shared fixture certification not established. | PARTIAL | E-HIST, E-NATIVE, E-MCP |
| UKC-10 | Changed source bytes refuse stale exact reads while preserving prior evidence and versions. | See historical requirement-by-requirement gaps and fresh targeted regression; full shared fixture certification not established. | PARTIAL | E-HIST, E-NATIVE, E-MCP |
| UKC-11 | Recreate graph/lexical/vector projections from original sources and accepted discovery records; no re-reasoning of previous discoveries. | See historical requirement-by-requirement gaps and fresh targeted regression; full shared fixture certification not established. | PARTIAL | E-HIST, E-NATIVE, E-MCP |
| UKC-12 | Independent language implementations consume identical fixtures and agree on IDs, fields, observed edges, source bytes and encoder-specific vectors. | See historical requirement-by-requirement gaps and fresh targeted regression; full shared fixture certification not established. | UNVERIFIED | E-HIST, E-NATIVE, E-MCP |
| UKC-13 | Knowing a private locator does not grant read access; current authorization controls resolution. | See historical requirement-by-requirement gaps and fresh targeted regression; full shared fixture certification not established. | PARTIAL | E-HIST, E-NATIVE, E-MCP |
| UKC-14 | Code plus an HTML, Markdown, prose or conversation source preserve their actual values in the same common-record contract, accessible by applicable methods without fabricated universal AST or separate position records. | See historical requirement-by-requirement gaps and fresh targeted regression; full shared fixture certification not established. | PARTIAL | E-HIST, E-NATIVE, E-MCP |
| UKC-16 | Admit Woburn fixture through unchanged generic CommonMark parser: full text/AST survives, but postal code and coordinates are not individually labeled. Touch the same record for a location task and run a separately declared location-aware parser or evidence-grounded LLM enricher: append the recognized existing location facts and any justified relationships to **that same ID**; do not rewrite original text, require full-corpus enrichment, or imply the original parser extracted those fields. A native location parser may capture the same fields immediately. Repeat enrichment without duplication. | See historical requirement-by-requirement gaps and fresh targeted regression; full shared fixture certification not established. | FAIL | E-HIST, E-NATIVE, E-MCP |
| UKC-17 | Run the seven-source reference characterization against actual language-native parsers and its recorded bytes: code, two webpages, cookbook, chapter, CSV, opaque binary. All seven preserve one source identity, exact source position, observed containment/links and available lexical proximity input; queries select from the same records, with zero mandatory model calls or vector generation. | See historical requirement-by-requirement gaps and fresh targeted regression; full shared fixture certification not established. | FAIL | E-HIST, E-NATIVE, E-MCP |
| UKC-18 | Hold sources and accepted findings constant, clear all derived indexes, reconstruct, ask an evidence-backed question twice in independent cold runs; verify useful evidence/identity recovery without asserting word-for-word answer identity. Then show an on-touch qualified discovery changes future knowledge while untouched sources and records remain unchanged. | See historical requirement-by-requirement gaps and fresh targeted regression; full shared fixture certification not established. | PARTIAL | E-HIST, E-NATIVE, E-MCP |
| UKC-19 | For each declared fixture, record the **actual returned parser tokens/events/AST/rows**, the exact parser and version, source bytes/hash and coordinate system. Verify native fields and original bytes survive common-record mapping. Distinguish raw parser output from filesystem metadata, adapter extraction and on-touch enrichment. In particular: CommonMark chapter link is an inline child; HTMLParser is an event stream; CSV cells are strings; opaque binary needs no content parser. | See historical requirement-by-requirement gaps and fresh targeted regression; full shared fixture certification not established. | PARTIAL | E-HIST, E-NATIVE, E-MCP |
| UKC-20 | For each reader, compare real native parser fields to a declared versioned x-ukc crosswalk; preserve fields not directly searchable; verify source-vs-parser provenance and original coordinate units. Exercise twelve graph algorithms on source-backed topology using their mathematically correct detached views; record valid empty/no-path/cycle/not-applicable outcomes without fabricating edges or weights. Repeat against new-language implementation using the same fixture. | See historical requirement-by-requirement gaps and fresh targeted regression; full shared fixture certification not established. | FAIL | E-HIST, E-NATIVE, E-MCP |
| UKC-15 | Re-execute real OpenKC lossless translation/observed-edge proof and GPS source navigation replay, recording what was actually tested. | See historical requirement-by-requirement gaps and fresh targeted regression; full shared fixture certification not established. | BLOCKED | E-HIST, E-NATIVE, E-MCP |
| SDF-ID-01 | Framework identity | Fresh wire test checks pin/version/ID and status consistency | PASS | E-MCP |
| SDF-MCP-01 | All canonical operation schemas/outcomes and runtime | 27 declarations checked; internal unsupported and unverified operations remain | PARTIAL | E-MCP |

## MCP matrix
| Operation | Implemented | Input schema | Output schema | Authorization fully verified | Failure fully verified | Native execution | Status |
|---|---|---|---|---|---|---|---|
| capabilities | True | True | True | — | — | True | PARTIAL |
| list_projects | True | True | True | — | — | True | PARTIAL |
| status | True | True | True | — | — | True | PARTIAL |
| scan | True | True | True | — | — | True | PARTIAL |
| rescan | True | True | True | — | — | True | PARTIAL |
| admit | False | True | True | — | True | False | UNSUPPORTED |
| enrich_deterministic | True | True | True | — | — | True | PARTIAL |
| enrich | True | True | True | — | — | True | PARTIAL |
| put_vector | False | True | True | — | True | False | UNSUPPORTED |
| upsert_relation | False | True | True | — | True | False | UNSUPPORTED |
| maintain | True | True | True | — | — | True | PARTIAL |
| verify | True | True | True | — | — | True | PARTIAL |
| get | True | True | True | — | — | True | PARTIAL |
| resolve | True | True | True | — | — | True | PARTIAL |
| neighbors | True | True | True | — | — | True | PARTIAL |
| search | True | True | True | — | — | True | PARTIAL |
| answer | True | True | True | — | — | True | PARTIAL |
| reset_knowledge | True | True | True | — | — | True | PARTIAL |
| reset_enrichment | True | True | True | — | — | True | PARTIAL |
| reset_all | True | True | True | — | — | True | PARTIAL |
| reset_schema | False | True | True | — | True | False | UNSUPPORTED |
| rebuild | True | True | True | — | — | True | PARTIAL |
| export_okf | True | True | True | — | — | True | PARTIAL |
| import_okf | False | True | True | — | True | False | UNSUPPORTED |
| resonance_activate | True | True | True | — | — | True | PARTIAL |
| resonance_reinforce | True | True | True | — | — | True | PARTIAL |
| resonance_reset | True | True | True | — | — | True | PARTIAL |

Schema declaration validation is not complete input/output behavior verification. Unsupported privileged operations remain explicitly unsupported. Fresh test suite 8 native + 2 stdio passed; see [observed runtime](OBSERVED-RUNTIME-EVIDENCE.txt). No CI invoked.

## Reproduction

Use fresh clones of pinned source revisions, a disposable database outside source roots and Python environment pinned by requirements.txt. The archived benchmark scripts in comparison-evidence assume a scratch layout with repo, dsh, ladybug, evidence, and venv directories (see supplied commands in raw records); they are test artifacts only. Runtime public request example:

    python jitk_ladybug.py --db /tmp/project.lbdb --root /absolute/source --authority project request '{"operation":"answer","args":{"scope":{"project":"project"},"question":{"kind":"count","query":"term","method":"lexical"}}}'

Use the same questions with a different target's public operations, not this target's database.

---

## Historical execution evidence (previous run, unchanged)

# Ladybug real-corpus acceptance and lessons — 2026-11-29

This is target-specific execution evidence, not a change to the SDF. Framework pin: restored SDF 1.3.0 at 1e9a3a88dd721d3dad9e617f1cbaf831260ec034 (same specification tree as 29ab4d1). Implementation 0.3.0. Python 3.12, real-ladybug 0.15.3, native Tree-sitter grammars. No JavaScript runtime or historical proof-of-concept dependency.

## Corpus and observations

Authoritative Git checkouts, not synthetic fixtures:
- barely-passable-ai-stuff: 29ab4d1b7e0730b422e9bbe736ae4498166a0046, 189 tracked files.
- qdev-dsh-plugins: 33a54dd9bbeaf8388d4bba4e1a792e4d4bd88f96, 194 tracked files.

Initial simultaneous full scans terminated with native segmentation faults at approximately 75–83 seconds. Attempting an independent CLI search while a writer owned the database raised a native WAL error. The incomplete derived projections failed native WAL recovery; the original sources remained unchanged. No recovery flags bypassed native integrity. The corrected full DSH scan persisted 194/194 sources, 26,866 positions, no failures, 196.554 seconds, zero LLM calls. A previous reader-only run completed 194 sources and 19,258 positions but did not parse JS/TS, so it is not a substitute for the corrected run.

The generated DSH client (681,895 source bytes) produced a 57.7 MB serialized tree under the initial overly granular position mapping. It was successfully admitted under the corrected declaration-unit mapping and lossless compressed native storage in 39.109 seconds, 3,272 positions, zero LLM calls; reopening and reading the native observation recovered the exact 681,895-byte root and 3,271 units in 5.55 seconds. Native observation contains all emitted syntax-tree nodes and their coordinates/flags/field labels, while the positions represent chosen useful declarations. Do not interpret the position count as the native syntax node count.

## LLM investigation through the public CLI only

No direct database queries, MCP transport, direct source-file reads or external proof-of-concept execution were used in the knowledge investigation. The initial three-file code investigation located exact named functions `createDetector`, `emit`, and `startMeasurement`, traversed observed contains edges, resolved exact original code and recovered the core-independence test assertions. Touch was 0. The source evidence supports synchronous and asynchronous consumer isolation in emit; actual SOUP tests were not executed, so no claim about their runtime result.

The LLM submitted a qualified two-source discovery about the consumer-isolation boundary through enrich; receipt touch 2, two evidence references, immediately searchable, two derived_from edges, selected verification valid. These facts are based on the actual source and test assertions, not LLM-generated source. No new knowledge was written into either original repository. A subsequent public reset_knowledge of the three original sources completed in 2.47 s: 582 old positions removed, 148 rebuilt under the corrected declaration mapping, one durable finding retained and relinked, no unresolved findings or failures. The exact same emit identity restored touch 2 and selected verify returned valid in 1.01 s. In a public JSON-lines session without MCP, lexical and native vector retrieval both returned that identity, exact source resolution took 0.005 s, explicit resonance reinforcement registered count 1, activation returned the same ID, and touch remained 2. First session search took 0.643 s, subsequent vector search 0.043 s. Reachability and evidence are verified, not semantic embedding quality.

Full DSH independent native health audit completed (26,866 active records, zero issues, 36.260 s); the former per-position-query audit did not return within 20 s. The replacement downloads a single native graph snapshot and independently compares source/parser observations, records, vectors, and relationships. Full DSH count query `onDrift`, lexical: 13 distinct admitted position identities, coverage complete for 194 source receipts (zero missing, absent, stale or unreadable sources), 1.264 s. Exact name `emit` returned three distinct source pointers in 2.06 s, including drift.mjs; resolving the drift function took 1.154 s. A count on a three-file partial project reports unknown total with observed matches and missing 191 sources, rather than a falsely exact count.

The SDF README was ingested individually (138 positions, 1.373 s, zero LLM) and its SDF 1.3.0 release and First Law navigation recovered at touch 0. The MCP operations contract was retrieved through public CLI and used to implement the new answer operation.

## Lessons applied

| Observation | Target correction | Evidence / remaining boundary |
|---|---|---|
| Native concurrent open is unsafe | POSIX exclusive ownership guard; competing CLI receives typed database_busy | Reproduced blocked response; no second database object created. Native docs: https://docs.ladybugdb.com/concurrency/. Cooperative CLI released the owner after each source: actual second process retrieved first contract in 0.662 s while seven-source scan remained active; completed in 3.124 s. No concurrent database instances. Standard noncooperative scan/MCP cannot publish across processes until owner releases. |
| Native WAL/checkpoint errors at corpus scale | Bounded buffer pool, two native threads, checkpoints at source and relation boundaries and before completion; no WAL bypass | Full DSH scan succeeded and reopened; Barely Passable initial full receipt did not reopen. A separate later write failure coincided with /tmp at 100% capacity; failed derived projections moved to a larger volume. The engine may not be solely at fault; the original sources are intact. Native bulk UNWIND edges and native COPY experiments were rejected after crashes/regressions; no unverified bulk path retained. https://docs.ladybugdb.com/cypher/transaction/ |
| Real JS/TS code was previously opaque | Native Tree-sitter parsing with actual source-coordinate observations, full emitted syntax tree retained; no Node execution | Exact named code retrieval and source resolution at touch 0. |
| Large observations caused enormous native query payloads | Lossless compressed chunk representation within native Ladybug tables, hash and ordinal checks, cleanup on reset | Actual 681,895-byte generated source, chunk round-trip test. Physical chunking is not a second logical record or store. |
| Repeated whole-graph read/reparse was expensive | Restrict link reconciliation to candidate inline records and receipts; exact search filters native candidates; selected verify scopes selected IDs; cache per-source parser verification in maintenance | Native regression tests; selected real-code verification about 1.1 s. Full DSH native health audit passed; full Barely Passable health audit remains unverified. |
| 1.3.0 adds deterministic answers | All 27 operations declared; answer uses existing public primitives/native count and preserves evidence/coverage. CLI request and MCP use the same seam | Exact count, bounded list including declared limit, zero, no-op read, stale and unknown coverage tests; actual full DSH query. Receipt counts are independently compared to active native position counts. |
| Runtime independence | Python-only installation in fresh virtualenv with no Node on PATH, only runtime files and declared pinned dependencies | Native, CLI session and stdio integration tests passed. No historical proof-of-concept artifacts installed or invoked. This is implementation evidence, not a new universal framework requirement. |

## Full Barely Passable corpus recovery and reopen

The final full scan admitted all 189 source receipts and 65,083 positions, but exhausted the buffer pool during final native relationship reconciliation. With JITK_LADYBUG_BUFFER_MB=1536, a repeat public admin scan recognized all 189 receipts as unchanged, completed reconciliation in 58.12 seconds with zero failures and zero LLM calls, and checkpointed without a pending WAL. A fresh public CLI process reopened the database and returned an exact lexical First Law count of 68; coverage was complete for 189/189 expected sources with zero missing, absent, stale, unavailable or native count mismatch sources. The initial admission took approximately 449 seconds; total admission plus reconciliation was approximately 507 seconds. This is not a successful one-pass latency estimate, nor proof of full graph health or crash durability.

## Independent red team after real-corpus corrections

Independent native tests verified pre-scan unknown count, complete exact counts and empty results, bounded lists, unknown vector population at touch 0, stale-source coverage, exact large chunk round trip after reopening, missing chunk corruption rejection, native count mismatch detection, and concurrent separate-process cooperative reads while a five-source scan was still active. No proof-of-concept runtime dependency was found. Reviewer identified standalone cooperative scan missing an admin guard; corrected and independently retested before native database creation. Latest independent audit retest injected missing edge/vector and corrupted native parser payload; fresh status reported the issues, authorized repair restored the edge/vector, post-repair verification passed without touch advance, and corrupted payload remained explicitly invalid.

## Current disposition

SDF-ID-01 passes pinned identity checks after the final current-spec rerun. The 27-operation seam tests and targeted native regressions pass. Whole SDF-MCP-01 and UKC certification remain unverified; universal scanner coverage, optional import/privileged operations, general crash recovery, full Barely Passable maintenance, inbound structured relationship admission and simultaneous access during an individual source write are not certified. Cooperative source-boundary availability is demonstrated. Raw source ingestion and independent target operation are distinct from deployment of the native engine or any external runtime. Do not claim conformance from method demonstration alone.

## Reproduce

Install only requirements.txt in Python 3.12. Clone each authoritative repository, choose a separate database outside source root, and execute:

    python jitk_ladybug.py --db /tmp/project.lbdb --root /absolute/project --authority project --admin scan
    python jitk_ladybug.py --db /tmp/project.lbdb --root /absolute/project --authority project request '{"operation":"answer","args":{"scope":{"project":"project"},"question":{"kind":"count","query":"onDrift","method":"lexical"}}}'
    python test_ladybug.py
    python test_mcp_seam.py

Set JITK_SCAN_PROGRESS=1 for per-source progress on stderr. For cooperative mode, add --admin --cooperative before scan; waiting public CLI readers use --wait-lock. Use a durable filesystem with sufficient free capacity for database, WAL and shadow checkpoints. The source directory remains authoritative. Preserve durable discovery journal; rebuild disposable projections on an unrecoverable native failure rather than bypass integrity checks.

## Round 2 measurements — 2026-11-30 (c6d0eaa)

Measured by the round-2 fix agent and an independent red team on c0361a2 plus the patch whose code diff equals c6d0eaa; not re-run for this note.

| Corpus | Before | After | Note |
|---|---:|---:|---|
| ladybug-docs db6b7c5, 156 files | 82,337,792 | 42,827,776 | Cause: two PNGs decoded as text (one became 321,653 characters). 2 records differ. |
| Two Latin-1 code files | 7,307,264 | 7,307,264 | 0 records differ. |
| DSH, 194 files, kit's 1024 MB buffer pool | fails | fails | Measured with the first (superseded) storage fix; for c6d0eaa this is inferred. 2048 MB completes at about 682 MB. |

[I] Part of the growth is also attributed to Ladybug 0.23.1 write amplification when a very long string value is itself written (`SET`, or delete then re-copy). Short `SET`s on other rows do not trigger it. [I] That attribution rests on engine probes, not engine source. See [Round 2 lessons](LESSONS-LEARNED-AND-APPLIED.md) for the figures and open failures. PDF/Office not tested.
