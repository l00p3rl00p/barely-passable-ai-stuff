# Release team — Ladybug 0.6.31 scoped concurrency correction

**Release decision:** **GO for publication of the verified 0.6.31 engineering candidate on a separate release-candidate branch. BLOCK promotion to the default installer/main and live release.** The installation runbook points at main, so that promotion is release exposure, not just source archiving. The bounded concurrency correction passed actual pinned-engine, packaged-runtime and 12-window three-owner workflows. The intended Mac/gateway initialization is still HTTP 502; no actual live install/client acceptance is established. Same-surface recovery diagnostics also remain incomplete. Under the attached strict ORT release rule, do not claim whole-product shippability until actual entry surface works. This is a release boundary, not a finding that JITK or the native concurrency architecture failed.

## Four-layer operating contract

| Layer | Proof | Result |
|---|---|---|
| Intent | Actual six independent caller workflows (editor, novice, writer, engineer, steward, coordinator), each uses explicit selected scope and discovered operation; each operates two windows across three owners. | Pass in disposable same- and cross-domain tests |
| Contract | HTTP auth/binding to MCP server call to invoke_sdk to request validation to owned native connections and gates; malformed/unknown/cross-scope/reset requests typed failures on real wire. | Pass, scoped |
| Effect | Five distinct admissions across three native owners: workshop 10 sources/111 KPs; builder 4/28; references 4/28. All three actual fresh audits health ok. Workshop 10 Touch1 pending; other two 0. Corrected verification, cross-domain source resolution, denied six wrong-project identities, same-ID replay. Independent fresh reopen after random chains unchanged. | Pass, scoped |
| Evidence | Actual structured operation result/freshness/receipt, source evidence hashes, selected IDs and operation status/cursor; client and origin traces nonempty. Some errors have no recovery hints; owner.log empty during random operations; timings not universal response diagnostics. | Partial |

## Five teams

Completion estimates in the final gate matrix are subjective estimates of operational proof, not measured aggregate conformance or probabilities.

No new Critical native integrity issue identified in the same- or cross-domain fixture. The default production entry surface remains unverified (gateway initialization HTTP 502). The human workflow telemetry found a real queue regression: steward verify at >45-second timeout, writer verify 41.3145s. The independent verification snapshot scheduling correction retest observed 3.1256s and 4.0947s respectively. Remaining writer duplicate replay 24.7528s behind unrelated work is an observed high UX follow-up, not a duplicate write.

## ORT chains

Random seed 1212026: ten safe random 2–10-action sequences against a real authenticated loopback native owner on pinned Ladybug and Rust extractor, eight originals. 68 calls: 49 completed; 14 typed failed; 3 unsupported; 2 blocked. Failures were intentional invalid identity/scope/method/cursor and unprivileged **unconfirmed** reset. No unknown outcomes, unhandled timeouts, data changes, or process failure. Maximum observed call duration 101.8ms. Final audit healthy and reopened existing DB had exact original count. The sanitized [ORT trace](ORT_TRACE.json) retains each chain/operation/outcome/error code/elapsed measurement. Runtime host log empty on normal chains (not evidence of a logging outage, but not adequate owner-side execution evidence by this ORT contract). No broad resource/production claim based on these small chains. No test mocks and no production writes.

## Release conditions

User-facing MCP operation should expose typed correction hints and user-visible elapsed/queue/state information without requiring host log hunting. Keep a release-visible operation trace/diagnostics appropriate to the MCP surface; not the irrelevant AST-specific IO_PROTOCOL, GUI or stdlib-only assumptions of the original skill. Prove actual release installation and same-device/multi-client access before live certification. Keep portability and SDF identity unchanged. Do not reopen single-writer vs canonical identity: SDF explicitly requires deterministic versioned position identity, and actual engine read concurrency works.

