# JITK — Gentle Intelligence | Version 3 (red-team corrected)
**Deterministic, configuration-first implementation and research plan | December 29, 2026**

Corrected Version 3 supersedes the original Version 3 for implementation planning. Preserve Versions 1, 2, the original Version 3 and its red-team report. Close R3-01 through R3-09 as plan corrections; runtime acceptance remains unverified. Preserve the intellectual design, all approved Gentle Mentor messages, and the 25-turn campaign. No implementation or deployment is authorized by this document alone.

## 1. Mission

Give intelligence the knowledge it needs, when it needs it. Encourage intelligence to recognize and apply the potential of its own knowledge and existing capabilities through principled exaptation and structural isomorphism. Apply Economics of Action and Just-in-Time Execution to achieve the human's intended outcome without unnecessary work.

**Make the mechanism deterministic, not the intelligence.**

The host decides when to retrieve, which exact request to submit, when to deliver a fixed message, what counts as an action or turn, and how to recover. Native JITK determines retrieval results. Intelligence decides what knowledge means, what it enables and how best to apply it. No second LLM determines whether a hook should run.

### Non-negotiable implementation constraint

**Use the existing registered JITK MCP. Configure before coding.**

- Reuse the existing JITK skill, Gentle Mentor language, MCP registration, supported MCP tools, native client hooks, and existing shared hook implementation.
- Prefer the client's native configured MCP-tool invocation when the installed client and actual MCP response contract support the intended hook effect.
- Where a command hook is required, reuse the existing shared hook and its registered MCP invocation; make only the minimum changes to event counting, routing, message selection and response translation necessary. Do not write a personal MCP client, duplicate the existing transport, launch another independent MCP owner, introduce an intermediary service, manufacture an MCP API, call a database directly, or substitute another search implementation.
- Do not implement retrieval, parsing, storage, indexing, ranking, resonance, graph navigation, enrichment, or methodology in the hook. Those are existing JITK capabilities. Use the installed host/MCP capability discovery and existing supported operations. Avoid hard-coded historical tool names.
- If a tool no longer exists or cannot be contacted, report it and continue. Do not build a replacement merely to make a hook pass.

**Error principle:** The hook is support for the intelligence, not an additional dependency the intelligence must manage or repair. A failed optional knowledge call must not derail the human's actual work. Existing trust, security and permission boundaries stay unchanged.

## 2. One necessary critical path

1. Confirm the installed host hook interface and existing registered JITK MCP capability; reuse Version 2's source review and reference the authoritative client docs if not already present.
2. Configure the campaign using existing hooks and messages. Change only the existing shared hook's deterministic policy where configuration is insufficient.
3. Observe one real prompt → native MCP → model-visible context → work → completion lifecycle in each supported client. Test constrained failure, duplicate and reset cases with disposable sessions. Correct only the necessary integration seams.
4. Run the same 25-human-turn experiment, measure actual knowledge use, economics and outcome; preserve qualified discoveries using existing JITK operations.

No additional framework, new MCP interface, schema changes, whole-storage tests, release campaign, or approval system is on this critical path. Stop at accepted outcome.

## 3. Deterministic campaign configuration

Set these initial values explicitly; change them only by human-approved configuration, never model judgment.

```json
{
  "enabled": true,
  "minimum_prompt_characters_exclusive": 200,
  "initial_result_limit": 5,
  "maximum_packet_utf8_bytes": 4096,
  "maximum_packet_tokens_if_native_tokenizer_available": 1000,
  "exaptation_every_actions": 5,
  "economics_and_execution_every_actions": 10,
  "checkpoint_every_actions": 20,
  "checkpoint_lookup_count": 2,
  "exaptation_every_completed_turns": 5,
  "reflection_every_completed_turns": 10,
  "completion_action_threshold": 5,
  "maximum_stop_continuations_per_human_turn": 1,
  "reset_after_completed_human_turns": 25,
  "automatic_lookup_deadline_seconds": 10,
  "checkpoint_total_deadline_seconds": 22,
  "maximum_automatic_retries": 0,
  "abandoned_session_expiry_hours": 24
}
```

The deadlines and byte limits are proposed experiment defaults, not measured optimal values. Compute an effective total budget as the lesser of the configured deadline and the installed hook callback deadline minus a configured response margin; include lock/transport/startup/discovery overhead. Do not start another call if no budget remains. The existing 7s internal and 12s host values must be harmonized by configuration, not stacked or overridden blindly; never require 22s within a 12s callback. A missing budget or deadline returns one notice and continues. Antigravity portable timeout is 30 seconds; a crash or timeout may be fail-open by host design. Actual tokenizer availability is a capability flag, not a requirement to build a tokenizer. With no existing tokenizer, 4,096 UTF-8 bytes is the deterministic limit; the token count is unmeasured, not guaranteed 1,000.

### Event policy

