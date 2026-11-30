# Five questions answered without lexical search

> **Coordinator correction, 2026-11-30.** The statement below that the official Ladybug docs do not seem to be in this corpus is **WRONG**. Lexical search through the MCP found:
>
> - `ladybug-docs/cypher/configuration.md`: `SPILL_TO_DISK` defaults to true and applies only during `COPY FROM`; `CHECKPOINT_THRESHOLD` is 16 MB.
> - `ladybug-docs/client-apis/cli.mdx`: the CLI's default buffer pool is at most 80% of available memory.
>
> The non-lexical routes simply did not reach these pages. The original text is kept below; local paths and request, operation and retrieval ids were removed.

Date: 2026-11-30. Scope: `{"project":"ladybug-review"}`. No `method:"lexical"` call was made. (Records returned by `get` contain a field named `lexical`; that is the stored text, not a lexical search.)

**Result: PARTIAL. Two questions answered, three partly. None came up empty.**

## Answers

| # | Question | Plain answer | Verdict |
|---|---|---|---|
| 1 | Why does the database never shrink; native reclaim? | Delete plus checkpoint has not shrunk it in any recorded run; freed pages are reported as reusable instead. I found no native shrink command in this corpus. The engine-internal reason is not established. | Partly |
| 2 | What controls memory in large loads; default? | The buffer pool. This kit sets it with `JITK_LADYBUG_BUFFER_MB`, default 1024 MiB. That is the kit's default, not Ladybug's; I did not find Ladybug's own. | Partly |
| 3 | May the same text be stored twice under the SDF? | No, not as repeated payload or text for a unit already written. Rule OR-02: "no repeated native payload/lexical text". Authoritative sources, accepted-discovery journals and native indexes are listed as not being duplicates. | Answered |
| 4 | Native full-text or vector search; what to install? | Vector: the VECTOR extension (native HNSW index), loaded in querying connections; exact cosine works without it. Full-text: nothing found. | Partly |
| 5 | What did reviews learn about the first storage fix? | It decoded with strict UTF-8 and blanked valid text files that had a few non-UTF-8 bytes. Caught before commit and replaced. | Answered |

**What actually worked:** guessing a full file path (`structural`), reading that document (`get`), and following its links to more paths. Vector, graph algorithms and fuzzy ranking found nothing new on their own.

**Confidence:** about 90% for Q5 and Q2's kit setting, 92% for Q3, 75% for Q1, 60% for Q4. To raise Q1, Q2 and Q4: admit the official Ladybug docs (a separate test database held them; I found no sign of them here).

## Q1. File never shrinks. Led by: structural key, neighbors, NetworkX

Calls (winning path):
```
search structural "knowledge-positions/research/ladybug/README.md"            -> 8574eaed (source)
get 8574eaed                                                                  -> links to LESSONS, IMPLEMENTATION-EVIDENCE, jitk-info/README
search structural ".../LESSONS-LEARNED-AND-APPLIED.md"                        -> 1c8e946e
search structural ".../jitk-info/IMPLEMENTATION-EVIDENCE.md"                  -> 4981da97
search structural ".../jitk-info/README.md"                                   -> 45c88d08
get on those three; resolve 45c88d08
neighbors incoming links_to on 1c8e946e, e0bc4462, 92941d9e, 0db6df76, 4981da97
```
Dead ends first: `exact` for CHECKPOINT, checkpoint, vacuum, free_pages, free_space_info, disk_size_info, fsm_info all returned `[]`; one `vector` query returned `[]`.

Evidence (`source_status: exact`):
- LESSONS: "No physical reclamation. [M] Three single-source `reset_knowledge` runs on the docs database: 42.83, 47.30, 51.64, 51.64 MB (free pages reused on the third; the file never shrank)."
- IMPLEMENTATION-EVIDENCE: "DELETE + CHECKPOINT: file grew from 3,616,768 to 4,804,608 bytes; native free-space accounting reported 733,184 reusable bytes. Physical shrink not demonstrated."
- jitk-info/README (resolved): "Native disk_size_info and fsm_info expose allocation and reusable pages; checkpoint is not a vacuum promise."
- LESSONS on a related cause of growth: rewriting long strings amplifies writes; "The engine-internal cause is [I]. Not reported upstream."
- Separate observation from `status` on this review database (not a knowledge answer): 5,006 free pages (about 20.5 MB) in a 290 MB file.

NetworkX: ran on an 8-node, 14-edge document link graph built from the `neighbors` responses. LESSONS ranked first (0.32), then ACCESS (0.15), IMPL-EVIDENCE (0.13). This is **not independent evidence**: I chose which targets to ask about, so the ranking is biased toward them.

