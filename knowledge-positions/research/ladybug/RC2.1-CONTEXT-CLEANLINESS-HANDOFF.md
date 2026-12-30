# RC2.1 — context cleanliness investigation and next-chat handoff

## Starting point

Runtime `0.7.0-rc.2.1`, implementation `7e6b46dbfb1182a07383bc923788200e7e8bd4c8`, branch `rc2.1-tracing`. The owner installed this implementation. [Release handoff](RC2.1-RELEASE-HANDOFF.md) records the acceptance tests and exceptions. The release is not tagged; do not imply all tests passed. No new implementation change was made for context cleanliness.

Use the **new disposable `rc21-parser-test` database**, not an older possibly dirty database. Keep original question `what is set during drag start`, hybrid retrieval and deduplication enabled for comparison, with no assumed source filter. Do not read Gridstack outside JITK.

## Governing meaning

Dirty context is information not needed to constitute or use the knowledge being retrieved. Do not equate currently non-answering KPs with dirt: they may support future, expansive, generative, transferable or ephemeral knowledge. Execution timings are legitimate temporal knowledge for Trace and Core, and can be retrieved when investigating JITK itself; their unnecessary inclusion in a Gridstack response is dirt. Preserve operational knowledge at its appropriate destination. Do not delete knowledge or change the retrieval algorithm to reduce response size.

Three changes must remain distinguished: separating operational information from knowledge; removing inherited restrictions that suppressed legitimate evidence; and lossless repeated-evidence deduplication. The latter was verified. The response-size increase after restriction removal does not measure the effect of operational separation by itself.

## Actual evidence

