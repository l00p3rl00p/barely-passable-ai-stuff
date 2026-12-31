---
type: Guide
title: "PKA SDF authoring"
description: "How to author a governing software development framework and derive verification."
tags: ["sdf","specification","verification"]
status: draft
x-repo-knowledge:
  schema_version: 1
  profile: guide
  topics: ["software development framework","requirements","conformance"]
  aliases: ["SDF"]
---

# Authoring a Software Development Framework (SDF)

## Purpose
Define what must be true of a system, independently of its current implementation. Make the authoritative framework understandable, usable by future implementers and verifiable in actual operation. Use an SDF when an enduring system contract warrants one; do not require a separate SDF or a fixed production matrix for every project.

## Write the framework
- Establish the human intent, outcome, scope, exclusions and rationale. Reference the mission; do not silently reinterpret it.
- Define the terminology, boundaries, responsibilities, relationships, governing principles and required behavior. Express the architecture visually alongside explanatory prose. Distinguish invariants from illustrative examples, current technology selections and optional future possibilities.
- Specify applicable inputs, outputs, interactions, defaults, failure behavior, constraints and authority boundaries clearly enough for an independent implementer to realize the outcome without inventing requirements. Preserve native capabilities and approved choices; configure or compose existing mechanisms before replacing them.
- Identify the version, status and authority of the framework. Assign stable requirement or decision identities when needed for verification or evolution. Preserve approved intent and record supersession without presenting approval as implementation.
- Organize a growing framework into meaningful chapters under one authoritative entry point. Define once and reference existing knowledge rather than copying it across chapters. Register project documents through their stable directory keys.
- Separate the SDF (what must be true), implementation roadmap (what remains to be done), implementation evidence (what actually works), and runbook (how to get the system running). Locate those artifacts in their owning PKA domains. Keep transient execution details out of durable invariants.

## Derive verification
- Derive applicable checks directly from requirements and human outcomes, with real starting conditions, actual entry point, action, expected observable result, pass/fail criteria and evidence. Reuse existing checks before creating new ones; register required checks in one existing acceptance register when the project needs a register.
- Verify actual runtime wiring and intended consumer outcomes; use source inspection or synthetic tests as supporting evidence, not substitutes for required real execution. Define measurement boundaries and comparable baselines before making performance claims. Account honestly for failures, blocked checks, unknowns and justified non-applicability.
- Apply independent review and project-specific build contracts or guardrails when adopted and warranted. Do not make a particular review-team count, SDK matrix, tooling or domain-specific SDF requirement universal merely because it appears in an existing framework.
- Preserve the smallest conforming increment and its evidence; improve from verified reality. Change a governing requirement only with the appropriate owner approval and record its version. Update implementation, tests and operational documentation rather than changing a signed contract to hide a gap.

## Harmonized authoring model
Use the EDG framework as the example of an integrated specification: one governing SDF defining what must be true, architecture and rationale showing relationships and explaining decisions, implementation contracts defining externally observable behavior, and a conformance register deriving checks from the requirements. Keep the roadmap, current realization and execution evidence separate. Keep the initial operational Runbook tight and place specialized recipes and complex procedures in General Documentation.

Use existing Human SDK doctrine for canonical definitions, human outcomes, build contracts, evidence, front-door verification and protection against drift where the project adopts that doctrine. Use the existing Markdown formatting and processing guidance to write and maintain the documents. Treat the doctrine loader as an optional deterministic access mechanism; keep such access, gates and cleanup recipes separate from the document architecture itself.

Use the Knowledge Positions SDF exclusively as an instruction/example for structuring an SDF and its document chapters, including how to structure a requirement-derived verification section. Do not import its architecture, knowledge model, runtime responsibilities, implementation phases or product-specific requirements into this consolidation. The EDG framework and existing document/SDK standards remain the substantive examples being harmonized.
- [SDF document organization example](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/869d3a493fd35a126f0d52044a7cd1257aa5cc00/knowledge-positions/SDF/README.md)
- [Verification document authoring example](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/869d3a493fd35a126f0d52044a7cd1257aa5cc00/knowledge-positions/conformance/README.md#creating-checklists-and-executable-tests)

Consult PKA.yaml#architecture and PKA.yaml#document-rules for placement and maintenance. Use the applicable project-specific doctrine and existing specification templates rather than creating a second governance system.
