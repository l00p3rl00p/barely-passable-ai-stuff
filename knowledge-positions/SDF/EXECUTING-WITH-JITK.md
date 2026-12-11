# Executing with JITK within a chosen orchestration

**Status:** implementation guidance within SDF 1.7.1. This chapter explains how an existing intelligence and its execution environment can use JITK. It does not specify an orchestration workflow, impose a new mandatory operation or change the UKC, lifecycle, or conformance contracts. The example below is an implementable option, not a certified runtime or a requirement for every task.

## The work is the starting point

An intelligence receives a task and an intended outcome. It already has learned knowledge and capabilities. Applicable experience and evidence from earlier work can be available through JITK. A specialist's assignment defines its objective and authority, not every discipline from which it may discover useful knowledge.

The objective is the simplest adequate way to complete the work. Sometimes the right approach is direct native execution. Sometimes more initial reasoning eliminates unnecessary downstream work or reveals a problem that would otherwise appear much later. Neither a plan nor an orchestration flow is an end in itself. Do not introduce an additional orchestration framework simply to use JITK.

## Knowledge-informed planning and execution

For work that benefits from deliberation, the following illustrates how an executable plan may develop inside the selected orchestration:

1. Understand the task, intended outcome, applicable authority and acceptance criteria. Use JITK where useful to recover relevant knowledge, decisions, evidence and experience.
2. Organize the task provisionally using available capabilities and known dependencies.
3. Draw upon the model's learned knowledge to recognize other methods, cross-domain correspondences, established principles, and lessons that might change the work. Investigate promising leads using authorized sources and available tools; do not assume a correspondence proves applicability.
4. Reorganize the actual work and its dependencies, using appropriate existing orchestration and workflow capabilities. Consider total expenditure and eventual outcome, not merely immediate token use.
5. **Return to Knowledge Positions against the revised plan.** Reconsider the positions already available in working context: the earlier inquiry addressed the earlier plan. Retrieve additional positions or original evidence when the revised dependencies or proposed method warrant it. No automatic source duplication or admission is implied.
6. Reconsider the revised task and plan using both learned knowledge and applicable evidence. Retain a materially better feasible plan; if the next refinement provides no useful improvement, stop. The proposed external recursion described below allows at most three successive refinement levels per planning event, with earlier termination. It is a bound of this example, not an SDF-wide depth requirement.
7. Execute the resulting plan, retaining the authority and acceptance boundaries. The task can be completed directly whenever a plan is already adequate; no minimum number of passes is required.

These are illustrative planning activities, not mandatory stages, agent roles, or a universal order of calls. An intelligence may interleave them with execution and investigation. A plan can include uncertainties to resolve during work rather than requiring exhaustive advance analysis.

## Implementing the learned-knowledge opportunity

The implementation boundary matters. A model's learned knowledge is not a set of externally searchable registers, and an ordinary inference API cannot certify that it has examined all of that knowledge. Asking a model to "check internally" does not establish that an exhaustive internal search occurred. It is possible, however, to elicit relevant learned principles, examples or analogies as observable output, and provide the current revised task as input to another inference call.

