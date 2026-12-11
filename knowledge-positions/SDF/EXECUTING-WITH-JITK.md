# The Token Economics of Agentic Orchestration

**Status:** non-normative application guidance within SDF 1.7.1. This chapter explains the practical economics of organizing intelligent work: how learned knowledge, available JITK knowledge and accumulated experience can enable the intended outcome with proportionate inference, retrieval, coordination and execution expenditure within the chosen orchestration. It does not specify an orchestration workflow, impose a new mandatory operation or change the UKC, lifecycle, or conformance contracts. The example below is an implementable option, not a certified runtime or a requirement for every task.

## The work is the starting point

An intelligence receives a task and an intended outcome. It already has learned knowledge and capabilities. Applicable experience and evidence from earlier work can be available through JITK. A specialist's assignment defines its objective and authority, not every discipline from which it may discover useful knowledge.

The objective is the simplest adequate way to complete the work. For a straightforward lookup, such as retrieving a sports score, use the direct appropriate operation. Do not add statistical analysis, cross-domain inquiry or recursive planning merely because those capabilities exist. The Bayesian experiment in Paper III illustrates recognition and application in a particular research investigation; it is neither a runtime component nor an execution prerequisite. Sometimes the right approach is direct native execution. Sometimes more initial reasoning eliminates unnecessary downstream work or reveals a problem that would otherwise appear much later. Neither a plan nor an orchestration flow is an end in itself. Do not introduce an additional orchestration framework simply to use JITK.

## Applying knowledge and intelligence to the work

**Insertion, not host loop.** The method below may be invoked within an existing planning, implementation, research, verification, recovery or other work loop. It receives the current task or exploratory purpose, applicable mission and outcomes, current work state, relevant knowledge and remaining constraints. It returns to the point of invocation with a useful finding, an applicable plan or change, confirmation that no change is necessary, or an unresolved limitation. The host retains its own execution state and termination conditions. Ordinary JITK retrieval remains independently available while work proceeds. Do not automatically invoke the refinement method for each task, tool call, completed activity or host iteration. Planning asks whether the approach is adequate; execution uses it and learns through doing. A discovery only changes the remaining work where it matters. An exploratory assignment can begin with a concrete need or useful next action even when the larger outcome is not yet articulated; evaluate that work against the authorized exploratory purpose rather than invent a final objective.

For work that benefits from deliberation, the following illustrates how an executable plan may develop inside the selected orchestration:

1. Understand the task, intended outcome, applicable authority and acceptance criteria. Use JITK where useful to recover relevant knowledge, decisions, evidence and experience.
2. Organize the task provisionally using available capabilities and known dependencies.
3. Draw upon the model's learned knowledge to recognize other methods, cross-domain correspondences, established principles, and lessons that might change the work. Investigate promising leads using authorized sources and available tools; do not assume a correspondence proves applicability.
4. Reorganize the actual work and its dependencies, using appropriate existing orchestration and workflow capabilities. Consider total expenditure and eventual outcome, not merely immediate token use.
5. **Return to Knowledge Positions against the revised plan.** Reconsider the positions already available in working context: the earlier inquiry addressed the earlier plan. Retrieve additional positions or original evidence when the revised dependencies or proposed method warrant it. No automatic source duplication or admission is implied.
6. Reconsider the revised task and plan using both learned knowledge and applicable evidence. Retain a materially better feasible plan; if the next refinement provides no useful improvement, stop. The proposed external recursion described below allows at most three successive refinement levels per planning event, with earlier termination. It is a bound of this example, not an SDF-wide depth requirement.
7. **Final mission and outcome check.** Before execution, compare the entire resulting plan, including the critical path, other required work, retained decisions, proposed changes and omitted activities, with the authoritative mission and all intended outcomes. Ask how each material choice serves the mission, whether the complete outcomes are still achievable, and whether the plan includes work the mission does not require. Examine and surface any mismatch rather than silently changing the mission or accepting a locally efficient but misaligned plan.
8. Return the aligned approach or finding to the calling work loop, which continues execution from its current state within existing authority and acceptance boundaries. If the current approach is already adequate, return immediately; no minimum number of refinement passes is required.

These are illustrative planning activities, not mandatory stages, agent roles, or a universal order of calls. An intelligence may interleave them with execution and investigation. A plan can include uncertainties to resolve during work rather than requiring exhaustive advance analysis. Within this bounded refinement method, the final mission check applies even when refinement stops early or reaches its depth limit. Its effort is proportionate to the task; a direct lookup does not require an additional planning ceremony.

