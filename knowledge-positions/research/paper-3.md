---
type: MarkdownDocument
title: "Just-in-Time Knowledge III: The Token Economics of Agentic Orchestration"
tags: [jitk, paper-3, agentic-orchestration, token-economics, token-cost, empirical-effectiveness, outcome-quality, workflow-control, deterministic-execution, value-enablement]
---

# Just-in-Time Knowledge III: The Token Economics of Agentic Orchestration

**Working research manuscript — December 11, 2026. Prepared for Albert Mowatt's review.** Not submitted or peer reviewed. No authorship or publication approval is implied.

Companion to [Paper I — Beyond the Context Window](paper.md) and [Paper II — From Knowledge Description to Value Enablement](paper-2.md).

## Abstract

Agentic orchestration allocates intelligence, not merely work. The arrangement of model calls, dependency edges, state transitions, feedback loops and communication determines how often intelligence must read, reason, generate, verify and recover. This manuscript proposes a token-cost classification for the orchestration patterns collected in prior working research, distinguishing the topology of work from the cost of its realization. The hypothesis is that selective reuse of verified knowledge, deterministic control flow, bounded context transfer and evidence-driven escalation can reduce redundant model expenditure without sacrificing mission attainment. We present an initial qualitative catalogue, an analytical cost model, separately coded empirical effectiveness evidence, and a falsifiable experimental design. The catalogue is a reasoned hypothesis, not a measured benchmark; external studies provide supporting evidence, not validation of these individual classifications.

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

## 4. Flow, token expenditure and empirical effectiveness

These are qualitative, mechanism-based priors on incremental model expenditure relative to a competent direct realization of comparable work using the same model/harness, not absolute token thresholds or measured ratios. **L (low):** few additional model calls or deterministic control. **M (moderate):** bounded extra model work or context transfer. **H (high):** multiple complete attempts, substantial context duplication or iterative coordination. **VH (very high):** potentially expanding, dense or open-ended repeated reasoning. Ranges express genuine realization sensitivity. A deterministic implementation of a control step may add zero inference tokens regardless of overall task size. Every token-cost row has status HYPOTHESIS until measured for a specified workload and configuration. These tags guide investigation, not a hard selection rule or budget cap.

The third dimension is independently evidence-coded: FAVORABLE / BOUNDED means favorable measured outcome or maintained quality for a specific realization and comparator; UNFAVORABLE / BOUNDED means lower or no improved quality in a tested realization despite higher cost, not global inferiority; MIXED means outcomes vary by task, implementation or comparator (some evidence is adjacent rather than isolated, as stated); UNESTABLISHED means no sufficiently matched outcome study extracted in this review, not evidence of ineffectiveness. Numeric accuracy, success, F1 and Brier metrics are not interchangeable. Favorable tags do not imply significance unless explicitly supported. For adjacent evidence, the exact named variant is not independently validated.

