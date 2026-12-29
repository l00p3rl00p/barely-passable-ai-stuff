# JITK retrieval capability — discovery and experimental handoff

**Date:** 2026-12-28  
**Repository:** `l00p3rl00p/barely-passable-ai-stuff`  
**Branch:** `release`  
**Verified branch head:** [`52d5c31e927d4add582d0b2f38de107319c76154`](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/52d5c31e927d4add582d0b2f38de107319c76154)

## 1. Scope and evidence boundary

Reuse the completed retrieval experiments. Eleven of twelve existing Ladybug search invocation patterns returned KPs; the twelfth, Resonance, executed without error but had no matching learned-use evidence. No execution errors occurred in the corrected twelve-call pass. This proves the existing MCP invocation patterns, not that the proposed replacement Rust libraries have been integrated or tested. OmniGraph retrieval was not executed. The running MCP is older than the release source. No retrieval-switch implementation was committed.

The exact original raw request/response transcripts were not recoverable from prior-chat retrieval. The JSON below reconstructs executable requests from recorded method names, queries, scope and options; it is not represented as a verbatim wire capture. All twelve corrected timings and result counts are preserved. Additional options explicitly recovered from earlier passes are identified separately. Do not infer missing flags or native library calls from a successful result.

## 2. Delivery sequence and engineering constraints

1. Add required Rust dependencies, reusing existing dependencies; place them correctly and Red Team them.
2. Implement individual retrieval methods as direct established capability invocations against selected storage; verify each independently.
3. Expose individual algorithms, including graph and Resonance, through MCP; support read storage switching, required inputs, optional flags and actionable errors.
4. Implement Just-in-Time Search as default Combinatrix only after individual capabilities work.
5. Remove superseded handwritten algorithms and unnecessary installation workarounds.
6. Resolve Cargo lockfiles.
7. Initiate one integrated build and verification; deliver an installable revision.

Use Rust, established libraries and native provider capabilities. Keep one universal writer and one storage selection mechanism for read/write. JITK communicates with storage MCPs, not native storage engines directly. Provider MCPs may own native engines. Generic computational libraries may operate on values returned by any selected provider. Never silently fall back to another provider or algorithm. Return missing-input errors naming available input-producing methods; do not automatically run prerequisites. Do not invent a ranking or Resonance algorithm. No new branch, shadow store, database reset or additional service is required. The immediate implementation priority is step 3; do not prematurely implement Combinatrix or start a build before the integrated candidate is ready.

## 3. Live environment and tool discovery

Connected tool namespace: `mcp__Q_JITK__`.

- `mcp__Q_JITK__capabilities_ladybug({})` executed successfully.
- Running implementation `0.7.0-alpha.1`, SDF `1.9.0`, spec revision `4ff7d7442d0875f8842d53a45fc35a857d0823ca`.
- Destination Ladybug; lbug `0.23.1`; DB version `0.24.0`; workspace enabled; database `jitk-knowledge.lbdb`.
- Binding `0dcf2cf52e738c93f93d74c30a13709ba8773855c23618d92ea790ffd2f83079`.
- 282 native offered functions; no extensions loaded.
- Search tool: `mcp__Q_JITK__search_ladybug` (provider wire tool `search_ladybug`).
- Scope: `{"project":"jitk-knowledge"}`. This selects a domain, not a provider.
- No read-provider selector or storage-MCP discovery was exposed by the live implementation. The existing release writer has a Ladybug/OmniGraph switch; the search dispatch does not.
- Other discovered tools: `native_guide_ladybug` (intent help/find/connect/reset/replace, optional target), `native_list_databases_ladybug`, `native_observation_ladybug`, `native_working_set_ladybug`, `resonance_activate_ladybug`, `resonance_reinforce_ladybug`, `native_retrieval_feedback_ladybug` (all prefixed with `mcp__Q_JITK__` in ChatGPT).

## 4. Twelve corrected search invocations

Invoke `mcp__Q_JITK__search_ladybug` separately with each JSON object. Do not submit the entire collection as a single search. All use limit 3. The identity and source key are real observed values, not placeholders.

### 4.1 exact

```json
{
  "scope": {
    "project": "jitk-knowledge"
  },
  "method": "exact",
  "query": "ukc:v1:05806e54f64faaed6e28b7c4fae084ab78cc72557a3852ae94b9e571652cf1ca",
  "options": {
    "limit": 3
  }
}
```

