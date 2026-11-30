# Ladybug JITK: fixing the errors at 8241cbf (round 2)

## Outcome: PARTIAL

> **CORRECTION after independent red team (REDTEAM.md), same day.** The text below is kept for traceability. Superseded parts are marked **[SUPERSEDED]**.
>
> **1. Fix 1 as first written was wrong.** It used strict UTF-8 decoding, which blanked lexical text for *valid text files* containing a few non-UTF-8 bytes. Its replacement is **fix 1b**, `fix1b-binary-by-extractor-kind.patch`. Fix 1b withholds lexical text only when the settled extractor's own output kinds mark the bytes as non-text: a source has text only if some output row is `tree_sitter`, `markdown`, `text` or `rendered_dom` (from the shared `payload.rs` `kind()`). Images, PDF, Office and unsupported outputs get `''`. Text sources keep the unchanged lenient decode. Measured on c0361a2 [M]:
>    - **Two real Latin-1 files** (`sorttable.js` from llvm scan-build, `rl-fgets.c` from readline):
>      - 6,287 records and 6,285 edges, **0 differing records**, edge digest equal vs base;
>      - database 7,307,264 = 7,307,264 bytes;
>      - lexical counts identical to base: `makeSortable` 21, `reverse` 68, `innerText` 80, `fgets` 1633.
>    - **Docs corpus:** 82,337,792 → **42,827,776** bytes (−48%). Only the 2 PNG source rows differ; 38,090 edges, digest equal.
>    - **Tests on c0361a2 + `recommended-v2-f-1b-e.patch`:** unittest **25/25 OK**; `test_bulk` PASS; `test_grouping` PASS.
>    - **New recommended set: `recommended-v2-f-1b-e.patch`.** It applies cleanly to c0361a2. `recommended-f-1-e.patch` and `fix1-…patch` are **[SUPERSEDED — do not apply]**.
>
> **2. E1 mechanism corrected (probe re-run).** Short SETs on *other* rows after a long value was COPYed do **not** amplify: 1.54 and 1.61 MB over two runs (`copy_full_then_short_sets_nodelete`). Amplification happens when the **long value itself is written**:
>    - SET of the long value: `set_one_tx` 5.1 / 7.9 / 91.9 / 107.9 MB; `set_per_batch` 35.5 / 60.1 / 69.7 MB;
>    - DELETE-all followed by re-COPY: `copy_full_then_short_sets` 83–101 MB;
>    - for comparison, about 1.5 MB when the value is written once by COPY.
>    - Run-to-run variance is very large: the same `set_one_tx` gave anywhere from 5 MB to 108 MB.
>    - The earlier "later short writes on other rows" description and lesson 2 are **[SUPERSEDED]**. Do not file E1 upstream with that description.
>
> **3. New mandatory failure F-R1 (from the reviewer; not fixed).** For a source that is not valid UTF-8, `admit_pending` skips the byte→character map. So `char_span` is None, and **every child unit stores its own overlapping copy of its text** in `JItem.lexical`.
>    - Reviewer measurement: `sorttable.js` holds 212,018 characters across 4,653 child rows for a 17,519-byte file (12×). With the first fix 1 it was 8.7×. With fix 1b it is unchanged from base (12×), because base behaviour is preserved.
>    - Requirement: scanner-emitter-checklist §5 / OR-02 ("per-span copied text").
>    - Responsible component: the KP writer, `jitk_ladybug.py` `admit_pending` (charmap built only for `raw.isascii()` or strict-UTF-8 sources) and `compact_record.pack`.
>    - Smallest correction (proposal): build the byte→character map over the lenient (U+FFFD) decode the source row already stores, so child units use character references.
>    - Not implemented: span boundaries inside invalid byte sequences need care and a regression test. Not trivial and safe in the time available.
>    - **Mandatory failure → NO-GO.**

**What is fixed:**
- The main storage regression on the official docs corpus, by fix 1: 82,378,752 → 42,827,776 bytes, −48%. It is now below the 3db7648 baseline.
- The build pin, by fix f.
- The silent MCP extractor failure, by fix e.

**What is not fixed:**
- DSH still fails at the default 1 GiB buffer pool. It completes only with `JITK_LADYBUG_BUFFER_MB=2048`.
- Ladybug 0.23.1 has an engine defect that amplifies writes when a column holds a very long string. Inside the current layout it is only mitigated. A durable fix needs a layout decision from the owner.
- No physical reclamation exists.
- Lexical search usefulness is poor at scale.
- **Owner single-sentence experiment (section 0): one mandatory conformance finding, F-A.** For Markdown, the KP writer copies the source text into `JItem.lexical` even though the stored parser observation already holds it. Not corrected: the smallest correction changes how lexical access works and needs owner authorization.

