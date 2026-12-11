---
type: MarkdownDocument
title: "Just-in-Time Knowledge III: The Token Economics of Agentic Orchestration"
tags: [jitk, paper-3, agentic-orchestration, token-economics, token-cost, workflow-control, deterministic-execution, value-enablement]
---

# Just-in-Time Knowledge III: The Token Economics of Agentic Orchestration

**Working research manuscript — December 11, 2026. Prepared for Albert Mowatt's review.** Not submitted or peer reviewed. No authorship or publication approval is implied.

Companion to [Paper I — Beyond the Context Window](paper.md) and [Paper II — From Knowledge Description to Value Enablement](paper-2.md).

## Abstract

Agentic orchestration allocates intelligence, not merely work. The arrangement of model calls, dependency edges, state transitions, feedback loops and communication determines how often intelligence must read, reason, generate, verify and recover. This manuscript proposes a token-cost classification for the orchestration patterns collected in prior working research, distinguishing the topology of work from the cost of its realization. The hypothesis is that selective reuse of verified knowledge, deterministic control flow, bounded context transfer and evidence-driven escalation can reduce redundant model expenditure without sacrificing mission attainment. We present an initial qualitative catalogue, an analytical cost model and a falsifiable experimental design. The catalogue is a reasoned hypothesis, not a measured benchmark; external studies provide supporting evidence, not validation of these individual classifications.

## 1. Research question

Paper I studies how knowledge can be accessed without reconstructing the entire context; Paper II studies recognition and application of knowledge. Paper III asks how the application of intelligence itself should be organized so that the amount of reasoning expended is proportionate to the outcome.

What orchestration structure realizes an accepted outcome with the least unnecessary model work? When does additional intelligence produce enough value to justify its cost? Can just-in-time knowledge and deterministic execution reduce repeated work while preserving discovery, judgment and safety?

Token efficiency is not token minimization at any cost. A failed inexpensive attempt, a defective implementation, or a missed critical insight can be more costly than a carefully justified expensive flow. Compare outcomes at the same required quality, scope, and risk.

## 2. Scope and provenance

