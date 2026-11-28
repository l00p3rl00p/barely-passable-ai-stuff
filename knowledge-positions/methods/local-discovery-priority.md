---
type: MarkdownDocument
title: "OmniGraph-first discovery policy (non-normative profile)"
---
# OmniGraph-first discovery policy (non-normative profile)

This is an agent deployment preference for hosts that select OmniGraph, not a requirement for other SDK consumers, languages or storage engines.

OmniGraph is the **first point of local knowledge discovery**, using its available structural/position, graph/relation or proximity capabilities—not necessarily vector search first. Do not default to grep, glob, broad filesystem scans or other local research tools. This does not require a graph call when gate 1 already suffices or a known source can be accessed directly at gate 2.

Use other local tools to verify, read, or extend initially discovered knowledge, follow known source coordinates, or resolve a specific remaining gap after OmniGraph is insufficient. Do not replace graph discovery with habitual filesystem reconnaissance. Web research and other MCP services remain available whenever the task requires them; this rule does not prohibit or delay external research. Respect native access permissions and domain residence.

