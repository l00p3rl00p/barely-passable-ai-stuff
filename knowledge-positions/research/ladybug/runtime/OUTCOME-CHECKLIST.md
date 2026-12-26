# Rust application outcome checklist (section 3 of the Python-Rust parity spec)

Checked 2026-12-26 at code 62b0b0b7 plus uncommitted changes (the repository working tree had 9 modified files when checked; this check changed none of them). The binary is `jitk-ladybug 0.7.0-alpha.1`, built 14:55 UTC; its build commit was not confirmed, so it may reflect the uncommitted changes. Each verdict was checked by calls to the Rust MCP binary on a disposable test database with 5 sources (paper-2.md, extract.rs, x.xlsx, p.pdf, c.md), compared against the original files. Semantic results use a stand-in model. The call log lists every call with trimmed output, and full outputs are kept alongside it. "Stored test" means the current test run log (58 passed, 21 failed).

This is a record of outcomes, not a to-do list. "Yes" means completely shown; every "No" has its reason. Call numbers refer to the log of that run, which is not stored here.

| Outcome | Accomplished | Kind of No | Evidence, or why not |
|---|---|---|---|
| Question and answer | No | Not there | `answer_ladybug` returns only deterministic count, list, get, resolve and neighbors results, with no answer text. The limitation case (call 050, count of "beta" by lexical, value null) returns no leads. |
| Strong answer | No | Not there | No operation reports an evidence-supported strength judgement. `answer_ladybug` says it is not a general answer. |
| Knowledge outcomes | No | Not there | No operation classifies or serves the five outcomes (immediate, expanded, generative, transferable, ephemeral). `get` returns only the touch number (call 097, lifecycle touch 2). |
| Independent retrieval: exact | Yes | - | Call 004: "Alpha" returns the heading and the section, span [2,7], which matches c.md. |
| Independent retrieval: lexical | No | Right answer, labelled partial | Hits for "beta", "epsilon", "words" (calls 005, 006, 019) and "retrieval" in the PDF (call 107) were checked against the originals and are correct. Every call still returns outcome partial with coverage complete false, citing "reference-only sources", although export (call 003) lists all five sources as ingest. |
| Independent retrieval: structural | Yes | - | Call 014: query "c.md" with kind "paragraph" returns exactly the two c.md paragraphs, spans [9,25] and [27,46], complete. Calls 012, 013 and 015 (no kind) returned 0, so the kind option is required. |
| Independent retrieval: fuzzy | No | Wrong or incomplete result | Calls 007 and 010: a typo query returns the c.md document KP, not the paragraph KP "third epsilon words" (present, call 019). Outcome partial; limitation "use ranked". |
| Independent retrieval: token overlap | No | Wrong or incomplete result | Calls 008 and 009: "third epsilon words" returns only the c.md document KP (score 0.375); the paragraph KP is missing. Outcome partial. |
| Independent retrieval: vector | No | Right answer, labelled partial | Call 016: top hits correct, but outcome partial with limitations "unenriched scoped records lack legacy vectors" and "vector candidate result bound reached". |
| Independent retrieval: n-gram vector | No | Right answer, labelled partial | Call 017: top hit correct (paragraph, score 1.0). Paging in one server process returns 15 distinct over three pages. Every call is outcome partial: "candidate result bound reached". |
| Independent retrieval: semantic vector | No | Not tried here | Call 018 returns hits, but the envelope says "semantic model unavailable; configure pinned local artifact". The advertised profiles (call 001) have no semantic space. Stored test `similarity::tests::semantic_query_matches_python_float32` FAILED. The real pinned model was not available to test. |
| Independent retrieval: ranked | No | Wrong or incomplete result | Passages are correct: hits carry the matching text in evidence.text with its byte_span (calls 022, 027, paging run pgr1), and the KPs around each passage in positions (e.g. the paragraph inside the PDF passage, span [297,321]). Incomplete: `sources_searched` is 4 of 5, limitation "native_output_has_no_searchable_text". The unsearched source is x.xlsx: its only string is "Cell text", and a ranked search for "Cell text" returns hits only from extract.rs and paper-2.md (call pgx). |
| Independent retrieval: graph (search method) | Yes | - | Call 026: query = paragraph id, hops 1, both directions, returns the paragraph and its source (c.md), matching the neighbourhood check in call 028; complete. |
| Independent retrieval: resonance | Yes | - | Calls 068 to 071: reinforce recorded (count 1); activate with the same cue returns the paragraph, span [9,25]; an unrelated cue returns empty; resonance search returns the paragraph, complete. Stored test `resonance_ranking_for_the_python_oracle` is ignored, not run. |
| Independent retrieval: Semble | No | Not there | Call 021: method "semble" is refused, "not an advertised method"; it is absent from the method list in call 001 and tools/list. |
| Independent retrieval: hybrid | No | Right answer, labelled partial | Selected combination works: call 025 (lexical plus n-gram) has the correct top hit and per-method contributions, but the envelope is partial (candidate bound, lexical label). The default set is a separate problem; see "Hybrid retrieval". |
| Composable computation | Yes | - | Chain on the same KPs with no model inference: structural search ids (call 014) into working set (calls 073 to 075), into neighbors (call 029), into resolve (call 059). No separate mathematical operation was exercised. |
| Hybrid retrieval | No | Not tried here | The default combination (call 072) returns no semantic hits and is outcome partial ("semantic model unavailable"); it needs the real semantic model to test. Selectable combinations work (call 025). |
| Graph: bfs | Yes | - | Call 030: from the c.md source, layers are source; P2, group, P1, section; heading. Matches the 5-edge subgraph in call 029. |
| Graph: dfs | Yes | - | Call 031: preorder source, P2, group, P1, section, heading, a valid depth-first order over the same subgraph. |
| Graph: shortest_path | Yes | - | Call 032: source to heading = [source, section, heading] (2 hops). Call 046 (reverse) is correct. Call 044 (paragraph P1 to heading, no path) returns null with outcome partial and "no path in bounded returned graph", which is the honest bounded answer. |
| Graph: reachable | Yes | - | Call 033: source reaches heading (true). Call 045: paragraph P1 does not reach heading (false). |
| Graph: topological_sort | Yes | - | Call 034: source first; section before heading; valid order for the DAG. |
| Graph: union_find | Yes | - | Call 035: one group of all six c.md KPs, which is the component checked by hand. |
| Graph: cycle | Yes | - | Call 037: no cycle in the tree, returns []. Call 095, after the test enrichment of call 076 added a derived_from edge from P1 to itself, returns [[P1, P1]]. The only cycle is a length-1 self-loop. |
| Graph: connected_components | Yes | - | Call 036: one component of six KPs, as in call 035. |
| Graph: bipartite | Yes | - | Call 038: true on the tree. Call 096: false once the self-loop exists. Both answers are correct. |
| Graph: flood_fill | Yes | - | Call 039: root component = all six c.md KPs. |
| Graph: minimum_spanning_forest | Yes | - | Call 040: five unit-cost edges connect the six KPs as a spanning tree. |
| Graph: ancestors | Yes | - | Call 043: ancestors of heading = [source, section]. |
| Graph: descendants | Yes | - | Call 041: descendants of source = P2, group, P1, section, heading. Same set via answer in call 061. |
| Graph: neighborhood | Yes | - | Call 042: one hop from source = source, P2, group, P1, section. Call 028: one hop from P1 = P1 and source. |
| Working sets | Yes | - | Call 073: group_by kind gives paragraph 2, group 1, heading 1, section 1, source 1. Call 074: left-only 2, right-only 1, intersection 1, as expected. Call 075: kind filter returns the two paragraphs, induced edges none, as expected. |
| Structured answers: count | No | Wrong or incomplete result | Calls 048 (exact "Alpha" = 2) and 049 (structural "c.md" = 6, later 7 after call 088) are correct and complete. Call 050 (lexical "beta") returns value null with complete false, which is correct, but leads are []. The spec requires leads when the answer cannot be supported. |
| Structured answers: list | No | Wrong or incomplete result | Calls 051 and 064 return IDs with leads []. The kind option is ignored: calls 053 and 062 return the same heading and section for kind heading and kind paragraph, and call 063 returns six positions of mixed kinds for kind paragraph. The limit is labelled partial (call 054), which is correct. |
| Structured answers: get | Yes | - | Calls 055 to 058 return the record, span, outgoing relations and evidence. Relations agree with neighbors (call 029). Options.okf returns a document (call 097). |
| Structured answers: resolve | Yes | - | Call 059 and answer call 060: the paragraph resolves to the bytes "first beta words" (base64 matches), span [9,25]. The span SHA-256 equals the recomputed hash of those bytes. The source SHA matches c.md. |
| Structured answers: neighbors | Yes | - | Call 061: answer neighbors (descendants) returns typed edges, complete. Same edges as calls 028 and 029. |
| Semantic retrieval | No | Not tried here | Same as "independent retrieval: semantic vector". Hits come from the stand-in model while the envelope reports the pinned model unavailable. Stored test `semantic_query_matches_python_float32` FAILED. |
| Semble retrieval | No | Not there | Same as "independent retrieval: Semble". The method is not offered. |
| Continuation | Yes | - | Within one server process: n-gram 15 distinct over 3 pages, matching stable at 15, has_more false at the end; hybrid 16 distinct over 4 pages; ranked 3 distinct over 3 pages. Caveat: a cursor sent to a new process fails with retrieval_cursor_expired (calls 065, 067), because each call here starts a new server. |
| Evidence | No | Wrong or incomplete result | Calls 082 and 085: verify_ladybug returns projection_mismatch conflicts for the source KPs of c.md, paper-2.md and extract.rs (name and author hash), valid false. Paragraph KPs verify valid (call 084). Stored test `forged_name_or_author_hash_is_refused` FAILED. Resolve hashes are correct (call 059). |
| Admission and lifecycle | No | Wrong or incomplete result | Call 088: rescanning the unchanged c.md returned changed 1 and added a new docling KP (c.md went from 6 to 7 positions). Stored tests `admit::tests::extractor_change_readmits_unchanged_source` and `admit::acceptance::corpus_read_back_and_repeat_admission` FAILED (the latter on pdf, pptx and xlsx extraction). Positive: five sources admitted, 277 records (call 002), parser observation (call 103), deterministic enrichment no_op (call 087). |
| Enrichment and resonance | No | Wrong or incomplete result | Enrichment works live: call 076 accepted a discovery with a verbatim quote, call 077 reads it back, call 078 refuses a quote not in the original. Stored test `admit::acceptance::replay_accepts_and_preserves_enrichment` FAILED ("deterministic enrichment advanced nothing"). Resonance alone is Yes (see its row). |
| Maintenance and coverage | No | Wrong or incomplete result | Calls 081 and 083 report healthy with zero findings and coverage. Calls 082 and 085 report identity conflicts on three source KPs that the audit does not report (identity_mismatch 0). Stored test `mcp::identity_tests::spec_revision_matches_repository` FAILED (SDF pin). |
| Domain and authorization | No | Not tried here | Calls 098 and 099: one project, explicit routing. Call 100: an unknown project is refused (invalid_scope). Not exercised: a second domain, isolation between domains, and authorization. Creating a second database was out of bounds. |
| Import and export | No | Wrong or incomplete result | Export works (call 003: five sources with versions). OKF: call 097 returns data.okf with type SourceUnit and an x-ukc block, but the Markdown body does not contain the source sentence. Round trip is not demonstrated: a rescan of an unchanged source is not a no-op (call 088). |
| Operational experience | No | Not tried here | The MCP starts and answers, status works (call 002), and errors are structured (calls 001, 100, 101). Installation, recovery after restart and resource management were not exercised. Stored test `spec_revision_matches_repository` FAILED. |
| Measurement | No | Not there | No OpenTelemetry output is visible through the MCP. `logging_status` (call 102) shows owner-local tracing disabled with 0 events. No OpenTelemetry crate appears in the runtime source (grep, not a run). |
| Remaining established capabilities | No | Not tried here | Catch-all row. The Python inventory was not enumerated, so completeness cannot be shown. |

## No rows by kind

Not there (6):
- Question and answer
- Strong answer
- Knowledge outcomes
- Independent retrieval: Semble
- Semble retrieval
- Measurement

Right answer, labelled partial (4):
- Independent retrieval: lexical
- Independent retrieval: vector
- Independent retrieval: n-gram vector
- Independent retrieval: hybrid

Wrong or incomplete result (10):
- Independent retrieval: fuzzy
- Independent retrieval: token overlap
- Independent retrieval: ranked
- Structured answers: count
- Structured answers: list
- Evidence
- Admission and lifecycle
- Enrichment and resonance
- Maintenance and coverage
- Import and export

Not tried here (6):
- Independent retrieval: semantic vector
- Hybrid retrieval (the default set needs the real semantic model)
- Semantic retrieval
- Domain and authorization
- Operational experience
- Remaining established capabilities

## Totals

- Entries: 50 (18 single rows; Independent retrieval split into 13; Graph split into 14; Structured answers split into 5).
- Accomplished (Yes): 24.
- Not accomplished (No): 26, by kind: Not there 6; Right answer, labelled partial 4; Wrong or incomplete result 10; Not tried here 6.
