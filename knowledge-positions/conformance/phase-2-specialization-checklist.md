---
type: MarkdownDocument
title: "Phase 2 — Native specialization checklist"
---
# Phase 2 — Native specialization checklist

**Purpose:** Specialize an accepted Phase 1 SDF implementation with relevant native capabilities while preserving SDF conformance. This is the implementation checklist for Phase 2, not a second conformance framework. The [mandatory checklist register](README.md#mandatory-checklist-register) remains the acceptance authority, and [Native Capability Preservation (SDF-NATIVE-01)](requirements.md#native-capability-preservation-sdf-native-01) governs native capability. Items are written per the [checklist and test authoring guidance](README.md#creating-checklists-and-executable-tests).

## Rules for using this checklist

- Run it per applicable native component. Each item is one check.
- Record each item as pass, fail, blocked, unsupported, unverified or justified non-applicability. A required unresolved item is no-go. An unexecuted check is not a pass.
- Measurement comes from events emitted per SDF-MEASURE-01, not from separate reports. An unavailable measurement is unknown, not zero. Do not invent numerical thresholds.
- Separate implementation expenditure from verification expenditure. Report totals without double counting.
- A failed prerequisite blocks the dependent operation, not the responsibility to fix it within authorized scope. Do not rerun Phase 1 or recommend a repair you are authorized to make.
- Reuse valid evidence for unaffected checks. Do not repeat successful checks only because Phase 2 began.
- Obtain the human's decision only for a required exception or an unauthorized change.
- Target-specific requirements and examples belong in the target's own implementation documentation. This checklist prescribes no target technology, architecture or new public operation. The universal scanner is outside target-specific specialization.

## Checklist

### Handoff

- [ ] **P2-01 Emit work events:** Confirm events are emitted per [SDF-MEASURE-01](requirements.md#work-event-emission-sdf-measure-01) from assignment start, with this assignment's work item and work type. *(Verify: first handoff event in the operational log.)*
- [ ] **P2-02 Confirm the baseline implementation:** Identify the accepted Phase 1 implementation by exact source, specification and implementation revision. *(Verify: recorded revisions and the Phase 1 acceptance evidence they match.)*
- [ ] **P2-03 Retrieve prior comparable work:** Retrieve knowledge from earlier work of the same work type before starting. *(Verify: retrieval events and returned knowledge identities.)*
- [ ] **P2-04 Repair a failed handoff:** For each missing or defective prerequisite, fix that prerequisite only and rerun its affected acceptance checks. *(Verify: test output before and after, or the blocker's error output.)*

### Baseline

- [ ] **P2-05 Capture baseline behavior:** Reuse valid prior results for the operations in scope where they apply to the exact components and configuration; otherwise run them through the intended consumer interface. *(Verify: the reused evidence, or commands or call receipts and observed outputs.)*
- [ ] **P2-06 Capture baseline cost:** Record resource use for the same operations, reusing comparable prior measurements where they apply to the exact components and configuration. *(Verify: emitted events from the Phase 1 or prior comparable run, same work type.)*

### Opportunity (SDF-NATIVE-01)

- [ ] **P2-07 Inventory native capability:** For each applicable component, record exact version, configuration, supported native capabilities and native limitations. *(Verify: entry in the implementation's existing capability matrix.)*
- [ ] **P2-08 Identify improvements:** Compare the actual implementation path with native capability and record unnecessary processing, repeated operations, and gains in capability, speed, simplicity or resource use. *(Verify: code location and observed output for each finding.)*
- [ ] **P2-09 Record no-opportunity results:** Where no worthwhile improvement exists, record that result with its justification. *(Verify: justified non-applicability entry. Absence of an opportunity is not evidence of specialization.)*
- [ ] **P2-10 Preserve prior specializations:** Confirm existing successful specializations remain in the execution path. *(Verify: regression results for each preserved specialization.)*

### Implementation

- [ ] **P2-11 Apply the native capability:** Implement each recorded improvement in the existing execution path, reusing existing code. *(Verify: the commit.)*
- [ ] **P2-12 Remove only superseded work:** Delete only the code the change replaces. *(Verify: diff shows no unrelated components rewritten and no new abstraction or portability layer.)*

### Validation

- [ ] **P2-13 Run the changed operation:** Execute it through the intended consumer interface with real inputs. *(Verify: commands or call receipts and observed results. No mock or source-inspection pass.)*
- [ ] **P2-14 Compare against baseline:** Compare results and measured costs with P2-05 and P2-06. *(Verify: before/after results and measurements in the same units.)*
- [ ] **P2-15 Test affected SDF requirements:** Execute the SDF checks the change affects, including relevant dependent operations. *(Verify: requirement ID, test, observed outcome.)*
- [ ] **P2-16 Retest boundaries:** Execute permitted, prohibited and genuinely unsupported cases for each changed native boundary. *(Verify: reproducible commands or fixtures and observed outcomes, per SDF-NATIVE-01.)*

### Nonconformance

- [ ] **P2-17 Trace each failure:** For each failure, record the violated SDF clause and the affected component, whether inherited from Phase 1 or introduced in Phase 2. *(Verify: failing test output naming the clause ID and component.)*
- [ ] **P2-18 Correct and retest:** Fix the defect and rerun the affected behavior. *(Verify: fixing commit and passing retest output.)*
- [ ] **P2-19 Report genuine blockers:** Where a repair is blocked, continue unaffected work and record the exact blocker. *(Verify: the blocking error output. The item stays blocked, not pass.)*

### Acceptance

- [ ] **P2-20 Verify independently:** Have the changed behavior, applicable regression results and benefit verified by someone other than the implementer. *(Verify: independent review record with observed outputs.)*
- [ ] **P2-21 Record the component verdict:** Record each applicable component's Phase 2 outcome using the README's verdicts, with evidence and measured costs. *(Verify: per-component outcome. Code presence or a language conversion alone is not a pass.)*
- [ ] **P2-22 Derive total effort:** Derive implementation and verification expenditure from handoff through acceptance from the emitted events. *(Verify: totals reproduce from the log, with unknowns marked.)*
- [ ] **P2-23 Show improvement:** Compare this run with the prior comparable run. *(Verify: derived measures for both runs and the inherited knowledge used, or unverified when no comparable baseline exists. Do not claim the knowledge caused the difference without further evidence.)*