Existing methods provide starting points: [analogical prompting](https://proceedings.iclr.cc/paper_files/paper/2024/hash/4990dad2c1696224de42573d0222554a-Abstract-Conference.html) elicits model-generated examples or knowledge; [step-back prompting](https://proceedings.iclr.cc/paper_files/paper/2024/hash/592da1445a51e54a3987958b5831948f-Abstract-Conference.html) elicits underlying principles. Neither demonstrates exhaustive internal access or validates this combined JITK execution method. Use existing model invocation and tool interfaces rather than build another inference engine.

The constituent mechanisms are already demonstrated. [Programmatic recursive model invocation](https://arxiv.org/abs/2512.24601v3) and [iterative model self-refinement](https://proceedings.neurips.cc/paper_files/paper/2023/hash/91edff07232fb1b55a505a9e9f6c0ff3-Abstract-Conference.html) provide empirical precedents for passing changed inputs and intermediate results through successive model calls. The analogy to [receding-horizon control](https://sites.engineering.ucsb.edu/~jbraw/mpc/index.html) is also useful: act on the current feasible plan and reconsider remaining work as the observed state changes, rather than optimize an obsolete initial plan. This is a transferable control principle, not a requirement to implement a numerical control model. Together with the existing JITK operations, these provide available building blocks; reuse them without retesting generic recursion as a prerequisite. The specific integration question is whether revisiting the revised work with applicable knowledge and learned associations improves actual execution within its remaining budget.

A concrete implementation is an external, bounded feedback loop in the existing agent host, skill runner or orchestration framework. Its input on each refinement is the **current** task, current plan, useful knowledge identities and evidence already recovered, remaining resource budget, and unresolved dependencies. Its output is an actionable plan change or a reason to retain the current plan, not hidden reasoning. The next invocation receives the changed work, not just the original question and an instruction to try harder.

An example instruction for the inference call:

> Given the current task and plan, use what you already know to identify a relevant principle, experience, method or cross-domain correspondence that could materially improve the outcome, simplify the work or prevent a downstream failure. Identify how it would change the current plan and what evidence or capability is needed to test it. Use available JITK knowledge against the revised work, reusing relevant positions already recovered. Verify consequential claims against authoritative evidence. Return the proposed plan delta, applicable evidence or unresolved leads, dependency and budget implications, and whether any further refinement is useful. If no material change is warranted, retain the plan. Do not invent knowledge, sources, savings or additional work.

The existing host can implement the following control logic. This is host-neutral pseudocode, not a new library or claim of an implemented runtime.

```text
state = current task, feasible plan, working evidence, remaining budget
if the work benefits from further planning:
    for at most 3 successive refinement calls:
        if insufficient budget for useful refinement: stop
        result = existing model invocation(state, available authorized tools)
        account for actual inference and tool expenditure
        evaluate proposed change against the current outcome
        if no material improvement or necessary correction: stop
        if evidence or authority is insufficient: qualify or resolve the gap
        retain useful evidence and the best applicable plan
        state = revised task/plan, updated evidence, actual remaining budget
        if no further useful refinement is identified: stop
execute the feasible plan, or expose the unresolved trade-off/blocker
```

The caller enforces the count and budget rather than relying on the model to remember them. Three means at most three nested-in-purpose external refinement levels after the initial plan for this example, not three mandatory calls or three enrichment touches. Nested tool calls and other reasoning still consume the actual budget. Keep the scope of each pass proportionate; carry selected source identities, evidence and work state rather than automatically replaying all history. Do not accept a revised plan solely because the model says it is better: check known dependencies, authority, required quality, actual evidence, feasible execution and any material cost estimates. A cheaper plan that drops a necessary acceptance check is not an improvement. No requirement to produce a new plan, save an enrichment or call every retrieval method.

## Agile change and the remaining critical path

A change to the task or requested order can invalidate the assumptions of the previous plan. Apply a small bounded reconsideration to the affected work, including the knowledge relevant to the changed plan. Retain completed results that still apply, account for consumed resources, and reconstruct the remaining path toward the **current outcome**. Do not restart unaffected work or attempt to recover already consumed tokens.

For example, with a 100-point capacity, 20 already consumed and a new 20-point request, 60 remain for other work. The available work may need to be reduced, re-ordered or accomplished differently; if the intended minimum outcome cannot fit, explain the trade-off to the human. Story points illustrate finite capacity, not a conversion to model tokens. Actual token counts, latency, costs and acceptance results are distinct measures. The critical path concerns completion time through dependencies; total resource expenditure includes work outside that path. There is no required heavy/light inference profile. Optimize the remaining work for the changed outcome, not the old plan.

A runtime change can trigger another small refinement episode when justified, but cannot reset the overall resource or authorization boundary. An inaccessible source is a blocker to diagnose, not a reason to repeatedly ask the model for the same evidence. Required independent review and conformance checks remain required.

## Evidence and implementation verification

The [retrieval contract](../methods/retrieval.md#evolving-knowledge-and-result-continuation) already supports reusing positions and changing or combining available methods as investigations evolve. The [Paper III experiment](../research/experiments/orchestration-quadrants/README.md) provides motivation for task-conditioned selection and switching, not a controlled demonstration that this external loop reduces tokens. Verify the actual integration by observing model and tool receipts, changed-plan inquiries, plan deltas and outcome acceptance. This is verification of the combined behavior, not a demand to re-establish that recursive invocation or iterative refinement is possible. Compare direct work, an initial knowledge-informed plan, and bounded refinement on comparable tasks; preserve failures and unnecessary passes as well as useful discoveries. Measure whether the additional inference avoids more work than it introduces, while maintaining required quality. Report missing internal attribution and unmeasured quantities explicitly. No separate model, new control plane, mandatory recursion, persistent reasoning trace, or model-weight access is implied.

The [lifecycle](../core/lifecycle.md), [public operations](../contracts/public-operations.md) and [conformance requirements](../conformance/requirements.md) continue to govern source access, authority, accepted enrichment and implementation claims. This guidance is not a modification of those requirements.