| Flow ID | Pattern / capability | Token-cost tag | Main sensitivity | Rationale and condition | Empirical effectiveness tag | Evidence and scope |
| --- | --- | --- | --- | --- | --- | --- |
| F01 | Sequential chaining / pipeline | L–M | stages | Repeated handoffs; cheap when each step is distinct and context is compact. | MIXED | [9] forecasting: best observed Brier 0.153, no significant pairwise differences; [10] financial extraction: lowest F1 among four tested flows. |
| F02 | Routing / triage | L | router | One selected branch; deterministic routing can add no LM calls. | MIXED | [4] learned model selection supports conditional routing; [8] triage swarm outcomes depend on blueprint and task. Neither isolates generic routing. |
| F03 | Parallel fan-out / fan-in | M–H | width | All branches run; wall-clock speed is not token savings. | MIXED | [2] independent agents vary sharply with decomposability; [10] parallel extraction improves on sequential; [9] independent ensemble is observed cost–quality frontier. |
| F04 | Evaluator–optimizer / critic loop | H | rounds | Generator plus critique and revision; stop on acceptance. | FAVORABLE / BOUNDED | [10] reflexive extraction has highest F1; [11] isolated revision beats or matches unguided debate. Neither establishes superiority of every critic loop. |
| F05 | Skill loading | L | context | Capability, not a flow; inject only relevant skill text; deterministic dispatch adds no LM calls. | MIXED | [8] high-quality skills 73.1%, degraded skills 59.8%, baseline 67.4% macro success; this is skill quality plus execution, not loading alone. |
| F06 | Peer-to-peer handoff / handoff chain | M | handoffs | Repeated context transfer; scope packets to recipient. | MIXED | [8] triage swarm/handoff results depend on blueprint; [2] decentralized coordination task-dependent. Handoff mechanism not isolated. |
| F07 | Blackboard / shared workspace | L–H | reads | Deterministic updates cheap; polling and rereading shared state expensive. | UNESTABLISHED | No isolated comparative blackboard result verified in this review. |
| F08 | Event-driven / pub-sub | L | events | No model work while idle if event-driven; filter irrelevant events. | UNESTABLISHED | Formal event semantics [1], no isolated agentic effectiveness comparison verified. |
| F09 | Swarm / emergent | VH | width, rounds, edges | Unbounded peer interactions and repeated exploration amplify cost. | MIXED | [8] triage swarm ranges 65.4–70.5% versus 67.4% baseline; narrower than unrestricted emergent swarm. |
| F10 | Group chat / debate | VH | width, rounds, transcript | Repeated shared transcript and synthesis; use when distinct judgments matter. | UNFAVORABLE / BOUNDED | [11] unguided homogeneous debate matched or fell below isolated revision at 2.1–3.4× tokens; [9] peer debate observed dominated. Does not cover structured adversarial review. |
| F11 | Orchestrator–workers / supervisor | M–H | workers, replans | Root planning, dispatch, handoff, synthesis; preserve leaf scope. | MIXED | [8] orchestrator-v1 58.2%, v2 75.6%, baseline 67.4%; [2] centralized positive on decomposable finance, negative on sequential planning; [9] observed dominated; [12] compact rover tasks no reliable aggregate improvement. |
| F12 | Ledger-driven | L | state reads | Deterministic state tracking is cheap; repeated LLM status interpretation is not. | UNESTABLISHED | No controlled isolation of deterministic ledger effect on accepted outcomes. |
| F13 | Hierarchical manager–worker | H–VH | depth, width | Repeated decomposition and aggregation at every level. | MIXED | [10] hierarchical extraction exceeds sequential and parallel but trails reflexive; [2] centralized topology task-sensitive (not a multi-level hierarchy test). |
| F14 | Dual loop / actor–critic | H–VH | rounds | Two iterative roles; online learning can add further cost. | UNESTABLISHED | No isolated actor–critic workflow outcome comparison verified. |
| F15 | Human-in-the-loop | L | escalations | Human wait is not LM tokens; avoid continuous reasoning during approval. | UNESTABLISHED | No comparable isolated human-gate outcome study verified; safety and human judgment not reducible to benchmark accuracy. |
| F16 | Retrieval-augmented flow / RAG-net | L–M | context, retrieval rounds | Selective evidence reduces replay; iterative broad retrieval can inflate prompts. | UNESTABLISHED | Retrieval is a capability; no matched direct-versus-RAG flow effectiveness study verified for this classification. |
| F17 | Reinforcement swarm | VH | episodes, width, rounds | Separate offline training/search cost from deployed inference cost. | UNESTABLISHED | No isolated reinforcement-swarm comparison verified; training and inference separate. |
| F18 | Memory-centric agent mesh | H | edges, context | Shared state may save replay; dense communication and broad reads cost tokens. | UNESTABLISHED | Shared long-term memory plus mesh not isolated in verified studies. |
| F19 | Recursive decomposition | VH | depth, branching | Can grow geometrically; deterministic dependency batching limits duplication. | UNESTABLISHED | No controlled recursive-decomposition comparison verified; do not infer poor quality from branching cost. |
| F20 | Self-correcting / Reflexion | M–H | rounds | Repeated generation and review, sometimes full-history replay. | FAVORABLE / BOUNDED | [10] reflexive extraction leads F1; [11] isolated self-revision improves over zero-shot in tested models. |
| F21 | Race / first valid completion | M–H | width, cancellation | Launch alternatives; cancellation saves only unfinished work. | UNESTABLISHED | [1] establishes control semantics, not LLM outcome effect. |
| F22 | Quorum / partial join | M–H | width, quorum | Partial joins save cost only if residual work is avoided or cancelled. | UNESTABLISHED | [1] partial join formalism; no isolated comparative LLM outcome result verified. |
| F23 | Deferred choice | L | events | Wait for real discriminating evidence rather than evaluate all branches. | UNESTABLISHED | [1] deferred-choice semantics; effectiveness depends on discriminating event. |
| F24 | Interleaved execution | L | coordination | Mutual non-overlap is schedulable without LM deliberation. | UNESTABLISHED | [1] interleaving formalism, no isolated comparative LLM effectiveness. |
| F25 | Milestone-activated flow | L | events | Deterministic state predicates activate only applicable work. | UNESTABLISHED | [1] milestone formalism, no isolated comparative LLM effectiveness. |
| F26 | Mutually exclusive subflows | L | locks | Serialize conflicting work with deterministic constraints; no model lock manager needed. | UNESTABLISHED | [1] mutual exclusion formalism; correctness invariant distinct from task-success benchmark. |
| F27 | Dynamic fan-out | M–H | discovered width | Create work only as needed; can expand rapidly without duplicate checks. | UNESTABLISHED | [1] dynamic instance semantics; no matched LLM dynamic-fan-out outcome result verified. |
| F28 | Acceptance-driven cascade | L–M | escalation probability | Early acceptance avoids expensive branches; worst case runs entire cascade. | FAVORABLE / BOUNDED | [4] learned model cascades preserve or improve evaluated accuracy at lower monetary cost; deterministic-first agentic adaptation not tested. |
| F29 | Speculative execution | M–H | misprediction | May reduce latency, but discarded speculative work consumes tokens. | UNESTABLISHED | Speculation sources in supplementary research; no verified task-quality comparison extracted for this review. |
| F30 | Dependency-ready execution | L–M | planning | Deterministic ready queue; avoid phase barriers and repeated plans. | FAVORABLE / BOUNDED | [5] LLMCompiler maintains or improves accuracy on evaluated function-calling workloads while reducing latency/cost; not all dependency graphs. |
| F31 | Progressive agent elimination | M | pruning cost, residual width | Reduce later participants; pruning itself has cost; compare to fixed team. | FAVORABLE / BOUNDED | [3] AgentDropout reports average task-score improvement of 1.14 with fewer prompt/completion tokens; no universal pruning guarantee. |
| F32 | Runtime graph rewriting | M–H | replans | Local graph edits can avoid restarting; frequent LM replans can dominate. | UNESTABLISHED | Runtime graph rewriting identified in supplementary research; outcome comparison not verified here. |
| F33 | Graph-memory-directed flow | L–M | retrieval, adaptation | Reuse successful routing structure; validate current applicability. | UNESTABLISHED | Graph-memory-directed flow identified in supplementary research; matched outcome result not verified here. |
| F34 | Stigmergic flow | L–H | events, reads | Artifact changes can trigger targeted action; polling all artifacts can be costly. | UNESTABLISHED | Stigmergic coordination identified in supplementary research; no matched outcome result verified here. |
| F35 | Single-agent direct | L | base work | Comparison baseline; not inherently cheap if the task itself is large. | MIXED | [2,8,12] strong baseline for coupled/sequential tasks; loses to some coordinated configurations on decomposable tasks. Not a universal ranking. |
| F36 | ReAct | M–H | tool rounds, transcript | Repeated reason-act-observe calls and tool-output replay. | MIXED | [5] compiler improves over sequential ReAct function calling; [13] ReAct depends on agent architecture and model; no universal ReAct ranking. |
| F37 | Autonomous goal loop | H–VH | rounds, stopping | Open-ended actions, repeated deliberation and uncertain termination. | UNESTABLISHED | No isolated autonomous-goal-loop outcome comparison verified. |
| F38 | Tree search / branch-and-evaluate | VH | depth, branching | Candidate expansion and evaluation grow rapidly; prune on evidence. | UNESTABLISHED | No verified tree-search task outcome comparison extracted in this review. |
| F39 | Map-reduce | M–H | width, reducer context | Distinct partitions plus aggregation; deterministic map/reduce can be cheap. | UNESTABLISHED | Map/reduce partition and aggregation not isolated from generic parallelism in verified studies. |
| F40 | Voting / self-consistency / independent ensemble | H | samples | Multiple complete attempts; deterministic voting avoids a judge call. | MIXED | [9] independent ensemble favorable observed frontier; [11] plurality can discard correct candidate in debate; independent ensemble and consensus not equivalent. |
| F41 | Peer mesh | H–VH | edges, rounds | Potentially all-to-all message traffic; restrict edges to actual dependencies. | MIXED | [2] decentralized coordination varies by benchmark; full peer mesh not separately isolated. |
| F42 | Auction / market allocation | M–H | bidders, rounds | Bids and allocation incur LM calls if not algorithmic. | UNESTABLISHED | No matched market/auction allocation outcome result verified. |
| F43 | Generated / learned topology | H | search, replans | Separate expensive design/optimization from amortized execution. | FAVORABLE / BOUNDED | [6] AFlow reports 5.7% average improvement across six evaluated benchmarks; workflow-search cost and transfer require separate evaluation. |
| F44 | Mixture-of-agents | H–VH | models, layers | Multiple full proposals and aggregation layers; not MoE internal routing. | UNESTABLISHED | No matched mixture-of-agents outcome evidence extracted in this review. |
| F45 | DAG / state graph | L–M | scheduler, nodes | Graph is a representation; deterministic scheduling does not require model calls. | FAVORABLE / BOUNDED | [5] compiler supports dependency-aware scheduling for tool tasks; graph representation itself has no intrinsic accuracy effect. |
| F46 | Planner–executor | M | planning, replans | Bounded plan then execute; avoid replanning after every successful action. | FAVORABLE / BOUNDED | [5] separates planning from execution and evaluates the realized compiler; generic planner–executor not independently isolated. |
| F47 | Tool use | L–H | tool output, rounds | Capability, not a flow; deterministic batches may require only one inference. | UNESTABLISHED | Tool use is a capability; no universal flow-quality score; measure relevant tool access against a matched control. |
| F48 | Parallel agentic RAG | M–H | retrieval width, synthesis | Parallel search may save elapsed time; duplicated evidence and merges raise tokens. | UNESTABLISHED | No matched parallel agentic RAG accuracy comparison extracted; do not transfer general parallel research as direct RAG evidence. |
| F49 | Critique/re-query agentic RAG | M–H | retrieval rounds | Repeated retrieval and evaluation; stop when evidence sufficient. | UNESTABLISHED | No matched critique/re-query RAG accuracy comparison extracted. |

