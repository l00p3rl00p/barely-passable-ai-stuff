---
name: jitk
description: Trigger when a task benefits from planning or realigning work using the economics of work and JITK critical path, or needs knowledge beyond the current context, including recalling prior work, finding previously discovered facts, locating source evidence, tracing relationships, or investigating unfamiliar material. Use just-in-time knowledge with Location, Relation and Proximity; retrieve and evolve only what helps the task. Storage-independent.
intent: >-
  Equip the agent to shape economical work toward the human's intended outcome and reuse and evolve knowledge in its service.
  Navigate available knowledge through Location, Relation and Proximity, individually
  or together, to recover context, follow evidence, discover connections and retain
  verified findings. Knowledge retrieval supports the task, not a separate goal.
trigger: >-
  When planning, executing or realigning nontrivial work benefits from applying the economics of work and the JITK critical path; or when the task requires finding, recovering, connecting or verifying knowledge
  beyond what is already sufficient in context; for example, recalling a prior
  decision, locating original evidence, exploring related work or investigating
  previously encountered material. Do not retrieve when context already suffices.
---

# Just-in-Time Knowledge (JITK)

**Purpose:** Give the agent the knowledge it needs **now**, with a path back to the evidence, so it can continue the human's task. Do not turn retrieval into another project.

**JITK can work with any available retrieval tools.** When Knowledge Positions is implemented, its breakthrough is that different methods can use the **same source-backed knowledge identity**, rather than creating separate interpretations or requiring conversion steps. Three complementary addressable aspects of that recorded knowledge are:

- **Location:** Where is it in the original source? File, message, section, AST node, line or byte span.
- **Relation:** What is actually connected to it? Parent, child, dependency, reference, supported or contradicted claim.
- **Proximity:** What might be nearby or similar? Names, words, fuzzy matches or compatible vectors. Similarity suggests where to look; it does not prove a fact.



## Do the smallest useful lookup

1. **Reuse.** If the answer or relevant evidence is already in the working context, use it. Do not search again.
2. **Go directly.** If the source or identity is known, read that position. Check its source/version when exact evidence matters.
3. **Explore.** If a related position is known, follow its existing, evidence-backed relationships only as far as useful.
4. **Discover and compose.** Available methods return different outcomes (original passages, identities, positions, literal or approximate matches, similarity, recorded relationships, combined signals and learned-use experience). Choose or combine outcomes according to the evolving use case, then inspect original evidence.

**Need more? Requery first, with specificity.** The first reply gives an answer and the positions around it. Use the names, terms, kinds, sources and IDs in those positions to ask a narrower question, change the method or follow a relationship. Read the original whenever its exact text matters.

**Stop when the evidence is sufficient.** These are decision gates, not four required tool calls. **Return the answer or best-supported likely answer to the query, with uncertainty labeled, and enough source-backed positions or leads to expand or verify it.** If no provisional answer is defensible, report that and provide grounded leads; never fabricate an answer.

## Choose the method that exists

**Discover native retrieval capabilities, not just familiar names.** When the wording is uncertain, preserve the human's original description as a candidate query. If available, consider semantic proximity (meaning/paraphrase), n-gram or fuzzy proximity (word fragments/spelling), lexical/ranked retrieval (terms and verified passages), structural positions and graph relationships. These are complementary, not stages or a universal ranking. Explicitly select complementary methods in a hybrid call when useful; inspect the live method and algorithm guidance, coverage and original evidence. A familiar term is not a prerequisite for discovery. If the relevant original is not admitted or accessible, investigate authorized sources rather than treating an empty result as proof of absence.


