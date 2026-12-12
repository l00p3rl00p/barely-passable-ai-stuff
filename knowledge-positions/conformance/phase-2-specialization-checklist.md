---
type: MarkdownDocument
title: "Phase 2 — Native specialization checklist"
---
# Phase 2 — Native specialization checklist

**Purpose:** Specialize an accepted Phase 1 SDF implementation with relevant native capabilities while preserving SDF conformance. This is the implementation checklist for Phase 2, not a second conformance framework. The [mandatory checklist register](README.md#mandatory-checklist-register) remains the acceptance authority, and [Native Capability Preservation (SDF-NATIVE-01)](requirements.md#native-capability-preservation-sdf-native-01) governs native capability. Items are written per the [checklist and test authoring guidance](README.md#creating-checklists-and-executable-tests).

## Rules for using this checklist

- Run it per applicable native component. Each item is one check.
- Record each item as pass, fail, blocked, unsupported, unverified or justified non-applicability. A required unresolved item is no-go. An unexecuted check is not a pass.
- Record each measurement with scope, metric and unit. Record an unavailable measurement as unknown, not zero. Do not invent numerical thresholds.
- Separate implementation expenditure from verification expenditure. Report totals without double counting.
- A failed prerequisite blocks the dependent operation, not the responsibility to fix it within authorized scope. Do not rerun Phase 1 or recommend a repair you are authorized to make.
- Reuse valid evidence for unaffected checks. Do not repeat successful checks only because Phase 2 began.
- Obtain the human's decision only for a required exception or an unauthorized change.
- Target-specific requirements and examples belong in the target's own implementation documentation. This checklist prescribes no target technology, architecture or new public operation. The universal scanner is outside target-specific specialization.

## Checklist

### Handoff

- [ ] **P2-01 Start measuring:** Begin recording effort and resource use at assignment start, before handoff checks. *(Verify: measurement record with start point, scope, metrics and units.)*
- [ ] **P2-02 Confirm the baseline implementation:** Identify the accepted Phase 1 implementation by exact source, specification and implementation revision. *(Verify: recorded revisions and the Phase 1 acceptance evidence they match.)*
- [ ] **P2-03 Repair a failed handoff:** For each missing or defective prerequisite, fix that prerequisite only and rerun its affected acceptance checks. *(Verify: before/after result of each affected check, or a recorded exact blocker.)*

### Baseline

- [ ] **P2-04 Capture baseline behavior:** Reuse valid baseline evidence for the operations in scope through the intended consumer interface. Execute only operations for which evidence is missing or no longer applicable. *(Verify: applicable prior evidence or new commands or call receipts and observed outputs.)*
- [ ] **P2-05 Capture baseline cost:** Record resource use for the same operations, reusing comparable prior measurements where they apply to the exact components and configuration. *(Verify: baseline measurements with source and comparability noted.)*

### Opportunity (SDF-NATIVE-01)

- [ ] **P2-06 Inventory native capability:** For each applicable component, record exact version, configuration, supported native capabilities and native limitations. *(Verify: entry in the implementation's existing capability matrix.)*
- [ ] **P2-07 Identify improvements:** Compare the actual implementation path with native capability and record unnecessary processing, repeated operations, and gains in capability, speed, simplicity or resource use. *(Verify: findings list per component, each tied to code location and observed behavior.)*
- [ ] **P2-08 Record no-opportunity results:** Where no worthwhile improvement exists, record that result with its justification. *(Verify: justified non-applicability entry. Absence of an opportunity is not evidence of specialization.)*
- [ ] **P2-09 Preserve prior specializations:** Confirm existing successful specializations remain in the execution path. Retest affected specializations only; reuse valid evidence for unaffected specializations. *(Verify: applicable prior evidence and affected regression results.)*

### Implementation

- [ ] **P2-10 Apply the native capability:** Implement the recorded improvements that contribute to the intended outcome in the existing execution path, reusing existing code. *(Verify: change record with source revision and contribution to the intended outcome.)*
- [ ] **P2-11 Remove only superseded work:** Delete only the code the change replaces. Avoid unnecessary abstraction or portability layers. *(Verify: diff shows no unrelated components rewritten and no unnecessary abstraction or portability layer; any added abstraction has a justified purpose.)*

### Validation

- [ ] **P2-12 Run the changed operation:** Execute it through the intended consumer interface with real inputs. *(Verify: commands or call receipts and observed results. No mock or source-inspection pass.)*
- [ ] **P2-13 Compare against baseline:** Compare results and measured costs with P2-04 and P2-05. *(Verify: before/after results and measurements in the same units.)*
- [ ] **P2-14 Test affected SDF requirements:** Execute the SDF checks the change affects, including relevant dependent operations. *(Verify: requirement ID, test, observed outcome.)*
- [ ] **P2-15 Retest boundaries:** Execute permitted, prohibited and genuinely unsupported cases for each changed native boundary. *(Verify: reproducible commands or fixtures and observed outcomes, per SDF-NATIVE-01.)*

### Nonconformance

- [ ] **P2-16 Trace each failure:** For each failure, record the violated SDF clause and the affected component, whether inherited from Phase 1 or introduced in Phase 2. *(Verify: failure record with clause ID, component and evidence.)*
- [ ] **P2-17 Correct and retest:** Fix the defect and rerun the affected behavior. *(Verify: before/after behavior with source revision and retest outcome.)*
- [ ] **P2-18 Report genuine blockers:** Where a repair is blocked, continue unaffected work and record the exact blocker. *(Verify: blocker record. The item stays blocked, not pass.)*

### Acceptance

- [ ] **P2-19 Verify independently:** Have the changed behavior, applicable regression results and benefit verified by someone other than the implementer. *(Verify: independent review record with observed outputs.)*
- [ ] **P2-20 Record the component verdict:** Retain the README's verdicts for individual checks. Record Phase 2 maturity as YES or NO for each applicable component, with evidence and measured costs; justify non-applicability. *(Verify: per-check verdicts and binary component maturity. Code presence or a language conversion alone is not evidence of maturity.)*
- [ ] **P2-21 Report total effort:** Report implementation and verification expenditure from handoff through acceptance. *(Verify: totals traceable to P2-01, with unknowns marked.)*
