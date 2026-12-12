---
type: MarkdownDocument
title: "Phase 2 — Native specialization checklist"
---
# Phase 2 — Native specialization checklist

**Purpose:** Improve an existing SDF implementation by applying relevant native capabilities. This applies to any target, language or engine undertaking Phase 2. Phase 1 delivers an accepted general implementation; Phase 2 specializes that implementation while preserving SDF conformance. The [existing mandatory checks](README.md#mandatory-checklist-register) remain the acceptance authority. This is the implementation checklist for Phase 2, not a second conformance framework.

Begin measuring at the start of the assignment, including handoff, repairs, specialization, testing and verification. Use existing measurement and evidence mechanisms.

- [ ] **Pick up the baton.** Start from the accepted Phase 1 implementation. If ready, begin specialization immediately. If the handoff fails, identify and fix the specific missing or defective prerequisite, run the affected acceptance checks and continue. Do not rerun Phase 1 or merely recommend a repair that can be made within authorized scope.
- [ ] **Measure.** Capture actual baseline behavior and resource use. Measure the entire effort from handoff through acceptance. Reuse comparable baseline measurements where available.
- [ ] **Find the opportunity.** Inspect the actual implementation and native capabilities of each applicable component. Identify unnecessary processing, repeated operations, and opportunities to improve capability, speed, simplicity or resource use. Preserve successful specializations. If no worthwhile improvement exists, record that result and move on.
- [ ] **Implement the improvement.** Apply the relevant native capability in the existing execution path. Reuse existing code and remove only superseded work. Do not rewrite unrelated components or introduce unnecessary abstraction or portability layers.
- [ ] **Run the changed operation.** Use the intended consumer interface. Compare actual results and measured costs against the baseline. Test the SDF requirements affected by the change and relevant dependent operations. Reuse valid evidence for unaffected checks.
- [ ] **Fix nonconformance.** Identify the violated SDF clause and affected implementation. Correct the defect whether inherited from Phase 1 or introduced in Phase 2. Retest affected behavior and continue. Preserve valid work and evidence. If a repair is genuinely blocked, continue unaffected work where possible and report the exact blocker. Obtain the human's decision only for a required exception or unauthorized change; unresolved failures are not conformance.
- [ ] **Accept the component.** Independently verify the actual changed behavior, applicable regression results and benefit. Record Phase 2 YES or NO for each applicable component, with evidence and measured costs. Justify non-applicability; absence of a worthwhile specialization is not evidence of specialization. The universal scanner remains outside target-specific specialization. Code presence or a language conversion alone does not establish Phase 2 maturity.

A failed prerequisite blocks the dependent operation, not the responsibility to fix it. Verify the targeted repair before proceeding with dependent work. Do not repeat successful checks merely because another phase has begun. Preserve all existing required conformance and independent verification obligations.

Use the [checklist and test authoring guidance](README.md#creating-checklists-and-executable-tests). Target-specific requirements and examples belong in the target's own implementation documentation; this checklist does not prescribe a target technology, architecture or new public operation.
