---
type: ResearchNote
title: AgentFixes AST selective memory and JITK retrieval observations
date: 2026-12-03
status: exploratory
---
# AgentFixes AST selective memory

Conversation research record (near-verbatim substantive assistant responses, with visual diagrams transcribed into text). Human direction: AgentFixes is undergoing massive cleanup; worktrees and branches may not be visible. Selectively reference old AST ideas, not the entire repository. Selective memory is just as important as exhaustive access. Preserve this research for reference, not as a new implementation commitment.

## Original investigation response

Albert, there is something worth salvaging here. And importantly, **we do not need to salvage AgentFixes itself to salvage the intelligence behind it.**

I've found several of your original AST design ideas. Some have already made their way into JITK's conceptual architecture. Others deserve a closer look because they could materially improve what an intelligence can discover and accomplish using JITK.

### How we should handle AgentFixes

Historical source (read-only) → selective discovery of relevant code, original design decisions, specifications and failure analyses → ephemeral working knowledge (compare, recombine and investigate) → transfer individual discoveries only when they add demonstrable value.

My recommendation was no new domain, no new page, no bulk ingestion. The repository is already an authoritative historical source. We can reference specific files at a pinned commit and discard our working context when finished. This is itself an example of JITK's ephemeral and transferable knowledge value. Subsequently the human explicitly requested preserving this research record in the existing repository and admitting it for reference.

### 1. Wiring is a conclusion, not a relationship

Your original design distinguished between a function existing, a function being referenced, and a function actually participating in an intended execution path.

CLI entry point → exposes_entrypoint → command dispatcher → dispatches_to → script wrapper → wraps_module → actual implementation.

The intelligence derives the conclusion from connected evidence rather than trusting an edge simply labeled wired. Actual execution still requires observation. JITK application: examine implementation, requirement, configuration files and tests together to establish whether the intended capability has a plausible execution path.

