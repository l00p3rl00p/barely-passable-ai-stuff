# RC2.1 — release handoff

Date: 2026-12-29. Branch: `rc2.1-tracing`. Runtime version: `0.7.0-rc.2.1`.

**Disposition: ready for owner installation and targeted acceptance; not yet tagged.** Retain RC2 unchanged. This is a distinct source-install release candidate, not a claim of complete SDF conformance or packaged binary readiness.

## Release identity

- Published RC2 baseline: `0.7.0-rc.2` at `bf55732a0763edc0204de5f34914a8c7c348e291`.
- Last live-tested RC2.1 runtime: `b2efe5bd0b0ac300ed55d96a53b3af9c4407a79d`.
- Candidate implementation: `7e6b46dbfb1182a07383bc923788200e7e8bd4c8` (31 commits ahead of RC2, zero behind; 36 changed files before this documentation-only handoff).
- [Complete source comparison](https://github.com/l00p3rl00p/barely-passable-ai-stuff/compare/0.7.0-rc.2...7e6b46dbfb1182a07383bc923788200e7e8bd4c8).
- Keep Cargo.toml as the runtime version authority; generate implementation metadata from it. Do not independently maintain a second runtime version.

## What RC2.1 delivers

- Populate the lexical field of source KPs with native parsed text before OKF wrapping.
- Preserve the native-source JSON capture experiments and the five-format Xberg selection experiment as engineering evidence; do not represent these isolated experiments as proof of a completely integrated production capture path.
- Run Combinatrix across 17 independent retrieval methods, with independent result-group pagination. Remove inherited Python evidence suppression and retrieval gates; advertise assumption-free discovery and explain when optional deduplication is useful.
- Preserve the N-gram calibration and recorded collision evidence; keep the owner decision to consume native libraries rather than build custom retrieval algorithms.
- Offer opt-in lossless evidence deduplication, default off. Keep KP identities, provenance, scores and method contributions; point repeated evidence to its retained text rather than silently discard it.
- Expose controllable diagnostic tracing; keep full payload diagnostics off at startup. Keep diagnostic logging distinct from algorithm/work-event evidence.
- Fix the six owner-approved red-team findings below. Leave deferred investigations in technical debt rather than expand the release scope.

## Observed retrieval evidence

The same unscoped-within-project question, `what is set during drag start`, was submitted using hybrid retrieval in `rc21-parser-test`, with deduplication as the only changed option. The live test predates the six final fixes.

| Metric | Original | Deduplicated |
|---|---:|---:|
| Returned KPs | 242 | 242 |
| Full text occurrences | 102 | 49 |
| Repeated-text references | 0 | 53 |
| Evidence bytes | 528,839 | 370,691 |
| MCP receipt characters | 1,064,411 | 908,819 |
| Elapsed (one run each) | 13.345 s | 16.582 s |

Evidence bytes fell 29.9%; receipt characters fell 14.62%. All 102 original text occurrences were SHA-verified against reconstructed evidence; ordered identities, scores, provenance and method contributions were retained. The single pair of timings establishes no latency improvement claim. Evidence and reproducible experiment: [rc21-response-deduplication.md](runtime/experiments/rc21-response-deduplication.md) and [experiment script](runtime/experiments/rc21-response-deduplication.py).

The result also demonstrated why narrowing a search to an assumed file can hide relevant knowledge: the answer drew on two files, not just the initially assumed one. Use already-held KPs where appropriate on subsequent exchanges; do not treat guesses as established knowledge.

## Pre-tag red team and disposition

Historical findings: [RC2.1-RED-TEAM-OVERVIEW.md](RC2.1-RED-TEAM-OVERVIEW.md), pinned audit commit `99ec302efe5197d1cf344f4fee7c244e548dfb35`. The audit reviewed all 33 changed files of its then-current candidate, referenced 41 sources (9,596 KPs in 28.725 s), and performed live read-only MCP journeys. Preserve that report as an historical HOLD, not as proof of the corrected runtime.

The following six fixes are implemented together in `7e6b46dbfb1182a07383bc923788200e7e8bd4c8`:

| Finding | Change | Acceptance evidence still required |
|---|---|---|
| Pagination cursor rejected when only deduplication was supplied | Normalize presentation options consistently; exclude cursor and dedup flag from cursor identity. | Follow a real first-page cursor with identical search parameters; receive the next disjoint page, not a scope mismatch. |
| Full-payload diagnostics enabled by default | Start diagnostic filter off; preserve explicit controls and work-event logging. | Verify startup status, then enable/read/clear/disable on an isolated fixture. |
| Inaccurate completeness/coverage | Explicitly report actual candidate/snapshot omissions and partial results; do not call normal retained pagination incomplete. | Test actual omitted matches vs normal paging. |
| Graph scope/direction not respected | Enforce root scope and endpoint filters; pass direction and scope through traversal. | Verify direction and out-of-scope root/neighbor exclusion in fixture. |
| Work-event result identities truncated at 200 | Remove arbitrary cap. | Verify complete identity evidence for a result set exceeding 200 KPs. |
| Canonical MCP search guidance overwritten | Preserve search guidance and append live methods and limits. | Verify refreshed search tool description includes the canonical anti-assumption and dedup guidance. |

Remaining findings are tracked in [TECHNICAL-DEBT.md](../../TECHNICAL-DEBT.md), TD-17–TD-25, for materiality investigation. They are not declared fixed, nor are they an instruction to redesign the system. Keep Ladybug concurrent locking and slow broad retrieval unchanged as directed. Packaging/preflight version compatibility, independent clean packaged install/rollback, and stale conformance pin remain unverified. Do not silently repin the SDF or claim full conformance.

## Install and accept

- Install the exact implementation candidate from the existing Mac checkout, using the existing installer. Preserve databases and unrelated processes. Do not reset the database to install.

```bash
git fetch origin rc2.1-tracing && JITK_INSTALL_MODE=local bash <(git show 7e6b46dbfb1182a07383bc923788200e7e8bd4c8:knowledge-positions/research/ladybug/runtime/upgrade-q-jitk-workspace.sh) "$PWD" rc2.1-tracing 7e6b46dbfb1182a07383bc923788200e7e8bd4c8
```

- Confirm successful compilation and installed native MCP capabilities reporting `0.7.0-rc.2.1`. Refresh the client catalog.
- Run the targeted regressions using the existing walk/paging call fixtures and runtime unit tests: `presentation_options_do_not_change_cursor_identity`, `omitted_snapshot_matches_are_not_complete`, and `search_tool_keeps_canonical_guidance`. Record actual results, not merely the presence of test code.
- Exercise the six acceptance cases in the table through the refreshed MCP where applicable, using disposable fixtures and avoiding production changes. Confirm diagnostic tracing is off at the end.
- Repeat the exact drag-start query with and without deduplication, if performing the release retrieval comparison. Compare ordered KP identities, provenance, full evidence or verified references, size and elapsed time. Do not preselect an answer file.
- Record elapsed time per operation; separate compilation, startup and external infrastructure from retrieval measurements. No native build or live verification of the final six fixes was performed in the editing environment because the compiler was unavailable.
- Obtain owner acceptance of the source-install candidate and recorded debt. Tag the accepted commit `0.7.0-rc.2.1` only after acceptance; preserve the existing RC2 tag. Publish as a prerelease without claiming verified binary packages. A documentation-only handoff commit may be included in the tag if verified to contain no implementation delta.

## Complete commit ledger (RC2 → RC2.1 implementation)

- [`1060b840b2a4`](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/1060b840b2a4ce0cfa7ecfc31e1d4f00fee248ab) — RC2.1: enable payload tracing — runtime/src/mcp.rs
- [`2dfee8493c32`](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/2dfee8493c3243f2929bfd4ae48af2b2d95f5ebf) — RC2.1: enable payload tracing — runtime/src/admit.rs
- [`af298a8fe659`](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/af298a8fe6592f3ea7ffca043027b87e3ef88f65) — RC2.1: enable payload tracing — RUNBOOK.md
- [`5f34827371ce`](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/5f34827371ce94ed0cee88e443ac427e04630877) — RC2.1: document MCP logging controls and focused payload tracing
- [`68ad5530a56f`](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/68ad5530a56faeaa18a410aaef130791bf4610fb) — Promote logging usage to general runtime runbook guidance
- [`ffe3b654f64a`](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/ffe3b654f64ad5548cc86db0609665b88e107895) — Add isolated three-line tracing experiment fixture
- [`1daf6ccc1ca4`](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/1daf6ccc1ca4507eb2a975bce69fc92783261dc8) — Add lossless JSON destination serialization for existing Source
- [`b19de5b2188d`](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/b19de5b2188d6ae239da197e2cc1bc374914a5ea) — Select JSON destination in universal extractor
- [`6f3910036a53`](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/6f3910036a5372e28c7da1f21f1f7bb4eceaea1e) — Run isolated JSON destination experiment and retain actual output
- [`d35b5d82fd39`](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/d35b5d82fd390724960fc04044b1b5b2b7587afd) — Use required OpenSSL 3 for raw JSON experiment CI
- [`16f91ba9243b`](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/16f91ba9243bdb1d45e163de25e1113c1001e06e) — Resolve known Xberg ZIP mismatch for JSON experiment
- [`3465d66ee271`](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/3465d66ee271ce172f9becc6b558b198c3e1b749) — Document succinct complete KP storage and diagnostic trace boundary
- [`11545780da4b`](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/11545780da4b412d4dfe31e7954857a48c30f978) — Populate source KP lexical from native parsed text before OKF wrapping
- [`2b61bae09cdd`](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/2b61bae09cdd2385b3f71ace326a7f36d403b34e) — Select Xberg knowledge before OKF and test five formats without observation payloads
- [`d56e3ed1b2bc`](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/d56e3ed1b2bcfcb11e17bd198768603bd5e579fb) — RC2.1: aggressive Combinatrix for concept blindness and exaptation; paginate algorithm groups independently
- [`9ce0d0ae2ca6`](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/9ce0d0ae2ca67096888b2289300024b06afe0176) — Make the searcher's gentle mentor note plain and human
- [`8d726bb4fc39`](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/8d726bb4fc3931e275c2f51c4d9ed81fc077c889) — Frame mentor note around missing knowledge and future usefulness
- [`12cd003edeef`](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/12cd003edeef44e103f6266eaa65168265d7d7e4) — Record native retrieval calibration and reproduced N-gram hash collision
- [`904cbfaf86ae`](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/904cbfaf86aee0cdc092a780183c50a2e0b5e741) — Preserve verified N-gram utility at deeper result ranks
- [`6ed28f7c82a6`](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/6ed28f7c82a6dd3726fe022ab5becde27a92a50b) — Record owner decision: no custom retrieval algorithms; use native libraries
- [`3f941208c83b`](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/3f941208c83b384293a9cd74d719d3bee3cbe491) — Record mandatory capture and retrieval technical debt; hard-pruning decision
- [`0205574b3a72`](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/0205574b3a7224ce92d0434dce72e69298db4a6e) — Set RC2.1 runtime version in Cargo.toml
- [`98fa7caf1124`](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/98fa7caf11244cf272a3fb02c1754828662ae5cc) — Set RC2.1 runtime version in Cargo.lock
- [`72b578ea93a5`](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/72b578ea93a544eee0c7b795abae415aaa2cb7bc) — Remove inherited 1400-byte retrieval evidence suppression
- [`ce28959ea43b`](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/ce28959ea43b1082a77f1fbd0639cb709fd25658) — Advertise assumption-free discovery and remove inherited Python retrieval gates
- [`61134c6327a9`](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/61134c6327a981e40f7bcaadcbcb0da527f0b630) — Align implementation version with RC 2.1 Cargo version
- [`4ab1a671982d`](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/4ab1a671982d2fd4f5cd4e5aadff5f40fec088d5) — Make Cargo the single Rust runtime release version authority
- [`b2efe5bd0b0a`](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/b2efe5bd0b0ac300ed55d96a53b3af9c4407a79d) — RC2.1: opt-in lossless response deduplication; preserve retrieval experiments and remove dead admission helpers
- [`8e2da741fcf3`](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/8e2da741fcf3933bdb053831d6b7cd5606fa1ff9) — Record live RC2.1 deduplication A/B verification
- [`99ec302efe51`](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/99ec302efe5197d1cf344f4fee7c244e548dfb35) — Record RC2.1 pre-tag red-team audit and live MCP failures; HOLD
- [`7e6b46dbfb11`](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/7e6b46dbfb1182a07383bc923788200e7e8bd4c8) — RC2.1: fix six red-team defects; preserve remaining material investigation debt

The handoff itself is a subsequent documentation-only commit. No further implementation changes or release tag are authorized by this document.

## Post-install acceptance — 2026-12-29 (Eastern)

Owner confirmed installation of the pinned candidate. Live native identity reports `0.7.0-rc.2.1`, Rust, Ladybug 0.24.1 and no Python runtime dependency. Capabilities still describe SDF conformance as in progress. The read-only tests below used the existing disposable `rc21-parser-test` domain and did not change its admitted knowledge. Durations are end-to-end MCP call elapsed times, not isolated engine timings.

| Acceptance check | Result | Evidence |
|---|---|---|
| Cursor identity | PASS | With deduplicate:true and otherwise default presentation, structural page 1 returned 50 (4.310 s); page 2 using its actual cursor returned 50 at offset 50 (1.946 s), zero overlapping identities, no scope mismatch. |
| Diagnostics | PASS | Startup disabled/count 0 (0.798 s); enable (0.824 s); disposable fuzzy search (1.247 s); read returned 500 buffered events (0.870 s); clear count 0 (1.012 s); disable (0.823 s); final status disabled (0.441 s). Eleven events accumulated between clear and disable. |
| Coverage | PASS — bounded similarity and ordinary pagination | Fuzzy query gridstack with threshold 0, candidate_limit:1, limit:1, candidate verification returned one hit, partial and explicit similarity-bound omission (1.324 s). Structural candidate-mode page of five, with more pages available, returned complete coverage and a cursor (0.856 s). Ranked snapshot-specific regression test not executed. |
| Graph | PASS — direction and root selection | Source root outgoing yielded 10 nodes and 9 outgoing containment edges (0.976 s); incoming yielded root only, zero edges (0.968 s). Every returned outgoing node belonged to the selected source. Selecting an unrelated source prefix for the same root returned invalid_identity (elapsed unavailable because the result-display formatter failed after storing the receipt). Cross-source edge filtering was not independently exercised on this fixture. |
| Work-event result identities | NOT VERIFIED AT RUNTIME | Both hybrid calls returned 242 KPs. Candidate source removes the 200-ID cap, but OTel emits to service stderr and no advertised MCP tool reads that stream. The retrieval receipt is not the OTel end span. Inspect the actual service end-span jitk.retrieved attribute and compare all 242 IDs before certifying this gate. |
| Search guidance | PASS | Refreshed native read_capabilities (2.066 s) shows the canonical bold anti-assumption and optional deduplication paragraphs, current methods, per-algorithm default 50/max 200 and union >200 guidance. Native MCP accepts deduplicate. |

### Final-candidate drag-start A/B

Exact prior query, hybrid, same project, deduplication the only option changed.

| Metric | Default | Deduplicate |
|---|---:|---:|
| KPs | 242 | 242 |
| Ordered IDs and non-evidence result metadata | identical | identical |
| Full text occurrences | 102 | 49 |
| References | 0 | 53 |
| Evidence bytes | 528,839 | 370,691 |
| MCP receipt characters | 1,064,465 | 908,869 |
| Elapsed | 12.089 s | 11.969 s |

Reconstructed every referenced UTF-8 byte range from its retained KP and compared with the corresponding original response: 102/102 exact. Evidence bytes reduced 29.9%, receipt characters reduced 14.62%. Both responses explicitly partial, including missing vector enrichment, unavailable/changed contextual evidence, absent eligible learned-use input and candidate bounds; no claim of exhaustive domain coverage. One paired run does not establish a speedup. No additional knowledge writes made.

**Disposition:** five targeted live checks pass to the extent exercised; the work-event end-span count remains unverified. Full fixture/compiled unit suites and ranked snapshot-specific and cross-source-edge cases were not executed because the remote MCP exposes application calls, not a build/test shell. Source inspection is not runtime evidence. Keep tag pending until owner disposition of remaining acceptance items. No new code changes.