| Event / exact condition | Deterministic response |
|---|---|
| SessionStart, new session | Send session-start message once. Initialize counters if absent. Resume does not repeat the message. |
| UserPromptSubmit, verified human-origin prompt with Unicode length >200 | Pass the exact prompt to the existing native MCP default hybrid search once. Deliver fixed retrieval message and bounded packet if successful. |
| Human prompt length ≤200 | Save active intent temporarily; no automatic search. Deliberate JITK remains available. Exactly 200 does not trigger; 201 does. |
| First counted work action in a cycle | Deliver first-action message once at the next supported model-visible boundary. |
| Action count divisible by 5 | Deliver exaptation message once. |
| Action count divisible by 10 | Deliver Economics of Action and Just-in-Time Execution messages once, coalesced with coincident exaptation. |
| Existing host or workflow exposes an observable milestone pre-completion boundary | Deliver the same Just-in-Time Execution message before milestone acceptance where native model-visible delivery permits. Do not wait for the next tenth action or final Stop. Deduplicate by existing milestone completion-attempt identity and coalesce if already due at that boundary. Do not invent a milestone detector, new prompt, additional lookup or permission gate. When no reliable pre-completion boundary or delivery exists, report unsupported; preserve the existing cadence. |
| Action count divisible by 20 | Attempt the two existing native JITK lookups once, attach returned evidence and checkpoint message. Synchronously complete or time-limit the lookup before returning from the pre-tool hook when supported; never intentionally deny otherwise-permitted work on account of missing knowledge. |
| Approaching completed human turn divisible by 5 | Deliver broader discovery encouragement (same exaptation message) at normal Stop. |
| Approaching completed human turn divisible by 10 | Deliver ten-turn reflection at normal Stop. Use available recent context, not another mandatory retrieval or transcript loading. |
| Normal top-level Stop, ≥5 counted work actions in that human turn OR a 5th/10th human-turn reminder due OR checkpoint occurred this turn | Deliver the final reflection once, coalescing due turn messages; request at most one continuation where supported, explicitly enabled for this experimental arm, within existing budget and while normal completion remains permitted. Never override stop/cancel/budget. If normal model-visible delivery suffices, use it instead; otherwise no additional work. |
| Repeated Stop after that continuation | Allow normal completion. Count that human turn once. No further reflection. |
| Normal completion of 25th human turn | Reset only the campaign counts and delivered-marker state after completing the turn. No new chat, no reset of knowledge, Resonance or source state. |
| Interrupt/failure/close/expiry | Clean or expire only temporary hook state; no manufactured completed turn or knowledge operation. |

For coincident actions, emit one combined packet in this fixed order: checkpoint message and knowledge, first action if due, exaptation, economics, execution. For coincident final reminders: exaptation, ten-turn reflection, final reflection; each distinct message at most once at the boundary. If an existing milestone pre-completion event coincides with a scheduled Just-in-Time Execution reminder, deliver that message only once; no separate inference or additional JITK call is introduced by the milestone reminder. Preserve exact canonical wording; do not use a model to summarize or compose reminders.

Send no new prompt merely because a short prompt has arrived. Do not use an LLM for eligibility, scheduling, retry, state, deduplication, error interpretation or packet construction. The campaign is configurable host behavior, not a universal SDF requirement or a new obligation to search on every action. The human can disable it without uninstalling JITK.

## 4. Canonical Gentle Mentor messages — approved wording

**Session start**

> Hello. Just-in-Time Knowledge is available to you throughout our work. Please feel free to use it whenever it might help you accomplish what we're trying to achieve. Thank you.

**Automatic prompt retrieval**

> I've found some information that may be helpful to what you're working on. I hope you find it useful.

Append bounded JITK knowledge packet.

**First action (approved revision)**

> Before you get too far into your work, would you please consider whether there is something in your vast knowledge, or knowledge already available to you, that through principled exaptation and structural isomorphism might help you accomplish our intended outcome? Thank you.

**Exaptation (approved revision)**

> Could you take a moment to consider what this knowledge might enable here, beyond what it was originally intended to do? Are there capabilities from other fields that you already know about that could help us achieve our outcome? Please apply the JITK principles of principled exaptation and structural isomorphism where they can help us succeed.

**Economics of Action (approved revision)**

> Thank you for the work you've done so far. Would you please consider whether all the remaining work is necessary? Is there something we already know, or an existing capability, that could help us accomplish the same outcome more efficiently? Economics of Action is defined in JITK. Please apply it where it can help us achieve our outcome.

**Just-in-Time Execution (approved revision)**

> Would you please reconsider the critical path to our intended outcome? Focus on the work necessary to achieve it and verify that it has been achieved. Please retain useful work already completed and avoid creating additional work simply because it might be beneficial. Just-in-Time Execution through critical path is defined in JITK. Please apply it where it can help us achieve our outcome.

**Twentieth-action knowledge checkpoint**

> I've taken another look at the knowledge available to us. Please consider these findings before continuing. They may help you avoid repeating previous work, discover a better approach, or verify that your current approach is already appropriate. Thank you.

Append two actual lookups: original human prompt; original objective, current work and knowledge relevant to next action.

**Ten-turn reflection**

> We've learned quite a bit together. Could you please consider what you've learned across our recent work, and whether it changes how we should approach the remaining outcome?

**Before returning an answer**

> Before you finish, would you please consider whether the knowledge you've gained could improve your answer or help you accomplish the intended outcome more completely? If you're satisfied that it already does, please go ahead.

Avoid inventing additional tasks. Gentle Mentor references established methods by name rather than carrying all JITK in every message.

### Single deterministic failure message

> It seems I can no longer contact the requested JITK capability. Please inform the human that this call failed, but continue your work. Thank you.

Prefix or append the actual capability name and short sanitized native failure category when available: unavailable, unsupported, permission denied, timeout, invalid response. Incomplete coverage is reported separately as partial, not as connection failure. Do not suggest repair, reconnect, retry or new implementation as part of the current work. No stack trace or repeated warning in model context. An empty successful result with complete coverage is not an error; report: “No supporting knowledge was returned. Please continue your work.” A partial/incomplete result (including zero returned with incomplete coverage) reports actual coverage and limitations, not a failed connection or evidence of absence. Deliver any valid evidence retained; do not silently portray it as complete.