[Repeated A/B experiment](RC2.1-RELEASE-HANDOFF.md#final-candidate-drag-start-ab): 242 identical ordered KPs, identical non-evidence metadata, 102/102 text occurrences reconstructed exactly; evidence bytes 528,839 to 370,691 (29.9% reduction); receipt characters 1,064,465 to 908,869 (14.62% reduction). Earlier readable file sizes: before inherited evidence restrictions were removed 695,427 bytes, after removal 1,222,736 bytes, after deduplication 1,073,067 bytes. All three full-domain readable captures report 242 results, but the first had restricted evidence. Readable file size is not identical to native response characters.

[Trace experiment](runtime/experiments/rc21-retrieval-trace-context.md) at `db314638a5a21f184d8b788f58d866f6a5fca3ed`: one exact query, 11.860 s end-to-end. Native response in trace and MCP response matched exactly character for character and as structured objects (908,857 chars; 242 KPs; 49 full texts; 53 references). The trace deliberately captures the full response; that is not itself dirt or a storage defect. The result proves incomplete response-level separation, not dirty stored KPs. Neither the gateway nor the client added the observed operational fields after the native response was produced. Exact model-context token count was not measured. Trace was disabled after the experiment.

## Examination — actual trace values, verified against exact candidate code

| Item | Serialized JSON value characters | Disposition |
|---|---:|---|
| Algorithm timings/first-stage metrics (Combinatrix), graph neighborhood time, page finish time, vector diagnostics | approximately 933 | Confirmed operational information in an unrelated knowledge response. Preserve as operational/temporal knowledge in Trace/Core; avoid routinely returning it. About 0.1% of total. |
| Source groups | 22,699 | **Entirely derivable from returned KPs.** Source, IDs, and sorted union of matched methods are recomputed by `finish` from the response rows. All 242 IDs appear again. About 2.5%; no distinct knowledge is introduced. Candidate for a simple omission or compact representation subject to preserving caller behavior. |
| Pagination method groups | 34,778 | 438 ID occurrences, all among returned KPs. But method groups hold actual independently selected page membership, method order, offsets, matching counts and continuation cursors. A KP may appear due to another algorithm even when outside a given method's selected page. Matched methods alone do not reconstruct that selection. **Do not remove wholesale**; distinguish actionable continuation information from repeated ID representation. |
| Per-KP signals | 87,357 | Preserve algorithm contributions, meaningful scores/ranks, cues and profile/metric provenance where needed. `Fuse.accept` already repeats the first score in the top-level score, and method membership in matched_methods and signals; the full signals collection is not proven dirt. Vector raw and normalized values can differ, so do not eliminate them on assumption. Repeated implementation labels and metrics are further candidates, not measured removable bytes. |
| Graph algorithm results | 63,377 | 844 ID occurrences; 338 distinct; 181 of those IDs already occur in KP results, **157 distinct IDs do not**. Components, forest, cycle and bipartite outcomes convey structural information beyond per-KP method membership. Preserve graph knowledge, including additional identities. Do not remove wholesale. |
| Graph edges | 95,823 | 251 recorded links; real graph knowledge and evidence. Preserve. |
| KPs and evidence | 684,637 for the result collection, including signals | Preserve legitimate KPs, evidence and provenance. Evidence-only deduplication is already opt-in and lossless. |

**Conclusion:** The confirmed operational leak is small (~0.1%). In addition, the source-group representation is proven fully redundant (~2.5%). Combined, these account for approximately 23,632 JSON value characters, or 2.6% of the response, not a measured post-cleanup response. The larger 34.8K pagination, 87.4K signals, and 63.4K graph algorithm fields are mixtures of repeated representation and distinct useful information. Do not label all of them as dirt. No proof of massive operational contamination of KPs or a giant reduction from operational separation has been established.

### Source-backed mechanism

All paths below are relative to `knowledge-positions/research/ladybug/runtime/src/` at the exact installed implementation commit.

- [search.rs L95–125](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/7e6b46dbfb1182a07383bc923788200e7e8bd4c8/knowledge-positions/research/ladybug/runtime/src/search.rs#L95-L125): vector metrics, raw score, profile cohort and diagnostics.
- [search.rs L175–190](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/7e6b46dbfb1182a07383bc923788200e7e8bd4c8/knowledge-positions/research/ladybug/runtime/src/search.rs#L175-L190): transient fused result assembly; adds matched methods, score and signals. These are not evidence of fields persisted inside the stored KP.
- [search.rs L254–290](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/7e6b46dbfb1182a07383bc923788200e7e8bd4c8/knowledge-positions/research/ladybug/runtime/src/search.rs#L254-L290): independently selects each method page and builds per-method ID lists, offsets and cursors, then returns the union once.
- [search.rs L416–461](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/7e6b46dbfb1182a07383bc923788200e7e8bd4c8/knowledge-positions/research/ladybug/runtime/src/search.rs#L416-L461): captures timings, lexical/fuzzy cues and per-method rank.
- [search.rs L715–756](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/7e6b46dbfb1182a07383bc923788200e7e8bd4c8/knowledge-positions/research/ladybug/runtime/src/search.rs#L715-L756): constructs source groups solely from results, combines knowledge with context diagnostics and timing in outgoing response.
- [graph.rs L244–292](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/7e6b46dbfb1182a07383bc923788200e7e8bd4c8/knowledge-positions/research/ladybug/runtime/src/graph.rs#L244-L292): actual graph edge collection and algorithm outcomes plus neighborhood timing.
- [mcp.rs L815–818](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/7e6b46dbfb1182a07383bc923788200e7e8bd4c8/knowledge-positions/research/ladybug/runtime/src/mcp.rs#L815-L818): dispatch/completion logging and response payload trace.

The response-level source analysis and previously saved trace measurements support these findings. The full raw trace from the earlier call was no longer in the temporary tool state at the time of this review; do not imply a second exact trace comparison, new retrieval, or new dirty-database audit was performed.

## Next chat: smallest meaningful increment

- Start with this handoff and the two linked experiments. Do not restart the release audit or use older domains.
- Preserve the distinction between operational knowledge and the knowledge response. Preserve Trace/Core's operational temporal records and verify their actual destination rather than assume it.
- Use a deterministic comparison on a single trace and native response for the exact same query. Establish the compact/clean candidate representation using the existing mechanisms. Start with confirmed operational leakage and the fully derivable source groups. Measure actual character and evidence-byte changes. Keep actionable pagination, uncertainty/coverage, graph discoveries, provenance and every KP. Verify all original evidence is still recoverable.
- If compacting pagination or signals, preserve independent method pages, method order, cursors, rank/score semantics and distinct knowledge; demonstrate equivalence rather than removing entire fields. Avoid redesign, custom algorithms and unrelated fixes.
- Save the experiment and its actual receipts/timings, distinguish source-backed findings from live validation, and report results before expanding scope. Do not tag the release or install a new build without owner direction.