**Observed:** 1574 ms; 1 KPs; outcome `completed`; errors `[]`. Native identity lookup; release basic() uses Ladybug MATCH on id/sourceKey/name.

### 4.2 structural

```json
{
  "scope": {
    "project": "jitk-knowledge"
  },
  "method": "structural",
  "query": "remote/0b2af3fbf6f7b1b6374b1188eeedc9ad1db921a5c28458bbf3219cb836d28c72/mcp_seam.py",
  "options": {
    "limit": 3
  }
}
```

**Observed:** 1127 ms; 3 KPs; outcome `completed`; errors `[]`. Native source-key lookup; release basic() uses exact sourceKey equality, not a filename substring.

### 4.3 vector

```json
{
  "scope": {
    "project": "jitk-knowledge"
  },
  "method": "vector",
  "query": "knowledge position",
  "options": {
    "limit": 3,
    "metric": "cosine"
  }
}
```

**Observed:** 950 ms; 3 KPs; outcome `partial`; errors `[]`. Existing native/vector retrieval path; legacy unenriched vectors and candidate bound. New vector library integration not demonstrated.

### 4.4 ngram_vector

```json
{
  "scope": {
    "project": "jitk-knowledge"
  },
  "method": "ngram_vector",
  "query": "knowledge position",
  "options": {
    "limit": 3,
    "metric": "cosine"
  }
}
```

**Observed:** 993 ms; 3 KPs; outcome `partial`; errors `[]`. Existing n-gram vector path; candidate bound. Replacement library not demonstrated.

### 4.5 semantic_vector

```json
{
  "scope": {
    "project": "jitk-knowledge"
  },
  "method": "semantic_vector",
  "query": "knowledge position",
  "options": {
    "limit": 3,
    "metric": "cosine"
  }
}
```

**Observed:** 1029 ms; 3 KPs; outcome `partial`; errors `[]`. Existing semantic vector path; candidate bound. Model2Vec is a source dependency; exact live algorithm linkage not independently verified.

### 4.6 fuzzy

```json
{
  "scope": {
    "project": "jitk-knowledge"
  },
  "method": "fuzzy",
  "query": "knowlege positon",
  "options": {
    "limit": 3,
    "threshold": 0.7
  }
}
```

**Observed:** 1102 ms; 3 KPs; outcome `partial`; errors `[]`. Existing fuzzy path; reference-only native text and token budget. Release source now invokes RapidFuzz, but live binary predates that change.

### 4.7 token_overlap

```json
{
  "scope": {
    "project": "jitk-knowledge"
  },
  "method": "token_overlap",
  "query": "knowledge position",
  "options": {
    "limit": 3,
    "threshold": 0.1
  }
}
```

**Observed:** 1493 ms; 3 KPs; outcome `partial`; errors `[]`. Existing token overlap path; contextual evidence changed/reference-only/token budget. Replacement similarity library not demonstrated.

### 4.8 resonance

```json
{
  "scope": {
    "project": "jitk-knowledge"
  },
  "method": "resonance",
  "query": "knowledge position",
  "options": {
    "limit": 3
  }
}
```

**Observed:** 729 ms; 0 KPs; outcome `partial`; errors `[]`. Existing learned-use retrieval; no matching evidence. Not an execution failure.

### 4.9 graph

```json
{
  "scope": {
    "project": "jitk-knowledge"
  },
  "method": "graph",
  "query": "ukc:v1:05806e54f64faaed6e28b7c4fae084ab78cc72557a3852ae94b9e571652cf1ca",
  "options": {
    "limit": 3,
    "hops": 1,
    "direction": "both"
  }
}
```

**Observed:** 698 ms; 3 KPs; outcome `completed`; errors `[]`. Existing graph traversal; returned seed and neighbors. New graph library integration not demonstrated.

### 4.10 lexical

```json
{
  "scope": {
    "project": "jitk-knowledge"
  },
  "method": "lexical",
  "query": "knowledge position",
  "options": {
    "limit": 3
  }
}
```

**Observed:** 5158 ms; 3 KPs; outcome `partial`; errors `[]`. Existing lexical path; reference-only/contextual evidence changed. Release basic() contains native string predicates; Ripgrep library replacement not demonstrated.

### 4.11 ranked

```json
{
  "scope": {
    "project": "jitk-knowledge"
  },
  "method": "ranked",
  "query": "knowledge position",
  "options": {
    "limit": 3
  }
}
```