**Acceptance remains NO-GO.** OR-07 (size and lifecycle) is still **Fail**: the exact DSH corpus fails at the default buffer pool, and reclamation is unproven. The 2 GiB setting is a workaround, not a fix for claim d. A failed requirement stays failed.

**[SUPERSEDED: use `recommended-v2-f-1b-e.patch`; see CORRECTION]** **Recommended set:** `recommended-f-1-e.patch` (fix f + fix 1 + fix e only; fix 2 excluded). On exactly that tree (8241cbf + the patch): unittest **24/24 OK** (33.8 s), `test_bulk` PASS, `test_grouping` PASS [M].

**Commits used:**
- Section 1 claim measurements: base 8241cbf (with 3db7648 as the earlier baseline).
- Section 0 fox experiment, section 0 scale series and the final test runs: **c0361a2** (current branch head) and c0361a2 + `recommended-f-1-e.patch`.
- `recommended-f-1-e.patch` and the fix-2 proposal both apply cleanly to c0361a2 (`git apply --check`).
- Tests at c0361a2: pristine **25/25 OK**; with the recommended patch **25/25 OK**. `test_bulk` and `test_grouping` PASS on both [M].
- The c0361a2 authenticated loopback transport was not exercised, and no token was read or printed.

Nothing was committed or pushed. Only the scratch worktree `<repo>/../worktrees/ladybug-fix-8241cbf` (detached at 8241cbf) was edited.

**Labels:** **[M]** = measured here on real data. **[I]** = inferred, not proven.

**Environment:**
- macOS arm64, 8 CPU, 24 GiB RAM.
- Python 3.12.16 in a scratch venv with the exact `requirements.txt` pins (`ladybug==0.23.1`, which is also the newest version on PyPI).
- `numpy` added to the scratch venv only, because `test_algorithms` needs it (see note N1).
- The universal extractor was built by the repository's own `build.sh` from `git archive 619967b` (unmodified upstream sources).
- Scratch HOME. The user's `~/.local/share/jitk-ladybug`, MCP configs and OmniGraph were not touched.

---

## 0. Owner single-sentence conformance experiment (OWNER-CONFORMANCE-EXPERIMENT.md), commit c0361a2

**Harness:** `scripts/fox_experiment.py`. It uses the existing component methods at their own boundaries:
- extractor: `extract`;
- emitter: `Kit.store_observations`;
- KP writer: `Kit.admit_pending` + `finalize_scan`. Its internal `store_observations` call is skipped only because the emitter stage had already run it; the normal scan calls it once.
- `enrich_deterministic`, `enrich`, `scan`, `rescan`, `reset_*`.

No mock and no hand-built rows. Isolated scratch database. The fixture is the exact owner text `The quick brown fox jumped over the lazy dog` as `fox.md` (44 bytes).

At every stage the harness records:
- native CONTAINS occurrences of the sentence, `brown fox` and the finding text, in **every STRING column of every table**;
- identity counts, transactions, statements and time;
- native allocation: `disk_size_info`, file and WAL bytes.

Raw output: scratch `m/fox-c0361a2.jsonl`. It is reproducible with the script.

| Stage | Identities (kind/touch/active) | Where the sentence exists (logical) | Tx | Allocation: file / WAL / free |
|---|---|---|---:|---|
| 0 empty | 0 | — | 0 | 4,096 / 6,068 / 0 |
| 1 extractor | — (3 native rows: Start, Text, End; **457 serialized bytes**, matches the owner) | (not in DB) | 0 | unchanged |
| 2 emitter | 4 reserved (source + 3 events), touch NULL, inactive; **0 published**; native roundtrip exact | `JNative.payload` ×1 | 1 | 245,760 / 0 / 0 |
| 3 KP writer | **same 4 IDs**, touch 0, active; verify 0 issues | `JNative.payload` ×1 **and `JItem.lexical` (source row) ×1 (44 chars)** | 1 | 540,672 / 0 / 16,384 |
| 4 deterministic enrichment | Text event touch 1 + vector | unchanged (vector in native `vec` only) | 1 | 540,672 / 10,482 / 16,384 |
| 5 accepted enrichment | same ID, touch 2, +1 evidence edge | + finding text once in `JItem.record` (with evidence quote `brown fox`, a reference) | 1 | 540,672 / 21,388 / 16,384 |
| 6 repeat scan + both enrichments | unchanged; 0 transactions; `unchanged` / `unchanged` | unchanged | 0 | unchanged |
| 7a rescan unchanged | unchanged | unchanged | 1 | unchanged |
| 7b source modified (`dog`→`cat`), rescan | 4 new versioned IDs, old pruned; finding moved to `JRetainedFinding` (not duplicated); `unresolved_discovery_evidence` | `JItem.lexical` ×1, `JNative.payload` ×1, `JRetainedFinding` ×1 | 5 | **3,219,456** / 11,061 / 1,380,352 |
| 7c reset_knowledge | 4 IDs rebuilt; finding still unresolved (retained) | same | 5 | file 3,219,456; engine `file_total` 974,848 |
| 7d reset_enrichment | no-op (touch already 0) | same | 0 | same |
| 7e reset_all | 0 items; retained finding kept | `JRetainedFinding` only | 1 | same |
| 7f scan after reset_all | 4 IDs, touch 0 | same as 7c | 2 | 3,219,456 / 0 / 196,608 |

