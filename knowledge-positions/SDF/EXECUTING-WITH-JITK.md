# The Token Economics of Agentic Orchestration

**Status:** non-normative application guidance within SDF 1.7.1. This chapter explains the practical economics of organizing intelligent work: how learned knowledge, available JITK knowledge and accumulated experience can enable the intended outcome with proportionate inference, retrieval, coordination and execution expenditure within the chosen orchestration. It does not specify an orchestration workflow, impose a new mandatory operation or change the UKC, lifecycle, or conformance contracts. The example below is an implementable option, not a certified runtime or a requirement for every task.

## The work is the starting point

An intelligence receives a task and an intended outcome. It already has learned knowledge and capabilities. Applicable experience and evidence from earlier work can be available through JITK. A specialist's assignment defines its objective and authority, not every discipline from which it may discover useful knowledge.

The objective is the simplest adequate way to complete the work. For a straightforward lookup, such as retrieving a sports score, use the direct appropriate operation. Do not add statistical analysis, cross-domain inquiry or recursive planning merely because those capabilities exist. The Bayesian experiment in Paper III illustrates recognition and application in a particular research investigation; it is neither a runtime component nor an execution prerequisite. Sometimes the right approach is direct native execution. Sometimes more initial reasoning eliminates unnecessary downstream work or reveals a problem that would otherwise appear much later. Neither a plan nor an orchestration flow is an end in itself. Do not introduce an additional orchestration framework simply to use JITK.

## Applying knowledge and intelligence to the work

For work that benefits from deliberation, the following illustrates how an executable plan may develop inside the selected orchestration:

1. Understand the task, intended outcome, applicable authority and acceptance criteria. Use JITK where useful to recover relevant knowledge, decisions, evidence and experience.
2. Organize the task provisionally using available capabilities and known dependencies.
3. Draw upon the model's learned knowledge to recognize other methods, cross-domain correspondences, established principles, and lessons that might change the work. Investigate promising leads using authorized sources and available tools; do not assume a correspondence proves applicability.
4. Reorganize the actual work and its dependencies, using appropriate existing orchestration and workflow capabilities. Consider total expenditure and eventual outcome, not merely immediate token use.
5. **Return to Knowledge Positions against the revised plan.** Reconsider the positions already available in working context: the earlier inquiry addressed the earlier plan. Retrieve additional positions or original evidence when the revised dependencies or proposed method warrant it. No automatic source duplication or admission is implied.
6. Reconsider the revised task and plan using both learned knowledge and applicable evidence. Retain a materially better feasible plan; if the next refinement provides no useful improvement, stop. The proposed external recursion described below allows at most three successive refinement levels per planning event, with earlier termination. It is a bound of this example, not an SDF-wide depth requirement.
7. **Final mission and outcome check.** Before execution, compare the entire resulting plan, including the critical path, other required work, retained decisions, proposed changes and omitted activities, with the authoritative mission and all intended outcomes. Ask how each material choice serves the mission, whether the complete outcomes are still achievable, and whether the plan includes work the mission does not require. Examine and surface any mismatch rather than silently changing the mission or accepting a locally efficient but misaligned plan.
8. Execute the aligned plan, retaining the authority and acceptance boundaries. The task can be completed directly whenever a plan is already adequate; no minimum number of refinement passes is required.

These are illustrative planning activities, not mandatory stages, agent roles, or a universal order of calls. An intelligence may interleave them with execution and investigation. A plan can include uncertainties to resolve during work rather than requiring exhaustive advance analysis. Within this bounded refinement method, the final mission check applies even when refinement stops early or reaches its depth limit. Its effort is proportionate to the task; a direct lookup does not require an additional planning ceremony.

## A bounded way to elicit and apply learned knowledge

The implementation boundary matters. A model's learned knowledge is not a set of externally searchable registers, and an ordinary inference API cannot certify that it has examined all of that knowledge. Asking a model to "check internally" does not establish that an exhaustive internal search occurred. It is possible, however, to elicit relevant learned principles, examples or analogies as observable output, and provide the current revised task as input to another inference call.

