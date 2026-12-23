# Rust Knowledge Position Writer Reconciliation Engineering Report

## Executive outcome

The reconciliation found one material governance weakness shared by the historical Python writer and inherited by Rust: the unchanged-source fast path treated a matching receipt and active-record count as sufficient proof that the persisted Knowledge Positions were clean. The Python implementation had separate observed-edge gap/repair functions, but ordinary unchanged admission did not invoke them. Rust retained the receipt/count shortcut and did not have an equivalent replay-time relationship check. A database could therefore retain the expected count while a position hash, native binding, span, or relationship had become dirty, and the writer would return `unchanged`.

Commit `6d7576bd0d247224fc51a4f932940044ae8dc778` adds a bounded, source-scoped integrity gate before Rust returns `unchanged`. It does not rewrite dirty rows or erase enrichment. It rejects the replay as `corrupt_record`, preserving Touch-1/Touch-2 state for explicit diagnosis or maintenance. The implementation also adds real Ladybug database tests and evidence comparing parser-derived expectations with native read-back.

The current engineering outcome is **PARTIAL**, not final acceptance. The implementation and evidence are committed and pushed on `origin/codex/reconcile-rust-kp-writer`. The current exact writer acceptance test passes. A complete current-tree regression rerun, configured post-commit fault-wire run, rust-analyzer pass, and cleanup or explicit disposition of repository-wide Clippy warnings remain.

## Scope and authority

This work is limited to the KP writer and its checks and balances. It does not redesign the parser, emitter, retrieval architecture, graph schema, or Touch-1 enrichment.

Authoritative inputs, in precedence order:

1. `knowledge-positions/contracts/common-record.md` — normative UKC/1 record schema.
2. `knowledge-positions/docs/kp-writer-cookbook.md` — construction and acceptance requirements, especially boundary/read-back (`:7-15`), identity (`:17-50`), Touch-0 positions (`:52-81`), relations (`:83-101`), native fidelity (`:103-131`), lifecycle/evolution (`:193-228`), first-write read-back (`:230-260`), version governance, duplicate prevention, transaction handling, and dirty-retrieval diagnosis.
3. `knowledge-positions/contracts/native-ingestion.md` — native acknowledgement ends the emitter write; unacknowledged commit is not success.
4. `knowledge-positions/core/lifecycle.md` — Touch boundaries and retirement rules.
5. `knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md` — operational lessons about native fidelity, transactions, bounded allocation, and evidence.
6. Historical Python implementation at `origin/archive/ladybug-2026-12-16` (`d053c91` worktree used for analysis).
7. Rust implementation based on `origin/main` at `1197ffc5c736b1791b55863e20f0af5c2411dbc7`.

No operational database was opened for writing, reset, repaired, or replaced. All mutations in acceptance tests targeted fresh databases created under the operating system temporary directory.

## Method and evidence model

The Python inventory was produced with Python's real AST over the writer and relevant dependency closure. The Rust inventory was produced with `ast-grep` using its Rust Tree-sitter parser. Each inventory entry records implementation, source file, owning function, AST kind, exact line range, source excerpt, and a SHA-256 of the matched source. The Python inventory additionally names its reconciliation disposition.

| Artifact | Coverage |
|---|---:|
| `python-writer-inventory.jsonl` | 1,121 AST entries |
| `rust-writer-inventory.jsonl` | 2,530 AST entries |
| `reconciliation.jsonl` | 9 outcome/governance dispositions covering every Python entry |
| `acceptance-evidence.json` | Expected-versus-actual fresh-database evidence |

The human-readable catalog below groups individual AST calls and conditions into engineering outcomes. The JSONL files remain the exhaustive call/condition-level record; this report does not pretend that a compact table is a substitute for them.

## Historical Python writer feature inventory