Verdict: partly. Calls: about 9 on the winning path, 8 dead ends, 5 for the graph.

## Q2. Memory in large loads. Led by: exact identifier, then fuzzy ranking

```
search exact "buffer_pool_size"   -> 7 hits (probes, tests, jitk_ladybug.py aaa6283c)
resolve aaa6283c
neighbors aaa6283c                -> parent via `contains`
```
Resolved code:
```
buffer_pool_size=int(os.environ.get("JITK_LADYBUG_BUFFER_MB","1024"))*1024*1024
```
- IMPLEMENTATION: "1024 MiB is this kit's setting (`jitk_ladybug.py:43`, `JITK_LADYBUG_BUFFER_MB`), not Ladybug's default."
- LESSONS: the 194-file DSH corpus fails with buffer-pool-full at 1024 MiB; 2048 MB completes "which is a workaround, not a fix."
- LESSONS: one 681,895-byte minified JavaScript file reached "about 2.5 GB peak for that source alone", so the buffer pool is not the only memory factor.
- IMPLEMENTATION-EVIDENCE: "More memory is not a substitute for bounded batches".

`exact` for `bufferPoolSize`, `max_db_size` and `JITK_LADYBUG_BUFFER_MB` returned `[]`.

Fuzzy (see method note below): "buffer pool memory default large load" and the misspelled "memroy bufer defualt" both ranked the LESSONS buffer-pool line first (0.85, 0.77).

