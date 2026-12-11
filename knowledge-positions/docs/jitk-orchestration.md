---
type: MarkdownDocument
title: "Orchestration using Just-in-Time Knowledge"
---
# Orchestration using Just-in-Time Knowledge

[Framework](../SDF/README.md) · [Retrieval and investigative loop](../methods/retrieval.md) · [Operational MCP template](operational-mcp-template.md) · [Lifecycle](../core/lifecycle.md)

Orchestration is an implementation and application concern: it organizes how available intelligence, knowledge, deterministic computation and execution capabilities are used to achieve an outcome. It is not another Knowledge Position dimension, a second knowledge store, a required model, or a mandatory runtime architecture.

## Implementation phases — overlapping emphases, not hard boundaries

Phase 1 establishes functional SDF realization using ordinary native capabilities. Phase 2 improves an implementation through deliberate target-specific specialization and optimization. Phase 3 (working definition) applies the realized knowledge capabilities within actual work, including integration with host agents, applications, deterministic workflows and other tools. Orchestration is a cross-phase implementation activity, not an exclusive Phase 3 responsibility. These are useful emphases, not compulsory sequential release gates: orchestration may inform or accompany Phase 1, an effective native optimization may already exist, and experience in an application may expose a Phase 1 correctness gap. All applicable SDF contracts remain authoritative. The historical Core/JIT and evolution adoption phases in Paper I are a related but distinct description of knowledge maturation.

## Orchestration is about outcomes

Use the human's mission, intent and required outcome to determine the necessary work. Access existing knowledge when it is relevant to a decision or execution. Prefer ordinary deterministic mechanisms for known computation, routing, verification and state transitions; use intelligence for judgment, discovery, interpretation and unresolved decisions. There is no required sequence or number of model calls, agents, retrieval methods, enrichment events or reviews.

The common MCP operations are callable by scripts, applications and agents. They can be used individually, together, or within existing native orchestration mechanisms. Native capabilities and target-specific execution remain behind the appropriate implementation boundaries. Do not add an orchestrator just to reproduce existing sufficient behavior. A workflow may use JITK without implementing Knowledge Positions; KP implementations offer common identity and composable access across methods.

| Work need | Example of using JITK |
|---|---|
| Known factual question | Native answer, exact lookup or resolve; stop when supported. |
| Ambiguous or exploratory question | Choose individual or composite retrieval methods, compare contextual evidence, follow promising relations, verify selected original spans. |
| Engineering decision | Retrieve established requirements and decisions; reuse applicable native capabilities; execute and observe the smallest meaningful change. |
| Multiple agents or steps | Hand off mission, relevant evidence and canonical KP identities rather than repeatedly transferring all prior context. Reuse settled decisions where applicable. |
| New useful discovery during work | Optionally admit a qualified finding under the existing touch and evidence lifecycle; no quota or compulsory enrichment. |
| Outcome verification | Use actual evidence and proportionate deterministic checks; revisit a decision when new evidence warrants it, not merely because another agent joined. |

## Choosing an orchestration pattern

Direct execution, routing, sequential work, parallel work, critique, iteration and agent collaboration are options, not requirements. Select the simplest pattern that can achieve the intended outcome. Compose or change it as evidence and task needs evolve. More agents, longer reasoning, repeated context acquisition and more checks are not inherently better. Do not discard valuable expansive knowledge merely to minimize tokens.

Evaluate accepted outcome quality, contextual and expansive knowledge contribution, time, token expenditure, tool cost and human intervention in proportion to the actual work. Distinguish measured outcomes from hypotheses. The ongoing research in [Paper III — The Token Economics of Agentic Orchestration](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/main/knowledge-positions/research/paper-3.md) supplies a catalogue and proposed evaluation model, not mandatory workflows or established performance claims.

## Boundaries

Orchestration does not override scope, authorization, evidence, native capability preservation, source authority, or the existing lifecycle. Retrieved leads are not verified facts. Reads do not advance touches. Do not turn orchestration choices, phase labels or research hypotheses into extra mandatory SDF conformance checks. Demonstrate useful work through the real implementation and actual supported capabilities; retain the existing applicable conformance requirements.
