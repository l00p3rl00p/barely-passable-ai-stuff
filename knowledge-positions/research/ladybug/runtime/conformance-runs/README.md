# Conformance runs at f694b47 (2026-12-09)

Recorded runs and audits for the Phase 1 rows that `tests/evidence.sh` does not stamp. Nothing here
changes `src/`, the fixtures, `evidence.sh` or `conformance/`.

- **Binary:** `jitk-ladybug` built `--release --offline` from a detached worktree of **f694b47**,
  sha256 `87135cc8185f8ccfb66e4442b240f70ce4d9b3d4bf25b1fa970c2867b346bf8d`.
- **Entry point:** the real stdio owner, `jitk-ladybug mcp`. `drive.py` uses the official Python MCP
  client (mcp 2.3.0, negotiates 2025-11-25); `probe.py` speaks raw newline JSON-RPC. Each batch
  starts a fresh owner process (a cold client).
- **Data:** a disposable `JITK_HOME` in the session scratchpad (`<CR>` in the receipts). The anchor
  database is a copy of a disposable copy. `~/jitk` was never opened. Workspace tools were on
  (`JITK_MCP_WORKSPACE=1`); buffer pool 2048 MB unless the call says otherwise.
- **Receipts:** each JSON file has `provenance`, then `calls[]` with `tool`, `args`, `why`, `ms`,
  `reply_bytes`, the negotiated `protocol` and the full `result`. `F#N` below means call N of file
  F. Redacted: `database_binding`, signed `retrieval_id`s, scratch paths, and the exported OKF
  asset bodies (replaced by count and sha256). `edge_key` content hashes are shortened to 12 hex
  so the secret scanner does not flag them.
- These are **recorded** runs, not `evidence.sh` stamps; they have no asserts. Read each result
  in the receipt.

## (a) UKC-09 / MCP-10 / MCP-14: imperfect-lead investigation (`ukc09-mcp10-mcp14-investigation.json`)

Corpus: 149 Markdown files of `knowledge-positions` (the `research/` exclude did not apply, so
research docs are in it). Hypothesis at the start: the docs say an admitted record stays usable when
its original is gone, and say how to rebuild. Question, deliberately misspelt:
`how does knowlege get rebuit when the orignal sorce file is gone`.

| # | Method choice | Result | What it changed |
|---|---|---|---|
| 1 | scan at 256 MB buffer | **failed native_failure** after 24 s, yet #2 shows 58,384 records, 58,235 relations, 149 sources; #4 rescan at 2048 MB is no_op | Finding: the whole-corpus scan reports failure with no receipt although every source was committed |
| 6 | lexical (fallback) | 0 results | misspelling defeats literal match, as expected |
| 7 | ngram_vector | partial: 58,384 positions pending touch-1 vectors | unusable until vectors exist |
| 8 | fuzzy | partial, budget reached; weak source-level leads | no usable evidence |
| 9 | semantic_vector | partial: model unavailable | not available here |
| 10 | token_overlap | partial; leads without text | not usable alone |
| 11 | ranked (misspelt) | completed; 85 of 149 sources match, diffuse | no direct answer: the imperfect lead |
| 12 | ranked, refined wording | `core/lifecycle.md` source, byte span [29085,30485], plus the Review section 4 | the lead |
| 13 | structural "lifecycle" | 0 | wrong method for a phrase; dropped |
| 14 | **resolve** the lifecycle position | verified exact text, span [29085,30047] | precise evidence: rebuild from originals and retained discoveries; never infer a missing finding |
| 15-16 | neighbors in / out | 1 `contains` edge from its source; nothing outgoing | bounded traversal: placed in its section |
| 17 | ranked, scoped by `source_prefix` to the Review | "Missing source does not mean missing knowledge" | second, independent source agrees |
| 18 | get (recorded record) | same values without reading the original | |
| 19 | **hybrid** (ranked+fuzzy+token_overlap), original misspelt question | partial (budget); 6 diffuse sources; did not surface lifecycle.md | the compound call does not replace the refinement |
| 20 | capabilities | `rebuild` **unsupported** (privileged, not exposed); `reset_knowledge` supported | **contradiction**: runbooks name a rebuild command this runtime does not offer to consumers |
| 21 | ranked "zebra payroll blockchain quasar" | 0 results, 0 matching sources | no-result case |
| 22 | working_set over 4 accumulated IDs | deterministic grouping, all `membership: left` | caller-side composition, no model |
| 23 | status | 58,384 records (all touch 0), 58,235 relations, same as #5 | read-only: no touch, no write |

