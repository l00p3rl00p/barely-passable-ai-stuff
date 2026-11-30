# Red-team of round-2 LadybugDB JITK fixes (independent, 2026-11-30)

## Verdict: PARTIAL — recommended-f-1-e.patch is NOT acceptable as-is

- **Fix f:** accept. **Fix e:** accept.
- **Fix 1: reject as written.** It blanks lexical text for valid text files that contain even one non-UTF-8 byte. It is not limited to binary, and retrieval is lost (measured below).
- **E1 "engine defect":** the probe reproduces, but its stated trigger is wrong. Short SETs on other rows do **not** amplify. A long string that is SET, or re-COPYed after DELETE, does.
- **F-A:** correctly a mandatory OR-02 failure.
- **One more mandatory OR-02/§5 violation is unreported:** per-span copied text on non-UTF-8 sources (details below).
- **Acceptance stays NO-GO.**

Scope: code c0361a2 (origin/ladybug-sdf-1.2.0-conformance) with and without `recommended-f-1-e.patch`.
- Worktree: `<repo>/../worktrees/ladybug-redteam-c0361a2` (patch applied, uncommitted).
- Scratch: `<scratch>/rt-c0361a2` (own HOME, own extractor build, db/, m/).
- Reused read-only: the prior agent's scratch venv (ladybug 0.23.1, pyarrow 26.0.1, numpy) and its docs clone at db6b7c5.
- Nothing was installed, committed or pushed. No user database, MCP config or OmniGraph was touched.

## Claim matrix

| # | Claim (FIXES.md) | Result | Evidence (measured here) |
|---|---|---|---|
| 1 | Patch reuses the pinned upstream extractor 619967b; corrected extract.rs blob is `7925639…` | **reproduced** | `git rev-parse 619967b:extractor-review/extract.rs` = 7925639856be…; with a trailing newline added, the hash = 14ad5ae… (the old pin). The other 3 pins match 619967b. On a fresh `git archive 619967b`: unpatched build.sh refuses (`Upstream shared source mismatch`); patched build.sh builds (`cargo --locked`, 1m10s). |
| 1b | No substituted/duplicated component, no new persistent store; ladybug 0.23.1 | **reproduced** | The patch touches only IMPLEMENTATION.md, jitk_ladybug.py (1 decode line), build.sh (1 hash) and native_observations.py (FileNotFoundError message). requirements.txt is unchanged (`ladybug==0.23.1`). |
| 2 | Fix 1 "does not touch valid UTF-8", only binary | **differs: loses information** | `body.decode('utf-8')` is strict for **every** unit span, including the source row. Real files tested: `sorttable.js` (from llvm scan-build) (17,519 B, 2 Latin-1 bytes `£¤` at 7228) and `rl-fgets.c` (from readline) (11,147 B, 1 bad byte). Both are admitted through Tree-sitter. Source-row lexical: 17,519 → **0** and 11,147 → **0** chars. Lexical `count` falls: `makeSortable` 21→16, `reverse` 68→63, `innerText` 80→70. A Latin-1 Markdown/.txt file (postfix TLS_LEGACY_README) is refused by the extractor in both versions, so the loss is on the Tree-sitter path. A large valid-text file with one stray byte is affected the same way. Binary detection is the wrong predicate here. |
| 3a | Docs size 82.4 → 42.8 MB | **reproduced** | Fresh scratch db, 156 sources, 38,246 records. Base 82,407,424 B; patched 42,897,408 B. |
| 3b | Identical records/edges except the 2 PNG source rows | **reproduced** | `record_diff.py`: 38,246 = 38,246, 0 only-A/B, 2 differing (fields `values`, `evolution`) = `cypher/running-example.png` (321,653 → 0 chars) and `tutorials/social_graph_schema.png` (26,663 → 0). 38,090 edges, digest equal. The docs corpus contains no non-UTF-8 text, so this diff cannot show the item-2 loss. |
| 3c | Tests with patch on c0361a2: 25/25 OK, test_bulk and test_grouping PASS | **reproduced** | `Ran 25 tests in 37.147s OK`; test_bulk PASS; test_grouping PASS. No test covers non-UTF-8 text. |
| 4 | E1: "ten later SETs of short strings on other rows" amplify a column holding a >256 KB string | **differs** | `probe_string_update.py copy_full_then_short_sets` reproduces 82.96 MB lexical_data. Controls (`rt-c0361a2/probe_ctrl.py`, same real strings): (a) COPY with the 322 K string, then 10 short SETs: 1.53 → **1.54 MB** (no amplification), also with CHECKPOINT per tx; (b) the probe's hidden step, DELETE all rows + re-COPY with text: **61 MB before any SET**; (c) the same without the >200 K string: 1.04 MB. (d) `set_per_batch` (SET of the long value itself, as the kit does): 81 MB. So the trigger is writing the long value itself (SET or COPY into deleted/existing space), not later short writes. This is still engine storage behaviour, not misuse: plain Cypher SET and COPY, about 70× logical. But FIXES' description and lesson 2 are wrong. They also explain why fix 2 (DELETE + COPY) made docs worse. A brief web search found no LadybugDB issue or doc covering this: **not reported upstream**. |
| 5 | F-A: writer copies source text into `JItem.lexical` → OR-02 FAIL | **reproduced (reading)** | origin/main `conformance/scanner-emitter-checklist.md` OR-02 says "no repeated native payload/lexical text". §5 makes this an architecture violation → NO-GO. The classification is correct. Not re-measured here (fox run not repeated). |
| 5b | Nothing else mandatory understated | **differs** | **New mandatory finding F-R1:** when a source is not valid UTF-8, `admit_pending` skips the charmap, so `char_span=None` and **every child unit stores its own overlapping text copy**. sorttable.js: 4,653 child rows hold 212,018 chars for a 17,519-byte file (12×) at base, and still 152,637 chars (8.7×) with fix 1. rl-fgets.c: 52,953 → 37,315. This is the "per-span copied text" that §5 names as an architecture violation. It is pre-existing and fix 1 does not remove it. FIXES.md / IMPLEMENTATION.md claim "one source-level lexical value" without this exception. |
| — | OR-07 Fail, DSH 1 GiB failure, fix 2, P1–P5 | **not tried** | Out of the 20-minute scope. |