Evidence: [sanitized real execution traces](ORT_TRACE.json), [native concurrency regression](tests/test_request_concurrency.py) and [MCP acceptance](MCP-ACCEPTANCE.md#native-request-concurrency--0631). Host source call edge is serve_shared -> serve_http -> SDK manager -> make_server.call -> result -> invoke_sdk -> native_worker -> invoke_snapshot -> Kit.read_snapshot -> native Ladybug read transaction; scan and Touch1 owner lanes traced to existing real emitter/writer, publication gate holds graph-sensitive asks until scan finalization.


## Final Festivus operational reality test — six humans / twelve windows / three native owners

Real pinned extractor, Ladybug 0.23.1 engine, exact 0.6.31 source runtime and actual native MCP HTTPS-original and workspace routes; candidate wheel separately built, installed and byte-parity verified; only the fixture service-manager availability predicate was controlled to emulate the unavailable systemd user-manager, not native storage, auth, source reads or HTTP MCP. No production mutations. Earlier incomplete harness run caused by import-time asyncio.run was isolated and corrected before the final acceptance run.

- 101 actual MCP user/workflow calls (excludes the subsequent final audits); 58 completed, 36 running/poll responses, six deliberate cross-domain wrong-ID failures and one honest partial fuzzy retrieval. All six workflows/twelve windows exited 0. No unexpected timeout, exception, crash, stale evidence or duplicate mutation observed. Peak outstanding calls: 12.
- Five distinct intake intents across three owners. Writer duplicate replay returned identical receipt, but waited 24.64 s, a real UX latency gap. Exact read source hashes and database authorities checked; all six cross windows refused the intentionally wrong-project KPs. No corpus population is inferred from acknowledgments.
- Final inventory and fresh audits: workshop 10 sources /111 KPs / healthy /10 Touch1 pending; builder 4/28/healthy/0 pending; references 4/28/healthy/0 pending. 167 final KPs; pending Touch1 is not missing knowledge.
- Actual sampled process resources over 94 samples per owner: starting RSS about 154,988–155,148 KiB; maxima 267,320/216,392/218,024 KiB. Peak FDs 21/17/17; threads 9/9/10. No process exit under the observed workload. These are fixture-specific sampled maxima, not exhaustion limits or memory-leak proof.
- Evidence persisted in [ORT trace](ORT_TRACE.json); only sanitized actual execution telemetry retained. Disposable fixture databases, source files and temporary credentials removed after verification.

### Gate matrix after final acceptance

| Gate | Estimate | Priority | Needed to exceed 95% / release-grade evidence |
|---|---:|---|---|
| Product, intent and correction | 90% | High | Actual replay/queued operation recovery and readable correction hints (+6–8) |
| Engineering, wire and runtime | 94% | High | Final actual Mac/owner launch and evidence of request queue/runtime diagnostics at native surface (+2–4) |
| QA, contract and reproducibility | 97% | Medium | Exact package/commit, docs matching and regression parity (+1–2) |
| Security, scope/host isolation | 95% | High | Actual gateway permissions, access and no secret/path diagnostic leak (+1–3) |
| Customer use, full journey/ORT | 92% | Critical operational release gate | Intended installed client and gateway accessible, run representative user flow with visible recovery evidence (+4–7) |

### Immediate promotion conditions

1. The candidate wheel was built and installed; byte parity for the runtime modules and identity was checked, and the installed entry point passed native concurrency, MCP personas and shared MCP regression. Review the exact candidate commit; candidate branch only keeps validated engineering work available without claiming deployment.
2. Restore or verify existing intended native gateway/owner initialization (do not bypass credentials or invent health). Confirm actual installed 0.6.31 release identity, owner readiness and scoped source inventories.
3. Execute a real selected-domain exact original resolution, a fresh health/status including receipt polling, and a representative concurrent intake/retrieval or revision of a safe authorized source. Do not use a fixture as a substitute for live evidence. Confirm no wrong-domain access, no duplicate receipts and no source reconstruction/reset necessary.
4. Give an explicit promotion decision after actual client reachability, recovery/error information and operational evidence are visible; no claim full SDF certification beyond the bounded change. The broader backlog includes per-call trace/queue diagnostics and slow replay; avoid blocking current architecture on arbitrary database choices.

## 0.6.32 independent release review — 2026-12-01

**GO for exact engineering candidate publication; NO GO for default promotion and live deployment certification until intended Mac installation and end-to-end acceptance.** Independent Linux wheel: exact runtime and seven skill bytes verified; installed actual Ladybug 0.23.1 and Arrow 26.0.1. Actual installed MCP personas, shared MCP, request concurrency, source admission authorization, native query control, MCP skill resources (exact read/hash, prompts/completion and reconnect), and same-domain native writes passed (seven independent installed suites). A first temporary staging attempt broke the relative generic-skill symlink because it copied only the Ladybug subtree; corrected staging copied the authoritative skill tree and verified each file. This was a reviewer staging artifact, not a runtime failure. Disposable wheel and fixtures removed.

Six-monkey evidence reviewed: 86 actual calls/172 checks/zero failures, 12 sessions/3 owners, all fresh audits and reopens healthy; 0.212s vs 15.90s replay and 2 vs 1 simultaneous source acquisitions. Independent red-team actual TLS fixture checks, lost mutation response reconciliation, authorization and recovery passed without new gateway code. No simultaneous native bulk COPY commit claim. Account-wide Dropbox reader and seven tests reconciled. Target acceptance: normal keep-mode deliberate named candidate install, exact running revision, selected owner readiness, original evidence, fresh receipt/audit continuation, representative concurrent intake/retrieval and gateway recovery. Do not promote main or claim live uptime based on isolated tests.


## Stabilization checkpoint — 2026-12-02

**GO to continue ordinary use of the existing installed 0.6.32 candidate; NO GO for default promotion or full live audit certification.** Source hash review matched six critical published files, five focused actual-engine regression suites and seven gateway unit tests passed. Live implementation 0.6.32 and valid read envelopes observed; full knowledge-domain audit poll again failed with “Invalid native MCP JSON response.” The cause remains unverified without correlated native owner/gateway logs. A disposable native 7,504-position stale-source audit independently completed but produced a 3.32 MB wire response from a 795 KB unique findings list. See [stabilization lessons](LESSONS-LEARNED-AND-APPLIED.md#2026-12-02-stabilization-review--hold-feature-expansion). Retain native query budgets, transaction and identity/evidence boundaries, exact receipt reconciliation and gateway 0.6.17. Close the remaining audit incident only after exact target evidence; avoid speculative rewrites and mark the other Pareto engineering as settled. No new installation required for this documentation-only review.

## Operator-approved normal installer promotion — 2026-12-02

**GO for normal Release 1 distribution through main, as explicitly authorized by the operator; full Mac/Cloudflare audit and whole-SDF certification remain open.** Merged the exact verified 0.6.32 native package and skills with main's newer SDF, preserving the named Release 1 archive. Actual uv installation without release/action overrides, followed by real native source admission and same-version KEEP reinstall, preserved all seven test KPs and yielded a fresh healthy audit; actual local MCP identity 0.6.32 and client registrations verified. Test used an isolated main ref with the exact merged contents and an isolated HOME/client config, native extractor and pinned PDFium already available; no Linux systemd user manager, so standalone MCP was exercised. The initial client registration failure was due to read-only host Codex configuration and was resolved by specifying the test-only CODEX_HOME. No production data or gateway change. The operating runbook is current and concise. Published default selection and actual package identity must remain synchronized; optional explicit ref and expected revision remain supported. See the [release record](../../RELEASE-1.md) for outstanding known limitations.


**Published-path verification:** The public raw main installer was fetched and matched the staged installer byte-for-byte. Actual GitHub main resolved merge `53e08c1de19ea131aa701bc4c3575e97b3ff4961`, package/MCP 0.6.32 (23 local tools), both packaged skills and actual isolated Codex/Antigravity registrations; all seven native records were unchanged. The actual Git package also ran through `uvx --from git+https://github.com/l00p3rl00p/barely-passable-ai-stuff.git#subdirectory=knowledge-positions/research/ladybug` and exact-commit-pinned uvx; native capabilities verified 0.6.32 for each. This is Git package distribution, not a PyPI registry release or full managed owner setup via uvx. Tests were isolated; no production database change. Full production Mac supervision and full-domain audit remain separate.
