# What "search is poor" means, with real runs (Ladybug kit at c6d0eaa)

**Outcome: DONE** for the docs corpus. **The DSH 6-minute cause is only partly proven** (the slow step is measured; the full 6 minutes was not re-run).

Short answer. It is not one problem:
- **Too much, and repeated:** `COPY FROM` counts 318 hits. grep finds 89 lines in 28 files.
- **Too narrow:** the first 20 hits cover 3 of those 28 files. No ranking.
- **Nothing:** `exact CREATE_FTS_INDEX` and `lexical reduce database size` return 0. Vector returns 0 until enrichment.
- **Junk:** lexical `ART` (an index type) returns a web link, because "articles" contains "art". Vector answers "banana bread recipe" with 10 hits.
- **Position works.** It needs the full file path; there is no line-number lookup.
- **Ladybug's own search is not used.** The kit uses `CONTAINS` (substring, like grep) and scores every vector one by one. No full-text index, no vector index.

Setup: official ladybug-docs `db6b7c5`, `src/content/docs`, 156 files, 38,246 positions; scan 17 s into a scratch db. Ladybug 0.23.1. Queries went through public MCP stdio unless marked "in-process" or "on a copy". Times include re-checking each hit against its file.

| method | works? | example (query, result, time) | what is wrong (grep truth) | native Ladybug alternative tried |
|---|---|---|---|---|
| exact | Yes, for a heading name or file path only | `Checkpoint`: 1 hit, the heading in `cypher/transaction.md`, 0.4 s | `CREATE_FTS_INDEX`: 0, with or without backticks (grep: 2 files): exact checks only id, file path and a unit's "name", not its text. `Full-text search extension`, a page title: 0, because that unit's name is the whole `title: ... description: ...` block | FTS finds both topics' files (`CREATE_FTS_INDEX` top hit is the right file, 6 ms). FTS is not an exact match |
| lexical | Finds literal text; no ranking | `COPY FROM` limit 20: 20 hits, 3 files, 0.6 s. Limit 100: 12 files, 2.7 s. `CREATE_FTS_INDEX`: 20 hits, 2 files (correct set) | 28 files exist. Count says 318. 20 hits are only 14 distinct text spans (whole file + nested pieces repeat). `CHECKPOINT`: 20 hits all in `configuration.md`; 6 files exist. `reduce database size`: 0. **A word in a folder name matches everything under it:** `get-started` counts 1,779 hits; grep finds 15 lines in 9 files. `ART`: hits include the link `web.dev/articles/...` in `wasm.mdx` (grep: `ART` as a word 2 files, as letters 76) | FTS (BM25), on a copy: `COPY FROM` top 5 are import/export/attach pages, 2 ms; `banana bread recipe`: 0. Limits below |
| structural (the "location/position" search) | Yes, exact file path only | `extensions/full-text-search.mdx`: 20 hits, count 462, 0.4 s | `full-text-search.mdx`, `extensions` (folder), `extensions/vector.mdx:10`: all 0, reported `completed`. The query has no ORDER BY | none needed; not a search-index problem |
| position (get / resolve) | Yes | resolve of a `QUERY_VECTOR_INDEX` hit: `extensions/vector.mdx` bytes 817-837, line 20, text equals the file bytes (in-process) | Search hits carry no text, name or kind, so each needs a `get` or `resolve` | none |
| vector before enrichment | No | `how do I create a full text search index`: 0 hits, 11 ms | `search` says `completed`, not "nothing has vectors". `answer count` does say `partial` | n/a |
| vector after `enrich_deterministic` (2 files, public MCP) | Partly | right pieces of `full-text-search.mdx`, 0.4 s. Enrich: 1,267 positions in 73 s (about 37 min for all, extrapolated) | `banana bread recipe`: 10 hits, top 0.348. `COPY FROM`: 10 hits from the 2 enriched files only; `search` still says `completed` with about 37,000 positions unenriched | see next row |
| vector, all 38,246 filled (copy; same function and vector space, bulk-written, not the product path) | Matches shared words, not meaning | `how do I create...`: right file, 0.615. `COPY FROM`: import pages, 0.853. 0.1-0.4 s via MCP | `banana bread recipe`: 10 hits, top **0.463**. `reduce database size`: top hits are `concurrency.md` fragments like " database." (0.47). No score cut-off above 0. It is a hashed word count, so synonyms cannot match | Native vector index (HNSW) on a copy: built in 21.6 s; queries 3-10 ms against 7-130 ms one-by-one (in-process). Top-10 overlap with one-by-one: 10, 3, 9, 10, 6, 4. That is at the default search breadth (`efs` 200). At `efs` 1,000 / 5,000 (in-process) overlap rises to 10,9,9,10,7,7 / 10,9,9,10,9,7. For `CREATE_FTS_INDEX` the single best hit (0.447) was still not returned. Speed gain is small at this size; same vectors, so same meaning problem |

## Native alternatives: what it took