**Observed:** 3059 ms; 3 KPs; outcome `partial`; errors `[]`. Existing ranked original-content path; native_output_has_no_searchable_text/source_changed. Established ranking library replacement not demonstrated.

### 4.12 hybrid

```json
{
  "scope": {
    "project": "jitk-knowledge"
  },
  "method": "hybrid",
  "query": "knowledge position",
  "options": {
    "limit": 3
  }
}
```

**Observed:** 1380 ms; 3 KPs; outcome `partial`; errors `[]`. Existing custom reciprocal-rank fusion; missing resonance evidence and vector candidate bounds. Not the proposed Combinatrix.

### Corrected-pass result matrix

| Method | ms | KPs | Outcome |
|---|---:|---:|---|
| exact | 1574 | 1 | completed |
| structural | 1127 | 3 | completed |
| vector | 950 | 3 | partial |
| ngram_vector | 993 | 3 | partial |
| semantic_vector | 1029 | 3 | partial |
| fuzzy | 1102 | 3 | partial |
| token_overlap | 1493 | 3 | partial |
| resonance | 729 | 0 | partial |
| graph | 698 | 3 | completed |
| lexical | 5158 | 3 | partial |
| ranked | 3059 | 3 | partial |
| hybrid | 1380 | 3 | partial |

`partial` is a coverage qualification, not an invocation failure. Preserve the original evidence qualifications; do not relabel a missing input or missing learned-use event as an algorithm execution failure. Returned KPs are not proof of relevance or replacement-library correctness.

## 5. Earlier experiments and corrected inputs

Initial pass used `query:"knowledge position"`, `options:{"limit":3}`, same scope and tool, changing only `method`.

| Method | ms | KPs | Outcome / observation |
|---|---:|---:|---|
| fuzzy | 3243 | 3 | partial; score 1; reference-only text/token budget |
| exact | 1510 | 0 | completed; natural-language query not an identity |
| structural | 867 | 0 | completed; natural-language query not a source key |
| vector | 1395 | 3 | partial; legacy unenriched vectors/candidate bounds |
| ngram_vector | 1316 | 3 | partial; candidate bounds |
| semantic_vector | 1067 | 3 | partial; candidate bounds |
| token_overlap | 2258 | 3 | partial; text budget/reference-only |
| resonance | 598 | 0 | partial; no matching learned-use evidence |
| graph | 855 | 0 | invalid_identity / unknown_id |
| lexical | 5501 | 3 | partial; reference-only/contextual evidence changed |
| ranked | 3547 | 3 | partial; 60 sources, 48 considered, 34 searched; source_changed/native_output_has_no_searchable_text |
| hybrid | 802 | 3 | partial; missing resonance evidence/vector bounds |

Second/third passes corrected inputs instead of changing algorithms:

- Exact: known identity from section 4, limit 3: 1149 ms, completed, 1 KP.
- Structural: filename alone, 785 ms, completed, 0; full source key, 944 ms, completed, 3. Use the full key.
- Graph: known identity, `options:{"limit":3,"hops":1,"direction":"both","node_limit":20,"edge_limit":30}`: 1560 ms, completed, 3; graph view was null. This is a separate response defect.
- Fuzzy: `query:"knowlege positon",options:{"limit":3,"threshold":0.7,"verification":"candidate"}`: 1443 ms, partial, 3; originals not read.
- Semantic vector: cosine and candidate verification, limit 3: 713 ms, partial, 3.

Graph returned the seed plus these observed IDs:

```
ukc:v1:25032f9c3217ce8a67b96b38a9928159174fcf79db0aefb8db65aa04ff293c54
ukc:v1:2da0a4c44af3ad417590d29907ff304927a14d687ca4ed813aed3869e7ff01df
```

Release search options discovered in source: `limit`, `candidate_limit`, `threshold`, `verification` (`original`/`candidate`), `cursor`, `kind`, `source_prefix`, `batch_size`, `remote_limit`, `metric`, `hops`, `direction`, `relation_types`, `node_limit`, `edge_limit`, `methods`. Vector metrics: cosine (default), distance, dot_product, inner_product. Existing default limit 50, max 200; candidate bound 200. These are existing implementation flags, not a mandate to reproduce arbitrary bounds in replacement algorithms. Discover native library/provider-specific required inputs and flags.

## 6. Resonance — outstanding issue and discovery

