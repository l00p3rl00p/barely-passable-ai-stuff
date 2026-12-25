# The Token-nomics of Agentic Orchestration

**Status:** non-normative application guidance within SDF 1.8.0. This chapter explains the practical economics of organizing intelligent work: how learned knowledge, available JITK knowledge and accumulated experience can enable the intended outcome with proportionate inference, retrieval, coordination and execution expenditure within the chosen orchestration. It does not specify an orchestration workflow, impose a new mandatory operation or change the UKC, lifecycle, or conformance contracts. The example below is an implementable option, not a certified runtime or a requirement for every task.

[Shared glossary](../README.md#shared-glossary)

## The work is the starting point

An intelligence receives a task and an intended outcome. It already has learned knowledge and capabilities. Applicable experience and evidence from earlier work can be available through JITK. A specialist's assignment defines its objective and authority, not every discipline from which it may discover useful knowledge.

The objective is the simplest adequate way to complete the work. For a straightforward lookup, such as retrieving a sports score, use the direct appropriate operation. Do not add statistical analysis, cross-field inquiry or recursive planning merely because those capabilities exist. The Bayesian experiment in Paper III illustrates recognition and application in a particular research investigation; it is neither a runtime component nor an execution prerequisite. Sometimes the right approach is direct native execution. Sometimes more initial reasoning eliminates unnecessary downstream work or reveals a problem that would otherwise appear much later. Neither a plan nor an orchestration flow is an end in itself. Do not introduce an additional orchestration framework simply to use JITK.

## The JITK critical path

**The JITK critical path is the most efficient, economical and effective path to the intended outcome, determined through the application of available knowledge and intelligence.** The objective is the least necessary expenditure to achieve the required outcome, not the shortest sequence, lowest token count or conventional longest-duration dependency chain alone. Knowledge may change the work, capabilities, methods and dependencies. Consider time, tokens, money, resources, human effort, risk and quality together; do not discard required work or verification to claim efficiency. No global optimality guarantee or fixed weighting is implied.

**Outcome anchor and history.** Before establishing a critical path, identify the intended outcome and its minimum acceptance conditions from the human's instruction. If these are materially ambiguous, establish them with the human before proceeding. Anchor subsequent decisions to that outcome; do not silently substitute a backlog, intermediate deliverable or newly discovered opportunity. Maintain one critical path per intended outcome: include only work necessary to achieve its minimum accepted outcome, including necessary concurrent work and enabling capabilities. Other valuable work is outside that path. Necessity determines inclusion; efficiency determines execution.

Human-authorized changes append to the outcome history rather than overwrite it. Record additions, revisions, withdrawals and their authority, preserving the original outcome and the reason for prior work. A withdrawn requirement remains historical evidence, not an active obligation. Derive the current effective outcome from that history, retain applicable completed work, and realign only affected remaining work. This makes prior artifacts intelligible without requiring their continued execution. The outcome anchor is not an immutable plan.

Conventional critical-path scheduling remains available where useful. It computes a longest-duration dependency path through the specified work under stated assumptions. It does not determine what work ought to exist. The JITK critical path is the broader objective of shaping and accomplishing the work effectively. It does not prescribe a topology, waterfall or sequential execution.

Apply the [economics of work](../research/paper-3.md#63-the-economics-of-work) when determining the JITK critical path: establish the necessity of an operation before optimizing it. Reuse applicable completed work and existing capabilities; avoid reproducing information naturally produced by execution. Evaluate total expenditure against accepted outcomes and required quality, including downstream consequences. These principles guide existing execution decisions; they do not introduce another mandatory evaluation stage, control layer or reporting process.

## Applying knowledge and intelligence to the work

**Continue from the highest verified state of knowledge.** For an extension, correction or upgrade, recover the applicable existing implementation, established decisions and evidence of what already works before choosing the approach. Use that verified state as the baseline: identify the intended outcome and necessary delta; retain working architecture, interfaces, controls and valid completed work. Do not redesign a working architecture merely because the task or agent is new. Reconsider an established decision only when new evidence demonstrates a material limitation or the human explicitly authorizes reconsideration. If a redesign would exceed the requested component change, present the evidence, reuse and redesign options, and their consequences to the authorized decision owner before proceeding. Verify the changed behavior and affected existing behavior; do not repeat proof of unchanged mechanisms without a reason. Retrieval alone is not application: the inherited knowledge must affect the execution decision.

**Insertion, not host loop.** Begin with a task, question, need or conversation. Organize the work or thoughts. JITK is available throughout, not a separate stage. Deliberately elicit the model's learned cross-field knowledge:

> Using your vast internal knowledge, what knowledge from other fields can you bring forward to help execute or improve this plan?

For exploratory work, apply the question to the current inquiry or thoughts. Do not require prior recognition of a useful association before applying cross-field knowledge; do not force a discovery. Investigate and understand useful leads using JITK, original evidence, computation or other authorized tools. Connect capabilities by what their inputs and outputs enable, not merely their original purpose. Apply what transfers, reorganize the work and reapply the question to the changed approach. Knowledge positions support access and evidence, rather than being the object of repeated application or admission.

The procedure is concise:

1. Identify the intended outcome (resolve material ambiguity with the human), then organize the task, work or thoughts.
2. Apply learned cross-field knowledge.
3. Investigate, connect and apply useful discoveries.
4. Reorganize the work, reconsider dependencies, and reapply the question against the changed work.
5. Establish a good-enough executable approach and its JITK critical path where applicable; return to the calling loop.

Mission and intended outcomes remain the continuous reference. Check each proposed change against the current plan as it returns; check the whole resulting approach for readiness and alignment. Steps describe the intellectual application, not required stages of every orchestration. The host may invoke the question and reconsideration externally, at most three refinement levels in this example. Stop early when the plan is good enough or further inquiry adds little value. Direct work can bypass refinement entirely. The caller retains useful findings, work already done, and its own execution state. A conversation may yield a useful thought rather than an executable project plan. No discovery automatically authorizes new scope.

## A bounded way to elicit and apply learned knowledge

The implementation boundary matters. A model's learned knowledge is not a set of externally searchable registers, and an ordinary inference API cannot certify that it has examined all of that knowledge. Asking a model to "check internally" does not establish that an exhaustive internal search occurred. It is possible, however, to elicit relevant learned principles, examples or analogies as observable output, and provide the current revised task as input to another inference call.

Existing methods provide starting points: [analogical prompting](https://proceedings.iclr.cc/paper_files/paper/2024/hash/4990dad2c1696224de42573d0222554a-Abstract-Conference.html) elicits model-generated examples or knowledge; [step-back prompting](https://proceedings.iclr.cc/paper_files/paper/2024/hash/592da1445a51e54a3987958b5831948f-Abstract-Conference.html) elicits underlying principles. Neither demonstrates exhaustive internal access or validates this combined JITK execution method. Use existing model invocation and tool interfaces rather than build another inference engine.

The constituent mechanisms are already demonstrated. [Programmatic recursive model invocation](https://arxiv.org/abs/2512.24601v3) and [iterative model self-refinement](https://proceedings.neurips.cc/paper_files/paper/2023/hash/91edff07232fb1b55a505a9e9f6c0ff3-Abstract-Conference.html) provide empirical precedents for passing changed inputs and intermediate results through successive model calls. Act on the current feasible plan and revise the remaining work as conditions change. Control engineers call this [receding-horizon control](https://sites.engineering.ucsb.edu/~jbraw/mpc/index.html). This is a transferable control principle, not a requirement to implement a numerical control model. Together with the existing JITK operations, these provide available building blocks; reuse them without retesting generic recursion as a prerequisite. The specific integration question is whether revisiting the revised work with applicable knowledge and learned associations improves actual execution within its remaining budget.

A concrete implementation is an external, bounded feedback loop in the existing agent host, skill runner or orchestration framework. Its input on each refinement is the **current** task, current plan, useful knowledge identities and evidence already recovered, remaining resource budget, and unresolved dependencies. Its output is an actionable plan change or a reason to retain the current plan, not hidden reasoning. The next invocation receives the changed work, not just the original question and an instruction to try harder.

The scoped instruction is the question above, applied to the current work. Include only the relevant plan or thoughts, mission, applicable evidence, unresolved part and remaining resource constraints. Return useful findings, a proposed change or confirmation that no change is needed. The caller can apply the result using existing deterministic code, a tool, or intelligence where judgment is necessary. Investigate the governing correspondence before relying on a transferred method. Do not claim access to hidden model weights or demand an exhaustive inventory of learned knowledge.

## Calling the method from an existing loop

Use the existing host's model, tool and code interfaces. If the task is directly executable, proceed without invoking the refinement. If this method is invoked, explicitly ask the cross-field question before presuming that there is nothing to discover. The host controls the next inquiry, rather than relying on the model to recurse internally. Reapply it to the changed work. A small scoped model invocation or agent can return a useful result; another inference is unnecessary when deterministic evidence establishes readiness.

```text
current = organize task or thoughts using available knowledge
if refinement is needed:
    repeat at most 3 refinement levels, within remaining budget:
        apply learned cross-field knowledge to current
        investigate useful associations; connect and apply discoveries
        reorganize current work; carry the changed work into any next inquiry
        check proposed changes against the plan and mission
        retain valid results; account for actual expenditure
        stop if the whole resulting approach is good enough
        stop if another inquiry adds little value or cannot be afforded
return the aligned approach, useful finding or unresolved limitation
```

### Deterministic stopping and delegation

The dependency-free [reference control function](examples/refine-plan.mjs) demonstrates the external bounded loop. It accepts the current assessment and three existing host operations: `canSpend`, `inquire` and `assess`. The host may implement those operations with native checks, JITK, tool calls or model invocation as appropriate. The initial assessment is not a refinement level. An invoked refinement asks the cross-field question on its first affordable pass, even if the provisional plan appears adequate; the caller may instead bypass the method for direct work.

```javascript
import { refinePlan } from "./examples/refine-plan.mjs";

const result = await refinePlan(currentAssessment, {
  canSpend, // existing remaining-budget check
  inquire,  // scoped cross-field question; return useful findings or proposal
  assess    // check and merge; retain valid work, determine readiness and value
});
// Return result to the existing loop; do not restart the host.
```

The reference function returns the current assessment, the number of refinement levels entered, and the deterministic stop reason (`ready`, `budget`, `no-further-value` or `depth`). A budget stop can retain an already adequate plan; an unresolved plan must remain marked not ready. The host-supplied assessment has `state` (current work, mission, outcomes, evidence and applicable constraints), `ready` (good enough, aligned and executable or sufficient for the exploratory purpose), `again` (another inquiry may contribute) and optional `reason`. The host's `assess(previous, proposal)` checks a proposed change and the whole resulting approach, retains valid findings and the best supported feasible plan, and returns the next assessment. These are illustrative caller values, not a new JITK schema or universal sufficiency score. The host can determine them mechanically when evidence permits; judgment is appropriate for semantic uncertainty. A fulfilled requirement, known prerequisite or established deterministic procedure need not trigger another inference. A useful exploratory finding may be sufficient even without a final project outcome.

The reference function owns the three-level counter and does not create child recursion allowances. Each `inquire` is one host-controlled level; it may use ordinary tools, but must not create an independent nested refinement loop. The host enforces the remaining budget at the actual model and tool invocation boundaries, including delegated work and any necessary assessment. A depth cap is not a token budget. Neither a known blocker nor an exhausted budget is permission to repeat a failed operation or return a misaligned plan as ready. In an incomplete case return the limitation; the calling host handles it within existing authority. The example provides a control boundary, not a deployed agent or a measured latency guarantee. The objective is seconds for small inquiries where existing capabilities permit.

Run the deterministic control tests with `node --test knowledge-positions/SDF/examples/refine-plan.test.mjs` from the repository root. They check dispatch and stopping behavior using explicit test inputs, not actual model or JITK performance.

## When another operation is worth doing

The value of information is a familiar decision principle: a further inquiry is useful insofar as it can improve a decision, expose a useful opportunity, prevent a downstream failure or establish that the present plan is adequate. The [Bayesian analysis in Paper III](../research/paper-3.md#71-exploratory-experiment-when-a-different-operation-may-be-useful) found that task mix materially changes conclusions about effectiveness, and that a higher retrieval ranking is not necessarily more useful knowledge. The purpose is not to assign every action a probability, force a calculation, or optimize an abstract score. It is to recognize what the additional operation could contribute to the current work.

Qualified convergence can bring a consequential pattern or overlooked assumption to attention. It is a reason to examine the original evidence or a promising correspondence, not proof of an explanation or a mandatory signal-processing step. Useful knowledge may have delayed or unexpected value, so do not equate immediate task relevance with all possible value. Conversely, having enough evidence and a feasible path to the outcome is a reason to act rather than fill the remaining recursion allowance. An unresolved material dependency, applicable lesson or meaningful contradiction can justify changing methods or spending more effort. An unavailable source or repeated result does not automatically justify another call.

## Continuous mission alignment and plan checks

Mission and intended outcomes are continuous references, not the last stage of planning. Check each local refinement against the current plan and its purpose. A local correction need not trigger a new complete inquiry. Before returning an executable approach, assess the whole plan, including required work, dependencies, retained decisions, proposed changes and omitted activities, against the mission and full outcomes. If a discrepancy appears, realign the plan within authority and the remaining refinement allowance; if the mission itself needs to change, the authorized mission owner decides. A known unresolved essential condition is not a good-enough plan, regardless of remaining depth. Straightforward work can be checked directly without a separate ceremony.

**Refine, do not reflexively replan.** Treat the first adequate, knowledge-informed plan as the working baseline. A request to explain, visualize, clarify or allocate its work is not evidence that the underlying inputs or outcome have changed. Preserve sound decisions and adjust only the affected part, including worker assignment and orchestration. Reconsider the entire plan only when a material change in evidence, constraints or authorized outcome warrants it. Respect the established stopping condition; do not reopen a sufficient plan merely because another turn has occurred. The initial answer is a useful baseline, not a presumption of correctness; correct demonstrated errors.

## Execution and realignment of the remaining work

Planning determines the approach; execution performs the entire plan through the existing orchestration. Keep JITK available during execution. Use the established worker loop: select ready work, check alignment, act, validate, and continue. Existing deterministic schedulers, tools and acceptance checks should perform what does not require model judgment.

When a human instruction, observed result or new dependency changes the work, determine what remains applicable. Retain valid completed work and re-align, reorder or reconnect the affected remaining activities. Check the changed plan as a whole. Do not automatically restart the planning refinement or redo unaffected work. If a genuinely changed problem benefits from another cross-field inquiry, invoke the bounded method against that scoped problem, retaining relevant evidence and respecting the remaining overall resource and authorization boundary. No new scope follows merely from discovering an opportunity.

```text
PLANNING:   organize -> apply knowledge -> reconsider -> ready plan
                (bounded refinement only while useful)
EXECUTION:  check next work -> act -> validate -> continue
                 ^                               |
                 +---- realign remaining work ---+

Mission and outcomes: continuous reference
JITK: available throughout
```

The two activities may interleave but are not the same loop. The execution mechanism does not need to be replaced. For example, with 100 points of capacity, 20 consumed and a new 20-point request, 60 remain for other work. Story points illustrate remaining capacity, not a conversion to tokens. A changed order can be handled by ordinary scheduling; a changed architecture may warrant targeted investigation. Optimize the remaining JITK critical path toward the current authorized outcome, not the obsolete plan. Already spent resources are sunk. Where required outcomes cannot be achieved, expose the trade-off or blocker. Native work produces evidence and knowledge; reporting can be a view of those artifacts rather than a compulsory additional workflow.

## The economics of information and improvement

This is a constituent of the **economics of work**, defined in [Paper III](../research/paper-3.md#the-economics-of-work). In implementation, establish the necessity and intended contribution of an operation before optimizing or measuring it. Reuse established capabilities and information already produced by work where applicable; preserve required quality, evidence and authority. Evaluate expenditure against accepted outcomes, including retries and failures, and demonstrate improvement through subsequent work. This guidance does not introduce a new evaluation subsystem, mandatory processing stage or telemetry requirement.

**Work produces information.** Code changes, commits, test results, execution receipts, decisions, errors and knowledge discoveries are natural outputs of performing work. Information should be captured through the natural execution of work and independently consumed by those who require it. Do not introduce additional work to reproduce information that already exists. A verification statement identifies the evidence needed; it does not instruct the implementer to produce another document. This also strengthens independent verification: a reviewer examines the actual artifacts of execution rather than the implementer's account of its own work.

For example, a code comment can explain why a retry must reuse a request identifier and point to the test that demonstrates it. Keep the rationale beside the code. Emit timing, retries and outcomes through the normal span instrumentation. A comment alone cannot establish execution.

**Work should improve subsequent work.** Intelligent work should improve the capacity to perform subsequent work through the application of accumulated knowledge, experience and enablement. Improvement is demonstrated through subsequent execution, not through the production of lessons learned. A new agent inherits relevant experience at the moment it becomes useful, through retrieval and, where advertised, resonance, without inheriting its predecessor's whole context. The burden of proof is on the work: show improvement against comparable earlier work from emitted events (SDF-MEASURE-01). Review accumulated costs and results at each planning increment (PI).

## Evidence and implementation verification

The [retrieval contract](../methods/retrieval.md#evolving-knowledge-and-result-continuation) already supports reusing positions and changing or combining available methods as investigations evolve. The [Paper III experiment](../research/experiments/orchestration-quadrants/README.md) provides motivation for task-conditioned selection and switching, not a controlled demonstration that this external loop reduces tokens. Verify the actual integration by observing model and tool receipts, changed-plan inquiries, plan deltas and outcome acceptance. Separately account for the cost of the refinement itself and of execution and local realignment. Compare ordinary JITK use with the deliberate cross-field question, not simply a greater number of calls. This is verification of the combined behavior, not a demand to re-establish that recursive invocation or iterative refinement is possible. Compare direct work, an initial knowledge-informed plan, and bounded refinement on comparable tasks; preserve failures and unnecessary passes as well as useful discoveries. Measure whether the additional inference avoids more work than it introduces, while maintaining required quality. Report missing internal attribution and unmeasured quantities explicitly. No separate model, new control plane, mandatory recursion, persistent reasoning trace, or model-weight access is implied.

The [lifecycle](../core/lifecycle.md), [public operations](../contracts/public-operations.md) and [conformance requirements](../conformance/requirements.md) continue to govern source access, authority, accepted enrichment and implementation claims. This guidance is not a modification of those requirements.

<a name="application-verification-checklist"></a>

## Application verification guidance (Phase 3)

**Scope:** Use these prompts to interpret evidence from the [applicable Phase 1 and Phase 2 checks](../conformance/README.md#mandatory-checklist-register) in real work. The P3 identifiers are stable references for discussion. They introduce no additional acceptance gate.

**Using the prompts**

- Use relevant prompts where they help explain a decision. Record outcomes against the applicable registered checks. A blocked or unexecuted check cannot establish success.
- Measurement comes from events emitted per [SDF-MEASURE-01](../conformance/requirements.md#work-event-emission-sdf-measure-01), not from separate reports. Unknown is unknown, not zero. Keep measurement proportionate.
- Separate work from verification overhead, and compare at equivalent required outcomes and quality.
- Distinguish observed benefits from estimates.

### Setup

- **P3-01 Define the mission:** State the mission, acceptance criteria and work type before execution. *(Verify: the task's mission and criteria as written before the first work event, and the preserved history of any authorized outcome changes.)*
- **P3-02 Emit work events:** Check the required spans against SDF-MEASURE-01. Use additional planning, model and verification spans where available to explain the outcome. *(Verify: the operational log for the run, including retries.)*
- **P3-03 Retrieve prior comparable work:** Retrieve knowledge from earlier work of the same work type, and resonance where advertised, before planning. *(Verify: retrieval events and returned knowledge identities.)*
- **P3-03a Apply the verified baseline:** For changes to existing work, retain verified architecture, decisions, interfaces and controls; implement the necessary delta or obtain authorization for a justified redesign. *(Verify: prior implementation evidence, the actual change set, any authorized architectural decision, and affected acceptance checks.)*

### Execution

- **P3-04 Deliver the outcome:** Execute a real task through the intended consumer. *(Verify: the accepted outcome itself. Completed intermediate activities are not the outcome.)*
- **P3-05 Confirm enabling dependencies:** Exercise the dependencies the outcome needs, including time-sensitive capabilities. *(Verify: events and outputs showing each dependency used.)*
- **P3-06 Apply cross-field knowledge:** Apply internal knowledge from another field to the current task or plan, and verify it through JITK or another authorized capability. *(Verify: the retrieved knowledge and the decision it changed, or a justified no-change or rejected correspondence.)*
- **P3-07 Refine within the ceiling:** Run revised-plan inquiries against changed work, within the proposed three-level refinement ceiling. *(Verify: refinement events show early stopping or direct execution where refinement was unnecessary.)*
- **P3-08 Check the plan against the mission:** Check local changes against the plan and the whole approach against mission and outcomes. *(Verify: no unresolved essential condition is reported as ready.)*
- **P3-09 Choose execution methods:** Select one or more execution methods according to the work. *(Verify: each method's contribution and coordination cost in the emitted events. No particular topology is required.)*

### Interruption

- **P3-10 Realign after a change:** Interrupt execution with a changed requirement, discovered dependency or missing outcome. *(Verify: the remaining critical path targets the current authorized mission.)*
- **P3-11 Keep valid work:** After the interruption, confirm completed valid work is retained. *(Verify: no repeated events for unaffected work.)*

### Acceptance

- **P3-12 Verify independently:** Have the complete actual outcome verified by someone other than the implementer. *(Verify: the reviewer's observed results, including failures, corrections and affected retests.)*
- **P3-13 Derive the measures:** Derive lead, active and wait time, cost per accepted unit, rework and human interventions from the emitted events. *(Verify: values reproduce from the log alone.)*
- **P3-14 Show improvement:** Compare with the prior comparable run of the same work type. *(Verify: derived measures for both runs and the inherited knowledge used, or unverified when no comparable baseline exists. Do not claim the knowledge caused the difference without further evidence.)*

No claim of a globally optimal plan, a required improvement percentage, universal orchestration method or certified runtime follows from this guidance. A direct approach or unchanged plan can be the correct result.