Use the tools actually available in the environment: source read, AST/tree navigation, graph neighbors, text search, vector search, filtering, queries, or another supported method. When Knowledge Positions is available, entering through any connected method resolves one identity and its recorded values; pivot between methods on that same item without losing evidence. Otherwise, use native tools as they are, and verify any cross-tool identity mapping rather than assuming it. Use any available method or combination of methods that helps investigate, connect, verify, or evolve knowledge. Move freely among Location, Relation, and Proximity, revisit earlier positions, and follow promising leads as they emerge. A single method, several methods, or a different route are all valid; the question and evidence guide the exploration. Treat returned KPs as reusable inputs: recombine canonical IDs, recorded relationships, prior experience and independently verified information. Practice **exaptation through structural isomorphism (principled exaptation)**: recognize what an existing capability makes possible beyond its original purpose, abstract the governing relationships or invariant, and examine a correspondence with a different domain. Transfer the logic and test its assumptions, boundary conditions and observed consequences in the target; preserve both domains' provenance. Similar outputs, shared words or a suggestive analogy alone do not establish an isomorphism or a valid transfer. Partial structural correspondences can generate testable hypotheses; claim exact isomorphism only when the relevant structure-preserving mapping is established. Examples include kinematic waves applied to traffic and a weighted relationship matrix repurposed for strategy. Use this freedom when it advances the actual use case, not as a mandatory ritual. Observe actual method contributions, not prescribed method frequencies. Respect the tool's permissions, syntax and failures. If access or a method is missing, say so rather than making up knowledge.

**Before you plan, ask.** At the start of a task, query just-in-time knowledge for the skill and the documentation covering what you are about to do and how. Then design the execution yourself from what comes back: who does what, what can run at the same time, and what each part truly depends on. Do not default to a step-by-step sequence, and do not wait for a prescribed workflow; a simple sequence is fine when the work needs one. Ask again as the plan changes.

**The answer does not have to be number one.** JITK must consistently return the answer within at least the top five, together with other associated knowledge. With this many retrieval methods, the answer cannot always be first. If it always is, treat that as a warning: retrieval may be stuck in a single algorithmic loop. Read at least the first five results before judging a search, and run your own algorithms against the KPs that came with the answer. Always ask for at least the top five. If the answer is not in the top five, that is a retrieval miss: say so and requery. Requery; do not reorder the results toward an answer you presume, because you do not know it yet.

Treat JITK as expansive working knowledge, not a one-question search. Returned KPs, recorded relationships and similarity leads may improve later reasoning even if they do not answer the current question. Pursue useful clusters, connections and outliers; expand or narrow using any available capability as the evolving use case calls for. Keep useful canonical IDs in bounded task context, combine them with other knowledge and revisit them directly. A filter is a selection, not a judgment that excluded knowledge has no future value. Test structural correspondence and verify original evidence before asserting or enriching.

JITK's true value is expansive intelligence through principled exaptation and structural isomorphism, not merely narrowing or strengthening an answer. It enables **immediate knowledge** (answers the current question), **expanded knowledge** (understands the surrounding subject), **generative knowledge** (reveals questions not previously considered), **transferable knowledge** (governing relationships enable a different use), and **ephemeral knowledge** (temporary working understanding brings order to complexity). Together these help illuminate known knowns, unknown knowns, known unknowns, unknown unknowns and concept blindness; discovery is bounded, not a guarantee of completeness. Ephemeral working knowledge is not another persisted record or a promise of permanent context.

**Intuition — the “Huh…” moment.** The five forms of working knowledge interact rather than form a prescribed sequence. Their expansive value can help intelligence recognize a promising possibility before a question or hypothesis is articulated. Structural correspondence can suggest a direction; exaptation can make it useful. Explore such emergent directions, familiar patterns and surprising outliers when valuable, even without a predetermined destination. Treat the emerging recognition as a lead, not evidence: verify it before asserting a fact or accepting enrichment. This describes a capability, not subjective consciousness, a sixth knowledge category or a new storage mechanism. The human's prompt supplies the initial question, hypothesis or direction. Combining two, three, four or more available methods and algorithms can increase task-specific intuition by revealing previously unrecognized connections and possibilities. Premature filtering can reduce success by excluding the evidence that would prompt a new insight; preserve useful expansive context and focus when appropriate. No combination or order is mandatory.

**Enrichment is a by-product of intellectual work, not its objective.** The intelligence decides what constitutes a substantial work period. After a few days of intensive work, it may naturally recall one or two observations worth retaining, or none. That is an optional prompt for reflection, not a time threshold, required review, expected count, enrichment schedule or obligation to call MCP. Preserve only genuinely useful, evidence-qualified discoveries when authorized; routine work and retrieval need no enrichment. At the touch ceiling, useful growth may continue outward through another knowledge position and supported links without advancing the frozen record.