- No auxiliary `.json`/`.jsonl`/`.xml`/`.csv` file was created in the database directory [M].
- The recommended tree gives **identical** logical results at every stage and identical allocations [M] (`m/fox-recc.jsonl`). Fix 1 does not touch valid UTF-8.
- The owner's earlier stage figures (1,871,872 bytes after deterministic enrichment, 3,026,944 bytes after accepted enrichment) were **not reproduced** at c0361a2. Here those changes sit uncheckpointed in the WAL (10–21 KB) and the file stays at 540,672. The measurement point differs.

**How the owner guidance was used (later clarified as guidance, not line-by-line mandatory; the SDF rules still bind):**
- Adopted: the single-sentence duplication check, the findings fields, and allocation vs duplication.
- Ran anyway: the 1/10/100 scale series and the lifecycle row (they were already done before the clarification).
- Not tried: the extra lifecycle matrices on large corpora; an independent second reviewer run.
- Not adopted: implementing F-A's correction. It would change lexical retrieval for every format and could regress search (Tree-sitter text is reachable only through the source-level text). F-A stays an **SDF OR-02 finding**, and acceptance stays NO-GO on it until the owner rules.

### Findings (owner section 5 fields)

| ID | SDF requirement | Component and location | Input | Actual output | Required output | Measured effect | Smallest correction | Status |
|---|---|---|---|---|---|---|---|---|
| **F-A** | scanner-emitter-checklist §5 OR-02 ("no repeated native payload/lexical text"); owner invariant: source information must not be copied into KP properties/search fields | **KP writer**: `jitk_ladybug.py` `make_records` (source unit `lex`, ~l.216) → `admit_pending` (`char_span` is None for `kind=='source'`, ~l.338) → `compact_record.pack` (`lexical=` stored) | `fox.md`, 44 B | The source sentence is stored twice: parser `Text` event in `JNative.payload`, plus source-row `JItem.lexical` | One representation (the native observation). Lexical access by reference. | Fox: 44 duplicated chars. Docs: 856,911 B source lexical vs 771,441 B identical literal text inside native Markdown events (about 90% overlap, about 2% of the file) [M] | In the KP writer, do not store source-level lexical when the native observation already carries the literal text (Markdown `Text`/`Code`/`Html`); retrieval reads those literals natively (JSON extension). Keep source-level text only where the parser supplies spans without text (for example Tree-sitter), because there it is the only in-database copy, not a duplicate. | **FAIL, mandatory → NO-GO.** Not implemented: it changes the lexical-access path (retrieval semantics) and needs owner authorization. |
| F-B | OR-07 (size/lifecycle; separate allocation from duplication) | Native engine (Ladybug rel-table CSR and checkpoint), triggered by the maintainer's rescan of a changed source | `dog`→`cat` rescan | File 540,672 → 3,219,456; `JEdge` 311,296 → 1,310,720 B for **3 edges**; free 1.38 MB. Logical counts unchanged (4 items, 1 observation). After reset the engine accounts 974,848 B but the OS file stays 3.2 MB. | No logical growth (met) | +2.68 MB of native allocation for a 4-record change; no truncation | None in JITK. Native allocation, not duplication. Physical shrink needs P1 (OR-09 approval). | Native; reported, not a JITK failure. |
| F-C | OR-07 | Native per-source/per-batch allocation (emitter and writer transaction each, plus link) | 100 byte-identical fox files (4,400 B) | 7,577,600 B (about 19 KB per 4-record source); repeated content is not deduplicated | — | 1,722× input on tiny sources; 1→10→100 copies: 0.54 → 1.22 → 7.58 MB [M] | None proposed (native allocation dominates; no logical duplication found by the occurrence scan) | Reported. |
| F-D | UKC-10; owner §7 ("valid retained enrichment preserved or correctly rebound; incompatible identified") | Maintainer: `lifecycle_resolver` / `reconcile_lifecycle` | The finding's quote `brown fox` is still present, at the same structural position, after `dog`→`cat` | Finding retained (JRetainedFinding), marked unresolved, not rebound | Either rebound (quote and structure unchanged) or identified as incompatible: **the owner must decide which applies** | Finding not reattached; touch reset to 0 | None until the owner rules. The kit treats any span-hash change as incompatible. | Open question for the owner, not a confirmed failure. |
| F-E | Emitter/writer must not invent information | KP writer `make_records` (U+FFFD decoding of binary) | PNG source | 321,653-char invented "text" | No lexical text for binary | See claim a | **Fix 1** (done) | **Fixed.** |

