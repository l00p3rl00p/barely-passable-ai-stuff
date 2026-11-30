# JITK search-miss recheck (Ladybug, project ladybug-review)

## CORRECTION (2026-11-30, coordinator, checked through the MCP): items 1 and "JITK did not answer" below are WRONG

**The lessons document IS in the index.** Key: `knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md`.
All calls: `search_ladybug`, scope `{"project":"ladybug-review"}`.

| method | query | limit | result |
|---|---|---|---|
| lexical | `A byte-decoding test is not a binary detector` | 5 | all 5 hits are the lessons document |
| structural | the full key above | 3 | all 3 hits are the lessons document |
| lexical | `lessons learned` | 20 | found, but only after hits from two other files (last 5 of 20 returned) |
| exact | `LESSONS-LEARNED-AND-APPLIED.md` (name only) | 3 | missed; returns `round2/DOCS-UPDATE.md` |

Why the eight searches missed (inferred, not proven): results are not ranked by relevance, so a small limit fills with other
files first; and the file name alone is not a full key.

**JITK does answer the memory question.**
- lexical `SPILL_TO_DISK` -> `ladybug-docs/cypher/configuration.md`; resolve shows: default true, spills only while running
  `COPY FROM`; `CHECKPOINT_THRESHOLD` default 16 MB.
- lexical `buffer pool size` -> `ladybug-docs/client-apis/cli.mdx`; resolve shows: the **CLI** default is a maximum of 80% of
  available memory. (Documented for the CLI; the Python default is not stated in what was read.)

Not rechecked by the coordinator: the file-shrink/compression question and the other items below.
The text below is kept as Haiku wrote it.

Status: PARTIAL. Recheck done with MCP tools only. Two items not run (detached algorithms, fuzzy ranking). Owner's hard rule and the later coordinator note conflict on Bash; Bash was not used.

## Short answer

1. LESSONS-LEARNED-AND-APPLIED.md is NOT in the index. Exact, lexical, structural and vector searches return nothing for that name. The document is only named inside IMPLEMENTATION-VERIFICATION-AND-LESSONS.md (a list of four required outputs), so the earlier "eight misses" were real misses for the file itself.
2. The earlier complaints mostly reproduced, with some nuance:
   - exact "CREATE_FTS_INDEX": reproduced, empty.
   - lexical "ART": reproduced as a lexical miss; exact "ART" also empty. Lexical hits shown were not "articles" text in this run, so "matches inside articles" was not reproduced.
   - lexical "COPY FROM" (limit 20): returned hits spread across several files; exact "COPY FROM" returned 2 hits. The "3 files" claim was not reproduced as stated.
   - lexical "reduce database size": reproduced, empty.
   - vector "banana bread recipe": returned empty in this run (earlier claim of hits not reproduced).
   - Hits carry no text: confirmed. Search returns id, method and source key only; text needs resolve_ladybug.
   - Folder/partial path returning nothing: not separately tested.
   - Vector empty before enrichment but reported completed: not tested (status shows coverage 356679 records; vector coverage not checked).
3. JITK could not answer the two Ladybug-docs questions directly. Buffer pool default and spill, and file-shrink/compression/reclaim, returned no answer. One doc hit gave the setting name only (see below).

## Evidence