Source: [Merged AST + Enricher Semantic Edge Plan](https://github.com/l00p3rl00p/AgentFixes/blob/e76d74e42bf685f523b756ee4eda19fffa7e5211/Reference/generalbackup/Markdown/merged%20ast%20plan.md).

### 2. Make unknown relationships discoverable

The old scanner didn't merely attempt to resolve function calls. It explicitly accounted for unsuccessful resolution.

| Finding | Meaning |
|---|---|
| CALLS | Identified call relationship |
| calls_unresolved | Target hasn't been resolved |
| missing_receiver | Receiver hasn't been identified |
| dead_space_candidate | No discovered inbound execution path |
| unrouted_flag | No discovered route for a registered command |

Verified portions in the [actual AST scanner implementation](https://github.com/l00p3rl00p/AgentFixes/blob/e76d74e42bf685f523b756ee4eda19fffa7e5211/agent/codebase-graph/ast_scanner.py#L372-L382).

This is particularly interesting because an unknown itself becomes useful knowledge. We do not have to invent a target node or pretend a relationship exists. Retain the location and nature of what couldn't be resolved. A historical document references an unidentified person; a business requirement has no discovered implementation; a manuscript references an event not yet located in its chronology; a scientific paper relies on an assumption whose supporting evidence hasn't been found. The same governing principle transfers across all four.

### 3. Structural signatures and neighborhood matching

Your original refactoring strategy didn't depend solely on symbol names. When a symbol was moved or renamed, it proposed comparing function arity and type annotations, outgoing calls and dependencies, control-flow characteristics, incoming references, surrounding graph neighborhoods and enriched descriptions of purpose.

Source: [Global AST Lifecycle Standard, sections 1 and 2](https://github.com/l00p3rl00p/AgentFixes/blob/e76d74e42bf685f523b756ee4eda19fffa7e5211/rules/guardrails/global_ast_lifecycle_standard.md).

This is remarkably close to our discussions about structural isomorphism and exaptation. Different names, different subject matter, potentially equivalent governing relationships. JITK could discover corresponding structures even when lexical and semantic similarity are weak. Structural resemblance alone wouldn't prove equivalence, but provides an additional avenue of discovery. This deserves experimentation.

### 4. Qualified relationships

The AST work distinguished a normal call from one occurring within a conditional or another execution context. checkout → CALLS → charge_card, qualifier: conditional, evidence: payments.py:81. The second relationship carries substantially more useful knowledge without requiring another edge type. Stable edge identifiers and exact source grounding were also designed.

Source: [OKF Edge Upgrades v2.2.1](https://github.com/l00p3rl00p/AgentFixes/blob/e76d74e42bf685f523b756ee4eda19fffa7e5211/SPEC-CODEBASE-GRAPH-v2.2.1-OKF-EDGE-UPGRADES.md).

Broader applicability: conditional dependencies, relationships valid during specific historical periods, exceptions to governing rules, relationships dependent on assumptions or observed only under particular circumstances. Reuse existing relationship qualification mechanisms.

### 5. Configuration-to-intent traceability

Establish relationships among configuration definitions, code consuming these configurations, and specifications requesting them. Intended to identify configuration active, stubbed or unused.

Source: [Configuration Key Traceability Specification](https://github.com/l00p3rl00p/AgentFixes/blob/e76d74e42bf685f523b756ee4eda19fffa7e5211/SPEC-CONFIG-KEY-TRACEABILITY.md).

Retain traceability but improve classification: a text match in a specification doesn't establish intent, and absence of a discovered reader doesn't establish configuration is dead. Especially useful in mission alignment and red-team work.

### 6. Graph algorithms applied to selected relationship sets

Breadth-first search, depth-first search, topological sorting, union-find, cycle detection, connected components, bipartite checking, flood fill, minimum spanning trees, shortest path. The important insight wasn't the list: it was graph projection, applying algorithms to selected relationship types rather than indiscriminately to everything.

Source: [Graph Analysis Implementation Plan](https://github.com/l00p3rl00p/AgentFixes/blob/e76d74e42bf685f523b756ee4eda19fffa7e5211/GRAPH_ANALYSIS_IMPLEMENTATION_PLAN.md).

Current JITK MCP exposes these algorithm families, directional relationship filtering and deterministic working-set operations. Let intelligence choose and combine capabilities instead of imposing a fixed mapping between questions and algorithms.

### 7. Separate interpretation from evidence

Deterministic AST extraction; query-time intelligence proposes a meaningful relationship; separate review can agree, refine, reject or request more evidence; accepted discoveries retain supporting evidence; disagreement is not silently erased.

The AST/Answer Set Programming concept distinguished satisfied (affirmatively established), missing (established absent), contradiction (conflicting evidence), unknown (insufficient evidence).

Source: [Q AST+ASP Intent Closure Specification](https://github.com/l00p3rl00p/AgentFixes/blob/e76d74e42bf685f523b756ee4eda19fffa7e5211/SPEC-Q-AST-ASP-INTENT-CLOSURE-v1.0.md). Draft, not implemented capability. We don't need to resurrect solver architecture to use the epistemic distinction. Aligns with Touch 2/3 philosophy.

### What has already made it into JITK?

[Knowledge Graph Relationships and Enrichment](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/7830d37328e1bf0a54894b41f3dd5704dfa36185/knowledge-positions/Knowledge_Graph_Relationships_and_Enrichment.md) explicitly recognizes unrouted_flag, dead_space_candidate, calls_unresolved and missing_receiver. Documentation is not implementation.

| Original insight | Current JITK assessment |
|---|---|
| Native AST structure | Present |
| Source-grounded relationships | Present |
| Graph algorithms | Present |
| Selective graph working sets | Present |
| Unresolved relationship findings | Documented; automatic extraction needs verification |
| Cross-file symbol resolution | Needs verification |
| Context-qualified call relationships | Needs verification |
| Configuration-to-intent traceability | Conceptually supported |
| Structural signature similarity | Promising investigation |
| Structural neighborhood matching | Existing primitives; combined method needs investigation |
| Evidence versus interpretation | Established architectural principle |

Actual Ladybug deterministic_enrichment.py and compact_record.py at revision 7830d373 establish native observation, grouping, relationship and deterministic enrichment mechanisms, not all historical AST capabilities.

### Lessons we absolutely should not forget

[July 18 failure analysis](https://github.com/l00p3rl00p/AgentFixes/blob/e76d74e42bf685f523b756ee4eda19fffa7e5211/deep_analysis_ast_false_wiring.md) reported a 2.2 GB JSON index, over 264,000 planned_in edges, queries returning approximately 269,000 matches and aborting, duplicate indexing risks associated with worktrees, and structural warnings buried in logs. These are historical report claims, not freshly reproduced measurements.

| What went wrong previously | What to preserve in JITK |
|---|---|
| Multiple representations | One canonical knowledge identity |
| Uncontrolled relationship multiplication | Meaningful evidenced relationships |
| Full-index materialization | Native bounded retrieval |
| Failed queries hiding useful information | Paging and explicit outcome reporting |
| Inferences treated as facts | Evidence-qualified enrichment |
| Redundant source discovery | Explicit source identity and version |
| Complex recovery | Disposable graph, durable originals |

Recover the insights, not implementation patterns that caused problems.

### Where this gets interesting

Imagine structural proximity as a working retrieval method, using capabilities JITK already possesses, alongside lexical proximity, semantic proximity, graph proximity and resonance. Two implementations have completely different names, programming languages and subject matter, but dependency structures, inputs, transformations and outputs correspond closely. Lexical search might miss them. Semantic search might miss them. Ordinary graph traversal might not connect them. Structural comparison could reveal an opportunity for reuse.

We don't necessarily need a new index, model, tool or persistent signature store. Retrieve selected existing KPs, obtain relationships, perform deterministic graph comparisons over a working set.

Priority investigations: (1) structural similarity and neighborhood comparison (temporary deterministic computation); (2) unresolved relationship coverage (native extractor observations); (3) qualified call and dependency relationships (existing fields); (4) cross-layer traceability (code, config, docs, tests); (5) intent evaluation (release assurance). None initially requires changing SDF, adding a database, introducing a graph engine or resurrecting old scanner.

### Initial retention decision and limits

Existing JITK connection verified, Ladybug 0.6.32 / SDF 1.6.1. Initially zero new domains, sources, documents, repo modifications. Queried jitk-knowledge using lexical, token-overlap and vector; that hybrid search returned mostly irrelevant vector results, so specific engineering conclusions relied on actual GitHub files. Remote branch listing inspected; selected sources pinned to e76d74e. Uncommitted local worktrees inaccessible; not every remote branch examined. This selective approach is intentional, not an exhaustive audit.

## Follow-up response: exact query and expectation

Exact request:
```json
{"scope":{"project":"jitk-knowledge"},"method":"hybrid","query":"AST code graph deterministic relations calls imports semantic edge evidence","options":{"methods":["lexical","token_overlap","vector"],"limit":20}}
```

Should it have returned zero? **No. But I would rather have received zero results than misleadingly ranked noise.** Current JITK documentation explicitly discusses software relationships, unresolved calls, graph evidence and deterministic extraction. Genuine conceptual relevance exists, although exact admitted document versions were not verified.

Actual results (partial outcome; vector alone):

| Evidence | Vector similarity |
|---|---:|
| Update Evidence/EVIDENCE.md | .373 |
| Graph contract link | .337 |
| PyPI badge | .335 |
| Another PyPI badge | .335 |
| Another PyPI badge | .335 |

Two distinct problems: My query construction compressed several separate concepts into one keyword-heavy query, potentially diluting signals. JITK retrieval behavior: unrelated PyPI badges repeatedly appearing among highest-ranked results is a meaningful failure signal. Hybrid ranking gave first vector-only result a fused score of 1.0 despite its limited relevance.

Would not fix simply by raising similarity threshold; risks suppressing unexpected connections we want JITK to discover. Investigate why lexical and token overlap didn't contribute; why identical unrelated content dominated vector retrieval; whether relevant AST documentation was admitted; whether hybrid fusion appropriately represents weak evidence from a single method.

Failure on my part: I abandoned JITK after one unsuccessful combination rather than using returned knowledge to formulate subsequent searches. Contrary to iterative discovery behavior. **Zero useful results from that particular retrieval does not mean zero useful knowledge exists.** Query formulation and corpus coverage are hypotheses, not proven root causes.

## Follow-up selective session research

Human direction: selective memory is just as important. Read targeted historical sessions, not all gossip. These are historical reports and user statements, not proof of present code behavior.

- [July 17 campaign failure](https://github.com/l00p3rl00p/AgentFixes/blob/e76d74e42bf685f523b756ee4eda19fffa7e5211/agent/a2a/gossip/AgentFixes/a2a.SESSION.2026-07-17_234228.md): checklist progress was mistaken for delivery; unearned green evidence revoked; AST scan stalled ~90 seconds and was recorded as incomplete. Transfer: distinguish successful tool/task execution from successful human outcome; carry uncertainty forward explicitly.
- [July 18 close-out](https://github.com/l00p3rl00p/AgentFixes/blob/e76d74e42bf685f523b756ee4eda19fffa7e5211/agent/a2a/gossip/AgentFixes/a2a.SESSION.2026-07-18_122430.md): fidelity check found six defects missed by prior reviews; session Key Decisions were inherited from stale commit messages; 20 meaningful files committed out of 140 modified. Transfer: selective memory should preserve actual decisions and evidence, not mechanically inherit summaries or bulk noise. Repeated capture isn't independent corroboration.
- [June 27 Loomyn trace](https://github.com/l00p3rl00p/AgentFixes/blob/e76d74e42bf685f523b756ee4eda19fffa7e5211/agent/a2a/gossip/loomyn/a2a.SESSION.2026-06-27_004550.md): reported 403 heartbeats, 269 session events, 176 graph-query metadata events, yet detailed trace matrix and output absent. Human explicitly wanted trace before fixes and recalled prior bugs. Transfer: metadata about retrieval is not the retrieved evidence; preserve task-relevant failure chain, exact evidence and receipts where useful, not every event.
- [July 21 backup/compiler session](https://github.com/l00p3rl00p/AgentFixes/blob/e76d74e42bf685f523b756ee4eda19fffa7e5211/agent/a2a/gossip/AgentFixes/a2a.SESSION.2026-07-21_210805.md): all build checkboxes marked done, but inspection found missing recovery seam; human asked to hash source.md, copy front matter from source, use actual flush confirmation rather than guessing. Report contains duplicate raw dump and unfinished template fields. Transfer: provenance and authoritative completion boundary trump summaries/checkmarks; do not copy old unsafe automatic unlink policy.
- [July 28 cleanup session plan](https://github.com/l00p3rl00p/AgentFixes/blob/e76d74e42bf685f523b756ee4eda19fffa7e5211/plans/ast-graph-cleanup-plan.md): reported 10,594 JSON config files including 7,507 external mypy cache stubs; exclusion added later did not remove stale positions; clearing scan state erased reconciliation baseline; background reset called wrong flag and hid output; actual cleanup still blocked despite code completion claims. Transfer: selective admission must reconcile previously admitted identities against authoritative source inventory; distinguish started from completed; avoid using transient scan state as sole truth.
- [July 3 Loomyn runtime session](https://github.com/l00p3rl00p/AgentFixes/blob/e76d74e42bf685f523b756ee4eda19fffa7e5211/agent/a2a/gossip/loomyn/a2a.SESSION.2026-07-03_121809.md): report distinguishes static and dry-run tests, before/after traces, and stalled live pytest due to backend; one-line memory pointer and hook were proposed as lean capture. Transfer: evidence classes are not interchangeable; capture at actual boundary, retain links to detail.

### New insight from these sessions

Selective memory is not merely a storage optimization. It is an epistemic capability: choose useful records, retain origin and evidence, distinguish duplicates from independent observations, and leave low-value event chatter ephemeral. A session can be highly valuable despite a failed implementation because it records what was attempted, what failed, why a prior assumption was rejected and what the next investigation should consider. Conversely a successful session marker can be nearly useless.

No additional domain or bulk session intake is warranted. Reference these specific originals when their evidence is needed. This research note is an explicit human-requested retained interpretation, not a substitute for original sessions or code. Do not promote hypotheses to facts or impose a new mandatory workflow.