## Blocking findings

1. **Fix 1 loses lexical retrieval for partially valid text** (item 2). The smallest safe direction, for owner choice: decide "binary" from the extractor's parse result (opaque/image/unsupported kind), not from strict UTF-8 decode. Also define how non-UTF-8 text gets one reference-based lexical value.
2. **F-R1:** per-span duplicated text on non-UTF-8 sources violates OR-02/§5. It is mandatory and still failing.
3. **F-A** stays a mandatory failure (as FIXES says).
4. **E1's mechanism and lesson are misstated** (item 4). Do not ingest lesson 2 as written, and do not file it upstream with that description.

## Confidence

- 95% on items 1, 3a–3c.
- 90% on item 2: measured on 2 real files and 4 queries; the general claim is from code reading.
- 85% on item 4: single runs per variant, run-to-run noise not measured, engine internals not read.
- 80% on F-R1 being mandatory: the measurement is solid; the reading of §5 is mine.

To raise confidence:
- repeat the E1 controls 3×;
- run a larger real non-UTF-8 code corpus;
- get the owner to rule on non-UTF-8 lexical policy.

---

## Addendum: fix 1b / recommended-v2-f-1b-e.patch (re-check, 2026-11-30)

### Verdict: fix 1b — DONE for the checks asked; acceptance still NO-GO (F-A, F-R1, OR-07 unchanged)

Fix 1b withholds lexical text only when no extractor output kind is in `{tree_sitter, markdown, text, rendered_dom}`. Text sources keep the base lenient decode.

| Check | Result | Evidence (measured here) |
|---|---|---|
| Applies to c0361a2 | **reproduced** | `git apply --check` OK on a clean worktree. The index blobs `4b01a77` and `fd44d1c` equal c0361a2's IMPLEMENTATION.md and jitk_ladybug.py. 4 files, +17/−5. |
| My two real non-UTF-8 files keep text and counts | **reproduced** | sorttable.js source lexical 17,519 chars and rl-fgets.c 11,147, both identical to base. Lexical counts base = v2: makeSortable 21, reverse 68, innerText 80, Host 19, ladybug 1. |
| Docs size and digests | **reproduced** | 42,897,408 B, the same as fix 1. `record_diff` vs base: 38,246 records, 2 differ (the 2 PNG source rows, lexical 0), 38,090 edges, digest equal. |
| Tests | **reproduced** | `Ran 25 tests … OK`; test_bulk PASS; test_grouping PASS. |
| Searchable text newly blanked? | **none found** | Kinds come from upstream `payload.rs kind()`. The excluded kinds are pdf_*, office_*, image_* and `unsupported`. For `unsupported` (for example `.lock`, or extensionless non-text) the extractor bails, so the source **fails admission in base and v2 alike**. Real `Cargo.lock`: `failed` in both. That is a pre-existing coverage gap, not a v2 regression. Real config/text files (`ssh_config` extensionless, `ssh_config.cfg`, `requirements.txt`) are admitted with identical lexical in both versions. PDF/Office: base stored U+FFFD-decoded container bytes, not their text. In v2 the PDF page text exists only in the native payload, which lexical search does not read. **Not tried:** no PDFium library, and no Office fixture. |

### Remaining notes

- `obs['parser']!='opaque'` is always true (parser is the constant PARSER). It is a dead condition: harmless, but misleading.
- F-R1 is unchanged by 1b. sorttable.js children still hold 212,018 chars (12×), so it stays a mandatory OR-02/§5 failure.
- Confidence that fix 1b loses no searchable text compared with base: about 90%. The evidence is code reading of the kind mapping plus 6 real files and the docs corpus. PDF and Office were not run.
