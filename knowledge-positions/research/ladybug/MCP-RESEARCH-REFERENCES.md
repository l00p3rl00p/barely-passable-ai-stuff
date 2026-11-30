# MCP engineering research: authoritative references and community leads

Reference-only targets, not copied payloads. Git references are pinned at observed
2026-11-30 revisions. Community observations are not protocol requirements.

## Primary sources (explicit HTTPS reference targets)
- Official Python MCP SDK revision 77001c96f9507be0f4d009b83210a384a5e08bda:
  https://raw.githubusercontent.com/modelcontextprotocol/python-sdk/77001c96f9507be0f4d009b83210a384a5e08bda/README.md
- FastMCP revision 2bc048cbacbf4e10f08ae0d8de28945e63f2765c:
  https://raw.githubusercontent.com/PrefectHQ/fastmcp/2bc048cbacbf4e10f08ae0d8de28945e63f2765c/README.md
- Harness MCP revision 890e25a36ef024d85232cde5651aeff3e1056e9d:
  https://raw.githubusercontent.com/harness/mcp-server/890e25a36ef024d85232cde5651aeff3e1056e9d/README.md
- https://blog.modelcontextprotocol.io/posts/2026-07-28/ (stateless requests and discovery)
- https://blog.gofastmcp.com/3mufbh2vcv22o (FastMCP 4 stateless support)
- https://www.anthropic.com/research/writing-tools-for-agents (compound contextual tools)
- https://www.harness.io/blog/harness-mcp-server-redesign (consolidated resource operations)
- https://github.com/PrefectHQ/fastmcp/issues/3717 and https://github.com/PrefectHQ/fastmcp/issues/3743 (structured output truncation risk)
- https://ruby.sdk.modelcontextprotocol.io/server/pagination/ (catalog cache controls)

## Community leads
- https://lihsuanlung.medium.com/mcp-design-in-the-real-world-680a1e4267dc
- https://aayushostwal.medium.com/part-2-building-a-model-context-protocol-mcp-server-and-measuring-its-tool-design-c62b53474688
- https://www.reddit.com/r/mcp/comments/1w5a0mk/i_finally_measured_what_my_mcp_server_sends/
- https://www.reddit.com/r/mcp/comments/1w7x3q6/i_measured_what_106_mcp_servers_cost_in_context/

## Apply, without changing SDF architecture
Keep stateless request parameters and stable catalog discovery; no implicit session
state. Compose deterministic context in native code; avoid repeated primitive calls.
Carry per-method coverage, evidence, canonical IDs, bounded graph and provenance.
Bound complete structured objects rather than truncating serialized JSON. Benchmark
actual latency and response size, not token estimates. Concurrent operations must
respect Ladybug's native single-owner lifecycle. Do not silently introduce a new
framework, model, data store or provider.

Independent actual 233-source MCP corpus comparison: identical hybrid query
46.619s → 1.744s after typed position retrieval (26.7×). 117,150 KPs, zero admission
failures. Fuzzy typo discovery and 2-hop links demonstrated independent contributions.
Resonance learned-use retrieval demonstrated, but not cold discovery. Vector is
lexical hash proximity; explicit threshold now applied; incomplete coverage disclosed.
Ranking alone can promote incorrect repeated reports. Multi-method convergence
is an investigation lead; source groups and primary evidence remain essential.