### Scale series (owner section 8), commit c0361a2, base → recommended, fresh database each [M]

| Fixture | Files | Input B | Records | Base bytes | Recommended bytes | Scan s (base/rec) | Max RSS MB (base/rec) |
|---|---:|---:|---:|---:|---:|---|---|
| repeated fox | 1 | 44 | 4 | 540,672 | 540,672 | 0.16 / 0.14 | 176 / 176 |
| repeated fox | 10 | 440 | 40 | 1,220,608 | 1,220,608 | 0.54 / 0.41 | 180 / 180 |
| repeated fox | 100 | 4,400 | 400 | 7,577,600 | 7,577,600 | 4.24 / 4.20 | 463 / 464 |
| distinct docs (first N sorted) | 1 | 5,844 | 174 | 2,093,056 | 2,093,056 | 0.18 / 0.19 | 192 / 192 |
| distinct docs | 10 | 57,263 | 2,055 | 5,136,384 | 5,136,384 | 0.78 / 0.71 | 248 / 246 |
| distinct docs | 100 | 782,304 | 21,261 | 66,162,688 | **26,378,240** | 7.82 / 7.54 | 726 / 693 |
| real corpus (docs) | 156 | 1,221,341 | 38,246 | 82,456,576 | **42,946,560** | 13.17 / 12.96 | 986 / 964 |
| DSH real corpus | 194 | 2,560,079 | 621,166 | fails at 1 GiB; 686 MB at 2 GiB (8241cbf) | fails at 1 GiB; 682 MB at 2 GiB | — | — |

- The first PNG enters the sorted docs set between 10 and 100 files. That is exactly where base and recommended diverge.
- Larger-than-real workloads (for example 50 GB) were **not established**.

## 1. Matrix: claim → confirmed? → root cause → fix → before/after → patch → owner approval