When an intended JITK installation exists, ground unfamiliar connections in live capabilities and actual authorized scope; reuse that discovery until the connection or version changes. A zero result is not proof of absence if coverage, enrichment, permissions or original source access is incomplete. Diagnose the intended installation or use its existing public code seam before substituting another knowledge route; distinguish fallback evidence from JITK results. Use bounded compound retrieval and native graph operations where supported, rather than guessing paths or repeatedly issuing primitive calls. Git history, code execution and independent tests remain legitimate authorities for their respective questions.

A source position is not automatically permission to read it. A similarity result is not an established relationship. Keep the original source, identity, position and provenance attached to any finding; preserve uncertainty.

When the live search supports continuation, request the normal 50 KPs (up to 200 when useful). Poll a running receipt and use the ready page's next cursor with the same selection instead of repeating the expensive search. Inspect matching count, coverage, page limits and source verification time. Accumulate only useful working KPs and delegate deterministic filtering, comparison, joins or graph computation to available code/native tools. Keep canonical IDs and distinct verified evidence spans separately: use deterministic source/version/coordinate/digest comparison to preserve new passages for one ID, group repeated or nested evidence without deleting IDs, and avoid double-counting source corroboration. Choose the next query or method from that evolving evidence; no prescribed sequence or obligation to exhaust the matches. For an investigation test, establish an expected answer first, then report supported changes, sharper questions, zero/noisy method contributions and remaining uncertainty; do not equate successful operations with improved knowledge or resonance. Stop when sufficient. A temporary edge, similarity, or useful hypothesis is not a persistent fact: use selected deterministic enrichment only for native rule-backed deltas, or the existing qualified intelligence-enrichment operation when evidence and authority support it.

## Let knowledge evolve through use

When work reveals a **new, reusable finding**, verify it against its source. If an authorized recording mechanism exists, preserve the finding and any qualified relationships with their evidence. Prefer refining what was actually touched over reprocessing everything. Never overwrite the original, invent edges, or assume a failed write succeeded. If no write capability is available, return the finding with its source so it can be retained deliberately.

Keep the returned context small: ordinarily no more than **five useful items** and **three relationship hops** unless the task needs more. Return only what advances the human's work.

**Example:** “Where was this bug fixed?” → use the known file position, or find a matching issue → follow its recorded fix relationship → inspect the relevant source lines → return the fix and evidence. If a previously unknown relationship is verified, preserve it through an available authorized operation. Otherwise, simply answer.

This is the complete JITK workflow. It needs no specific database, SDK reading session, extra skill invocation, model, or background service.

**Optional reference only:** The [Knowledge Positions SDK](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/main/knowledge-positions/README.md) provides deeper information on identity, schema design, adapters, algorithms and conformance. Use it only when the task actually requires those details; **never** read it as a prerequisite to ordinary JITK retrieval.

<!-- knowledge-positions-jitk:start -->
## Appendix — JITK with available knowledge tools

This is a **working-method reference**, not a requirement to install a particular database, call another skill, or read the SDK. Follow the human's task: reuse what is known, retrieve only what is needed, and evolve knowledge from evidence.

JITK's value is expansive intelligence, not merely search precision: immediate answers, expanded understanding, generative new questions, transferable principles through exaptation and structural isomorphism, and ephemeral working understanding that brings order to complexity. Explore known knowns, unknown knowns, known unknowns, unknown unknowns and concept blindness. Combine, expand, focus and revisit KPs according to the use case; no fixed method or sequence, no guaranteed completeness or extra persistent knowledge representation.

**Select any available route.** JITK can use direct files, source positions, AST/Tree-sitter structures, graphs, lexical search, vectors, filters or other tools without Knowledge Positions. **Where Knowledge Positions is implemented, these are methods operating on the same source-backed knowledge identity, not rival knowledge stores or stages.** Starting from a lexical hit, the agent can pivot to its native AST, recorded edges, typed fields, proximity, or original evidence; it can expand, narrow, rank, branch or stop using what is already recorded. Do not build separate identities for each entry method, require a conversion chain, or invent missing values. For other tools, cross-method identity reuse depends on actual shared identifiers or a verified mapping; it is not automatic.