| # | Historical feature or safeguard | Python evidence | Observed outcome |
|---:|---|---|---|
| 1 | Canonical UKC identity | `jitk_ladybug.py:22-24` | SHA-256 over compact `['ukc/1', authority, key, version, kind, unit]` with `ukc:v1:` prefix. |
| 2 | Source version identity | `jitk_ladybug.py:531-547` | `sha256:` of original bytes becomes the immutable source-version coordinate. |
| 3 | One source root plus parser units | `jitk_ladybug.py:518-530`; `native_observations.py:145-181` | Always creates a source KP and maps native Tree-sitter, Markdown, Office, text, and opaque outputs into writer units. |
| 4 | Native hierarchy and names | `jitk_ladybug.py:523-529` | Uses native parent and Tree-sitter `field=name`; it does not run a second heuristic parser. |
| 5 | Text/binary boundary | `jitk_ladybug.py:538-547` | Lexical values are emitted only for parser-declared text; opaque/binary bytes are not invented as text. |
| 6 | Byte and character positions | `jitk_ladybug.py:493-501`; `:661-700` | Preserves byte spans and derives character spans only when decode boundaries and lexical read-back agree. |
| 7 | Source/span evidence hashes | `jitk_ladybug.py:532-547` | Records source and applicable span SHA-256. |
| 8 | Author/machine/logical evolution hashes | `jitk_ladybug.py:489-492`; `:688-690` | Separates authoritative projection from machine findings and composes a logical hash. |
| 9 | Canonical compact record packing | `compact_record.py:50-84` | Validates exact field groups and packs/unpacks UKC logical state into native columns. |
| 10 | Typed native value crosswalk | `native_values.py:14-74` | Preorder typed rows preserve null, bool, integer, big integer, real, string, object, list, and source-span values; duplicate fields are rejected. |
| 11 | Complete native observation storage | `jitk_ladybug.py:553-590` | Stores native metadata and chunked typed payload/tree rows; validates original version before deriving stored source text. |
| 12 | Native observation read-back | `jitk_ladybug.py:591-613` | Requires complete contiguous chunks, reconstructs moved tree nodes, and verifies canonical digest. |
| 13 | Completion gate | `jitk_ladybug.py:653-658` | Incomplete universal extraction is recorded as failed and does not produce KPs. |
| 14 | Receipt/count unchanged shortcut | `jitk_ladybug.py:628-634` | Matching source version, receipt count, and active count returns `unchanged`; it does not validate each row or relation. |
| 15 | One transaction for KP publication | `jitk_ladybug.py:681-719` | Deactivation, inserts/updates, edges, reactivation, and receipt are committed together. |
| 16 | Batch-native writes | `native_bulk.py:60-70`; `jitk_ladybug.py:709-713` | Uses native bulk tables and rejects partial batch warnings. |
| 17 | Duplicate node prevention | `compact_record.py:50-72`; native primary keys | Canonical identity plus primary-key storage prevent duplicate KP nodes. |
| 18 | Interrupted skeleton recovery | `jitk_ladybug.py:705-712` | Completes rows lacking Touch state while preserving established rows. |
| 19 | Preserve enrichment on replay | `jitk_ladybug.py:682-716` | Existing identities are reactivated rather than blindly recreated, retaining later-touch state. |
| 20 | Version reconciliation | `jitk_ladybug.py:704-718` | Old source rows are deactivated, current identities activated, and receipt advances to the admitted version. |
| 21 | Observed containment relations | `jitk_ladybug.py:549-552`; `compact_record.py:94-133` | Persists parent/child, order, origin, qualification, source version, child key, and deterministic edge key. |
| 22 | Relationship-gap diagnosis | `jitk_ladybug.py:721-739` | Compares reconstructed recorded relations with active native edges. |
| 23 | Relationship repair | `jitk_ladybug.py:740-762` | Repairs only current version-bound known observed edges, checkpoints, then verifies again. This routine is separate from ordinary unchanged admission. |
| 24 | Cross-source Markdown links | `jitk_ladybug.py:771-814` | Resolves admitted relative targets, retires obsolete native-parser links, updates record relation state, and writes observed links. |
| 25 | Publication serialization | `jitk_ladybug.py:70-108`; `:639-640` | Scan publication is serialized so link/finalization work does not overlap improperly. |
| 26 | Source scoping and change refusal | `jitk_ladybug.py:621-638` | Validates selected source key/path and refuses changed or conflicting remote sources. |
| 27 | Remote/reference fidelity | `jitk_ladybug.py:562-603` | Records locator plus stable observation digest and verifies re-read source/version when reconstructing legacy references. |
| 28 | Failure containment | `jitk_ladybug.py:635-638`; `:815-832` | Per-source ordinary failures are reported while native timeout/cancellation propagates. Scan completion is partial if any source failed. |
| 29 | Explicit native transaction context | `jitk_ladybug.py:249-288` | Begins/commits/rolls back native transactions and distinguishes bulk execution behavior. |
| 30 | Checkpoint support | `jitk_ladybug.py:768-770` | Can force WAL checkpoint after repair; checkpoint existence is not treated as logical correctness. |

