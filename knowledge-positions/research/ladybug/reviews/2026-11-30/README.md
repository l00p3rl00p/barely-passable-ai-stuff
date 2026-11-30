# Ladybug JITK review, 2026-11-30

Written for the owner to investigate. It summarizes the reports copied beside it. No measurement was re-run to write it.

**Labels.** [M] measured on real data. [I] inferred, not proven. [R] reported to the writer of this file by the coordinator or owner; no source file here proves it.

**Reading rule.** The copied reports are kept as written, apart from removing local paths and private details. Some contain claims that were later corrected. Where they disagree with this file, check section 8 first.

## 1. Outcome

**Product acceptance: NO-GO.** The review itself is **PARTIAL**: three defects were fixed and pushed; the mandatory failures remain.

Mandatory failures still open:

- Source text stored twice for Markdown and plain text (OR-02).
- Non-UTF-8 sources store a copy of text on every child unit (OR-02, checklist section 5; reviewer's reading).
- OR-07 (size and lifecycle): the large DSH corpus fails at the kit's configured memory cap, the database file does not shrink, and larger scale is not established.

## 2. The pushed patch: c6d0eaa

Branch `ladybug-sdf-1.2.0-conformance`. 4 files, +17/-5. `git show c6d0eaa` shows the whole change.

| Change | Before | After | Limits |
|---|---|---|---|
| Binary sources get no lexical text. A source has text only if some extractor output kind is `tree_sitter`, `markdown`, `text` or `rendered_dom` (`jitk_ladybug.py`). | A PNG was decoded with replacement characters into a 321,653-character "text" value. Docs corpus database 82,337,792 bytes [M]. | 42,827,776 bytes, -48% [M]. Only the 2 PNG source rows differ; 38,246 records, 38,090 edges, edge digest equal. Two real Latin-1 code files keep identical text and counts [M]. | PDF and Office **not tested**. By code reading, PDF page text exists only in the native payload, which lexical search does not read [I]. The `obs['parser']!='opaque'` test left in the line is always true. |
| `build.sh` expects `extract.rs` blob `7925639856be51dd543283cb78f59767d2b4d15b`. | The script refused its own pinned upstream `619967b`; the old hash equalled the file plus one newline [M]. | Builds from unmodified upstream sources [M]. | None seen. |
| A missing extractor is named, and the MCP config example carries `env.JITK_LADYBUG_EXTRACTOR` (`native_observations.py`, `IMPLEMENTATION.md`). | Per-source error `[Errno 2] No such file or directory` [M]. | Per-source message `universal_extractor_unavailable: set ...` [M, measured on the earlier patch set with the same message change]. | The result envelope is **still** `partial` with code `incomplete_native_payload`. No installed MCP config was changed. |

Two errors in the pushed text itself:

- The commit message says the docs database was "growing ... from about 82 MB to 43 MB". The fix **reduced** it from about 82 MB to 43 MB.
- The pushed `IMPLEMENTATION.md` line says a scan "returns `partial` with `universal_extractor_unavailable`". That name is the per-source message, not the envelope code. The correction is in the documentation commit that carries this report.

**Who verified.**

- The round-2 fix agent measured, on `c0361a2` plus `recommended-v2-f-1b-e.patch`: 25/25 unittest, `test_bulk` PASS, `test_grouping` PASS.
- A separate red-team agent reproduced the same on that tree, including the sizes (82,407,424 to 42,897,408), the record diff and the two Latin-1 files. It rated "no searchable text lost" at about 90%.
- A documentation agent checked that the `c0361a2..c6d0eaa` code diff equals that patch, ignoring index lines.
- Tests were **not** re-run on the commit `c6d0eaa` after it was made, as far as these reports record.
- The coordinator did not re-run the measurements.

**The rejected first version (fix 1).** It decoded each span as strict UTF-8 and blanked anything that failed. That also blanked **valid text files containing a few non-UTF-8 bytes**: `sorttable.js` went from 17,519 to 0 source characters, and the lexical count for `makeSortable` fell from 21 to 16 [M]. The independent red team caught it. It was never committed. Lesson: a byte-decoding test is not a binary detector, and the record diff had passed only because the docs corpus contained no non-UTF-8 text.

**Not in the pushed patch.** The long-text proposal, [fix2-long-text-row-native-copy.PROPOSAL.patch](fix2-long-text-row-native-copy.PROPOSAL.patch). It applies to `8241cbf` and `c0361a2` (per FIXES.md) and does **not** apply to `c6d0eaa` (`git apply --check` fails, checked while writing this).

## 3. Not done, and why

| Item | Not done because | What it would take | Owner decision? |
|---|---|---|---|
| Markdown and `.txt` sentence stored twice | Removing the second copy changes how lexical search and read work | Search and read the stored parser output; handle compressed large outputs and plain text; avoid matching label names. A scratch example showed the idea works for a small Markdown file only; the product's own search returns nothing on it | **Yes** |
| Code files (`.py`) keep the only in-database copy of their text | The SDF is unclear | A ruling: allowed "separately retained source copy", or a violation | **Yes** |
| Must KP sit on the text's own `JNative` row, or may it sit on `JItem` rows pointing to it? | Interpretation question | A ruling; the first is a larger layout change | **Yes** |
| Per-child text copies on non-UTF-8 sources | Span boundaries inside invalid bytes need care and a regression test | Build the byte-to-character map over the lenient decode | Approve the work |
| DSH memory failure at the kit's 1024 MiB cap | No fix chosen | Raise or remove the cap; or release the driver's statement cache (take the release containing ladybug-python PR 84, or reopen the connection between batches); or stream the writer per source. None is built or tested in the product | **Yes** |
| 10 GB Linux box and Barely Passable corpus | Not run | Run them. The native-default pass on a 24 GiB Mac does not carry over | No |
| File never shrinks | Engine behaviour. The only reduction seen is EXPORT then IMPORT | EXPORT/IMPORT writes extra files, which SDF OR-09 does not allow without authorization | **Yes** |
| Long-text patch (fix 2) | Mixed result: DSH -25 to -30%, docs alone **worse** by 11%, inert on docs with the first fix | Mitigation only; would need re-basing onto `c6d0eaa` | **Yes** |
| Long-text fragmented layout; omit process-local `native_id` upstream; query lexical text from the native payload | Layout or shared-component changes | Design and approval | **Yes** |
| Round-1 size patches (hashes as BLOB, forward-only edge storage; -20% and -34% combined on one corpus) | Layout changes, made against `3db7648`, never applied. Not copied here | Re-test on a current base | **Yes** |
| Search behaviour changes (report `partial` when unenriched, ranking and spread, snippets, native full-text or vector index, score cut-off) | Proposals only; the overall search verdict is withdrawn pending recheck (section 5) | Recheck through the JITK MCP first | **Yes** |
| `vector-index.cypher` and `schema.cypher` do not match the layout the kit creates | Found, not changed | Fix or remove them | **Yes** |
| `numpy` missing from `requirements.txt` although a test needs it | Noted only | One-line change | No |
| Upstream reports (long-string write amplification, no shrink, a Zstandard sentence in the docs) | Nothing was posted | Owner or coordinator files them. Use the corrected amplification description | **Yes** |
| PDF and Office after the change | No PDFium library or Office fixture | Run them | No |
| Secret scan | A whole-tree scan reported findings that were not inspected | Other repository files need a secret-scan review privately | **Yes** |

## 4. Why things failed

### The product

- **Docs database growth:** binary files decoded as text, made worse by an engine behaviour that multiplies the space used when a very long string is written.
- **DSH memory:** the kit passes its own 1024 MiB buffer pool (`jitk_ladybug.py:43`). The Python driver holds buffer-pool memory after each bulk load. One minified 682 KB file also expands to 219,242 units and about 2.5 GB of process memory [M].
- **Duplicated text:** the writer copies source text into a search column although the stored parser output already holds it.
- **File size:** the engine marks space free inside the file and does not truncate it; string bytes are not compressed.

### Our own process

- **Unauthorized parser substitution.** The first install used its own Python readers instead of the settled universal Rust extractor. It failed and had to be rebuilt (ROUND1-REPORT.md).
- **The MCP was not registered although it was asked for** [R]. A later note records it as registered and connected the same day.
- **Agents used grep, the CLI and their own scripts instead of JITK** [R]; the reports show it too (grep ground truth, direct file reads, CLI scan). One Haiku run also called a non-JITK tool once; it was denied.
- **A 1024 MB cap set by the kit was reported as "default memory".** That was wrong. The JITK held the docs, not the kit's code, and nobody questioned our own line.
- **A "poor search" verdict was given without proper JITK use.** It is withdrawn pending recheck.
- **Haiku made two wrong claims:** that the lessons document was not in the index, and that JITK could not answer the memory question. Both were checked through the MCP and are false (SEARCH-MISS-REPORT.md, top correction).
- **Agents stopped mid-work** [R]; one stopped documentation run left no diff and no database (DOCS-UPDATE.md).
- **The first storage fix and the first description of the engine behaviour were both wrong** until an independent reviewer tested them.
- One test run with a changed `HOME` made a local `python3` shim call itself endlessly.

## 5. Findings

### Memory

| Finding | Basis | Confidence |
|---|---|---|
| 1 GiB is **the kit's cap**, not Ladybug's default | [M] code line | High |
| With Ladybug's own default (measured 19.2 GiB on a 24 GiB Mac) the exact DSH manifest passes: 194/194, 621,166 records, 677 MB database | [M] one run | About 95% on this Mac |
| This does **not** show it passes on the 10 GB Linux box. There the failure was exit 137, which fits an operating-system kill [I]; a bigger pool would not prevent that | not tested | Unknown |
| At the 1 GiB cap, unchanged code fails in `COPY JEdge` with "buffer pool is full" | [M] | High |
| At the same cap, with the driver's statement cache cleared after each COPY, DSH passes (two runs). The test cleared a private field in a scratch copy | [M] | About 85% that the cache is the main cause; rests on pass/fail, not a memory measurement |
| Upstream: ladybug#1676, fixed in ladybug-python PR 84, merged but not in the installed 0.23.1. The released fix was not run | upstream report | Not verified here |
| `spill_to_disk` is already on; the docs say it covers `COPY FROM` only; it did not prevent the failure | [M] and docs | High |
| The docs' "80%" buffer-pool figure is stated for the **CLI** (and Explorer). The library default of about 80% comes from the Python docstring and v0.23.1 source | docs and source | High |

### Size

| Finding | Basis | Confidence |
|---|---|---|
| The file did not get smaller after CHECKPOINT, reopen, deleting all items, or dropping the two largest tables (42,856,448 bytes throughout) | [M] | About 95% for what was tried |
| EXPORT then IMPORT into a new database: 42.86 to 35.86 MB (-16%). Counts matched; content not compared | [M] | One run |
| Free pages are reused: growth stopped on the third reset | [M] | Long-run bound unknown |
| Compression is on; string bytes are not compressed | [M] storage info; source reading | High |
| Not shrinking is not caused by our settings, and is not a documented promise either way | source reading [I] | Moderate; not every path traced |
| Long-string write amplification happens when **the long value itself is written** (SET, or DELETE then re-COPY). Results ranged 5 to 108 MB against about 1.5 MB for a single COPY. Short writes on other rows do **not** amplify | [M]; engine cause [I] | About 70%; run-to-run variation very large |
| Docs corpus after c6d0eaa about 42.8 MB | [M] | About 95% |

### Search

**The overall verdict "search is poor" is withdrawn pending a recheck done properly through the JITK MCP.** The items below are observations from specific runs, not a verdict. A further report on non-lexical methods is summarized at the end of this section.

Observed on the official docs corpus (38,246 positions), kit at `c6d0eaa` (ANSWERS-search.md, about 85% by its author):

- Lexical is substring matching without ranking. `COPY FROM` limit 20 returned 3 of 28 matching files; nested units repeat the same text.
- Structural search needs the exact file path; hits carry no text, name or kind.
- Vector returns nothing until enrichment yet reports `completed`; once filled it matches shared words, not meaning.
- The kit does not use Ladybug's native full-text or vector indexes. Both worked on a copy and both need an extension download.
- On the DSH database (an earlier build, not `c6d0eaa`) a lexical search took 6 min 22 s. Cutting each position's text out of its file is the measured slow step; that it explains the whole time is [I], about 70%.

Rechecked through the MCP on a **different** corpus (the kept review database), so it neither confirms nor refutes the numbers above:

- The lessons document **is** in the index; lexical and structural searches by its text or full path return it. A bare file name with `exact` missed.
- JITK **does** answer the memory question (`SPILL_TO_DISK`; CLI buffer pool default).
- The file-shrink and compression questions were not rechecked by the coordinator.

[NON-LEXICAL-ANSWERS.md](NON-LEXICAL-ANSWERS.md), five questions without lexical search: **PARTIAL**. Repeated text under OR-02 and the first storage fix were answered; file shrink, load memory and full-text/vector search only partly. Full source path, `get` and links did most of the work; vector search returned nothing. Its statement that the official docs are missing from the corpus is wrong (see its top correction).

### Duplication

| Case | Stored copies of the test sentence | Verdict |
|---|---:|---|
| `.md` | 2 (parser output and `JItem.lexical`) | Violation (about 90%, reviewer's reading of the SDF) |
| `.txt` | 2 | Violation |
| `.py` comment | 1 (`lexical` is the only copy in the database) | SDF unclear; owner decides |
| Non-UTF-8 `.py` | 6 stored values contain it | Violation |

Where the sentence is stored: [M], about 95%, for those four files, after scan only. A larger real example: `sorttable.js`, 17,519 bytes, holds 212,018 characters across 4,653 child rows (12x) [M].

## 6. How to reproduce and investigate

**Versions.** Code `c6d0eaa`; `ladybug` 0.23.1; universal extractor from upstream `619967b` built by the repository's `build.sh`; Python 3.12; macOS arm64, 8 CPU, 24 GiB.

**Corpora.**

- Docs: `LadybugDB/ladybug-docs` at `db6b7c5`, `src/content/docs`, 156 files, 1,221,341 bytes.
- SDF: `git archive d976840` of `knowledge-positions/{SDF,contracts,core,conformance,paper}`, 32 files. This is **not** the implementer's 55-file corpus.
- DSH: 194 files, 2,560,079 bytes, from a manifest with checksums at source commit `33a54dd`.

**Steps.**

1. Install `requirements.txt` in a fresh venv; add `numpy` for `test_algorithms`.
2. Build the adapter with `native-adapter/build.sh`; set `JITK_LADYBUG_EXTRACTOR`.
3. Use a scratch database and run the scan under `/usr/bin/time -l`.
4. Memory: run DSH as is (fails), then with `JITK_LADYBUG_BUFFER_MB=2048` (completes, workaround), or with the `buffer_pool_size` argument removed (native default). Passing `0` raises an error in 0.23.1.
5. Size: read `disk_size_info`, `fsm_info`, `storage_info`; try CHECKPOINT, reopen, delete.
6. Duplication: scan the 44-byte sentence as `.md` and search every STRING column of every table.
7. Search: use the public MCP and record call, response and verdict.

The reproduction scripts (fox experiment, record diff, space report, phase memory, string-update probe, MCP self-use) were **not** copied here. They remain in the owner's local scratch folder `<scratch>/jitk-review-2026-11-30/ladybug/` and per-session temporary folders, which can be lost on reboot.

**Open decisions.**

1. Code files: may they keep one source-text copy?
2. Same record: must KP sit on the `JNative` row, or may it sit on `JItem` rows pointing to it?
3. Memory: raise the cap, wait for or work around the driver fix, or stream the writer?
4. EXPORT/IMPORT compaction: authorize or not?
5. Long-text mitigation and the layout proposals: pursue or drop?
6. Are the search defects acceptance failures? The reports cite no requirement ID for them.
7. A finding retained but not re-attached after a one-word change: rebind, or identify as incompatible (FIXES.md, F-D)?
8. The private secret-scan review.

## 7. OmniGraph: short status

**Paused. No fixes made. No report written.** Everything below is [R], from earlier, partly checked observations:

- Coverage incomplete: 114 of 126.
- A rescan with no changes took about 6 minutes; one status call about 16 minutes.
- An unsupported `Cargo.lock` blocks the branch update.
- Two concurrent enrichers return 412.
- The graph is 1.19 GB for 1.6 MB of source.
- The `kp-working` scope is not registered.

## 8. Superseded claims found in the copied reports

| Claim | Where | Current statement |
|---|---|---|
| Strict-decode "fix 1" and `recommended-f-1-e.patch` | FIXES body, REDTEAM first part | Rejected; replaced by fix 1b, pushed as `c6d0eaa` |
| Short writes on other rows amplify a long-string column | FIXES row a and lesson 2 | Wrong; see section 5, Size |
| DSH fails "at the default 1 GiB pool" | FIXES, JITK-SELF-USE-LOG context, DOCS-UPDATE | 1 GiB is the kit's cap |
| 2048 MB is the only way DSH completes | FIXES | Also completes at the native default, and at 1 GiB with the cache cleared (scratch only) |
| Lessons document not in the index; JITK cannot answer the memory question | SEARCH-MISS-REPORT body | Both wrong; see its top correction |
| Search is poor or its usefulness "weak" | FIXES, ANSWERS-search, self-use log | Verdict withdrawn pending recheck |
| Possible secret not inspected | ROUND1-REPORT | The Ladybug-folder finding was inspected: a false positive. Other repository files need a secret-scan review privately |
| First install and engine notes against `3db7648` | ROUND1-REPORT | History; sizes are not current |

## 9. Files beside this one

- [ROUND1-REPORT.md](ROUND1-REPORT.md)
- [FIXES.md](FIXES.md) (read its correction block first)
- [REDTEAM.md](REDTEAM.md)
- [JITK-SELF-USE-LOG.md](JITK-SELF-USE-LOG.md)
- [DOCS-UPDATE.md](DOCS-UPDATE.md) (written before the commit that carries this report)
- [ANSWERS-memory-and-size.md](ANSWERS-memory-and-size.md)
- [ANSWERS-search.md](ANSWERS-search.md)
- [ANSWERS-duplication.md](ANSWERS-duplication.md)
- [SEARCH-MISS-REPORT.md](SEARCH-MISS-REPORT.md) (read its top correction first)
- [NON-LEXICAL-ANSWERS.md](NON-LEXICAL-ANSWERS.md) (read its top correction first)
- [fix2-long-text-row-native-copy.PROPOSAL.patch](fix2-long-text-row-native-copy.PROPOSAL.patch) (unapplied)

An owner experiment brief referred to in FIXES.md is deliberately not copied.