Six required capability families: case-based reasoning, experience replay, associative memory, learning to rank, spreading activation, temporal reinforcement/decay. Candidate Lucid Core 0.6.5 (ACT-R/MINERVA2 identified in prior investigation); engram/HIPPMEM/adaptive_memory alternatives were not verified. No evidence that Lucid Core covers all six or that it is integrated. Verify actual native API requirements before implementation.

Live direct activation:

Tool: `mcp__Q_JITK__resonance_activate_ladybug`

```json
{"scope":{"project":"jitk-knowledge"},"cue":"knowledge position","limit":5}
```

Observed completed, empty results, complete coverage, profile `daily-bucket-v1`, scoring date `2026-12-28`, receipt `9d51d8a0b6e889c80736e2a7ada9ec15`. This distinguishes absence of matching learned-use evidence from a failed invocation.

Live status showed 103 retrieval operations: search 98, native observation 1, resolve 4. Returned evidence: verified_source 4, verified_passage 36, native_observation 1, lead_only 13, no_evidence 49. Caller feedback: external_fallback 31, independent_verification 2, jitk_sufficient 15; reported 48, unreported 55 (46.6% reported). Window 103, max 4096, since owner process Dec 26 23:46Z. Outcome capture exists; this does not establish per-KP learned-use capture.

Discovered mutation schemas (not executed; do not fabricate evidence):

- `mcp__Q_JITK__resonance_reinforce_ladybug`: scope, cue, id, retrieval_id, optional request_id. Requires real resolved useful evidence.
- `mcp__Q_JITK__native_retrieval_feedback_ladybug`: scope, event_id (32 hex), outcome (`jitk_sufficient`, `independent_verification`, `external_fallback`).

Existing release `resonance_hits` reads JUse and uses custom math approximately `ln(sum n/sqrt(1+elapsed_days))+ln(cosine(cue,query))`. Do not preserve this as the desired replacement algorithm. Discover each library algorithm's native input contract, map existing KP values/associations/events, mathematically derive missing inputs where legitimate, capture only what cannot be derived, and invoke the library's algorithm. Never invent use events or implement a new resonance scoring formula. Verify with actual useful retrieval feedback and subsequent activation; no reinforcement or feedback mutation occurred during these experiments.

## 7. Library and dependency inventory

Source locations relative to repository:

- `knowledge-positions/languages/rust/universal-extractor/Cargo.toml` (universal bundle; blob `f07a8424ee44e815754f6225343fd283cd6d444d`)
- `knowledge-positions/research/ladybug/runtime/Cargo.toml` (runtime; blob `d4a7853e68c22c55b664031fec49b68dc58a4e2b`)

| Capability | Existing/proposed dependency | Evidence status |
|---|---|---|
| Exact/structural | lbug 0.23.1 native queries in provider | Existing invocation tested; route through provider MCP |
| Vector | native vector capability; linfa-nn 0.9 candidate | Existing invocation tested; candidate dependency unverified |
| Semantic | model2vec-rs 0.6.0, onig; native vector retrieval | Dependency exists; replacement invocation not independently tested |
| N-gram | existing n-gram vector implementation; established vector library needed | Existing invocation tested; no proven replacement API |
| Fuzzy | rapidfuzz 0.5 | Direct call committed; not compiled/live-tested |
| Token similarity | difflib 0.4, strsim 0.11 candidates | Manifest entries, not verified invocation |
| Lexical | grep 0.3 (Ripgrep library family) | Manifest entry; historical ripgrep CLI experiment, Rust invocation unverified |
| Ranked | tantivy 0.27 default-features=false candidate | Manifest entry, API/version/features unverified |
| Graph | petgraph 0.8; raphtory 0.19.8 optional | Manifest entries; native algorithms not tested; Raphtory GPL-3 licensing review outstanding |
| Resonance | lucid-core 0.6 candidate | Manifest entry; six-capability coverage and native calls unverified |
| Parallel execution | rayon 1 candidate | Manifest entry; no Combinatrix implementation proven |
| External providers | Semble, Trouve, Codebase Memory | Intended MCP providers, not Cargo search engines; exact native tool names and setup still need authoritative discovery |

Do not treat these candidate versions as validated dependency resolutions. Cargo lockfiles were not updated for the new dependencies. Earlier `trouve-search 4.13` entry was removed from the universal manifest at current head in favor of external MCP provider use. Earlier raphtory 0.17 entry was changed to optional 0.19.8. Reuse existing libraries rather than adding duplicates. Resolve licenses, actual crate versions, feature flags, APIs and lockfiles before integrated build.