Verdict: partly (Ladybug's own default not found). Calls: 2 for the setting; context came from documents fetched for Q1 and Q5.

## Q3. Same text twice. Led by: native_observation (parser output)

```
search structural "knowledge-positions/conformance/scanner-emitter-checklist.md" (limit 1)  -> d745c6b0
native_observation d745c6b0  -> completion "complete", 647 parser events; text reassembled from them
```
Found after about 15 earlier calls (structural, get, neighbors over contracts, requirements, lifecycle) had not located OR-02. The path came from a "Scanner/emitter checklist" link in `conformance/README.md`.

Rules from `knowledge-positions/conformance/scanner-emitter-checklist.md` (text of parser events, so table cell borders are lost):
- "OR-02 Writer": "Run KP writer on those already written units." Required: "Same identity set; no additional node/row/document representing an existing unit; no repeated native payload/lexical text; nullable properties/derived values mapped in place or native views."
- "Architecture violation — acceptance NO-GO: the KP Writer or Enricher creates another persisted knowledge representation of an already emitted native unit (e.g. raw record plus KP copy, per-span copied text, a parallel vector/graph/text store, ...)"
- The exception, same file: "Native engine indexes/internal pages, versioned authoritative sources, durable accepted-discovery journals, and genuine new independently identified knowledge are not duplicate knowledge records."

Supporting, from `contracts/common-record.md`: the record is "not a requirement to duplicate the source body"; "**Record once; label deterministically; read through any applicable method.**"

Review finding against the kit (LESSONS): "The same sentence is stored in `JNative.payload` and again in the source row's `JItem.lexical`", listed as a mandatory OR-02 failure.

Verdict: answered. Calls: 2 on the winning path, about 15 before it.

## Q4. Full-text and vector search. Led by: vector (proximity)

```
search vector  (2 questions about full-text/vector)  -> completed, results []
search exact "FTS", "CREATE_FTS_INDEX", "QUERY_VECTOR_INDEX" -> []
answer {"kind":"count","query":"FTS","method":"exact"} -> 0, coverage complete, 267 sources
structural + get on RUNBOOK.md, IMPLEMENTATION.md, ACCESS.md
search structural ".../vector-index.cypher" -> []
```
**Proximity did not work.** Three `vector` searches in total returned nothing, and every record I inspected showed `proximity: {"status":"unknown"}`. The only declared profile is `ladybug-lexical-sha256-512-v1`, a hash of words, so even with vectors it would not be semantic search. I did not run enrichment.

Evidence:
- RUNBOOK: "After admitting nonzero compatible vectors, build the native index once, with other database owners closed: `lbug /path/to/knowledge.lbdb < vector-index.cypher`" and "Load VECTOR in querying connections as needed. ... No LLM extension".
- IMPLEMENTATION: "Native array_cosine_similarity executed; HNSW extension installation blocked by extension host connection. Exact native scan remains supported; not approximate HNSW." This note sits beside an older client (0.15.3, not the 0.23.1 pin), so treat it as historical.
- IMPLEMENTATION: the "official Ladybug JSON extension is loaded/installed" for querying stored findings.
- Cited upstream page (not opened): https://docs.ladybugdb.com/extensions/vector/

Full-text: I saw nothing in the documents I fetched. **The count of 0 does not prove absence** (see below).

Verdict: partly (vector yes, full-text no). Calls: about 12.

## Q5. First storage fix. Led by: resonance_activate

```
resonance_activate "earlier review of first storage fix that blanked valid text as binary" -> []
resonance_activate "lessons learned" -> 580cb814, the generic SDF verification guide (an older receipt, wrong document)
search structural research/ladybug/README.md; get          -> "read Round 2 lessons ... first"
search structural .../LESSONS-LEARNED-AND-APPLIED.md; get  -> answer
```
Evidence (LESSONS):
- "**Never decode binary as text, and never blank real text.** The first storage fix used strict UTF-8 decoding. It **blanked valid text files that contain a few non-UTF-8 bytes** (`sorttable.js` 17,519 to 0 source characters; lexical count `makeSortable` 21 to 16). Independent review caught it before commit; it was replaced by the extractor-output-kind rule. That first version is **superseded** and was not committed. A byte-decoding test is not a binary detector."
- "**Diff on a corpus that contains the risky input.** The first record diff showed "only the PNG rows differ" because the docs corpus had no non-UTF-8 text."

Verdict: answered. Calls: 2 resonance (no help) plus 4 that answered it.

## Which technique helped

| Technique | Helped? | Why |
|---|---|---|
| structural (full source key) | Yes, most | Answered Q1, Q3, Q5. Needs the exact path; a wrong guess returns `[]` with no hint. `limit:1` usually returned the whole-document record, but not always (`public-operations.md` returned a 16-byte span). |
| get | Yes | Gave full document text and links. Large documents overflowed the tool limit (up to about 289,000 characters), mostly from child-edge lists, and had to be parsed from the saved result. |
| neighbors / links_to | Some | Real links, useful for moving between documents. `contains` edges are very noisy. |
| exact | Some | Matches names and IDs only. `IMPLEMENTATION.md` describes it as "exact native title/name/ID/source key". Hits: `buffer_pool_size`, `networkx`, `UKC-08`. Misses although present in stored text: `checkpoint`, `OR-02`, `JITK_LADYBUG_BUFFER_MB`. |
| answer count (exact) | Misleading | Same name/ID matching, yet reports `coverage.complete: true`, so 0 reads like "does not exist". |
| vector | No | No results and no warning that records have no vectors. |
| resonance_activate | Only after seeding | Empty or off-topic at first. After one reinforcement, the same cue returned that record. |
| native_observation | Yes, for Q3 | Gave the checklist that defines OR-02. Output is raw parser events that must be reassembled (about 81,000 characters). It failed once with `Connection closed` on a code unit in `jitk_ladybug.py`; cause not investigated. |
| NetworkX | No new finding | Needs edges collected first, one call per node, so it only reorders what I already chose. |
| fuzzy | Ranking only | Per-word matching was good, typos included. Whole-string matching was useless. It only ranks text already fetched. |

## What was run outside the MCP

- JITK has a detached graph helper. I found it through JITK: `exact "networkx"` led to `test_algorithms.py`, which imports `KnowledgePositions` and says it is the "established detached graph algorithm helper". I did not find the helper module itself in the corpus. I imported it from `<local checkout>/knowledge-positions` on disk (path inferred from that test; version not compared with the corpus), listed its method signatures, and used `graph_view` and `core_algorithms` (shortest path README to LESSONS: direct; no cycle).
- PageRank was my own short power iteration (no SciPy in the venv); betweenness was NetworkX.
- I found no JITK fuzzy matcher (`exact` for fuzzy, rapidfuzz, SequenceMatcher: `[]`). I used Python's standard `difflib`, with my own per-word scoring.
- Input came only from MCP results. The graph edges were typed into the script from the `neighbors` responses.
- Other Bash use: parsing saved MCP results, one package check, and one directory listing of this report folder at the start. I opened none of the earlier reports.
- Script: `<session scratch>/run_algos.py` (temporary).

## Resonance writes (disposable review copy)

| Record | Cue | Outcome |
|---|---|---|
| 45c88d08 (jitk-info/README) | "database file never shrinks checkpoint is not a vacuum, reclaim space" | Completed, count 1 |
| aaa6283c (buffer pool code) | "memory during large loads buffer pool default" | Failed: "Independent successful retrieval receipt required" |

No scan, enrich, reset or maintain apply was run.
