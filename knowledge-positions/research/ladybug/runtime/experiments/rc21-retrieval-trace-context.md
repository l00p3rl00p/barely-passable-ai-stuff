# RC2.1 retrieval trace vs returned context

2026-12-29 (Eastern); implementation `7e6b46dbfb1182a07383bc923788200e7e8bd4c8`. Existing new disposable parser test domain `rc21-parser-test`, not any older knowledge domain. No source reads outside MCP, knowledge writes, or changes to retrieval code.

## Procedure
- Apply native tracing filter `off,jitk_ladybug::mcp=trace,jitk_ladybug::retrieval=trace` (0.902 s), clear trace (0.769 s).
- Submit one request: query `what is set during drag start`, method `hybrid`, scope project `rc21-parser-test`, options `deduplicate:true`. No narrowing or additional discovery. Elapsed MCP call 11.860 s.
- Read trace (1.856 s); disable trace (0.457 s); disabled confirmed by receipt.
- Compare exact native response payload in trace with the MCP returned text; parse both independently and compare full structured objects.

## Actual result
Four trace events: dispatch; completion (native 9,696 ms, partial); full response payload; retrieval summary (10,248 ms, answered true).
**Exact text and structured object equality.** Both payloads 908,857 characters, with 242 KPs, 49 full evidence texts and 53 deduplicated references. All returned fields are present at the native MCP response boundary. No discrepancy between traced payload and the received payload was observed.

| Returned field | Serialized JSON value characters |
|---|---:|
| results | 684,637 |
| pagination | 35,392 |
| searcher_note | 507 |
| coverage | 952 |
| graph | 159,912 |
| context | 24,231 |
| verification | 182 |
| deduplication | 272 |
| retrieval_receipt | 271 |
| database | 23 |
| database_binding | 66 |

The table measures JSON values, not keys/separators or model tokens. It does not equate every field outside results with dirt.

### Observed unnecessary/repeated operational reporting
- The returned response includes `graph.combinatrix` with 17 individual algorithm runtime measurements, first-stage time and candidate elapsed time; `context.page_finish_ms` and graph neighborhood time are also sent. Example fuzzy 7290.662667 ms. Operational timings belong in diagnostics, not ordinary knowledge response.
- Pagination method groups contain 438 KP ID occurrences, all already in the 242 returned results. Source groups contain another 242 KP ID occurrences, all already returned. These are repeated operational/group representations; distinguish any useful method/source associations from the repeated identifier representation before removal.
- Graph algorithm results contain 844 ID occurrences (338 distinct; 430 occurrences refer to already-returned KPs). Graph edges are 251 actual recorded links (95,823 JSON value characters); do not classify those links or graph discoveries as dirt by default.
- Per-result `signals` total 87,357 JSON value characters; fields include scores, method ranks, vector metrics and profile input. Retain meaningful provenance/contributions and assess whether detailed implementation metadata belongs only in trace.

The trace intentionally contains the full response as a diagnostic capture. That is not proof that KPs are wrongly stored in trace or that operational metadata is persisted in canonical KPs. This experiment proves the outgoing native response contains both operational information and knowledge, even though prior storage separation was implemented. The MCP returns the outgoing payload unchanged for this call. It does not establish the final model token count.

## Decision
Investigate response construction and return only knowledge, necessary provenance, and concise actionable controls by default; retain operational detail in trace. Preserve real graph knowledge and retrieval breadth. No algorithm or implementation change made by this experiment.
