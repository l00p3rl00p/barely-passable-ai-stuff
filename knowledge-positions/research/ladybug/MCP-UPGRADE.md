# Ladybug operational MCP 0.4.0 — release evidence

SDF target: 1.4.0, 98779dbfadb4bd3d51485045a8b49207b42cc184.
Official MCP repository 1f91d4918d3ac1bcba1ecfa06832c2ef1429994c; SDK 2.3.0; 2026-07-28 protocol and legacy negotiation.
No extractor, emitter, KP writer, storage schema or enrichment architecture changes.

## Use
- Unknown topic: search_ladybug scope {"project":"..."} query natural-language question, method ranked, options {"limit":5}. Existing root text is ranked by bounded, deterministic term relevance with morphology, source/title matches and a small disclosed heuristic expansion vocabulary. It is not an embedding, semantic oracle, or native FTS index. Each verified excerpt includes root canonical ID, authoritative source/version, byte span and SHA-256. Separate rejected leads identify stale or unverifiable sources; never treat them as evidence. No persistent search index or payload copy.
- Known identity: exact; known structural path: structural; typo: fuzzy; tokens: token_overlap; compatible enriched vectors: vector. Hybrid combines explicitly chosen methods and optional graph expansion. Literal lexical remains explicit fallback, not automatic.
- neighbors_ladybug filters support hops 1–3, relation and direction filters, algorithm and target, bounded result graph. NetworkX operates on returned native graph, not another persisted graph. No-path in a bounded view is not global absence.
- Resource and reusable investigation prompt exposed through standard MCP discovery, prompt completion for method. Stateless signed retrieval receipts use native operational JConfig metadata; reset invalidates previous receipts (currently project-wide, including selected reset). Scope and authorization still apply.
- No requirement to use every method for each question. Prefer a useful first response, then follow the evidence. A ranked report is not proof of truth; obtain original primary source, compare provenance, version and actual executed results before accepting a claim.

## Observed evidence
- Native stdio contract suite: seven tests passed (scope, authorization, discovery, retries, reset, evidence, actual loopback transport). Independent test: modern raw HTTP 2026-07-28 server/discover, tools/call, resources/list and prompts/list passed without initialize or session header, fresh client for each request. No paid APIs.
- Independent real MCP fixture: ranked source/excerpt and exact byte hash; stale text rejected; fuzzy serialization typo; ranked + graph expansion; no-hit case. Additional ranked acceptance test in test_ranked_mcp.py.
- Initial real-corpus run, 173k positions: 0.5–0.9 seconds per natural-language question, verified text immediately; full-text search and vector documentation reached; memory documentation reached. Shrinkage, duplicate text and erased-text ranking needed refinement. This is a discovery improvement, not a 5/5 truth claim.
- Current SDF all-checklist acceptance remains NO-GO. Independent one-record trial found both native markdown text and root lexical value via public readback; exact physical duplication remains to be verified. No storage architecture change attempted. Native physical shrink not proven. Full protocol optionality matrix, all algorithms, holdouts, modern cross-process receipt and complete checklist remain independently unverified. 
