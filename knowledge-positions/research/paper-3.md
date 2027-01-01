---
type: MarkdownDocument
title: "Just-in-Time Knowledge III: Executing with JITK"
tags: [jitk, paper-3, agentic-orchestration, token-economics, token-cost, empirical-effectiveness, outcome-quality, workflow-control, deterministic-execution, value-enablement, intelligence-allocation, structural-correspondence]
---

<a id="just-in-time-knowledge-iii-from-knowledge-description-to-value-enablement"></a>

# Just-in-Time Knowledge III: Executing with JITK

> **Reading note.** Papers I and II preceded this paper. The opening note in [Paper II](paper-2.md) explains how terminology has evolved since Paper I. See the [touch lifecycle](../core/lifecycle.md), [SDF](../SDF/README.md) and [shared glossary](../README.md#shared-glossary) for current terms. A field is a subject area. A knowledge domain is an independently addressable, operator-selected boundary for knowledge, retrieval, maintenance and recovery.

**Working research manuscript — December 11, 2026. Prepared for Albert Mowatt's review.** Not submitted or peer reviewed. No authorship or publication approval is implied.

Companion to [Paper I — Beyond the Context Window](paper.md) and [Paper II — Applying Intelligence with JITK](paper-2.md).

## Abstract

Orchestration organizes capabilities in service of a mission; intelligence recognizes and applies those capabilities when judgment is required. The arrangement of model calls, dependency edges, state transitions, feedback loops and communication influences how often intelligence must read, reason, generate, verify and recover. The allocation of intelligence is a property of realized execution and capability application, not a separate architectural layer that must be introduced. This manuscript investigates how accessible, source-backed knowledge and learned intelligence enable value through the work actually accomplished. It uses the economics and effectiveness of orchestration as a concrete research lens, proposing a token-cost classification for previously collected patterns and distinguishing the topology of work from the cost of its realization. The hypothesis is that selective reuse of verified knowledge, deterministic control flow, bounded context transfer and evidence-driven escalation can reduce redundant model expenditure without sacrificing mission attainment. We present an initial qualitative catalogue, an analytical cost model, separately coded empirical effectiveness evidence, an exploratory secondary-data analysis, and a falsifiable design for a future live comparison. The catalogue's token-cost estimates are hypotheses, not measured benchmarks; effectiveness evidence is independently qualified by the concrete realization, comparator and task. Structural correspondences across programmatic inference, external knowledge access and selective computation motivate investigation of how intelligence can recognize and combine capabilities without requiring an additional orchestrator. We distinguish the proposed JITK critical path—an efficient, economical and effective approach to the intended outcome—from the conventional scheduling critical path, and distinguish intellectual refinement of a plan from execution of that plan.

The application lifecycle also motivates a repeatability experiment: automatic supporting pre-knowledge, demand-driven computation and recovery of useful access efficiency after clean reconstruction of disposable projections (Appendix B). This extends execution economics beyond model tokens to the total cost of delivering useful knowledge during work.

**Keywords:** just-in-time knowledge, agentic orchestration, token economics, capability selection, process orchestration, agent coordination, empirical effectiveness.

## 1. The problem we started with

When an intelligence receives a task that can be completed through a known operation, it may instead begin by planning, delegating, restating instructions, reviewing a successful operation and reviewing its review. Some of these activities can be valuable. Others spend resources without contributing new evidence or advancing the task. Conversely, a difficult investigation may justify several independent lines of inquiry, and an inexpensive single attempt may miss something consequential.

The question is not whether agents are good or bad, or how many agents a system should use. It is whether the way we organize work helps the intelligence accomplish the mission.


Paper I studies how knowledge can be accessed without reconstructing the entire context; Paper II studies recognition and application of knowledge. Paper III investigates how organizations of capabilities, and decisions about their application during work, influence the expenditure and effectiveness of intelligence. The objective is proportionate intellectual work, not prescribing how intelligence must think.

Galbraith (1974) [19, pp. 28–30] illustrated the economics of coordination with job shops: quoting longer delivery times can reduce the number of scheduling exceptions that overwhelm their existing information-processing capacity. But extra lead time and inventory have costs; the response to uncertainty is itself an economic decision. A known repeatable operation and an unfamiliar operation whose exceptions change resource allocations do not necessarily require the same coordination. In JITK, apply this proposition at equal required outcome and quality: choose additional investigation, coordination or deterministic execution according to the uncertainty encountered, rather than a predetermined number of agents or steps. Extending delivery time is Galbraith's organizational example, not permission to relax the user's mission.

```text
Repeatable job                 Unfamiliar job
known procedure                unknown exceptions
      |                               |
      v                               v
execute + check                 discover + coordinate
      |                               |
      +-------------> same <----------+
                accepted outcome
```

**Conceptual illustration — Uncertainty changes the coordination need.** Illustrative application of Galbraith's information-processing proposition [19]; neither branch fixes the number of agents, steps or calls.

What orchestration structure realizes an accepted outcome with the least unnecessary model work? When does additional intelligence produce enough value to justify its cost? Can just-in-time knowledge and deterministic execution reduce repeated work while preserving discovery, judgment and safety?

Token efficiency is not token minimization at any cost. A failed inexpensive attempt, a defective implementation, or a missed critical insight can be more costly than a carefully justified expensive flow. Compare outcomes at the same required quality, scope, and risk. Useful unexpected discoveries, justified exploration and independent judgment are potential value, not automatically overhead.

The author's guiding principle applies equally to orchestration: “I don't care about what it's supposed to do. I care about what it can do and can deliver.” A specialist's assignment defines what it is trying to accomplish and what it may do. It need not define every discipline from which it may discover a useful approach. Paper II's example of collective motion at concerts illustrates why a capability can transfer even when its original subject and conclusions do not.

The proposition of this paper is therefore:

> Organize the work around what must be accomplished, and evaluate the intelligence expended against the value of the result.

### 1.1 What we are and are not claiming

Sequential workflows, parallel execution, dependency scheduling, feedback, programmatic inference and model routing are established ideas. We do not claim to have invented them. This paper investigates their relationship to the economics and effectiveness of applying intelligence, using the collected research as evidence and a basis for subsequent experiments.

The catalogue is a working comparison, not a new orchestration standard. Its cost classifications are hypotheses, and its effectiveness observations apply to particular studies and realizations. No experiment in this paper demonstrates a general advantage for JITK-enabled orchestration, nor is a local token-saving percentage claimed.

### 1.2 Architecture, realization and allocation

Simon (1962) [21, pp. 473–475] illustrated near-decomposability with a building whose rooms contain cubicles separated by more heat-permeable partitions than the walls between rooms. Temperatures within a room approach equilibrium relatively quickly; the building as a whole approaches equilibrium more slowly. The relevant structure is strong local interaction with weaker interactions across groups. In orchestration, independently checking unrelated source files can proceed locally, whereas checking a shared interface requires the affected work to exchange evidence. The analogy justifies examining actual dependencies; it does not establish that every task is decomposable or that hierarchy is universally preferable.

```text
Simon's building

+-------------------+   +-------------------+
|  Office A <==> B  |   |  Office D <==> E  |
|       \       /   |...|       \       /   |
|       Office C    |   |       Office F    |
+-------------------+   +-------------------+
    faster heat exchange     faster heat exchange
               slower exchange across walls
```

**Conceptual illustration — Strong local dependencies, weaker cross-group dependencies.** Illustration of Simon's heat-flow example [21]; local interactions can be more substantial than cross-group interactions, without making the groups independent.

The originating orchestration research distinguishes three composable architectural decisions:

- **Capability selection:** what reasoning, retrieval, computation, human judgment or action is available and appropriate.
- **Process orchestration:** how work, dependencies, decisions, iteration, synchronization and termination are organized.
- **Agent orchestration:** which intelligences participate and how their work and communication are coordinated.

These are distinct from the three analytical dimensions of this paper: (1) the flow, topology or capability being studied, (2) its expected or observed token expenditure, and (3) its empirically supported effectiveness. The latter describe and evaluate concrete realizations; they are not new components of an architecture.

Choosing when to reason, execute a deterministic operation, consult knowledge or obtain independent judgment is already part of capability selection and application during work. It does not require another supervising intelligence, fixed routing layer or mandatory method. The choice may be made by an intelligence, by an established deterministic rule, or by a composition of both.

There remains a distinct empirical question. Two realizations of the same flow and agent topology can examine different evidence, invoke different amounts of inference, transfer different context and stop at different times. Their expenditure and effectiveness can therefore differ. Allocation is an important property of how the architecture is realized, not another architectural layer.

**Organize the work, not the work around the organization.** There is no universally correct way to organize a company or a population of agents, but a particular mission has actual necessary activities, dependencies, decisions and quality requirements that can govern how its work is structured. A standing organization supplies capabilities; the structure of work determines which capabilities should interact, and when. This is a structural correspondence with [Paper II, §3.1](paper-2.md#31-common-identity-multiple-computations): there is no universally superior lookup method, but different available methods can contribute to the work of discovering knowledge. Neither proposition requires abandoning standing organizations or useful methods. Select and compose their contributions in light of the mission.

Lawrence and Lorsch (1967) [17] compared six organizations in the same industrial environment. Sales, research and production differed in how they worked because each confronted different requirements. All six used similar devices to coordinate those functions, such as integrating teams or departments; higher economic performance was associated with better fit between differentiation, integration and environmental requirements, including how those common devices actually operated. The empirical distinction is thus not simply which organization chart is drawn but how different kinds of work are organized and brought together. This is a human-organizational precedent for the work-centered proposition, not a proof that one agent configuration fits all tasks.

This connects Papers I–III: knowledge is accessible beyond immediate context; intelligence can recognize, combine and apply available knowledge and capabilities; the realized application produces outcomes and consumes resources. The human supplies the mission and authority boundaries. Intelligence investigates and chooses useful means, including programmatic computation and unanticipated applications of existing capabilities. Deterministic mechanisms execute what does not require model judgment. Neither the architecture nor the research catalogue should become a prescribed sequence for intelligence.

## 2. Capabilities, flows and the organization of work

The working corpus is the [nine orchestration visuals and tagged source index](https://github.com/l00p3rl00p/quatrus-scratchpad/tree/main/references/orchestration) and [additional control-flow research](https://github.com/l00p3rl00p/quatrus-scratchpad/blob/main/references/orchestration/additional-control-flows-research.md). F01–F20 follow the Top 20 Agentic Orchestration Methods visual; F21–F34 follow the supplementary research sequence. F35–F49 explicitly cover additional named patterns or capabilities in the wider atlas and RAG references. IDs are local manuscript anchors, not UKC identifiers. Aliases and specializations remain visible for recovery; they are not claims of 49 distinct primitive architectures. Sequential RAG and routed RAG are instances of F16 and F02; tool use, skill loading and state graph are annotated even though not standalone flows. No original image or source is altered.

The formal workflow literature [1] distinguishes routing, synchronization, cancellation, state and multiple-instance semantics. The catalogue deliberately retains the original 49 identifiers but now identifies the kind of each concept so capabilities, flows, topologies, representations and policies are not treated as equivalent orchestration patterns. These may be realized deterministically or via models. Separately, distinguish (a) reusable workflow template, (b) actual execution graph, (c) observed run trace, (d) model/harness configuration, and (e) offline search or training.

Consider checking whether an application meets an existing requirement. The intelligence can locate the relevant source and compare the implemented behavior against the requirement. It can use ordinary code to enumerate functions, invoke an existing test, or ask for independent judgment where evidence is ambiguous. These are different capabilities. Organizing their execution does not require a separate agent for each.

```text
                 HUMAN PURPOSE AND AUTHORITY
                             |
                      working intelligence
                       /        |        \
            source access   computation   judgment
                       \        |        /
                      evidence and action
                             |
                       accepted outcome
```

**Figure 1.** Illustrative application of available capabilities to a task. The lines are possible interactions, not a required sequence or a new control architecture. The same work may be accomplished by one intelligence or distributed among several.

A process may also be executed in several different ways. For example, a deterministic dependency scheduler can release independent tasks as they become ready; an intelligence can instead examine the dependencies and repeatedly choose what to execute next. Both may follow the same dependency graph. Their use of inference is different.

```text
            same dependency graph

                 A       B
                  \     /
                     C

  deterministic scheduling       model-mediated scheduling
     A and B become ready        model examines A and B
     C follows completion        model checks readiness of C

        same dependencies; different work of coordination
```

**Figure 2.** Conceptual comparison of two realizations of the same dependency structure. Actual model calls, correctness, latency and cost must be measured; this diagram is not an experimental result.

The distinction is important for interpreting the catalogue. A capability such as tool use, a representation such as a dependency graph, and a coordination arrangement such as a supervisor and workers are not interchangeable alternatives. Each can be used in conjunction with the others.

## 3. Evaluating the economics of orchestration

*Framework cross-reference: [SDF §10 — SDF-MEASURE-01](../conformance/requirements.md#work-event-emission-sdf-measure-01).*

The economics of orchestration is an application of the broader [economics of work](#63-the-economics-of-work).

In [*Beyond the Context Window*, §8](paper.md#8-evaluating-the-economics-of-just-in-time-knowledge-ekc19), the economic question concerned the cost of making knowledge available again. [*Applying Intelligence with JITK*, §7](paper-2.md#7-evaluation-measure-the-work-not-just-retrieval) broadened the measure from retrieval to useful work. Here the unit of comparison becomes the realization of the mission: what intelligence is expended, what work becomes unnecessary, and what additional value justifies further expenditure.

Simon (1971) [20, pp. 41–43] asked readers to calculate what their newspaper actually cost, including the time spent reading it, rather than just the subscription price. Information can be inexpensive to distribute and still expensive to consume. The corresponding JITK example is a full repository transcript sent separately to several agents even though each needs only particular verified passages. Measure the cost of receiving and processing those passages as well as producing them; preserve access to the rest when needed. This is an economic correspondence, not an assumption that model tokens are identical to human attention.

```text
Full transcript              Source-backed evidence
      |                            |
      +----> Agent A: read all     +----> Agent A: needed spans
      +----> Agent B: read all     +----> Agent B: needed spans
      +----> Agent C: read all     +----> Agent C: needed spans
                                          |
                                 more available on demand
```

**Conceptual illustration — Distribution is not the whole cost.** Two illustrative ways to supply the same work. Compare total processing, retrieval, verification and acceptance costs; selective evidence must not omit needed knowledge.

For a run comprising actual model calls i = 1..N, define total logical model tokens:

    T = sum_i (input_i + output_i)

Count cached input in logical input but record cached and uncached input separately for cost. If a provider includes reasoning tokens in output, do not add them again; otherwise account for separately reported reasoning using the provider's documented semantics. Mark unavailable usage unknown rather than zero. Measure model-priced expenditure independently:

    C = sum_i (uncached_input_i * input_price_i
             + cached_input_i * cache_price_i
             + output_i * output_price_i) + separately billed items

Prices are dated and normalized per token. Also capture elapsed time, tool/API costs, deterministic CPU, and human interventions. Parallel calls can reduce elapsed time while total tokens increase.

The principal structural drivers are duplicated fixed instructions and evidence, communication payloads, repeated loops, branching width, hierarchy depth, failed work, and planning/replanning. For n agents and r rounds, all-to-all directed message deliveries can reach r*n*(n-1); actual input tokens depend on payload and batching. For a growing transcript reread across r rounds, cumulative reading can grow quadratically in r if appended content is fixed per round. A full b-ary recursive tree of depth d has sum_{k=0..d} b^k nodes; only model-executed nodes incur LM tokens. These are conditional structural models, not observed costs. Programmatic decomposition, graph traversal, filtering and ordinary computation do not inherently require model calls at every step. Selective inference over external information can be realized within one agent, multiple agents or an existing harness. Count the actual model work, including any recursive subcalls, rather than assume that the apparent depth or number of computational steps equals inference expenditure.

A two-stage cascade with early-stage cost T1, escalation probability p and incremental escalation cost T2 has expected tokens T1 + p*T2 (include validation and transition costs). Relative to direct expensive execution cost Td, it saves tokens only when T1 + p*T2 < Td at equivalent accepted quality. An inexpensive model is not necessarily a low-token model; price and token count must remain separate.

For a population of runs, use tokens per accepted outcome = sum(all run tokens) / count(accepted outcomes), undefined when none accepted. Include retries, failures, cancelled model work already consumed, and orchestration calls. Report success, quality and latency distributions independently. Never use this ratio to hide severe defects or unacceptable risk.

## 4. Flow, token expenditure and empirical effectiveness

These are qualitative, mechanism-based priors on incremental model expenditure relative to a competent direct realization of comparable work using the same model/harness, not absolute token thresholds or measured ratios. **L (low):** few additional model calls or deterministic control. **M (moderate):** bounded extra model work or context transfer. **H (high):** multiple complete attempts, substantial context duplication or iterative coordination. **VH (very high):** potentially expanding, dense or open-ended repeated reasoning. Ranges express genuine realization sensitivity. A deterministic implementation of a control step may add zero inference tokens regardless of overall task size. Every token-cost row has status HYPOTHESIS until measured for a specified workload and configuration. These tags guide investigation, not a hard selection rule or budget cap.

The third dimension is independently evidence-coded: FAVORABLE / BOUNDED means favorable measured outcome or maintained quality for a specific realization and comparator; UNFAVORABLE / BOUNDED means lower or no improved quality in a tested realization despite higher cost, not global inferiority; MIXED means outcomes vary by task, implementation or comparator (some evidence is adjacent rather than isolated, as stated); UNESTABLISHED means no sufficiently matched outcome study extracted in this review, not evidence of ineffectiveness. Numeric accuracy, success, F1 and Brier metrics are not interchangeable. Favorable tags do not imply significance unless explicitly supported. For adjacent evidence, the exact named variant is not independently validated. The concept-kind field distinguishes execution flows, topologies, capabilities, representations and policies; mixed kinds are retained where the original reference combines them. The evidence relationship is a provenance qualification, not another performance score: direct means a cited comparison includes a recognizable concrete realization of the pattern; adjacent means a related realization or mechanism is studied but the broader concept is not isolated; not established means no matched comparison has been extracted. Direct evidence remains task- and configuration-specific and does not imply causal isolation or statistical significance. A favorable tag supported only by adjacent evidence describes the related study, not demonstrated effectiveness of the broader concept. The original 49 catalogue IDs remain intact; no special architectural category is introduced.

The full 49-entry catalogue is retained in [Appendix A](#appendix-a--orchestration-reference-catalogue), including each original identifier, kind of concept, cost hypothesis, sensitivity, empirical effectiveness tag and evidence relationship. The following examples illustrate why the cost and effectiveness distinctions matter.

| Example | What determines additional model work | What must be established |
|---|---|---|
| Routing or event-driven execution (F02, F08) | Whether a decision requires inference or can follow available evidence and a deterministic rule. | Does the selected work achieve the required outcome? |
| Parallel execution (F03) | Number of independent calls and duplication of their context. | Does parallel work improve the outcome or only elapsed time? |
| Orchestrator–workers (F11) | Planning, delegation, communication and synthesis. | Does coordination contribute enough useful work to justify the expenditure? |
| Recursive decomposition (F19) | Actual model subcalls, not the number of programmatic steps. | Does selective decomposition improve the result relative to an appropriate baseline? |
| Acceptance-driven cascade (F28) | Cost of the initial attempt, validation and escalation. | Is early acceptance reliable enough to avoid unnecessary later work? |



High and very-high ranges merit investigation before routine deployment; they are not prohibitions. A bounded red team, for instance, may be worthwhile where independent error discovery has high value. A low-tag flow may still perform badly if it loads huge context or repeats expensive tool calls. Conversely a high-tag flow may become cheap through deterministic scheduling, narrow packets, or effective pruning.

## 5. Relationship to existing work and empirical findings

- Kim et al. [2] evaluate five agent architectures across four benchmarks and 180 configurations at standardized budgets. Outcomes depend on task parallelizability and coordination; sequential reasoning degraded in their multi-agent configurations. The result supports task-conditioned selection, not universal superiority.
- Wang et al. [3] report that dynamic agent elimination lowered prompt tokens by 21.6% and completion tokens by 18.4% on average against their selected baselines. This motivates pruning; it does not establish the absolute cost of F31.
- Chen et al. [4] demonstrate model-cascade cost/quality tradeoffs. Their reported monetary savings are not equivalent to token savings and do not directly establish deterministic-first routing.
- Kim et al. [5] report up to 3.7x latency speedup and 6.7x monetary cost savings for their parallel function-calling compiler relative to ReAct in evaluated workloads. This is evidence for separating planning and scheduling, not proof that every parallel run uses fewer tokens.
- Zhang et al. [6] report automated workflow search and low inference prices on particular tasks. Offline workflow generation/search and online inference must be reported separately.
- Bai et al. [7], a 2026 preprint, report strong input-token dominance and substantial run-to-run variability in agentic coding. Token counts and task difficulty alone do not predict success reliably.
- Nandi et al. [8], a November 2026 preprint, report coordinated architectures consuming 1.4–4.7 times baseline tokens on their enterprise SOP benchmark. Their deterministic simulated tool environment isolates some architectural effects but is not evidence of live production tool behavior.

- Zhang, Kraska and Khattab [15] demonstrate programmatic interaction with external context and optional model subcalls in an inference scaffold. Their v3 comparisons include configurations with no recursive subcalls as well as increasing recursion depth, with task- and model-dependent outcomes. In particular, the no-subcall configuration can outperform recursive alternatives on code-understanding tasks; other tasks benefit from recursive inference. These findings support investigating the allocation of actual inference, not assuming that greater recursion or more agents necessarily improve outcomes. The mechanism is an example of capabilities made available to capable models by their execution environment, not a new orchestration category.

These studies examine different realizations of orchestration. The formal patterns supply control semantics, not token measurements. The primary studies use different workloads, models, baselines, prices and outcome metrics. Their numbers must not be pooled into a universal rank. All 49 token-cost tags in Section 4 remain hypotheses; empirical effectiveness tags separately reflect the scoped research findings or explicitly unestablished evidence. No local execution trace or empirical result is fabricated.


### 5.1 Empirical effectiveness: comparative architecture studies (December 11, 2026)

**[9] Forecasting.** Nechepurenko and Shuvalov (May 2026), controlled 100-market study, Claude Opus 4.6, same information regime. Table 2 / Section 6.4: sequential pipeline Brier 0.153 ($0.36), independent ensemble 0.159 ($0.10), orchestrator-specialist 0.162 ($0.31), peer-critique debate 0.170 ($0.23), consensus alignment 0.181 ($0.10). Lower Brier is better. Ensemble dominates the latter three on observed means; no pairwise Brier comparison reached uncorrected p<0.05 (94 common markets). This is directional cost–quality evidence, not significant effectiveness ranking. It is a strong candidate for the previously recalled negative orchestrator comparison; exact historical identification unconfirmed.

**[8] Enterprise SOPs.** Aggregate results in Table 3 (distinct from the per-SOP comparisons in Table 2), 13 SOPs with simulated deterministic tools, fixed model/tasks/tools across architecture arms. Macro success / tokens per task / latency: single agent 67.4% / 24.9k / 24.0s; orchestration-v1 58.2% / 35.8k / 62.4s; orchestration-v2 75.6% / 117.3k / 73.5s; swarm-none 65.4% / 52.8k / 104.4s; swarm-descriptive 70.4% / 47.3k / 100.0s; swarm-full 70.5% / 67.2k / 138.6s; CSE-low 59.8% / 58.5k / 62.8s; CSE-high 73.1% / 74.0k / 66.1s. Only v2 significantly exceeds baseline in the paired random-effects analysis (OR 1.72, p=0.007); full swarm blueprint adds 42% tokens versus descriptive with no resolved success advantage. The two orchestrator variants show implementation quality can reverse observed direction. Macro TSR and task-weighted mean resources are different aggregation grains; do not calculate pooled tokens per accepted task from these alone.

**[2] Task structure.** In arXiv v2 of the scaling study, standardized budget comparisons report centralized coordination +80.9% relative performance on decomposable Finance Agent and −50.4% on PlanCraft; all tested multi-agent variants lose 39–70% on PlanCraft. Independent-agent gains cannot be assumed from parallel execution. The paper is evidence of task/architecture interaction, not a universal architecture ordering.

**[10] Financial document extraction.** March 2026 preprint, 10,000 documents, four architectures and five models. With Claude 3.5 Sonnet, field-level micro-F1: sequential 0.903, parallel 0.914, hierarchical 0.929, reflexive 0.943. Strict document accuracy respectively 0.648, 0.672, 0.718, 0.758. These are task- and implementation-specific results, not generic effectiveness scores.

**[11] Debate versus isolated revision.** April 2026 study, homogeneous 7–8B model teams, GSM-Hard and MMLU-Hard. Peer debate uses 2.1–3.4× tokens with comparable or lower accuracy than isolated correction; for Ministral-3-8B on GSM-Hard, 20.7% versus 48.3%. Not a test of heterogeneous expert debate or independent adversarial validation.

**[12] Compact decision support.** Simulated Mars rover scenarios: GPT-5.5 single 97.4% decision accuracy versus multi-agent 93.4%, 548 vs 3,160 tokens. Scenario-level corrected accuracy difference not significant (p=0.238); token overhead significant. This cautions against forced decomposition when relevant context is already compact.

**[14] Counterexample, vendor evidence.** Anthropic reports a 90.2% improvement for its multi-agent research design on an internal research evaluation; lead Opus 4 and Sonnet 4 subagents versus single Opus 4. This is not a matched-model causal comparison or independent benchmark. Preserve it as evidence that central orchestration can be useful for broad research, not as a general effectiveness rank.

The enterprise procedure study makes the central issue particularly clear:

| Realization [8] | Macro success | Mean tokens per task |
|---|---:|---:|
| Single agent | 67.4% | 24,900 |
| Orchestrator v1 | 58.2% | 35,800 |
| Orchestrator v2 | 75.6% | 117,300 |

The first orchestrator uses more tokens and achieves lower observed success than the single-agent baseline. The second achieves better success at much higher token expenditure. These are reported results from a particular simulated enterprise benchmark, not a local experiment or a general ranking of architectures. They illustrate why neither cost nor effectiveness can be inferred from the topology alone.

Research design implication: record each effectiveness observation as (flow realization, task family, model/harness, comparator, outcome metric, observed result, uncertainty, evidence). Assess task-conditioned effectiveness first, then cost and Pareto position. Do not pool scores from different benchmarks or assign fabricated grades to untested flows. A selection policy must be evaluated separately from a fixed orchestrator topology: selecting the flow is not the same activity as supervising every worker. The prior classification should guide investigation, not predetermine it.

## 6. JITK and proportionate intellectual work

Separate knowledge discovery, deterministic operations and judgment. Retrieve relevant source-backed positions before repeating analysis; reuse settled decisions when evidence remains current. Resolve contradictions or changed assumptions, and reserve independent reasoning for uncertainty or material risk. Transfer source IDs and concise qualified handoffs rather than full transcripts by default; retain enough original evidence to verify. Native schedulers can enforce readiness, joins, state transitions, cancellation and ledger tracking. The human supplies the mission and authority boundary; intelligence interprets ambiguous evidence, chooses useful investigative means, selects or changes plans, and handles exceptional conditions. A model's ability to execute programs, inspect external state, use retrieval and invoke further inference when useful is part of the available capability set. The structural correspondence with external-context programmatic inference research [15] is that information need not all be brought into the immediate model context, and computation need not all be delegated to model inference. JITK supplies source-backed, navigable knowledge and composable operations across authorized domains; an inference scaffold supplies an execution mechanism through which intelligence may inspect information and selectively reason about it. These functions can complement one another, but the correspondence is a qualitative research observation, not statistical correlation, equivalence, an implemented integration, or evidence that either requires the other. No particular inference scaffold or model is privileged. The intelligence may recognize useful combinations of capabilities through work rather than being instructed to follow a specific retrieval or reasoning sequence.

In [*Beyond the Context Window*, §2](paper.md#2-knowledge-context-and-the-three-positions-ekc04), we separated accessible knowledge from the knowledge carried in context. In [*Applying Intelligence with JITK*, §2](paper-2.md#2-intellectual-agency-and-the-five-forms-of-value), we explored how available knowledge can generate possibilities and enable the transfer of capabilities beyond their original application.

The graduation described in [Paper II, §3.1](paper-2.md#31-common-identity-multiple-computations) is material to execution. Location obtains the SDK definition, Relation exposes its dependencies, Proximity retrieves related implementations, Lexical finds its exact method name, Temporal distinguishes the version in which behavior changed, and Resonance surfaces the earlier tested lesson that may change how the operation should be used. These are complementary ways of reaching the same knowledge, not six required sequential steps. An applicable earlier lesson or a version change can alter the execution path even when the answer obtained by the first method was correct. This is the operational consequence of preserving perspectives instead of discarding them after an adequate first result.

An important consequence of Papers I and II is that accumulated knowledge can change the work that needs to be done, not merely make the same work less expensive. Consider a known SDK operation whose implementation and applicability were investigated in an earlier task. An intelligence starting without those findings may need to discover the operation, test alternatives and establish why it works. An intelligence with access to the earlier source-backed findings can inspect whether they remain applicable, then execute. A changed version, contradictory result or materially different requirement may make further investigation necessary. The mission is unchanged, but the realized work and its dependencies need not be the same.

```text
Same mission and acceptance criteria

Without applicable prior findings:
  discover --> compare --> establish --> execute --> verify outcome

With applicable, current prior findings:
  recover --> assess applicability --> execute --> verify outcome
                    |
                    +--> investigate changed or unresolved evidence
```

**Figure 3.** Illustrative contrast between reacquiring knowledge and applying knowledge established through earlier work. The branches describe possibilities, not a required pipeline; access, validation, authorization and acceptance work still have costs. No measured token saving or automatic elimination of tasks is implied.

Consider a team that has learned from a previous implementation that one operation can replace three intermediate steps. If that knowledge is applicable, using the shorter path is sensible. Now consider a team that learned that skipping one of those steps produces a failure only at integration. The extra step is valuable even though it initially seems unnecessary. Both teams are trying to accomplish their work simply. What distinguishes them is the available experience and whether they recognize its relevance. The goal is not the shortest immediate path, but the simplest adequate way to achieve the eventual outcome.

This does not require an intelligence to enumerate all possible unknowns, reconstruct the complete project context, or perform a separate assessment before each action. The intelligence already reasons and acts. JITK's contribution is to make applicable, source-backed knowledge and experience available when they can change the work: a familiar operation may suffice, a useful alternative may remove steps, a lesson may warn against a shortcut, or a newly discovered dependency may warrant a broader investigation. The trust and acceptance boundaries remain intact.

This is a consequence for orchestration research. The dependency graph of the intended work is conditioned by what is already known and what must still be established. Comparing two execution flows at a fixed number of steps may conceal this effect: the useful comparison is how each realization accomplishes the same mission at the required quality, including whether its prior investigations remain necessary. JITK can change the shape of the realized workflow as well as the volume of context carried through it. Measure the magnitude and reliability of this contribution in actual applications.

A second consequence concerns independent judgment. Paper I distinguishes knowledge identity from the route used to reach it, while Paper II demonstrates that different computations can act on the same evidence. Two intelligences need not independently rediscover the same source in order to form independent judgments. Equally, several agents citing the same original observation do not constitute several independent observations. A review should establish whether the evidence supports the claim, whether the test corresponds to the intended outcome, and whether independent reproduction or a different source is necessary. The [portfolio operating rules](https://github.com/l00p3rl00p/knowlegebase/blob/5cb1acbfb72ea28d90e9925de3456143c485ddf9/Portfolio/operating-rules.md) already distinguish the builder's preventive assurance from the independent reviewer's challenge and reproduction where necessary. The [release-assurance case](https://github.com/l00p3rl00p/quatrus-scratchpad/blob/0b33bac459a7ac2805ea1154a069f3432cf1df96/jitk/release-assurance/EVIDENCE.md) records concrete defects found through independent probes, corrected implementations, and affected-path retests; it also records a deterministic source-to-evidence composition. These are documented engineering observations, not a controlled comparison of redundant versus selective review. The research opportunity is to measure whether shared, current evidence and genuinely independent judgment provide comparable or better assurance with less repeated acquisition of knowledge. Neither reusing evidence nor having another agent agree establishes correctness on its own.

A third consequence is that additional intelligence is useful insofar as it contributes something the work requires. Paper II's 16-combination experiment (Section 5) found different winners for different evaluation criteria; adding every available method did not maximize the ranking score. The architecture studies in Section 5 of this paper similarly report cases where added coordination or rigid instructions increased resource use without a corresponding improvement. The common structural relationship is complementary contribution, not a numerical correlation between the experiments. A method may contribute a new lead, an agent a new interpretation, or a deterministic check a decisive result. Repeated evidence can also be useful for an explicitly independent reproduction, but repetition alone does not create corroboration. Evaluate incremental contribution and missed opportunities, rather than assuming that larger teams, more methods or deeper orchestration are necessarily better.

Finally, the distinction between a knowledge problem and an execution problem matters. During preparation of this research, original documents could be preserved and verified in Git while admission of some documents into the intended knowledge environment failed. Further reasoning could diagnose the access boundary; it could not make inaccessible original evidence available. The documented admission and recovery failures remain operational limitations, not reasons to substitute an alternative authority or report an unobserved result. An execution realization that recognizes an unresolved prerequisite may do more useful work by resolving it or accurately reporting the blockage than by repeatedly requesting the same unavailable evidence.

An orchestrator is itself a consumer of intelligence and must be measured. Avoid replacing agent overhead with an equally expensive root. Do not mandate a particular topology, model, step count, arbitrary context limit, or escalation threshold without task-specific evidence. Do not use the independent Session Recorder as a JITK bypass. The adopted implementation decisions are specified in the SDF.

### 6.1 Independent critique and design reconciliation

An independent review of the working research identified a distinction between concepts that describe a flow and concepts that describe capabilities or execution mechanisms. It also identified that evidence for a particular realization was sometimes used to describe the broader pattern. These are useful editorial and methodological corrections.

| Critique | Reconciliation | Remaining research question |
|---|---|---|
| Catalogue combines flows and capabilities | Retain the original entries and distinguish their kinds. | Which combinations are appropriate to a given task? |
| Adjacent evidence is not direct evidence | Qualify the relationship between the study and the broader concept. | Which comparisons isolate the mechanism of interest? |
| Programmatic decomposition is not indiscriminate agent spawning | Account for actual inference separately from ordinary computation. | When does selective decomposition improve work and at what cost? |
| Original-source access is incomplete | Retain the original publications and disclose unresolved native admission and retrieval. | Can the available knowledge be reliably recovered and applied? |

The review of SDF alignment found no demonstrated conceptual need to change the framework; operational conformance was not established. Source access, version identity and native lifecycle behavior remain implementation and evidence questions.

### 6.2 The JITK critical path

**The JITK critical path is the most efficient, economical and effective path to the intended outcome, determined through the application of available knowledge and intelligence.** The objective is the least necessary expenditure to achieve the intended outcome at the required quality and within the applicable authority and constraints.

A conventional scheduling critical path is the longest-duration dependency chain in a specified activity graph under its scheduling assumptions. It determines the earliest completion time under those assumptions. This is a useful calculation, but not the definition of the JITK critical path. The latter changes the work, method and dependencies themselves before and, when necessary, during execution. It considers elapsed time, tokens, monetary and tool expenditure, human effort, risk, quality and useful outcomes. Some activities may disappear; others may be discovered, combined, reordered or performed concurrently. Additional reasoning or verification may be the more economical choice when it avoids downstream failure. No fixed scalar weighting, guaranteed improvement or universal orchestration architecture follows.

Paper II §2.1 proposes deliberately applying learned cross-field knowledge rather than presuming whether it is relevant. The central question is: **Using your vast internal knowledge, what knowledge from other fields can you bring forward to help execute or improve this plan?** JITK and authorized investigative capabilities are available throughout. Reapply the question to the revised work, not the original question unchanged. An ordinary model can do this spontaneously; the distinction is explicit application, not a different kind of intelligence. The elicitation itself must be economical. In the proposed bounded implementation, the existing host controls at most three refinement levels, stops earlier when the plan is good enough or another inquiry has little value, and uses deterministic checks wherever possible. Three is a ceiling, not a target. Direct work may require no refinement.

**Planning and execution are distinct.** Planning organizes the work or thoughts, applies learned knowledge, investigates transferable capabilities, revises work and dependencies, and establishes an executable approach. Mission and intended outcomes guide every part; local refinements are checked against the current plan, and the resulting whole plan is checked for coherence, readiness and alignment before execution. Execution accomplishes the entire accepted plan using the existing orchestration. Check each next piece of work against the plan, perform it, validate it and continue. Reorder or realign affected remaining work when necessary; retain completed valid work and account for sunk expenditure. A changed order or dependency does not by itself require another intellectual refinement. If a material new problem requires further inquiry, invoke the same bounded method against that changed work within the remaining resources and authority. A plan can be good enough without exhausting its refinement allowance. A known unresolved essential condition is a limitation, not success.

```text
Mission and intended outcomes — continuous reference

PLANNING
  Organize --> apply cross-field knowledge --> investigate / revise
                      ^                             |
                      +--- reapply question --------+
                           only while useful, max 3
                                 |
                   executable, aligned plan
                      JITK critical path
                                 |
EXECUTION
  Check next work --> perform --> validate --> continue
        ^                                        |
        +--------- realign remaining work -------+
                    retain valid results

JITK — available throughout both activities
```

**Figure 3a.** Conceptual distinction between planning and execution, not a mandatory orchestration flow. The proposed JITK critical path encompasses the work required to achieve the outcome, including necessary concurrent work; it is not a highlighted chain that licenses skipping other required activities. The bounded inquiry may be inserted into an existing loop rather than used as the loop itself. No measured savings are implied.

The [SDF application chapter](../SDF/TOKEN-NOMICS-OF-AGENTIC-ORCHESTRATION.md) provides the reference procedure and executable bounded control example. It does not amend the knowledge lifecycle, wire contracts or conformance requirements. Work produces knowledge; knowledge produces work. Code, tests, decisions and other natural artifacts can provide evidence for reporting without a separate mandatory reporting process.

### 6.3 The economics of work

**The economics of work is the relationship between the value accomplished and the total resources expended to accomplish it.** Resources include elapsed time, computation, intelligence, tokens, money, human effort and opportunity cost. The intended outcome, required quality, authority and constraints govern what constitutes value.

The JITK critical path is a clear application of the economics of work to a particular intended outcome. The economics of work is the broader concept; the JITK critical path is one application of it, not its definition or its only realization. Intelligence informed by knowledge can change the work itself, rather than merely optimize its execution. Necessity precedes optimization: before asking how to perform, defer, cache or measure an operation, establish what contribution requires it to exist at all. Necessary concurrent activities belong to the same critical path; beneficial but unnecessary activities do not.

| Dimension of the economics of work | Governing question | Relationship to existing research |
| --- | --- | --- |
| Necessity | Does this work need to exist? | JITK critical path, Section 6.2 |
| Effectiveness | Does it accomplish the intended outcome at required quality? | Accepted outcomes, Sections 3–5 |
| Efficiency | Can necessary work consume fewer resources? | Resource expenditure, Sections 3–4 |
| Performance | Can necessary work complete faster? | Latency and flow, Section 4 |
| Reuse | Has the necessary work already been accomplished? | Accumulated knowledge, Section 6 and Appendix B |
| Native capability | Can an existing capability satisfy the need without additional work? | Paper II, computation over descriptions; Appendix B |
| Information production | Does the work already produce the information needed? | Token-nomics, economics of information and improvement |
| Accumulated knowledge and improvement | Does this work make subsequent work more economical and effective? | Paper II, recognition and application; Token-nomics, improvement demonstrated in subsequent work |
| Cost per accepted outcome | What total expenditure produces an accepted result, including failures and retries? | Section 3, tokens per accepted outcome as one resource-specific measure |
| Proportionate intelligence | Does additional reasoning, investigation or verification justify its cost? | Section 6 |
| Economical escalation | Is a cheaper initial attempt plus expected escalation cost preferable to immediate expensive execution at equal quality? | Sections 3–4 |
| Opportunity cost | What other valuable work could the resources accomplish? | Resource allocation, Section 1.2 |

These dimensions synthesize the existing propositions in Sections 3 and 6, [Paper II](paper-2.md), and [The Token-nomics of Agentic Orchestration](../SDF/TOKEN-NOMICS-OF-AGENTIC-ORCHESTRATION.md). Orchestration economics is one application of the broader economics of work. Faster execution, reduced resource consumption, reuse and elimination of unnecessary work are distinct contributions. Additional work now can be economically preferable when it avoids greater downstream expenditure or failure.

The capacity of the intelligence and the economics of its application need not be the same question. LLMs can already interpret context, recognize correspondences and apply learned capabilities; making relevant, source-backed knowledge available at the point of use can allow a smaller model to accomplish work that otherwise requires a larger one, or a more capable model to accomplish the same accepted outcome sooner. The research target is to make a small model more capable in practice and a powerful model act more quickly, without claiming to increase its intrinsic model capacity or guarantee savings. Compare smaller and larger models with and without JITK under matched outcome quality, safety and authority; measure time, total inference, retrieval and verification expenditure, and useful unexpected discoveries as well as direct task success. See [Paper I, §8](paper.md#8-evaluating-the-economics-of-just-in-time-knowledge-ekc19) and [Paper II, §5.2](paper-2.md#52-results).

Two independent model studies demonstrate the feasibility of the two sides of this proposition. Borgeaud et al. (2022) [22] reported that RETRO, augmented with access to a two-trillion-token retrieval corpus, achieved comparable language-modeling performance to GPT-3 and Jurassic-1 on the Pile with about one twenty-fifth as many parameters. This establishes a concrete example of external knowledge compensating for model size on a tested workload. Jiang et al. (2024) [23] reported that LongLLMLingua improved GPT-3.5-Turbo performance on NaturalQuestions by up to 21.4% as reported, with approximately one quarter of the input tokens; for prompts of about ten thousand tokens, compression yielded 1.4–2.6 times end-to-end speedup in the published experiments. The second example shows that making the useful context more accessible can improve both performance and elapsed time. These studies use different mechanisms from JITK; their measured benefits are precedents for the proposition, not measured benefits of JITK or justification for loss of needed evidence.

Apply these complementary dimensions proportionately to the work. Their application must itself be economical. Continuous evaluation of the critical path does not imply continuous replanning. Measure accepted outcomes and actual expenditure, and distinguish elimination of work from faster execution or removal of instrumentation. An unnecessary operation does not become necessary because it can be measured or optimized. For example, establish the necessity of file access, parsing, hashing, identifier handling and measurement before optimizing them. Removing instrumentation does not remove the underlying work. Preserve required fidelity, verification and safety. The economics of work is a defined concept, not an experimental hypothesis. Its dimensions synthesize existing intellectual work and economic principles. The effectiveness of a particular application, including the JITK critical path under specified conditions, is a separate empirical question. Experimental qualifications apply to specific claims about observed or predicted outcomes, not to the definition of the economics of work itself.

## 7. Evaluating the proposition — experimental design not yet executed

The proposed controlled live experiment in this section has not yet been executed. Section 7.1 separately reports the completed exploratory secondary-data analysis.

H1: At equal accepted outcome quality, selective knowledge access reduces redundant input tokens relative to full context replay.
H2: Deterministic control of dependency readiness, joins and state transitions reduces coordination tokens relative to LM-mediated control of the same flow.
H3: Acceptance-driven escalation and pruning improve tokens per accepted outcome when early evidence reliably predicts sufficiency.
H4: Dense communication, indiscriminate recursive model expansion and repeated re-verification can increase total token expenditure, with benefits conditional on task and independent information gain.
H5: For a fixed available capability set and comparable flow/topology, differences in evidence selection, the use of deterministic computation versus inference, and stopping decisions can change accepted outcomes and resource expenditure. This is a hypothesis about realized capability application, not a requirement for an additional control layer.

Use paired tasks with fixed mission, original sources, tools, model version, harness settings, temperature where supported, permissions, acceptance checks and repository start state. Stratify by task dependency structure, uncertainty and risk (simple known operation, independent batch, dependency-constrained coding, ambiguous discovery, and high-risk independent review). Compare direct, bounded sequential, centralized, parallel, debate, cascade, deterministic DAG and pruning realizations where each is appropriate. Then test JITK context selection versus equivalent authorized full-context input within the same topology. Where applicable, compare alternative realizations using the same available capabilities and mission, recording the actual information examined, deterministic computations, model calls, allocation decisions and stop reasons. Include a condition in which the intelligence can select and combine those capabilities without a prescribed method sequence; do not conflate an added capability with an extra orchestrator. Preserve unexpected useful discoveries and missed opportunities as separately evaluated outcomes rather than treating all non-immediate work as waste. Do not force unsuitable flows onto tasks just to fill a matrix. Capture actual native usage, source retrieval receipts, tool calls, retries, stop reasons, handoffs, cancellation, cache accounting and independent acceptance results. Use repeated paired runs; select sample size using pilot variability and a predeclared precision/power criterion, not an arbitrary universal number. Measure failed runs, median and tail cost, acceptance rate and confidence intervals; publish raw observations with provenance and analysis version. Prefer actual tools and real acceptance checks for the local engineering experiment; label simulations separately. Evaluate task-specific Pareto frontiers; report negative and null findings. Calibrate tags by observed distributions for a defined workload, retaining estimates and observed evidence separately. No controlled live orchestration trial has been conducted for this manuscript; the exploratory secondary-data analysis below is distinct from such a trial.

A comparison motivated by the cross-paper observations should include tasks with and without applicable prior findings, while holding the original sources, mission, authority and acceptance criteria comparable. Distinguish prior evidence access from mere access to raw source material. Record which investigations were performed, which could be reused, what evidence established applicability or required renewed investigation, and whether omitted work produced missed requirements or defects. Include time and resource costs of establishing and maintaining the prior knowledge, amortized across actual subsequent uses rather than treating it as free. For assurance tasks, separately compare shared-evidence independent judgment, independent reproduction when justified, and repeated full investigation; count distinct original evidence and detected defects, not reviewer agreement alone. These comparisons extend the proposed evaluation; they have not yet been executed. In particular, compare ordinary JITK application with deliberate cross-field elicitation under matched missions and evidence access. Include zero-refinement and early-stop cases; count planning, execution, realignment and any delegated inference in total expenditure. Test whether the resulting work and dependencies improve rather than counting fewer tasks as success.

### 7.1 Exploratory experiment: when a different operation may be useful

The author suggested using Bayesian clustering over four-quadrant views of existing orchestration and retrieval results. The experiment is recorded in [the reproducible research artifact](experiments/orchestration-quadrants/README.md), including exact input tables, posterior assignments, code and four graphs. Its purpose was exploratory: discover relationships that may help intelligence choose or change the way it works, not establish a mandatory routing mechanism. Bayesian analysis is a worked example of a capability applied to a particular research question, not the central proposition of the paper or a prescribed part of JITK. An ordinary lookup may be completed directly. Statistical analysis, cross-field investigation and recursive refinement are appropriate only when they contribute to the actual work.

Imagine comparing seven alternative ways to organize a team against a single-agent baseline, across 13 different kinds of work. We ask two straightforward questions: does the work succeed more often, and how much additional model work does it require? Then we compare changes between completed team configurations. Finally we revisit Paper II, asking whether adding a retrieval method improves the ordering of results and whether it actually exposes additional useful knowledge.

We used 91 architecture-versus-baseline comparisons and 39 paired configuration comparisons from the per-SOP results in [8, Table 2], and 32 single-method additions derived from Paper II's 16 observed configurations. The Bayesian analysis asks whether these observations fall into recurring groups, including uncertain membership near boundaries. The detailed priors, sampling procedure, sensitivity tests and reproducible code are in the [experiment artifact](experiments/orchestration-quadrants/README.md). They are not needed to understand the findings.

![Architecture cost and effectiveness](experiments/orchestration-quadrants/01-cost-effectiveness.svg)

**Figure 4.** Each point compares an alternative architecture with the single-agent baseline for a particular task. Above the horizontal line means more successful; below means less successful. Further right means greater token expenditure. The vertical line at twice the baseline cost is illustrative, not an acceptance rule. Colors show the Bayesian model's most likely group for each observation; colors are not performance grades.

![Architecture realization changes](experiments/orchestration-quadrants/02-architecture-changes.svg)

**Figure 5.** Each point compares a changed team configuration with the earlier one. Above the line means improved success; right of the vertical line means the change used more tokens. A change can be worthwhile even when it costs more, but increased expenditure does not establish improved outcomes. These comparisons were between completed configurations, not observed switches during execution.

![Retrieval method additions](experiments/orchestration-quadrants/03-retrieval-changes.svg)

**Figure 6.** Each point compares an existing retrieval combination with one containing an additional method. Moving right means useful results ranked better; moving up means more distinct useful evidence was found. The upper-left area matters: it shows cases where the ranking became worse while the intelligence gained useful knowledge. A ranking score alone could have led us to reject that method.

The Bayesian grouping did not establish four naturally occurring types of behavior. Changing the prior assumptions materially changed the inferred membership, especially for the paired architecture comparisons. The simpler quadrants were easier to interpret. The useful finding was not the existence of four groups, but the differences that the comparisons brought to our attention.

#### What the observations themselves tell us

The original question was whether the architecture was effective. Looking at the totals without the clustering reveals why that question is incomplete.

| Comparison | Improved | Worse | Tied | Average change | Average token ratio |
|---|---:|---:|---:|---|---:|
| Alternative architecture vs single agent (91) | 52 | 32 | 7 | +0.24 percentage points in success | 2.97× |
| Changed architecture vs earlier configuration (39) | 20 | 11 | 8 | +10.21 percentage points in success | 1.94× |
| Additional retrieval method (32) | 22 | 3 | 7 | +1.375 distinct useful passages | Not measured |

These are equal-weight summaries of rounded observations, not pooled trial-level measurements. The third row measures useful passages, not task success. The first row contains 85 comparisons using more tokens, five tying and one using fewer. Taken together, the alternative architectures consumed nearly three times the baseline tokens on average for very little average improvement in success. This is not a prediction for a new task.

![Task-level architecture contrasts](experiments/orchestration-quadrants/04-task-level-contrasts.svg)

**Figure 7.** Average success change for the seven alternatives on each of the 13 tasks. All seven improved upon the aircraft and first referral baselines; all seven performed worse on dangerous goods and warehouse; none improved on the second referral baseline (one tied). The second referral baseline was already at 100%, so it could not improve on this measure. We should investigate why alternatives lost success rather than assume the two referral tasks require the same approach. Some source cells were provisional under the authors' scoring qualifications.

The same overall average therefore conceals a practical distinction: the type and state of the work can matter as much as the arrangement of the team. Reweighting the 13 tasks using a second Bayesian calculation showed how easily the overall result could change direction with the mix of work. In contrast, correcting the first orchestrator produced a more consistently positive average across the observed tasks, though at greater cost. Making the descriptive swarm instructions more rigid produced no average gain. The detailed reweighting results and assumptions are preserved in [totals.json](experiments/orchestration-quadrants/totals.json) and the [experiment report](experiments/orchestration-quadrants/README.md). These are further views of the same evidence, not new independent experiments.

The inquiry itself illustrates the [five forms of value in Paper II, §2](paper-2.md#2-intellectual-agency-and-the-five-forms-of-value). The immediate question concerned which agent architecture performed better. Expanded knowledge exposed task-dependent differences; ephemeral comparisons organized them for examination; generative knowledge raised the question of whether optimizing the organization was the wrong starting point; transferable knowledge suggested a proposition about how human organizations structure work. This was a discovery made during the work, not an additional prescribed research stage. The observed contrasts motivate investigating the work and its dependencies before choosing the organization; they do not prove a universal optimal way to structure every task.

Paper II's retrieval results expose a related issue. The diversity method added useful passages in all eight configurations where it was introduced. Fusion added useful passages in six of eight while reducing the ranking score in six of eight. In one case it exposed four additional useful passages while lowering the mean ranking score. The value of the method depends on whether the work calls for finding a specific answer or broadening the available evidence.

These observations suggest a connection to qualified convergence: a consequential pattern across relevant observations can draw attention to an assumption worth investigating. Here, the assumption is that more coordination or a stronger ranking score necessarily improves the eventual work. The two studies are different, and their measures cannot be combined into a common score. Recalculating the same data does not create independent support. No formal qualified-convergence score was calculated. The value of noticing the signal is that it can expose concept blindness and guide investigation of an explanation that the original framing missed.

The author recognized that these results have precedents in organizational management. Woodward's *Industrial Organization: Theory and Practice* (1965) [16] investigates relationships between production technology and organizational structure. Lawrence and Lorsch's 1967 study [17] examines organizational differentiation and integration in relation to environmental demands. Hackman's *Leading Teams* (2002) [18] examines conditions that enable team effectiveness, rather than prescribing a single formula. This research examines whether relationships familiar from human organization help explain the performance and expenditure of artificial-intelligence execution. The correspondence is a lead; differences between people and model-based systems mean that transfer must be tested rather than assumed.

The way this correspondence emerged is itself relevant to Paper II. The author recognized the management connection from accumulated knowledge, without needing its precise scholarly formulation; the assistant already knew how to perform the proposed statistical method, without receiving implementation instructions. The assistant's failure to recognize the management precedent initially is an informative limitation. The useful research question is not whether the intelligence has access to a sufficiently large inventory of facts, but whether it can recognize the relevance of available knowledge and apply it to work. The model's learned cross-field capabilities and JITK's recoverable source-backed findings are complementary. Neither a mandatory preliminary search nor a new layer of reasoning is implied. The aim is to use the intelligence already available and make the results of prior work accessible when they matter.

The investigation exposed a further instance of concept blindness in the assistant's own work. The Bayesian analysis was initially treated as a way to find groups of effective or ineffective arrangements. Its more useful application is to a decision: what should the intelligence do next, given what it knows now? A familiar principle from decision theory, the value of information, offers an explanation. Additional information can be worth obtaining when it changes a choice, enables a useful discovery or improves the eventual outcome sufficiently to justify the expenditure. It can also establish that the existing approach remains adequate. Information that cannot materially change the work may not justify another investigation.

The observations motivate this distinction. The 91 comparisons produced only a 0.24-point mean gain at a mean token ratio of 2.97; the overall direction changed under different task weights. The retrieval experiment also showed that a lower ranking score can accompany useful discovery. Neither a posterior cluster assignment nor a scalar score tells an intelligence what action is best for the present task. Qualified convergence may draw attention to a consequential pattern that deserves investigation, including an assumption the intelligence has overlooked. Multiple analyses of the same observations do not create independent evidence, and no formal qualified-convergence score was calculated.

The lesson applies to planning itself. When an intelligence proposes a new approach, the evidence collected against the original approach may no longer answer the important questions. Reapply the question against the changed work; use JITK and other authorized sources to recover or investigate applicable evidence, and deliberately apply the model's learned cross-field knowledge again. A bounded external refinement loop is one available mechanism for doing this. The underlying capabilities of recursive invocation and adaptive retrieval are established; the question is whether their application to this task produces a better remaining path. A maximum of three refinement levels is the author's proposed bound for this implementation example, with earlier stopping, not an empirically optimized limit or a requirement for all orchestration.

The practical question for JITK is not whether to classify every task or require an agent to reason about orchestration before doing anything. It is whether accessible experience helps the intelligence use the simplest adequate approach, recognize a useful alternative when needed, and avoid apparent shortcuts that create problems later. The experiment gives reasons to test that proposition; it does not establish a runtime-switch rule.

**Knowledge dependencies and execution dependencies.** Subsequent live JITK retrieval across the orchestration, framework and release-assurance domains returned original passages describing missing worker inputs, inappropriate compulsory stages, omitted output contracts and independently discovered defects with targeted retests. The [existing retrieval contract](../methods/retrieval.md#evolving-knowledge-and-result-continuation) already permits adaptive selection and composition. The research correspondence is that an intelligence can remain within its chosen orchestration while changing how it obtains and applies knowledge. A missing prerequisite can justify resolving or transferring the relevant original evidence; an established result can justify direct execution; newly discovered dependencies may justify recomposition or independent judgment. Repeating a blocked operation or changing topology without diagnosing the cause may add cost without addressing the problem. Selective access to relevant knowledge instead of distributing the entire procedure is a promising hypothesis, not a demonstrated replacement for the study's corrected orchestration.

The experiment artifact contains proposed explanatory examples for executing with JITK inside a chosen orchestration. The mission, authorization, source authority and applicable acceptance criteria do not change when methods change. These examples are not a new control plane, mandatory routing sequence or SDF requirement. Future live experiments should record the reason for a change, actual contribution, costs and accepted outcomes, including harmful and unnecessary changes. No causal conclusion about switching efficiency follows from the aggregate comparisons.

The application of these ideas is described in Section 6.2 and the SDF's [The Token-nomics of Agentic Orchestration](../SDF/TOKEN-NOMICS-OF-AGENTIC-ORCHESTRATION.md) chapter. The distinction between planning and execution matters economically: the refinement operation must itself justify its cost, and a local execution adjustment need not repeat planning. The proposed three-level bound is an implementation choice, not an empirically optimized threshold. Evaluate the full expenditure of both activities against accepted outcomes and useful discovery. No live paired comparison has established the size of these effects.

### 7.2 Open questions

The collected studies do not establish the most effective arrangement for every task. In particular, many catalogue entries lack a sufficiently matched outcome comparison. We leave these questions open intentionally:

- When is a task sufficiently decomposable that independent work contributes more than the cost of coordination?
- When can knowledge already established through work replace repeated analysis, and when must a conclusion be investigated again?
- How does an intelligence recognize that an existing computation, source or capability can be used in a different way?
- How should useful unexpected discoveries and independent error detection be evaluated alongside task success and token expenditure?
- Can different realizations of the same flow be compared while preserving the mission, authorization and required quality?

These are questions for investigation, not prerequisites for completing the next task or mandatory steps in an orchestration system.

## 8. Conclusion

The progression from knowledge access (Paper I) to recognition and application (Paper II) to effective execution (this paper) is not a compulsory sequence of reasoning stages. A source-backed Knowledge Position provides a shared identity and available location, relation and proximity descriptions; optional resonance recalls consequential experience. Automatic JITK delivers supporting pre-knowledge, while intelligence decides its application. The execution system can use actual encounters to activate missing useful computation and reuse it. Appendix B makes the resulting performance proposition falsifiable: useful knowledge and comparable access efficiency should be recoverable after authorized reconstruction, rather than dependent on the survival of a particular database.

We began by investigating orchestration patterns and their token expenditure, and found that the arrangement of work is not sufficient to explain its effectiveness. The unit of optimization is useful, accepted work, not the number of agents or token count in isolation. The proposed JITK critical path expresses that objective: the most efficient, economical and effective path to the intended outcome. Planning determines the approach; execution completes and locally adapts it. The explicit cross-field inquiry exercises existing learned intelligence and must itself be proportionate. The intelligence should optimize the remaining work toward the current outcome, not optimize a plan whose assumptions have changed. The value of further knowledge or reasoning lies in what it enables, including worthwhile discovery and prevention of later failure. Orchestration organizes available capabilities; intelligence recognizes and applies them when judgment is required. The allocation of intelligence is consequently an important subject of effectiveness and resource evaluation, not a missing fourth architectural decision. Knowledge access, programmatic computation, model inference and independent judgment are composable capabilities whose application should serve the mission rather than a prescribed orchestration scheme. The prospective contribution of Paper III is a source-backed, testable way to recognize when orchestration is spending intelligence on progress and when it is spending intelligence on orchestration itself. The connection across the three papers suggests a larger question: not only how to organize the required work, but how intelligence recognizes which work remains necessary in light of what is already known. The initial classification is deliberately revisable; establish measured distributions before asserting cost classes as empirical facts or implementing a universal policy.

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

15. Zhang, A. L., Kraska, T., & Khattab, O. (2026). Recursive Language Models. [arXiv v2](https://arxiv.org/abs/2512.24601v2), 28 January 2026; [v3](https://arxiv.org/abs/2512.24601v3), 11 May 2026. The two versions remain distinct; v2 is the edition familiar to the author, not a preference over v3. Evidence concerning programmatic context access and selective inference contributes to the general capability and execution discussion, without creating a separate orchestration category.

16. Woodward, J. (1965). [Industrial Organization: Theory and Practice](https://search.worldcat.org/title/Industrial-organization-%3A-theory-and-practice/oclc/271197). Oxford University Press. Bibliographic record.
17. Lawrence, P. R., & Lorsch, J. W. (1967). [Differentiation and Integration in Complex Organizations](https://doi.org/10.2307/2391211). *Administrative Science Quarterly*, 12(1), 1–47.
18. Hackman, J. R. (2002). [Leading Teams: Setting the Stage for Great Performances](https://store.hbr.org/product/leading-teams-setting-the-stage-for-great-performances/3332). Harvard Business Review Press.

19. Galbraith, J. R. (1974). [Organization Design: An Information Processing View](https://doi.org/10.1287/inte.4.3.28). Interfaces, 4(3), 28–36.

20. Simon, H. A. (1971). [Designing Organizations for an Information-Rich World](https://gwern.net/doc/design/1971-simon.pdf). In M. Greenberger (Ed.), Computers, Communications, and the Public Interest, pp. 37–72. Johns Hopkins Press.

21. Simon, H. A. (1962). [The Architecture of Complexity](https://www.andrew.cmu.edu/course/15-440/assets/READINGS/simon-architecture-of-complexity-1962.pdf). Proceedings of the American Philosophical Society, 106(6), 467–482.

22. Borgeaud, S., et al. (2022). [Improving Language Models by Retrieving from Trillions of Tokens](https://proceedings.mlr.press/v162/borgeaud22a.html). ICML, PMLR 162, 2206–2240.

23. Jiang, H., et al. (2024). [LongLLMLingua: Accelerating and Enhancing LLMs in Long Context Scenarios via Prompt Compression](https://aclanthology.org/2024.acl-long.91/). ACL 2024, 1658–1677. DOI: 10.18653/v1/2024.acl-long.91.

## Artifact availability and research status

The [shared bibliography](bibliography.md) identifies the research publications and their editions. The [private orchestration source collection](https://github.com/l00p3rl00p/quatrus-scratchpad/tree/main/references/orchestration) retains the visual references, original PDFs and acquisition records. The archive status identifies unresolved sources and native access failures. No local controlled live orchestration benchmark has yet been conducted; the exploratory Bayesian secondary-data experiment is preserved above. This draft requires author review before submission.

## Appendix A — Orchestration reference catalogue

This catalogue supports the analysis in Section 4. The original 49 identifiers and classifications are retained, including mixed concepts and explicitly unestablished evidence. These are not 49 mutually exclusive architectures or required implementation choices. The cost tags are qualitative hypotheses; the evidence tags must be interpreted in the scope of the cited studies.

| Flow ID | Pattern / capability | Concept kind | Token-cost tag | Main sensitivity | Rationale and condition | Empirical effectiveness tag | Evidence relationship | Evidence and scope |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| F01 | Sequential chaining / pipeline | Process flow | L–M | stages | Repeated handoffs; cheap when each step is distinct and context is compact. | MIXED | Direct, scoped realization | [9] forecasting: best observed Brier 0.153, no significant pairwise differences; [10] financial extraction: lowest F1 among four tested flows. |
| F02 | Routing / triage | Control flow | L | router | One selected branch; deterministic routing can add no LM calls. | MIXED | Adjacent | [4] learned model selection supports conditional routing; [8] triage swarm outcomes depend on blueprint and task. Neither isolates generic routing. |
| F03 | Parallel fan-out / fan-in | Process flow | M–H | width | All branches run; wall-clock speed is not token savings. | MIXED | Direct, scoped realization | [2] independent agents vary sharply with decomposability; [10] parallel extraction improves on sequential; [9] independent ensemble is observed cost–quality frontier. |
| F04 | Evaluator–optimizer / critic loop | Feedback flow | H | rounds | Generator plus critique and revision; stop on acceptance. | FAVORABLE / BOUNDED | Adjacent | [10] reflexive extraction has highest F1; [11] isolated revision beats or matches unguided debate. Neither establishes superiority of every critic loop. |
| F05 | Skill loading | Capability | L | context | Capability, not a flow; inject only relevant skill text; deterministic dispatch adds no LM calls. | MIXED | Adjacent | [8] high-quality skills 73.1%, degraded skills 59.8%, baseline 67.4% macro success; this is skill quality plus execution, not loading alone. |
| F06 | Peer-to-peer handoff / handoff chain | Handoff flow / topology | M | handoffs | Repeated context transfer; scope packets to recipient. | MIXED | Adjacent | [8] triage swarm/handoff results depend on blueprint; [2] decentralized coordination task-dependent. Handoff mechanism not isolated. |
| F07 | Blackboard / shared workspace | Shared-state coordination | L–H | reads | Deterministic updates cheap; polling and rereading shared state expensive. | UNESTABLISHED | Not established | No isolated comparative blackboard result verified in this review. |
| F08 | Event-driven / pub-sub | Event control / communication | L | events | No model work while idle if event-driven; filter irrelevant events. | UNESTABLISHED | Not established | Formal event semantics [1], no isolated agentic effectiveness comparison verified. |
| F09 | Swarm / emergent | Agent topology | VH | width, rounds, edges | Unbounded peer interactions and repeated exploration amplify cost. | MIXED | Adjacent | [8] triage swarm ranges 65.4–70.5% versus 67.4% baseline; narrower than unrestricted emergent swarm. |
| F10 | Group chat / debate | Communication / feedback | VH | width, rounds, transcript | Repeated shared transcript and synthesis; use when distinct judgments matter. | UNFAVORABLE / BOUNDED | Direct, scoped realization | [11] unguided homogeneous debate matched or fell below isolated revision at 2.1–3.4× tokens; [9] peer debate observed dominated. Does not cover structured adversarial review. |
| F11 | Orchestrator–workers / supervisor | Agent topology | M–H | workers, replans | Root planning, dispatch, handoff, synthesis; preserve leaf scope. | MIXED | Direct, scoped realization | [8] orchestrator-v1 58.2%, v2 75.6%, baseline 67.4%; [2] centralized positive on decomposable finance, negative on sequential planning; [9] observed dominated; [12] compact rover tasks no reliable aggregate improvement. |
| F12 | Ledger-driven | Control / state mechanism | L | state reads | Deterministic state tracking is cheap; repeated LLM status interpretation is not. | UNESTABLISHED | Not established | No controlled isolation of deterministic ledger effect on accepted outcomes. |
| F13 | Hierarchical manager–worker | Agent topology | H–VH | depth, width | Repeated decomposition and aggregation at every level. | MIXED | Direct, scoped realization | [10] hierarchical extraction exceeds sequential and parallel but trails reflexive; [2] centralized topology task-sensitive (not a multi-level hierarchy test). |
| F14 | Dual loop / actor–critic | Feedback flow | H–VH | rounds | Two iterative roles; online learning can add further cost. | UNESTABLISHED | Not established | No isolated actor–critic workflow outcome comparison verified. |
| F15 | Human-in-the-loop | Human decision boundary | L | escalations | Human wait is not LM tokens; avoid continuous reasoning during approval. | UNESTABLISHED | Not established | No comparable isolated human-gate outcome study verified; safety and human judgment not reducible to benchmark accuracy. |
| F16 | Retrieval-augmented flow / RAG-net | Retrieval-enabled flow | L–M | context, retrieval rounds | Selective evidence reduces replay; iterative broad retrieval can inflate prompts. | UNESTABLISHED | Not established | Retrieval is a capability; no matched direct-versus-RAG flow effectiveness study verified for this classification. |
| F17 | Reinforcement swarm | Topology / optimization | VH | episodes, width, rounds | Separate offline training/search cost from deployed inference cost. | UNESTABLISHED | Not established | No isolated reinforcement-swarm comparison verified; training and inference separate. |
| F18 | Memory-centric agent mesh | Topology / knowledge capability | H | edges, context | Shared state may save replay; dense communication and broad reads cost tokens. | UNESTABLISHED | Not established | Shared long-term memory plus mesh not isolated in verified studies. |
| F19 | Recursive decomposition | Decomposition flow | L–VH | depth, branching, selectivity | Programmatic decomposition can use deterministic computation and selective inference; indiscriminate recursive model calls can expand geometrically. Count actual inference rather than computational recursion. | MIXED | Adjacent | [15] compares selective programmatic inference and recursive model subcalls in concrete model configurations, with task-dependent outcomes; adjacent evidence for generic recursive agent decomposition, not a universal comparison of agent hierarchies. |
| F20 | Self-correcting / Reflexion | Feedback flow | M–H | rounds | Repeated generation and review, sometimes full-history replay. | FAVORABLE / BOUNDED | Direct, scoped realization | [10] reflexive extraction leads F1; [11] isolated self-revision improves over zero-shot in tested models. |
| F21 | Race / first valid completion | Control flow | M–H | width, cancellation | Launch alternatives; cancellation saves only unfinished work. | UNESTABLISHED | Not established | [1] establishes control semantics, not LLM outcome effect. |
| F22 | Quorum / partial join | Control flow | M–H | width, quorum | Partial joins save cost only if residual work is avoided or cancelled. | UNESTABLISHED | Not established | [1] partial join formalism; no isolated comparative LLM outcome result verified. |
| F23 | Deferred choice | Control flow | L | events | Wait for real discriminating evidence rather than evaluate all branches. | UNESTABLISHED | Not established | [1] deferred-choice semantics; effectiveness depends on discriminating event. |
| F24 | Interleaved execution | Control flow | L | coordination | Mutual non-overlap is schedulable without LM deliberation. | UNESTABLISHED | Not established | [1] interleaving formalism, no isolated comparative LLM effectiveness. |
| F25 | Milestone-activated flow | Control flow | L | events | Deterministic state predicates activate only applicable work. | UNESTABLISHED | Not established | [1] milestone formalism, no isolated comparative LLM effectiveness. |
| F26 | Mutually exclusive subflows | Control flow | L | locks | Serialize conflicting work with deterministic constraints; no model lock manager needed. | UNESTABLISHED | Not established | [1] mutual exclusion formalism; correctness invariant distinct from task-success benchmark. |
| F27 | Dynamic fan-out | Control flow | M–H | discovered width | Create work only as needed; can expand rapidly without duplicate checks. | UNESTABLISHED | Not established | [1] dynamic instance semantics; no matched LLM dynamic-fan-out outcome result verified. |
| F28 | Acceptance-driven cascade | Control flow | L–M | escalation probability | Early acceptance avoids expensive branches; worst case runs entire cascade. | FAVORABLE / BOUNDED | Adjacent | [4] learned model cascades preserve or improve evaluated accuracy at lower monetary cost; deterministic-first agentic adaptation not tested. |
| F29 | Speculative execution | Scheduling policy | M–H | misprediction | May reduce latency, but discarded speculative work consumes tokens. | UNESTABLISHED | Not established | Speculation sources in supplementary research; no verified task-quality comparison extracted for this review. |
| F30 | Dependency-ready execution | Scheduling policy | L–M | planning | Deterministic ready queue; avoid phase barriers and repeated plans. | FAVORABLE / BOUNDED | Direct, scoped realization | [5] LLMCompiler maintains or improves accuracy on evaluated function-calling workloads while reducing latency/cost; not all dependency graphs. |
| F31 | Progressive agent elimination | Adaptive participation policy | M | pruning cost, residual width | Reduce later participants; pruning itself has cost; compare to fixed team. | FAVORABLE / BOUNDED | Direct, scoped realization | [3] AgentDropout reports average task-score improvement of 1.14 with fewer prompt/completion tokens; no universal pruning guarantee. |
| F32 | Runtime graph rewriting | Runtime adaptation | M–H | replans | Local graph edits can avoid restarting; frequent LM replans can dominate. | UNESTABLISHED | Not established | Runtime graph rewriting identified in supplementary research; outcome comparison not verified here. |
| F33 | Graph-memory-directed flow | Selection policy / knowledge capability | L–M | retrieval, adaptation | Reuse successful routing structure; validate current applicability. | UNESTABLISHED | Not established | Graph-memory-directed flow identified in supplementary research; matched outcome result not verified here. |
| F34 | Stigmergic flow | Coordination mechanism | L–H | events, reads | Artifact changes can trigger targeted action; polling all artifacts can be costly. | UNESTABLISHED | Not established | Stigmergic coordination identified in supplementary research; no matched outcome result verified here. |
| F35 | Single-agent direct | Agent topology | L | base work | Comparison baseline; not inherently cheap if the task itself is large. | MIXED | Direct, scoped realization | [2,8,12] strong baseline for coupled/sequential tasks; loses to some coordinated configurations on decomposable tasks. Not a universal ranking. |
| F36 | ReAct | Reason–act flow | M–H | tool rounds, transcript | Repeated reason-act-observe calls and tool-output replay. | MIXED | Direct, scoped realization | [5] compiler improves over sequential ReAct function calling; [13] ReAct depends on agent architecture and model; no universal ReAct ranking. |
| F37 | Autonomous goal loop | Feedback flow | H–VH | rounds, stopping | Open-ended actions, repeated deliberation and uncertain termination. | UNESTABLISHED | Not established | No isolated autonomous-goal-loop outcome comparison verified. |
| F38 | Tree search / branch-and-evaluate | Search flow | VH | depth, branching | Candidate expansion and evaluation grow rapidly; prune on evidence. | UNESTABLISHED | Not established | No verified tree-search task outcome comparison extracted in this review. |
| F39 | Map-reduce | Process flow | M–H | width, reducer context | Distinct partitions plus aggregation; deterministic map/reduce can be cheap. | UNESTABLISHED | Not established | Map/reduce partition and aggregation not isolated from generic parallelism in verified studies. |
| F40 | Voting / self-consistency / independent ensemble | Aggregation flow | H | samples | Multiple complete attempts; deterministic voting avoids a judge call. | MIXED | Direct, scoped realization | [9] independent ensemble favorable observed frontier; [11] plurality can discard correct candidate in debate; independent ensemble and consensus not equivalent. |
| F41 | Peer mesh | Agent topology | H–VH | edges, rounds | Potentially all-to-all message traffic; restrict edges to actual dependencies. | MIXED | Adjacent | [2] decentralized coordination varies by benchmark; full peer mesh not separately isolated. |
| F42 | Auction / market allocation | Allocation mechanism | M–H | bidders, rounds | Bids and allocation incur LM calls if not algorithmic. | UNESTABLISHED | Not established | No matched market/auction allocation outcome result verified. |
| F43 | Generated / learned topology | Design-time / runtime optimization | H | search, replans | Separate expensive design/optimization from amortized execution. | FAVORABLE / BOUNDED | Direct, scoped realization | [6] AFlow reports 5.7% average improvement across six evaluated benchmarks; workflow-search cost and transfer require separate evaluation. |
| F44 | Mixture-of-agents | Agent topology / aggregation | H–VH | models, layers | Multiple full proposals and aggregation layers; not MoE internal routing. | UNESTABLISHED | Not established | No matched mixture-of-agents outcome evidence extracted in this review. |
| F45 | DAG / state graph | Control representation | L–M | scheduler, nodes | Graph is a representation; deterministic scheduling does not require model calls. | FAVORABLE / BOUNDED | Adjacent | [5] compiler supports dependency-aware scheduling for tool tasks; graph representation itself has no intrinsic accuracy effect. |
| F46 | Planner–executor | Process flow | M | planning, replans | Bounded plan then execute; avoid replanning after every successful action. | FAVORABLE / BOUNDED | Adjacent | [5] separates planning from execution and evaluates the realized compiler; generic planner–executor not independently isolated. |
| F47 | Tool use | Capability | L–H | tool output, rounds | Capability, not a flow; deterministic batches may require only one inference. | UNESTABLISHED | Not established | Tool use is a capability; no universal flow-quality score; measure relevant tool access against a matched control. |
| F48 | Parallel agentic RAG | Retrieval-enabled flow | M–H | retrieval width, synthesis | Parallel search may save elapsed time; duplicated evidence and merges raise tokens. | UNESTABLISHED | Not established | No matched parallel agentic RAG accuracy comparison extracted; do not transfer general parallel research as direct RAG evidence. |
| F49 | Critique/re-query agentic RAG | Retrieval-enabled feedback | M–H | retrieval rounds | Repeated retrieval and evaluation; stop when evidence sufficient. | UNESTABLISHED | Not established | No matched critique/re-query RAG accuracy comparison extracted. |


## Appendix B — Applying Knowledge Positions: the repeatable JITK lifecycle (2026-12-25)

*Framework cross-reference: [SDF §11 — Application lifecycle](../core/lifecycle.md#application-lifecycle-and-reconstruction-readiness--normative-clarification).*

### Theory and intended outcome

JITK supplies useful additional knowledge at the point of work, before intelligence needs to formulate a deliberate search. The human prompt is the initial demand signal. Automatic retrieval supplies source-backed pre-knowledge, explicitly identified as supporting context rather than an answer, an instruction overriding the human, or a substitute for current authoritative evidence. Intelligence then applies its own reasoning and capabilities to the intended outcome. For example, a coding prompt can surface prior architectural decisions and failures; a market quote prompt can surface established research methods but cannot substitute old quotes for current ones.

The original retrieval proposition uses resonance (context-conditioned consequential experience), fuzzy and compatible vector proximity, and neighborhood discovery to identify useful starting knowledge. Structural, graph, lexical and exact methods can provide entry points or refine the discovered neighborhood. Corpus-wide lexical search as an automatic default can return excessive irrelevant candidates even when the intended neighborhood is recognizable. Lexical remains valuable for precise deliberate searches; no universal fixed algorithm sequence is proposed. Combine useful methods and preserve distinct associations and evidence. The initial packet is not the final answer or the limit of subsequent exploration.

The lifecycle is admission → automatic discovery → application → demand-driven computational improvement → reuse. These responsibilities can overlap; they are not mandatory sequential processes. The schema should establish architectural readiness while not interfering in future immediate computational readiness. Faithful, fast admission makes knowledge usable at Touch 0; it need not populate every optional access structure. An actual encounter can activate useful missing deterministic computation without the human or intelligence administering the database. Retain valid results for subsequent encounters; resonance activation, eligible observed-use reinforcement, deterministic access and qualified intelligence discoveries remain separate. Computation may happen immediately or independently in the background, without making optional work a prerequisite for delivering usable pre-knowledge.

A 25 GB collection with 60% never accessed need not enrich that portion. The 80/20 idea concerns useful optimization, not fidelity or a numerical acceptance target. Native and external computation are complementary: persistent native algorithms can operate over the corpus, while transient computation can operate on accumulated working knowledge across turns and authorized sources. Neither is inherently superior. Reuse native facilities, combine useful results, avoid redundant computation and preserve provenance. See the [lifecycle architectural addendum](../core/lifecycle.md#architectural-addendum--storage-readiness-and-complementary-computation-2026-12-25).

### Reconstruction and repeatability proposition

The database is not the achievement; the repeatable ability to produce useful knowledge quickly is the achievement. Disposable projections are not routinely discarded, but their survival must not be necessary to recover useful knowledge and computational efficiency. Preserve authoritative sources and accepted discoveries independently; retain useful derived work while valid. An authorized clean reconstruction should admit faithfully and as quickly as practicable, return useful pre-knowledge, and regain comparable demand-driven efficiency when the same knowledge is encountered. This is a testable research proposition, not a demonstrated latency guarantee. Independent learned-use state is preserved or explicitly reset according to the experiment and existing ownership rules.

### Experimental checkpoints — proposed, not executed

Use fixed source versions, accepted discoveries, authorized scope, prompts, method/model versions and comparable hardware. Establish a fresh baseline; measure admission to first usable record and full intake, then initial automatic retrieval, actual useful evidence, demand-triggered work, repeated retrieval and deliberate neighborhood refinement. Include known-item and ambiguous/conceptual prompts, an untouched control scope, and a changed-source or changed-method case. Compare automatic resonance/fuzzy/vector/neighborhood discovery against corpus-wide lexical-first and relevant native alternatives at comparable usefulness; do not presume the winner. Record candidate counts, relevant evidence, coverage, latency, storage growth, memory, computation and token costs. Distinguish cache warming from persisted derived work; report unavailable methods and zero/negative improvements.

Then explicitly authorize destruction of the selected disposable projection, verify durable inputs survive, reconstruct using the same admission path, and repeat the same encounters under declared cold/warm conditions. Compare evidence identity and usefulness, admission cost and regained retrieval efficiency; do not demand identical generated prose or exact wall-clock equality. Test reuse of valid work and invalidation of affected dependencies only. Separate operation time from compilation, startup and infrastructure overhead. Report pass/fail/unsupported with actual evidence; no universal latency or speedup threshold is asserted. See [mandatory SDF checkpoints](../conformance/requirements.md#sdf-jitk-application-and-repeatability-checkpoints).


### Historical execution measurements informing Appendix B

A pinned OmniGraph experiment admitted 5,505 distinct KPs from 13 files (119,697 source bytes) in 148.558 s, then enriched them in 435.713 s; unchanged replay took 31.388 s with no added rows or links. Physical storage grew from 20,083,990 bytes after admission to 119,146,434 after enrichment; native cleanup after index build left 68,563,156 bytes. Storage acceptance failed. In a separate same-record batching comparison, 300 records took 11.598 s with the 128-item writer versus 25.804 s in the 512-item one-commit experiment. These results motivate measuring native transaction costs and avoiding unnecessary upfront computation; they do not establish demand-driven speedup. [Pinned report](https://github.com/l00p3rl00p/quatrus-scratchpad/blob/edac5b7cea74aeb7cd3900625c5652daff0b1f01/jitk/rust-scanner/omnigraph-writer/ONE-RECORD-CONFORMANCE.md) and [recorded commands, fixtures and receipts](https://github.com/l00p3rl00p/quatrus-scratchpad/blob/edac5b7cea74aeb7cd3900625c5652daff0b1f01/jitk/rust-scanner/omnigraph-writer/one-record-evidence.zip).

A scoped Ladybug concurrency retest reduced steward verification from a >45 s timeout to 3.1256 s and writer verification from 41.3145 s to 4.0947 s; duplicate replay still took 24.7528 s and production gateway initialization returned HTTP 502. [Pinned ORT report](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/6cc9ec6daf9e994c3385712c407c3ef84afd355c/knowledge-positions/research/ladybug/ORT_REPORT.md) and [raw trace](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/6cc9ec6daf9e994c3385712c407c3ef84afd355c/knowledge-positions/research/ladybug/ORT_TRACE.json). These are historical scoped measurements, not current production acceptance. Infrastructure/compilation timing separation is not established for these reported values. No new runtime experiment was executed for this update. The full Appendix B repeatability test remains open. See [cross-paper evidence companion](README.md#empirical-evidence-and-reproducibility--cross-paper-companion-2026-12-25).


### Experimental interpretation and falsification

The historical batching comparison contradicts the proposition that fewer commits necessarily yield faster admission within that fixture. The concurrency correction supports reduced verification delay within its scoped retest, not production readiness. The full-enrichment measurements motivate demand-driven computation but do not establish its comparative advantage or reconstruction repeatability. The secondary orchestration analysis remains inconclusive about general benefit because results depend on task mixture. For Appendix B, report supported, contradicted, ambiguous/inconclusive or not tested against each explicit proposition; retain original process, comparator, actual change, observed outcomes and reproduction evidence. Do not treat a successful implementation test as confirmation of a broader theory. See [experimental narrative and disposition](README.md#experimental-narrative-and-disposition).


### Architectural rationale: storage readiness and complementary computation

This additive clarification preserves the preceding lifecycle, ownership, authorization and touch rules. Examples illustrate capabilities, not required libraries, schedules or implementation methods.

#### Governing principles

- **Have we preserved the ability to exploit the storage's native capabilities later without requiring unnecessary work during initial ingestion?**
- **The schema should establish architectural readiness while not interfering with future immediate computational readiness.** Neither require premature computation nor prevent computation immediately when useful. Prepare compatible identity, evidence, structural coordinates, relationships and extensible access representations; use native schema and configuration where applicable.
- Speed-first admission means clean, faithful, immediately useful knowledge, not merely bytes present. The 80/20 principle applies to optimization effort, not source fidelity or an arbitrary acceptance threshold. Evaluate the combined retrieval outcome rather than perfecting every individual method.
- Disposable means reconstructible, not routinely discarded. Preserve valid computational work and caches; recompute affected dependencies only. A source, model, rule or index change need not invalidate unrelated work. Prefer existing native mechanisms over custom duplication.

#### Generic admission and native realization

Keep knowledge granularity, processing granularity, transaction granularity and publication granularity independent. For example, 26 independent observations may be delivered in one native transaction rather than 26 commits; preserve identity, evidence, acknowledgement and retry semantics. Examine actual native transaction/history costs rather than assuming branch protection or record granularity is the problem.

Preserve native observations and supported structure at admission. A recorded page, parent, ordering or membership fact need not be redundantly materialized merely to call a store a graph. Schema and configuration should allow native traversal, indexes, vector search, joins, aggregation and other capabilities to become useful without redesigning admission. Native and external computation can expose existing knowledge more effectively without changing the knowledge itself.

#### Demand-driven computation

Reaffirm the existing selective lifecycle: enrich or computationalize accessed or otherwise demonstrably needed knowledge, not the entire corpus by default. For example, if 60% of a 25 GB collection is never accessed, leaving that portion unenriched is acceptable. First access may cost more; later access can reuse valid results. Do not treat enrichment coverage as a success metric by itself. Existing native maintenance may still operate at its appropriate scope for integrity or storage health; first-time deterministic enrichment remains distinct from routine Refresh. No fixed timing or mandatory resonance review is introduced.

#### Complementary native and external capabilities

Do not treat native and external methods as mutually exclusive merely because they have overlapping functionality. Where useful, run complementary methods, combine results by canonical identity and preserve distinct evidence, associations and method provenance. Agreement and divergence can both inform further discovery; agreement alone does not establish factual truth. Retire redundant work only when it adds no useful outcome; do not leave useful capabilities unused merely because another method exists. No requirement to execute every method on every query.

Native capabilities to examine include schema/configuration, batching and atomicity, traversal, graph algorithms, lexical/vector indexes, hybrid retrieval, change detection, compaction, retention and native maintenance. Determine actual support and version-specific semantics from official documentation and execution evidence. Examples from the discussion (not certified JITK implementations):

- [Ladybug graph algorithms](https://docs.ladybugdb.com/get-started/graph-algorithms/): native algorithms and external NetworkX computation, with results usable in the database.
- [Ladybug vector extension](https://docs.ladybugdb.com/extensions/vector/): externally generated or supported native embeddings, vector indexing/search and graph traversal from vector-selected entry points.
- [Neo4j Graph Data Science execution modes](https://neo4j.com/docs/graph-data-science/current/common-usage/running-algos/): stream, stats, mutate and write illustrate separation of computation from persistence.
- [OmniGraph official documentation](https://www.omnigraph.dev/docs) and [cookbooks](https://github.com/ModernRelay/omnigraph-cookbooks): examine native graph, search, indexing, branch/transaction and maintenance capabilities against the actual installed version; do not infer required configuration from examples alone.

#### Working knowledge and resonance — architectural extension

Distinguish persistent knowledge from the accumulated working knowledge available to an agent during a mission. Retrieved Knowledge Positions can be analyzed together across sources, databases and turns using native or external computation (e.g., a transient NetworkX graph, similarity or clustering). The agent may compute over already acquired records without requesting the same records again, then use discoveries to guide further retrieval. This requires actual access to the working records and an execution capability; it does not imply access to hidden model state or a second persistent graph.

Resonance and associations may be informed by complementary discovery and repeated encounters across the working set. Preserve the existing resonance contract: observed use, activation and reinforcement remain distinct from qualified relationship or intelligence contributions; no invented use, automatic factual promotion, mandatory turn-count review or new write-back mechanism is authorized by this addendum. Any accepted discovery follows existing evidence, authorization and touch boundaries.

#### Native-target examination

For each target, inspect official documentation, cookbooks, installed capabilities and existing implementation before changing code. Categorize what is native, configurable, already implemented, missing, unnecessarily duplicated, deferred, reusable or obstructed by our own abstractions. Examine whether future capabilities can be activated without redesigning the common record or ingestion. Verify with actual outcomes, including measured operation time separately from compilation/startup/infrastructure overhead where applicable. No new universal benchmark threshold, storage engine, migration, branch policy or mandatory algorithm is established here.

These examples are architectural rationale, not measured JITK results. Ladybug's graph tutorial explicitly demonstrates native and NetworkX execution; its vector extension documents external or extension-generated embeddings and native indexing. The installed target's actual capabilities still require verification.
