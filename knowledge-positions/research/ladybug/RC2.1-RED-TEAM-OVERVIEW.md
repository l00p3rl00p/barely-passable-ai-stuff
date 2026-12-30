# RC2.1 pre-tag Red Team — HOLD / REJECTED

Date: 2026-12-29. Candidate executable source revision: 8e2da741fcf3933bdb053831d6b7cd5606fa1ff9; baseline RC2 tag `bf55732a0763edc0204de5f34914a8c7c348e291`. [Full compare](https://github.com/l00p3rl00p/barely-passable-ai-stuff/compare/bf55732a0763edc0204de5f34914a8c7c348e291...8e2da741fcf3933bdb053831d6b7cd5606fa1ff9): 29 commits, 33 changed files. No tag or executable edit authorized by this review.

## Method and evidence boundary

Human-supplied release-team skill (five teams, prove the seam, no assumed completion) and the portable current Quatrus release-assurance procedure govern this review. JITK inventory identified 89 policy sources; eight relevant current skill/persona/contract versions matched admitted pinned source bytes against Quatrus current head `405f5b1b08cdd56ba14ed2f6c367386d01966fce`. Eight exact source lookups, four sequential retries and one batch resolution obtained those relevant source identities and evidence. Current Quatrus README was checked directly; its newest revision was not admitted. No historical policy was represented as current without checking bytes. Three independent reviewers challenged retrieval, admission/diagnostics, and release/MCP/installer respectively. They reviewed actual candidate source and governing SDF/conformance/contract documents, not comments or a different revision. The installed Mac candidate previously passed existing-owner upgrade and the documented 242-KP deduplication fixture ([experiment](runtime/experiments/rc21-response-deduplication.md)); that is not complete release proof.

Candidate admission through the actual MCP: all 33 changed files plus eight mission/SDF/entry and wiring sources, pinned to candidate commit, 41/41 completed, 9,596 KPs, no failure, 28.725 s; reference mode. Candidate evidence remained source-bound; exact SDF README, search.rs, mcp.rs and bundle.rs obtained through JITK root KPs. Read-only ORT journeys executed in the existing disposable GridStack test domain. No production mutation, reset or destructive test; no Rust compiler or isolated fresh Mac package in reviewer environment. No new runtime code or test harness was added. Full independent five-persona chaos certification, fresh install, rollback, large-corpus ranked/cross-filter boundary runs, and candidate CI/conformance remain unverified; no simulated acceptance.

The attached skill's historical stdlib-only, Python IO_PROTOCOL ok/value/diagnostics envelope and executable-input keyword guard do not literally fit the approved Rust/MCP/SDF architecture. The current portable skills explicitly use the selected project's approved dependencies, native contracts and appropriate isolation. Apply portability, deterministic validation, observability and host isolation to the actual native interface; do not duplicate envelopes or forbid ordinary Rust source constructs. The lack of native per-tool duration/complete work-event evidence remains an applicable concern.

## Five team matrix — estimates, not pass rates

| Team | Estimated completeness | Gap to 95% | Priority | Action |
|---|---:|---:|---|---|
| Product | 75% | 20 pp | High | Repair published semantics, continuation and recovery; test actual catalog and exact replies. |
| Engineering | 65% | 30 pp | High | Unify declared/native contracts, complete work events, scoped opt-in trace, bounded honest delivery and native admission. |
| QA | 55% | 40 pp | Critical | Resolve stale SDF identity after actual conformance, gate exact candidate build and tests. |
| Security | 60% | 35 pp | High | Scope and bound logs, redact runtime errors, verify authorized graph scope. |
| Customer Use | 65% | 30 pp | High | Concurrent read recovery and valid pagination, fresh install/rollback/prebuilt path, independent runtime journeys. |

## Blocking findings and corrective instructions

Paths below are relative to knowledge-positions unless explicitly rooted. Lines refer to the immutable candidate. Distinguish directly observed behavior from statically established behavior and anticipated risk.

| ID / Priority | Finding and evidence | Fix and verification |
|---|---|---|
| R1 Critical | SDF-ID-01: runtime/src/mcp.rs:91–99,999–1005 declares 4ff7d744… and asserts it equals latest normative commit; SDF README/native-ingestion/methods changed in 2b61bae0 and 6ed28f7c. Static assertion contradicts candidate. | Verify changed SDF requirements, then update the verified revision and execute actual identity/conformance tests at exact candidate. Do not merely change a hash. |
| R2 High | Live valid continuation rejected: runtime/src/search.rs:198–211,477–486 omits options on first dedupe-only call, binds null vs empty object on continuation. Structural source with 192 KPs returned first 50, cursor, then retrieval_cursor_scope_mismatch with identical query/scope and provided cursor. 4.128s + 1.154s. | Normalize omitted/empty presentation-independent options uniformly and exercise exact/structural/lexical cursor with true/false/omitted. Preserve algorithm and source selection. |
| R3 High | Four of eight concurrent policy search calls returned database_locked. Three further calls returned KPs but source_access_failed; sequential retries and batch resolve succeeded. Observed on current owner, no causal source-level claim yet. | Trace actual workspace routing and per-db ownership/open seam; verify concurrent read requests through real MCP on disposable domains, no second owner. |
| R4 High | SDF-MEASURE-01 and conformance/requirements.md:124,142,146 demand returned identity evidence; runtime/src/mcp.rs:1069–1076 .take(200) statically truncates a 242-result event by 42. Actual log contents not independently read. | Record exact complete identity set via existing work span; preserve native diagnostics separation; validate actual receipt against event. |
| R5 High | runtime/src/mcp.rs:818,1084–1108,1129–1139 and admit.rs:149 enable full TRACE by default, globally retain 500 events, no byte bound, no per-project filtering, read returns all. Workspace auth exists; no proof of unauthorized external disclosure. One 0.9–1MB result x500 exposes memory/context risk. | Keep lightweight OTel work events, make content capture opt-in, bound bytes and scope/redact trace reads, disable/clear predictably, test memory/privacy. Early MCP returns 787–803 and rebuild insert admit.rs:437 are not covered by same payload trace; pre-insert debug is not proof of commit. |
| R6 High | Contradiction: owner-approved per-method independent allocation in methods/retrieval.md:31 vs same file :57, SDF README:112, contracts/public-operations.md:39 and advertised 200 maximum. 242 live KPs prove mismatch. runtime/src/search.rs:250–286,693,708 exempts aggregate snapshot from earlier byte cap, bounds per method before evidence; graph/context repeated. | Reconcile governing delivery contract without discarding algorithm candidates, enforce actual response/page continuation or explicitly authorize revised contract; preserve complete evidence, no arbitrary 1400-byte suppression. |
| R7 High | runtime/src/graph.rs:241–259 forces both directions and ignores kind/prefix in traversal; search.rs:390,406,659–660,742 filters results only, not graph output. Static scope/filter breach inside authorized domain, not demonstrated cross-domain disclosure. | Apply requested direction and selection to graph output; assert on cross-source A->B fixture; identify genuinely global graph properties separately. |
| R8 High | runtime/src/ranked.rs:178–191,206–209 copies entire original and overlapping spans before snapshot budget; :243–247,264,423,445–460 can yield zero rows with complete coverage or permanently nonpageable oversized rows. | Preserve complete native evidence and honest bounded delivery with actionable continuation/recovery; test >2/8 MiB single and multiple source records. No inherited hard pruning. |
| R9 High | runtime/src/mcp.rs:125–151 overwrites search contract description at :144. Actual live catalog showed old generic description and max 200, lacking requested bold anti-assumption and dedupe guidance; flag exists. Global server instructions preserved. | Reuse single canonical description with actual dynamic methods and bounds; live tools/list assertion and direct agent discovery test. |
| R10 High | New concise capture is JSON-only: universal-extractor/src/lib.rs:265–277; runtime/src/bundle.rs:33–34,56–63 selects retain_observations=true, excludes JSON. writer.rs:898–906 still stores parser observation and marks Complete despite missing selected-field mappings at :844–897. SDF README:20/native-ingestion.md:19,64–66,93 and opposite conformance/requirements.md:17–19 not aligned. Documented staged TD-06, not hidden. | Reconcile native access/resolution consumers and contract, verify five-format capture fidelity through actual native write/readback, do not discard information until equivalent retrievability proven. If intentionally staged, get explicit scope/exclusion acceptance; cannot claim complete SDF compliance. |
| R11 High | Selected JSON mapping CI failure: successful run 52622734319 precedes selected mapping; actual mapping commit 2b61bae0 run 52633533051 failed (job 162877551140 cancelled). Workflow only checks nonempty positions, no observation count and root lexical, not complete selected-field projection. | Execute exact-candidate selected-field and native readback validation with authoritative source controls, no fabricated green. |
| R12 High | Release CI uses lbug 0.23.1 preflight while runtime Cargo 0.24.1; release build not --locked. .github/workflows/jitk-release.yml:3–5,17–44,54–57 only release branch/workflow changes and similarity tests; exact candidate head no push workflows/statuses. Public package archive/checksum expected by homebrew yml:28–29 not published by release yml:91–113; prior RC2 explicitly had no attached release assets. | Use actual locked dependency, verify exact gate and existing install path, execute relevant tests (identity, dedupe, continuation, native writer, existing integration). Distinguish source-only RC from package claim; test fresh install and rollback in authorized fixture. |
| R13 High | Host-specific absolute paths exported by inherited runtime/src/admit.rs:504 and bundle.rs:36. | Sanitize error while retaining correction hints; test synthetic out-of-root / config fixture. |
| R14 Medium | similarity.rs:59–61 and search.rs:601,635 fuzzy/token overlap may truncate then report complete; per-cue rescans of corpus at similarity.rs:33–58/search.rs:389–421 material scaling concern. f2 malformed cursor object accepts unknown/malformed offsets :545–549,256–259. Graph method_rank sorted IDs not rooted traversal order graph.rs:263–277/search.rs:448–454. Ngram 20 target vs shared cap 200 search.rs:324–335. | Truthful coverage, validate continuation and graph attribution, profile actual candidate count and timings before optimizing; reconcile documented ngram calibration, preserve native algorithms. |
| R15 Medium | Technical debt already declared: TD-02–05 model download, normalization, zero-vector substitution; TD-10 admission carries maintenance/links at admit.rs:151–161,542; TD-12 parse span includes KP construction at bundle.rs:57,60–61. | Honor lifecycle/write-only contract and no invented evidence; prioritize and preserve accepted discoveries. Distinguish acknowledged inherited debt from new RC regression. |

## Positive evidence

- Single Cargo version source; Cargo.lock is consistent. Ordinary exact local install and actual Q catalog flag worked.
- Dedup uses already locked Aho-Corasick and only exact containment after discovery; default off, canonical identities/attributions preserved. Prior live fixture had 242 identical ordered KPs, all 17 method groups same and 102/102 exact span hash reconstructions, 53 references; evidence text reduced 29.90%, response characters reduced 14.62%. This proves that fixture, not all continuation/size paths.
- Source root lexical value now populated from native text, actual readback assertion admit.rs:615; construction version increment and settings digest correctly trigger ordinary re-admission, no new migration.
- Nine malformed-request journeys returned actionable errors, followed by successful known-exact control calls. Unknown domain did not create one. Initial paging journey used a mistyped source key and correctly returned zero; corrected from native inventory yielded real R2. All 10 paired recovery controls successful.

## Operational reality read-only journeys

Randomized scenario execution order with seed 20261229. Ten paired chains (20 calls), 24.299 s total tool wall time, 27,620 receipt characters. No writes; all known exact controls completed. This is a focused read-only mini ORT, not full five independent randomized persona journeys or rollback/failure chaos.
- invalid page size zero: failed (invalid_input) 1.081s → completed 1.103s
- wrong deduplication type: failed (invalid_input) 0.762s → completed 0.760s
- unknown domain: failed (invalid_scope) 2.043s → completed 1.108s
- blank query: failed (invalid_input) 0.737s → completed 0.735s
- invalid page size 201: failed (invalid_input) 0.726s → completed 3.498s
- unadvertised option: failed (invalid_input) 0.956s → completed 1.764s
- actual deduplication paging: completed 1.327s → completed 0.902s
- invalid graph direction: failed (invalid_input) 2.554s → completed 1.072s
- unsupported method: failed (unsupported_method) 0.992s → completed 0.773s
- malformed continuation: failed (retrieval_cursor_expired) 0.683s → completed 0.723s
Corrected dedicated cursor test first page 50 KPs, has_more true, 207,557 receipt chars, 4.128s; continuation failed in 1.154s, 457 chars. No source state mutation intended.

## JITK during the review — observed efficiency and limits

| Operation | Actual time | Returned characters / result |
|---|---:|---|
| Admission of pinned candidate and wiring/SDF | 28.725s | 41 sources, 9,596 KPs |
| Policy lookups (8 concurrent) | 10.785s wall | 24,574 chars; 4 locked errors, 3 partial, 1 complete |
| Re-run only 4 locked sequentially | 8.318s aggregate | 57,066 chars; all complete |
| Batch resolve 3 partial policy sources | 1.871s | 120,969 chars, all 3 resolved |
| Candidate exact-source SDF/code lookups (4) | 8.901s aggregate | 227,128 chars |
| 10 read-only chains | 24.299s aggregate | 27,620 chars |
| Corrected cursor test | 5.282s aggregate | 208,014 chars, continuation failed |
| Broad hybrid question on engineering domain with deduplicate:true | 60.585s | transport global timeout, no KPs returned |

The open query was "Which SDF principles govern release readiness, failure recovery, retrieval coverage, source fidelity and observability?" Scope was the authorized engineering domain; no source/method assumption or custom limit; no retry. The actual owner may still have been working after the transport timed out; no claim of cancellation or proven causal bottleneck. No complete receipt reached the model. Tool-side field extraction kept full large receipts out of the conversational context, used exact evidence spans for review, and retained canonical IDs. These are receipt characters, not measured LLM token counts. A single broad timeout is operationally material but does not establish decomposition of latency or corpus scaling. The 41-source candidate admission plus older sources demonstrates why version verification matters.

## Disposition

REJECTED / HOLD under the release-team gate. Fix R1–R13 or obtain explicit risk/scope disposition where genuinely staged/inherited; verify R14–R15 against applicable SDF and evidence. Run candidate's exact existing conformance and relevant regression tests, prove installed/packaged lifecycle with appropriate disposable fixtures and independent customer/persona journeys. Tag only after explicit successful review and human acceptance. No tag created. Do not introduce additional frameworks or undo the owner's approved expanded retrieval; make existing seams truthful and operational. 

## Complete changed-file scope

- .github/workflows/jitk-homebrew.yml (modified, +16/-10)
- .github/workflows/jitk-json-write-experiment.yml (added, +88/-0)
- .github/workflows/jitk-release.yml (modified, +8/-4)
- knowledge-positions/ROADMAP.md (modified, +9/-0)
- knowledge-positions/SDF/README.md (modified, +3/-3)
- knowledge-positions/TECHNICAL-DEBT.md (added, +72/-0)
- knowledge-positions/contracts/native-ingestion.md (modified, +12/-4)
- knowledge-positions/languages/rust/knowledge-writer/writer.rs (modified, +72/-13)
- knowledge-positions/languages/rust/universal-extractor/KP-CAPTURE-MAPPING.md (added, +31/-0)
- knowledge-positions/languages/rust/universal-extractor/src/lib.rs (modified, +96/-2)
- knowledge-positions/languages/rust/universal-extractor/src/main.rs (modified, +7/-2)
- knowledge-positions/methods/retrieval.md (modified, +16/-0)
- knowledge-positions/research/ladybug/COMPOSITE-DISCOVERY-ACCEPTANCE.md (modified, +36/-0)
- knowledge-positions/research/ladybug/RUNBOOK.md (modified, +10/-0)
- knowledge-positions/research/ladybug/runtime/Cargo.lock (modified, +2/-1)
- knowledge-positions/research/ladybug/runtime/Cargo.toml (modified, +3/-1)
- knowledge-positions/research/ladybug/runtime/README.md (modified, +17/-0)
- knowledge-positions/research/ladybug/runtime/build.rs (modified, +1/-15)
- knowledge-positions/research/ladybug/runtime/contract/surface.json (modified, +7/-2)
- knowledge-positions/research/ladybug/runtime/experiments/rc21-response-deduplication.md (added, +81/-0)
- knowledge-positions/research/ladybug/runtime/experiments/rc21-response-deduplication.py (added, +196/-0)
- knowledge-positions/research/ladybug/runtime/fixtures/rc21-trace-multiply.rs (added, +3/-0)
- knowledge-positions/research/ladybug/runtime/implementation.json (modified, +0/-1)
- knowledge-positions/research/ladybug/runtime/src/admit.rs (modified, +2/-5)
- knowledge-positions/research/ladybug/runtime/src/bundle.rs (modified, +1/-1)
- knowledge-positions/research/ladybug/runtime/src/enrich.rs (modified, +13/-38)
- knowledge-positions/research/ladybug/runtime/src/graph.rs (modified, +50/-0)
- knowledge-positions/research/ladybug/runtime/src/mcp.rs (modified, +4/-2)
- knowledge-positions/research/ladybug/runtime/src/ranked.rs (modified, +34/-111)
- knowledge-positions/research/ladybug/runtime/src/resolve.rs (modified, +8/-11)
- knowledge-positions/research/ladybug/runtime/src/search.rs (modified, +311/-13)
- knowledge-positions/research/ladybug/runtime/src/similarity.rs (modified, +10/-10)
- knowledge-positions/research/ladybug/skills/jitk-ladybug/SKILL.md (modified, +2/-0)