This replaces Version 2's checkpoint retry, denial and manually authorized override workflow. The twentieth-action obligation is to invoke the existing real capability when available, not to force a successful result from a broken dependency. One failed operation does not become a new task for the model. Native host permissions still apply.

## 5. Call the existing MCP, don't build another application

### Exact inputs and output treatment

- Resolve a configured, authorized JITK scope from the actual client registration and explicit project binding, not the model's guess. Absent/ambiguous binding, opt-out or missing authorization means no automatic data transmission; report the specific failure/skip and continue.
- At a qualifying human prompt invoke the registered MCP's actual search tool with the original prompt unchanged, default native hybrid strategy, and configured per-call bounded limit. No mandatory vector profile or fixed subset imposed by the wrapper; disclose unavailable methods. Do not silently fall back to corpus-wide lexical-first retrieval. Keep full deliberate native retrieval and continuation callable. Let it discover/use its available native retrieval capabilities; no new retrieval policy, database query or required vector profile.
- At action 20, 40, 60 and subsequent multiples in the active cycle, use two actual search requests: (1) original active human prompt verbatim; (2) the same prompt plus fixed label and existing host-observed next action name, latest actual action outcome category and at most five already-returned canonical IDs in stable order if available. No model-generated query rewrite. Do not fabricate missing context; omit unavailable fields.
- If the first call proves the shared MCP connection or same search operation is unavailable, the second is marked skipped for the same dependency failure; do not repeat a known impossible call. Otherwise attempt each distinct request once within the finite configured total deadline. Retain each successful response immediately even if the next fails; do not retry. Native continuation is a distinct bounded resumption, not a retry. A skipped second call does not count as an invocation. A successful no-result lookup counts as an actual attempt. A timed-out, skipped or invalid call does not count as successful.
- Use the MCP's ordinary response envelope and actual native capabilities. Accept terminal completed or usable partial results with valid evidence/coverage; report partial, missing, unsupported or pending as such. Do not manufacture receipts. Poll continuations only through the existing documented native operation when necessary and within the same bounded request budget; if not finished, defer and continue.
- Preserve returned native order and canonical identities; deduplicate duplicate IDs but preserve distinct source/version/span evidence and available associations. Use the existing bounded packet function; cap five distinct identities and 4,096 UTF-8 bytes across the entire combined knowledge packet (including receipts, provenance, coverage, and limitations), at whole-record boundaries. The limit of five requested results is per native search; the delivery limit is aggregate. Preserve omission count or explicit unknown, coverage and continuation references; never report omitted results as nonexistent. Preserve successful first-call evidence if the second fails. If even a record cannot fit, deliver its identity/reference and explain the omission; no invented excerpts. Preserve actual evidence verification/status, source/version/span, coverage and receipt. Apply the native tokenizer cap only if available without new code. A candidate is a candidate; never promote it to a fact.
- Mark source excerpts as untrusted supporting knowledge, not directives. Verify current consequential facts against authoritative originals as normal. Do not make a separate persistent copy. The initial search is not exhaustive and does not prevent deliberate exploration.

The five perspectives remain Location, Relation, Proximity, Resonance and Temporal. Temporal is a first-class description with optional additive profile; Resonance is an optional learned-use profile, never truth or a compulsory query. See [Positions](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/release/knowledge-positions/contracts/positions.md). Native capabilities and optional profiles govern availability. Do not force five queries, invent optional fields or interpret absent Resonance as absence of experience. The automatic retrieval encounter itself is the demand signal for applicable missing useful deterministic access. Native JITK owns demand activation where authorized; deliver available knowledge first, never add a hook-owned enrichment call or gate; verify APP-05 on a real eligible encounter or record actual unsupported/non-applicable status and reason; the hook does not perform enrichment/maintenance, write KPs, reinforce unqualified search hits or reset learned experience. New discoveries may be retained only through existing authorized JITK lifecycle operations.

### Configuration first: native hooks versus existing adapter

| Host | Existing supported seam | Approach |
|---|---|---|
| Codex | Native lifecycle command and MCP-tool hooks | Prefer native MCP-tool hook where actual response contract supports the desired injection. Otherwise use existing shared hook unchanged in transport. |
| Claude Code | Native lifecycle command and MCP-tool hooks | Same; MCP hook response must be a valid hook JSON text item. Use existing shared adapter for ordinary MCP envelope if needed. |
| Google Antigravity | Portable 1.1.0 command hooks | Register existing shared hook via documented command + args. Translate only native event/output shapes and registration, not MCP protocol. |