High and very-high ranges merit investigation before routine deployment; they are not prohibitions. A bounded red team, for instance, may be worthwhile where independent error discovery has high value. A low-tag flow may still perform badly if it loads huge context or repeats expensive tool calls. Conversely a high-tag flow may become cheap through deterministic scheduling, narrow packets, or effective pruning.

## 5. Empirical precedents and limitations

- Kim et al. [2] evaluate five agent architectures across four benchmarks and 180 configurations at standardized budgets. Outcomes depend on task parallelizability and coordination; sequential reasoning degraded in their multi-agent configurations. The result supports task-conditioned selection, not universal superiority.
- Wang et al. [3] report that dynamic agent elimination lowered prompt tokens by 21.6% and completion tokens by 18.4% on average against their selected baselines. This motivates pruning; it does not establish the absolute cost of F31.
- Chen et al. [4] demonstrate model-cascade cost/quality tradeoffs. Their reported monetary savings are not equivalent to token savings and do not directly establish deterministic-first routing.
- Kim et al. [5] report up to 3.7x latency speedup and 6.7x monetary cost savings for their parallel function-calling compiler relative to ReAct in evaluated workloads. This is evidence for separating planning and scheduling, not proof that every parallel run uses fewer tokens.
- Zhang et al. [6] report automated workflow search and low inference prices on particular tasks. Offline workflow generation/search and online inference must be reported separately.
- Bai et al. [7], a 2026 preprint, report strong input-token dominance and substantial run-to-run variability in agentic coding. Token counts and task difficulty alone do not predict success reliably.
- Nandi et al. [8], a November 2026 preprint, report coordinated architectures consuming 1.4–4.7 times baseline tokens on their enterprise SOP benchmark. Their deterministic simulated tool environment isolates some architectural effects but is not evidence of live production tool behavior.

