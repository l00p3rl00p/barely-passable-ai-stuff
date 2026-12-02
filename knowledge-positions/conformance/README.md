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
| [Scanner/emitter](scanner-emitter-checklist.md) | Native ingestion |
| [Independent review](sdf-independent-review.md) | Independent evidence and discoverability |
| [Single-source architecture](single-source-checklist.md) | Every native implementation |
| [Operational MCP](mcp-operational-checklist.md) | Every MCP implementation |
| [Resonance numerical fixture](../docs/resonance.md) | When advertised |
| [Reader fidelity](../readers/native-parser-fidelity.md) and [graph contract](../methods/graph-contract.md) | Applicable native readers and graph algorithms |
| [Verification and lessons](../SDF/IMPLEMENTATION-VERIFICATION-AND-LESSONS.md) | Current implementation evidence and regression reporting |
| [Comparative reporting](../SDF/COMPARATIVE-REPORTING.md) | Representative corpus comparison |
| [Installation and update](install-update-checklist.md) | Every distributed kit |

## Independent MCP red-team users

[Reusable MCP test personas](mcp-test-personas.md) define independent human/agent behavior and evaluation oracles. Execute Ladybug regression from the implementation directory: `JITK_TEST_EXECUTABLE=/absolute/path/to/jitk-ladybug python tests/test_mcp_personas.py`. Run against a disposable corpus, never stable data.