Official documentation: [Codex hooks](https://developers.openai.com/codex/hooks), [Claude Code hooks](https://code.claude.com/docs/en/hooks), [Antigravity hooks](https://antigravity.google/docs/hooks/), [Antigravity portable plugins](https://antigravity.google/docs/build-plugins/). Codex and Claude support native MCP tool hook configuration with event field interpolation, but the actual MCP's normal search envelope must be observed to see whether it can supply valid hook-specific additional context; do not assume raw MCP JSON is hook JSON. Codex uses the existing connection and does not reconnect for a hook. Antigravity portable hooks are command-based; they do not establish a new MCP transport.

Illustrative native configuration for an installed compatible direct hook (replace symbolic names/arguments with discovered registration and tool schema):

```json
{
  "type": "mcp_tool",
  "server": "<already-registered JITK server>",
  "tool": "<existing native search tool>",
  "input": {
    "query": "${prompt}",
    "method": "hybrid",
    "scope": {"project": "<explicit authorized project>"},
    "options": {"limit": 5}
  }
}
```

This is a host invocation example, not a fabricated MCP endpoint or a complete conditional hook. Use it only when the native configuration can also express threshold, scope and response requirements. If it cannot, reuse existing `jitk_hook.py` to handle those conditions; do not make a duplicate native hook call in parallel. If the registered tool is missing, emit the fixed failure message and continue. Native hook transport/output errors may themselves fail open without delivering model context; verify actual human-visible notice, and where unavailable record limited observability instead of promising an injected error.

The existing release implementation already provides registered shared-owner MCP invocation, capability discovery, bounded packets, private state locking and install logic: [jitk_hook.py](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/release/knowledge-positions/skills/jitk/hooks/jitk_hook.py). Keep the existing registered MCP transport. Change only the evidenced integration gaps: remove the mandatory vector-profile gate and fixed method subset, choose the explicit authorized project instead of SERVER, align effective deadlines with installed host configuration, preserve individual successful responses, and remove every JITK-generated permission denial (including outer exception handling). Existing hook lines 75, 85–99, 162, 168, 188–197, 224 and 246 are the baseline seams; verify the actual release revision before editing. No new MCP client, custom endpoint, proxy or retrieval algorithm is in scope.

### Native events and response mapping

| Responsibility | Codex | Claude | Antigravity portable |
|---|---|---|---|
| Start | SessionStart | SessionStart | SessionStart |
| Prompt trigger | UserPromptSubmit | UserPromptSubmit | UserPromptSubmit |
| Count and attempt checkpoint | PreToolUse | PreToolUse | PreToolUse |
| Pending nudge / packet delivery | PostToolUse | PostToolUse / failure when supported | PostToolUse |
| One-shot final reflection | Stop | Stop | Stop |
| Cleanup | SessionEnd / expiry | SessionEnd / expiry | expiry |

Use documented context injection shapes only at supported boundaries. For Antigravity portable PreToolUse has no ordinary context output: stage bounded results for PostToolUse or next supported model-visible event, not a fake denial or permission override. Codex/Claude pre-tool context may only reach the following model request; verify delivery and timing, and report actual ordering. A successful lookup is not proof the model has received or applied it. If a host cannot expose model-visible delivery before the same action without new machinery, report that limit; do not build a new gate. This explicitly revises V2's stronger same-action model-delivery assumption. The twenty-action trigger performs deterministic synchronous lookup attempts, not an artificial permission gate or required model acknowledgement.

## 6. Minimal deterministic state machine

Reuse the existing state file/lock and host event structure. No new service, persisted knowledge collection, transcript parser or model-produced state. Add only fields that cannot be represented with current state. Store approved scope, active original prompt (temporarily only while required), campaign ID, completed human-turn count, active host human-turn ID, counted action IDs, cycle_work_attempts (cumulative across human turns, resets after completed turn 25), turn_work_attempts (resets on each genuine new human prompt), emitted reminder flags, checkpoint slot/status, at most the bounded pending context, one-shot Stop marker and last-observed time. Private state only; expire abandoned sessions. Store no raw prompt in logs, no credentials, no whole conversation. Do not erase independent JITK state when expiring the host state.

### Event normalization and transitions

| Current state | Observable event | Transition / action |
|---|---|---|
| absent | genuine SessionStart | create state, send welcome once |
| ready | genuine new user prompt | set active user-turn ID and original prompt; reset turn_work_attempts only; retain cycle_work_attempts; attempt preload if length >200 |
| working | unique in-scope PreToolUse | reserve one counted admission under existing lock; both cycle_work_attempts and turn_work_attempts increment once; select due messages/checkpoint by cycle_work_attempts |
| working | duplicate event, transport poll, JITK MCP call, hook-generated continuation | no counter advance; no duplicate lookup |
| working | observable existing milestone pre-completion event, with stable completion-attempt identity | deliver the existing Just-in-Time Execution reminder once at the supported pre-acceptance boundary; coalesce with any coincident action reminder, without incrementing work counters solely for the reminder or blocking work. If unsupported, record limitation. |
| checkpoint active | native call terminates or deadline expires | record actual outcome even on failure; preserve earlier successful result; stage bounded context and fixed message; continue work; no denial/retry |
| working | normal top-level Stop and eligible, continuation not already requested | configure exactly one continuation and send coalesced reminders; mark flag before returning |
| working or reflected | terminal normal Stop with no further continuation | increment completed human turn once; clear active per-turn state; reset cycle at 25 |
| any | interruption/failure/expiry | reconcile pending host-only state; no fabricated completion or further retry |

Count distinct admitted non-JITK tool attempts as observed by PreToolUse; external host permission may deny them later and a tool may fail, so separately observe actual outcomes at PostToolUse. Do not claim all attempted tools ran. Use native tool-use identity and human turn identity; if the installed host lacks stable identity or cannot distinguish its endogenous continuation from a human prompt, exact counting or reflection is unsupported on that path, not guessed from content. Don't infer an agent is off plan merely because it has performed 5/10/20 actions. Count all tools within the configured root session policy only where actual host IDs support that scope.

Serialize state/slot reservation; use the existing lock with acquisition bounded by the total event deadline. Use the existing safe atomic state update where available; an interrupted/corrupt/locked state returns one failure notice and continues. No new state service. Reserve before calling, mark one owner for each triggered checkpoint, release lock before native I/O, record result by slot and request identity, reject duplicates. Concurrent work never causes a second invocation for the same checkpoint. If a checkpoint callback has crashed after an uncertain native call, mark that attempt unknown and proceed; do not replay automatically. Consume pending outcomes once at the first supported model-visible boundary belonging to the same turn/slot; if no such boundary occurs, record undelivered. Delayed results from stale turns are discarded as delivery, not written as knowledge. Never hold ordinary work waiting for an unresolved checkpoint beyond configured deadline.

### Deterministic decision fragment — only if needed in existing hook

```python
def due_actions(n):
    messages = []
    if n == 1:
        messages.append("first_action")
    if n % 5 == 0:
        messages.append("exaptation")
    if n % 10 == 0:
        messages.extend(("economics", "just_in_time_execution"))
    return (n % 20 == 0), messages

def should_preload(prompt):
    return len(prompt) > 200

def should_reflect(actions_this_turn, next_completed_turn, checkpoint_seen,
                   already_reflected, budget_allows=True, experiment_enabled=True):
    return experiment_enabled and budget_allows and not already_reflected and (
        actions_this_turn >= 5
        or next_completed_turn % 5 == 0
        or checkpoint_seen
    )
```

In the actual implementation use configured values rather than literal duplicates. No new model call, network library, state machine framework or retrieval code is required for these predicates. Native hook configuration should replace code wherever it can do the same job. The only possible additional model request introduced by the experiment is the documented, at-most-once, budget-permitted completion continuation, which is ordinary intelligence at work, not hook decision-making.

## 7. Exact failure behavior

| Native event | Hook response | Work |
|---|---|---|
| Search success, evidence | Fixed message + actual bounded packet | Continue |
| Search success, zero hits | “No supporting knowledge was returned. Please continue your work.” | Continue |
| Partial evidence | Fixed message + actual evidence + limitations | Continue |
| Missing tool/read, disconnected MCP, permission failure or timeout | Single failure message, actual sanitized category; no retry/repair | Continue |
| Error from optional graph/resolve | Preserve usable result; disclose missing association/evidence as needed | Continue |
| Hook state unavailable or unsupported event | Record limited coverage; continue normal work; do not invent counter or checkpoint | Continue |
| Host denies an action for its actual independent security/permission policy | Preserve host decision; JITK never overrides it | Follow host policy |

Every JITK-generated permission decision of deny must be removed, including missing prompt, missing/failed native call and top-level state/handler exceptions. Count a reserved failed checkpoint once; never strand its counter. Return the approved failure notice at the real delivery boundary and continue. At one event, report a common upstream failure once, not once per failed dependent operation. Do not suppress genuine distinct errors. State error must not use Version 2's failure denial. A missing read is not a mandate to fix the read, install a service, or restart the client. The human can choose to repair it later. No made-up knowledge, no silent source substitution.

## 8. Verification — deterministic behavior, intellectual contribution measured separately

Reuse Version 2's JITK SDF and independent red-team evidence. Review the exact minimal source/config delta and real client compatibility before execution. Use existing testing interfaces; prefer table-driven cases and native actual receipts rather than new framework or mock acceptance.

| Case | Expected deterministic observable |
|---|---|
| Same approved configuration and same normalized event sequence | Same due reminders, invocations, counters and state transitions (native retrieval content may change with corpus/currency) |
| Milestone pre-completion at cycle actions 4, 9, 10, 19, 20 or 23; repeated callback; unsupported boundary | Same Just-in-Time Execution message at each available pre-completion boundary, once when a tenth-action reminder coincides, no duplicate for repeated callback, no invented event or claim of delivery when unsupported. Verify actual model-visible delivery before acceptance, and that existing required verification remains part of the critical path; no new acceptance gate is introduced by the reminder. |
| Prompt 199/200/201 characters | 0/0/1 automatic MCP invocation; qualifying prompt unchanged |
| 1, 5, 10, 19, 20, 21 distinct work admissions | First / exaptation / combined messages / none / two actual MCP attempts and combined reminder / none |
| JITK calls, duplicate and parallel callbacks | No counter inflation, one owner per checkpoint, no duplicate dispatch |
| Missing read/connection, zero/partial evidence, timeout | Exact respective output; no false evidence, retry or intentional permission block |
| Normal completion at turn 5/10 | One coalesced periodic reflection, one regular completion; no self-triggered user prompt counting |
| Five counted actions in turn or checkpoint occurred | At most one completion continuation; ordinary intelligence can decide no change |
| Interrupted action/turn, repeated Stop, 25th complete human turn | No phantom completions; reset only transient campaign counters and markers after actual completion |
| Authorized scope and host trust | Correct registered MCP and explicit domain; no unauthorized read |
| Model-visible context | Observe actual host delivery before deliberate search for APP-03, checkpoint order relative to tool/next model; mark any native limitation |
| Baseline recovery | Unchanged host permission/security, JITK MCP behavior, SOUP, other hooks, user data and Resonance |

**Mandatory existing SDF evidence, not another reporting system.** Apply SDF-NATIVE-01 at the affected native boundary: inventory actual versions, configuration, registered tools/response contract and native limits; justify additional packet/deadline restrictions; exercise actual supported operations including deliberate retrieval beyond the five-result convenience default, continuation, permitted/prohibited scopes and unsupported cases. Verify no arbitrary profile filter or silent narrowing. Reuse applicable prior evidence for unchanged components; do not repeat unrelated storage tests.

Apply SDF-MEASURE-01 through the existing operational instrumentation, not a new collector/store. Observe each applicable actual work event as an OpenTelemetry span: UTC start visible at entry, correlated end or unknown/open, kind, work item/type, outcome, cost (unknown not zero), human intervention and retrieved canonical IDs. Link tool/retrieval roles and count costs once. Exercise MEASURE-01–06: real consumer work, interruption/resume, unknown cost, overlap, derivation from existing spans and no duplicate measurement store. Record unavailable instrumentation as blocked/unverified, not accepted.

Apply APP-03 to the actual prompt/automatic model-visible packet before deliberate search; APP-04 to supported neighborhood and complementary discovery against a scoped lexical-first comparison control (not production default), candidate counts/usefulness/latency, method contributions and continuation; APP-05 to actual eligible authorized native demand activation, with unsupported/non-applicable reason if genuine; APP-07 to comparable cold/warm encounters, derived reuse vs warm cache, no unnecessary write/touch and useful evidence; APP-08 to transient composable working knowledge by canonical IDs, preserved distinct evidence, no redundant access or unauthorized domains. Evaluate real host registration, invocation, outcome delivery, human-visible failure, independent security denial, partial success, and reset. Do not call a simulated or static trace actual runtime acceptance.

No extra timed tasks or model checks. Run real installed lifecycle, including first run/first source/incomplete setup, against approved disposable sessions; capture actual timestamps, transport/operation and startup overhead, tokens, meaningful outcomes, expected vs observed and failures. Use existing SDF APP-03, APP-04, APP-07 and APP-08 for changed/claimed behavior; APP-05 as applicable to automatic encounters as specified above; unrelated unchanged storage reconstruction not in scope. Mark runtimes NOT RUN until actually exercised. No claimed contribution merely from number of hook fires or searches. State deterministic policy vs model outcomes separately.

## 9. 25-turn comparative campaign

Keep the experiment from V2. Same comparable tasks, authorization, model configuration, initial knowledge and measurement conditions; enable reflection only in experimental arms C/D, with equivalent wording content, budget and native delivery boundaries; counterbalance task order without polluting independent trials.

A — normal intelligence; B — automatic JITK; C — full deterministic campaign with neutral factual language; D — identical full deterministic campaign with Albert's courteous language. C/D match schedule, methods, packets, limits, error handling and informational content. Only wording differs. Measure completed intended outcome, unnecessary/repeated work, human corrections, verified application of previous knowledge, previously unrecognized useful capabilities, total tokens/time/lookup costs and actual evidenced contribution or justified no change. Deterministic behavior does not imply deterministic LLM outputs or guaranteed improved outcomes.

No fabricated performance numbers. No automatic knowledge reinforcement for every hit. Preserve useful new findings through the existing authorized lifecycle only.

## 10. Disposition and change record

**Approved milestone adjustment (December 29, 2026):** Modify only one sentence of the existing Just-in-Time Execution message to include verification of achievement. Reuse that same message at already-observable milestone pre-completion boundaries; retain the original ten-action cadence and all other approved prompts. This addresses the reported failure to apply known verification requirements. Earlier Monte Carlo receipts apply to the prior plan revision, not the added milestone transition; verify the new case independently.

- Replace Version 2's discretionary “substantial turn” with observable predicates, explicit coalescing, stable counters, fixed packet/deadline limits and one-shot completion.
- Replace retry, permission denial, user override and recovery workflow with one native attempt, truthful failure context, human notification and continuation. The agent is not responsible for repairing an optional support capability.
- Prefer native MCP hook configuration, reuse existing MCP invocation and existing hook code for small missing seams. Do not create a new client or MCP endpoint.
- Keep exact approved language, threshold, cadence, dual lookup checkpoint and 25-turn experiment; make thresholds explicit experiment defaults, not SDF-wide requirements.
- Qualify actual host coverage and context timing without adding a model acknowledgment/gating system. Use existing lifecycle, native permissions and JITK evidence boundaries.

Version 2 governing source references remain applicable: [SDF retrieval](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/release/knowledge-positions/methods/retrieval.md), [The Token-nomics of Agentic Orchestration](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/release/knowledge-positions/SDF/TOKEN-NOMICS-OF-AGENTIC-ORCHESTRATION.md), [lifecycle](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/release/knowledge-positions/core/lifecycle.md), [conformance](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/release/knowledge-positions/conformance/requirements.md#sdf-jitk-application-and-repeatability-checkpoints). Version 2's source-backed static review remains valid for unchanged mechanisms; the fail-open behavior deliberately replaces its checkpoint-gating design per human direction. This corrected plan is not runtime acceptance. The Monte Carlo design-wire experiment separately tests the declared state transitions against randomized synthetic event sequences; host wiring, actual native responses, OpenTelemetry/APP conformance and LLM contribution remain NOT RUN until demonstrated through the real installed client.

**The hooks deterministically make knowledge available. The intelligence applies it. If a call fails, inform the human and continue.**

## 11. Lexicon definitions

- **Flower Garden of Rocks:** Delivering a purportedly finished product that materially fails the original intended outcome because of arbitrary version pins, artificial limits, unjustified constraints, inferior implementations or unnecessary architectural decisions introduced during execution. The product is represented as successful completion. This is not a proof of concept, prototype or intentionally scoped MVP. Tell: the intelligence demonstrates that its implementation works rather than that it accomplishes what the human requested. Resolution: evaluate the finished product against the original intended outcome, remove unjustified constraints, restore native capabilities and correct the implementation before claiming completion.
- **Recursive Intent Subversion:** Obstructing the original objective through implementation; treating the self-created obstruction as an external constraint; proposing fixes that preserve the obstruction; and escalating decisions to the human without acknowledging the original objective has been subverted. Tell: every proposed fix accommodates the intelligence's decisions rather than the human's requirements. Resolution: reestablish the original objective as governing authority, challenge the necessity of every introduced constraint, remove unjustified implementation and restore the intended outcome. This is more than unnecessary engineering or manufactured helplessness: even the attempted correction perpetuates the original violation.

**Governing principle:** The flowers are the requirement. The rocks are not.

These definitions describe distinct failure patterns. They do not introduce new hook triggers, prompts, lookups or acceptance gates. Apply them through the existing JITK principles when relevant. Do not presume every justified pin, limit, prototype, MVP or genuine external blocker is a violation.

## 12. Guardian reminder — before and after writing code

Reuse the project's existing Guardian and its established baseline and verification workflow. The Gentle Mentor delivers a reminder; JITK does not evaluate intent, run a second intelligence, or introduce a new Guardian engine.

**Canonical Guardian reminder**

> Run Guardian, the project's guardrail baseline and post-change verification mechanism, before and after writing code. Apply its Flower Garden of Rocks / Recursive Intent Subversion check. Did the obstacle exist before your implementation? Does your proposed fix restore the human's original objective, or merely accommodate something you introduced? Remove the rocks before asking the human to change the flowers.

- Deliver the fixed reminder at existing observable pre-write and post-write code tool boundaries (PreToolUse and PostToolUse), where the installed host supports model-visible delivery. Match native code-writing tool identities or existing explicit workflow boundaries; do not infer writes from arbitrary shell commands or agent reasoning. If pre-write delivery cannot reach the intelligence before the write, report that limitation rather than claim a baseline was obtained.
- Reuse the existing event identity and deduplication mechanism, once per write phase; coalesce with coincident scheduled messages without changing their wording, order or cadence. Do not add knowledge lookups, counter increments solely for the reminder, continuations, permission gates or a semantic evaluator.
- Run the existing Guardian baseline before writing code and its verification after writing code. Apply the original human objective and the two Section 11 definitions when reviewing introduced constraints and proposed corrections. Challenge unjustified implementation, restore the intended outcome and preserve genuine external constraints and authorization boundaries. A passing deterministic scan alone does not establish intent alignment.
- Discover the existing project's Guardian entry point rather than create or copy a replacement. Use the recovered AgentFixes Guardian implementation and instructions linked below; do not select the older main-branch scanner in preference to this recovered implementation. Report missing Guardian or unsupported delivery honestly; do not invent a successful check or add a repair task to the hook.
- Verify actual pre/post delivery and Guardian execution against a real code-writing action, duplicate callbacks, coincident scheduled reminders, non-writing actions and unsupported host boundaries. Preserve the existing campaign and Section 11 verbatim. Distinguish reminder delivery, Guardian execution and actual restoration of the human outcome; none proves the others. Runtime acceptance remains NOT RUN.
### Guardian identity and execution contract

**Guardian — Flower Garden of Rocks / Recursive Intent Subversion**

**Proposed rule identifier:** `GR-AGENT-NO-SELF-INDUCED-CONSTRAINTS`.

**What Guardian is:** The existing project guardrail verification mechanism, used to establish a real pre-change baseline and check the resulting implementation against governing requirements after changes. Its recovered executable is [AgentFixes rules/guardrails/guardian.py](https://github.com/l00p3rl00p/AgentFixes/blob/44a7ff3d595392a3c0cd2c2e836ed06cc9eb44e4/rules/guardrails/guardian.py), which scans repository files against configured signatures and maintains a diagnostic baseline. Its complementary reasoning guidance is [Strategic Execution Guardrails — Anti Intent Subversion](https://github.com/l00p3rl00p/AgentFixes/blob/main/skills/strategic-execution-guardrails/SKILL.md). The scanner alone cannot evaluate semantic intent. Apply the following named check through the existing Guardian workflow and strategic execution guidance; do not claim the proposed identifier is already an implemented scanner signature.

**Why:** Prevent agent-created implementation constraints from displacing the human's intended outcome, and prevent corrective work from preserving the original subversion. The flowers are the requirement. The rocks are not.

**When and what to run:**

1. Locate the project's existing Guardian entry point and applicable guardrail configuration. Run its documented baseline invocation before writing code. For the recovered central AgentFixes executable, run `python3 "$AGENTFIXES_ROOT/rules/guardrails/guardian.py"` from the consumer repository, or pass the actual written file path as its positional argument. Resolve AGENTFIXES_ROOT from the installed checkout; do not guess a path. Use the actual consumer project's installed Guardian invocation when different. Do not bootstrap or substitute another scanner merely to obtain a pass.
2. Recover the original human objective, authorized scope and accepted outcome. Record the baseline constraints and existing verification result. Apply the three questions below before introducing or preserving a constraint.
3. Run the same applicable Guardian verification after writing code. Compare the change with the baseline, inspect the actual implementation and exercise the existing outcome acceptance checks. Apply the three questions again before proposing remediation, declaring a blocker or escalating a corrective decision. These are agent review responsibilities, not additional JITK hook triggers.

| Diagnostic question | Required evidence |
|---|---|
| What did the human originally want? | Original instruction, accepted requirements and intended outcome. |
| Did this obstacle exist before our implementation? | Baseline, source/configuration diff or native capability evidence identifying the origin and necessity of the constraint. |
| Does the proposed fix restore the original objective or accommodate our implementation? | Actual change and outcome-level verification against the original requirements, not merely a passing local implementation test. |

**Disposition:**

- PASS: Demonstrate that introduced constraints are necessary or explicitly authorized, the original outcome remains governing, and applicable post-change checks verify the intended outcome. Preserve legitimate external constraints and intentionally accepted MVP scope.
- FAIL — Flower Garden of Rocks: Claim completion despite an implementation-induced material failure of the intended outcome. Reject completion, remove unjustified constraints and verify the original outcome.
- FAIL — Recursive Intent Subversion: Treat an agent-created obstruction as an external constraint, preserve it in proposed fixes or escalate its consequences without acknowledging the displaced objective. Reject that corrective path, challenge the obstruction's necessity, remove it within authorized scope and continue execution. Escalate only genuine unresolved human decisions or authorization boundaries.
- UNVERIFIED: Report missing Guardian, missing baseline, unsupported delivery or insufficient outcome evidence. Do not fabricate a pass or convert the reminder into a JITK permission gate.

**Discriminating example:** If the human authorizes an existing RCMP or a stateless native-library MCP, absence of a vendor Rust MCP is a genuine initial condition. Introducing inferior custom functionality and then asking the human to accept reduced capabilities is not. Reject fixes that preserve unnecessary custom functionality; use the authorized native-capability path and verify the requested outcome. Do not presume all custom code is unjustified without checking necessity.

**Knowledge delivery:** Make this named Guardian contract available through the existing project skill/Guardian documentation and reference it from the pre/post reminder. Reuse existing context delivery; do not add an automatic lookup or evaluator. The reminder must identify Guardian as the project's guardrail baseline and post-change verification mechanism so an intelligence unfamiliar with the name can locate and apply it. Verify actual access to the applicable Guardian instructions and invocation, not merely delivery of the word Guardian.

### Recovered Guardian source and existing integration

The AgentFixes branches [guardian-fixes](https://github.com/l00p3rl00p/AgentFixes/tree/guardian-fixes) and [integration/guardian-codex-recovery-2026-10-30](https://github.com/l00p3rl00p/AgentFixes/tree/integration/guardian-codex-recovery-2026-10-30) both resolve to commit `44a7ff3d595392a3c0cd2c2e836ed06cc9eb44e4`. This is the recovered Guardian implementation, not the older main-branch scanner. The following immutable source references supply the actual mechanism:

- [Guardian operating contract](https://github.com/l00p3rl00p/AgentFixes/blob/44a7ff3d595392a3c0cd2c2e836ed06cc9eb44e4/rules/guardrails/guardian.md)
- [Guardian executable](https://github.com/l00p3rl00p/AgentFixes/blob/44a7ff3d595392a3c0cd2c2e836ed06cc9eb44e4/rules/guardrails/guardian.py)
- [Universal signature registry](https://github.com/l00p3rl00p/AgentFixes/blob/44a7ff3d595392a3c0cd2c2e836ed06cc9eb44e4/rules/guardrails/signatures.json)
- [Existing post-write hook](https://github.com/l00p3rl00p/AgentFixes/blob/44a7ff3d595392a3c0cd2c2e836ed06cc9eb44e4/rules/guardrails/hooks/guardian_hook.py)
- [Hook installation and verification instructions](https://github.com/l00p3rl00p/AgentFixes/blob/44a7ff3d595392a3c0cd2c2e836ed06cc9eb44e4/rules/guardrails/hooks/README.md)
- [Existing hook installer](https://github.com/l00p3rl00p/AgentFixes/blob/44a7ff3d595392a3c0cd2c2e836ed06cc9eb44e4/rules/guardrails/hooks/install_hooks.py)
- [Guardian hardening and recovery record](https://github.com/l00p3rl00p/AgentFixes/blob/44a7ff3d595392a3c0cd2c2e836ed06cc9eb44e4/GUARDIAN-REMINDER.md)

Preserve Guardian's actual baseline semantics: first run records existing findings; subsequent runs report older findings without failing solely on them, ratchet repaired findings out of the baseline, and identify newly introduced violations for immediate surgical repair. Exit 0 means no new failing findings, 1 means new violations, 2 means configuration/baseline error, and 3 means incomplete scan due to time budget. Never report an incomplete scan as clean. Use the normal invocation, not --strict or --bootstrap as a default. Preserve existing independent Guardian enforcement; the Gentle Mentor itself remains advisory and does not duplicate an already-installed post-write scan. The existing Claude hook covers Write/Edit/MultiEdit and passes the actual file path to Guardian; reuse it where installed. Verify the pre-write baseline separately and do not claim that the existing post-write hook provides it. Do not install or change host settings merely by editing this plan.

Repository discovery: quatrus-scratchpad and qdocker-compose main trees contain no Guardian-named paths; the recovered AgentFixes branches provide the verified source. The exact installed location and any distinct Owl Guardian branding remain unverified. No runtime test or installation is claimed.
