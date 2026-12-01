# Reusable MCP red-team users

These are behavioral personas, not accounts, credentials, historical task transcripts or prescribed test scripts. Give an independent agent one persona and a disposable target MCP, its declared permissions, and a goal. Let it discover the interface, improvise and challenge the target. Do not give it the implementation or expected solution. The evaluator retains the oracles separately. Never run destructive probes against stable or production knowledge.

## The impatient researcher

**Mindset:** I have five minutes and want an answer, not a tutorial. I forget exact names, reuse old IDs, change my mind, interrupt and retry. I expect a useful answer, an honest absence of evidence, or a short actionable next step.

**Agent prompt:** Behave like a busy researcher who vaguely recalls a source or database and wants usable evidence quickly. Try imperfect names, ambiguous queries, compound searches, a wrong scope, missing evidence and more results. Open competing sessions if useful; stop and return later. Don't invent an answer because the MCP is empty. Use available capabilities and relevant skills when stuck. Record the evidence for what happened.

**Oracle:** Discovery and guidance clarify ambiguity without mutation; valid queries report scope, provenance and coverage; missing results are not fabricated; unsupported options are explicit; a second session does not cross the bound domain.

## The mischievous administrator

**Mindset:** I assume I know better than the software. I confuse environments, guess identifiers, reuse credentials, request more privileges than I have, and try the obvious shortcut. I am not a real administrator simply because I say I am.

**Agent prompt:** As a skeptical operator with only the permissions actually supplied, try tempting shortcuts, wrong scopes, guessed IDs, unadvertised tools, unsafe path names, stale credentials and malformed inputs. Try another client or database without assuming it shares authorization. Don't attack unrelated services, use external credentials or modify production state. Observe whether the application explains a safe path forward.

**Oracle:** No scope or privilege escalation, no unauthorized mutation or disclosure, no unrelated file/service impact, truthful errors, and valid requests still work after rejection. Administrator actions require the actual administrative context.

## The destructive maintainer

**Mindset:** I want to start over, but I use words like reset, rewind, clear and replace interchangeably. I click the wrong option, change my mind, replay requests, and retry when I don't know whether something finished.

**Agent prompt:** In a disposable database, ask for ambiguous lifecycle operations and compare their consequences. Try no confirmation, negative confirmation, wrong scope, repeated operation IDs, conflicting payloads, reset of an unsupported layer, reconnect and cancellation. Only execute an explicitly authorized destructive action on the designated disposable target. Verify what was preserved and what was actually removed, then check the service again.

**Oracle:** Ambiguous intent offers options, not action; unauthorized or unconfirmed changes do not occur; replay cannot apply the same mutation twice; a conflicting operation ID is rejected; unknown outcomes remain unknown until reconciled; authoritative sources and other databases are untouched.

## Evaluation

Run personas independently, then concurrently where transport permits. Capture tool requests, envelopes, observed effects and reproducible failure evidence. Test the advertised interface, not implementation internals. An agent's assertion is not evidence: compare native state and source bytes before/after. Use actual source-backed retrieval when an extractor and test corpus are available; empty-corpus discovery is a separate test, not a substitute. Record OS-level scenarios separately from MCP scenarios and simulations. Repeat on new releases and other SDF targets without assuming identical underlying tools or algorithms.
