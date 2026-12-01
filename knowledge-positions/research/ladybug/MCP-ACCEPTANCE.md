# MCP operational acceptance — native skills
Baseline main d78405b38960d008c0cdd29f43cac391eb135348. Candidate retains implementation 0.6.9 and declared SDF 1.4.0 pin; current SDF documentation is 1.5.0. Tested Python 3.12, MCP SDK 2.3.0, Ladybug 0.23.1, Arrow 26.0.1, NetworkX 3.7. No GitHub Actions.

The actual Q gateway reported native connection not configured (gateway 0.6.2, last native 0.6.1). No persistent corpus was available in the execution environment. The established Rust extractor checkout is private and was inaccessible to git clone; cargo was not available. No substitute parser or corpus was introduced. The following tests used a disposable, empty native Ladybug database and real installed executable. They are interface evidence, not corpus acceptance.

| Checklist | Observed status |
|---|---|
| MCP-01 | Partial: pinned SDK; negotiated legacy stdio 2025-11-25 and modern stateless HTTP 2026-07-28 discovery. Full section-level normative audit remains unverified. |
| MCP-02 | Partial: live tool discovery, typed schemas, annotations, capabilities, scope and structured errors exercised; actual evidence outputs await corpus. |
| MCP-03 | Partial: tools, resources, prompts, completions exercised via installed stdio; modern discovery and tool calls via HTTP. Subscriptions, pagination, cancellation, progress applicability not independently audited. |
| MCP-04 | Partial: independent stdio clients across restarts, HTTP discovery and skill call without session ID; real receipt replay across reconnect requires corpus. |
| MCP-05 | Partial: invalid scope, unauthorized maintain apply and HTTP unauthenticated 401; malformed HTTP metadata rejected. Remaining mutation and interruption tests unverified. |
| MCP-06 | Partial: advertised methods and graph algorithms present in live capability response. Real data exercise and full algorithm crosswalk unverified. |
| MCP-07 | Partial: actual hybrid request executed against empty database and disclosed incomplete signals; source-backed compound and multihop tests blocked. |
| MCP-08 | Partial: discovery guidance and ranked empty query tested; real-ranked relevance and evidence comparison blocked. |
| MCP-09 | Blocked: real graph query and coverage comparison require admitted records. |
| MCP-10 | Blocked: original knowledge base unavailable; no-skill cold client tested only on empty native database. No real investigative metrics inferred. |
| MCP-11 | Passed for this change: target explicitly loads generic skill, native resource and tool distribution, packaged copy, guidance and optional skill cue documented. |
| MCP-12 | No-go: partial and blocked requirements above. Full independent corpus acceptance not established. |

## Executed
- Baseline stdio protocol initialization, discovery, capabilities, project, hybrid empty query and invalid scope.
- Built wheel with both skill bundles sourced from the single generic skill directory and target folder; installed wheel into isolated venv.
- `PATH=<venv>/bin:$PATH python tests/test_mcp_skills.py`: passed cold discovery/search, authorization, skill dependency order, resource/returned-file byte equality and SHA-256, prompt/completion, empty activation, rejected fabricated feedback and reconnect stability.
- Modern HTTP: with valid bearer, protocol metadata and MCP method/name headers: server/discover, tools/list and native_skill tool returned HTTP 200 without session ID; missing bearer returned 401; missing mandatory metadata returned 400.
- Skill-aware resonance is the existing explicit source-evidence feedback, with a cue bound to the skill bundle digest. Positive feedback/recall requires a genuine successful source resolution and remains blocked for this run. No new storage, automatic reinforcement, or SkillOpt training.

To complete acceptance, run the same installed client against the intended populated JITK database (not a replacement), validate positive receipt, appropriate compound retrieval, independent source verification, graph, coverage and latency, and independently finish every remaining checklist item. Do not treat this partial report as conformance.