**Stop decision:** stopped after #17 and #21. Two separate sources say the same thing, and #20
shows where the docs and the runtime disagree. More methods only gave diffuse or partial leads.
Nothing was enriched: the agreement is a convergence of two docs, not a qualified finding.

**Cost of the investigation (#6-#23):** 18 calls, 116,655 reply bytes, 4.37 s of tool time.

**Not done:** a baseline comparison (MCP-10). The same-ID/different-span and distinct-ID/overlapping-span
cases (MCP-14 1.6.1). Resonance. An HTTP cold client.

## (b) UKC-15 / UKC-16: original proofs and the Woburn fixture

Search result: the inputs exist, so the proofs were run, not marked blocked.
- Woburn: the text is inline at `docs/authority-and-evidence.md:111-114`. `conformance/fixtures/woburn-gps.md`
  is not present (:108).
- GPS: `examples/gps/source.txt`.
- OpenKC: five sources in `quatrus-scratchpad/experiments/openkc-ast-okf-yanp/sources`. The original
  probes (`conformance/probes/original_openkc_gps_probe.py`) are not present
  (`conformance/characterization.md:27`).

So the runs are **Rust-MCP equivalents on the same inputs**, not a re-execution of the original
Python probes.

- **Woburn (`ukc16-woburn.json`).**
  - #1: admitted by the generic Markdown parser.
  - #4: the full text survives on the source record.
  - #5: "Postal code: 01801" is only a list-item text. Nothing labels it as a postal code or
    coordinate.
  - #6: one caller-declared, evidence-grounded enrichment on the **same source ID**. It quotes three
    positions and is accepted at touch 2.
  - #8: the original lexical text is unchanged and the finding is appended.
  - #9: resolve shows the source and span sha256 still match.
  - #7: repeat with the same request_id is a no_op.
  - #10: repeat under a **new** request_id is also no_op, so the idempotence is content-level, not a
    registry replay.
  - Gap: the facts are an explanation text, not typed location fields, and no relationship was
    added.
- **GPS (`ukc15-gps-replay.json`).**
  - #3: the trial question returns the passage on "two connected knowledge graphs" at bytes
    [1951,2270].
  - #4-#6: a `.txt` source is one text unit with an unknown span, so there is no passage-level
    upstream/downstream to walk. The original trial's 4-passage navigation cannot be replayed.
  - #7: resolve verifies the bytes.
- **OpenKC (`ukc15-openkc-roundtrip.json`).**
  - #1-#2: 5 sources give 709 records and 704 relations.
  - #4: 87 IDs in one export are refused ("at most 50 ids per export"). Batched in #5-#6.
  - #11: reset_all clears the projections.
  - #12: import admits 87 records, 86 edges and 1 native observation.
  - #7-#10 vs #13-#16: the four sampled records are **identical** before and after.
  - #17: resolve matches the file's sha256.
  - #18: repeat import is a no_op (everything preserved).
  - Not tested: the original lossless AST translation claim.

## (c) SDF-ARCH-01 and OR-01..08 (`sdf-arch-01-fox.json`, `or07-scale.json`, plus the runs above)

| Item | Status | Pointer |
|---|---|---|
| ARCH-1 run extractor, emitter, writer, deterministic and accepted enrichment on the fox sentence | done | fox#1, #4, #11 |
| ARCH-2 record hashes, identities, allocation, timing, transactions, LLM calls per boundary | partial | observation sha256 recorded and matches (fox#10); identities (fox#3); ms per call. Not recorded: allocation per boundary, transaction counts. No LLM in any call |
| ARCH-3 same identity through writer and enrichment; no duplicates; parser info recoverable | partial | same ID and same hashes across fox#13, #16, #19; native payload recoverable (fox#10). A storage-level duplicate audit was not run |
| ARCH-4 repeat; modify and rescan; resets; rebound intelligence; stale rejection | done | repeats no_op (fox#5-6, #12); enrichment-only, scan-only and full reset each rebind the discovery with identical hashes (fox#14-19); modified original refused as `source_changed` (fox#20); rescan reports the discovery as unresolved instead of revalidating it (fox#21-22) |
| ARCH-5 allocation vs logical duplication at 1, 10, 100, corpus | partial | 1/10/100 sources give 2/20/200 records, 1/10/100 relations; files 696,320 / 1,363,968 / 5,312,512 bytes; repeat scans no_op (or07). Allocation was not separated from payload. The 149-file corpus scan failed at 256 MB (investigation#1) |
| ARCH-6 identify the violating component | n/a here | no violation was observed in these runs |
| ARCH-7 independent execution, actual outputs | done for these runs | the receipts in this directory |
| OR-01 emitter | partial | exact native payload and hash (fox#10). No physical before/after-checkpoint count |
| OR-02 writer | partial | 1 source + 1 text unit per source (fox#2; or07 counts) referencing one observation. Physical ownership was not compared |
| OR-03 repeat | done | fox#5-6; or07#2, #6, #10; OpenKC import repeat (openkc#18) |
| OR-04 enricher | done | deterministic and accepted discovery, both repeated as no_op; same identity (fox#4-5, #11-13; woburn#6-10) |
| OR-05 retrieval | done | structural, lexical, ranked, graph, get and resolve agree on one ID (investigation#12-18; woburn#2-5) |
| OR-06 independent checker | partial | source alteration detected (fox#20-21). Altering a stored native fragment in the database was not done |
| OR-07 size and lifecycle | partial | see ARCH-5. Peak memory and reclaim were not measured |
| OR-08 code review of write calls | not done | not part of these runs |

## (d) Req-11/40: the shared runner

- `requirements.md:11` requires a published, language-neutral fixture runner.
- `:40` requires portable fixtures, expected IDs, hash input bytes, blobs, relations and reports
  under a shared `conformance/` directory, so that "a future language must run the same fixtures".
- `conformance/` holds only Markdown (README, characterization, checklists, requirements, review,
  personas). There is **no runner and no fixture** to run against: `characterization.md:27` says
  the probes are not present on main, and the Woburn fixture is missing (`authority-and-evidence.md:108`).
- **So the SDF itself blocks it.** The kit cannot be run against an SDF runner that does not exist,
  and adding one means changing `conformance/`, which this task may not do.
- The kit's own runner (`tests/wire_calls.py`, JSON fixtures) is language-neutral at the wire. It
  is runtime-local, not shared.

## (e) MCP-01: per-section protocol record at 2025-11-25 (`mcp01-protocol-probe.json`)

- **SDK:** rmcp `=3.12.1` (features `server`, `transport-io`, `transport-streamable-http-server`,
  `elicitation`).
- **Server:** just-in-time-knowledge-ladybug 0.7.0-alpha.1.

| Section | Record |
|---|---|
| Base JSON-RPC | ping returns `{}`; an unknown method gives -32601. **Malformed JSON got no reply within 5 s** (a -32700 parse error is expected); the session stayed alive (the next ping answered) |
| Version negotiation | 2025-11-25, 2025-06-18 and 2024-11-05 are echoed. 2026-07-28 and 1999-01-01 are answered with 2025-11-25 (the server's latest), as the spec allows |
| Transport | stdio tested here. Streamable HTTP is tested in the stamped `*-http` fixtures, not in this probe |
| Discovery | capabilities `{tools:{listChanged:false}}`. tools/list gives 31 tools, all with outputSchema; nextCursor null. delete is annotated `destructiveHint:true` |
| Server resources | resources/list gives -32601. **Contradiction:** the initialize instructions say "jitk://skills resources provide..." but the server declares and serves no resources |
| Server prompts | not declared; prompts/list gives -32601 (justified: not offered) |
| Utilities | completion/complete and logging/setLevel give -32601; neither is declared (consistent) |
| Cancellation | `notifications/cancelled` for an unknown id is ignored; the session continues |
| Progress | not tested |
| Pagination | single page; cursor paging was not exercised on tools/list |
| Subscriptions | n/a (no resources) |
| Errors | an unknown tool returns a tool result with `isError:true` and code `unsupported_operation` |
| Client capabilities | elicitation is used by delete and tested in the stamped delete fixtures (negotiated 2025-11-25) |
| Security/authorization | stdio has no transport auth by spec. HTTP token and binding checks are in the stamped fixtures, not re-probed here |
| Deprecations | not reviewed |

**Conflict for the user.** `mcp-operational-checklist.md` asks to pin the official stable revision,
recorded in the matrix as 2026-07-28. The SDK forbids server-to-client `elicitation/create` at
2026-07-28 or later, and delete approval depends on it. Pinning 2026-07-28 makes
`native_delete_database_ladybug` refuse (`approval_unavailable`). Today a 2026-07-28 request is
answered with 2025-11-25, so delete works. Which revision to pin is a user decision.