Existing runtime dependencies include `rmcp 3.13.0` (server, transport-io, transport-streamable-http-server, elicitation, request-state; no client feature in inspected manifest), `ureq 3.6` (json, rustls), `tokio 1.54.1`, `serde_json 1.0.157` (preserve_order, float_roundtrip), `serde 1.0.230`, `jsonschema 0.65`, `tracing 0.1`, `tracing-subscriber 0.3` (json, env-filter), `lbug 0.23.1`, `model2vec-rs 0.6.0`, `jitk-access`, `jitk-universal-extractor`, `jitk-knowledge-writer`, `jitk-ladybug-writer`. Universal bundle also has `xberg 1.1.0`, `okf-core 0.3.0`, existing native writer dependencies. The universal bundle's direct native storage dependencies remain an architectural issue; do not reproduce that coupling in new retrieval code.

Model configuration: canonical model `minishlab/potion-base-8M`, revision `bf8b056651a2c21b8d2565580b8569da283cab23`, digest `e894d7bca4ea79148bc7294370eae5b1fee1e0deff4dad689c3e9729b41802b4`, legacy vector space `ladybug-model2vec-0.11.0-e894d7bca4ea79148bc7294370eae5b1fee1e0deff4dad689c3e9729b41802b4`, 256 dimensions. Preserve vector-space compatibility; do not silently substitute embeddings.

## 8. Storage switching — source inspection and implementation boundary

Existing `knowledge-positions/languages/rust/universal-extractor/bundle.env` (blob `1c5579f0e966bb3f57f2e37d7a4606ec29190de1`) contains OmniGraph settings:

```dotenv
OMNIGRAPH_MCP_URL=http://127.0.0.1:8765/mcp
OMNIGRAPH_GRAPH=knowledge
OMNIGRAPH_BRANCH=main
OMNIGRAPH_MCP_REQUEST_BYTES=65536
```

Token is supplied outside the file (`OMNIGRAPH_TOKEN`); do not embed credentials. These are inspected configuration values, not verified live OmniGraph endpoint settings. Other historical ports existed; use the configured endpoint, not a guessed port. `JITK_STORAGE` selects `ladybug` or `omnigraph`; runtime defaults to Ladybug. `JITK_DB`, `JITK_HOME`, `JITK_MCP_WORKSPACE`, `JITK_PARSER_CONFIG` are existing runtime settings. Do not stop unrelated database owners or alter storage contents for a retrieval upgrade.

Relevant inspected runtime code under `knowledge-positions/research/ladybug/runtime/src/`:

- `bundle.rs`: `check()` validates storage selection; `omnigraph()` checks JITK_STORAGE; `to_omnigraph()` invokes bundle writer and explicitly reports that server search does not read OmniGraph.
- `mcp.rs` blob `6fe605ac67157c7b9ee9e694ac9444220445a`: `tools_for()` around lines 106–148 constructs search schema; `capabilities()` around 169–240 describes methods; `validate()` around 269–309 validates against advertised schema; `search_domains()` around 326–355 handles multiple Ladybug domains; `dispatch()` line 625 calls `crate::search::search(db,a)`; `IdleMcp::call_tool()` around 1262 opens a Ladybug DB before dispatch. Correct the entry boundary so remote provider retrieval does not require opening a local Ladybug database.
- `search.rs` current inspected blob `162f8ad138c75bda8511fda3ab1a4de31593e9bf`: twelve METHODS, DEFAULT_HYBRID structural/ngram_vector/semantic_vector/resonance, native basic queries, custom retrieval logic. Do not preserve custom hybrid as Combinatrix.
- `service.rs`: existing MCP HTTP transport patterns, `owner_post()`, `owner_agent()`, cross-database `tools/call` forwarding around lines 223–254. The local owner is stateless; external provider session requirements must be discovered rather than assumed identical.
- `main.rs` blob `3c2221bf7d0a7855ab9038bcc6d056a8d8994820`: help describes JITK_STORAGE as write-only.
- `knowledge-positions/languages/rust/universal-extractor/src/omnigraph.rs`: existing writer creates `OmniGraph::new(setting("OMNIGRAPH_MCP_URL")?, &setting("OMNIGRAPH_TOKEN")?, setting("OMNIGRAPH_GRAPH")?, setting("OMNIGRAPH_BRANCH")?, setting("OMNIGRAPH_MCP_REQUEST_BYTES")?.parse()?)`, then read_held and publish. Reuse established transport/configuration where appropriate; do not invent a separate provider configuration.