## A bounded way to elicit and apply learned knowledge

The implementation boundary matters. A model's learned knowledge is not a set of externally searchable registers, and an ordinary inference API cannot certify that it has examined all of that knowledge. Asking a model to "check internally" does not establish that an exhaustive internal search occurred. It is possible, however, to elicit relevant learned principles, examples or analogies as observable output, and provide the current revised task as input to another inference call.

Existing methods provide starting points: [analogical prompting](https://proceedings.iclr.cc/paper_files/paper/2024/hash/4990dad2c1696224de42573d0222554a-Abstract-Conference.html) elicits model-generated examples or knowledge; [step-back prompting](https://proceedings.iclr.cc/paper_files/paper/2024/hash/592da1445a51e54a3987958b5831948f-Abstract-Conference.html) elicits underlying principles. Neither demonstrates exhaustive internal access or validates this combined JITK execution method. Use existing model invocation and tool interfaces rather than build another inference engine.

The constituent mechanisms are already demonstrated. [Programmatic recursive model invocation](https://arxiv.org/abs/2512.24601v3) and [iterative model self-refinement](https://proceedings.neurips.cc/paper_files/paper/2023/hash/91edff07232fb1b55a505a9e9f6c0ff3-Abstract-Conference.html) provide empirical precedents for passing changed inputs and intermediate results through successive model calls. The analogy to [receding-horizon control](https://sites.engineering.ucsb.edu/~jbraw/mpc/index.html) is also useful: act on the current feasible plan and reconsider remaining work as the observed state changes, rather than optimize an obsolete initial plan. This is a transferable control principle, not a requirement to implement a numerical control model. Together with the existing JITK operations, these provide available building blocks; reuse them without retesting generic recursion as a prerequisite. The specific integration question is whether revisiting the revised work with applicable knowledge and learned associations improves actual execution within its remaining budget.

A concrete implementation is an external, bounded feedback loop in the existing agent host, skill runner or orchestration framework. Its input on each refinement is the **current** task, current plan, useful knowledge identities and evidence already recovered, remaining resource budget, and unresolved dependencies. Its output is an actionable plan change or a reason to retain the current plan, not hidden reasoning. The next invocation receives the changed work, not just the original question and an instruction to try harder.

An example instruction for an existing model invocation:

> Consider the current intended outcome and provisional plan. Draw on learned knowledge across disciplines, not just the subject of the assigned task. Identify useful associations, established methods, and lessons that could simplify the remaining work, improve the outcome or prevent a downstream problem. Investigate promising associations when justified. Reorganize the proposed work and dependencies if there is a useful alternative. Then reconsider existing knowledge positions **against that revised plan**, and recover additional relevant evidence when warranted. Reapply learned knowledge and the evidence to the revised work. Return the feasible plan or material plan delta, unresolved dependencies, evidence or qualified leads, estimated remaining effort and whether another refinement would be useful. Do not invent savings, discard required checks or continue merely to fill a recursion allowance.

## Calling the method from an existing loop

Use the available native code or orchestration facility (for example JavaScript, Python or an existing workflow runner). The host can decide whether to invoke a model at all. An ordinary function, tool invocation or small scoped agent can perform an unresolved inquiry and return a compact result. No additional supervising agent is required. Reuse already established results rather than replay the full conversation or redistribute the whole corpus.

The following is a host-neutral reference procedure. A refinement level is one reconsideration of the current scoped work, possibly using existing tools or an additional inference call. The initial state is not counted as a refinement. At most three levels may be entered for this invocation, including delegated levels; the host owns that bound and remaining resource accounting. A child cannot create a fresh allowance. A second or third invocation receives the revised work and specific remaining question, not the original task repeated unchanged. A direct answer or established native operation may need zero additional model calls.

```text
apply_to_work(current_state, existing_host):
    retain mission, full outcomes, current work, applicable KPs and budget
    assess current approach using available evidence and existing rules

    for at most 3 refinement levels:
        if current approach is adequate: break
        if no useful inquiry remains or budget is insufficient: break
        select the smallest useful unresolved question
        use existing knowledge or deterministic computation if sufficient
        otherwise invoke existing intelligence with the scoped question
        consider learned cross-domain associations and investigate useful leads
        propose changed work only where warranted
        reapply relevant KPs to the revised work; resolve useful additional evidence
        reconsider the revised approach with learned knowledge and evidence
        account for actual work and expenditure
        retain useful findings and the best supported feasible approach
        if no further useful contribution: break

    check the entire applicable plan against mission and full outcomes
    if a material discrepancy or unresolved necessary condition remains:
        return limitation, evidence and proposed correction/clarification
    return applicable finding, unchanged approach or aligned plan delta

calling work loop:
    use the returned result at the current execution state
    continue the existing work or handle the specific unresolved condition
```

### Deterministic stopping and delegation

Use existing objective conditions when available: required source identities and versions verified, prerequisites present, dependency and acceptance checks satisfied, operation output established, or an existing deterministic procedure demonstrably applicable. Known insufficient budget, exhausted depth, an unavailable required source or absence of any useful remaining inquiry can also terminate refinement, with the appropriate incomplete or blocked result rather than false success. A fulfilled query may be complete without requiring a further model judgment. Where the sufficiency condition cannot be established mechanically, the existing intelligence judges relevance and adequacy; confidence alone does not establish evidence. An inconclusive pass does not force another pass.

For example, an existing host can express the dispatch decision in ordinary code:

```javascript
// Inputs are evaluated by existing task-specific checks, not invented scores.
// "sufficient" includes applicable evidence and the required plan/mission checks.
// null means the condition requires judgment rather than a deterministic verdict.
function nextRefinement({ sufficient, depth, affordable, usefulInquiry }) {
  if (sufficient === true) return "return-current";
  if (depth >= 3 || affordable === false || usefulInquiry === false)
    return "return-with-known-limitations";
  if (sufficient === null || affordable == null || usefulInquiry == null)
    return "resolve-specific-uncertainty";
  return "run-scoped-refinement";
}
```

This is a dispatch decision, not a universal definition of knowledge sufficiency. The caller accounts for every delegated refinement and the work it consumes, assesses returned evidence against the current question, and performs the final mission/outcome check before returning a changed approach for execution. If the available knowledge already establishes the next action, do not dispatch another inquiry. If the caller receives a useful result that resolves the uncertainty, return and continue. For small inquiries, aim for completion in seconds, not an obligatory planning ceremony; actual time depends on the operations and sources needed. No fixed latency promise or additional runtime dependency is implied.

The host can implement the above using its existing call/return mechanism or bounded recursive function. Do not require a separate orchestration architecture, invoke a model to make a known deterministic decision, or treat every completed work item as a trigger to restart the method. If later evidence materially changes the plan, reconsider only the affected remaining work, reusing relevant prior evidence and completed results. A newly discovered possible task is not automatically authorized scope. The overall resource, authority and mission boundaries remain in force.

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

A material runtime change can trigger a scoped invocation of the refinement insertion when justified, but cannot reset the overall resource or authorization boundary. Completion of an ordinary operation is not itself a trigger. Continue unaffected work. An inaccessible source is a blocker to diagnose, not a reason to repeatedly ask the model for the same evidence. Required independent review and conformance checks remain required.

## Evidence and implementation verification

The [retrieval contract](../methods/retrieval.md#evolving-knowledge-and-result-continuation) already supports reusing positions and changing or combining available methods as investigations evolve. The [Paper III experiment](../research/experiments/orchestration-quadrants/README.md) provides motivation for task-conditioned selection and switching, not a controlled demonstration that this external loop reduces tokens. Verify the actual integration by observing model and tool receipts, changed-plan inquiries, plan deltas and outcome acceptance. This is verification of the combined behavior, not a demand to re-establish that recursive invocation or iterative refinement is possible. Compare direct work, an initial knowledge-informed plan, and bounded refinement on comparable tasks; preserve failures and unnecessary passes as well as useful discoveries. Measure whether the additional inference avoids more work than it introduces, while maintaining required quality. Report missing internal attribution and unmeasured quantities explicitly. No separate model, new control plane, mandatory recursion, persistent reasoning trace, or model-weight access is implied.

The [lifecycle](../core/lifecycle.md), [public operations](../contracts/public-operations.md) and [conformance requirements](../conformance/requirements.md) continue to govern source access, authority, accepted enrichment and implementation claims. This guidance is not a modification of those requirements.
