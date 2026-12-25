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

## SDF requirement traceability and compliance classification

This section traces every feature row above to its governing authority. The [SDF release](../../../../../SDF/README.md#framework-release-190) defines the framework, while the [authoritative UKC/1 schema](../../../../../contracts/common-record.md#33-authoritative-kp-schema--consolidated-construction-and-validation-reference) defines writer output. The [writer cookbook](../../../../../docs/kp-writer-cookbook.md#knowledge-position-writer-cookbook) is implementation guidance and acceptance procedure, not a second schema.

Classification means:

- **Minimum** — directly realizes an applicable SDF/UKC requirement without claiming more.
- **Enhanced** — preserves the minimum and adds a stricter check, stronger native mechanism, recovery behavior, or additional evidence not prescribed as the sole required implementation.
- **Fails minimum** — demonstrated behavior does not satisfy the cited requirement.
- **Unverified** — applicable behavior may exist, but current execution evidence is insufficient for an SDF pass. Unverified is not silently converted to failure or success.
- **Supporting mechanism** — an implementation choice that helps satisfy the requirement but is not itself mandated by the SDF.

### Historical Python feature traceability

| # | Feature | Governing authority | Class | Why |
|---:|---|---|---|---|
| 1 | Canonical UKC identity | [UKC/1 identity field](../../../../../contracts/common-record.md#3-one-logical-record-the-representation-contract); [exact construction rule 1](../../../../../contracts/common-record.md#exact-construction-rules) | Minimum | Implements the required six-input, compact-JSON, SHA-256 `ukc:v1:` identity. |
| 2 | Source version identity | [Source field](../../../../../contracts/common-record.md#3-one-logical-record-the-representation-contract); [source-change rules](../../../../../core/lifecycle.md#source-change-detection-and-rescan) | Minimum | Uses the observed original-byte digest as version; a changed version produces a new identity epoch. |
| 3 | One source root plus parser units | [Complete-record boundary](../../../../../contracts/common-record.md#31-what-complete-means); [cookbook complete Touch-0 record](../../../../../docs/kp-writer-cookbook.md#6-complete-touch-0-record--one-identity) | Minimum | Captures the source and every available source-native unit without inventing a universal AST. |
| 4 | Native hierarchy and names | [Native structure rule](../../../../../contracts/common-record.md#exact-construction-rules); [native-fidelity lesson](../../../../../docs/kp-writer-cookbook.md#5-native-values-parser-fidelity-and-the-yaml-lesson) | Minimum | Preserves parser-provided hierarchy and fields rather than reparsing or interpreting them. |
| 5 | Text/binary boundary | [Logical types/cardinality](../../../../../contracts/common-record.md#logical-types-and-cardinality); [native-ingestion fidelity](../../../../../contracts/native-ingestion.md#functional-contract-parse--emit) | Minimum | Records actual parser-declared values and leaves unavailable lexical text unknown. |
| 6 | Byte and character positions | [Source/location rule](../../../../../contracts/common-record.md#exact-construction-rules); [Touch-0 location](../../../../../docs/kp-writer-cookbook.md#3-location-and-evidence--touch-0) | Minimum | Preserves exact byte coordinates and emits derived character coordinates only when verified. |
| 7 | Source/span evidence hashes | [Evidence field](../../../../../contracts/common-record.md#3-one-logical-record-the-representation-contract); [Touch-0 evidence](../../../../../docs/kp-writer-cookbook.md#3-location-and-evidence--touch-0) | Minimum | Uses actual source/span bytes; does not fabricate integrity evidence. |
| 8 | Author/machine/logical evolution hashes | [Evidence/evolution rule](../../../../../contracts/common-record.md#exact-construction-rules); [lifecycle/evolution](../../../../../core/lifecycle.md#native-evolution-and-ownership) | Minimum for the supported evolution profile | The profile is conditional, but once supported its ownership-separated hashes must follow the contract. |
| 9 | Canonical compact record packing | [One logical record](../../../../../contracts/common-record.md#3-one-logical-record-the-representation-contract); [validation procedure](../../../../../contracts/common-record.md#validation-procedure-normative) | Supporting mechanism | Compact physical columns are not mandated; lossless reconstruction of the one logical record is. |
| 10 | Typed native value crosswalk | [Logical types/cardinality](../../../../../contracts/common-record.md#logical-types-and-cardinality); [native values](../../../../../docs/kp-writer-cookbook.md#5-native-values-parser-fidelity-and-the-yaml-lesson) | Minimum | Preserves nulls, numeric precision, types, order, and duplicate-field truth. |
| 11 | Complete native observation storage | [Native field](../../../../../contracts/common-record.md#3-one-logical-record-the-representation-contract); [Parse → Emit fidelity](../../../../../contracts/native-ingestion.md#functional-contract-parse--emit) | Minimum | Retains supplied parser structure losslessly inline or by verified reference. |
| 12 | Native observation read-back | [First-write read-back](../../../../../docs/kp-writer-cookbook.md#10-first-write-read-back-and-acceptance); [executable evidence](../../../../../docs/authority-and-evidence.md#11-verification-against-the-actual-experiments--executable-evidence) | Enhanced | Reconstructs chunks and verifies a canonical digest beyond merely receiving a successful write response. |
| 13 | Completion gate | [Writer decision checks](../../../../../docs/kp-writer-cookbook.md#13-writer-decision-checks--before-during-and-after-admission); [maintain compliance on every write](../../../../../conformance/requirements.md#maintain-compliance-on-every-write) | Minimum | Incomplete extraction is surfaced and cannot be published as a complete KP set. |
| 14 | Receipt/count unchanged shortcut | [Repeated admission](../../../../../docs/kp-writer-cookbook.md#10-first-write-read-back-and-acceptance); [clean/dirty retrieval](../../../../../docs/kp-writer-cookbook.md#14-clean-retrieval-baseline-and-dirty-retrieval-detection) | **Fails minimum** | Count equality does not prove identity, hashes, native binding, or relationship completeness; demonstrated corruption could be returned as `unchanged`. |
| 15 | One transaction for KP publication | [Lifecycle rule 7](../../../../../contracts/common-record.md#exact-construction-rules); [native write efficiency](../../../../../core/lifecycle.md#native-write-efficiency-and-grouping-boundary) | Minimum | Publishes the governed source epoch atomically instead of exposing a partial KP graph. |
| 16 | Batch-native writes | [Native-ingestion runtime](../../../../../contracts/native-ingestion.md#runtime); [SDF-NATIVE-01](../../../../../docs/authority-and-evidence.md#10-native-capability-preservation-sdf-native-01) | Minimum | Uses applicable native bulk capability rather than avoidable per-record writes. |
| 17 | Duplicate-node prevention | [Canonical identity](../../../../../contracts/common-record.md#exact-construction-rules); [writer acceptance](../../../../../docs/kp-writer-cookbook.md#10-first-write-read-back-and-acceptance) | Minimum | Canonical IDs plus uniqueness enforce idempotent repeated admission. |
| 18 | Interrupted-skeleton recovery | [Recovery/uncertain writes](../../../../../core/lifecycle.md#native-maintenance); [SDF-OPS-01](../../../../../conformance/requirements.md#operational-sustainability-sdf-ops-01) | Enhanced | Safely completes specifically identified Touch-0 skeletons without replacing established enriched rows. |
| 19 | Preserve enrichment on replay | [Lifecycle rule 7](../../../../../contracts/common-record.md#exact-construction-rules); [authoritative touch lifecycle](../../../../../core/lifecycle.md#authoritative-touch-lifecycle) | Minimum | Re-admission must retain existing state and must not spend or reset enrichment touches. |
| 20 | Version reconciliation | [Source change/rescan](../../../../../core/lifecycle.md#source-change-detection-and-rescan) | Minimum | Activates the new source epoch, retires stale projection state, and preserves history/evidence. |
| 21 | Observed containment relations | [Relation field](../../../../../contracts/common-record.md#3-one-logical-record-the-representation-contract); [Touch-0 relation](../../../../../docs/kp-writer-cookbook.md#4-relation--touch-0) | Minimum | Stores observed endpoints, direction/order, origin, qualification, version, and evidence. |
| 22 | Relationship-gap diagnosis | [Native maintenance](../../../../../core/lifecycle.md#native-maintenance); [dirty retrieval](../../../../../docs/kp-writer-cookbook.md#14-clean-retrieval-baseline-and-dirty-retrieval-detection) | Minimum maintenance outcome | Diagnoses expected versus actual adjacency independently and without writes. |
| 23 | Relationship repair | [Native maintenance](../../../../../core/lifecycle.md#native-maintenance) | Enhanced | Provides scoped deterministic repair and re-verification; the SDF requires governed repair capability, not this particular function. |
| 24 | Cross-source Markdown links | [Relation construction](../../../../../contracts/common-record.md#exact-construction-rules); [navigable enrichment](../../../../../core/lifecycle.md#navigable-enrichment-across-source-boundaries) | Minimum when links are supplied | Preserves observed source links and honest unresolved targets rather than inventing endpoints. |
| 25 | Publication serialization | [Concurrency/idempotency](../../../../../core/lifecycle.md#source-change-detection-and-rescan) | Enhanced | Coherent serialization is allowed; this lock discipline is stronger and implementation-specific. |
| 26 | Source scoping and change refusal | [Source/location rule](../../../../../contracts/common-record.md#exact-construction-rules); [source change/rescan](../../../../../core/lifecycle.md#source-change-detection-and-rescan) | Minimum | Refuses ambiguous/conflicting source state instead of writing under the wrong identity or scope. |
| 27 | Remote/reference fidelity | [Complete-record boundary](../../../../../contracts/common-record.md#31-what-complete-means); [Universal Access](../../../../../contracts/native-ingestion.md#universal-access--source-facing-boundary) | Minimum | A reference is accepted only with resolvable source/version and stable lossless evidence. |
| 28 | Failure containment | [Maintain every write](../../../../../conformance/requirements.md#maintain-compliance-on-every-write); [source-change rules](../../../../../core/lifecycle.md#source-change-detection-and-rescan) | Minimum | Surfaces partial/incomplete outcomes and preserves cancellation/unknown failures. |
| 29 | Explicit native transaction context | [Native write efficiency](../../../../../core/lifecycle.md#native-write-efficiency-and-grouping-boundary); [SDF-NATIVE-01](../../../../../docs/authority-and-evidence.md#10-native-capability-preservation-sdf-native-01) | Minimum | Uses native transaction semantics for atomicity and rollback. |
| 30 | Checkpoint support | [Native maintenance](../../../../../core/lifecycle.md#native-maintenance) | Supporting mechanism | A WAL checkpoint is a useful native operation, but it is not logical correctness or an SDF pass by itself. |

### Existing Rust feature traceability

| # | Rust feature | Governing authority | Class | Why |
|---:|---|---|---|---|
| R1 | Canonical JSON and identity | [UKC-ID-1 construction](../../../../../contracts/common-record.md#exact-construction-rules) | Minimum | Implements the required identity bytes and digest. |
| R2 | In-process universal parser reuse | [Native structure](../../../../../contracts/common-record.md#exact-construction-rules); [SDF-NATIVE-01](../../../../../docs/authority-and-evidence.md#10-native-capability-preservation-sdf-native-01) | Enhanced | Meets fidelity while removing an adapter subprocess and second-parser risk. |
| R3 | Bounded per-source parser work | [Justified restrictions](../../../../../docs/authority-and-evidence.md#10-native-capability-preservation-sdf-native-01); [SDF-OPS-01](../../../../../conformance/requirements.md#operational-sustainability-sdf-ops-01) | Enhanced, acceptance unverified at scale | Proportionate bounds protect resources, but representative large-source measurements remain outstanding. |
| R4 | Universal unit crosswalk | [Complete-record boundary](../../../../../contracts/common-record.md#31-what-complete-means) | Minimum | Preserves the available source-native unit kinds and grain. |
| R5 | Byte/character span governance | [Source/location rule](../../../../../contracts/common-record.md#exact-construction-rules) | Enhanced | Meets required byte evidence and refuses unsafe derived character coordinates. |
| R6 | Evolution hashes | [Evidence/evolution rule](../../../../../contracts/common-record.md#exact-construction-rules) | Minimum for the supported profile | Implements the conditional profile's ownership and logical composition. |
| R7 | Typed observation chunks | [Native structure/values](../../../../../contracts/common-record.md#exact-construction-rules) | Enhanced | Preserves native types without the historical Python/Arrow bridge. |
| R8 | Streaming observation verification | [First-write read-back](../../../../../docs/kp-writer-cookbook.md#10-first-write-read-back-and-acceptance); [SDF-NATIVE-01](../../../../../docs/authority-and-evidence.md#10-native-capability-preservation-sdf-native-01) | Enhanced | Adds bounded, canonical digest read-back rather than trusting storage acknowledgement. |
| R9 | Native schema/primary keys | [One logical record](../../../../../contracts/common-record.md#3-one-logical-record-the-representation-contract) | Supporting enhanced mechanism | Physical schema is not prescribed; native uniqueness strengthens duplicate prevention. |
| R10 | Single-owner advisory lock | [Concurrency/idempotency](../../../../../core/lifecycle.md#source-change-detection-and-rescan) | Enhanced | Refuses competing owners before they can silently overwrite governed state. |
| R11 | Dropped-transaction rollback | [SDF-OPS-01 recovery](../../../../../conformance/requirements.md#operational-sustainability-sdf-ops-01) | Minimum | Safe pending-write handling is required and was executed in a real database test. |
| R12 | Unknown commit outcome | [Native-ingestion runtime](../../../../../contracts/native-ingestion.md#runtime); [SDF-OPS-01 recovery](../../../../../conformance/requirements.md#operational-sustainability-sdf-ops-01) | Enhanced | Explicitly separates unknown acknowledgement from safe retry and ordinary rollback. |
| R13 | Touch preservation | [Lifecycle rule 7](../../../../../contracts/common-record.md#exact-construction-rules) | Minimum | Repeat admission retains established enrichment and Touch ownership. |
| R14 | Accepted-finding history | [Evidence/evolution rule](../../../../../contracts/common-record.md#exact-construction-rules); [native maintenance](../../../../../core/lifecycle.md#native-maintenance) | Enhanced | Retains durable accepted evidence even when disposable endpoints retire. |
| R15 | Stale derived/observed-edge retirement | [Source change/rescan](../../../../../core/lifecycle.md#source-change-detection-and-rescan) | Minimum | Reconciles disposable projection state without discarding durable accepted discoveries. |
| R16 | Bounded cross-source link processing | [Navigable enrichment](../../../../../core/lifecycle.md#navigable-enrichment-across-source-boundaries); [SDF-OPS-01](../../../../../conformance/requirements.md#operational-sustainability-sdf-ops-01) | Enhanced, acceptance unverified at scale | Uses one-source-at-a-time memory bounds; representative sustained-operation evidence is still missing. |
| R17 | Read-only live maintenance audit | [Native maintenance](../../../../../core/lifecycle.md#native-maintenance) | Minimum | Separates health/diagnosis from repair and writes nothing during audit. |
| R18 | Explicit bounded verify | [Validation procedure](../../../../../contracts/common-record.md#validation-procedure-normative); [native maintenance](../../../../../core/lifecycle.md#native-maintenance) | Enhanced | Adds evidence-rich, explicitly scoped verification for selected identities. |
| R19 | Touch-1 separation | [Authoritative touch lifecycle](../../../../../core/lifecycle.md#authoritative-touch-lifecycle); [deterministic grouping](../../../../../docs/kp-writer-cookbook.md#8-deterministic-grouping--touch-1) | Minimum | Admission owns Touch 0 only; enrichment cannot leak into the writer. |

### Implemented reconciliation-change traceability

All fifteen new checks are **enhanced enforcement of minimum SDF outcomes**: the SDF requires that the logical record remain valid on every write and that repeated admission be idempotent and clean, but it does not prescribe this exact source-scoped replay gate. These checks add proof before the writer returns `unchanged`.

| # | Implemented check | Governing authority | Class | Why |
|---:|---|---|---|---|
| I1 | Native observation binding | [Native and evidence fields](../../../../../contracts/common-record.md#3-one-logical-record-the-representation-contract) | Enhanced | Revalidates that the active KPs still reference the canonical observation for the same source/version. |
| I2 | Native storage metadata | [Native structure rule](../../../../../contracts/common-record.md#exact-construction-rules) | Enhanced | Refuses structurally incomplete typed or reference-backed observations before declaring replay clean. |
| I3 | Contiguous chunk inventory | [Native fidelity](../../../../../docs/kp-writer-cookbook.md#5-native-values-parser-fidelity-and-the-yaml-lesson) | Enhanced | Proves all declared chunks exist without paying full payload-decode cost on every replay. |
| I4 | Exact active count | [Repeated-admission acceptance](../../../../../docs/kp-writer-cookbook.md#10-first-write-read-back-and-acceptance) | Minimum prerequisite, not sufficient alone | Retains the historical count check but no longer mistakes it for complete correctness. |
| I5 | Per-row identity recomputation | [UKC-ID-1](../../../../../contracts/common-record.md#exact-construction-rules) | Enhanced | Detects stored identity-field drift even when row counts and receipt match. |
| I6 | Per-row version check | [Source field](../../../../../contracts/common-record.md#3-one-logical-record-the-representation-contract) | Enhanced | Prevents mixed source epochs from being reported current. |
| I7 | Native-ID and Touch-boundary check | [Lifecycle rule 7](../../../../../contracts/common-record.md#exact-construction-rules) | Enhanced | Revalidates both observation ownership and explicit lifecycle state. |
| I8 | Span bounds and span hash | [Source/location rule](../../../../../contracts/common-record.md#exact-construction-rules) | Enhanced | Recomputes applicable evidence against the actual source bytes on replay. |
| I9 | Evolution hash chain | [Evidence/evolution rule](../../../../../contracts/common-record.md#exact-construction-rules) | Enhanced | Detects broken Touch-0 machine/logical composition without rewriting later-touch state. |
| I10 | Canonical source-root uniqueness | [One logical record](../../../../../contracts/common-record.md#3-one-logical-record-the-representation-contract) | Enhanced | Detects absent or duplicate active roots hidden by aggregate count equality. |
| I11 | Relationship endpoint check | [Relation construction rule](../../../../../contracts/common-record.md#exact-construction-rules) | Enhanced | Requires current containment edges to stay inside the source/version identity set. |
| I12 | Relationship evidence check | [Touch-0 relation](../../../../../docs/kp-writer-cookbook.md#4-relation--touch-0) | Enhanced | Revalidates child key, version, qualification, ordinal, and edge-key evidence. |
| I13 | No duplicate containment target | [Relation construction rule](../../../../../contracts/common-record.md#exact-construction-rules) | Enhanced | Rejects ambiguous multiple parents where the recorded native hierarchy supplies exactly one. |
| I14 | Complete containment coverage | [Dirty retrieval detection](../../../../../docs/kp-writer-cookbook.md#14-clean-retrieval-baseline-and-dirty-retrieval-detection); [native maintenance](../../../../../core/lifecycle.md#native-maintenance) | Enhanced | Closes the demonstrated hole in which a missing edge survived matching KP counts. |
| I15 | Fail-closed, non-destructive result | [Maintain compliance on every write](../../../../../conformance/requirements.md#maintain-compliance-on-every-write); [native maintenance](../../../../../core/lifecycle.md#native-maintenance) | Enhanced | Reports `corrupt_record` and preserves enrichment for authorized diagnosis instead of silently repairing or overwriting it. |

### Compliance gaps and non-passes

This report does **not** claim whole-framework SDF conformance. The following are the exact negative or incomplete dispositions for the writer-reconciliation scope:

| Area | Authority | Disposition | Reason/evidence needed |
|---|---|---|---|
| Historical unchanged shortcut | [Clean/dirty retrieval](../../../../../docs/kp-writer-cookbook.md#14-clean-retrieval-baseline-and-dirty-retrieval-detection) | **Fails minimum in historical Python and pre-change Rust** | Missing edge and broken logical hash could survive receipt/count equality. The new Rust gate corrects this path. |
| Current-tree complete regression | [Mandatory execution](../../../../../conformance/requirements.md#10-mandatory-conformance-suite-no-claims-without-execution) | **Unverified** | The complete suite passed before the final hot-path/test expansion; the exact completed tree still requires the full rerun. |
| Lost-acknowledgement/process-abort recovery | [SDF-OPS-01](../../../../../conformance/requirements.md#operational-sustainability-sdf-ops-01) | **Unverified** | The fault-wire scenario did not execute because its three required binary/output variables were not configured. Pre-commit rollback did execute and pass. |
| Representative sustained performance | [SDF-OPS-01](../../../../../conformance/requirements.md#operational-sustainability-sdf-ops-01) | **Unverified** | No representative large-source/corpus benchmark with declared resource and latency criteria has run. Bounded design is not benchmark proof. |
| Native-capability boundary evidence | [SDF-NATIVE-01](../../../../../conformance/requirements.md#native-capability-preservation-sdf-native-01) | **Partial/unverified** | Real native DB paths, bulk writes, transactions, and streaming verification ran; complete permitted/prohibited boundary coverage and representative performance remain incomplete. |
| Rust static diagnostics | [Reconciliation evidence](../../../../../conformance/requirements.md#development-reconciliation-sdf-recon-01) | **Unverified / Clippy failing** | Rust-analyzer has not been recorded. `cargo clippy --all-targets -- -D warnings` reports 21 repository-wide warnings; changed-line versus baseline disposition remains. |
| Cross-source link completeness under replay | [Relation rules](../../../../../contracts/common-record.md#exact-construction-rules) | **Unverified by the new gate** | The gate proves current containment topology. Existing separately serialized link admission remains outside this specific test's proof. |
| Independent review and PR | [SDF-RECON-01](../../../../../conformance/requirements.md#development-reconciliation-sdf-recon-01) | **Unverified/not yet performed** | The branch is pushed, but no PR or independent review result exists yet. |

The classifications above apply only to the writer and governing checks in this reconciliation. They do not imply that MCP, installation, deterministic-answer, work-event, orchestration, or whole-framework requirements were executed merely because the writer satisfies a related record invariant.

---

# Addendum 2026-12-23: corrections and completion pass

This section supersedes anything above that it contradicts. The text above is kept as history.

**Outcome: PARTIAL.** The reproduced writer defects are fixed and tested. One corruption case is still not detected (below), several Python safeguards are still weaker or uncompared (below), and unchanged scans are slower. Confidence that the fixed items behave as described: about 85%. Confidence that nothing in the Python writer is left unaccounted for: about 60%, because most guards inherit a behaviour label and were not compared one by one.

## Corrections to the report above

| Claim above | Correction |
|---|---|
| Inventories of 1,121 Python and 2,530 Rust entries covering every writer behaviour | Too narrow. The old generator used a hand-written owner list over five files, and its Rust pattern missed functions with return types. Regenerated: 526 Python functions in 34 modules, 319 in the writer closure, 6,940 entries of which 1,180 are guards; 16,685 Rust entries. |
| Nine reconciliation rows | Replaced by 47 behaviour rows in `reconciliation.jsonl`. The generator fails on an unmapped writer function, a missing Rust function or a missing test. It does **not** prove each guard was compared: every guard row carries `mapping` (`line_range` 176, `function` 449, `enclosing_default` 73, `file_default` 482). Classification: 19 equivalent, 13 stronger, 9 weaker, 1 missing, 5 unverified. The 80 Python refusals in B26, B41, B42 and B43 each carry `rust_refusal` (a counterpart or `none`), read by hand and not executed. |
| The new unchanged-receipt gate was safe | It rejected valid enriched positions as corrupt (a regression introduced by this branch), and the extractor-pin path skipped it. Both fixed. |
| `acceptance-evidence.json` single fixture | Replaced by the files listed under Evidence. |

## Does missing writer governance contribute to dirty retrieval?

It can. These states were reproducible in the Rust writer and are now refused or repaired (`src/writer_acceptance.rs`):

- damaged rows accepted as `unchanged`, or re-admitted over and kept;
- containment edges missing, duplicated or inconsistent;
- `relation_keys` growing each time a link target changed;
- duplicate relations after completing an interrupted skeleton;
- import accepting a hash chain that did not match the findings, or a second current version of a source;
- an incomplete parse replacing the observation that active positions cite;
- a local file or changed pinned download taking over an existing source key;
- the database's own files admitted as sources.

Whether any of these produced the dirty retrieval you saw was **not established**. A copy of one existing database (123,385 positions, 94 sources) passed the new proof clean.

**Still open:** a deleted source stays active and retrievable. `rescan` reports it, but every reset refuses while an original is missing, so nothing removes it. The old message told users to reset; it was wrong and is corrected.

## Decisions for the reviewer

| Item | State | Why not changed here |
|---|---|---|
| Deleted source stays active and retrievable (B32) | weaker | `JITK-Ladybug-SDF-Conformance-Review.md:100` and `runtime/PHASE1-CONFORMANCE.md:36` require its facts to stay retrievable with availability qualified. No operation removes them. |
| Unchanged scan is about 70% slower (1.76 s to about 2.9–3.0 s, 123,385 positions) | cost | Every position is now re-proved. First admission is unchanged. Departs from "preserve performance". |
| Import does not check originals (B40) | weaker | No original check, extractor comparison, author-hash recompute, finding requalification or dependency currency. `import.rs` documents that no original is read. |
| First-write read-back (B09) | weaker | Cookbook section 10 asks for it; `native-ingestion.md:54` forbids it in the ingestion path. |
| Accepted findings are not rebound across source versions (B33) | weaker | `core/lifecycle.md:130` asks to rebind where verified, else retain and flag. Rust only retains and flags. |
| Inactive history is not pruned (B34) | weaker | Storage cost only; active retrieval stays clean. |
| Unconfirmed request is executed again instead of `unknown_outcome` (B31) | weaker | Only the scan replay is proven a no-op (`fault_wire`). |
| Dropbox, owner reader, GitHub token acquisition (B27) | missing | Earlier owner decision not to build login adapters. Nothing is written. |
| **A changed `name` or author hash is not detected (B06, B11)** | gap | Reproduced: with names forged, rescan returns `unchanged` and `verify` returns `valid: true`. Search reads `name`. Detecting it means re-parsing every source. Python's rescan did not check this either. |
| Remote parser hint and authenticated GitHub fallback (B26); operation-ID status (B41); source admission authorization and empty-authority check (B43) | weaker | No Rust counterpart. |
| B36 | unverified | Enrichment rules not compared one by one. |
| B30, B37 | unverified | Checkpoint failure, semantic vector publication. |
| B44, B46 | unverified, out of scope | Database administration, resonance ranking. |

## Verification (2026-12-23)

Command (needs PDFium and the pinned model; an earlier run here failed only because the model path was unset):

```bash
JITK_PDFIUM_LIB="$HOME/Library/Application Support/jitk/pdfium/libpdfium.dylib" \
JITK_LADYBUG_MODEL_PATH="$HOME/jitk/jit-ladybug/models/potion-base-8M/bf8b056651a2c21b8d2565580b8569da283cab23" \
JITK_LADYBUG_MODEL_DIGEST=e894d7bca4ea79148bc7294370eae5b1fee1e0deff4dad689c3e9729b41802b4 \
cargo test --release --locked
```

| Check | Result |
|---|---|
| Full suite | 56 passed, 0 failed, 6 ignored |
| Historical Python writer on the same observations | 12,383 positions, 12,371 relations, 0 mismatches; Rust stores null where Python stored "" for binary/office text |
| Interrupted writes through the real binary | 8 of 8 steps |
| Existing database copy, two unchanged scans | `no_op`, counts identical |
| Unchanged scan, 123,385 positions, warm | main 1.76 s, this branch 2.92, 3.00 and 3.01 s |
| First admission, 48,001 positions | main 9.8 to 11.0 s, this branch 10.0 to 11.0 s |
| Clippy, rust-analyzer | no new warnings, no errors |
| `ruff`, `ty` | pass |

Limits: `origin/main` does not compile with the locked `serde_json`, so its timings used this branch's `mcp.rs`. A second existing database could not be checked because its source root is gone.

## Evidence

`reconciliation.jsonl`, `python-writer-inventory.jsonl`, `rust-writer-inventory.jsonl` (`build_inventories.py`); `python-oracle.json` (`oracle.py`); `corpus-counts.json`; `fault-wire.json`; `acceptance-evidence.json`.

# Addendum 2, 2026-12-23: remaining safeguards

This section supersedes the earlier addendum wherever they differ.

**Outcome: PARTIAL.** The gaps that could be closed within the current contracts are closed and tested. What remains is listed below. Classification of 47 behaviours: 20 equivalent, 14 stronger, 8 weaker, 1 missing, 4 unverified.

## Closed since the previous addendum

| Gap | Now |
|---|---|
| A changed `name` or author hash went undetected | Rescan refuses it and `verify` reports `projection_mismatch`. Admission records a per-source digest of the columns it owns (`JConfig rows:<key>`, no schema change) |
| Unchanged rescan slower than before | 1.23 to 1.28 s against 1.76 s on `main` (123,385 positions) |
| Findings not rebound (B33) | Rebound where bytes, kind, name and enclosing chain are unique on both sides and every cited position is current |
| Import accepted a forged author hash | Recomputed from the carried observation |
| Lost acknowledgement (B31) | Resubmitting enrich (both stages), reinforce, three resets and import applies nothing twice |
| Enrichment parity (B36) | All 4,163 grouping edges and 1,591 lexical vectors match the Python writer; Rust adds 6 Office block edges |
| Empty authority | Refused at schema creation |

## Still not equal to the Python writer

| Item | State | Reason |
|---|---|---|
| Older stores: author hashes | limit | A store admitted before this change has no digest, and the parser identity its author hashes covered was not kept. Its first rescan (about 11.5 s on 123k positions) proves names, then records author hashes as found |
| Source admission authorization (B43) | weaker | `mcp-operations.md:25` makes `rescan` a required consumer call. Gating remote admission would remove an existing Rust capability: owner decision |
| Deleted sources stay retrievable (B32) | weaker | Required by `PHASE1-CONFORMANCE.md:36` and the conformance review, line 100 |
| First-write read-back (B09) | weaker | `native-ingestion.md:54` forbids it; the next rescan proves the stored rows |
| Import does not check originals (B40) | weaker | Documented: import reads no original |
| Parser hint, authenticated GitHub fallback (B26); Dropbox, owner reader (B27) | weaker / missing | Earlier owner decision on login adapters |
| Operation-ID status (B41) | weaker | Refused as unsupported; resubmitting is safe |
| Inactive history not pruned (B34) | weaker | `core/lifecycle.md:130` makes removal optional; rebinding and returning versions use the history |
| Findings on other sources citing a moved position | weaker | Retained and reported, not rebound |
| B30, B37 (n-gram and publication guards), B44, B46 | unverified | Checkpoint failure cannot be injected; B44 and B46 are outside the writer |

Refusal-level comparison (a resolved `file:line` or `none`) covers the 80 Python `raise`s in B26, B41, B42 and B43. The other 298 are mapped many-to-one at behaviour level, not one by one.

## Verification

| Check | Result |
|---|---|
| `cargo test --release --locked` with PDFium and pinned model | 59 passed, 0 failed, 6 ignored |
| Historical Python writer on the same observations | 12,383 positions, 12,371 relations, 4,163 grouping edges, 1,591 vectors, 0 mismatches |
| Lost acknowledgement (`--features fault-injection lost_acknowledgement -- --ignored`) | passed |
| Interrupted writes through the real binary | passed |
| Copy of an existing database | `no_op`, counts identical |
| First admission, 48,001 positions | 9.8 to 10.0 s (`main` 9.8 to 11.0 s) |
| Clippy, rust-analyzer, `ruff`, `ty` | no new findings |

# Addendum 3, 2026-12-23: review fixes

This section supersedes Addendum 2 wherever they differ.

**Outcome: PARTIAL.** A second review found defects in the new code; they are fixed and tested. Classification of 47 behaviours: 20 equivalent, 14 stronger, 8 weaker, 1 missing, 4 unverified.

| Defect | Fix |
|---|---|
| A finding on the whole-file position could be rebound to changed content | The source position is never rebound |
| Markdown blocks were not part of a unit's identity | Enclosing blocks come from event spans; a block's Start and End are told apart |
| Older stores skipped the author-hash check | Every row is checked; only the two earlier forms are also accepted (prior parser pin on the source position, 94 rows; empty lexical, 2 rows) |
| A database tagged with another native layout was opened | Refused at open |

**Refusal dispositions.** Of 378 Python `raise`s: 122 name a Rust line, 83 have none, 117 are outside the writer, and 56 (B05, B08 to B10, B13, B18, B21, B22, B28, B29, B31, B37, B38, B45) are mapped at behaviour level only. Each row is in `python-writer-inventory.jsonl` as `rust_refusal`.

**`none` entries worth a reviewer's eye:** import reads no original and does not requalify findings; no per-request admission authorization, remote fetch budget or 50-source cap; unmapped OKF fields are not refused.

**Round trip on a copy of an older database:** export, reset, import and rescan of three sources succeeded, then a second rescan was unchanged. That copy predates five columns that export needs, so they were added to the disposable copy first. Neither `main` nor this branch upgrades such a store. Seen on the way and unchanged from `main`: a store holding only imported positions has no receipts, so `reset_all` reports `no_op` on it.

**Final checks.** 61 passed, 0 failed, 6 ignored; Python comparison 12,383 positions, 4,163 grouping edges, 1,591 vectors, 0 mismatches; lost-acknowledgement and interrupted-write tests passed; database copy `no_op` with identical counts (1.24 to 1.27 s warm, 11.6 s once); first admission 9.7 to 9.8 s; clippy same as `main`. Two type-only edits to silence clippy came after the full suite; the rebinding tests and clippy were rerun after them.

# Addendum 4, 2026-12-23: remaining closable safeguards

This section supersedes Addendum 3 wherever they differ.

**Outcome: PARTIAL.** What could be closed within the current contracts has been. The goal asks for every Python safeguard to be matched; some cannot be without breaking a contract or an existing Rust capability.

| Fixed | Detail |
|---|---|
| A list item moved to another list was rebound | The test meant to catch this could not fail. Top-level Markdown blocks now count |
| Findings held by other sources | Follow an exact move; their profile stays bound |
| A file with no scope record or layout tag opened under its file name | Refused. Copies of all 8 existing databases still open |
| Import | Refuses a key outside the root, a span or containment that differs from the carried observation, unquoted or unknown evidence, and a relation no finding supports. Evidence that is no longer current is kept and reported |
| Remote registration | Its locator must derive the source key |
| Replaced lock file | Refused (not exercised by a test) |

All 378 Python `raise`s now have an individual `rust_refusal`: a Rust line, `none`, or `out_of_scope`. B27, B39, B44 and B46 share one disposition per behaviour.

**Conflicts between the goal and the contracts, left as they are**

| Item | Conflict |
|---|---|
| Source admission authorization | `mcp-operations.md:25` makes `rescan` a required consumer call; gating it removes a Rust capability |
| Read-back after first write | `native-ingestion.md:54` |
| Deleted sources stay retrievable | `PHASE1-CONFORMANCE.md:36` |
| History pruning | `core/lifecycle.md:130` and `:134` keep history |
| Import reading originals | Documented as not reading them |
| Dropbox, authenticated GitHub fallback | Earlier owner decision |

**Limit found, unchanged from `main`: a large source cannot be restored by export and import.** Import takes at most 500 assets and needs both ends of every relation. A 542-position file exported to 119 MB; the whole bundle and its first half were both refused. Exporting the 4,654-position `sorttable.js` was killed by the system (`SIGKILL`, most likely memory). Every asset repeats the file's parse data. Fixing this means changing the export format, which is outside the writer. This corrects Addendum 3, which did not report the failed large file.

**Still unverified:** checkpoint failure (B30), derived-index publication guards (B37), database administration (B44), resonance ranking (B46).

**Final checks.** 64 passed, 0 failed, 6 ignored. Python comparison: 12,383 positions, 4,163 grouping edges, 1,591 lexical and 1,591 n-gram vectors, 0 mismatches. Lost-acknowledgement and interrupted-write tests passed. Database copy `no_op` with identical counts (1.22 to 1.36 s warm, 11.5 s once). First admission 9.8 s. Clippy same as `main`. Signature and type-alias edits to silence clippy came after the evidence run; the plain suite (64 passed) and clippy were rerun on the final code.

# Addendum 5, 2026-12-23: review corrections

This section supersedes Addendum 4 wherever they differ. **Outcome: PARTIAL.**

**Defects fixed in the rebinding code**

| Defect | Fix |
|---|---|
| A finding with a relationship could crash the writer when rebound | Rebinding writes accepted relations with the same encoder as `enrich` |
| A finding citing moved and unmoved evidence would gain duplicate relations | All of that finding's edges are replaced by operation ID |
| On a store without the profile columns, rebinding failed the whole admission | The profile update runs only where the column exists |

Import refusals for containment, quote, qualification, unknown evidence, unsupported relation and an escaping key, and the remote-locator check, now each have a forged-input test.

**Classification (47): 17 equivalent, 13 stronger, 12 weaker, 1 missing, 4 unverified.** B24, B25, B31 and B38 were downgraded: each has a Python refusal with no Rust counterpart that the row did not account for. B07, B18, B23, B35 and B45 keep their rating, with the reason in the row. 83 of the 378 Python refusals have no Rust counterpart (`rust_refusal` starting `none`).

**The large-file export, both runs.** In the first run all 4,654 positions of `sorttable.js` exported and the process died afterwards, during the import stage, with no signal captured. In the second run it was killed (`SIGKILL`) before the export finished. Memory exhaustion is the likely cause and is not proven. In neither run was that file restored.

**Final checks.** 67 passed, 0 failed, 6 ignored; lost-acknowledgement and interrupted-write tests passed; database copy `no_op` with identical counts; first admission 9.8 s; clippy same as `main`; `ruff` and `ty` pass. The Python comparison (Addendum 4) was not rerun: admission and enrichment output did not change.

# Addendum 6, 2026-12-23: gaps closed after the goal check

This section supersedes Addenda 3 to 5 wherever they differ. **Outcome: PARTIAL.**

| Gap | Now |
|---|---|
| `resonance_reset` was not implemented at all; earlier rounds missed it | Implemented in the workspace surface, tested through the server entrypoint |
| `verify` did not report an altered accepted relation | Each accepted relation is rebuilt and compared with its key, in `verify` and the audit |
| `status` by `operation_id` answered `unsupported` | Returns the recorded result of an acknowledged request, per project |
| Import accepted unmapped fields, unresolved findings and mismatched source links | Refused, each with a forged-input test |
| `reset_enrichment` accepted ids that were no longer current | Refused |

**Classification (47): 17 equivalent, 14 stronger, 11 weaker, 1 missing, 4 unverified.** 76 of 378 Python refusals have no Rust counterpart.

**Found, not changed (also on `main`).** Accepting a finding does not rebind the position's search profile. A position at touch 3 stays reported as `profile_unbound`, because it is frozen and is not re-profiled. Changing this would change which profiles retrieval uses.

**Not exercised.** `maintain` under a lost acknowledgement (the injected fault does not reach its commit; a repeat apply changed nothing) and resubmitted project registration (it rewrites a client's configuration).

**What the goal cannot reach as worded.** "Every Python safeguard matched" conflicts with: the cited contracts (B09, B32, B34, B43), the owner's no-Dropbox and login decision (B27, part of B26), and "preserve existing Rust capabilities" (B24, B25, B26's parser hint). B33's looser structural matching and import without originals (B40) were kept as deliberate differences; neither rests on a cited contract.

**Final checks.** 70 passed, 0 failed, 6 ignored; lost-acknowledgement and interrupted-write tests passed; database copy `no_op` with identical counts (1.2 s warm, 11.6 s once); first admission 9.9 s; clippy same as `main`; `ruff` and `ty` pass. The Python comparison was not rerun: admission and enrichment output did not change.

# Addendum 7, 2026-12-23: the unverified rows

This section supersedes Addendum 6 wherever they differ. **Outcome: PARTIAL.**

| Row | How it was checked | Now |
|---|---|---|
| B30 checkpoint failure | A real failure on lbug 0.23.1: the checkpoint files could not be created. The commit succeeded, the data survived reopening, the next checkpoint worked | equivalent |
| B37 profile publication guard | A profile from an outdated record, or for a superseded position, is not published | equivalent |
| B46 resonance ranking | The historical Python function and Rust on the same 240 stored observations: 24 cases, 140 results, 0 differences. The Python engine cannot open the Rust file (storage version 55 against 53), so the stored rows were loaded into a Python-made database | stronger |
| B44 database administration | Not checked: outside the writer | unverified |

**Defect fixed.** Resonance scores were summed in row order. Positions with identical histories could differ in the last digit and swap places between runs, against the documented tie order. The Python function sums the same way.

**Classification (47): 19 equivalent, 15 stronger, 11 weaker, 1 missing, 1 unverified.**

**Final checks.** 72 passed, 0 failed, 7 ignored; lost-acknowledgement and interrupted-write tests passed; database copy `no_op` (1.3 s warm, 11.9 s once); clippy same as `main`; `ruff` and `ty` pass (`ty` with the Python Ladybug environment). The writer comparison (`oracle.py`) was not rerun: admission and enrichment output did not change.

# Addendum 8, 2026-12-23: the choices revisited

This section supersedes Addenda 6 and 7 wherever they differ. **Outcome: PARTIAL.**

| Row | Change |
|---|---|
| B33 finding reconciliation | The record was wrong: Rust already requires every enclosing block to be byte-identical, as Python does. Tested with a moved block and a changed sibling. Now equivalent |
| B31, B41 status of requests | A mutation with a `request_id` is noted before it runs. An unacknowledged one reads `unknown` through `status`; a resubmit is still accepted. This adds one write per such request. Now equivalent |
| B40 import | Where a local original is still the described version, positions, spans, names and author hashes are checked against the parser. An absent or changed original is counted in `checks`, not refused. Still weaker |

**Classification (47): 22 equivalent, 15 stronger, 8 weaker, 1 missing, 1 unverified.**

| Still weaker or missing | Why |
|---|---|
| B09, B32, B34, B43 | Cited contracts |
| B27 (missing), part of B26 | Owner decision: no Dropbox adapter, login is handed to the person |
| B24, B25, B26 parser hint | Matching Python would narrow what Rust does or change source keys |
| B40 | Refusing without originals would remove restoring from an export |

**Final checks.** 73 passed, 0 failed, 7 ignored; lost-acknowledgement and interrupted-write tests passed; database copy `no_op` (1.3 s warm, 11.6 s once); clippy same as `main`; `ruff` passes. The writer comparison (`oracle.py`) was not rerun: admission and enrichment output did not change.

# Addendum 9, 2026-12-23: retention rows corrected

This section supersedes Addendum 8 wherever they differ. **Outcome: PARTIAL.**

**The "irrecoverable blocker" reported after Addendum 8 is withdrawn.** It read the goal as "copy every Python safeguard". The goal says to preserve or improve every outcome, so a contract-required difference that is safer is not a blocker.

| Row | Now | Evidence |
|---|---|---|
| B32 deleted source | stronger | `a_deleted_source_is_kept_and_reported`: records unchanged, `rescan` lists the file, `resolve` says `source_inaccessible`, `verify` fails it (R-4.2) |
| B34 obsolete versions | stronger | `changed_and_returning_versions_stay_clean`: history kept inactive, search returns only the current version (`core/lifecycle.md` requires supersession history) |

Limits that bear on the dirty-retrieval question:

- Ordinary search does not distinguish a deleted source: every candidate hit is labelled `unverified`, present or not.
- Plain `scan` returns `no_op` and does not mention the missing file; `rescan` does.
- Kept history grows with each new distinct version.

**Classification (47): 22 equivalent, 17 stronger, 6 weaker, 1 missing, 1 unverified.**

| Open | What is lost or unproven |
|---|---|
| B09 | No read-back right after a first write; a bad write is found by the next scan's proof or by `verify` |
| B24, B25, B26 | Python's extra remote limits, key scoping and parser hint |
| B27 | Dropbox and authenticated reader (owner decision) |
| B40 | Import accepts an export whose original is absent or changed, counting it in `checks` |
| B43 | No separate authorization before admitting a source |
| B44 | Database administration: outside the writer, not verified |

## Checks on the tested commit

Commit `aa8eae41c87f05cc8ff6daf59c0fc38f7b617c5f` (only this report changed afterwards). Run by the author, not an independent verifier; the repository runs no CI.

| Check | Result |
|---|---|
| `cargo test --release --locked` with `JITK_WRITER_EVIDENCE` | 74 passed, 0 failed, 7 ignored (631 s, mostly semantic vectors for the comparison) |
| `oracle.py` against the historical Python writer | 12,383 positions, 12,371 relations, 4,163 `part_of`, 1,591 vectors, 0 mismatches; documented differences remain listed |
| Lost acknowledgement; interrupted write | passed; passed |
| Rescan of a database copy (123,385 positions) | `no_op`, counts unchanged, 11.8 s once then 1.2 s |
| Clippy | same warnings as `main` |
| `ruff`, `ty` | passed |
| Inventory regeneration | no diff |

# Addendum 10, 2026-12-23: a parser gap and database guards

This section supersedes Addendum 9 wherever they differ. **Outcome: PARTIAL.**

**Found and fixed: extensionless web pages were admitted as one raw text blob.** The same HTML bytes gave 2 positions under `page` and 63 under `page.html`. Rust now records a parser hint at first registration when an extensionless HTTPS route is served as HTML, and every re-parse uses it. Keys and IDs do not change. An earlier statement that matching Python here would change source identities was wrong.

- Sources already registered without a hint keep their parser and stay as raw text (the Python writer's rule).
- `obs_stream` already honoured the hint for Python-written stores, but admission ignored it.
- The export locator carries `parser_hint`, and import restores it.
- Observed, not caused by this change: any restored remote source re-admits once with identical positions.

**Also closed:** a source root may not contain the managed databases; a copied database cannot be registered; an explicit selection retargeted while queued is refused; client registration passes `JITK_PDFIUM_LIB`.

**Classification (47): 22 equivalent, 17 stronger, 7 weaker, 1 missing, 0 unverified.** 70 of 378 Python refusals have no Rust counterpart.

| Open | What is lost | Why it is open |
|---|---|---|
| B09 | No read-back right after a first write | `native-ingestion.md:54` excludes it; Cookbook section 10 asks for it |
| B24 | Directory selections and more than 50 remote sources are accepted | Refusing them removes what Rust does today |
| B25, B43 | No separate admission authorization or per-request fetch budget | Owner decision |
| B26, B27 | No authenticated GitHub or Dropbox reader | Owner decision |
| B40 | An export whose original is absent or changed still imports | Refusing it would block restoring from an export |
| B44 | No `register-shared` command or registration export | Administration outside the writer; not built |

## Checks on the tested commit

Commit `928d7bebb3db83188d93821274d5c2f72562a609` (only this report changed afterwards). Run by the author.

| Check | Result |
|---|---|
| Full suite with comparison evidence | 77 passed, 0 failed, 8 ignored |
| `oracle.py` | 12,383 positions, 12,371 relations, 0 mismatches |
| Live HTTPS page (`iana.org/help/example-domains`) | admitted, 109 HTML elements, rescan unchanged |
| Lost acknowledgement; interrupted write | passed; passed |
| Database copy (123,385 positions) | `no_op`, counts unchanged, 11.9 s once then 1.3 s |
| Clippy; `ruff`; `ty`; inventory regeneration | same as `main`; passed; passed; no diff |

# Addendum 11, 2026-12-23: inventory depth

The 2,423 Python entries that took their behaviour from their file now take it from their function: 125 functions, placed from each function's calls and docstring, not a line-by-line reading. `mapping` is now `function` (5,384), `line_range` (757) or `enclosing_default` (592); 207 entries are out of scope. Ratings are unchanged: 22 equivalent, 17 stronger, 7 weaker, 1 missing. Outcome stays **PARTIAL**. No code changed; checks for `928d7be` still apply.

Found while placing them, all database administration under B44 and not built: scheduled maintenance of idle databases, automatic renaming of copied files, and source-inventory export files. Full reset does not depend on that export: it records the cleared source list in the database, in the same transaction.

# Addendum 12, 2026-12-23: owner decisions, reconciliation closed

This section supersedes the open-row tables above. **Outcome: DONE, with the differences below accepted by the owner.**

| Owner's answer | Rows |
|---|---|
| No separate admission authorization or fetch budget | B25, B43 |
| `native-ingestion.md` governs: no first-write read-back | B09 |
| Keep folder selections, more than 50 remote sources, and import without the original | B24, B40 |
| Do not build the login readers or the database administration tools | B26, B27, B44 |

Ratings are unchanged: 22 equivalent, 17 stronger, 7 weaker, 1 missing. Acceptance records a decision; it does not make a weaker row equivalent. No code changed, so the checks for `928d7be` apply.

Known limits that remain: search does not distinguish a deleted source; a source over 500 positions cannot be restored by export and import; accepting a finding does not rebind the search profile; a lost reply during `maintain` apply was not exercised; entries are placed by function, not read line by line; no independent review yet, which PR 30 is open for.

# Addendum 13, 2026-12-23: SDF is the control

The owner's rule replaces the earlier framing and supersedes Addendum 12's "DONE": where the Python writer met SDF, Rust meets it in its own way; where Python fell below SDF, Rust does not copy it; anything Rust does above SDF stays. "Python met SDF" is **not** true overall: it pruned knowledge when a source file disappeared, and could report unchanged over damaged data.

## Gaps found under that rule, now fixed

| SDF clause | Gap | Fix | Test |
|---|---|---|---|
| `core/lifecycle.md:110` Refresh is automatic and on demand | Rust repaired only on request | `refresh.rs`: the shared-service owner runs `maintain` apply at start, then daily, over the anchor and idle managed databases; needs the write grant | `the_owner_refreshes_by_itself` (real release binary) |
| `core/lifecycle.md:81` refresh derived access without a touch | The finding that froze a position left its search profile stale | Frozen positions refresh a stale binding only | `accepted_knowledge_refusals_write_nothing` |
| Restore and reconstruction (UKC-03, UKC-11), SDF-NATIVE-01 | A source over 500 positions could not be restored | Import in parts; `relations_deferred > 0` means send that part again after the others | `a_large_source_is_restored_in_parts` |

## Not met, not verified, or awaiting the owner

- **Restore limits:** parts are recognised only when the native observation is carried in the bundle, so a reference-only source, or an observation over the 32 MiB export budget, can still fail to restore in parts (not tested). Two parts whose findings cite each other cannot be restored in either order.
- **First start of this build:** with the write grant on, the owner repairs every managed database no one else holds, then daily. `JITK_REFRESH_SECONDS=0` turns it off. On a copy of the existing operational database one run took under 1 second and wrote nothing.
- **Older databases** (no search-profile columns): maintenance used to fail on them, before this change too; it now reports those checks as unsupported. `verify` was not changed or tested on them.
- **Cadence:** `lifecycle.md:110` asks for agreement with the owner. Daily (Python's) is a default, changeable with `JITK_REFRESH_SECONDS`; not yet confirmed.
- **Stdio owner:** no scheduled Refresh, as in Python, where only the HTTP service scheduled it.
- **Parts:** a part whose accepted finding cites evidence in a later part is refused; import the evidence's part first.
- **Not exercised:** a lost reply during `maintain` apply.
- **Search over a deleted source** looks like any other candidate (labelled unverified); rescan, resolve and verify report it. Judged as meeting "read failures remain visible"; a reviewer may disagree.
- **Coverage of this SDF pass:** the eight differing behaviours and the known limits, not all 47 individually.
- **Independent review:** none yet.

**Checks for Addendum 13** (before the follow-up that makes repair rebuild the profiles it clears): suite 78 passed, 0 failed, 9 ignored; of the ignored, the live HTTPS page, the self-refreshing owner, the lost acknowledgement, the fault wire and the database copy were each run and passed. Python comparison 12,383 positions, 12,371 relations, 1,591 vectors, 0 mismatches. Shared SDF conformance runner 330 checks, 0 failed. Database copy `no_op` at 123,385 positions. Clippy same as `main`; rust-analyzer, ruff and ty clean.

**Checks on the final code** (repair rebuilds cleared profiles; maintenance works without the profile columns): suite 78 passed, 0 failed, 10 ignored, with the live HTTPS page, self-refreshing owner, lost acknowledgement, fault wire and database copy each run and passed. Python comparison 0 mismatches over 12,383 positions. Conformance runner 330 checks, 0 failed. Database copy `no_op` at 123,385 positions. Clippy same as `main`; rust-analyzer, ruff and ty clean.

# Addendum 14, 2026-12-23: all 47 behaviours against SDF

Python verdicts come from reading its code and the earlier comparison; Python was not run against SDF. "n/a" means no SDF clause covers the behaviour. "not established" means the code does not settle it. This addendum supersedes the earlier statements that a lost reply during maintain apply was not exercised and that the rows were not all judged. Also for B40: rows from builds that stored no parser record (reference-only; the current writer never creates them) cannot restore relations across parts, and two parts whose findings cite each other cannot be restored. A restored record that was rebuilt carries its own digest, so exporting it back into the database it came from would report a conflict for code files.

Python: {'n/a': 5, 'no': 8, 'not established': 1, 'yes': 33}. Rust: {'n/a': 5, 'partial': 1, 'yes': 41}.

| Row | Behaviour | SDF clause | Python | Rust | Rust evidence |
|---|---|---|---|---|---|
| B01 | Canonical UKC identity and compact JSON | identity.md:9 | yes | yes | `corpus_read_back_and_repeat_admission` |
| B02 | Source version = SHA-256 of original bytes | identity.md:22 | yes | yes | `corpus_read_back_and_repeat_admission` |
| B03 | One source root plus parser unit crosswalk, native hierarchy and names | native-ingestion.md:38 | yes | yes | `corpus_read_back_and_repeat_admission` |
| B04 | Text/binary boundary for lexical values | native-ingestion.md:38 | yes | yes | `corpus_read_back_and_repeat_admission` |
| B05 | Byte/character spans and source/span evidence hashes | identity.md:22 | no | yes | `dirty_state_is_refused_or_restored` |
| B06 | Author/machine/logical evolution hashes and ownership | identity.md:22 | yes | yes | `replay_accepts_and_preserves_enrichment`, `replay_accepts_every_record_writer` |
| B07 | Compact record packing and typed native value crosswalk | native-ingestion.md:38 | yes | yes | `corpus_read_back_and_repeat_admission`, `export_import_byte_round_trip` |
| B08 | Complete native observation storage and source_changed refusal | native-ingestion.md:38 | yes | yes | `corpus_read_back_and_repeat_admission`, `source_keys_are_not_taken_over` |
| B09 | Native observation read-back / digest verification | native-ingestion.md:54 | no | yes | `dirty_state_is_refused_or_restored`; no read-back in the write path |
| B10 | Completion gate: incomplete extraction publishes nothing | lifecycle.md:39 | yes | yes | `dirty_state_is_refused_or_restored` |
| B11 | Unchanged-receipt shortcut | lifecycle.md:134 | no | yes | `dirty_state_is_refused_or_restored`, `parser_pin_change_does_not_bless_dirty_state` |
| B12 | One native transaction publishes one source | lifecycle.md:39 | yes | yes | `killed_admission_leaves_previous_epoch_and_retry_succeeds` |
| B13 | Batch writes; partial batch is never accepted | native-ingestion.md:38 | yes | yes | `corpus_read_back_and_repeat_admission` |
| B14 | Duplicate node prevention | lifecycle.md:134 | yes | yes | `corpus_read_back_and_repeat_admission`, `changed_and_returning_versions_stay_clean` |
| B15 | Interrupted skeleton recovery without duplicate relations | lifecycle.md:134 | not established | yes | `interrupted_skeletons_complete_without_duplicate_relations`; Python appends relations for old skeletons without deleting; whether old skeletons could have any was not determined |
| B16 | Preserve accepted enrichment on replay | lifecycle.md:39 | yes | yes | `replay_accepts_and_preserves_enrichment` |
| B17 | Version reconciliation: retire old, activate current, advance receipt | lifecycle.md:134 | yes | yes | `changed_and_returning_versions_stay_clean` |
| B18 | Observed containment relations | lifecycle.md:100 | yes | yes | `dirty_state_is_refused_or_restored`; oracle.py |
| B19 | Relationship gap diagnosis and repair | lifecycle.md:112 | no | yes | `dirty_state_is_refused_or_restored`; Python repair had no caller |
| B20 | Cross-source Markdown links | lifecycle.md:134 | no | yes | `relinking_does_not_accumulate_relation_keys`; Python kept stale relation keys |
| B21 | Write serialization and single owner per database | lifecycle.md:134 | yes | yes | `killed_admission_leaves_previous_epoch_and_retry_succeeds` |
| B22 | Database file replaced while open | none found | n/a | n/a | `own_files_and_replaced_database`; kept: Rust refuses a database replaced while open |
| B23 | Database/source-root separation and scope binding | mcp-operational-checklist.md MCP-05 | yes | yes | `own_files_and_replaced_database` |
| B24 | Source selection, scoping and symlink containment | mcp-operational-checklist.md MCP-05 | yes | yes | `a_selection_retargeted_while_queued_is_refused`, `own_files_and_replaced_database`; escapes, duplicates and overlaps refused; Python refused more, which no clause requires |
| B25 | Source-key ownership: local vs remote, mode, pinned locator | identity.md:20 | yes | yes | `source_keys_are_not_taken_over` |
| B26 | Guarded remote acquisition | none found | n/a | n/a | `an_extensionless_html_route_is_admitted_as_html`, `an_extensionless_https_page_is_admitted_as_html`; no clause requires fetching or an authenticated fallback; Rust keeps a guarded fetch |
| B27 | Authenticated remote adapters: Dropbox, configured owner reader, GitHub token | none found | n/a | n/a | no clause requires authenticated readers; Rust writes nothing for them |
| B28 | Per-source failure containment and native timeout | lifecycle.md:134 | yes | yes | `dirty_state_is_refused_or_restored` |
| B29 | Transaction context, rollback and uncertain commit | lifecycle.md:39 | yes | yes | `killed_admission_leaves_previous_epoch_and_retry_succeeds`, `fault_wire` |
| B30 | Checkpoint after repair | lifecycle.md:39 | yes | yes | a_failed_checkpoint_keeps_the_committed_write |
| B31 | Uncertain outcome after a lost acknowledgement | lifecycle.md:39 | yes | yes | `lost_acknowledgement_resubmits_converge`; lost_acknowledgement_resubmits_converge, includes maintain apply |
| B32 | Missing source on rescan | lifecycle.md:134 | no | yes | `a_deleted_source_is_kept_and_reported`; search hits for a deleted source are not marked differently |
| B33 | Accepted-finding reconciliation across source versions | lifecycle.md:130 | yes | yes | `findings_rebind_only_to_an_exact_unique_unit`, `findings_never_follow_changed_bytes_or_a_changed_block` |
| B34 | Pruning obsolete inactive projections | lifecycle.md:134 | no | yes | `changed_and_returning_versions_stay_clean` |
| B35 | Accepted-knowledge validation: category, evidence quote, version, subject/target, duplicate, freeze | lifecycle.md:56 | yes | yes | `accepted_knowledge_refusals_write_nothing`, `replay_accepts_every_record_writer` |
| B36 | Deterministic enrichment integrity and bounded batches | lifecycle.md:100 | yes | yes | `replay_accepts_and_preserves_enrichment` |
| B37 | Vector/profile derived access publication | lifecycle.md:81 | yes | yes | oracle.py; frozen refresh in accepted_knowledge_refusals_write_nothing |
| B38 | Resets: explicit confirmation, staged rebuild, atomic, retain discoveries | requirements.md UKC-11 | yes | yes | `replay_accepts_every_record_writer` |
| B39 | Interrupted multi-step rebuild and database replacement | requirements.md UKC-11 | yes | yes | `replay_accepts_every_record_writer` |
| B40 | OKF asset import | requirements.md UKC-03, UKC-11 | yes | partial | `import_refusals_write_nothing`, `import_refuses_spans_and_evidence_the_bundle_contradicts`; oversize parser record now rebuilt from the original (a_record_too_large_to_export_is_rebuilt_from_the_original); NOT practical at that size: 150k positions, about 40 s per new part of 50 and 21 min to send a stored part again. A 4,654-position one-run export was killed earlier, not retested. Python put the whole parser record in every asset (jitk_ladybug.py:2177), so it could not do this size either |
| B41 | Native edge payload writes and relation receipts | lifecycle.md:112 | yes | yes | maintain tests in maintain.rs |
| B42 | Resolve, verify and identity refusals | identity.md:20 | yes | yes | `dirty_state_is_refused_or_restored` |
| B43 | Project routing, authorization and service guards | mcp-operational-checklist.md MCP-05 | yes | yes | a_call_for_another_project_is_refused; no per-source admission authorization, judged not required |
| B44 | Database creation, registration and naming governance | none found | n/a | n/a | `roots_and_copies_are_refused`; administration outside the writer |
| B45 | Interrupted intake ownership / resume of the same scope | lifecycle.md:39 | yes | yes | `killed_admission_leaves_previous_epoch_and_retry_succeeds` |
| B46 | Resonance state governance (retrieval ranking) | docs/resonance.md:29 | no | yes | resonance_reset_clears_learned_use_and_nothing_else; Python could order identical histories differently |
| B47 | Store's own files are never sources | none found | n/a | n/a | `own_files_and_replaced_database`; Rust only; kept |

**Checks for Addendum 14** (final code): suite 79 passed, 0 failed, 11 ignored; lost acknowledgement, fault wire, live HTTPS page, self-refreshing owner and database copy each run and passed; the large-record restore run separately and passed in 1,548 s; Python comparison 0 mismatches over 12,383 positions; conformance runner 330 checks, 0 failed; clippy same as `main`; rust-analyzer, ruff and ty clean.

## Addendum 15 (2026-12-24): one read-only Rust server, ported features, amended SDF

Outcome: PARTIAL. PR 30 stays NO-GO.

### Running now
One Rust owner on `jitk-knowledge`, read only, reaching the other managed domains. The Tailscale
`/jitk-rust` route points at it. Python and the old read build are no longer running.

### Amended SDF (2b03967 to 4ff7d74), changed rules only
| Rule | Rust | Verdict |
|---|---|---|
| Source inventory (`export_sources`) replaces `export_okf`/`import_okf` | exposed; export/import removed | met (tests, conformance) |
| Selected lines admitted by ordinary scan | `selected_inventory_lines_are_readmitted_by_ordinary_scan` | met |
| OKF is a representation rule (UKC-03) | `get` `options.okf` | met as exposed; not re-audited field by field |
| Rebuild from originals and independently durable accepted discoveries (UKC-11) | accepted discoveries live only in the database | **not met** |
| Routine engineering hygiene | clippy warnings remain in `admit.rs` and others | not met |

The spec pin now names 4ff7d74. It records what was reviewed, not full conformance.
The Python writer was not re-judged against these amended rules.

### Ported from `fix/rust-kp-read-mcp`
| Feature | Disposition |
|---|---|
| `logging_*` diagnostics | kept; read only: this crate's events, no free-form filter tool |
| Non-blocking status audit, queued maintenance, status polling | kept |
| Bounded fused continuation | kept |
| Recorded locators and original verification in retrieval | kept |
| Accepted findings in profile input (Python `knowledge_input`) | kept |
| `mcp-read`, `shared-read-service` | superseded by `JITK_READ_ONLY` |
| Universal Access (`jitk-access`, `opendal`) | **not ported**: needs a library download |

### What the Python inventory set aside
`python-writer-inventory.jsonl` marks 207 of 6,940 entries `out_of_scope`, so they were never compared:
106 not reached from a writing or governance root, 56 search and retrieval, 22 install and service,
10 `diagnostics.py`, 7 skill and guidance text, 6 model provisioning. The checklist is therefore
complete for the writer only. `diagnostics.py` is a standalone MCP client; run unchanged it reached
the Rust owner (connection and native query ok). It was not ported.

### Checks run
- `cargo test --release --locked`: all pass except the spec pin before re-pinning; rerun recorded below.
- Conformance (`conformance/reports/ladybug-rust/2026-12-24-73077c0.json`): fox 30, woburn 103,
  unicode-link 197 checks, 0 failed.
- Live, through the public route: 22 tools listed, search returns hits, no key 401, wrong binding 409.
- Logging: events recorded and cleared; neither bearer token appeared in the log.

### Known limits
- Only 31,529 positions have n-gram vectors; about 6.3 million are pending. A read-only server does not build them.
- Hybrid search returned "buffer pool is full" before the port and succeeded once after it; cause not established.
- Not tried from ChatGPT itself. Clippy not clean. 10 ignored tests not run.

After re-pinning: `cargo test --release --locked` 76 passed, 0 failed, 10 ignored. `diagnostics.py` is at `research/ladybug/diagnostics.py`.

## MVP breadcrumb — executed evidence

Run [51716200976](https://github.com/l00p3rl00p/barely-passable-ai-stuff/actions/runs/51716200976), job 159871739053, commit 40db69d74b9fa7e29cb543be9691ce417b5601b3: PASS. Real Docling Markdown input, native Ladybug transaction and digest readback, real Touch 0 writer and database readback of two active KP identities linked to the native observation. One test passed, 86 filtered out. Test 0.31 s; compile 2m13s; tracing parse busy 1.37 ms and KP write busy 21.2 ms. Existing tracing subscriber supplied diagnostic and temporal execution evidence; no separate instrumentation system. Cache saved successfully. One unused documentation comment warning.

Lessons: use a known attribute through real production boundaries, simulate only the input when needed, fix the first broken boundary and repeat. Reuse native libraries; remove historical parity tests only when they do not protect a required outcome. Do not confuse a passing compatibility validation with actual delivery. The test calls the real stage functions directly, not the public ingestion/retrieval interface. OKF construction/validation is exercised but serialized output is not demonstrated as the delivered representation. Individual position fields, public retrieval, five-source cleanliness and deployment remain unverified. No release gate is closed by this isolated pass. No production database was changed.