### Intended public interface (design, not compiled code)

```json
{"question":"knowledge position","method":"fuzzy","storage":"omnigraph","options":{"threshold":0.7,"limit":20}}
```

Preserve domain scope independently of provider selection. Explicit storage wins; omitted storage uses the same configured JITK_STORAGE default as writing. Discover provider MCP tools and schemas; map each established capability to actual provider tool or library invocation. Pass provider-specific flags and required inputs; return native evidence and provenance. Do not assume all providers expose `search_ladybug` or a common native query language.

```rust
// Illustrative contract only: registries below are proposed types, not existing APIs.
pub async fn search(request: SearchRequest, capabilities: &CapabilityRegistry,
                    storage: &StorageRegistry) -> anyhow::Result<serde_json::Value> {
    let selected = selected_storage(request.storage.as_deref())?;
    let provider = storage.connect(&selected).await?;
    let capability = capabilities.get(&request.method)?;
    capability.invoke(&provider, &request.question, &request.options).await
}
```

Implement actual registries/transport and native adapters, not this pseudocode alone. Expose capabilities for selected storage with actual required inputs, optional flags, availability, and actionable errors. Example missing input: graph.shortest_path requires start_id/end_id; suggest exact/structural/semantic_vector to obtain IDs only when those methods are available. No automatic prerequisite calls.

## 9. Graph and Combinatrix details

Existing `graph.rs` inspected blob `24a81f8bd0567a0a976e0737aa2078fd06` contains custom BFS/DFS, reachability, shortest path, topological sort, cycle, edge DFS, components, bipartite, MST, union-find. Existing algorithm names include shortest_path, dfs, reachable, topological_sort, cycle, connected_components/union_find, bipartite, flood_fill, minimum_spanning_forest, ancestors, descendants, bfs/neighborhood. Expose individual established native/library algorithms with actual input schemas; the one-hop graph experiment does not verify every algorithm. Earlier graph view patch `77f2c4f57741bf29f3bbdb71c5784af9e53cf7e1` assigns graph_view=view, not live verified.

Combinatrix is later: parallel independently proven constituent methods, vector-first/lexical-last strategy, assemble heterogeneous native KPs, spans, related evidence and provenance. Do not write a new ranking engine. Existing hybrid uses sequential custom reciprocal-rank fusion and is not the accepted design. Public `just_in_time_search(question, storage)` should be the default composition; individual `search(question, method, storage)` remains independently callable. Do not implement composition before individual methods are established.

## 10. GitHub evidence and historical work

All links point to the actual repository; commit identifiers below were recorded in prior work. Current head was rechecked live. Other historical commits were not re-fetched in this handoff.

| Commit | Change / evidence |
|---|---|
| [8d8777061cb4e280309fa1f9f3a66abadb67b48c](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/8d8777061cb4e280309fa1f9f3a66abadb67b48c) | Add rapidfuzz 0.5 runtime dependency |
| [095f560e3bfc02d6311d6430b228d715ce9b4d7f](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/095f560e3bfc02d6311d6430b228d715ce9b4d7f) | Replace handwritten similarity primitive with RapidFuzz; token aggregation remains |
| [d369818ac274c00a553c3b8f7fcc01c77b536370](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/d369818ac274c00a553c3b8f7fcc01c77b536370) | Add similarity test/lockfile artifact workflow; premature build rejected |
| [5e117833ca76e73635b587c1cf574d93cf4e4c7a](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/5e117833ca76e73635b587c1cf574d93cf4e4c7a) | Initial candidate dependencies in wrong manifest |
| [871f99bf76c906b556649f267c599148d123e214](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/871f99bf76c906b556649f267c599148d123e214) | Move candidates to universal bundle; optional Raphtory |
| [a54ff09d540c75e901a6fe81c55392a99c8517f3](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/a54ff09d540c75e901a6fe81c55392a99c8517f3) | Remove runtime candidate block except temporary RapidFuzz |
| [52d5c31e927d4add582d0b2f38de107319c76154](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/52d5c31e927d4add582d0b2f38de107319c76154) | Remove trouve-search dependency; external provider comment; current head |
| [332c6e24a2a704e022dd08bb6e85640abbb1c9fe](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/332c6e24a2a704e022dd08bb6e85640abbb1c9fe) | Historical Python lexical retrieval evidence (R029) |
| [9c04b389e750c75441a722c25d0f5a9d50eb9d09](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/9c04b389e750c75441a722c25d0f5a9d50eb9d09) | Historical temporal working set, revision comparison without new KPs |
| [e2d50bb801668338390b841d396789eb5e80f1af](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/e2d50bb801668338390b841d396789eb5e80f1af) | Main checklist, Just-in-Time Search composition contract |