Existing methods provide starting points: [analogical prompting](https://proceedings.iclr.cc/paper_files/paper/2024/hash/4990dad2c1696224de42573d0222554a-Abstract-Conference.html) elicits model-generated examples or knowledge; [step-back prompting](https://proceedings.iclr.cc/paper_files/paper/2024/hash/592da1445a51e54a3987958b5831948f-Abstract-Conference.html) elicits underlying principles. Neither demonstrates exhaustive internal access or validates this combined JITK execution method. Use existing model invocation and tool interfaces rather than build another inference engine.

The constituent mechanisms are already demonstrated. [Programmatic recursive model invocation](https://arxiv.org/abs/2512.24601v3) and [iterative model self-refinement](https://proceedings.neurips.cc/paper_files/paper/2023/hash/91edff07232fb1b55a505a9e9f6c0ff3-Abstract-Conference.html) provide empirical precedents for passing changed inputs and intermediate results through successive model calls. The analogy to [receding-horizon control](https://sites.engineering.ucsb.edu/~jbraw/mpc/index.html) is also useful: act on the current feasible plan and reconsider remaining work as the observed state changes, rather than optimize an obsolete initial plan. This is a transferable control principle, not a requirement to implement a numerical control model. Together with the existing JITK operations, these provide available building blocks; reuse them without retesting generic recursion as a prerequisite. The specific integration question is whether revisiting the revised work with applicable knowledge and learned associations improves actual execution within its remaining budget.

A concrete implementation is an external, bounded feedback loop in the existing agent host, skill runner or orchestration framework. Its input on each refinement is the **current** task, current plan, useful knowledge identities and evidence already recovered, remaining resource budget, and unresolved dependencies. Its output is an actionable plan change or a reason to retain the current plan, not hidden reasoning. The next invocation receives the changed work, not just the original question and an instruction to try harder.

An example instruction for an existing model invocation:

> Consider the current intended outcome and provisional plan. Draw on learned knowledge across disciplines, not just the subject of the assigned task. Identify useful associations, established methods, and lessons that could simplify the remaining work, improve the outcome or prevent a downstream problem. Investigate promising associations when justified. Reorganize the proposed work and dependencies if there is a useful alternative. Then reconsider existing knowledge positions **against that revised plan**, and recover additional relevant evidence when warranted. Reapply learned knowledge and the evidence to the revised work. Return the feasible plan or material plan delta, unresolved dependencies, evidence or qualified leads, estimated remaining effort and whether another refinement would be useful. Do not invent savings, discard required checks or continue merely to fill a recursion allowance.

An existing host can implement this as an external recursive refinement of the current task, using the model and JITK interfaces already available. For this example, the initial plan is not counted as a refinement; at most three further refinement levels are allowed. Direct work can bypass the loop. Each refinement level includes the revised-plan knowledge inquiry where relevant, rather than repeatedly searching for the original plan.

```text
state = authoritative mission, full intended outcomes, initial feasible plan,
        relevant evidence, remaining budget
if the work benefits from refinement:
    for at most 3 refinement levels:
        if another pass cannot be afforded: stop
        elicit useful learned associations for the current work
        investigate useful leads; propose revised work and dependencies
        reapply existing knowledge positions to the proposed revised plan
        recover additional relevant knowledge where warranted
        reconsider the proposed plan using the learned associations and evidence
        account for actual model and tool expenditure
        if no useful improvement or necessary correction: stop
        if evidence or authority is insufficient: resolve or expose the gap
        retain the best feasible plan, qualified evidence and remaining budget
        if further refinement has little value: stop
check the entire resulting plan against the mission and all intended outcomes
if material misalignment remains:
    identify the discrepancy and why it arose
    distinguish plan correction from a proposed mission/outcome change
    resolve within existing authority and remaining bounds, or seek clarification
    do not execute misaligned work as if it were aligned
else:
    execute toward the current outcome, or expose the trade-off/blocker
```

A revised plan is not accepted merely because the model proposed it. The model may make several ordinary calls within a refinement level; the existing host maintains the total depth and resource boundary. If an operation cannot be completed safely or within remaining resources, return the limitation instead of substituting an unverified result. This control logic describes how to combine demonstrated mechanisms, not a claim of a newly deployed host.

The caller enforces the count and budget rather than relying on the model to remember them. Three means at most three nested-in-purpose external refinement levels after the initial plan for this example, not three mandatory calls or three enrichment touches. Nested tool calls and other reasoning still consume the actual budget. Keep the scope of each pass proportionate; carry selected source identities, evidence and work state rather than automatically replaying all history. Do not accept a revised plan solely because the model says it is better: check known dependencies, authority, required quality, actual evidence, feasible execution and any material cost estimates. A cheaper plan that drops a necessary acceptance check is not an improvement. No requirement to produce a new plan, save an enrichment or call every retrieval method.

## When another operation is worth doing

The value of information is a familiar decision principle: a further inquiry is useful insofar as it can improve a decision, expose a useful opportunity, prevent a downstream failure or establish that the present plan is adequate. The [Bayesian analysis in Paper III](../research/paper-3.md#71-exploratory-experiment-when-a-different-operation-may-be-useful) found that task mix materially changes conclusions about effectiveness, and that a higher retrieval ranking is not necessarily more useful knowledge. The purpose is not to assign every action a probability, force a calculation, or optimize an abstract score. It is to recognize what the additional operation could contribute to the current work.

Qualified convergence can bring a consequential pattern or overlooked assumption to attention. It is a reason to examine the original evidence or a promising correspondence, not proof of an explanation or a mandatory signal-processing step. Useful knowledge may have delayed or unexpected value, so do not equate immediate task relevance with all possible value. Conversely, having enough evidence and a feasible path to the outcome is a reason to act rather than fill the remaining recursion allowance. An unresolved material dependency, applicable lesson or meaningful contradiction can justify changing methods or spending more effort. An unavailable source or repeated result does not automatically justify another call.

## The last check: mission and full outcomes

The purpose of refinement is not to make a plan more elegant in isolation. It is to improve the way the mission is accomplished. At the end of the refinement cycle, examine the whole proposed path, not just the last change or the longest dependency path. Compare it with the original authoritative mission as updated only by an authorized decision, the complete intended outcomes and applicable acceptance criteria. Reconsider relevant settled positions against that purpose when new evidence warrants it; settled does not mean immune to challenge.

If something is misaligned, identify what changed and why. The plan may be wrong; an unnecessary activity may have been introduced; an essential outcome may have been lost; a discovery may reveal a limitation or ambiguity in the mission itself. Correct the plan within the available authority and budget, or ask the mission owner whether the mission or outcomes should change. Preserve the existing decision until a change is authorized; do not reinterpret the mission merely to justify a preferred method. If correction is possible within the remaining refinement bound, recheck the resulting plan before execution. If not, expose the unresolved discrepancy and its implications. The depth ceiling is not permission to execute a known misaligned plan, nor does a mismatch automatically reset that ceiling.

A concise final question is sufficient for straightforward work: **How does this plan accomplish the mission and its full intended outcomes?** A consequential departure merits examination and, where needed, a human decision. This planning check complements rather than replaces required independent mission assurance and verification of the actual delivered outcome.

## Agile change and the remaining critical path

A change to the task or requested order can invalidate the assumptions of the previous plan. Apply a small bounded reconsideration to the affected work, including the knowledge relevant to the changed plan. Retain completed results that still apply, account for consumed resources, and reconstruct the remaining path toward the **current outcome**. Before executing the revised plan, check its entire remaining sequence, together with applicable completed work, against the mission and full authorized outcomes. Do not restart unaffected work or attempt to recover already consumed tokens.

For example, with a 100-point capacity, 20 already consumed and a new 20-point request, 60 remain for other work. The available work may need to be reduced, re-ordered or accomplished differently; if the intended minimum outcome cannot fit, explain the trade-off to the human. Story points illustrate finite capacity, not a conversion to model tokens. Actual token counts, latency, costs and acceptance results are distinct measures. The critical path concerns the longest dependency path through the remaining work under estimated durations; total resource expenditure includes work outside that path. Knowledge can change the activities and dependencies themselves, not just their order. There is no required heavy/light inference profile. Optimize the remaining work for the changed outcome, not the old plan.

A runtime change can trigger another small refinement episode when justified, but cannot reset the overall resource or authorization boundary. An inaccessible source is a blocker to diagnose, not a reason to repeatedly ask the model for the same evidence. Required independent review and conformance checks remain required.

## Evidence and implementation verification

The [retrieval contract](../methods/retrieval.md#evolving-knowledge-and-result-continuation) already supports reusing positions and changing or combining available methods as investigations evolve. The [Paper III experiment](../research/experiments/orchestration-quadrants/README.md) provides motivation for task-conditioned selection and switching, not a controlled demonstration that this external loop reduces tokens. Verify the actual integration by observing model and tool receipts, changed-plan inquiries, plan deltas and outcome acceptance. This is verification of the combined behavior, not a demand to re-establish that recursive invocation or iterative refinement is possible. Compare direct work, an initial knowledge-informed plan, and bounded refinement on comparable tasks; preserve failures and unnecessary passes as well as useful discoveries. Measure whether the additional inference avoids more work than it introduces, while maintaining required quality. Report missing internal attribution and unmeasured quantities explicitly. No separate model, new control plane, mandatory recursion, persistent reasoning trace, or model-weight access is implied.

The [lifecycle](../core/lifecycle.md), [public operations](../contracts/public-operations.md) and [conformance requirements](../conformance/requirements.md) continue to govern source access, authority, accepted enrichment and implementation claims. This guidance is not a modification of those requirements.
