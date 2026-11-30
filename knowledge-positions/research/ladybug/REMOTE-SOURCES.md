# Web source modes and deterministic context retrieval

The existing MCP scan and rescan accept explicit approved HTTPS URLs and optional
source_mode: ingest or reference. Local source scanning stays native.

- Set JITK_LADYBUG_REMOTE_HOSTS to a comma-separated list of exact trusted hostnames
  (or host:port for explicitly trusted TLS endpoints). Default empty denies remote reads.
- JITK_LADYBUG_SOURCE_MODE=reference sets the default for new HTTPS sources; absent
  defaults to ingest. An explicit request source_mode overrides it. Existing sources
  retain their registered mode; changing mode requires explicit reset/re-admission.
- JITK_LADYBUG_REMOTE_MAX_BYTES defaults to 8 MiB, maximum 64 MiB. Redirects,
  credential-bearing URLs, queries and fragments are rejected. No paid API or crawler.

Example MCP arguments:
```json
{"scope":{"project":"my-project"},"sources":["https://raw.githubusercontent.com/owner/repo/immutable-commit/docs/guide.md"],"source_mode":"reference"}
```
Use scan_ladybug. resolve_ladybug returns the source URL and content-version-verified
span. Reference mode records one canonical position per native unit and native
containment edges; no source bodies or parser payloads retained. The settled extractor
reconstructs the native observation on demand and verifies its stable digest. Resolve
uses typed position and span hash without reparsing. Native ingest retains the existing
emitter representation and also records its external source URL. Both modes verify
current authoritative bytes; remote ingest is not advertised as an offline source cache.

A changed URL fails closed; use a new immutable URL for new content. Remote relative
cross-document links are not yet materialized. Raw HTTPS response bytes are not rendered
browser DOM. Private authenticated repository adapters are not yet implemented.
Reference ranked search considers all scoped source roots by default, fetching each
reference as needed. Default batch_size=20, adjustable per request; batches
continue until the scoped population is exhausted. Result limit defaults to 20
and controls returned matches, not search coverage; callers can request more.
Only explicit caller candidate_limit or remote_limit restricts source coverage;
remote_limit=0 disables remote fetches. Report partial coverage if a limit excludes
sources or a source fails verification. Coverage provides sources_considered,
sources_searched, matching_sources, returned_results and results_truncated.
Matching source counts are complete only when source coverage is complete; they
are not counts of all matching Knowledge Positions. Offline full-text discovery
is unavailable.
Actual fetches may use a small request-local transient cache, never a persistent copy.
Full lifecycle and protocol conformance remain no-go pending complete independent tests.

## Deterministic context (without MCP or an LLM)
```python
context = kit.search_context("How are native parser events preserved?", {
    "methods": ["ranked", "fuzzy", "vector", "resonance"],
    "hops": 2, "node_limit": 40, "edge_limit": 60, "limit": 8
})
```
Same code behind search_ladybug method hybrid. The response contains per-method scores
and fusion contributions, source groups, graph views, verified bounded excerpts where
available, and explicit coverage gaps. Signal convergence is a reason to investigate,
not a probability of truth. Vector profile is a deterministic lexical hash, not an
embedding model; resonance requires independently observed use, not synthetic signals.
Graph paths exclude stale endpoints and report partial coverage. No extra persisted
index or mandatory model calls.

## Evidence
Actual TLS test exercises default reference and explicit ingest, exact resolution,
verified source excerpts, reference physical no-body check, stale rejection, and remote
budget. Earlier Loomyn independent repeat: 11 files, 23,113 positions, 23,102 edges;
18.66 MB native, 9.08 MB reference; warm median 91.88 vs 369.76 ms; cold 108.45 vs
335.60 ms; 84/84 verified spans. Native public operation seam and experimental remote
connector fetch, not wire-to-wire. No source copy remained during remote retrieval.

## Native source inventory

Call `list_sources_ladybug` with the existing project scope, or use the local
`list_sources` operation. This read-only extension deterministically returns
the existing native JReceipt source tags and registered JConfig remote locators,
sorted by source key. Each entry reports key, locator, mode, kind, admitted
version, position count and admission state. Local locators are root-relative;
an unadmitted remote registration is explicitly marked registered_pending.
No filesystem walk, extraction, remote request, enrichment, payload copy or
additional persistent registry is involved. Scan/rescan remain the existing
admission operations; standalone removal and safe mode conversion are not
provided by this inventory operation.

Acceptance checks: empty inventory; local and remote tags in stable order;
reference and ingest modes distinguished; pending registration distinguished;
listing works without source access; actual MCP discovery and invocation.
