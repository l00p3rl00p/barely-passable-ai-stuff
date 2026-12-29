# Ladybug Rust runtime: Phase 1 conformance matrix

The recorded outputs cited below (`tests/evidence/`, `conformance/reports/`) were removed on 2026-12-29. Read them in git at `ba1977e7`.

**Outcome: Phase 1 is NOT established.** This matrix counts a requirement as verified only when stamped
evidence at **f694b47** proves it; the evidence was stamped by `tests/evidence.sh` and committed in
ce6adae. Reading code alone is not proof; such rows say **code-only**. If a row cannot point to
evidence, it is not MET. The SDF has not changed since 71a0386.

- Spec: `knowledge-positions/research/ladybug/JITK-Ladybug-SDF-Conformance-Review.md` (cited as
  **Review**). Also `knowledge-positions/conformance/requirements.md` (**Req**),
  `conformance/mcp-operational-checklist.md` (**MCP-CL**), and the checklists Req and
  `conformance/README.md:18-33` (the mandatory register) point to.
- Evidence: `runtime/tests/evidence/*.json` at f694b47. `F#N` means call index N in file F (for
  example `write#34` is call 34 of `write-wire.json`). Cargo tests come from `cargo-test.json`
  (30 passed, 7 ignored; an ignored test proves nothing). Lifecycle steps come from
  `lifecycle-gateway-independence.json`.
- Status meanings:
  - MET: stamped evidence covers the requirement.
  - PARTIAL: stamped evidence covers part of it; the gap is named.
  - NOT MET: no stamped evidence, or the requirement was not executed.
  - N/A: not applicable, with the reason given.
  - BLOCKED: an external condition (scope, missing SDF input, or an authority this work lacks) prevents it; the condition is named. (Added 2026-12-09.)

## A. Conformance review (Review)