The formal patterns supply control semantics, not token measurements. The primary studies use different workloads, models, baselines, prices and outcome metrics. Their numbers must not be pooled into a universal rank. All 49 token-cost tags in Section 4 remain hypotheses; empirical effectiveness tags separately reflect the scoped research findings or explicitly unestablished evidence. No local execution trace or empirical result is fabricated.


### 5.1 Empirical effectiveness: comparative architecture studies (December 11, 2026)

**[9] Forecasting.** Nechepurenko and Shuvalov (May 2026), controlled 100-market study, Claude Opus 4.6, same information regime. Table 2 / Section 6.4: sequential pipeline Brier 0.153 ($0.36), independent ensemble 0.159 ($0.10), orchestrator-specialist 0.162 ($0.31), peer-critique debate 0.170 ($0.23), consensus alignment 0.181 ($0.10). Lower Brier is better. Ensemble dominates the latter three on observed means; no pairwise Brier comparison reached uncorrected p<0.05 (94 common markets). This is directional cost–quality evidence, not significant effectiveness ranking. It is a strong candidate for the previously recalled negative orchestrator comparison; exact historical identification unconfirmed.

**[8] Enterprise SOPs.** Table 3, 13 SOPs with simulated deterministic tools, fixed model/tasks/tools across architecture arms. Macro success / tokens per task / latency: single agent 67.4% / 24.9k / 24.0s; orchestration-v1 58.2% / 35.8k / 62.4s; orchestration-v2 75.6% / 117.3k / 73.5s; swarm-none 65.4% / 52.8k / 104.4s; swarm-descriptive 70.4% / 47.3k / 100.0s; swarm-full 70.5% / 67.2k / 138.6s; CSE-low 59.8% / 58.5k / 62.8s; CSE-high 73.1% / 74.0k / 66.1s. Only v2 significantly exceeds baseline in the paired random-effects analysis (OR 1.72, p=0.007); full swarm blueprint adds 42% tokens versus descriptive with no resolved success advantage. The two orchestrator variants show implementation quality can reverse observed direction. Macro TSR and task-weighted mean resources are different aggregation grains; do not calculate pooled tokens per accepted task from these alone.

