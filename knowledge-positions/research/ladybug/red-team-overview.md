# Independent red-team overview

## 2026-12-01 — 0.6.20 lifecycle and MCP users

The senior Doctor challenged the three persona agents and the red-team-mini auditor. See [executed evidence and limitations](MCP-ACCEPTANCE.md#0620-independent-persona-and-adversarial-review-2026-12-01) and the reusable [persona definitions](../../conformance/mcp-test-personas.md).

| Item | Senior initial confidence (estimate) | State after builder correction / required evidence |
|---|---:|---|
| Authentication and database binding | 93% | Actual packaged MCP and raw HTTP token removal/replacement passed; hosted connection unverified |
| First install through first source retrieval | 55% | NO-GO: software-only installation reports truthfully; extractor-backed actual source admission, resolve and restart missing |
| Native ownership and installation concurrency | 88% | Real sidecar rename at publication and installer lock rename regression passed; physical macOS lifecycle missing |
| Interrupted overwrite/refresh | 88% | Actual disposable native tests passed; populated MCP reconstruction failure after preflight remains unverified |
| Multiple database service upgrades | 60% | Other live owner discovery and coordinated stop/start wired; real multi-owner upgrade not executed |
| Complete Clean Build | 85% | Supervisor fixture and concrete filesystem tests, not real Mac installation |
| Registration/source protection | 80% | Native validation and actual registration collision test passed; cross-client live registration regression incomplete |
| Reusable MCP users | 94% | Definitions indexed; actual packaged MCP persona harness passed; no populated corpus |
| Distinct new database scopes | 95% | Independent real CLI retest passed; existing native scopes deliberately unchanged |

Senior initial task fidelity 92%, review fidelity 90%, double-check fidelity 91%. These are qualitative initial estimates, not test coverage or a completion declaration. Do not inflate them on code inspection. Final operational acceptance requires an actual Mac journey, intended extractor and first real source, search/resolve exact source evidence, restart and repeat, and multiple managed owner upgrade.


## 2026-12-01 — 0.6.22 remote admission, private source and fidelity

A separate mission watchdog and independent authorization, provider, extractor/SDK and gateway reviewers checked the actual implementation and executed evidence. This is a scoped review, not reassessment of the entire earlier lifecycle checklist.

| Gate | Independent disposition |
|---|---|
| Existing connection, exact native database and least privilege | PASS in real native HTTP/SDK tests, including concurrent consumer/admission requests and denied wrong binding, wrong project, local selectors and unrelated administrative operations. Live deployed gateway retains healthy 0.6.21 connectivity after its own upgrade. |
| Explicit remote source admission | PASS for actual HTTPS reference admission through the established extractor; ranked UTF-8 source retrieval, resolution, no-op rescan and changed-content refusal. |
| Lossless universal extractor delivery | PASS: original serializer failure reproduced, corrected output byte-equivalent to the original serializer on complete DOCX and rich XML controls; actual original private DOCX fully extracted. |
| Native private-document component path | PASS: actual original connector-acquired bytes, native emitter/KP writer, reference metadata, exact source reconstruction and bounded Office node access after reopening. No persistent original text/chunks. Temporary original bytes and isolated database deleted. |
| Provider credentials and live private Dropbox-to-MCP path | BLOCKED: native Mac provider credentials cannot be exported from the connected Dropbox session, and the Mac owner remains on 0.6.21. The opt-in real-provider test is ready; no mock or connector byte delivery is accepted as proof of this gate. |
| Full SDF, Office body-text ranked retrieval and production Mac installer | UNVERIFIED; no full conformance claim. |

Published native revision: [0.6.22](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/ec798621c2503f8fd1d16eaa526fedc584b40bbc). Shared serializer revision: [6d175a6](https://github.com/l00p3rl00p/quatrus-scratchpad/commit/6d175a657f35d73a8fce7652f5f8de8407fa93f2). The independent gate is distinct from the user-facing production acceptance; consult [actual runtime evidence](MCP-ACCEPTANCE.md#scoped-remote-source-admission--repair-investigation-2026-12-01) and [applied lessons](LESSONS-LEARNED-AND-APPLIED.md#remote-source-admission-and-private-reference-fidelity-0621--0622-2026-12-01).

## 2026-12-01 — 0.6.24 installed-owner follow-up

The prior 0.6.22 deployment limitation is superseded for native connectivity: the operator's real Mac upgrade built the pinned adapter and installed the six skills; live MCP discovery confirmed the new source-access and status audit capabilities. The existing 19-source domain returned 15 searched originals and six exact excerpts. The final installer exception came from its completed-only ranked verdict; four changed sources remained excluded. The corrected verifier and focused regression assertions passed, including the actual live partial response. See [installed-owner evidence](MCP-ACCEPTANCE.md#installed-owner-verification-and-source-freshness-2026-12-01).

Native pre-parser access, exact source identity, status polling and rename boundaries retain their existing development evidence in [MCP acceptance](MCP-ACCEPTANCE.md). Private-provider read authorization remains a separate gate: the two real Dropbox references were denied before parsing in the native owner. No new independent red-team review or full SDF certification is claimed for this follow-up. No provider credential, live source mutation, gateway replacement or database reset occurred.

Full populated status acceptance remains open: valid running receipts were followed by two invalid native JSON response errors during polling. An unconfirmed audit is not a health result. No gateway change was justified or made on this evidence alone.

## 2026-12-01 — native private Dropbox production gate closed

The earlier blocked private-provider gate is superseded by the actual Mac test: two private DOCX originals admitted in reference mode, original request completed after a 120-second connector timeout, 422,186 positions total, and independent exact structural retrieval for both. No alternative provider, credential forwarding or new gateway was used. Full audit and body-text ranked retrieval are not certified. See [live private Dropbox acceptance](MCP-ACCEPTANCE.md#live-private-dropbox-acceptance--2026-12-01).

Native retrieval regression: a successful private-reference admission and exact source root do not establish body-text search. Search compressed Office, PDF and transcoded text through actual pinned native observations, test both modes and native span integrity, reject changed originals, and check no new persistent content or touches. Report metadata-only images and incomplete column coverage. Count actual returned extent, evidence bytes and verified results; reject fabricated/conflicting usage receipts. Distinguish an automatic concise skill recommendation from an actual on-demand skill fetch and from use of that skill. Never auto-load full skills with every operation.

### Background Touch 1 guardrails (0.6.25)

Accept Touch 0 before enrichment. Test backlog startup and intake, bounded continuation, prior touch/no-op skip, reference/ingest parity, explicit reset deferral, fail-closed changed/inaccessible original, and exact domain ownership. Verify no new KPs or LLM calls and independent repair of recorded Office groups. Do not treat no-op as a missing vector or source failure as no-op. Preserve Refresh and provenance tests. See `tests/test_touch1_worker.py` and `tests/test_native_retrieval_formats.py --touch1`.

## Independent red team: PR 18, head 098e925 (started 2026-12-08, in progress)

Review only. No code, database, service or install changes. Database names are not used here: "anchor DB" and "second DB" are the two large live databases. Findings are added below as they are confirmed.

Stopped before it reported. No findings were recorded here, and the server hang it was then asked to fix has no fix in rc5.
