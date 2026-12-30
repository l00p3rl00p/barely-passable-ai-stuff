# Engineering incident: Economics of Action not retrieved

**Source:** Owner-supplied Duet engineering report from Claude Code Remote Control transcript, "December 2026 agent fixes consolidation", session e88164dd-93ff-4817-97e7-921d8f7a3156 (Sonnet). Date: 2026-12-30, ET. Duet ran nothing on the Mac; all observations are transcript-derived. Not reproduced by the consolidation agent. Installed JITK revision is unverified.

## Exact calls and outcomes

| ET | Tool or action | Observed result |
|---|---|---|
| 2:03 PM | OmniGraph skill; native MCP `graphs`, `health`, `schema`, `queries`; JITK adapter `list_projects_omnigraph` | Graphs `dev`, `knowledge`; health OK; adapter returned **projects: []**, completed. Knowledge Positions schema and stored queries advertised. |
| 2:03 PM | Direct reads of cluster/config/policy files and serve.sh (secrets filtered) | Ollama `nomic-embed-text` provider at 127.0.0.1:11434 and graph's embedding_provider are commented out; cluster-no-embeddings11192026.yaml exists. Native `search` described as semantic + full-text; `search_fallback` lexical-hash-512 proximity + full-text, requires vector plus text. |
| 2:04 PM | OmniGraph CLI at /opt/homebrew/bin/omnigraph, validate scratch copy at $TMPDIR/og-preview with agentfixes graph | First blocked by Fact-Forcing Gate warning on scratch directory removal; identical resend validated 95 resources, 178 dependency edges and 3 warnings on default-denied external Blob ingress. No graph write. |
| 2:05 PM | Grep writer source at ~/.omnigraph/cluster/kp_omnigraph | config.py:18 defaults KP_GRAPH to knowledge; store.py loads /graphs/{GRAPH}/load/ndjson?mode=merge&branch=main. AgentFixes loads require correct target configuration. |
| 2:08 PM | JITK skill; select Ladybug search/list/resolve and JITK OmniGraph search | Loaded but did not call capabilities_omnigraph, search_omnigraph, resolve_ladybug. |
| 2:09 PM | `mcp__jitk-knowledge__list_projects_ladybug {}` | jitk-knowledge, jitk-knowledge.lbdb, binding 0dcf2cf5…3079; about 6 s. |
| 2:09:40 PM | `mcp__jitk-knowledge__search_ladybug`, exact arguments below | No return. |
| 2:09 PM | `mcp__omnigraph__query`, exact arguments below | 0 rows, exhaustive true, ranking rrf; branch main; graph commit hb1.01MB0M05EQ4TB1KRF7H1V3BEZW.7.01MB0SBD1BQ6FX4T0T3YM9P0JV; about 3 s. |
| 2:09 PM | ripgrep exact command below | Two files found, neither opened. |
| 2:18:24 PM | Background pending Ladybug task kb0uj0drr | Waiting 8m44s since invocation; no answer. |
| 2:18:31 PM | TaskStop kb0uj0drr; session paused | 8m51s since invocation; MCP server cancellation not confirmed. |

Ladybug request:
```json
{"method":"hybrid","options":{"deduplicate":true,"limit":8,"methods":["lexical","fuzzy","semantic_vector","ngram_vector"],"verification":"candidate"},"query":"Economics of Action and Jitk Execution to manage the backlog of work","scope":{"project":"jitk-knowledge"}}
```

Native OmniGraph request:
```json
{"graph":"knowledge","name":"search","params":{"q":"Economics of Action and Jitk Execution"}}
```

Filesystem command:
```sh
rg -l -i 'economics of action|jitk[ -]execution' ~/.claude/skills/ ~/Developer/github ~/Developer/AgentFixes ~/Developer/transfer -g '*.md' -L
```

Reported hits: knowledge-positions/SDF/TOKEN-NOMICS-OF-AGENTIC-ORCHESTRATION.md and knowledge-positions/research/ladybug/runtime/evidence/kp-writer-reconciliation/RED-TEAM-REMEDIATION-CHECKLIST.md. Neither opened. The literal pattern misses "Executing with JITK".

## Versions and boundaries

- Native OmniGraph server 0.18.1, internal schema 20, source d0d3d7ea56faafbd8ec3edf9993180b1239fc961; CLI 0.18.1, serves internal schemas v14–v20, HTTP contract 0.14.
- AgentFixes OmniGraph skill metadata 0.15.0, internal schema 16, HTTP contract 0.14. Compatibility not checked.
- Ladybug JITK and knowledge-positions MCP versions/capabilities NOT checked. Python versus Rust runtime unknown.
- The search against OmniGraph went through its own native MCP, not the JITK adapter or a direct connection. The JITK adapter's project inventory was empty; its search was not called. CLI/config reads were setup checks, not retrieval; no write to OmniGraph.

## Unresolved findings and reported proposed checks

1. Ladybug request never returned. A prior buffer-exhaustion problem is reported in the JITK channel, but neither cause nor stalled algorithm nor actual cancellation is established. Inspect server traces/capabilities and isolate each method with time-bounded observation; lexical first solely in isolation, not a proposed hybrid-order change.
2. OmniGraph JITK adapter lists no projects. Count-only inventory, endpoint/graph routing, admission of SDF/Papers, and actual coverage not checked. Do not assume empty graph or wrong route.
3. Native query returned zero rows with exhaustive true; disabled embedding configuration reported. Native lexical capability not exercised; whether the stored semantic/full-text query falls back without embeddings is unknown.
4. Direct source search located relevant files; agent did not use them. The current Token-nomics SDF chapter and Paper III are the authoritative targets; EXECUTING-WITH-JITK.md is a compatibility link page, independently observed in the Git checkout, not an MCP retrieval proof.
5. Writer default graph and skill-version drift are additional reported constraints, not established root causes.

Owner has deferred OmniGraph diagnosis. No additional investigation, implementation, deployment or defect closure authorized by this report; preserve for future OPS-04 acceptance. See [review incident entry](REVIEW-2026-12-29.md#retrieval-incident-evidence--owner-supplied-claude-report-2026-12-30).