**[2] Task structure.** In arXiv v2 of the scaling study, standardized budget comparisons report centralized coordination +80.9% relative performance on decomposable Finance Agent and −50.4% on PlanCraft; all tested multi-agent variants lose 39–70% on PlanCraft. Independent-agent gains cannot be assumed from parallel execution. The paper is evidence of task/architecture interaction, not a universal architecture ordering.

**[10] Financial document extraction.** March 2026 preprint, 10,000 documents, four architectures and five models. With Claude 3.5 Sonnet, field-level micro-F1: sequential 0.903, parallel 0.914, hierarchical 0.929, reflexive 0.943. Strict document accuracy respectively 0.648, 0.672, 0.718, 0.758. These are task- and implementation-specific results, not generic effectiveness scores.

**[11] Debate versus isolated revision.** April 2026 study, homogeneous 7–8B model teams, GSM-Hard and MMLU-Hard. Peer debate uses 2.1–3.4× tokens with comparable or lower accuracy than isolated correction; for Ministral-3-8B on GSM-Hard, 20.7% versus 48.3%. Not a test of heterogeneous expert debate or independent adversarial validation.

**[12] Compact decision support.** Simulated Mars rover scenarios: GPT-5.5 single 97.4% decision accuracy versus multi-agent 93.4%, 548 vs 3,160 tokens. Scenario-level corrected accuracy difference not significant (p=0.238); token overhead significant. This cautions against forced decomposition when relevant context is already compact.

