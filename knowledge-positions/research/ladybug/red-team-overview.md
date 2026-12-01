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