## Existing Rust writer feature inventory

The Rust writer already preserved or strengthened most historical outcomes before this change:

| Feature | Rust mechanism | Disposition before this change |
|---|---|---|
| Canonical JSON and identity | `src/admit.rs:31-45`; shared `text::identity` | Equivalent. |
| Parser reuse | In-process `jitk-extractor` and `jitk-native-serialization`, `src/admit.rs:147-264` | Stronger operationally: no adapter subprocess or second parser. |
| Bounded per-source parser work | `src/admit.rs:158-232` | Stronger: refuses pathological positioned-byte work before record construction. |
| Universal unit crosswalk | `src/admit.rs:271-309` | Equivalent outcomes for source, Tree-sitter, Office XML, Markdown, and opaque outputs. |
| Byte/character span governance | `src/admit.rs:311-380` | Equivalent or stronger: character spans are retained only when safe and self-consistent. |
| Evolution hashes | `src/admit.rs:337-380` | Equivalent canonical author/machine/logical composition. |
| Typed observation chunks | `src/admit.rs:397-458` | Stronger: native typed values without Python/Arrow bridge. |
| Streaming observation verification | `src/obs_stream.rs:32-225` | Stronger: bounded row streaming plus canonical digest verification. |
| Native schema/primary keys | `src/schema.rs:20-55` | Equivalent duplicate-node governance; fresh schema creation is one transaction. |
| Single owner | `src/db.rs:23-35` | Stronger: advisory flock refuses a second native owner. |
| Transaction rollback | `src/db.rs:71-143` | Stronger: dropped pre-commit transactions roll back. |
| Unknown commit outcome | `src/db.rs:101-141` | Stronger: unacknowledged commit is `unknown_outcome`, never ordinary failure or automatic retry. |
| Touch preservation | `src/admit.rs:704-727` | Stronger: enriched rows are preserved; only interrupted no-touch skeletons are completed. |
| Accepted finding history | `src/admit.rs:663-691`; `:728-734` | Stronger: accepted-discovery edges are retained as history when endpoints retire and are surfaced as unresolved. |
| Stale derived/observed edge retirement | `src/admit.rs:728-733` | Stronger lifecycle distinction: retires parser/deterministic edges, not accepted intelligence history. |
| Cross-source link memory bound | `src/admit.rs:753-824` | Stronger: decodes one source observation at a time; deterministic edge `MERGE`. |
| Live maintenance audit | `src/maintain.rs:92-291` | Stronger: identity, receipt, native binding, edge state, record decode, Touch/profile checks; audit writes nothing. |
| Explicit bounded verify | `src/maintain.rs:295-374` | Stronger: source/span verification for explicit IDs and evidence-rich findings. |
| Touch-1 separation | `src/admit.rs` versus `src/enrich.rs`/`src/touch1.rs` | Stronger architectural boundary; admission never advances Touch 1. |

The material weakness was not absence of all integrity tooling. It was that ordinary repeated admission could return `unchanged` before invoking any row/relationship integrity proof.

## Feature-by-feature reconciliation

The exact machine-readable dispositions are in `reconciliation.jsonl`. Grouped results:

| Disposition | Classification | Reason |
|---|---|---|
| `REC-IDENTITY` | Stronger after change | Same canonical identity/hashes plus replay-time identity, span, native binding, Touch, and hash-chain checks. |
| `REC-TRANSACTION` | Stronger | Rust distinguishes rollback, acknowledged commit, and unknown commit outcome. |
| `REC-NATIVE` | Stronger | Rust stores typed native rows and provides bounded streaming digest verification. |
| `REC-VALUES` | Equivalent | Same typed logical value outcomes without the Python Arrow bridge. |
| `REC-RELATIONS` | Stronger after change | Atomic initial relation writes plus fail-closed replay proof of one current containment edge per active non-source KP. |
| `REC-UNITS` | Equivalent | Same source/native-unit outcomes and Touch-0 evidence boundary. |
| `REC-PUBLICATION` | Stronger | One-owner locking, per-source atomic transactions, and explicit unknown outcomes. |
| `REC-NATIVE-STORAGE` | Stronger | Native typed set-based writes, schema primary keys, chunk governance. |
| `REC-SUPPORTING` | Equivalent | Source scoping, parameterized queries, reconstruction, and maintenance remain represented by Rust-native modules. |

No Python outcome was intentionally removed. Python's automatic edge-repair capability was not copied into ordinary replay because automatic repair can conceal corruption and can overwrite evidence. Rust instead refuses the dirty replay and leaves repair to explicitly authorized maintenance/rebuild paths.

## Dirty-retrieval investigation

### Failure mechanism

Before this change, Rust computed:

1. Current source version from original bytes.
2. Receipt version/count.
3. Count of active positions for that source/version.
4. Recorded extractor pin.

When those values matched, it returned `unchanged`. Matching counts do not prove row identity, span evidence, hash integrity, native observation availability, or relationship completeness. Removing one containment edge leaves position count and receipt count unchanged. Replacing a logical hash also leaves both counts unchanged. Retrieval can therefore observe a disconnected or internally inconsistent active graph even though replay reports success.

### Contributing interaction

The weakness appears only holistically:

- Canonical IDs and primary keys prevent duplicate nodes, but do not prove existing rows are uncorrupted.
- Transactions make a single write atomic, but do not prove later persistent state remains intact.
- Maintenance can detect several defects, but admission did not call maintenance before its fast return.
- Python had gap repair, but it was a separate operation and was not part of the unchanged shortcut.
- Successful tool response and matching record counts therefore remained insufficient proof of clean retrieval.

### Resolution policy

Repeated admission now treats receipt/count as a candidate fast path. Before returning `unchanged`, the writer proves source-scoped structural invariants. If any invariant fails, it returns `corrupt_record`. It does not silently re-admit, because re-admission could overwrite or discard qualified enrichment on an existing identity.

## Implemented changes

Commit `6d7576b` implemented the following production behavior:

1. **Native observation binding check** — the canonical native ID must exist and carry the same source key/version.
2. **Native storage metadata check** — typed observations must declare a valid chunk count; legacy reference observations must carry a stable SHA-256 digest.
3. **Contiguous chunk inventory check** — typed native chunk ordinals must be exactly `0..count-1`. The hot path reads ordinals, not every payload value.
4. **Exact active-count check** — the actual source-scoped row set must equal the receipt count.
5. **Per-row canonical identity recomputation** — every active ID is recomputed from authority, source, version, kind, and unit key.
6. **Version check** — every active row for the source must carry the replayed version.
7. **Native-ID and Touch-boundary check** — every active row must reference the canonical native observation and carry an explicit Touch value.
8. **Span bounds and span-hash check** — known spans must be ordered, in bounds, and hash to the stored `spanHash`; unknown spans must not fabricate a hash.
9. **Evolution hash-chain check** — author hash must be a SHA-256-shaped digest, machine hash must equal the canonical empty-machine payload for Touch 0, and logical hash must equal the canonical composition of author and machine hashes.
10. **Canonical source-root uniqueness** — exactly one active `kind=source, unitKey=source` position must exist.
11. **Relationship endpoint check** — active native-parser containment edges must remain within the current source's active identity set.
12. **Relationship evidence check** — child key, source version, qualification, ordinal, and edge-key shape must be present and consistent.
13. **No duplicate containment target** — each active non-source KP may be the child of exactly one active current containment edge.
14. **Complete containment coverage** — every active non-source KP must be covered; missing edges can no longer hide behind matching node counts.
15. **Fail-closed, non-destructive result** — any failure returns `corrupt_record`; no automatic overwrite or repair occurs.

