# Ladybug Python implementation for Knowledge Positions — operational closeout

**16 December 2026 · Archived for reference · Python implementation retired**

This decision covers the Python MCP and runtime with their existing [Rust extractor adapter](native-adapter/main.rs). The independent Rust rewrite remains active. Its behavior under these workloads has yet to be measured.

After extensive testing, we could retrieve and verify individual sources, but could not sustain reliable domain-wide retrieval on the workloads tested. We are ending this implementation effort because the time needed to isolate and correct the remaining failures exceeds the engineering time we are prepared to invest. We are moving the next Knowledge Positions evaluation to OmniGraph. This decision applies to this implementation and workload. The database engine's independent limits remain unproven.

## What we retained

- [Complete repository snapshot](https://github.com/l00p3rl00p/barely-passable-ai-stuff/tree/7a65a15e3829cc737d5b21b5dfdc146878585896/knowledge-positions/research/ladybug) including source, tests, installer, runbook, [lessons learned](LESSONS-LEARNED-AND-APPLIED.md) and [MCP acceptance history](MCP-ACCEPTANCE.md). No implementation files were removed.
- Native MCP reported 0.6.34rc5. The [recorded installer revision](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/8077896d3fb0866bc5e193d2e711918c655be934) precedes the archive snapshot. The runtime reports a version, not a commit. The proposed 0.6.21 rollback was never confirmed live. We did not establish a first failing release.
- The Q JITK gateway remains a separate project. [0.6.17 source](https://github.com/l00p3rl00p/quatrus-scratchpad/tree/52cfaadf5122fb71f93bd4ed464c9be61b933f7b/jitk/ladybug/gateway) and the [0.6.12 experiment](https://github.com/l00p3rl00p/quatrus-scratchpad/commit/527d44a6fc646d103e30e2cf60ff8c54b6dc3b16) remain available. Site version 21 was republished after the version 22 experiment. The existing plugin subsequently reported 0.6.17, connected, and 26 native tools.

## Evidence from 15–16 December

| Live operation | Observed outcome |
| --- | --- |
| Gateway and native discovery | Intermittent upstream tools/call and notifications/initialized timeouts. Capabilities, tool discovery and database listing also succeeded on later calls. The older gateway did not eliminate the failures. |
| Two public references in a fresh domain | GitHub Requests README and IANA Example Domains both admitted. Ranked retrieval and original resolution returned exact matching source hashes. |
| Existing 251-source engineering domain | A source-filtered ranked search retrieved the scanner-to-neuron checklist and resolved the original with matching SHA-256. This establishes targeted retrieval only. |
| Larger reference workload | Ranked search continued reporting running for over 15 minutes. Subsequent polling returned retrieval_cursor_expired. The cause of that delay remains unknown. |
| 29-source manuscript domain | Both retrieval_lexical and unclassified ranked failures returned native_buffer_pool_exhausted. The error recurred on individual document searches, including PDFs. A text source still returned a verified passage. Exact name searches missed a known passage. The small control domain remained accessible. |

## Engineering findings and limits

[Audit code at the recorded revision](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/8077896d3fb0866bc5e193d2e711918c655be934/knowledge-positions/research/ladybug/jitk_ladybug.py#L1663-L1690) groups whole sources around a 20,000-row target. A single source can exceed it. One inventory entry reported 48,046 admitted positions. Active audit rows and actual memory consumption were not measured. The snapshot requests record data, candidate input, assessment and three vectors. If populated, 512 + 512 + 256 float32 elements occupy 5,120 bytes per row before overhead. This arithmetic does not establish native pool occupancy.

Full status invokes maintenance. Summary status follows a separate path. Ordinary search also has its own [retrieval phases](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/8077896d3fb0866bc5e193d2e711918c655be934/knowledge-positions/research/ladybug/retrieval.py#L347-L350). Reported audit failures during maintenance and refresh warrant investigation. We did not establish which read or write first exhausted the pool, whether memory leaked, or whether the earlier gateway timeouts share this cause.

The installer can create an initial domain when no selection, default file or existing database is found. We found no evidence that it replaced an existing domain. Prefer explicit domain creation separate from software installation.

## Final Mac investigation — reported findings

The investigator reported checkpoint warnings, continued writes and a write-ahead log (WAL) of roughly 105 MB for jitk-handar. Treat the WAL as potentially containing committed changes absent from the main file. Never discard it manually. This archive records the software and findings only.

The proposed sequence is that audit reads put pressure on the configured 1 GiB buffer pool, a checkpoint cannot obtain enough memory, and subsequent operations continue to fail as the WAL grows. The investigation did not isolate the triggering operation, measure memory retention, establish unbounded WAL growth or show that only a restart restores service. An unclassified search error does not identify the failing query.

For future testing, separate database buffer usage from process memory and correlate read, write and checkpoint events by time. Exercise an oversized source, verify recovery after checkpoint failure and test whether writes should pause. Compare paged vector reads and split-source audits with the original integrity checks. Neither a language change nor a larger pool has been demonstrated to cure the failure.

## Acceptance criteria for the next implementation

Repeat the small control and large workloads through the native MCP and the same gateway. Include a single oversized source, repeated domain-wide searches, concurrent refresh, cold and warm runs, and recovery after a failed query. Measure latency, time to first evidence, native pool and process memory separately. Verify original source identity and coverage, including partial and expired results. Require the MCP to perform discovery, ranking and resolution without client-side document enumeration. Test bounded reads and deferred vector loading against audit integrity before treating either as a fix.

OmniGraph is the next candidate for evaluation. No migration or acceptance is implied.