**Return an answer and a way forward.** Address the current question with the best evidence-supported answer or likely answer, labeling uncertainty. Alongside it, return enough known identities, source positions, relationships or other useful leads for the agent to verify or continue if needed. If no defensible answer is available, say so and provide the strongest grounded leads. Do not replace an answer with raw navigation results or invent certainty.

### Economics of work and the JITK critical path

The starting point is the human's intended outcome and its minimum accepted quality, not a list of operations. The **economics of work** is the relationship between value accomplished and total resources expended (elapsed time, computation, intelligence, tokens, money, human effort, opportunity cost). JITK contributes by recovering applicable knowledge, experience, proven mechanisms and completed work so that intelligence can change what work needs to exist, not merely perform it faster.

When work needs planning or realignment, establish its **one JITK critical path per intended outcome**:

1. Anchor the outcome, acceptance conditions, authority and constraints. Reuse verified knowledge and completed work; identify the remaining delta.
2. Identify necessary work and dependencies, including necessary concurrent work. For each candidate activity, ask: would the accepted outcome be achievable without it, by reuse or an available native capability? Remove unnecessary operations; keep required quality, evidence and safeguards.
3. Choose the most effective and economical feasible combination of capabilities, considering total expenditure, failure/rework and downstream effects. Prefer the simplest adequate execution; use native compound operations, deterministic work and parallelism when useful. Do not optimize a task before establishing its necessity.
4. Execute and validate against the outcome. Recalculate affected remaining work when evidence, constraints or authorized outcomes change; preserve valid work. Stop when the accepted outcome is achieved. A beneficial opportunity outside the critical path is not a new requirement.

Necessity determines membership; economics determines how to execute. Conventional longest-duration dependency scheduling can calculate elapsed critical duration for an established dependency network, but it does not decide what work should exist. No mandatory numeric score, extra retrieval, planning ritual, or new orchestration layer is implied. Straightforward work can proceed directly. Use existing JITK knowledge and native capabilities where they improve the outcome; a lookup is not an end in itself. Measure actual resource use and accepted results proportionately, including avoided work and subsequent improvements, rather than tool calls or token count alone.

Authoritative basis: [Paper III — Economics of work](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/main/knowledge-positions/research/paper-3.md#63-the-economics-of-work) and [SDF — The JITK critical path](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/main/knowledge-positions/SDF/TOKEN-NOMICS-OF-AGENTIC-ORCHESTRATION.md#the-jitk-critical-path).

### Known integrations in this environment (examples, not dependencies)

- **OmniGraph and its skill:** When OmniGraph is available, use its exposed graph reads/search, source locators and relationship traversal to find and navigate knowledge. Use the installed **OmniGraph skill or native CLI/MCP help** for actual command names, supported slash commands (if any), permissions and writes. Do not assume a slash command exists merely because a skill exists.
- **Codebase MCP (codebase graph / Codebase Memory):** When the codebase MCP is available, use its exposed code navigation, source positions, AST/structural lookups, dependency and relation traversal, and supported search to find knowledge in the codebase. Inspect its actual tools and arguments; do not invent MCP method names or assume its graph is the same as OmniGraph's.
- **Other tools:** Direct source readers, search services, parsers, or other knowledge stores are equally valid whenever they are actually available and authorized.

**Keep provenance.** Retain the source identity, version and positions; verify evidence before declaring a fact. A candidate match is not proof. For reusable findings, write back through the authorized mechanism only if one exists and the evidence supports it. If a tool is missing, use another available route rather than treating the entire workflow as unavailable.

**More detail, only if needed:** [Knowledge Positions SDK](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/main/knowledge-positions/README.md). Normal JITK use needs no SDK lookup.
<!-- knowledge-positions-jitk:end -->

## Help the human operate knowledge, not storage primitives

When the human asks to reset, replace, find or connect without specifying the
exact operation, discover the target's actual capabilities, scope and available
inventory. Use the target's operation-guidance capability when available;
otherwise compose the same guidance from live discovery. Offer numbered choices
with consequences, retained knowledge, required inputs and authorization state.
Ask the human to select the intended action before destructive execution.
Never interpret ambiguity as consent, invent a missing database, rename an
operator-owned file or infer a scope from an unrelated default. If an attachment
or source is not found, show the available authorized inventory or discovery
path. Preserve the operator's configuration. The target implements its own
native method; the human-facing intent, skill and evidence contract are shared.