The commit also included two repository-identity/build corrections found during regression work:

- Runtime and implementation manifest now report the authoritative SDF 1.9.0 revision `2b039670cc561351c170928856c48ef5a0ade6a8` instead of stale 1.7.1/1.6.1 metadata.
- Capability identity is constructed before `serde_json::json!`, preserving output while compiling under serde_json 1.0.157, which rejects the previous statement block inside an object value.

## Implementation mechanics

The gate is `verify_unchanged` in `src/admit.rs:529-612`, called only after version, receipt count, active count, and extractor pin match (`src/admit.rs:616-625`). It is deliberately source-scoped.

The performance shape is bounded by persisted structural metadata:

- One `JNative` metadata read.
- One chunk-ordinal inventory read, not a payload decode/reparse.
- One active-position projection containing only identity/evidence/hash fields.
- One active containment-edge projection containing only endpoints/evidence fields.

Deep native payload reconstruction and canonical digest verification remain available through `obs_stream::stable_digest` and explicit verification. The acceptance test uses that real path after first write. This split avoids fully decoding and hashing a large native observation on every unchanged replay while still preventing structurally dirty retrieval from being reported clean.

The gate is read-only. It neither begins a transaction nor mutates stored state. Changed sources still follow the existing transaction path: store observation, reject incomplete extraction, deactivate old positions, write/reactivate current positions, retire governed stale edges, update receipt, and commit once.

## Verification and measured evidence

The test `admission_integrity_blocks_dirty_unchanged_state` creates a new Ladybug database and uses production parser, serializer, writer, query, observation reader, and lexical search code. It does not use mocks.

Measured evidence committed in `acceptance-evidence.json`:

| Check | Expected | Actual | Result |
|---|---:|---:|---|
| Initial parser-derived positions | 7 | 7 | Pass |
| Changed-source active positions | 13 | 13 | Pass |
| Changed-source `source` KPs | 1 | 1 | Pass |
| Changed-source `markdown_event` KPs | 12 | 12 | Pass |
| Active containment relations | 12 | 12 | Pass |
| Hash/position rows compared | 13 | 13 | Pass |
| Clean lexical retrieval hits for `Body changed` | at least 1, current version only | 4, all current version | Pass |

Additional executed behaviors:

- Full native observation round-trip through the streaming digest reader after first write.
- Exact logical snapshots compared before and after repeated admission; no progressive contamination.
- Changed source creates a new active epoch and receipt count equals active current-version positions.
- A deliberately removed containment edge causes repeated admission to fail `corrupt_record`.
- A deliberately broken logical hash causes repeated admission to fail `corrupt_record`.
- Dropping a real native transaction before commit leaves no receipt.

Executed checks and their exact status:

| Check | Status |
|---|---|
| Current targeted writer acceptance after final implementation | Passed (`1 passed`, fresh DB) |
| Interrupted pre-commit transaction rollback | Passed |
| Full Rust suite before the final hot-path optimization/test expansion | Passed (`43 passed`, `4 ignored`) with the pinned installed semantic model |
| Python inventory generator: Ruff | Passed |
| Python inventory generator: ty | Passed |
| Python inventory generator: Pyright | Passed |
| Inventory disposition completeness | Passed: 1,121 Python entries, no missing disposition IDs |
| Git hygiene hook | Passed: git diff, gitleaks, shellcheck |

## Performance and compatibility

- No parser, schema, emitter, or retrieval redesign was introduced.
- No new runtime dependency was added.
- The unchanged gate is proportional to the selected source's metadata, positions, containment edges, and native chunk count; it does not decode every native payload row.
- Changed admission retains existing batched native writes (`BATCH=2048`) and transaction count.
- Existing enriched identities are not rewritten.
- Touch-0 remains the only writer-owned lifecycle stage.
- Legacy `external-reference-v1` observations are accepted only when stable digest metadata is structurally present; deep re-acquisition remains explicit.
- Current `native-typed-v1` observations require complete contiguous chunk inventory.

No benchmark proving a numerical performance ceiling has been run. The design avoids the known full-observation replay cost, but performance equivalence remains an engineering inference until benchmarked on representative large sources.

