---
type: MarkdownDocument
title: "Check your work"
---
# Check your work

The [whole-framework acceptance checklist](requirements.md#whole-framework-acceptance-checklist) and [normative requirements](requirements.md) govern the current SDF. Recorded examples and historical reviews are evidence, not certification of current implementations.
[Back to the SDF guide](../SDF/README.md)

Start with [the mandatory UKC conformance requirements](requirements.md). Do not treat an unexecuted test as passing.

- [Scanner/emitter checklist](scanner-emitter-checklist.md) — native ingestion checks.
- [Independent SDF review](sdf-independent-review.md) — documentation and kit discoverability review, including known runtime gaps.
- [Characterization](characterization.md) — recorded historical findings, not a current certification.

If a required fixture or native runtime is unavailable, report blocked. Next: return to the relevant [cookbook recipe](../docs/implementer-guide.md) to correct failures.

## Mandatory checklist register
Every implementation accounts for every entry; conditional non-applicability requires justification. Required failure, blocked, unsupported or unverified is acceptance no-go. This register must be updated whenever a new checklist is introduced.

| Checklist | Scope |
|---|---|
| [UKC normative requirements](requirements.md) | All core, lifecycle, native boundaries, evolution, identity, MCP, answer, optional-profile and continuous-write checks |
| [Whole framework acceptance](requirements.md#whole-framework-acceptance-checklist) | Every implementation |
| [Native Capability Preservation (SDF-NATIVE-01)](requirements.md#native-capability-preservation-sdf-native-01) | Every implementation; all applicable native component boundaries |
| [Work Event Emission (SDF-MEASURE-01)](requirements.md#work-event-emission-sdf-measure-01) | Every implementation, from Phase 1 |
| [Operational sustainability (SDF-OPS-01)](requirements.md#operational-sustainability-sdf-ops-01) | Every implementation within its declared workload and capabilities |
| [Phase 2 specialization](phase-2-specialization-checklist.md) | Every implementation undertaking native specialization |
| [Scanner/emitter](scanner-emitter-checklist.md) | Native ingestion |
| [Independent review](sdf-independent-review.md) | Independent evidence and discoverability |
| [Single-source architecture](single-source-checklist.md) | Every native implementation |
| [Operational MCP](mcp-operational-checklist.md) | Every MCP implementation |
| [Resonance numerical fixture](../docs/resonance.md) | When advertised |
| [Reader fidelity](../readers/native-parser-fidelity.md) and [graph contract](../methods/graph-contract.md) | Applicable native readers and graph algorithms |
| [Verification and lessons](../SDF/IMPLEMENTATION-VERIFICATION-AND-LESSONS.md) | Current implementation evidence and regression reporting |
| [Comparative reporting](../SDF/COMPARATIVE-REPORTING.md) | Representative corpus comparison |
| [Installation and update](install-update-checklist.md) | Every distributed kit |

## Creating checklists and executable tests

This guidance makes Rule 1 operational. It applies when creating, revising or converting a checklist into conformance tests; it does not add a new acceptance framework or change an existing requirement's meaning.

1. **Derive the check.** Identify the governing requirement, clause or approved application objective and its applicability. Reuse an existing check or extend its coverage when sufficient. Do not introduce a design choice, implementation language, threshold or obligation that is not supported by the governing authority.
2. **Make it executable.** State the action in implementation terms: starting conditions and real fixture or input, actual consumer entry point and operation, expected observable result, and what establishes pass or fail. Include relevant boundary, negative and regression cases. A check may map to existing executable tests, native commands or an independently executed journey; it need not create a new test program.
3. **Define measurement before execution.** Establish the scope, relevant metrics, units, comparable baseline where a comparison is claimed, and evidence capture. Measure individual checks and the complete evaluated journey where meaningful, including test, review, retry and recovery overhead. Distinguish implementation expenditure from verification expenditure; report totals without double counting overlapping work. Record unavailable measurements as unknown, not zero. Do not invent numerical acceptance thresholds.
4. **Execute and record.** Use the actual intended implementation and authorized environment; isolate destructive or disruptive tests. Record source, specification and implementation revisions, inputs, commands or actual call receipts, observed results, measurements and evidence location. Use deterministic assertions wherever sufficient; apply independent judgment to semantic and mission outcomes. Mocks and source inspection may support development but do not substitute for required real execution.
5. **Decide and retain.** Record pass, fail, blocked, unsupported, unverified or justified non-applicability under the existing acceptance rules. Required unresolved checks are no-go; independent verification and affected-path retesting remain applicable. Preserve useful tests and evidence, including failures; avoid repeating unaffected work without justification. Report limitations and any authorized exceptions explicitly.

A checklist item should be sufficiently clear that an independent implementer can derive a real test without inventing requirements. Maintain the connection from requirement to check to test to evidence using existing documentation, tests and receipts; no new registry, schema, service or reporting system is required. Keep the mandatory register current when mandatory checks are introduced. Application-specific guidance can use the same test-authoring method without becoming a mandatory SDF conformance gate.

Phase 3 uses the same applicable registered checks as Phases 1 and 2. Attach evidence from the intended consumer to those checks.

### Scoped implementation review views

These references are not new mandatory SDF requirements or substitutes for the register above.

- [Applying intelligence and orchestration — application verification](../SDF/TOKEN-NOMICS-OF-AGENTIC-ORCHESTRATION.md#application-verification-guidance-phase-3): for consumers implementing the chapter's proposed method.


## Independent MCP red-team users

[Reusable MCP test personas](mcp-test-personas.md) define independent human/agent behavior and evaluation oracles. Execute Ladybug regression from the implementation directory: `JITK_TEST_EXECUTABLE=/absolute/path/to/jitk-ladybug python tests/test_mcp_personas.py`. Run against a disposable corpus, never stable data.