Actual release RapidFuzz primitive:

```rust
rapidfuzz::distance::indel::normalized_similarity(a.iter().copied(), b.iter().copied())
```

Historical R029 command (Python integration, not desired Rust implementation):

```bash
rg --no-config --json -i -F -w -- "$query"
```

Admitted native text on stdin, UTF-8 offsets mapped to KPs, lexical last with bounded candidates. Use Ripgrep grep libraries in Rust, not a new CLI subprocess implementation. `knowledge-positions/RUST-CAPABILITY-RECONCILIATION.md` records R005 lexical, R006 fuzzy, R012 graph, R013 resonance, R015–18 Semble, R028 prepared Semble indexes, R029 lexical. Historical temporal working-set input: `{"temporal":{"id":"<selected source KP>","revisions":["<full SHA>","<full SHA>"],"needle":"<optional literal>"}}`.

### Actions and install evidence

- [Run 52330199581](https://github.com/l00p3rl00p/barely-passable-ai-stuff/actions/runs/52330199581), job 161861172311: historical RC1 build/package/publish success at commit `4f20974a9f927ea7fc6140784813e8bd6df2ecc2`; user rejected RC1 as not accepted. Not evidence for retrieval replacements.
- [Run 52343690966](https://github.com/l00p3rl00p/barely-passable-ai-stuff/actions/runs/52343690966): historical Homebrew attempt cancelled, formula 404.
- [Run 52376437907](https://github.com/l00p3rl00p/barely-passable-ai-stuff/actions/runs/52376437907): historical candidate verification, last observed queued; final result not recovered.
- No new build or commit occurred during the twelve-call corrected experiments. No verified Actions run for the complete replacement retrieval bundle exists in the recovered record.

Existing installation mechanism (only after selecting a verified new revision; this is a template, not a ready candidate):

```bash
cd ~/developer/github/barely-passable-ai-stuff
git fetch origin release:refs/remotes/origin/release && \
  JITK_INSTALL_MODE=local bash <(git show origin/release:knowledge-positions/research/ladybug/runtime/upgrade-q-jitk-workspace.sh) \
  "$PWD" release <VERIFIED_NEW_COMMIT>
```

Replace the placeholder with the accepted revision before execution. Existing installer has had lockfile, model preflight, and service ownership defects; do not add more workarounds. Preserve existing data/config/credentials/registrations. Use one integrated build and verify the actual installed MCP identity and capability execution. Current head is not the requested corrected candidate.

## 11. Remaining work and acceptance

- Complete actual direct invocation adapters and provider-independent MCP routing. Discover actual OmniGraph tools via its configured MCP; do not require a separate ChatGPT connection. Semble/Trouve/Codebase Memory native index/search commands remain unverified; do not rely on earlier speculative command names.
- Advertise every established individual method, graph and Resonance algorithm with native input requirements and options. Remove superseded custom code when replacements are verified.
- Preserve eleven successful invocation patterns as regression fixtures; rerun against the new installed implementation to verify actual replacement wiring, not to rediscover input formats. Run corresponding supported capabilities against OmniGraph using its real IDs/source keys and same knowledge where available. Record provider, algorithm, library/version, exact arguments, result count, coverage, errors and latency. Do not confuse provider-specific identities with portable IDs without evidence.
- Resolve Resonance missing evidence through legitimate observed useful retrieval; verify native algorithm input mapping and actual execution separately.
- Compose Combinatrix after constituent verification, resolve lockfiles, run one integrated build, and deliver exact install revision and command.

**Handoff disposition:** discovery and existing invocation experiments are reusable. New library integration, provider switching, individual graph/Resonance algorithm exposure, Combinatrix, lockfile resolution and integrated acceptance remain outstanding. No claim of completed implementation is made.