- **Both work on 0.23.1, and both need a download.** `LOAD` fails first with "has not been installed"; `INSTALL` fetched from `https://extension.ladybugdb.com/`. The kit already does this for `JSON` on first run (seen: `libjson` downloaded into the scratch HOME). Offline machines would fail there.
- **The shipped `vector-index.cypher` does not run on a kit database:** `Table KnowledgeItem does not exist`. The kit's table is `JItem`, column `vec`. `schema.cypher` describes a different layout from the one the kit creates.
- `QUERY_VECTOR_INDEX` rejects `CAST($v ...)` as the query vector; a plain parameter `$v` works.
- **FTS on today's columns** (`name`, `lexical`) can only rank whole files, because only the 156 file rows hold text. Built in 0.6 s.
- **FTS on positions** needed an extra text column on the copy (filled in 0.8 s, indexed in 1.0 s). That duplicates text, which the current layout deliberately avoids.
- A row added after indexing was found by FTS (one probe). Update and delete behaviour were not tested.

FTS limits seen:

| query | FTS result | note |
|---|---|---|
| `CREATE_FTS_INDEX` | 77 files (file index); 2,005 positions in 94 files | grep: 2 files. Best hits are right, but the long tail is large. Likely split into create/fts/index (inferred) |
| `COPY FROM` | 51-52 files | grep phrase: 28. No phrase match seen; "from" is probably ignored (inferred) |
| `indexes` | 15-16 files | grep literal `indexes`: 6; `index` or `indexes`: 15. Word stemming works |
| `reduce database size` | 105-106 files, top hits `list-functions` / `size("database")` | ranked, but not the answer; the docs contain no such phrase |
| `how do I create a full text search index` | right file first | vector search also got this one right |
| position hits | same text returned twice or more | FTS does not remove the nested duplicates |

## Why one DSH lexical search took 6 minutes

Profiled in-process on a copy of the earlier DSH database (621,166 positions), 40 s time-out per query. That database was built by 8241cbf plus the recommended patches, not by c6d0eaa; the query text used is c6d0eaa's.

| step | time |
|---|---|
| join every position to its file row | 0.06 s |
| substring search of the 197 file texts only | 0.02 s |
| join, then cut each position's text out of its file (no search at all) | over 40 s, stopped |
| the product query, `LIMIT 5` | over 40 s, stopped |
| cut 2,000 positions of the biggest file | 0.06 s (0.02 s without cutting) |
| cut 8,000 positions of the same file | 0.73 s (0.02 s without cutting) |

- **Measured:** the cost is `substring(s.lexical, ...)` run once per position. `JItem` stores text only on the file row.
- **Measured:** one file, `plugins/dsh-telemetry-seams/lib/client.js`, has 219,242 positions in 651,734 characters.
- **Inferred:** each cut walks the file from its start, so cost grows with position count times file length. 4x the positions took far more than 4x the time. That would account for minutes.
- Smaller cost, docs corpus: 100 hits took 1.33 s, of which about 1.06 s was re-reading and re-hashing files per hit.

## Proposals (nothing built)

| # | proposal | owner approval? |
|---|---|---|
| 1 | `search` reports `partial` when positions lack vectors, and says when the path is not an admitted file or nothing is admitted | **Yes**: changes what `search` reports (no layout change) |
| 2 | Lexical: search the file texts first, then map match offsets to positions, instead of cutting every position. Not built or timed | **Yes**: product code change (no layout change); needs a prototype |
| 3 | Lexical: one best hit per file first, drop same-span repeats, return a short snippet | Changes result shape: **yes** |
| 4 | Add native FTS for ranking, file level on existing columns | **Yes**: new index, new extension download, an addition next to the current lexical method, not a replacement |
| 5 | Position-level FTS | **Yes**: needs a duplicate text column (layout change) |
| 6 | Native vector index | **Yes**; not recommended at this size (approximate results, little speed to gain) |
| 7 | Vector score cut-off | **Yes**: no value is justified yet (junk scored 0.46, correct hits ranged 0.41-0.85) |
| 8 | Fix or remove `vector-index.cypher` / `schema.cypher` mismatch | **Yes** |

## Using the docs through JITK to find the syntax

| lookup | verdict |
|---|---|
| exact `CREATE_FTS_INDEX` | miss (0) |
| lexical `CREATE_FTS_INDEX` | hit: right file (16 of 20), but the first hit was a whole other file (`call.md`) |
| lexical `QUERY_VECTOR_INDEX` | hit: `extensions/vector.mdx` only |
| lexical `reduce database size` | miss (0) |
| vector `how do I create a full text search index` | miss before enrichment, hit after |

Honest limit: I then read the two extension pages directly from the corpus files for the full syntax, and fixed the `CAST` error by trial, not through JITK.

## Limits and one incident

- Not tested: FTS or HNSW on DSH, other stemmers, `conjunctive` mode, extension behaviour offline, relation search (`neighbors`), resonance.
- Times are single runs on a busy machine.
- Incident: with `HOME` pointed at scratch, the machine's `python3` shim called itself endlessly. My run was stopped and left no processes. Another agent's job in the same session (`q3/leak.py`) hit the same loop (about 1,800 processes at first, none seen at the final check); I did not touch it. Use the venv's Python by full path when `HOME` is changed.
- A first query run used a relative db path and hit a new empty db; those zeros were discarded. It did show that `search` on an empty db says `completed` with 0 hits.
- Scratch scripts: `<scratch>/srch/` (temporary).

Confidence: about 85% for the docs findings and the slow step; lower (about 70%) that the per-position substring explains all 6 minutes. To pass 95%: run the DSH query to completion with profiling, repeat timings on an idle machine, and have someone else rerun the table.