The working corpus is the [nine orchestration visuals and tagged source index](https://github.com/l00p3rl00p/quatrus-scratchpad/tree/main/references/orchestration) and [additional control-flow research](https://github.com/l00p3rl00p/quatrus-scratchpad/blob/main/references/orchestration/additional-control-flows-research.md). F01–F20 follow the Top 20 Agentic Orchestration Methods visual; F21–F34 follow the supplementary research sequence. F35–F49 explicitly cover additional named patterns or capabilities in the wider atlas and RAG references. IDs are local manuscript anchors, not UKC identifiers. Aliases and specializations remain visible for recovery; they are not claims of 49 distinct primitive architectures. Sequential RAG and routed RAG are instances of F16 and F02; tool use, skill loading and state graph are annotated even though not standalone flows. No original image or source is altered.

The formal workflow literature [1] distinguishes routing, synchronization, cancellation, state and multiple-instance semantics. These may be realized deterministically or via models. Separately, distinguish (a) reusable workflow template, (b) actual execution graph, (c) observed run trace, (d) model/harness configuration, and (e) offline search or training.

## 3. Cost model

For a run comprising actual model calls i = 1..N, define total logical model tokens:

    T = sum_i (input_i + output_i)

Count cached input in logical input but record cached and uncached input separately for cost. If a provider includes reasoning tokens in output, do not add them again; otherwise account for separately reported reasoning using the provider's documented semantics. Mark unavailable usage unknown rather than zero. Measure model-priced expenditure independently:

    C = sum_i (uncached_input_i * input_price_i
             + cached_input_i * cache_price_i
             + output_i * output_price_i) + separately billed items

Prices are dated and normalized per token. Also capture elapsed time, tool/API costs, deterministic CPU, and human interventions. Parallel calls can reduce elapsed time while total tokens increase.

The principal structural drivers are duplicated fixed instructions and evidence, communication payloads, repeated loops, branching width, hierarchy depth, failed work, and planning/replanning. For n agents and r rounds, all-to-all directed message deliveries can reach r*n*(n-1); actual input tokens depend on payload and batching. For a growing transcript reread across r rounds, cumulative reading can grow quadratically in r if appended content is fixed per round. A full b-ary recursive tree of depth d has sum_{k=0..d} b^k nodes; only model-executed nodes incur LM tokens. These are conditional structural models, not observed costs.

A two-stage cascade with early-stage cost T1, escalation probability p and incremental escalation cost T2 has expected tokens T1 + p*T2 (include validation and transition costs). Relative to direct expensive execution cost Td, it saves tokens only when T1 + p*T2 < Td at equivalent accepted quality. An inexpensive model is not necessarily a low-token model; price and token count must remain separate.

For a population of runs, use tokens per accepted outcome = sum(all run tokens) / count(accepted outcomes), undefined when none accepted. Include retries, failures, cancelled model work already consumed, and orchestration calls. Report success, quality and latency distributions independently. Never use this ratio to hide severe defects or unacceptable risk.

## 4. Initial flow-level token-cost tags

These are qualitative, mechanism-based priors on incremental model expenditure relative to a competent direct realization of comparable work using the same model/harness, not absolute token thresholds or measured ratios. **L (low):** few additional model calls or deterministic control. **M (moderate):** bounded extra model work or context transfer. **H (high):** multiple complete attempts, substantial context duplication or iterative coordination. **VH (very high):** potentially expanding, dense or open-ended repeated reasoning. Ranges express genuine realization sensitivity. A deterministic implementation of a control step may add zero inference tokens regardless of overall task size. Every row has status HYPOTHESIS until measured for a specified workload and configuration. These tags guide investigation, not a hard selection rule or budget cap.

| Flow ID | Pattern / capability | Token-cost tag | Main sensitivity | Rationale and condition |
| --- | --- | --- | --- | --- |
| F01 | Sequential chaining / pipeline | L–M | stages | Repeated handoffs; cheap when each step is distinct and context is compact. |
| F02 | Routing / triage | L | router | One selected branch; deterministic routing can add no LM calls. |
| F03 | Parallel fan-out / fan-in | M–H | width | All branches run; wall-clock speed is not token savings. |
| F04 | Evaluator–optimizer / critic loop | H | rounds | Generator plus critique and revision; stop on acceptance. |
| F05 | Skill loading | L | context | Capability, not a flow; inject only relevant skill text; deterministic dispatch adds no LM calls. |
| F06 | Peer-to-peer handoff / handoff chain | M | handoffs | Repeated context transfer; scope packets to recipient. |
| F07 | Blackboard / shared workspace | L–H | reads | Deterministic updates cheap; polling and rereading shared state expensive. |
| F08 | Event-driven / pub-sub | L | events | No model work while idle if event-driven; filter irrelevant events. |
| F09 | Swarm / emergent | VH | width, rounds, edges | Unbounded peer interactions and repeated exploration amplify cost. |
| F10 | Group chat / debate | VH | width, rounds, transcript | Repeated shared transcript and synthesis; use when distinct judgments matter. |
| F11 | Orchestrator–workers / supervisor | M–H | workers, replans | Root planning, dispatch, handoff, synthesis; preserve leaf scope. |
| F12 | Ledger-driven | L | state reads | Deterministic state tracking is cheap; repeated LLM status interpretation is not. |
| F13 | Hierarchical manager–worker | H–VH | depth, width | Repeated decomposition and aggregation at every level. |
| F14 | Dual loop / actor–critic | H–VH | rounds | Two iterative roles; online learning can add further cost. |
| F15 | Human-in-the-loop | L | escalations | Human wait is not LM tokens; avoid continuous reasoning during approval. |
| F16 | Retrieval-augmented flow / RAG-net | L–M | context, retrieval rounds | Selective evidence reduces replay; iterative broad retrieval can inflate prompts. |
| F17 | Reinforcement swarm | VH | episodes, width, rounds | Separate offline training/search cost from deployed inference cost. |
| F18 | Memory-centric agent mesh | H | edges, context | Shared state may save replay; dense communication and broad reads cost tokens. |
| F19 | Recursive decomposition | VH | depth, branching | Can grow geometrically; deterministic dependency batching limits duplication. |
| F20 | Self-correcting / Reflexion | M–H | rounds | Repeated generation and review, sometimes full-history replay. |
| F21 | Race / first valid completion | M–H | width, cancellation | Launch alternatives; cancellation saves only unfinished work. |
| F22 | Quorum / partial join | M–H | width, quorum | Partial joins save cost only if residual work is avoided or cancelled. |
| F23 | Deferred choice | L | events | Wait for real discriminating evidence rather than evaluate all branches. |
| F24 | Interleaved execution | L | coordination | Mutual non-overlap is schedulable without LM deliberation. |
| F25 | Milestone-activated flow | L | events | Deterministic state predicates activate only applicable work. |
| F26 | Mutually exclusive subflows | L | locks | Serialize conflicting work with deterministic constraints; no model lock manager needed. |
| F27 | Dynamic fan-out | M–H | discovered width | Create work only as needed; can expand rapidly without duplicate checks. |
| F28 | Acceptance-driven cascade | L–M | escalation probability | Early acceptance avoids expensive branches; worst case runs entire cascade. |
| F29 | Speculative execution | M–H | misprediction | May reduce latency, but discarded speculative work consumes tokens. |
| F30 | Dependency-ready execution | L–M | planning | Deterministic ready queue; avoid phase barriers and repeated plans. |
| F31 | Progressive agent elimination | M | pruning cost, residual width | Reduce later participants; pruning itself has cost; compare to fixed team. |
| F32 | Runtime graph rewriting | M–H | replans | Local graph edits can avoid restarting; frequent LM replans can dominate. |
| F33 | Graph-memory-directed flow | L–M | retrieval, adaptation | Reuse successful routing structure; validate current applicability. |
| F34 | Stigmergic flow | L–H | events, reads | Artifact changes can trigger targeted action; polling all artifacts can be costly. |
| F35 | Single-agent direct | L | base work | Comparison baseline; not inherently cheap if the task itself is large. |
| F36 | ReAct | M–H | tool rounds, transcript | Repeated reason-act-observe calls and tool-output replay. |
| F37 | Autonomous goal loop | H–VH | rounds, stopping | Open-ended actions, repeated deliberation and uncertain termination. |
| F38 | Tree search / branch-and-evaluate | VH | depth, branching | Candidate expansion and evaluation grow rapidly; prune on evidence. |
| F39 | Map-reduce | M–H | width, reducer context | Distinct partitions plus aggregation; deterministic map/reduce can be cheap. |
| F40 | Voting / self-consistency / independent ensemble | H | samples | Multiple complete attempts; deterministic voting avoids a judge call. |
| F41 | Peer mesh | H–VH | edges, rounds | Potentially all-to-all message traffic; restrict edges to actual dependencies. |
| F42 | Auction / market allocation | M–H | bidders, rounds | Bids and allocation incur LM calls if not algorithmic. |
| F43 | Generated / learned topology | H | search, replans | Separate expensive design/optimization from amortized execution. |
| F44 | Mixture-of-agents | H–VH | models, layers | Multiple full proposals and aggregation layers; not MoE internal routing. |
| F45 | DAG / state graph | L–M | scheduler, nodes | Graph is a representation; deterministic scheduling does not require model calls. |
| F46 | Planner–executor | M | planning, replans | Bounded plan then execute; avoid replanning after every successful action. |
| F47 | Tool use | L–H | tool output, rounds | Capability, not a flow; deterministic batches may require only one inference. |
| F48 | Parallel agentic RAG | M–H | retrieval width, synthesis | Parallel search may save elapsed time; duplicated evidence and merges raise tokens. |
| F49 | Critique/re-query agentic RAG | M–H | retrieval rounds | Repeated retrieval and evaluation; stop when evidence sufficient. |

High and very-high ranges merit investigation before routine deployment; they are not prohibitions. A bounded red team, for instance, may be worthwhile where independent error discovery has high value. A low-tag flow may still perform badly if it loads huge context or repeats expensive tool calls. Conversely a high-tag flow may become cheap through deterministic scheduling, narrow packets, or effective pruning.

## 5. Empirical precedents and limitations

- Kim et al. [2] evaluate five agent architectures across four benchmarks and 180 configurations at standardized budgets. Outcomes depend on task parallelizability and coordination; sequential reasoning degraded in their multi-agent configurations. The result supports task-conditioned selection, not universal superiority.
- Wang et al. [3] report that dynamic agent elimination lowered prompt tokens by 21.6% and completion tokens by 18.4% on average against their selected baselines. This motivates pruning; it does not establish the absolute cost of F31.
- Chen et al. [4] demonstrate model-cascade cost/quality tradeoffs. Their reported monetary savings are not equivalent to token savings and do not directly establish deterministic-first routing.
- Kim et al. [5] report up to 3.7x latency speedup and 6.7x monetary cost savings for their parallel function-calling compiler relative to ReAct in evaluated workloads. This is evidence for separating planning and scheduling, not proof that every parallel run uses fewer tokens.
- Zhang et al. [6] report automated workflow search and low inference prices on particular tasks. Offline workflow generation/search and online inference must be reported separately.
- Bai et al. [7], a 2026 preprint, report strong input-token dominance and substantial run-to-run variability in agentic coding. Token counts and task difficulty alone do not predict success reliably.
- Nandi et al. [8], a November 2026 preprint, report coordinated architectures consuming 1.4–4.7 times baseline tokens on their enterprise SOP benchmark. Their deterministic simulated tool environment isolates some architectural effects but is not evidence of live production tool behavior.

The formal patterns supply control semantics, not token measurements. The primary studies use different workloads, models, baselines, prices and outcome metrics. Their numbers must not be pooled into a universal rank. All 49 tags in Section 4 remain hypotheses; no local execution trace or empirical result is fabricated.

## 6. JITK and proportionate intellectual work

Proposed mechanism: separate knowledge discovery, deterministic operations and judgment. Retrieve relevant source-backed positions before repeating analysis; reuse settled decisions when evidence remains current. Resolve contradictions or changed assumptions, and reserve independent reasoning for uncertainty or material risk. Transfer source IDs and concise qualified handoffs rather than full transcripts by default; retain enough original evidence to verify. Native schedulers can enforce readiness, joins, state transitions, cancellation and ledger tracking. Intelligence chooses goals, interprets ambiguous evidence, selects or changes plans, and handles exceptional conditions.

An orchestrator is itself a consumer of intelligence and must be measured. Avoid replacing agent overhead with an equally expensive root. Do not mandate a particular topology, model, step count, arbitrary context limit, or escalation threshold without task-specific evidence. Do not use the independent Session Recorder as a JITK bypass. This research does not amend SDF or any existing architecture.

## 7. Experimental design — not yet executed

H1: At equal accepted outcome quality, selective knowledge access reduces redundant input tokens relative to full context replay.
H2: Deterministic control of dependency readiness, joins and state transitions reduces coordination tokens relative to LM-mediated control of the same flow.
H3: Acceptance-driven escalation and pruning improve tokens per accepted outcome when early evidence reliably predicts sufficiency.
H4: Dense communication, recursive expansion and repeated re-verification increase total token expenditure, with benefits conditional on task and independent information gain.

Use paired tasks with fixed mission, original sources, tools, model version, harness settings, temperature where supported, permissions, acceptance checks and repository start state. Stratify by task dependency structure, uncertainty and risk (simple known operation, independent batch, dependency-constrained coding, ambiguous discovery, and high-risk independent review). Compare direct, bounded sequential, centralized, parallel, debate, cascade, deterministic DAG and pruning realizations where each is appropriate. Then test JITK context selection versus equivalent authorized full-context input within the same topology. Do not force unsuitable flows onto tasks just to fill a matrix. Capture actual native usage, source retrieval receipts, tool calls, retries, stop reasons, handoffs, cancellation, cache accounting and independent acceptance results. Use repeated paired runs; select sample size using pilot variability and a predeclared precision/power criterion, not an arbitrary universal number. Measure failed runs, median and tail cost, acceptance rate and confidence intervals; publish raw observations with provenance and analysis version. Prefer actual tools and real acceptance checks for the local engineering experiment; label simulations separately. Evaluate task-specific Pareto frontiers; report negative and null findings. Calibrate tags by observed distributions for a defined workload, retaining estimates and observed evidence separately. No tests have been conducted for this manuscript.

## 8. Conclusion

The unit of optimization is useful, accepted work, not the number of agents or token count in isolation. The prospective contribution of Paper III is a source-backed, testable way to recognize when orchestration is spending intelligence on progress and when it is spending intelligence on orchestration itself. The initial classification is deliberately revisable; establish measured distributions before asserting cost classes as empirical facts or implementing a universal policy.

## References

1. Russell, N., ter Hofstede, A. H. M., van der Aalst, W. M. P., & Mulyar, N. (2006). [Workflow Control-Flow Patterns: A Revised View](https://research.tue.nl/p/en/research-outputs/workflow-control-flow-patterns-a-revised-view).
2. Kim, Y., et al. (2025). [Towards a Science of Scaling Agent Systems](https://arxiv.org/abs/2512.08296).
3. Wang, Z., et al. (2025). [AgentDropout: Dynamic Agent Elimination for Token-Efficient and High-Performance LLM-Based Multi-Agent Collaboration](https://aclanthology.org/2025.acl-long.1170/). ACL.
4. Chen, L., Zaharia, M., & Zou, J. (2023). [FrugalGPT](https://arxiv.org/abs/2305.05176).
5. Kim, S., et al. (2024). [An LLM Compiler for Parallel Function Calling](https://proceedings.mlr.press/v235/kim24y.html). ICML.
6. Zhang, J., et al. (2025). [AFlow: Automating Agentic Workflow Generation](https://proceedings.iclr.cc/paper_files/paper/2025/hash/5492ecbce4439401798dcd2c90be94cd-Abstract-Conference.html). ICLR.
7. Bai, L., et al. (2026). [How Do AI Agents Spend Your Money? Analyzing and Predicting Token Consumption in Agentic Coding Tasks](https://arxiv.org/abs/2604.22750). Preprint.
8. Nandi, S., et al. (2026). [Agent Architecture Cost-Success Trade-offs: A Controlled Evaluation across Enterprise-Style SOPs](https://arxiv.org/abs/2611.12953). Preprint.
