# JITK self-use log: Ladybug candidate used to improve itself (round 2, base 8241cbf)

Every query below went through the public MCP stdio seam (`scripts/mcp_selfuse.py`), in consumer mode (no `--admin`), following the skill at 9ee47c0. The order was: list tools, then `capabilities_ladybug`, then `list_projects_ladybug`, then `status_ladybug`, then `search`, `answer` and `resolve`. There was no raw Cypher and no direct database access for retrieval. The space and record measurements in FIXES.md come from separate checker scripts (`space_report.py`, `record_diff.py`), not from JITK.

**Code and database provenance.** Docs and SDF databases: 8241cbf + fix f + fix 1 (the worktree state at that time). The MCP server code also included fix e and the thresholded fix-2 proposal; those two do not affect a read. DSH rows #21–22: database built by 8241cbf + fix 1 + an *unthresholded* fix 2 + a since-reverted fix 3, so they are informational only. Row #23 and the clean DSH rows were re-run on a database built by the **recommended** tree (8241cbf + `recommended-f-1-e.patch`), with nothing else running. Raw call logs (JSON lines) are kept only in scratch and are not copied here. The scripts are enough to regenerate them.

**Corpora (real, pinned):**

| Corpus | Source | Files | Bytes |
|---|---|---:|---:|
| Official Ladybug docs | `LadybugDB/ladybug-docs` at `db6b7c5`, `src/content/docs` | 156 | 1,221,341 (matches the implementer's manifest) |
| SDF | barely-passable-ai-stuff origin/main `d976840`, `knowledge-positions/{SDF,contracts,core,conformance,paper}` | 32 | 277,017 |
| DSH | qdev-dsh-plugins `33a54dd`, exact `manifest-dsh.json` | 194 | 2,560,079 (all checksums match) |

The SDF corpus is **not** the implementer's 55-file / 581,849-byte corpus. Its exact composition could not be found, so the SDF sizes are not compared with theirs.

Legend: **HIT** = led to or confirmed a fix. **USEFUL** = right evidence. **TRUE-NEG** = zero hits, and the term really is absent (checked with grep on the source). **MISS** = finding about JITK itself.

## Ladybug docs (38,246 positions)

| # | Query (method) | What came back | Verdict |
|---|---|---|---|
| 1 | answer count `checkpoint` | 79, coverage complete (156/156 sources) | USEFUL. Counts carry honest coverage. |
| 2 | search `CHECKPOINT;` + resolve | `cypher/transaction.md`: CHECKPOINT merges the WAL into data files and runs automatically past `CHECKPOINT_THRESHOLD`. | HIT. Explicit `CHECKPOINT` and the threshold are the native lever. Tested as variant B (checkpoint after every batch): no size change. Ruled out as a fix. |
| 3 | search `spill` + resolve | `cypher/configuration.md`: default `CHECKPOINT_THRESHOLD` is 16 MB; `SPILL_TO_DISK` applies only to `COPY FROM`. | HIT. The kit uses a 128 MB threshold. A 16 MB variant was tested on DSH and did not prevent buffer-pool exhaustion. Ruled out. |
| 4 | search `auto_checkpoint`, `vacuum`, `free space`, `reclaim`, `shrink`, `fsm_info`, `disk_size_info`, `storage_info` | 0 hits each | TRUE-NEG (grep agrees). The official docs at db6b7c5 do not document free-page reclamation or the space-inspection functions the kit and this review rely on. Their behaviour here is established only by running them. |
| 5 | search `EXPORT DATABASE` / `IMPORT DATABASE` + resolve | `migrate/index.md`: export writes Cypher plus data files, and import recreates the database. | USEFUL. This is the only documented way to rebuild compact. It writes flat files, so it is an OR-09 auxiliary payload: proposal only, needs explicit approval. |
| 6 | search `Space amplification` + resolve | `cypher/indexes.md`: the hash primary-key index costs about 18 bytes/row plus key length; column data is "Zstandard by default". | HIT and **docs/runtime disagreement**. `storage_info` shows `JItem.lexical_data` as UNCOMPRESSED. JReceipt and JNative primary-key indexes take about 1.4 MB each for 156 rows (about 9 KB/row against the documented ~18 B/row). Observed, not explained. |
| 7 | search `SET n.` + resolve | `cypher/difference.md`: SET form only, no `+=`. | USEFUL context. The docs say nothing about write amplification from updating long strings. That defect was found by running probes (FIXES.md, engine finding E1). |
| 8 | search `get_as_arrow`, `has_next`; count `get_next` (23) | Python and C client pages | USEFUL for proposal P3 (streaming reads instead of `get_all()`). Not implemented. |
| 9 | search `COPY FROM` (lexical, limit 5) | All 5 hits from `concurrency.md` | **MISS (ranking)**. 28 files contain the term (grep). The bounded list of 20 covered only 3 files and never reached `import/*`. Lexical results have no relevance ranking and no spread across sources. |
| 10 | search `CHECKPOINT` (lexical) | Hits are whole-file `source` rows (for example the full `configuration.md`) | **MISS (granularity)**. The first hits are the source-level row, so resolve returns the whole file. Search results carry no snippet, unit kind or name, so every hit needs a resolve. |
| 11 | search `reduce database size` (vector) | 0 | **MISS (expected by design)**. Touch-0 records have no vectors, so vector search is empty until `enrich_deterministic` runs. The result is "completed" with 0 hits, not "partial", even though no record in scope has a vector. |
| 12 | search `cypher/import` (structural) | 0 | MISS (usage). The structural method needs an exact source key, not a directory prefix. |
| 13 | search `Checkpoint` (exact) | 1 hit: the heading in `cypher/transaction.md` | USEFUL. The exact method gives the best precision. |
| 14 | neighbors / verify / get on the CHECKPOINT hit | Completed: native `contains` edges with evidence; verify `valid: true`; full record. | USEFUL (cross-checks the skill agent's traversal and verify claims). |

## SDF (d976840)

| # | Query | What came back | Verdict |
|---|---|---|---|
| 15 | search `auxiliary` / count (7) | `conformance/scanner-emitter-checklist.md` OR-09 | HIT. Applied to every proposal: EXPORT/IMPORT compaction and any side file need explicit approval. |
| 16 | search `OR-02`, `OR-07`, `physical shrink` | Same checklist, section 5 | HIT. OR-02 means the writer maps onto the *same* emitted identity, so merging emitter and writer is a proposal, not a fix. OR-07 forbids claiming physical shrink without evidence. FIXES.md follows both. |
| 17 | search `unknown fields` | The emitter stores complete supplied native information, including unknown fields. | HIT. Fixes for claim g cannot strip `native_id` from storage. The fix belongs upstream in the shared serializer: proposal. |
| 18 | search `binary`, `opaque` | `conformance/requirements.md` | USEFUL. Supports fix 1: binary content must not be presented as lexical text. |
| 19 | search `same native record`, `native_id` | 0 | TRUE-NEG (grep agrees). |
| 20 | search `lexical` / `memory` / `deterministic` (limit 3–5) | All hits from `SDF/COMPARATIVE-REPORTING.md` | **MISS (ranking)**. Same clustering by source as #9. |

## DSH (621,166 positions; scanned only after raising `JITK_LADYBUG_BUFFER_MB` to 2048)

| # | Query | What came back | Verdict |
|---|---|---|---|
| 21 | `status_ladybug` | Completed, health ok, 621,166 records. It took minutes: start about 08:20 UTC [I], `checked_at` 08:24:09. In the clean re-run on the recommended database: **1 min 57 s** [M] (03:43:27 → 03:45:24 local). | **MISS (latency)**. `maintain` loads every record in Python. |
| 22 | answer count `Gentle Mentor` | 654, completed | Count works. |
| 23 | search `Gentle Mentor` (lexical, limit 5) | First run: no return after 6 min 23 s while contended; stopped. **Clean re-run (recommended database, nothing else running): returned after 6 min 22 s** [M] (03:45:24 → 03:51:46). All 5 hits were from `BACKLOG.md`. | **MISS (latency at scale)** [M]. The lexical search joins every unit to its source row, then resolves each hit. The exact cause was not profiled. |

## Findings about JITK itself, from using it

1. Lexical search and `answer list` return the first N rows in storage/source-key order: no relevance and no spread across sources (#9, #20). On a 28-file topic the user sees one file. **Proposal (retrieval layer, no layout change):** return one best hit per source first, ordered by match density, using native `count`/`collect` grouped by `sourceKey`.
2. Search hits omit unit kind, name and snippet (#10), so every hit costs a resolve round trip, and a whole-file resolve on large sources.
3. Vector search over unenriched records reports `completed` with 0 results (#11). It should be `partial` with an "unenriched" limitation, as the count path already does.
4. `status` and maintenance read the whole corpus into Python (#21). This is not usable on the DSH corpus at interactive speed.
5. The skill and the live MCP agree on the order of calls, the `scope.project` shape and the envelope fields. No disagreement was observed on the paths exercised. In consumer mode the live tool list has 15 tools; admin mode lists 28 (consumer plus 13 ADMIN). The test banner's "27 operation declarations" is the seam's declaration table, not the live list. FIXES.md explains the difference.