## Known limitations and remaining work

1. **Current-tree full regression rerun:** the 43-test suite passed before the final bounded hot-path change and expanded evidence assertions. The current targeted writer test passes, but the full suite must be rerun for final acceptance.
2. **Post-commit interruption:** pre-commit rollback was executed and passed. The existing fault-wire test for lost acknowledgement/process abort was invoked without its required `JITK_FAULT_BIN`, `JITK_RELEASE_BIN`, and `JITK_FAULT_OUT` configuration and therefore did not execute its scenario.
3. **Clippy:** `cargo clippy --all-targets -- -D warnings` currently fails on 21 repository-wide warnings. Most predate this change; several are in `admit.rs` and must be separated into changed-line versus baseline disposition before final acceptance. The failure is not concealed as passing.
4. **LSP:** a rust-analyzer diagnostic pass has not yet been recorded.
5. **Author hash hot-path proof:** replay validates author-hash shape and the author/machine/logical chain, span evidence, identity, native binding, and relationships. It does not reconstruct every native unit solely to recompute every author projection. The acceptance test independently derives expected records from parser output and compares every author/machine/logical hash.
6. **Cross-source link completeness:** the unchanged gate proves containment topology. Cross-source Markdown links remain governed by the existing separately serialized `link_admitted`/`link_write` path and maintenance checks.
7. **Automatic repair intentionally absent:** dirty replay is refused. Explicit maintenance or rebuild remains necessary after diagnosis.
8. **Independent review/PR:** the branch is pushed, but a pull request has not yet been opened.

## Artifact and source index

| Artifact | Purpose |
|---|---|
| `ENGINEERING-REPORT.md` | This human-readable engineering report. |
| `python-writer-inventory.jsonl` | Exhaustive AST-level historical writer/dependency inventory with source hashes and dispositions. |
| `rust-writer-inventory.jsonl` | Exhaustive AST-level Rust writer/dependency inventory with source hashes. |
| `reconciliation.jsonl` | Evidence-backed equivalent/stronger outcomes and governance mapping. |
| `acceptance-evidence.json` | Fresh-database expected/actual counts, hashes, positions, replay, and retrieval results. |
| `build_inventories.py` | Reproducible inventory generator. |
| `src/admit.rs` | Production writer change and real-database tests. |
| `src/db.rs` | Existing transaction/unknown-outcome governance used by the writer. |
| `src/obs_stream.rs` | Existing deep native read-back/digest verifier. |
| `src/maintain.rs` | Existing audit/verify governance. |
| `src/schema.rs` | Native schema and duplicate-prevention primary keys. |

Git locations at report creation:

- Repository: `l00p3rl00p/barely-passable-ai-stuff`
- Branch: `codex/reconcile-rust-kp-writer`
- Remote branch: `origin/codex/reconcile-rust-kp-writer`
- Implementation/evidence commit: `6d7576bd0d247224fc51a4f932940044ae8dc778`
- Isolated worktree used: `/private/tmp/bpai-rust-kp-reconcile`
- Historical Python worktree used: `/private/tmp/bpai-python-writer-history`

## Review conclusions

Top-down review against requested intent:

- Both writer implementations and relevant dependencies were AST parsed.
- Exhaustive JSONL inventories exist with exact source references and hashes.
- Every Python entry has a reconciliation disposition.
- Historical outcomes were preserved; Rust-only transaction, ownership, streaming, lifecycle, and accepted-finding safeguards were retained.
- The dirty-retrieval contributor was identified and hardened without parser/emitter/retrieval redesign.
- Fresh-database parser-to-writer/read-back, repeat, change, rollback, relationship, hash, positional, and lexical retrieval evidence exists.

Bottom-up review from actual changes:

- Production behavior changes only the unchanged-source decision and repository identity/build compatibility.
- Dirty state is detected, not silently repaired or overwritten.
- Tests use the real Ladybug engine and production paths.
- Evidence distinguishes current passes, earlier full-suite evidence, failed/unconfigured checks, and work not yet performed.

The implementation is ready for continued regression work and independent review, but it should not yet be represented as final DONE until the remaining checks above are completed and the PR is open.