| ID | Requirement (brief) | Status | Evidence | Gap |
|---|---|---|---|---|
| R-1.14 | Rust runtime with no Python runtime dependency or subprocess; reuse the shared extractor (Review:14) | MET | `capabilities` identity `runtime_dependencies.python:false` is served (write#0). Every wire file was driven against the Rust binary only; **[bb12792]** retrieval-wire runs with PATH=/nonexistent (fixture env) and every call completes; the observation comes from the linked extractor crate `jitk-extractor-0.1.0@cf670206` (retrieval-wire#42); capabilities `python:false`, language Rust (#43); linked-libraries.json: no Python library linked | — |
| R-1.15 | One logical record and canonical identity; no parallel store (Review:15) | PARTIAL | `reset_knowledge` reattaches to the identical ID with identical hashes (tools#56,#70); `import` with preserved==3 (parsers#26) | No stamped single-source audit (see SSC row); F3 resolved (f3-reference-storage.json: text stored once, text bytes 92,313 to 16,190; f3-legacy-layout.json: an old-layout database reads identically). Was: (confirmed mechanism, amplification unmeasured; OR-02, common-record §3 :9-11): reference mode stores literal lexical text per position with overlapping parent/child spans (admit.rs:337-369) |
| R-3.1 | Preserve available knowledge at admission, references included (Review:46) | MET | `get` serves the name and lexical recorded at admission (write#34); the opaque source keeps its byte span and digest with lexical honestly null (parsers#22); **[bb12792]** a reference-mode heading keeps the name and lexical recognised at admission, with `source_access.read == false` (reference-wire#4); searchable without reading the original (#3) | — |
| R-3.2 | Get is independent of the original; Resolve verifies; typed failures (Review:54) | MET | Changed original: get served (write#50), resolve `source_changed` (write#51). Moved original: get served (write#54), resolve `source_inaccessible` (write#55). Missing original: resolve `source_inaccessible` (write#59) | — |
| R-3.3 | Ordinary search must not acquire originals; ranked is explicit with bounded coverage (Review:62) | MET | ranked is selected explicitly with `coverage.sources_searched` (parsers#2, #18); candidate verification refused with ranked (ranked#3); hybrid with candidate (read#14); **[bb12792]** originals changed on disk: lexical search returns the recorded version with no source_changed (retrieval-wire#12); structural results identical (#13); get returns the same record with `source_access.read == false` (#14); only resolve reports source_changed (#16) | — |
| R-3.4 | Neighbors read recorded relations directly (Review:70) | MET | neighbors with filters, a cursor and complete coverage (read#9, #26); relations restored after reset (tools#58); office part_of (parsers#11, #12); **[25ba7c9]** neighbors identical after the original is deleted (phase1#17-18, asserts `data.edges == ${4:data.edges}`); control resolve `source_inaccessible` (phase1#19) | — |
| R-3.5 | Counts and lists answer from recorded values; no audit of unrelated sources (Review:78) | MET | exact count equals the listed population (write#43, #44); zero (write#42); truncated list is not the population (write#45); incomplete coverage claims no count (read#24); **[bb12792]** the count is unchanged and its reply names neither the changed nor the unrelated source (retrieval-wire#15); shown by the reply, not by a read counter | — |
| R-3.6 | Capabilities, callable schemas and guidance agree (Review:86) | MET | every tool advertised in workspace mode reaches its own dispatch (dispatch#0-30, asserts `!~ unsupported_operation`); answer kinds advertised equal those supported (read#36); 27 canonical operations accounted for (write#0); unknown argument refused by name (read#31) | — |
| R-4.1 | Moved passage: candidate by recorded position, verify before calling it current (Review:94) | MET | moved original: get served, resolve refused, verify `partial` with a limitation naming the source (write#53-56); **[bb12792]** moved passage: the stale ID is refused by resolve (retrieval-wire#26); the recorded text finds the candidate at the new location (#28); its bytes verify equal to the recorded passage before use (#29) | — |
| R-4.2 | Missing source: keep facts, qualify availability, find an alternative (Review:95) | MET | rescan reports `missing_sources` with records kept (tools#49); still retrievable (tools#50); resolve typed (write#59); **[bb12792]** deleted source: recorded facts returned (retrieval-wire#31), availability qualified `source_inaccessible` (#32), alternative found (#33) and verified (#34) | — |
| R-4.3 | No alternative: keep the historical/unresolved record (Review:96) | MET | discovery on a superseded version stays retained and is reported unresolved (tools#69); changed-source findings reported unresolved (tools#36) | — |
| R-4.4 | Rebuild keeps registrations, accepted discoveries and resonance; missing originals do not permit erasure (Review:98) | MET | reset refused while an original is missing (tools#55, #65); the discovery survives with identical hashes (tools#56-58, #63, #67-70); other database unchanged (tools#71); unparseable source means nothing cleared (tools#73-76); `reset::tests::rebuild_rolls_back_in_full` (tools#71 is only a status call; it has no before/after counts for the other database); **[4d5df01]** project B record and relation counts equal before and after A's rebuild (projects#5, #8); the accepted discovery stays on A (projects#7, #9) and never reaches B (projects#10) | — |
| R-5.1 | Touch-1 preparation: no redundant blocking; touch 0 retrievable at once (Review:102) | PARTIAL | lifecycle `automatic_touch1_after_hosted_scan` (worker completed, 36 affected); `bounded_deep_json_owner_responsive` (other clients served during the scan, max 0.079 s) | Listed as a concern, not a requirement; redundant reconstruction not measured |
| R-5.2 | Status and maintenance responsive; availability, progress and integrity kept distinct (Review:103) | MET | lifecycle `status_before`, `call_after_restart`, `bounded_deep_json_owner_responsive`; fresh status after a change (write#60-63) | — |
| R-6.1 | rc5: staged rebuild keeps discoveries; missing sources cannot publish a destructive partial (Review:109) | MET | tools#55, #65, #73-76; `reset::tests::rebuild_rolls_back_in_full`; the full rollback is a **component proof** (in-process cargo test); the wire cases above prove the refusal and nothing-cleared paths; **[4d5df01]** the full rollback is now also proven on the wire: a fault injected after the clear and re-admission (fault-injection build) rolls back with counts identical (faults#3-4); the release binary ignores JITK_LADYBUG_FAULT (faultenv#1-2) | — |
| R-6.2 | rc5: grouped audit and stable observations; correct failure tags (Review:110) | MET | maintain healthy (write#18, #19); GA1 audit `edge_endpoint_inactive == 0` (tools#80, #86); **[4d5df01]** `maintain::tests::audit_writes_nothing` (fresh in-repo database audits healthy, bytes unchanged: no false corruption) and `defects_detected_repaired_and_reaudited` (injected defects get the right tags) now run (cargo-test.json, 0 ignored; **component proofs**); a post-commit step failure is tagged with its step and effect (faults#1); imported records are not falsely incomplete (imported#9) | — |
| R-6.3 | rc5: path-word crowding, compatible profiles, consistent fusion (Review:111) | PARTIAL | **[25ba7c9]** the profile input drops the source key (path-word crowding correction: `profile_input == "ladybug-profile-input-v2-without-source-key"`); vectors bound to the previous profile input are counted and ranked separately, not discarded (profile#1) | Consistent ranking/fusion across the old and new profiles is not asserted |
| R-6.4 | rc5: bounded remote acquisition, exact pagination, routing and identity safeguards (Review:112) | MET | remote reference/ingest/no-op/mode conflict (parsers#13-16); pages 50/20/57/200 and 0/201 refused (read#18-23); cursors (ranked#4-6, read#26-28); `binding_gate` 409/409/200; **[bb12792]** F2 (remote) and F4 (continuation) resolved: remote-maint-wire#4-12, walk-wire#1-12, retrieval-wire#44-56 | Note for the user: Dropbox and other login providers now get a typed `login_required` hand-off instead of an adapter; the SDF requires the failure to stay visible, not a provider |
| R-6.5 | rc5: root binding, scoped scans, collision and escape checks (Review:113) | MET | write#5, #35-37, #72, #73; `resolve::tests::local_paths_stay_inside_root`; `local_paths_stay_inside_root` is a **component proof**; the wire cases above prove the root and escape checks | — |
| R-2 | Phase 1 YES for all 8 components (Review:21-34) | NOT MET | — | Follows from the NOT MET and PARTIAL rows below |

## B. UKC core tests (Req:13-38)

| ID | Requirement (brief) | Status | Evidence | Gap |
|---|---|---|---|---|
| UKC-01 | Every entry path resolves one exact canonical ID with the same values (Req:15) | PARTIAL | **[25ba7c9]** one unit through eight entry paths: vector (ukc01#3), n-gram (#5), title/literal (#6), structural (#7), ranked (#8), observed link (#10), graph method (#11), answer (#13), all asserted to give the same canonical ID; get (#4) and resolve bytes (#12) agree; location, source and kind asserted equal for the vector, n-gram and answer paths, and values for the answer path; **[bb12792]** location, source and kind are asserted equal on the literal, structural, ranked and graph paths too (ukc01-wire#6-8, #11) | Search rows and neighbor edges carry no values (name, lexical), so "the same known shared values" is shown only through get, resolve and answer |
| UKC-02 | Parsed parent/child/sibling order traversable as observed edges at once (Req:16) | MET | office part_of edges (parsers#11, #12, touch 1); `enrich::tests::markdown_groups_match_enclosing_start`; **[25ba7c9]** at touch 0 (no enrichment in the fixture), the module contains its definitions with native-parser origin (phase1#6) and a function's five children carry native order 3, 4, 5, 9, 10 (phase1#7); both assert no deterministic-enrichment edge | — |
| UKC-03 | Literal preservation through OKF export→import (Req:17) | PARTIAL | export then import: no_op with observations preserved (parsers#25-26); cleared observation written once, repeat no_op (parsers#30-31); exact Unicode bytes kept (unicode#3); **[4d5df01]** byte round trip: export (paged) → reset_all → import → re-export is byte-identical (ukc15-roundtrip#5-17, #17 compares the assets); `export::tests::export_import_byte_round_trip` runs (component proof) | Export is not checked against the pinned OKF version |
| UKC-04 | Missing values stay explicitly unknown (Req:18) | PARTIAL | opaque lexical null (parsers#22); count null when coverage is incomplete (read#24); **[25ba7c9]** at touch 0 a heading has `proximity == {"status":"unknown"}` (missing vector) and `name == null` (missing title) (phase1#3); **[bb12792]** unknown location with span null, missing vector and title (honest-wire#3-4); a link to an absent file invents no relation (honest-wire#6-7), while a link to an admitted file is recorded (#9) | The unknown relation is shown by absence, not marked explicitly unknown |
| UKC-05 | Admit with no LLM, encoder or network; access before vectors (Req:19) | PARTIAL | scans complete in the harness; ranked works on admitted data before touch 1 (parsers#2 before #9); lifecycle bounded scan | No stamped assert that no encoder or network ran during admission |
| UKC-06 | Known edge queryable at once with direction, type and provenance (Req:20) | MET | neighbors completed (write#15, read#8); **[25ba7c9]** the Markdown link is a `links_to` edge at touch 0 with subject, target, origin `native-parser`, qualification `observed` and its href, from both ends (phase1#4-5) | — |
| UKC-07 | Enrichment delta: evidence-backed only, idempotent (Req:21) | MET | deterministic rerun is a no_op (write#9-10, parsers#9-10); qualified enrich, then repeat no_op (tools#23-24); unqualified refused (tools#26-28); version conflict (tools#29); frozen at touch 3 (tools#32-33); rechecked 2026-12-09: each cited call has the stated outcome; tools#24 is a registry replay; content-level repeat under a new request_id is a no_op (`conformance-runs/ukc16-woburn.json`#10) | — |
| UKC-08 | Vector profile: reject mismatches; reproduce own encoder deterministically (Req:22) | MET | `similarity::tests::semantic_query_matches_python_float32` and `similarity_matches_python_exactly`; **[25ba7c9]** a wrong declared model digest refuses the encoder and compares no recorded vector (profile#0); previous-profile vectors are kept separate (profile#1); **[bb12792]** identical text in two sources gives identical semantic and n-gram vectors (encoder-wire#7-8); clearing and re-enriching reproduces every vector exactly (encoder-wire#9-12); with profile#0-1 the mismatch rejection | — |
| UKC-09 | Imperfect lead investigated end to end (Req:23) | MET | recorded run `conformance-runs/ukc09-mcp10-mcp14-investigation.json`: misspelt query without a direct answer (#11), refined lead (#12), resolve gives exact verified text (#14), neighbor places it (#15), second source agrees (#17); **[4d5df01]** stamped: ukc09-investigation#3-11 over the in-repo core/ docs (lexical finds nothing #4; ngram/semantic lead to lifecycle.md #5-6; ranked rephrase first #8; resolve verifies #10; nonsense query empty #11) | The stamped corpus is core/ (the recorded run used 149 files) |
| UKC-10 | Changed source refuses stale exact reads and keeps prior evidence (Req:24) | MET | write#49-52 (get served, resolve `source_changed`, verify invalid); tools#36 | — |
| UKC-11 | Recreate projections from sources and accepted discoveries (Req:25) | MET | reset_all to 0 records, then reset_knowledge reattaches with identical hashes (tools#67-70); parsers#28-31; **[bb12792]** vector projections are recreated exactly after clearing (encoder-wire#9-12); remote sources are cleared and rebuilt in reference mode with the same identities (remote-maint-wire#6-8) | — |
| UKC-12 | Cross-language agreement (Req:26) | N/A | — | Single-language certification (Req:38); Python is not a conformance reference (user decision) |
| UKC-13 | A known locator does not grant access (Req:27) | PARTIAL | project isolation both ways (write#21, #22); unknown scope (write#24, read#7); receipt for another KP refused (tools#47); bearer and binding gate (lifecycle `binding_gate`) | Private-locator resolution without authorization not exercised |
| UKC-14 | Source agnostic: code, HTML, Markdown, prose, conversation (Req:28) | PARTIAL | code/Markdown/JSON (write, tools); docx/pptx/xlsx/PDF/UTF-16/opaque (parsers#1-8, #21-24) | HTML and conversation sources not in a stamped fixture |
| UKC-15 | Re-run the original OpenKC/GPS proofs (Req:34) | PARTIAL | recorded Rust-MCP equivalents: `conformance-runs/ukc15-openkc-roundtrip.json` (OKF export/reset/import; 4 sampled records identical; repeat no_op), `conformance-runs/ukc15-gps-replay.json` (the trial question finds the passage; bytes verify); **[4d5df01]** stamped OKF round trip on the in-repo write-originals corpus: 79 positions exported in two pages, reset_all, one-bundle import, records equal (ukc15-roundtrip#13-14), resolve (#15), re-import no_op (#16), re-export byte-identical (#17) | The original Python probes are not present (characterization.md:27), so nothing was re-executed; a `.txt` source has no passage graph, so the 4-passage navigation cannot be replayed; the lossless AST claim was not tested |
| UKC-16 | Woburn on-touch enrichment fixture (Req:29) | MET | recorded run `conformance-runs/ukc16-woburn.json`: generic parser leaves the postal code and coordinates unlabeled (#5); evidence-quoted enrichment on the same source ID (#6); text unchanged (#8); bytes verify (#9); repeats no_op (#7, #10); **[4d5df01]** stamped: ukc16-woburn#2-11 (canonical IDs asserted literally; accepted once #6; replay no_op #7; one finding #8, #11; bytes verify #9; new request_id adds nothing #10) | Facts are explanation text, not typed fields; the enricher was the calling agent |
| UKC-17 | Seven-source reference characterization (Req:30) | PARTIAL | opaque binary keeps one identity (parsers#21-23); Office/PDF positions (parsers#3-8) | The seven declared reference sources were not run as one fixture |
| UKC-18 | Cold context recovery, asked twice cold (Req:31) | PARTIAL | clear and reconstruct with discoveries reattached (tools#67-70) | No two independent cold question runs |
| UKC-19 | Native parser fidelity: real tokens, parser version, coordinate system (Req:32) | PARTIAL | observation names the parser (parsers#23); Office span unit `office_xml_part_utf8_byte` (parsers#7); code-point spans (unicode#3); `admit::tests::admit_local_fixtures` | CommonMark/HTMLParser/CSV declared cases not stamped |
| UKC-20 | Field crosswalk and twelve graph algorithms (Req:33) | PARTIAL | `graph::tests::networkx_parity` | Crosswalk comparison not stamped; the algorithm test is a parity test, not a source-backed topology run |

## C. Lifecycle, evolution and identity checks (Req)

| ID | Requirement (brief) | Status | Evidence | Gap |
|---|---|---|---|---|
| Req-11/40 | A language-neutral runner with shared fixtures under `conformance/` (Req:11, :40) | PARTIAL | shared runner, adapter and fixtures under `conformance/` (runner/, targets/ladybug-rust.json, fixtures/fox, woburn, unicode-link); report `conformance/reports/ladybug-rust/2026-12-09-f694b47.json`: 0 failed of 270 checks, of which 153 are independent recomputations (IDs, versions, resolved bytes, blobs), 22 consistency-only, 15 drift-only (captured from this kit), 53 target self-reports, 27 outcomes; clause table in `conformance/runner/README.md`; **[4d5df01]** vector values now compared: `get_ladybug` `options.include_vectors` (paging#9-10); report `conformance/reports/ladybug-rust/2026-12-09-4d5df01.json` (same binary as the stamp): dimensions equal values and values identical across export/import for every recorded profile (consistency class); frozen expectations re-captured at parser cf670206 by coordinator ruling; **[review 1d1cc4e]** re-scored on requirements.md:38: "A second language implementation is not a precondition for single-language certification." The "no second target" gap is withdrawn | Remaining: encoder outputs are not frozen in the fixtures (fixture `expected` has no vector values); expectations other than IDs were captured from this target |
| Req-60/62 | Malformed and oversized input bounded; touch 3 freeze; reads use no budget; separate supplied-edge and Start/End fixtures (Req:60-62) | PARTIAL | deep JSON bounded (lifecycle); invalid UTF-8 refused (tools#73-77); freeze (tools#33); reads leave touches unchanged (write#33, read#25, tools-a2a#0-16) | Separate supplied-edge and ungrouped Start/End fixtures not stamped |
| Req-66/73 | Evolution: repeat with no duplicates; touch-1 idempotent; touch 2/3; affected-only on change; real native failure (Req:68-73) | PARTIAL | scan no_op (write#8); tools#23-33, #36; rollback (`reset::tests::rebuild_rolls_back_in_full`) | Concurrency with background work and machine-only no self-wake not asserted; F2 resolved for rescan/reset (remote-maint-wire#4-10; login-needing locators get a typed `login_required` hand-off, #11-12); Dropbox and other login providers have no adapter (hand-off only). Was: (confirmed capability regression, incomplete lifecycle per lifecycle.md:124-134, mcp-operations.md:24-31): remote rescan unsupported (tools.rs:375-392), reset_all excludes remote sources (reset.rs:364-390), Dropbox resolve unsupported (resolve.rs:166-179) |
| Req-75/84 | Deterministic and maintenance: A/B navigable enrichment, graph health, status before/after (Req:77-84) | PARTIAL | status before and after a change (write#60-63); audit and authorized apply (write#18-19, ranked#7); GA1 health (tools#86); **[4d5df01]** `maintain::tests` now run (cargo-test.json) | Two-source A/B case not run |
| Req-86 | Resonance numerical fixture when advertised (Req:86) | PARTIAL | reinforce counts once; conflict and invalid refused; activate (tools-a2a#6-16, tools#19-22) | Numerical fixture from `docs/resonance.md` not run |
| SDF-ID-01 | Framework identity checked against the runtime (Req:90) | PARTIAL | `capabilities` identity and 27 operations (write#0); **[25ba7c9]** identity names `sdf_version` 1.7.1 and `spec_revision` 4c2ea1a5 (phase1#14); a ukc/2 record is refused with nothing imported (phase1#15-16); declared-unsupported canonical operations (unsupported#1-8); **[bb12792]** served spec_revision, sdf_version and implementation_version equal git, the SDF README and Cargo.toml at the stamped commit (sdf-id-check.json); cross-owner routing keeps scopes distinct (cross-owner-routing.json) | Req:90 asks to compare runtime capabilities "with the actual installed implementation"; nothing is installed (SDF-INSTALL-01 is blocked by scope), so that comparison is unverified. Worker's proposed MET refused |
| SDF-MCP-01 | Whole public MCP contract (Req:94) | PARTIAL | dispatch#0-30; typed failures throughout; isolation (write#21-22); reset confirmation (tools#54, dispatch#27-29); idempotent retries (write#1-2, #68-71, #75-77; delete#20; tools#59-60); **[25ba7c9]** the six declared-unsupported canonical operations are called and answer `unsupported_operation` with no effect on records or relations (unsupported#2-8); **[review 1d1cc4e]** re-scored on requirements.md:38: "A second language implementation is not a precondition for single-language certification." A missing second target is reported as unverified, which Req:94 allows ("report missing targets as unverified"), and is no longer a gap | Remaining: field names and types not compared against `contracts/mcp-operations.md`; extensions cannot redefine canonical calls is not asserted |
| SDF-1.3 | Deterministic answers (Req:98) | MET | write#42-47; read#24, #32-35; **[25ba7c9]** exact count 276 above the 200 search page, coverage complete (count#0-1); a bounded list says it is not the population (count#2); the count is checked independently against the admission receipt (count#3); **[bb12792]** lifecycle step `sdf13_answer_during_background_enrichment` (answer while touch 1 runs equals the answer after); after a version change the count is the new population, checked against the listed results, none of the old version, and repeats identically (retrieval-wire#36-41) | — |
| SDF-NATIVE-01 | Native capability inventory and restriction justification (Req:102-108) | PARTIAL | **[25ba7c9]** native inventory discovered from the running engine: lbug 0.23.1, 282 functions offered, 22 used, none called but not offered, official extensions listed, indexes; at least 8 restrictions, each with purpose and mechanism (native#2); boundary cases: 3 hops allowed, 4 hops, node_limit above 100 and page above 200 refused, a bounded page names its continuation (native#4-8) | The justification of each restriction is asserted only by count, not content; no before/after findings record |
| Req-129 | Common-record and OKF compliance on every write (Req:129) | PARTIAL | import validation refuses bad endpoints (parsers#29) | Export is not checked against the pinned OKF version |
| SDF-ARCH-01 | Single-source checklist (`single-source-checklist.md:3-9`) | PARTIAL | recorded runs `conformance-runs/sdf-arch-01-fox.json`, `conformance-runs/or07-scale.json`; per-item pointers in `conformance-runs/README.md` part c; **[4d5df01]** the 256 MB buffer-pool scan failure is fixed (3eb567e): a post-commit step failure now gives partial with step failures, admitted > 0 (faults#1) | Allocation vs payload not separated; no per-boundary transaction counts; no storage-level duplicate audit; the 149-file corpus rerun at 256 MB (58,216 records) was a scratch run, not stamped; F3 resolved (f3-reference-storage.json: text stored once, text bytes 92,313 to 16,190; f3-legacy-layout.json: an old-layout database reads identically). Was: (confirmed mechanism, amplification unmeasured; OR-02, common-record §3 :9-11): reference mode stores literal lexical text per position with overlapping parent/child spans (admit.rs:337-369) |
| SCAN-OR | Scanner/emitter OR-01..08 (`scanner-emitter-checklist.md:79-86`) | PARTIAL | per-item pointers in `conformance-runs/README.md` part c (OR-03, -04, -05 done; OR-01, -02, -06, -07 partial) | OR-08 code review not done; no stored-fragment tamper test; no peak memory or reclaim; F3 resolved (f3-reference-storage.json: text stored once, text bytes 92,313 to 16,190; f3-legacy-layout.json: an old-layout database reads identically). Was: (confirmed mechanism, amplification unmeasured; OR-02, common-record §3 :9-11): reference mode stores literal lexical text per position with overlapping parent/child spans (admit.rs:337-369) |
| SDF-INSTALL-01 | Install/update INSTALL-01..07 (`install-update-checklist.md:6-19`) | BLOCKED | — | Blocked by scope: the review deliverable (Review:119) excludes live install, and the user said do not deploy; F5 resolved (shutdown-touch1.json: exit within the drain, whole batches only, resumption to completion). Was: (concern, not an established defect; lifecycle.md:112-122, INSTALL-03/04): shutdown drains HTTP for 10 s but not the touch-1 worker (service.rs:109-118) |
| IND-REV | Independent review (`sdf-independent-review.md`) | PARTIAL | **[review 1d1cc4e]** independent source review of PR #22 at 1d1cc4e (source only; the reviewer ran nothing), 5 findings recorded on MCP-04, MCP-05, MCP-14, R-6.4, SCAN-OR, R-1.15, MCP-13 and SDF-INSTALL-01 | No independent review recorded; Runtime execution by an independent reviewer is outstanding |

## D. Operational MCP checklist (MCP-CL)

| ID | Requirement (brief) | Status | Evidence | Gap |
|---|---|---|---|---|
| MCP-01 | Pin the protocol revision; review every spec section (MCP-CL:6) | PARTIAL | the delete fixture records negotiated 2025-11-25 (delete-wire `client`)per-section record at 2025-11-25: `conformance-runs/mcp01-protocol-probe.json`, table in `conformance-runs/README.md` part e; **[4d5df01]** newest revision 2026-07-28 served (rmcp 3.13.0; `_meta` per request; delete approval by SEP-2322 MRTR, delete-mrtr-wire 16 steps incl. file replaced between prompt and answer refused); mcp01-protocol-wire 19 checks (version negotiation, capabilities incl. resources, -32601 set, cancel); jitk://skills resources now served; -32700 on stdio accepted as an rmcp known gap (rust-sdk #938, coordinator ruling) | Progress, paging and deprecations not reviewed; malformed JSON on stdio gets no reply (accepted known gap) |
| MCP-02 | Official SDK; live discovery; typed schemas and annotations (MCP-CL:7) | MET | live tools/list and dispatch over rmcp stdio (dispatch); schemas refuse unknown arguments (read#31, write#65); **[4d5df01]** 31 tools, all with outputSchema; delete annotated destructiveHint (mcp01-protocol-wire); **[25ba7c9]** live tools/list annotations asserted for 9 tools: read_only, destructive, idempotent and open_world hints match each effect (phase1#2); 31 tools, all with outputSchema (mcp01-protocol-wire) | — |
| MCP-03 | Resources, prompts and completions evaluated; client features negotiated (MCP-CL:8) | MET | elicitation is negotiated and fails closed (delete-nocap#2, delete-http#2); **[4d5df01]** resources served and read (resources#0-3, mcp01-protocol-wire); prompts and completions not declared and answer -32601, consistent with capabilities (mcp01-protocol-wire); on 2026-07-28 a request without form elicitation fails closed (delete-mrtr-wire step "no elicitation capability") | Delete depends on client approval by user decision; this checklist warns against such dependencies |
| MCP-04 | Stateless execution (MCP-CL:9) | MET | lifecycle `call_while_owner_down`, `call_after_restart`; stateless cursors (read#26-27, ranked#4-6); **[bb12792]** F1 resolved: cross-owner-routing.json (all 10 steps true) | — |
| MCP-05 | Authorization, read-only vs mutation, isolation, limits, retries (MCP-CL:10) | MET | `binding_gate`; unauthorized apply (ranked#7); workspace-only tools (tools-a2a#17); limits (read#22-23, #28, #30); isolation (write#21-22); rechecked 2026-12-09: ranked#7 unauthorized, tools-a2a#17 unsupported_operation, read#22-23/#28/#30 invalid_input with the range, write#21-22 invalid_identity; **[bb12792]** F1 resolved: cross-owner-routing.json (no token in any result; the answer is used only when its binding matches) | — |
| MCP-06 | Inventory algorithms and expose them (MCP-CL:13) | PARTIAL | `native_working_set` (read#16); `graph::tests::networkx_parity`; **[25ba7c9]** capabilities lists graph algorithms (incl. shortest_path), search methods (incl. semantic_vector) and that the ALGO extension is not loaded (native#2) | No stamped comparison against the SDF algorithm crosswalk |
| MCP-07 | Compound multi-method, multi-hop retrieval (MCP-CL:14) | MET | hybrid (ranked#2, read#14); **[25ba7c9]** one search request with two methods (exact, lexical) and a bounded 3-hop graph traversal reaches tool.py (phase1#11); neighbors at 1 hop gives 2 IDs and at 3 hops 18 IDs incl. tool.py (phase1#12-13) | — |
| MCP-08 | Literal lexical only as an explicit last resort; ranked distinct (MCP-CL:15) | MET | unsupported method names the real methods (read#29); **[bb12792]** hybrid without lexical adds no lexical match (retrieval-wire#17-18); no match gives no fallback (#19); ranked discloses matched terms and returns a verified excerpt (#20) | — |
| MCP-09 | Algorithmic answers: traversal, shortest path, ranking (MCP-CL:16) | MET | `graph::tests::networkx_parity`; **[25ba7c9]** shortest path over recorded edges, 4 nodes (phase1#8); no path within the bounded view is `partial` with "no path in bounded returned graph", not absence (phase1#9); reachability (phase1#10); ranking by ranked search (parsers#2) | — |
| MCP-10 | End-to-end imperfect-lead investigation (MCP-CL:17) | PARTIAL | recorded run `conformance-runs/ukc09-mcp10-mcp14-investigation.json`: fuzzy/ngram/ranked, bounded neighbors, resolve, no-result (#21), 18 calls / 116,655 bytes / 4.37 s, read-only (#5 vs #23), a fresh owner per batch; **[4d5df01]** stamped investigation (ukc09-investigation#3-11) | No baseline comparison; the compound hybrid call (#19) did not find the answer; no HTTP cold client |
| MCP-11 | Skill and guidance updated with real examples (MCP-CL:18) | PARTIAL | `native_skill` served (tools#7-8, tools-a2a#4); guide choices (tools#3-6) | Skill content accuracy not verified |
| MCP-12 | Independent execution with exact revisions (MCP-CL:19) | PARTIAL | `evidence.sh` stamps commit and binary sha (provenance) | Not independently executed |
| MCP-guide | Ambiguous intents return structured choices; no implicit consent (MCP-CL:25-35) | MET | reset/replace give choices with performed:false (tools#5, tools-a2a#3); fuzzy target (tools#4); ambiguous delete refused (tools#6); delete needs the client's approval prompt (delete#9-21) | — |
| MCP-13 | Paging over more than 200 matches; bounds; stable continuation; latency (MCP-CL:42) | PARTIAL | 276 matches: 50/20/57/200, and 0/201 refused (read#18-23); cursor scope and expiry (ranked#5-6); **[bb12792]** walk-wire#1-12: full walk 200 + 76 disjoint, matching 276; stale and foreign cursors refused; ms and bytes per call | The installed client is not exercised (needs an install); a slow-source receipt/poll is not shown |
| MCP-14 | Adaptive multi-method investigation (MCP-CL:43) | PARTIAL | same receipt: two adaptive combinations from returned IDs (#12 to #14-17; #22 working set), a contradiction (#20: rebuild unsupported though runbooks name it), no-result (#21), stop decision in the README; **[4d5df01]** the rebuild contradiction is resolved in the docs (fd8cf1f): `rebuild-database` is a Python CLI operator command; capabilities report canonical rebuild unsupported and reset_knowledge supported (ukc09-investigation#3) | No same-ID/different-span or overlapping-span cases; resonance not exercised; F1 resolved (cross-owner-routing.json: reads and a mutation routed each way, 16 concurrent reciprocal calls, no token in any result, endpoint removed on exit); was: (confirmed regression): workspace.rs:64-81 opens another database directly and answers database_busy while a managed owner holds it; the previous implementation routed through the active owner |

## Totals (as of a629814; superseded by the 2026-12-09 update below)

| Status | Rows |
|---|---|
| MET | 13 |
| PARTIAL | 40 |
| NOT MET | 15 |
| N/A | 1 |
| **Total** | **69** |

The rows that are not MET (PARTIAL and NOT MET) are listed in the tables above with their gaps. The
NOT MET rows are R-6.3, R-2, UKC-01, UKC-09, UKC-15, UKC-16, Req-11/40, SDF-NATIVE-01, SDF-ARCH-01,
SCAN-OR, SDF-INSTALL-01, IND-REV, MCP-01, MCP-10 and MCP-14.

## Update 2026-12-09: recorded runs and watchdog #28

The row edits above are listed here, with the previous status, so the change can be traced. New
evidence is in `conformance-runs/` (see its README). It is **recorded** run evidence from the
f694b47 binary (sha256 `87135cc8...46bf8d`) over the real stdio owner on disposable copies. It is
not an `evidence.sh` stamp.

| Row | Was | Now | Why |
|---|---|---|---|
| R-4.4 | MET | PARTIAL | Watchdog #28: tools#71 is a status call, not before/after counts for the other database |
| R-6.1 | MET | MET | Cargo test marked component proof; wire cases tools#55, #65, #73-76 prove refusal and nothing cleared |
| R-6.5 | MET | MET | Cargo test marked component proof; wire cases write#5, #35-37, #72-73 prove the root and escape checks |
| UKC-07 | MET | MET | Rechecked call by call; added a content-level no_op under a new request_id |
| MCP-05 | MET | MET | Rechecked call by call |
| UKC-09 | NOT MET | MET | Recorded end-to-end imperfect-lead run |
| UKC-15 | NOT MET | PARTIAL | Inputs found; Rust-MCP equivalents run; the original probes are absent |
| UKC-16 | NOT MET | MET | Recorded Woburn run; caveats in the row |
| Req-11/40 | NOT MET | BLOCKED | The SDF has no runner or fixtures in `conformance/` to run against |
| SDF-ARCH-01 | NOT MET | PARTIAL | Items run with pointers; allocation and duplication audit not done |
| SCAN-OR | NOT MET | PARTIAL | OR-03/04/05 done; OR-01/02/06/07 partial; OR-08 not done |
| SDF-INSTALL-01 | NOT MET | BLOCKED | Scope (Review:119) and the user's "do not deploy" |
| MCP-01 | NOT MET | PARTIAL | Per-section record at 2025-11-25; two findings; the pin conflict is for the user |
| MCP-10 | NOT MET | PARTIAL | Run recorded; no baseline comparison |
| MCP-14 | NOT MET | PARTIAL | Two adaptive combinations recorded; span cases and resonance missing |

New findings from the runs:
- The 149-file corpus scan at a 256 MB buffer reports `failed native_failure` with no receipt,
  although all sources were committed.
- A malformed JSON line gets no -32700 reply.
- The initialize instructions advertise `jitk://skills` resources, but the server serves none.
- Runbooks name a rebuild command that the runtime reports as unsupported for consumers.
- `export_okf` refuses more than 50 IDs per call.

### Totals (recounted from the table rows after these edits)

| Status | Rows |
|---|---|
| MET | 14 |
| PARTIAL | 47 |
| NOT MET | 5 |
| BLOCKED | 2 |
| N/A | 1 |
| **Total** | **69** |

- NOT MET: R-6.3, R-2, UKC-01, SDF-NATIVE-01, IND-REV.
- BLOCKED: Req-11/40, SDF-INSTALL-01.
- Phase 1 is still **not established**.

## Update 2026-12-09 (later): shared conformance runner

The user approved adding the shared test folder. New files only were added under `conformance/`;
no existing spec text there was edited.

| Row | Was | Now | Why |
|---|---|---|---|
| Req-11/40 | BLOCKED | PARTIAL | The runner, adapter, fixtures and report now exist. A run against the f694b47 binary (sha256 `87135cc8...46bf8d`) over stdio gave 270 checks, 0 failed, and it matched the frozen fixtures on a second fresh run. Gaps: vector values and encoder outputs are not comparable over MCP, and only one target has run the fixtures |

### Totals (recounted from the matrix rows above the first Totals heading, after this edit)

| Status | Rows |
|---|---|
| MET | 14 |
| PARTIAL | 48 |
| NOT MET | 5 |
| BLOCKED | 1 |
| N/A | 1 |
| **Total** | **69** |

- BLOCKED: SDF-INSTALL-01.
- Phase 1 is still **not established**.

## Update 2026-12-09 (watchdog #29)

- **Req-11/40 stays PARTIAL.** The table body already showed PARTIAL; BLOCKED appears only in the
  change-log history above. The evidence cell now splits the 270 checks by class: 153
  independent, 22 consistency, 15 drift, 53 target self-report, 27 outcome. The report was
  regenerated with a `class` on every check (still 0 failed).
- **UKC-16 stays MET.** The requirement (requirements.md:29) asks for:
  - the recognised existing location facts and any justified relationships appended to the same
    ID by a declared location-aware parser or evidence-grounded enricher;
  - the original text not rewritten;
  - no duplication on repeat.

  It does not require typed location fields ("a native location parser *may* capture the same
  fields"). The recorded run does all of this, with the facts as evidence-quoted explanation text.
  If typed fields are wanted, that is a stricter reading for the user to choose.

### Totals (recounted from the matrix rows above the first Totals heading)

| Status | Rows |
|---|---|
| MET | 14 |
| PARTIAL | 48 |
| NOT MET | 5 |
| BLOCKED | 1 |
| N/A | 1 |
| **Total** | **69** |

## Update 2026-12-09 (parser branch, stamped at 4d5df01)

**Evidence for these edits.** All of it is stamped by `tests/evidence.sh` at runtime source
**4d5df01**:
- binary sha256 `84aa445c…d7f0d`;
- 0 expectation mismatches;
- `cargo-test.json`: 41 passed, 0 ignored.

The conformance report `conformance/reports/ladybug-rust/2026-12-09-4d5df01.json` was run on the
same binary. In the table rows, these additions are marked **[4d5df01]**. Older `F#N` citations
point to the f694b47 evidence committed in ce6adae, and git keeps those files.

| Row | Was | Now | Why (commit; evidence) |
|---|---|---|---|
| R-4.4 | PARTIAL | MET | ca558d6; projects#5, #7-10: project B's counts are equal before and after A's rebuild, and the discovery stays on A only |
| R-6.1 | MET | MET | d3ed35c and ca558d6; faults#3-4: full rollback proven on the wire with a fault-injection build; faultenv#1-2: the release binary ignores the fault variable |
| R-6.2 | PARTIAL | MET | 2052e3a; the maintain tests now run (component proofs: a clean database audits healthy, and injected defects get the correct tags); faults#1: step failures are tagged; imported#9 |
| UKC-03 | PARTIAL | PARTIAL | 96138d9 and 2052e3a; byte-identical export→import→export (ukc15-roundtrip#17, cargo test). Still open: the pinned OKF version is not checked |
| UKC-09 | MET | MET | f043e22; now stamped (ukc09-investigation#3-11) |
| UKC-15 | PARTIAL | PARTIAL | f043e22; stamped round trip on the in-repo corpus (ukc15-roundtrip#5-17). The original probes are still absent |
| UKC-16 | MET | MET | f043e22; now stamped (ukc16-woburn#2-11) |
| Req-11/40 | PARTIAL | PARTIAL | 96138d9; vector values are compared (paging#9-10; report vector checks). Fixtures were re-captured at parser cf670206 by coordinator ruling. There is still only one target |
| Req-75/84 | PARTIAL | PARTIAL | 2052e3a; the "maintain tests ignored" gap is closed. The A/B case was not run |
| MCP-01 | PARTIAL | PARTIAL | 6918616 and 0e1790f (2026-07-28 and MRTR delete), 703cb82 (resources); mcp01-protocol-wire, delete-mrtr-wire. -32700 on stdio is accepted as an rmcp known gap (rust-sdk #938) |
| MCP-02 | PARTIAL | PARTIAL | f043e22; outputSchema and the delete annotation are asserted (mcp01-protocol-wire) |
| MCP-03 | PARTIAL | MET | 703cb82 and f043e22; resources served and read (resources#0-3); prompts and completions are consistently absent; MRTR fails closed without form elicitation (delete-mrtr-wire) |
| MCP-10 | PARTIAL | PARTIAL | f043e22; the investigation is stamped. Still no baseline comparison |
| MCP-14 | PARTIAL | PARTIAL | fd8cf1f; the rebuild contradiction is resolved in the docs (ukc09-investigation#3) |
| SDF-ARCH-01 | PARTIAL | PARTIAL | 3eb567e; the buffer-pool scan failure is fixed (faults#1). The audits are still open |

**Coordinator rulings recorded here:**
- Frozen fixtures re-captured at the new parser identity.
- The runner hunks are accepted.
- -32700 on stdio is accepted as a known gap.
- PDFium stays at 8125.

### Totals (recounted from the matrix rows above the first Totals heading)

| Status | Rows |
|---|---|
| MET | 17 |
| PARTIAL | 45 |
| NOT MET | 5 |
| BLOCKED | 1 |
| N/A | 1 |
| **Total** | **69** |

- NOT MET: R-6.3, R-2, UKC-01, SDF-NATIVE-01, IND-REV.
- BLOCKED: SDF-INSTALL-01.
- Phase 1 is still **not established**.

## Update 2026-12-09: re-assessment against the final stamp at 25ba7c9 (627572c)

Every row that was not MET was re-read against the stamped calls and asserts in
`tests/evidence/*.json` at 25ba7c9 (32 files, all with 0 failed asserts). A row moved only where
the asserts prove its requirement text. In this table the "Kept" lines record new evidence that
does not yet prove the whole requirement. A row was also kept when its only new proof is a
component (cargo) test. Rows not listed had no new stamped evidence that changes them.

| Row | Was | Now | Evidence | Note |
|---|---|---|---|---|
| R-3.4 | PARTIAL | MET | phase1-wire#17-19 | moved |
| R-6.3 | NOT MET | PARTIAL | profile-wire#1 | moved |
| UKC-01 | NOT MET | PARTIAL | ukc01-wire#3-13 | moved |
| UKC-02 | PARTIAL | MET | phase1-wire#6-7 | moved |
| UKC-04 | PARTIAL | PARTIAL | phase1-wire#3 | status kept; evidence added and gap narrowed |
| UKC-06 | PARTIAL | MET | phase1-wire#4-5 | moved |
| UKC-08 | PARTIAL | PARTIAL | profile-wire#0-1 | status kept; evidence added and gap narrowed |
| SDF-ID-01 | PARTIAL | PARTIAL | phase1-wire#14-16, unsupported-wire#1-8 | status kept; evidence added and gap narrowed |
| SDF-MCP-01 | PARTIAL | PARTIAL | unsupported-wire#2-8 | status kept; evidence added and gap narrowed |
| SDF-1.3 | PARTIAL | PARTIAL | count-wire#0-3 | status kept; evidence added and gap narrowed |
| SDF-NATIVE-01 | NOT MET | PARTIAL | native-wire#2-8 | moved |
| MCP-02 | PARTIAL | MET | phase1-wire#2; mcp01-protocol-wire | moved |
| MCP-06 | PARTIAL | PARTIAL | native-wire#2 | status kept; evidence added and gap narrowed |
| MCP-07 | PARTIAL | MET | phase1-wire#11-13 | moved |
| MCP-09 | PARTIAL | MET | phase1-wire#8-10; parsers-wire#2 | moved |

### Totals (recounted from the matrix rows above the first Totals heading)

| Status | Rows |
|---|---|
| MET | 23 |
| PARTIAL | 42 |
| NOT MET | 2 |
| BLOCKED | 1 |
| N/A | 1 |
| **Total** | **69** |

- NOT MET: R-2, IND-REV.
- BLOCKED: SDF-INSTALL-01.
- Phase 1 is still **not established**.

## Update 2026-12-10: independent source review of PR #22 (at 1d1cc4e)

The reviewer read the source and ran nothing. The five findings are recorded as open items on
their rows. A MET row that a finding contradicts is downgraded until the finding is resolved by
stamped evidence. The finding texts are as relayed by the coordinator; the review document itself
is not in this repository.

| Row | Was | Now | Why |
|---|---|---|---|
| IND-REV | NOT MET | PARTIAL | a source review was performed; runtime execution is outstanding |
| Req-11/40 | PARTIAL | PARTIAL | re-scored on requirements.md:38; still PARTIAL for encoder outputs |
| SDF-MCP-01 | PARTIAL | PARTIAL | re-scored on requirements.md:38; still PARTIAL for the contract field comparison |
| MCP-04 | MET | PARTIAL | the cross-database routing finding contradicts MET until it is resolved |
| MCP-05 | MET | PARTIAL | the cross-database routing finding contradicts isolation until it is resolved |
| MCP-14 | PARTIAL | PARTIAL | finding added |
| R-6.4 | MET | PARTIAL | the remote rescan/reset lifecycle finding contradicts MET until it is resolved |
| SCAN-OR | PARTIAL | PARTIAL | finding added |
| R-1.15 | PARTIAL | PARTIAL | finding added |
| MCP-13 | PARTIAL | PARTIAL | finding added |
| SDF-INSTALL-01 | BLOCKED | BLOCKED | finding added |

### Totals (recounted from the matrix rows above the first Totals heading)

| Status | Rows |
|---|---|
| MET | 20 |
| PARTIAL | 46 |
| NOT MET | 1 |
| BLOCKED | 1 |
| N/A | 1 |
| **Total** | **69** |

- NOT MET: R-2.
- BLOCKED: SDF-INSTALL-01.

## Update 2026-12-10 (later): review finding texts placed

The full finding texts replace the short open items on every row. Placements:

| Finding | Rows |
|---|---|
| F1 cross-database routing (confirmed regression) | MCP-04, MCP-05 (both already downgraded to PARTIAL), MCP-14 |
| F2 remote rescan/reset and Dropbox (confirmed regression) | R-6.4 (already PARTIAL), and newly Req-66/73 and UKC-11 (lifecycle and reconstruction) |
| F3 reference-mode duplication | SCAN-OR, R-1.15, and newly SDF-ARCH-01 |
| F4 non-ranked continuation | MCP-13, and newly R-6.4 (exact pagination) |
| F5 shutdown and the touch-1 worker (a concern, not a defect) | SDF-INSTALL-01 |

- No other MET row is contradicted, so there are no new downgrades and the totals are unchanged
  (MET 20, PARTIAL 46, NOT MET 1, BLOCKED 1, N/A 1).
- Per the reviewer, detached graph algorithms are allowed, so that clause is removed from the
  SDF-NATIVE-01 gap.
- Also per the reviewer: a component is not Phase 1 until all its applicable rows are MET.

## Update 2026-12-10: wire fixtures for the cargo-only and retrieval rows, and review fixes F1-F5

Proposed status (the coordinator re-scores). Evidence = the files under `tests/evidence/` from the stamp
of this branch's final commit (`<file>#N` = call N). A row stays PARTIAL wherever closing it needs
product code that was not in scope; that is named in the gap column.

| Row | Proposed | Evidence | Remaining gap |
|---|---|---|---|
| UKC-01 | PARTIAL | ukc01-wire: location, source and kind asserted on the literal, structural, ranked and graph paths as well as get, resolve and answer (38 asserts) | search rows and neighbor edges carry no values, and edges carry no location or kind (needs product code) |
| UKC-04 | PARTIAL | honest-wire: office record location unknown, span null, `proximity {status: unknown}`, name null; link to an absent file records no relation, while a link to an admitted file does | no explicit "unknown relation" marker (needs product code) |
| UKC-08 | MET | encoder-wire: identical text in two sources gives identical semantic and n-gram vectors; reset, then enrich again, reproduces every vector exactly | the lexical `vector` profile's input includes the source path by design, so it is compared by re-encoding only |
| SDF-ID-01 | MET | sdf-id-check.json: served spec_revision, sdf_version and implementation_version equal git, SDF README and Cargo.toml at the stamped commit; serverInfo agrees | none |
| R-1.14 | MET | retrieval-wire run with PATH=/nonexistent (every call completes; observation from the linked extractor crate); linked-libraries.json: no Python library linked | none |
| R-3.1 | MET | reference-wire#4: a reference-mode heading keeps name and lexical; f3-legacy-layout.json | none |
| R-3.3 | MET | retrieval-wire#10-16: originals changed on disk; lexical, structural, get and count answer from recorded values; only resolve reports source_changed | none |
| R-3.5 | MET | retrieval-wire#15: count unchanged, no mention of the changed or the unrelated source | none |
| R-4.1 | MET | retrieval-wire#21-29: moved passage, stale ID refused, candidate found by recorded text at the new location and verified byte-equal | none |
| R-4.2 | MET | retrieval-wire#30-35: deleted source, facts kept, resolve source_inaccessible, alternative found and verified | none |
| SDF-1.3 | MET | lifecycle step sdf13_answer_during_background_enrichment (answer while touch 1 runs equals the answer after); retrieval-wire#36-41 (answer after a version change equals the listed population; repeat identical) | none |
| MCP-08 | MET | retrieval-wire#17-20: hybrid without lexical adds no lexical match; no-match ranked returns nothing; ranked discloses matched terms and a verified excerpt | none |
| MCP-13 | PARTIAL | walk-wire: 276 positions walked as 200 + 76, disjoint, matching 276 on the last page; bounds 0/201 refused; stale and foreign cursors refused; ms and wire bytes per call | the installed client is not exercised (needs an install) |

Review of PR #22 (1d1cc4e):

| Item | Fix | Evidence |
|---|---|---|
| F1 cross-database routing | A running owner announces its port in `<db>.mcp-endpoint` (owner-only, removed on exit); a call for a database held by another owner is forwarded with that database's token and binding, and the answer is used only if its binding matches | cross-owner-routing.json: reads and a mutation each way, 16 concurrent reciprocal calls, no token in any answer |
| F2 remote maintenance | rescan, reset_all and reset_knowledge cover remote sources (registered locator and mode); every original is read before the reset transaction. A locator needing a login (any scheme other than https, or HTTPS 401/403) gets a generic `login_required` hand-off; other sources continue. No provider adapter | remote-maint-wire |
| F3 reference duplication | reference mode stores the text once and positions reference spans | f3-reference-storage.json (text bytes 92,313 to 16,190; .lbdb 3,055,616 to 2,990,080); f3-legacy-layout.json (an old-layout database reads exactly like the new one) |
| F4 continuation | cursor for exact, structural and lexical, bound to the request and the database state | walk-wire; retrieval-wire (three pages equal the single call; cursor refused after a rescan) |
| F5 shutdown during touch 1 | stop at a batch boundary within the drain; resume at owner start | shutdown-touch1.json |

Note (watchdog #37): sdf-id-check.json, linked-libraries.json and f3-reference-storage.json now carry
the stamp's provenance (commit and binary); f3-reference-storage.json is re-measured at every stamp
from the legacy commit's binary and the stamped binary (tests/f3_storage.py). shutdown-touch1.json
also asserts whole batches only (completed positions a multiple of the batch size, no derived edge
on a pending position) and resumption to completion.

## Update 2026-12-10: merge of feat/ladybug-rust-parsers and strict re-score at bb12792 (stamp 240e4f7)

- **Merge.** In the conflict, both appended sections were kept: the review placements and the
  worker's proposed moves above.
- **Evidence.** Each non-MET row was re-read against the stamped calls and asserts at bb12792
  (44 files, 0 failed).
- **Review findings.** F1-F5 now have stamped evidence; their open items on the rows are marked
  resolved, and the old text is kept.
- **The two ignored cargo tests** are `admit::tests::storage_measure` and
  `admit::tests::touch1_consistency`.
  - Both are measurement helpers that need `JITK_MEASURE_DB`.
  - `tests/f3_storage.py` and `tests/shutdown_touch1.py` run them explicitly with `--ignored`, and
    their outputs are in f3-reference-storage.json and shutdown-touch1.json.
  - **No MET row rests on them.** The F3 rows stay PARTIAL on other gaps, and the F5 row is
    BLOCKED.
- **Refused move:** SDF-ID-01 stays PARTIAL. The installed-implementation comparison needs an
  install.
- **Kept PARTIAL, as the worker proposed:** UKC-01, UKC-04, MCP-13.
- **My own additional moves:** UKC-11, MCP-04, MCP-05 and R-6.4, on resolved findings and the
  vector reconstruction.

| Row | Was | Now | Evidence |
|---|---|---|---|
| UKC-08 | PARTIAL | MET | encoder-wire#7-12 |
| R-1.14 | PARTIAL | MET | retrieval-wire#4,#42-43; linked-libraries.json |
| R-3.1 | PARTIAL | MET | reference-wire#3-4 |
| R-3.3 | PARTIAL | MET | retrieval-wire#12-16 |
| R-3.5 | PARTIAL | MET | retrieval-wire#15 |
| R-4.1 | PARTIAL | MET | retrieval-wire#26-29 |
| R-4.2 | PARTIAL | MET | retrieval-wire#31-34 |
| SDF-1.3 | PARTIAL | MET | lifecycle sdf13 step; retrieval-wire#36-41 |
| MCP-08 | PARTIAL | MET | retrieval-wire#17-20 |
| UKC-11 | PARTIAL | MET | encoder-wire#9-12; remote-maint-wire#6-8 |
| MCP-04 | PARTIAL | MET | cross-owner-routing.json |
| MCP-05 | PARTIAL | MET | cross-owner-routing.json |
| R-6.4 | PARTIAL | MET | remote-maint-wire#4-12; walk-wire#1-12; retrieval-wire#44-56 |
| SDF-ID-01 | PARTIAL | PARTIAL | sdf-id-check.json |
| UKC-01 | PARTIAL | PARTIAL | ukc01-wire#6-13 |
| UKC-04 | PARTIAL | PARTIAL | honest-wire#3-9 |
| MCP-13 | PARTIAL | PARTIAL | walk-wire#1-12 |

### Totals (recounted from the matrix rows above the first Totals heading)

| Status | Rows |
|---|---|
| MET | 33 |
| PARTIAL | 33 |
| NOT MET | 1 |
| BLOCKED | 1 |
| N/A | 1 |
| **Total** | **69** |