**[14] Counterexample, vendor evidence.** Anthropic reports a 90.2% improvement for its multi-agent research design on an internal research evaluation; lead Opus 4 and Sonnet 4 subagents versus single Opus 4. This is not a matched-model causal comparison or independent benchmark. Preserve it as evidence that central orchestration can be useful for broad research, not as a general effectiveness rank.

Research design implication: record each effectiveness observation as (flow realization, task family, model/harness, comparator, outcome metric, observed result, uncertainty, evidence). Assess task-conditioned effectiveness first, then cost and Pareto position. Do not pool scores from different benchmarks or assign fabricated grades to untested flows. A selection policy must be evaluated separately from a fixed orchestrator topology: selecting the flow is not the same activity as supervising every worker. The prior classification should guide investigation, not predetermine it.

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

[Shared bibliography for Papers I–III](bibliography.md).

1. Russell, N., ter Hofstede, A. H. M., van der Aalst, W. M. P., & Mulyar, N. (2006). [Workflow Control-Flow Patterns: A Revised View](https://research.tue.nl/p/en/research-outputs/workflow-control-flow-patterns-a-revised-view).
2. Kim, Y., et al. (2025). [Towards a Science of Scaling Agent Systems](https://arxiv.org/abs/2512.08296).
3. Wang, Z., et al. (2025). [AgentDropout: Dynamic Agent Elimination for Token-Efficient and High-Performance LLM-Based Multi-Agent Collaboration](https://aclanthology.org/2025.acl-long.1170/). ACL.
4. Chen, L., Zaharia, M., & Zou, J. (2023). [FrugalGPT](https://arxiv.org/abs/2305.05176).
5. Kim, S., et al. (2024). [An LLM Compiler for Parallel Function Calling](https://proceedings.mlr.press/v235/kim24y.html). ICML.
6. Zhang, J., et al. (2025). [AFlow: Automating Agentic Workflow Generation](https://proceedings.iclr.cc/paper_files/paper/2025/hash/5492ecbce4439401798dcd2c90be94cd-Abstract-Conference.html). ICLR.
7. Bai, L., et al. (2026). [How Do AI Agents Spend Your Money? Analyzing and Predicting Token Consumption in Agentic Coding Tasks](https://arxiv.org/abs/2604.22750). Preprint.
8. Nandi, S., et al. (2026). [Agent Architecture Cost-Success Trade-offs: A Controlled Evaluation across Enterprise-Style SOPs](https://arxiv.org/abs/2611.12953). Preprint.

9. Nechepurenko, M., & Shuvalov, P. (2026). [Coordination as an Architectural Layer for LLM-Based Multi-Agent Systems: An Information-Controlled Empirical Study on Prediction Markets](https://arxiv.org/abs/2605.03310). Preprint, Table 2 and Section 6.4.
10. Kulkarni, S., & Kulkarni, Y. (2026). [Benchmarking Multi-Agent LLM Architectures for Financial Document Processing](https://arxiv.org/abs/2603.22651). Preprint, Table III.
11. Bertalanič, B., & Fortuna, C. (2026). [The Cost of Consensus: Isolated Self-Correction Prevails Over Unguided Homogeneous Multi-Agent Debate](https://arxiv.org/abs/2605.00914). Sections 4.1 and 4.3.
12. [OpenAI single-agent LLM architecture reduces computational overhead relative to multi-agent orchestration in a simulated Mars rover decision-support benchmark](https://doi.org/10.3389/frobt.2026.1877762). Frontiers in Robotics and AI, 2026, Sections 4–5.
13. [Multi-agent tool-calling and routing evaluation](https://aclanthology.org/2026.aacl-long.44/). AACL 2026, multi-agent failures discussion. Contextual evidence only.
14. Anthropic (2025). [How we built our multi-agent research system](https://www.anthropic.com/research/multi-agent-research-system). Vendor-reported internal evaluation; separate evidence class.

15. Zhang, A. L., Kraska, T., & Khattab, O. (2026). Recursive Language Models. [arXiv v2](https://arxiv.org/abs/2512.24601v2), 28 January 2026; [v3](https://arxiv.org/abs/2512.24601v3), 11 May 2026. Author-requested orchestration research reference. The two versions remain distinct; no RLM-specific token or effectiveness classification has yet been established in this manuscript.