| Claim | Confirmed at 8241cbf? | Root cause | Fix | Before → after | Patch | Owner approval? |
|---|---|---|---|---|---|---|
| **a** Docs corpus DB grew 53.19 → 82.48 MB | **Yes, as growth** [M]: 3db7648 = 59,535,360; 8241cbf = 82,378,752 (+38.4% on the same 156 files). My 3db7648 number is not the implementer's 53.19 MB, which came from an earlier commit. | All of the growth is `JItem.lexical_data`: 16.96 → 40.58 MB, holding only **1.13 MB of logical text** [M]. Two causes. (1) Binary sources (two PNGs) were decoded with `errors='replace'`, so `running-example.png` became a 321,653-character "lexical" value of U+FFFD garbage [M]. (2) **Engine defect E1** in Ladybug 0.23.1 **[mechanism SUPERSEDED; see CORRECTION item 2]**: once a column chunk holds a string longer than about 256 KB, later native writes to that column amplify it. Ten later SETs of short strings on *other* rows took `lexical_data` from 0.94 MB to 101.8 MB [M] (`probe_string_update.py`, mode `copy_full_then_short_sets`, real docs text, no JITK code). The threshold sits between 200 K and 260 K characters [M]. 8241cbf made it worse by moving whole-source text into one per-source value (by design, which removed the per-unit copies). | **[SUPERSEDED by fix 1b; this version blanks valid text with stray bytes]** **Fix 1:** lexical text only for valid UTF-8 spans; an undecodable span gets `''`, the same as the existing `opaque` handling. This matches the documented rule "Valid UTF-8 source text has one source-level lexical value". | Docs: 82,378,752 → **42,827,776** (−48.0%); lexical_data 40.58 → 1.07 MB. A repeat run gave 82,337,792 → 42,827,776, so the result is repeatable. Scan 13.8 → 12.9 s; max RSS 818 → 653 MB. SDF (32 files, no binary): 25,112,576 → 25,112,576 (no change, as expected). DSH (2 GiB pool): base 685.9 / 686.1 MB over two runs; with fix 1, 663.5 and 682.1 MB. **No real effect on DSH**: run-to-run variation is about 3%. Fix 1 changed **no** DSH lexical or name value: the source-row lexical sizes, the 197 non-null lexical values, 2,526,923 lexical chars and 8,387 names are identical [M]. DSH has no binary sources. | `fix1-no-replacement-decoded-binary-lexical.patch` | Small value change. Exactly **2 records** (the PNG source rows) change `values.lexical` and their author/logical hashes. All other 38,244 records and all 38,090 edges are identical [M]. Owner should confirm that `''` (not `null`) is the right "no text" value. |
| (a, SDF half) SDF 42.09 → 40.16 MB | **Not reproduced.** The implementer's 55-file / 581,849-byte corpus definition was not found. My d976840 SDF set is 32 files / 277,017 bytes. | — | — | Not comparable | — | — |
| **b** Reset + reconstruct grows the file; no physical reclamation | **Yes** [M]. Single-source `reset_knowledge` on `cypher/query-clauses/match.md`, three times: 8241cbf 82.38 → 87.25 → 91.59 → 91.59 MB; fix 1 42.83 → 47.30 → 51.64 → 51.64 MB. Growth equals new free pages (+4.1 to 4.5 MB each). On the third reset, free pages were **reused** (no growth). Health ok, 0 issues afterwards. | Ladybug keeps freed pages in its free-space map and never truncates the file. JITK self-use (#4) shows the docs have no vacuum, shrink or reclaim; grep confirms. | None in code. Free-page reuse is native and it works (it plateaus). The only documented compaction is `EXPORT DATABASE` / `IMPORT DATABASE`, which writes flat files. Under SDF OR-09 that is an auxiliary persisted payload, so it is **proposal P1** only. | Growth is bounded by reuse in this test of 3 resets [M]. Long-run bound not tested. | — | P1 needs explicit OR-09 authorization. |
| **c** Large free-page share right after a fresh scan | **Yes** [M]. Docs: 8241cbf 5.7%, fix 1 11.7% (5.03 MB of 42.8). | Each 16-source batch commits and checkpoints, and checkpoint rewrites chunks out of place. One single-transaction scan (variant C) left about 0 free pages [M] but needs whole-corpus memory. An explicit CHECKPOINT after every batch (variant B) changed nothing [M]. | None recommended. Bigger batches trade free pages for peak memory, which is the opposite of what claim d needs. | — | — | — |
| **d** DSH killed (exit 137); no complete receipt | **Yes, as failure** [M]. The exact DSH manifest (194 files, 2,560,079 B, checksums equal) fails at the default pool with the native `Buffer manager exception: Unable to allocate memory! The buffer pool is full` in the writer's JEdge COPY, after 64–77 sources. Max RSS 2.45 GB, peak footprint 3.5 GB. On the implementer's 10 GB Linux box, exit 137 (OOM kill) is a consistent outcome but is [I]. Native `spill_to_disk` was **True** in the kit's database [M], and the run still failed in that COPY: native spill did not cover this path. | One minified/bundled file, `plugins/dsh-telemetry-seams/lib/client.js` (681,895 B), expands to **219,242 native units** [M]. Per-source Python materialization peaks at 2.5 GB on that file alone [M] (`phase_memory.py`): extractor JSON → 607 MiB, store_observations → 1.1 GiB, make_records → 1.56 GiB, writer transaction → 2.5 GiB. Its uncommitted writer transaction exhausts a 1 GiB buffer pool once the database already holds about 77 sources. | **Not fixed in code.** Tried and failed [M]: (i) isolating large sources in their own batch; (ii) the native default `checkpoint_threshold` of 16 MB. Both still exhaust a 1 GiB pool. **Workaround** (existing config knob, no code): `JITK_LADYBUG_BUFFER_MB=2048`; with it 8241cbf completes (194/194, 621,166 records, 98 s). The real fix is **proposal P2**: stream the writer per source in record-bounded native transactions (inactive writes, then one activation transaction), instead of materializing every record. | With 2 GiB: 8241cbf 685.9 MB, 98 s, max RSS 2.82 GB → fix 1 + fix 2: **481.5 MB** (−30%), 100 s, max RSS 2.74 GB. At 1 GiB, every variant still fails. | — (P2 not built) | P2 changes the writer's transaction shape: needs owner review. |
| **e** MCP needs `JITK_LADYBUG_EXTRACTOR` (or the binary on PATH), else returns partial | **Yes** [M]. Real stdio MCP in admin mode without the variable: scan `partial`, code `incomplete_native_payload`, `[Errno 2] No such file or directory: 'jitk-ladybug-native-adapter'`. With the variable: `completed`. | MCP stdio servers do not inherit the shell environment, and the documented host config had no `env`. The error code is misleading. | **Fix e:** a named per-source error `universal_extractor_unavailable: set JITK_LADYBUG_EXTRACTOR (MCP: server env)…`, plus an `env` entry and a warning in the documented MCP config in IMPLEMENTATION.md. No fallback. | Measured on the recommended tree via real MCP [M]. The envelope is still `partial` with code `incomplete_native_payload` (the seam's generic partial mapping, **unchanged**). Only the per-source failure message changes, from `[Errno 2] … 'jitk-ladybug-native-adapter'` to the named cause. Changing the envelope code would be a seam change: not done. | `fix-e-extractor-unavailable-and-mcp-env.patch` | No (diagnostic and docs only). The installed user MCP config was **not** changed. |
| **f** build.sh expects the wrong extract.rs blob | **Yes** [M]. At 619967b the real blob is `7925639…`. build.sh expects `14ad5ae…`, which equals that file plus one trailing newline. The unpatched build.sh refuses its own pin (`Upstream shared source mismatch`, exit 1). | The expected hash was taken from a locally modified copy. | **Fix f:** expect `7925639856be51dd543283cb78f59767d2b4d15b`. The pinned upstream is unchanged. | Refuses → builds (`cargo build --locked`, 60 s) from unmodified `git archive 619967b` | `fix-f-build-sh-pinned-blob.patch` | No (restores the stated pin). |
| **g** Tree-sitter `native_id` makes identical scans differ | **Yes** [M]. The same 262-node TS file through the extractor three times gives three different raw SHA-256 values. With `native_id` removed, the hashes are equal. | `native_id` is `Node::id()` (a process memory address), emitted by the **shared** serializer `jitk/rust-scanner/omnigraph-writer/src/payload.rs:68`. The kit already excludes it from author hashes (`stable_unit`). | No Ladybug change: the emitter must store complete supplied native output (SDF section 5, via JITK self-use #17). Comparisons must use `stable_unit` (as `record_diff.py` does). **Proposal P4 (upstream, shared component):** omit or explicitly label process-local `native_id` in the shared serializer. Not done, because that component is settled and shared. | — | — | Yes (shared component). |
| **h** Overlapping source-level lexical text is still duplicated | **Yes** [M]. Docs (fix 1): source-level lexical 856,911 B; literal text inside the stored native Markdown observation 771,441 B, about 90% overlap. That is about 2% of the 42.8 MB file. | By design. The writer needs searchable text, and the emitter keeps full parser output. | Not fixed (low value; architectural). **Proposal P5:** query lexical text from the native observation's literal fields via the native JSON extension, instead of a second column. This is a layout/architecture change for owner review. | — | — | Yes. |
| **i** gitleaks "leaks found: 1" | **Identified, false positive** [M]. gitleaks 8.30.1 run with `--redact` on `git archive 8241cbf`. Inside `research/ladybug`: one finding, rule `generic-api-key`, file `comparison-evidence/blind-evaluation.json` line 227, field `key_sha256`. The value is a 64-hex SHA-256 that **equals sha256 of the committed `blind-key-sealed.json`** and is already published in REAL-CORPUS-TEST.md. Not a secret. | Entropy rule on a digest. | Owner may add that fingerprint to `.gitleaksignore` (not done). Other repository files need a secret-scan review privately. | — | — | Owner decision. |

### Fix 2 (proposal, mixed result, owner review)

`fix2-long-text-row-native-copy.PROPOSAL.patch`: a writer row whose lexical text is 64 K characters or longer is written by `DELETE` of its untouched, inactive, edge-free reservation, then a `COPY` of the full row under the same primary key, in the same writer transaction. A plain `DELETE` fails closed if edges exist.

**Measured:**

| Corpus | Base | With fix 2 | Change |
|---|---:|---:|---:|
| DSH, 2 GiB pool, alone | 685.9 MB | 514.5 MB | −25% |
| DSH, 2 GiB pool, with fix 1 | 685.9 MB | 481.5 MB | −30% |
| client.js alone | 324.3 MB | 151.9 MB | −53% |
| Docs, alone (PNG still present) | 82.4 MB | 91.3 MB | **worse** (+11%) |
| Docs, with fix 1 | 42.83 MB | 42.90 MB | inert |

A stronger variant, where every lexical row is COPYed and lexical is never SET, made docs **201 MB** [M]. COPY into a node group that already holds a long string is also amplified (defect E1).

**Recommendation:** treat it as a mitigation only, behind fix 1. It changes the writer's in-place SET (OR-02 says "the writer maps onto the same identity"; the primary key and identity are preserved, the physical row is not). It needs the owner's explicit yes.

**Durable direction, proposal P3:** do not keep source-level text larger than about 200 K characters as one value in a column that later batches write. Keep it in lossless fragments that belong to the same identity, as `JNativeChunk` already does. This is a layout change for owner review. Also file E1 upstream with LadybugDB, with `probe_string_update.py` as the repro.

### Notes
- **N1:** `research/ladybug/requirements.txt` does not list `numpy`, but `test_algorithms` imports the settled core, which needs it (`knowledge-positions/pyproject.toml` lists it). Without it, `test_algorithms` errors on both base and fixed code.
- **N2:** no `--admin` or other privilege was used for queries. Admin mode was used only for scans and resets on scratch databases.

---

## 2. Tests (same scratch environment, real extractor; no PDFium library, so PDF parts as the suite handles them)

| Code | unittest (test_ladybug, test_lifecycle, test_mcp_seam, test_algorithms) | native-adapter/test_bulk.py | test_grouping.py |
|---|---|---|---|
| **Recommended: 8241cbf + `recommended-f-1-e.patch`** | **24/24 OK**, 33.8 s | PASS | PASS |
| 8241cbf (pristine export) | **24/24 OK**, 34.8 s | PASS | PASS |
| Worktree (fix f + 1 + 2 + e) | **24/24 OK**, 40.3 s | PASS | PASS |

The earlier run without numpy: 23 OK plus 1 import error on both (N1).

**Logical preservation** (`record_diff.py`, each database read through its *own* code's public `records()` and `unpack_edge`, with `native_id` excluded):

| Comparison | Records | Differing | Edges |
|---|---:|---:|---|
| Docs, 8241cbf vs fix 1 | 38,246 = 38,246 | 2 (the PNG source rows; fields `values` and `evolution` only) | 38,090, digest equal |
| SDF, 8241cbf vs fix 1 | 22,563 | 0 | digest equal |

DSH record-level diffs were **not** run (621 K records). DSH equality is not established.

## 3. Cross-check of the skill agent's claims (coordinator request)

| Claim | Result |
|---|---|
| 2 SDF documents admitted via the real MCP; 1,254 positions | **Not tried** (different corpus here). An MCP admin scan of the SDF `paper/README.md` admitted 108 positions [M]. |
| 15 consumer MCP tools | **Reproduced** [M]. 15 tools in consumer mode. |
| Count, lexical, exact source resolution | **Reproduced** [M] on docs, SDF and DSH (count). |
| Traversal (`neighbors`) and record verification (`verify`) | **Reproduced** [M] on docs: native `contains` edges with evidence; `valid: true`. |
| Resonance reinforcement | **Not tried.** |
| Incomplete-admission detection | **Not tried directly.** Related [M]: a scan without the extractor returned `partial`, not a false complete. |
| **15 vs 27** | The seam declares **27** schema'd operations (`mcp_seam.FIELDS`). Admin mode lists **28** tools: those 27 plus `native_observation`. Consumer mode hides the 13 `ADMIN` operations (scan, rescan, admit, enrich_deterministic, put_vector, upsert_relation, the four resets, rebuild, import_okf, resonance_reset), leaving **15**. |
| Usefulness on larger corpora | **Weak.** Clean re-run on the recommended DSH database, nothing else running: `status` 1 min 57 s; `search` "Gentle Mentor" (limit 5) **6 min 22 s**, all 5 hits from `BACKLOG.md` [M]. See JITK-SELF-USE-LOG findings 1–4 [M]. Lexical results cluster in one file, with no relevance or spread: 28 docs files contain "COPY FROM", and the 20-item list touched 3 of them. Hits carry no snippet. On DSH, `count` worked (654 for "Gentle Mentor"), but `search` (limit 5) **had not returned after 6 min 23 s** and was stopped. Two DSH scans were competing for CPU during part of that time, so the exact latency is unmeasured; "minutes, not seconds" is [M]. |

## 4. Not verified / unknown
- DSH at the default 1 GiB pool still fails. P2 (streaming writer) is not built. 50 GB scale is **not established**.
- The exact mechanism inside Ladybug for E1 (why later writes re-amplify a chunk holding a long string) is inferred from probes, not from engine source.
- Long-run bound of free-page reuse beyond 3 resets; physical shrink: none observed. EXPORT/IMPORT was not run (OR-09).
- The implementer's 53.19 MB docs baseline commit and 55-file SDF corpus were not located.
- The Barely Passable corpus was not run.
- Other repository files need a secret-scan review privately.
- The user's installed MCP was not verified (left alone by instruction).
- Vector search quality was not examined (touch-0 has no vectors).

## 5. Confidence
- **High (about 95%)** that fix 1 removes the docs regression without other logical change: measured size, record and edge diff, and test suite.
- **High** on fixes f and e, and on the diagnoses for b, c, d, g, h and i.
- **About 70%** on the E1 mechanism description: the repro is solid, the internal explanation is inferred.
- **Low** that DSH will run at default settings in production. It does not today.

**To get above 95% on the remaining items:**
1. The owner approves or rejects P2 (streaming writer) and P3 (fragmented long text).
2. Build and run P2 on DSH and Barely at 1 GiB.
3. Report E1 upstream and get engine confirmation.
4. Other repository files need a secret-scan review privately.

## 6. Files
- Patches, each applying cleanly to 8241cbf (`git apply --check` verified):
  - `fix-f-build-sh-pinned-blob.patch`
  - `fix1-no-replacement-decoded-binary-lexical.patch`
  - `fix-e-extractor-unavailable-and-mcp-env.patch`
  - `fix2-long-text-row-native-copy.PROPOSAL.patch`
  - `recommended-f-1-e.patch` (**the recommended set**; tested as a set)
  - `combined-f-1-2-e.patch` (includes the proposal fix 2; this is the worktree state)
- `scripts/` (reproduction; set `R2` to a scratch root holding `venv/`, `build/`, `home/`):
  - `scan_measure.sh`, `guarded_scan.sh`: fresh scan, `/usr/bin/time -l`, RSS and disk guard
  - `space_report.py`: `disk_size_info`, `fsm_info` and `storage_info` per column
  - `record_diff.py`: per-record logical diff through each code's own read path
  - `reset_measure.sh`
  - `phase_memory.py`: peak RSS per scan phase
  - `probe_string_update.py`: engine-only E1 repro on real docs text
  - `lexical_overlap.py`
  - `mcp_selfuse.py` plus `queries-*.json`: public MCP self-use
  - `storage_by_column.py` and `logical_digest.py`: round-1 tools, copied unchanged
- `JITK-SELF-USE-LOG.md`.
- Corpus provenance:
  - docs: `git clone https://github.com/LadybugDB/ladybug-docs` at db6b7c5
  - SDF: `git archive d976840 knowledge-positions/{SDF,contracts,core,conformance,paper}`
  - DSH: qdev-dsh-plugins 33a54dd, files from `manifest-dsh.json` with sha256 check


## 7. Lessons — PENDING INGESTION

These are written here only. Per instruction, nothing was written to any persistent or shared JITK/Q database. The owner or coordinator should ingest them through the existing JITK mechanism.

1. **Never decode binary as text, and never blank real text.** Decide "binary" from the settled extractor's output kinds, not from strict UTF-8 decoding (the first fix 1 regressed retrieval on Latin-1 code files; the reviewer caught it).
1a. *(original wording)* **Never decode binary as text.** `errors='replace'` turned a PNG into 321 K characters of invented "lexical" text. That violates "no invented information" and caused the 55% docs regression. *Location:* `jitk_ladybug.py` `make_records`. *Test:* `scripts/record_diff.py`, `scripts/space_report.py` on the docs corpus at db6b7c5.
2. **[SUPERSEDED: corrected mechanism in CORRECTION item 2]** **Ladybug 0.23.1 engine defect E1.** A STRING value longer than about 256 K characters in a column chunk makes later writes to that column (SET or COPY, even of short values on other rows) amplify by up to about 100×. Keep very long text out of frequently written columns. *Repro:* `scripts/probe_string_update.py <docs root> <scratch> copy_full_then_short_sets`. *Status:* not yet reported upstream.
3. **One bundled source can dominate memory.** One 682 KB minified JS file gives 219,242 Tree-sitter units and a 2.5 GB per-source peak, and the writer transaction exhausts a 1 GiB native buffer pool. Native `spill_to_disk` (true) does not cover it. A smaller `checkpoint_threshold` does not help. Per-source streaming (P2) is the real fix. *Test:* `scripts/phase_memory.py`, `scripts/guarded_scan.sh`.
4. **Separate allocation from duplication with an occurrence scan.** The fox harness checks every STRING column of every table for the source text. That check found F-A, and `disk_size_info` shows that the rescan growth (F-B) is native allocation, not duplication.
5. **MCP stdio does not inherit the environment.** The documented host config must carry `env.JITK_LADYBUG_EXTRACTOR` (fix e).
6. **Pins must hash the pristine upstream blob,** not a locally edited copy (fix f).
7. **Lexical retrieval** returns the first N rows in source order, with no relevance and no spread across sources, and takes minutes on 621 K records. A retrieval-layer proposal is in JITK-SELF-USE-LOG.