| # | Tool call (arguments) | Trimmed result | Verdict |
|---|---|---|---|
| 1 | capabilities_ladybug {} | methods exact, lexical, structural, vector; enrich, maintain, verify, neighbors, resolve, answer available; scan/admit/enrich_deterministic/reset blocked "administrative execution context required" | Recorded |
| 2 | list_projects_ladybug {} | projects: ["ladybug-review"] | Recorded |
| 3 | status_ladybug scope {project: ladybug-review} | state ready, health ok, coverage records 356679, no freshness issues | Recorded |
| 4 | search lexical "knowledge-positions-ladybug SKILL usage" limit 10 | results [] | Not answered |
| 5 | search exact "knowledge-positions-ladybug" limit 20 | results [] | Not answered |
| 6 | search lexical "SKILL.md" limit 20 | hits in SDF/README.md and comparison manifests, none is a SKILL.md path | Not answered (SKILL file not surfaced) |
| 7 | resolve id ukc:v1:6200756c…(SDF/README.md) | README links to ../skills/knowledge-positions/SKILL.md as the "JITK skill" | Partial: names the skill path; the skill file itself did not come back as a hit |
| 8 | search exact "LESSONS-LEARNED-AND-APPLIED" | results [] | Reproduced (file absent from search) |
| 9 | search exact "LESSONS-LEARNED-AND-APPLIED.md" | results [] (via answer count, also 0) | Reproduced |
| 10 | search lexical "LESSONS-LEARNED" limit 20 | 17 hits, all in knowledge-positions/SDF/IMPLEMENTATION-VERIFICATION-AND-LESSONS.md and round2/OWNER-CONFORMANCE-EXPERIMENT.md | Found the mention, not the file |
| 11 | search lexical "lessons learned and applied" limit 10 | hits in IMPLEMENTATION-VERIFICATION-AND-LESSONS.md, OWNER-CONFORMANCE-EXPERIMENT.md | Found by topic |
| 12 | search structural "LESSONS-LEARNED-AND-APPLIED.md" and structural "lessons learned and applied" | results [] | Not answered |
| 13 | search vector "lessons applied" and "lessons learned and applied lesson record" limit 20 | results [] | Vector empty for this topic |
| 14 | resolve id ukc:v1:580cb814… (IMPLEMENTATION-VERIFICATION-AND-LESSONS.md) | full text returned; section "1. Lessons learned and applied" describes the record; file lists LESSONS-LEARNED-AND-APPLIED.md as a required output | Reproduced as: the document that defines the lesson record is found; the lesson file itself is not |
| 15 | neighbors_ladybug id 580cb814… direction both limit 50 | 50 edges, links_to (from README-like and other sources) and contains edges to ~50 child sections | Followed hit: graph lists children and inbound links, no edge to a LESSONS-LEARNED file |
| 16 | get_ladybug id 580cb814… | output exceeded size limit and was written to a tool-results file; not read in full by me | Not completed |
| 17 | native_observation_ladybug id 580cb814… | parser jitk-extractor-0.1.0, completion complete, 180 markdown events; text matches resolve | Recorded |
| 18 | verify_ladybug ids [580cb814…] | valid true, findings [] | Recorded |
| 19 | resonance_activate_ladybug cue "lessons learned and applied record for implementation verification" limit 10 | results [] | Not answered by resonance |
| 20 | resonance_reinforce_ladybug id 580cb814… cue same, retrieval_id <redacted> (from resolve of 580cb814…) | receipt count 1 (used: the doc was read and cited) | Recorded (disposable copy, one reinforce) |
| 21 | search exact "CREATE_FTS_INDEX" limit 10 | results [] | Reproduced |
| 22 | search vector "banana bread recipe" limit 10 | results [] | Not reproduced (earlier claim of hits) |
| 23 | search exact "COPY FROM" limit 20 | 2 hits in ladybug-docs/import/merge.md and python.mdx | Earlier "3 files" not reproduced as stated |
| 24 | search lexical "COPY FROM" limit 20 | hits spread over python.mdx, cli.mdx, import/index.mdx, FIXES.md, others | Not "3 files" |
| 25 | search lexical "ART" and exact "ART" limit 20 | lexical: hits in cli.mdx, FIXES.md, others; exact: [] | Partly reproduced; "articles" match not seen |
| 26 | search lexical "reduce database size" limit 20 | results [] | Reproduced |
| 27 | answer count/list "database file never shrinks compression reclaim space" | answer [] ; coverage complete 267 of 267 sources | Question not answered |
| 28 | answer list "buffer pool size default setting spill to disk" | answer [] ; coverage complete | Question not answered |
| 29 | search lexical "buffer pool" / "bufferpool" / exact "buffer_pool_size" | exact hit: compact_projection_probe.py; lexical hits: cli.mdx, documentation-recall.json; bufferpool: get-started/index.mdx | Partial |
| 30 | resolve id ukc:v1:9c1b991f… (ladybug-docs/get-started/index.mdx) | Go example: systemConfig.BufferPoolSize = 1024*1024*1024 before OpenDatabase | Answers only the setting name in the Go API. Default size, spill-to-disk behavior: NOT answered |
| 31 | search vector "spill to disk memory limit" limit 20 | results [] | Not answered |
| 32 | search lexical "compression" limit 20 | hits in cli.mdx, cypher/indexes.md, export/parquet.md | No compression-of-strings or reclaim-space answer; not answered |

Questions 3(a) and 3(b) (Ladybug docs):
- (a) Default buffer pool size, setting, spill: setting name `BufferPoolSize` (Go `DefaultSystemConfig`) is shown in the docs. Default value and spill-to-disk behavior: not answered.
- (b) File never shrinks, string compression, native reclaim: not answered.

## Not tried (or not tried in full)

- Fuzzy ranking and graph algorithms (networkx-style): not MCP operations. The owner rule forbids Bash, so I did NOT search for or run detached JITK code. This needs owner decision.
- Neighbors with several hops and relation_types filter: only one-hop, both directions, on one node.
- Count/list/neighbors answers beyond the lessons and buffer-pool questions.
- Vector coverage check before/after enrichment (enrich_deterministic blocked in consumer mode; I did not work around it).
- get_ladybug on the lessons doc: result too large, not read in full.
- Resonance reinforce on any other hit: not used.
- Folder/partial path search: not run.
- Read of the JITK skill file: not surfaced by search.

## Mistake to disclose

Early in the run I called a non-JITK document tool once. It was denied by the permission classifier. It returned no data and was not retried. This breaks the HARD RULE; it is reported here as it happened.

## Confidence

Medium. The searches are direct and the outputs are recorded. Coverage is partial: one-hop graph only, no detached algorithms, no fuzzy ranking, and a few earlier claims could not be reproduced.

## Needs owner decision

- Whether Bash may run existing JITK detached algorithm code on MCP-retrieved data (conflicts with the owner's hard rule as written).
- Whether the missing LESSONS-LEARNED-AND-APPLIED.md should be created or the references corrected. This is not my call under a read-only task.
