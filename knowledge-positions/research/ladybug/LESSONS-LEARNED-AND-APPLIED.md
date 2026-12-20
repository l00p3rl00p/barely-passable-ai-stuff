# Ladybug — lessons learned and applied

## Engineering solutions — start with the actual failure and code

This file records concrete engineering experience, not an operating checklist. For each new lesson preserve the observed symptom, exact failing code or causal boundary, actual corrected code/diff or precise immutable source, why it works, real before/after evidence and remaining uncertainty. A design principle without a demonstrated correction is context or a hypothesis, not an applied lesson. A historical claim with missing evidence remains qualified; never invent a before/after example. Use [Release 1](../../RELEASE-1.md), [runbook](RUNBOOK.md) and the [SDF implementation lessons](../../SDF/IMPLEMENTATION-VERIFICATION-AND-LESSONS.md) for their respective purposes.

- [Latest: dependency, recursive routing, selected owner, diagnostic and regression code](#actual-code-and-engineering-mechanisms-not-a-checklist).
- [Native Arrow transaction/connection lifetime](#native-arrow-transaction-lifetime-0630--2026-12-01).
- [Owner stop/restart and inactive registrations](#managed-owner-recovery-and-readiness-0629--2026-12-01).
- [Exact installer source revision](#installer-release-selection--ort-correction-2026-12-01).
- [Native read concurrency and interruption](#native-request-concurrency-0631--2026-12-01).
- [Proximity profile path-token correction](#0634rc4--proximity-profile-input-without-the-source-path-2026-12-07).

Historical narrative below is retained as evidence, including rejected experiments and unverified findings. Concrete source excerpts are added alongside the applicable incidents; do not infer that every historical claim has been independently reconstructed.

## Detailed chronological evidence

## Installation and operational readiness (0.6.3–0.6.9)

This records the installation continuation, not full SDF certification. Earlier conformance research remains historical evidence on the [Ladybug implementation branch](https://github.com/l00p3rl00p/barely-passable-ai-stuff/tree/ladybug-sdf-1.2.0-conformance/knowledge-positions/research/ladybug). The portable lessons and their immutable correction links are in [SDF implementation verification and lessons](../../SDF/IMPLEMENTATION-VERIFICATION-AND-LESSONS.md#cross-target-lesson-installing-knowledge-software-is-not-creating-or-maintaining-knowledge).

| Classification | Observed issue | Applied correction | Verification / remaining limit |
|---|---|---|---|
| IMPLEMENTATION | Claude registration failed after compilation of the adapter and successful Codex registration: missing commandOrUrl. Executable directory was not on PATH. | Corrected CLI argument order and used uv's shell setup. | Actual Claude CLI registration and repeated Zsh PATH setup executed on Linux; subsequent Mac output confirmed registrations. |
| IMPLEMENTATION | Default database and pre-existing knowledge database were not the same file. | Explicit database selection; separate CLI/MCP creation and registration; one runtime. | Three independent native MCP connections tested on Linux; reset isolation tested. No native cross-domain search. |
| IMPLEMENTATION | Connection names and file names diverged; repeated naming changes left old registrations. | Canonical jitk-<name>.lbdb and jitk-<name> registration. Prefix is not doubled. | Actual registration and case-preserving database creation tested. Legacy client registrations are not automatically deleted. |
| IMPLEMENTATION | Existing legacy and canonical database files caused installer selection to abort. | Prefer canonical file, leave legacy file untouched; legacy-only selected file can be renamed when closed. | Byte preservation and locked rename protection tested; both-file selection tested. The contents of the user's two files were not independently inspected. |
| NATIVE / IMPLEMENTATION | Native one-owner guard can block source inventory; installer masked a structured failure as unrelated ValueError. | Propagate native failure and actionable busy message; no inventory substitute or reset. | Reproduced actual locked and unlocked CLI responses; successful export after lock release. Exact cause of the reported Mac failure is not independently confirmed. |
| ENVIRONMENT | Developer-specific checkout location was assumed for the shared extractor. | Reuse installed extractor or explicitly provided verified shared checkout. | Mac previously compiled the adapter; clean Linux installer verified MCP but lacked the extractor. Full clean source-admission install remains unverified. |

The published 0.6.6 installer executed in a clean Linux environment with 19 local MCP tools and client registrations for Codex, Claude and Antigravity; Claude connected. Antigravity configuration was verified, not its interactive source-backed retrieval. Later naming and inventory corrections were tested on isolated Linux environments; their complete published Mac install/retrieval sequence remains unverified. No full conformance claim.

## Shared ownership and exact default identity (0.6.10–0.6.11)

- Native Ladybug permits one read-write database object or multiple read-only objects, not independent concurrent read-write owners. Its [concurrency documentation](https://docs.ladybugdb.com/concurrency/) recommends a single database-owning API service for multiple read-write clients. JITK retains the protective lock and reuses its existing authenticated HTTP MCP; shared stdio clients forward MCP messages instead of opening databases. Two independent installed clients, reconnect, native scope, rejected unauthorized requests and second-owner rejection passed on an isolated real database.
- A legacy default literal survived in database selection even though documentation and registrations said `jitk-knowledge`. 0.6.11 makes `jitk-knowledge.lbdb` the exact default and fails closed on a legacy-only canonical selection. The keep-mode installer retains its closed-file migration; explicit absolute bindings remain exact. The regression test covers fresh state, legacy-only state, migration, both-file state and name conflicts.
- These are implementation and connection-boundary corrections, not changes to the extractor, emitter, knowledge schema, KP writer or SDF. The user's Mac, private cloud tunnel and populated corpus must be verified separately.

## Remote source admission and private reference fidelity (0.6.21 → 0.6.22, 2026-12-01)

The [native correction](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/ec798621c2503f8fd1d16eaa526fedc584b40bbc) and [shared serializer correction](https://github.com/l00p3rl00p/quatrus-scratchpad/commit/6d175a657f35d73a8fce7652f5f8de8407fa93f2) were published; the existing private gateway was upgraded to 0.6.10. The governing SDF pin, extractor parser, native destination, record contract and existing knowledge pipeline were retained. See [executed evidence](MCP-ACCEPTANCE.md#scoped-remote-source-admission--repair-investigation-2026-12-01) and [independent review](red-team-overview.md#2026-12-01--0622-remote-admission-private-source-and-fidelity).

| Classification | Observed failure and root cause | Lesson applied | Executed verification / remaining limit |
|---|---|---|---|
| IMPLEMENTATION | Authenticated, correctly database-bound HTTP clients could retrieve and perform selected mutations but scan/rescan returned unauthorized; the native HTTP context was categorically consumer-only. | Do not conflate network transport, caller authentication, database binding and operation authorization. Reuse existing bearer authentication; a distinct revocable, exact-DB grant permits only explicit remote scan/rescan, never unrestricted native administration. The default consumer grant is unchanged. | Real MCP/SDK concurrent requests distinguished both grants; wrong DB/project, missing/implicit/local selectors, unauthorized/revoked credentials and unrelated privileged operations denied. Actual HTTPS reference admission, ranked retrieval, digest preservation and no-op rescan passed. |
| IMPLEMENTATION | Successful MCP discovery did not make private-provider bytes available; existing HTTPS acquisition lacked authenticated provider support. | Private source acquisition and MCP caller authorization are independent. Use the provider's read-only API with database-local credentials and explicit file-ID allowlist; pin the original provider ID/revision and verify provider content hash and original byte digest. Never publicize a private source, pass credentials in locators, substitute an export or cache unverified bytes. | Original connector-acquired private DOCX processed successfully at the native emitter boundary. Provider adapter negative/boundary tests passed; the actual native Dropbox OAuth call and production admission remain unverified pending local credential provisioning. |
| UNIVERSAL / IMPLEMENTATION | The pinned Rust Office serializer was killed after a truncated fourth observation, at approximately 6.1 GiB peak RSS; one XML observation materialized all node values before serialization. | Preserve the exact universal extractor and native payload. Stream existing values rather than omit namespace fields, coarsen the observation model or introduce a substitute parser. Independently compare full outputs and canonical digests, not just counts. | Corrected shared serializer produced byte-identical output on real DOCX and rich XML controls, and completed the original 505,450-byte document at about 1.16 GiB peak RSS in 7.78 s (16 complete observations; 668,046,275 wire bytes). |
| IMPLEMENTATION | Downstream accumulation and canonical hashing would duplicate a very large wire representation; truncated child output could be confused with successful extraction. | Bound transient allocation without changing logical data: consume complete native rows, fail on nonzero exit/truncation, intern repeated namespace values and stream the same canonical JSON hash. An extractor exit is not database admission. | Exact digest and observation equivalence and interrupted-child tests passed. Native default-buffer writer admitted 211,371 KPs and 211,370 observed containment relationships in 124.6 s; reopened reference root, exact bytes and bounded Office node retrieval passed. No native text or observation chunks persisted. |
| NATIVE / ENVIRONMENT | A deliberately reduced 128 MiB native engine buffer exhausted during real writer execution; the established 1024 MiB default succeeded. | Measure source bytes, expanded native representation, transient process memory, engine allocation, and retrievable records separately. Use native buffer/transaction controls; do not change knowledge identity or infer storage bloat from wire length alone. | Actual isolated database allocation 128,937,984 bytes, including native graph and indexes; reference-mode content is not a persistent duplicate of the original. This is a single-document measurement, not a general amplification benchmark or a Mac performance claim. |
| IMPLEMENTATION / ENVIRONMENT | Installed package upgrade could reuse an older native adapter; gateway release metadata can outpace the live upstream runtime. | Pin the exact corrected serializer; an explicitly supplied checkout is preflight-verified before owner shutdown and rebuilt during the upgrade, an explicit executable remains highest priority, and missing/mismatched explicit inputs fail rather than silently fall back. Verify actual runtime identity after each deploy. Gateway advertises source admission only when native discovery confirms the scoped grant. | Build preflight, exact source blobs, selection tests and local gateway-to-native TLS tests against 0.6.21 and 0.6.22 passed. After private gateway publication, actual native 0.6.21 remained reachable and healthy; admission correctly not ready. Full Mac upgrade and provider-to-gateway acceptance remain pending. |

Independent verification checked scope, actual code and real output. No new tunnel, authentication system, parser, parallel ingestion, stored source copy or knowledge schema was introduced. The shared serializer fix is a lossless delivery correction, not a parser revision. The mission was not to prove every retrieval mode or certify the full SDF. Structural Office nodes, exact filename discovery and source-byte reconstruction are demonstrated or applicable bounded capabilities; ranked Office document-body text retrieval is not yet established.

For each installation, the remaining operational gate is the actual native upgrade using the verified adapter checkout, read-only provider authorization, exact gateway binding and the [opt-in live test](tests/test_private_dropbox_live.py). Owner workspace mode does not require a separate admission bearer; legacy explicit-locator admission retains its existing grant. Reuse the established authenticated tunnel. Do not claim private provider-to-MCP success from component-test evidence alone.

**Keep the objective:** Sources and accepted discoveries are durable. Projections are disposable. Use the existing installer and native capabilities; do not turn an upgrade into a redesign or a database-preservation project.

Current operational instructions: [README](README.md), [runbook](RUNBOOK.md), [target skill](skills/jitk-ladybug/SKILL.md).

## 2026-12-01 — Refresh is routine, not an administrative or intelligence operation

The original consumer-only apply guard treated deterministic recovery of ordinary knowledge access as an administrative privilege. The mission is useful access to knowledge when needed; database projections are disposable and routine repair must not be reserved for a host administrator. The owner's existing authentication and exact database/project binding are sufficient for the bounded, nondestructive Refresh. Do not add a role, credential, generic repair service, or intelligence queue to preserve an incidental implementation gate.

Ladybug's native automatic checkpoint is already enabled; the shared owner already maintained a daily inventory. Reuse both mechanisms, adding the same existing `maintain(apply:true)` to the daily task, and leave manual `maintain(apply:false)` for audit. Verify actual deterministic access on touched records; missing or stale evidence is a reportable finding, not permission to invent a discovery, enrich untouched knowledge, or automatically ask an LLM to fix it. Restore recorded verified relationships/vectors and retained accepted findings using the native maintainer. Never conflate engine checkpoint with physical compaction, ordinary refresh with a reset, or successful execution with all checks passing.

The separate knowledge-access use cases remain deferred in Roadmap 2; no role/credential or provider authorization redesign is part of this correction.


## 2026-12-01 — Test the owner's mission, not the label on a credential

An ordinary user question — reference documentation in a separate knowledge base while working on a separate project — revealed an execution-context gate, not a network or authentication defect. Existing MCP authentication and target-native privileges should govern the actual permitted knowledge workload. Default legacy behavior is compatible, but the same explicitly enabled owner connection can now list/create named domains and invoke ordinary operations using an exact `scope.project`; it does not publish arbitrary host files, change default database, grant raw mutation or reset, or federate searches. Do not construct protection of a disposable projection at the expense of access to original knowledge. The future source/provider/use-based permissions roadmap remains separate (including OmniGraph's native schema).

Adversarial real native tests found: a busy intended DB could route to an available duplicate authority; fail closed on an unavailable/colliding exact name instead. Two active owners could reciprocally wait on synchronous HTTP; offload independent native-owner routing while serializing the anchor writer. Same-filename substitution through an HTTP proxy escaped basename checking; native now reports the exact binding, and the workspace gateway verifies it. The universal extractor's format dispatch needed the pinned authoritative Content-Type for extensionless HTML, not rewritten URLs or a replacement parser. Full registered-source rescan must carry its existing scoped permission, not an admin elevation. Routine Refresh must verify prior record/profile evidence and never undo deliberate resets; report deferred or unresolved discoveries.

Actual scratch testing uses an independently created `jitk-knowledge` and the current native Rust extractor. Multiple model-level reviewers queried its actual source-backed evidence. Two independent exact resolves of MISSION.md reinforced one cue to count 2; reusing the first receipt was a no-op and reopening MCP activated count 2. A wrong-database attempt failed. This establishes persistent explicit feedback, not autonomous reinforcement or proof of improved ranking quality. It is not a production Mac or end-to-end private provider assertion. Publishing the gateway is not proof of a new native installation.

A reduced 128 MiB Ladybug buffer failed at the native KP write after original bytes had been registered; original files independently succeeded at the existing 1024 MiB default. A pending registry row is not admission. Reconcile operation and authoritative active record state; do not retry an unknown outcome blindly or swap in the diagnostic copy. Record original-source failures, including protected Reddit endpoints, instead of admitting a challenge response or substituting search snippets.

### Resonance is accumulated experience, not authority

The human emphasized that resonance records useful prior experience with knowledge, not memory or factual agreement. An activation is a reminder of a previous useful path, not a finding that the path is the only or correct one. The system should not reward its own activation, nor should an investigation rely solely on resonance results. Independently seek current, relevant, original evidence (including conflicting and unfamiliar sources); combine experience with ranked, structural, vector or graph retrieval as appropriate and resolve actual evidence. Only an independently retrieved, actually useful item merits intentional reinforcement. This is an observational lesson from the live scratch experiment, not a change to the resonance algorithm or an instruction to add another system. Longitudinal retrieval-quality and self-reinforcement effects remain questions for empirical observation.


### Segregate authoritative knowledge; aggregate evidence at the point of use

The ability to work across separate domains does not require consolidating sources, database files, access rules, credentials or operational notes. Keep reusable specifications, implementation and experiments separate from private deployment details. At investigation time, use JITK to identify the relevant authorized knowledge domains, retrieve and resolve evidence in each explicitly selected authority, and combine the findings in the task context. The authority and provenance of every contribution remain intact; user/agent/provider permissions do not flow between domains. Experience (resonance) can suggest useful leads, while independent current knowledge prevents a self-reinforcing loop. Hosted gateway code should be reproducible without revealing its actual endpoint, secret values or private source inventory.

### Discovery and source transfer (2026-12-01)

A client tool catalog can lag live MCP discovery after an otherwise successful native and gateway upgrade. Check the actual native tool list, the gateway publication and the client-exposed schemas separately. Refresh the existing connection/tool metadata and start a fresh session if required; do not rotate credentials, change tunnels or manufacture a call to a missing client tool. Keep launcher skills small: discover the live MCP and load its release-owned usage guide as needed. The native guide must distinguish legacy single-domain restrictions from enabled owner-workspace capabilities.

The native source-only export of the actual temporary documentation domain contained 14 admitted HTTPS reference locators and 223,164 active Knowledge Positions, exactly matching the earlier source manifest. It is an explicit reconstruction input, not a database copy, original source substitution, or relocation of retained enrichment/resonance. Replay original locators through the existing native scan pipeline in a deliberately selected new domain, record actual source versions and differences, and verify native source discovery plus independent original evidence. The separate anchor must remain unchanged. A source export alone does not prove remote transfer acceptance.


### Simplify the operational lifecycle — 2026-12-01

The real active-secondary-owner test exposed a condition an anchor-only capability report cannot establish: a selected active target can retain its own legacy workspace policy even though the anchor supports ordinary source admission. The actual native denial was reproducible on two active owners; enabling the intended existing target owner configuration cleared the denial. A subsequent actual authenticated gateway scan admitted the original mission reference (43 positions) through the native pipeline. The operator-specific commands and binding evidence belong in private runbooks, not public documentation. Full corpus acceptance must be verified independently.

Future work (not part of this release): simplify the established installer/package manager and native lifecycle interfaces rather than create another packager or command family. A normal explicitly authorized new-domain workflow should configure and verify the selected owner consistently, preserve operator-approved per-domain restrictions, existing source/provider policies and secrets, and verify the client tool catalog. Ordinary database creation, scanning the original sources, listing, retrieval and Refresh should use native MCP; service installation/configuration/readiness belong in the existing native lifecycle boundary. Reusable test/recovery scripts are test harnesses, not a parallel ingestion or deployment architecture. Retain unique commands only as diagnostic evidence. Test the full ordinary workflow with real active and idle targets; no new role, credential or transport requirement solely from a deployment mismatch.

### Source access before parsing — 2026-12-01

- **Applied:** Treat the actual bounded, authorized read as the access check. The existing Rust adapter discovers and uses the authorized owner-context CLI, then passes the same original bytes to the unchanged universal parser; there is no second authenticated read or second parser invocation on admission. A no-op rescan stops before parsing. The original locator, SHA-256, source mode and native writer remain unchanged.
- **Applied:** Ordinary owner workspace or local admin access can reuse an installed CLI; a narrow legacy source-admission grant cannot inherit the owner's CLI identity. Exact host policy and database authority still apply. A missing reader, denied read or timeout produces `source_inaccessible` with a safe reason and action, not a parser error or credential dump. Existing direct HTTPS and pinned Dropbox reads remain supported.
- **Applied:** Owner-bound work runs under the existing single-owner lock in a worker, so its HTTP loop and immutable readiness/capability probes can respond during a slow source read. The live Mac loopback timeout establishes the observed failure, not its exact root cause; production recovery must be verified separately.
- **Boundary:** Use the normal CLI login or configured read-only capability, not a new credential broker, provider catalogue, parser, emitter, database or gateway. The gateway already forwards scan/rescan and structured results; no interface or deployed gateway change was required for this implementation. Live private GitHub and the Mac owner remain separate acceptance gates.

### Database status is not a loopback readiness probe — 2026-12-01

- **Observed:** On a real authenticated workspace, status completed in about 1–2 seconds for empty domains; the populated domain's fresh status failed at about 60 seconds. Its source inventory still returned 19 registered originals in about two seconds. The selected database being the default is not itself evidence of a selector error. The native implementation calls `Kit.maintain()` in `Kit.status()`: it reconstructs all active records and edges and independently verifies original bytes and graph projections. This is corpus-dependent work, not a heartbeat. The separate local loopback initialization timeout was observed but its exact triggering operation was not established.
- **Applied:** Preserve the SDF fresh scope audit (same `maintain` handler, no cached-success substitute). A slow SDK status returns `running` with an operation ID; poll the same selected project with that ID. The owner serializes the full read-only audit with the existing native lock; initialization and immutable identity remain responsive. No new tool, timeout increase, credential, second database owner, repair, or touch. Job results are bounded and process-local; a lost/expired result is unknown, not a false success. A new status after completion initiates a fresh audit. The actual populated production audit duration and completion need an installed-host acceptance test.
- **Applied:** A raw filesystem rename is not a native project rename. The path hash binds MCP and managed service identity, and default pointers, client registrations and credentials reference the old path. The database stores source root and project authority; a moved root may be missing, and changing the authority changes canonical IDs. A disposable native rename confirmed these failures. For an empty misspelled domain, explicitly create the correct domain; for a populated one, reconstruct authorized original locators and separately reconcile learned evidence if required. Do not silently remove or rename the old domain.
- **Observed:** Two actual private Dropbox documents were discoverable with the connected cloud connector, but native reference admission of their exact file IDs and revisions failed with `dropbox_read_access_unconfigured` before the parser. The native registry stayed empty. The Mac owner must have its own provider read authorization; the cloud connector's login does not establish it. Dropbox's `dbxcli` and rclone are available choices, but a CLI is not required by the existing pinned-revision Dropbox API reader. The checker does not automatically inherit a graphical login or copy credentials.

### Installation execution is not source-freshness acceptance — 2026-12-01

- **Observed:** Actual Mac compilation, skill installation and client registration succeeded. The old final install probe required ranked outcome=completed even when 15 of 19 registered originals were successfully searched and six exact excerpts returned. Four independently verified changed originals accounted for the partial outcome; the native owner and its new capabilities were reachable.
- **Applied:** Preserve the existing real shared-proxy search and its evidence boundary. Distinguish partial execution with exact evidence from failed retrieval; keep partial coverage and limitations visible. Verify each counted excerpt's original byte span and digest. Never promote partial coverage to full corpus acceptance, invent exact evidence, or substitute fresh bytes for an admitted version.
- **Operational consequence:** An already running verified owner does not need another installation simply to replace the old install probe. Changed source admission and full maintenance are separately authorized operations. Preserve the default name, source inventory and native authority. See [actual installed-owner evidence](MCP-ACCEPTANCE.md#installed-owner-verification-and-source-freshness-2026-12-01).

- **Still open:** live status polling acknowledges long work, but the final populated-owner poll was rejected as invalid native MCP JSON on two attempts. Do not reinterpret the running receipt as completed health. Inspect the original native completed response and gateway response-body handling before changing either side.

### Secure credential prompt can block; keep the secret local — 2026-12-01

The actual Mac terminal's hidden access-token input appeared stuck; an interrupted attempt showed Python getpass waiting on input. A local clipboard read (macOS pbpaste) followed by the existing validated write_dropbox_credentials function succeeded for two explicitly selected file IDs, without sending the token to the cloud, printing it, placing it on the command line, or creating a new credential store. The existing writer published the owner-only credential and a redacted configuration receipt. Cause of the terminal delay was not established. The [runbook fallback](RUNBOOK.md#macos-secure-input-appears-stuck) preserves the same authorization scope and no-overwrite safeguard. Replace sensitive clipboard content afterward. Configuration success is not proof of successful provider reading or admission.

### A cloud scan timeout is not a failed admission — 2026-12-01

The actual native Dropbox two-document test completed after the Q connector's 120-second timeout. The original request ID returned completed in scoped status and the authoritative source registry contained both exact pinned revisions, totaling 422,186 positions. Independent structural retrieval returned exact original currency for both. Do not replay a potentially committed mutation merely because its response was lost. Consult its original request ID and native inventory, then verify original evidence. The provider credential was configured locally using the existing writer; no new gateway or source pipeline was required. See [live acceptance](MCP-ACCEPTANCE.md#live-private-dropbox-acceptance--2026-12-01).

## Native retrieval and MCP-owned guidance — 2026-12-01

| Lesson | Applied decision | Evidence and limits |
|---|---|---|
| Admission is not retrieval; 422,186 native positions in two referenced manuscripts are not positions returned to a model. | Rank existing native text positions, joining Office paragraph/shared-string text runs transiently; resolve against pinned original and stable parser observation. Never decode compressed Office/PDF bytes as text, invent raw offsets or duplicate stored source text. Touch 1 is not required; keep canonical IDs and native observations. | Actual Handar ranked search for Clouse searched 0/2 sources before the correction while structural source-root lookup succeeded. Existing exact UTF-8 retrieval worked on engineering originals. Isolated real extractor/engine tests demonstrate corrected native text retrieval; live manuscript acceptance after installation remains required. |
| **MCP owns operational instructions and skill chaining.** A caller reported that the MCP independently supplied initial guidance and automatically recommended the generic JITK skill when results were incomplete, without that skill having been requested. It did not fetch the recommended bundle. | Preserve server initialization instructions and brief, context-sensitive recommendations only at decision boundaries. Fetch the full release-owned skill only on demand, reuse skills already loaded, and never equate issuing a recommendation with the caller following it. | The reported proof is corroborated by the native SDK cold discovery/empty retrieval acceptance and isolated retrieval test: automatic short recommendation, no skill text in ordinary response, explicit separate bundle fetch. Skill recommendation counts and actual native fetch counts are different; neither proves use or effectiveness. |
| Success of a tool call is not success of knowledge delivery. | Status distinguishes verified passages/source spans, deterministic answers, leads, native observations, empty and failed operations. Record evidence byte count and returned extent (bounded passage, whole original, KP span, lead, observation). Caller reports whether JITK sufficed, independently verified, or external fallback; unreported stays unknown. | Bounded owner-local counters and receipt feedback, no knowledge/resonance writes; retries idempotent and contradictory or fabricated receipt reports rejected. No claims about another client's invisible actions, historical operations or token usage. |

### Automatic Touch 1: assess all, write only useful missing access (2026-12-01)

Many legitimate parser positions are not a number of LLM calls, passages to return, or required vectors. Do not merge/delete canonical positions to reduce count. Native group shortcuts improve navigation; containment already solves many cases. The independent existing-owner worker evaluates admitted pending positions, commits useful deterministic deltas, marks successful no-ops, and skips previous touches before opening the original. Restart resumes incomplete work without reprocessing completed items. Explicit reset is not permission to re-enrich the same IDs. Source access/version failures are pending limitations, not successful no-ops. Keep first-time assessment distinct from daily repair-only Refresh. The 136-case real extractor matrix assessed 1,390 native positions without changing KP count or reference storage; local multi-batch and owner tests verify skipping and scheduling. Do not infer Handar throughput from small fixtures.

### Actual contract, whole intake, bounded retrieval — 2026-12-01

- **Observed:** Both Mac native owners reported ready on 0.6.25, while the cloud gateway rejected initialization because its native release allowlist had not been updated. The existing private gateway now uses authenticated identity, binding, framework, UKC record contract and advertised capabilities instead of exact application-release pins. Actual stock 0.6.25 and a controlled different version passed; incompatible contract and missing extension were rejected. Native workspace cross-owner routing now follows the same principle; exact local installation readiness remains a separate deployment assertion.
- **Observed:** Live Handar ranked Clouse retrieval searched both exact Dropbox reference manuscripts, complete coverage: 230 matching positions, 20 returned, 9,889 evidence bytes, no errors, approximately 89 seconds. This is bounded verified passage transfer, not manuscript transfer, not corpus KP count or LLM token count. The top 20 were from one original despite both matching. Touch 1 grouping does not itself change the canonical KP population or guarantee lower retrieval hits. Latency and source diversity remain separate improvements.
- **Applied:** Automatic Touch 1 is a post-whole-intake worker. The hosted owner already serialized intake through finalization; the cooperative CLI now persists a native operational marker during all document-level releases, deferring only background assessment and preserving foreground Touch 0 reads. Verified actual terminal partial intake and interrupted resume, with successful-adapter cooperative retest still outstanding.


### Bounded result continuation and evolving investigation — 2026-12-01

- **Observed:** User-reported live Handar search passed at 20 but 50 and 57 timed out at about 100 seconds. The previous native ranking queried individual candidate identity and repeated remote locator metadata per returned hit; a limit was not a continuation. Exact previous/current source code benchmark on two real isolated DOCX reference originals showed native calls 93→14 (20), 213→14 (50), 241→14 (57), identical IDs; fixture timing alone cannot diagnose production timeout.
- **Applied:** Batch identity checks, reuse per-source locator metadata, preserve native source byte/projection fidelity; record separate native phase timings. Slow ranked reads return a running receipt, ready pages default 50 and max 200, exact scoped opaque continuation over bounded ephemeral verified result rows, no repeated source acquisition. The actual native MCP paged all 303 fixture hits with two original reads and no duplicate KPs; 200-position HTTP result passed. No new persistent store. Source currency as-of snapshot is explicit. Reuse the actual receipt/cursor; installer follows it too.
- **Applied:** SDF 1.6.0 treats retrieval as an evolving investigation without a method sequence. Native working-set extension performs deterministic selected-ID grouping/filtering/overlap/induced graph over current recorded metadata; no inference, no model, no new relation. Proposed links must pass existing rule-backed deterministic enrichment or evidence-qualified intelligence enrichment. Retrieval and ephemeral analysis are not touches. Actual adaptive combination/working-set fixture and full parser matrix passed. Production Handar test and default engineering status-response transport diagnosis remain separate.

### Post-upgrade Touch 1 eligibility and knowledge integrity — 2026-12-01

**Retained implementation example (2026-12-14).** A filename-only vector for an empty native text position incorrectly advanced Touch 1. Explicit and worker paths reuse the same original-text eligibility function. Actual code — [deterministic_enrichment.py](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/8077896d3fb0866bc5e193d2e711918c655be934/knowledge-positions/research/ladybug/deterministic_enrichment.py):

```python
def vector_candidate(unit, values, text_output):
    # A file/key/name can supply useful context to a real text vector, but may
    # not be its only token source. Use the actual encoder's token vocabulary.
    from jitk_ladybug import words
    span=unit['span']
    if not text_output or not span or not 0<span[1]-span[0]<=MAX_VECTOR_BYTES:
        return False
    if unit['kind']=='source':
        eligible=True
    elif unit['kind']=='markdown_event':
        event=unit['native'].get('event')
        eligible=isinstance(event,dict) and 'Start' in event
    # Tree-sitter name comes only from the exact observed field-name relationship.
    else:
        eligible=bool(isinstance(unit['native'],dict) and 'native_id' in unit['native'] and unit['native'].get('named') and values['name'])
    return eligible and any(token.strip('_') for token in words(values['lexical']))

def record_vector_candidate(record):
    unit={'kind':record['kind'],'span':record['location']['span'],'native':record['native']['value']}
    return vector_candidate(unit,record['values'],bool(record['values']['lexical']) and record['native']['parser']!='opaque')
```

Historical fixture evidence is above; eligibility is an implementation choice, not a universal SDF byte limit.

- **Observed:** The 0.6.27 live five-agent investigation found two separate issues. In a disposable native fixture, explicit deterministic enrichment manufactured a vector from a misleading source filename on an empty native text KP, advanced Touch 1 and outranked its verified textual root. The automatic worker properly left that unit at Touch 0. A separate actual Touch 2 experiment refused an invented quote but accepted an irrelevant genuine quote as support for a false agent claim; provenance and deterministic integrity are not semantic entailment. No production writes were made.
- **Applied (0.6.28):** Use the same vector-candidate rule for explicit and autonomous deterministic assessment. Require actual original lexical tokens, preserve group-only access, and never advance Touch 1 for no useful delta. Do not recreate a historical no-op touch during source reconciliation. Existing accepted findings and historical projections are not implicitly removed; semantic poisoning requires a distinct trust/evidence policy. No new model call, parser/emitter, database schema, or service.


### Managed owner recovery and readiness (0.6.29 — 2026-12-01)

**Retained implementation example (2026-12-14).** Inactive configured owners disappeared from the upgrade's active-service selection; the retained implementation enumerates configurations, including inactive owners, then verifies each independently. Actual code — [managed_service.py](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/8077896d3fb0866bc5e193d2e711918c655be934/knowledge-positions/research/ladybug/managed_service.py):

```python
def other_services(state, selected):
    """Enumerate configured owners, including inactive/failed services."""
    state, selected = Path(state).resolve(), Path(selected).resolve()
    mac=sys.platform=='darwin'
    if mac:
        files=(Path.home()/'Library/LaunchAgents').glob('org.jitk.jitk-ladybug-*.plist')
    else:
        files=(Path.home()/'.config/systemd/user').glob('jitk-ladybug-*.service')
    configs=[configured_environment(p,mac) for p in sorted(files)]
    owners=[]
    for env in configs:
        if not env.get('JITK_DB') or not env.get('JITK_HOME') or Path(env['JITK_HOME']).resolve()!=state: continue
        db=Path(env['JITK_DB']).resolve()
        if db==selected: continue
        owner=Service(state,db)
        if any(existing.db == db for existing in owners):
            raise ValueError('Multiple managed services bind this database; resolve duplicates before proceeding')
        owners.append(owner)
    return owners


def verify_owners(state, selected):
    """Report every configured owner independently; an unhealthy one cannot hide others."""
    owners = other_services(state, selected)
    current = Service(state, selected)
    if current.path.is_file() or current.db.is_file():
        owners.insert(0, current)
    return [owner.status() for owner in owners]
```

The prior 0.6.29 verification scope is recorded above; the Dec 14 Mac report additionally shows both configured owners restored and ready.

- **Observed in code:** The shared installer selected only currently active other owners. A failed or interrupted earlier upgrade could leave a configured owner inactive and a subsequent successful selected-domain upgrade would never restore it. It probed only the selected owner, so a healthy installation result did not prove all configured domains ready.
- **Applied:** Enumerate configured owners for the exact installation, not a hard-coded service/domain list. Stop through the existing supervisor; wait for unload, lock release and port release. Preserve database files, credentials, lock inodes, port and per-owner access policy. Restart inactive owners as well as active ones; try remaining owners even if one fails. At the end of install wait five seconds, run the existing authenticated readiness check for each owner and print individual JSON outcomes. Fail the installation verdict if any owner or probe failed. Do not delete PIDs or force-kill an unrelated listener; report the exact blocker.
- **Verified:** Darwin and Linux generated-unit regression with inactive owners, mixed status, a real held loopback socket, isolated failure, preserved lock inode and foreign installation. Built and installed the actual 0.6.29 wheel in a disposable Linux environment; existing install verdict, clean-install, shared MCP (two clients and owner restart) and reciprocal-workspace tests passed. Actual macOS launchd and the private upstream gateway still require live acceptance. The correction does not prove the cause of a remote HTTP 502, and does not change the KP contract, scanner, emitter, writer, enrichment or query semantics.

### Native Arrow transaction lifetime (0.6.30 — 2026-12-01)

**Retained implementation example (2026-12-14).** Native Python driver cached prepared plans per Arrow scan-object identity, retaining resources on a long-lived connection. The repair scopes the entire COPY-bearing transaction to a connection and closes it only at the terminal boundary; one native Database/file owner is preserved. Actual code — [jitk_ladybug.py](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/8077896d3fb0866bc5e193d2e711918c655be934/knowledge-positions/research/ladybug/jitk_ladybug.py):

```python
    def tx(self, *, bulk=False):
        # Ladybug Python 0.23.1 caches prepared plans by scan-object identity.
        # A long-lived connection retains every distinct Arrow COPY batch.
        # Close the entire COPY-bearing transaction's public connection at
        # its terminal boundary, never between BEGIN and COMMIT/ROLLBACK.
        # The request-local facade owns this temporary binding; all
        # connections still use the same native Database and file owner.
        if self._tx_active: raise RuntimeError('nested transaction is not supported')
        previous=self.c
        if bulk: self.c=lb.Connection(self.db)
        self._tx_active=True
        primary=None
        try:
            self.q('BEGIN TRANSACTION')
            try: yield
            except BaseException:
                try: self.q('ROLLBACK')
                except Exception: pass
                raise
            # A failed commit may already be durable. Never rollback/replay an
            # unknown outcome. Follow the native explicit checkpoint-only remedy.
            try: self.q('COMMIT')
            except RuntimeError as error:
                if 'Transaction committed successfully, but the checkpoint it requires failed' not in str(error):
                    raise
                self.q('CHECKPOINT')
        except BaseException as error:
            primary=error
            raise
        finally:
            self._tx_active=False
            if bulk:
                scoped=self.c
                self.c=previous
                # A cleanup exception must not hide the original transaction
                # failure (in particular an indeterminate commit result).
                try: scoped.close()
                except Exception as cleanup_error:
                    if primary is None: raise
                    primary.add_note('Scoped native connection cleanup failed: '+type(cleanup_error).__name__)
```

The historical 75,000-row test and rollback/reopen evidence are recorded above; the December 14 routing repair does not establish a new buffer-exhaustion regression result.

- **Observed:** Read the installed Ladybug Python 0.23.1 driver and the [upstream fix](https://github.com/LadybugDB/ladybug-python/commit/6c736715698d61d7f3053a5aa15ebfc0cfbd2dba) for [issue 1676](https://github.com/LadybugDB/ladybug/issues/1676). New Arrow objects create distinct cached prepared plans; each pins resource allocations until connection closure. Our actual native COPY seam reproduced buffer-pool exhaustion, not just theoretical retention. On Linux with a 256 MiB buffer pool, 50 equal 500-row typed batches committed 25,000 rows with persistent-connection RSS 895.24 MiB peak versus scoped 154.52 MiB peak; both databases had identical 8,089,600-byte checkpointed allocation. Native runtime elapsed 1.782 versus 1.182 s in this one paired run. A separate old-connection run failed after batch 50 and before 100; scoped run committed all 150 batches (75,000 rows) at 178.11 MiB peak. RSS is process memory, not database allocation; these are typed physical test rows, not a canonical KP count or production workload forecast.
- **Applied:** Scope the public connection over the *whole* existing COPY-bearing native transaction, including DELETE, reservation, writer updates, edges, receipts, COMMIT/ROLLBACK and the known committed-checkpoint remedy. Release it at the terminal boundary; restore the existing owner connection. Retain one Database/file owner, serialization, source/version checks, native COPY, parser/emitter/writer boundaries, and all canonical/storage contracts. Reject nested transactions before switching. Do not clear private driver caches, split transactions, retry an unknown commit, add a store, or deploy unverified upstream main. Preserve primary failures if scoped cleanup also fails. This limits retention between transactions, not within a single enormous batch. No automatic reset, reingestion, knowledge mutation, or touch change on upgrade.
- **Verified:** New actual pinned-engine regression commits 75,000 typed rows and checks exact reopen, rollback after DELETE + COPY, nesting guard, connection release and unchanged original/lock identity. Independent randomized A/B and real SDK journeys reproduced resource improvement, surviving lost acknowledgements, interrupted writes, competing owners, scoped source drift, wrong cursors, auth and lifecycle attacks. The exact four pinned shared extractor blobs were verified and the unchanged adapter built with Rust 1.99.1 and locked dependencies; actual source-backed persona tests are recorded in [MCP acceptance](MCP-ACCEPTANCE.md#native-arrow-transaction-lifetime--0630). The earlier live ingress problem is NOT proven to be caused by this defect; application owner-wide serialization, enormous single-batch limits, live corpus health and installed-client cursor availability remain separate investigation gates.
- **Do not confuse implementation with mission:** One physical file owner is an operational constraint; SDF does not require one connection, serial requests, particular commit partitioning, or the cache workaround. The native database's concurrency and transaction capabilities should determine the efficient implementation, subject to the SDF's exact original, atomic outcome, canonical identity, authorization and lifecycle guarantees. Do not preserve an incidental bottleneck merely because it existed before. The next opportunity is independent connection/request state and native concurrency, not redesigning the extractor or introducing another knowledge store.


## Installer release selection — ORT correction (2026-12-01)

**Retained implementation example (2026-12-14).** Downloading an installer from a candidate ref formerly still cloned main. The repaired entry point fetches the selected ref, resolves the commit and validates it before mutating installation state. Actual source excerpt — [install.sh](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/8077896d3fb0866bc5e193d2e711918c655be934/knowledge-positions/research/ladybug/install.sh):

```bash
release_ref="${JITK_RELEASE_REF-refs/heads/main}"
if [ -z "$release_ref" ] || [[ "$release_ref" = [-+]* ]] || ! git check-ref-format --allow-onelevel "$release_ref"; then
  echo "Invalid JITK_RELEASE_REF; no installation changes made." >&2
  exit 1
fi
stage="$(mktemp -d)"
trap 'rm -rf "$stage"' EXIT
git init --quiet "$stage/release"
git -C "$stage/release" fetch --quiet --depth 1 --no-tags -- "$repo" "$release_ref"
revision="$(git -C "$stage/release" rev-parse --verify 'FETCH_HEAD^{commit}')"
if [[ "$release_ref" =~ ^[0-9a-f]{40}$ ]] && [ "$revision" != "$release_ref" ]; then
  echo "Fetched revision does not match the explicitly requested commit; no installation changes made." >&2
  exit 1
fi
git -C "$stage/release" checkout --quiet --detach "$revision"
if [ -n "${JITK_EXPECTED_RELEASE_REVISION:-}" ] && [ "$revision" != "$JITK_EXPECTED_RELEASE_REVISION" ]; then
  echo "Release revision does not match the explicitly expected revision; no installation changes made." >&2
  exit 1
fi
echo "Selected release: $revision ($release_ref)"
```

The December 14 owner log independently shows the exact requested 8077896 revision selected.

The release team tested a directly installed wheel and real runtime workflows but missed the complete public installer journey. The old installer always cloned main, even when obtained from the candidate branch; JITK_EXPECTED_RELEASE_REVISION merely rejected mismatch. This was a real release-blocking usability defect, not a database defect. The single existing installer now fetches the explicitly selected JITK_RELEASE_REF (default refs/heads/main) once, detaches at its commit, rejects malformed/missing refs and mismatched expected revisions before installation state changes, reports the chosen revision, and verifies the installed distribution/runtime version. No database selection, schema, extractor, service policy or release promotion change.

Executed the corrected real installer against the actual GitHub main (0.6.30) and exact reviewed 0.6.31 candidate commit b1110d626c027e51928fe8db97c2c9aa6c774116 with real uv, installed pinned dependencies, reused the real PDFium 8125 and Rust adapter, ran native stdio MCP and refreshed real Codex and Antigravity registrations in a disposable Linux HOME. An initial inherited read-only CODEX_HOME made registration fail honestly; isolating CODEX_HOME corrected the test environment. A populated keep upgrade preserved one admitted original, seven KPs, byte-identical source inventory/default binding, original SHA-256 and healthy before/after audits. Post-upgrade MCP ranked retrieval returned the verified whole original with complete coverage. Real Git missing-ref, malformed-ref and wrong expected-revision checks failed without creating installation state; independently repeated selection checks and committed regression cover default, explicit SHA and branch, invalid and missing refs, and wrong pin. Native Linux systemd user manager was unavailable, so the actual standalone stdio route was exercised; Mac launchd, managed owner recovery and live Q gateway (still HTTP 502 at initialization) remain unverified. No production data or settings were changed, no candidate promotion. Future ORT must test the actual installer entry surface and exact selected installation, not substitute a package install.


### Expansive intelligence, not hit counting — 2026-12-01

JITK's value includes immediate, expanded, generative, transferable (exaptation through structural isomorphism), and ephemeral working knowledge. Explore known knowns, unknown knowns, known unknowns, unknown unknowns and concept blindness. Useful off-target KPs can support later inquiry without rediscovery; clusters and outliers are investigation leads, not truth or noise labels. In 96 paired randomized searches of six actual documents, broad discovery surfaced evidence for later questions in 24 cases; all 24 were lost from the known-source filtered view. Broad retrieval's lower immediate success led to a candidate-budget experiment: fuzzy/token scan ordered by source key before scoring, so small broad budgets can omit relevant sources. Large hybrid candidate budgets exposed a separate resonance activation limit mismatch. Clamp that branch to the native maximum of 100 and report the bound; preserve other methods' budgets. A matched 16-scenario corrected run had zero request errors, 10 immediate answers and 7 later-question findings (original broad budget yielded 5 immediate answers). Real reinforced resonance + ranked regression passes, with unchanged touches and edges on reads. This is verified source code, not evidence of installation on the live laptop. No fixed method, percentage or new default follows. Changed content at a previously admitted remote reference must fail closed; the attempted refresh of two original mission/contract URLs returned source_changed and did not mutate the live registry.


### Gateway request amplification and prompt-led intuition — 2026-12-01

The human prompt supplies the initial question or hypothesis. Combining any supported number of methods and graph algorithms can increase task-specific intuition; premature filtering can hide later-use evidence. Actual gateway correction reuses a fresh verified native capability context within an incoming call, uses the stateless SDK transport rather than repeated handshakes, bounds diagnostic concurrency, and classifies/logs header/body timeouts, HTTP failures and post-dispatch unknown outcomes with receipts. Real TLS/native tests reduced ordinary reads from four upstream requests to two and diagnostics from 42 to 13; six simultaneous same/cross-domain operations and real lost-reply recovery passed. No keepalive-driven production outage is proven. The reconciled 0.6.31 concurrency candidate and separately validated single cross-domain ranked selection are preserved on `native-concurrency` (bc7a889659e8f3e8beff7bdad742bcd8b3e8f0ee); ORT's default installer promotion block remains. Current normal installer and optional release selector are present on main. No production database mutation, reset or fake data.

### Native request concurrency (0.6.31 — 2026-12-01)

**Retained implementation example (2026-12-14).** Long acquisitions previously blocked eligible retrieval. The actual reader borrows the existing Database with an isolated read-only MVCC connection, request caches and closure, rather than sharing the writer connection. Actual code — [jitk_ladybug.py](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/8077896d3fb0866bc5e193d2e711918c655be934/knowledge-positions/research/ladybug/jitk_ladybug.py):

```python
    def read_snapshot(self):
        """Borrow the existing Database, never its connection or request state.

        Native read-only MVCC keeps all queries in a retrieval on one snapshot;
        the original source still has to pass its ordinary version/span checks.
        This facade does not acquire or release ownership of the database file.
        """
        reader=copy(self)
        reader.c=lb.Connection(self.db)
        reader._tx_active=False
        reader.remote_cache={}; reader.remote_observation_cache={}
        reader.remote_fetch_budget=None; reader.remote_fetches=0; reader.retrieved=set()
        try:
            reader.q('BEGIN TRANSACTION READ ONLY')
            yield reader
        finally:
            # Closing the public connection releases its read transaction even
            # when a failed query has already terminated it.
            reader.c.close()
```

The historical paired 38 ms evidence above applies to that earlier test, not all workloads.

- **Observed:** The SDF requires deterministic identity for an observed knowledge position (authority, source key, version, native kind and native unit), not one global semantic fact, one writer, one database connection, or a globally serialized request path. Concurrent writers may use native transactions or coherent serialization. An actual native read-only transaction on a second connection retained seven admitted positions while the unchanged Arrow emitter and KP writer committed seven more; the next snapshot saw fourteen and the audit was clean. Preserve the portable algorithm baseline; newly discovered native abilities are opportunities, not retrospective architecture mistakes.
- **Applied:** Use two bounded native read-only request snapshots within the existing file owner. Isolate connection, source/observation caches, fetch budget and retrieved-pair state. Existing mutations remain serialized with durable receipt identity and native publication semantics. Initial scan and fresh audit no longer block eligible source retrieval. This is not a grant of concurrent same-domain writes, new storage, a different adapter, or a new identity rule.
- **Chaos discoveries and corrections:** A transactional snapshot can be coherent yet catch the interval after KP publication but before cross-source link finalization. Graph/coverage/export operations therefore wait at the established finalization boundary; exact retrieval of admitted originals continues. A second cancellation had released a reader permit while its actual worker was still executing; retain permits until native thread exit through repeated direct cancellation and AnyIO level cancellation. Tests pause the real native phases and actual HTTPS original delivery, not fabricated database results.
- **Verified:** Same paired actual HTTP fixture, previous release: exact resolve and ranked evidence did not complete during two seconds of blocked source acquisition (ranked returned only running). Corrected source tree: both evidence calls completed in 38 ms while acquisition still blocked. Five independent reviewers additionally observed overlapping real native SDK reads/writes, held snapshot stability, unchanged original and scope fidelity, restart receipt reconciliation and cancellation/graph-finalization fix retests. See acceptance. These are measured availability improvements, not production latency or scan-throughput guarantees.

- **Operational lesson from six human workflows:** Correctness alone and a schema-valid response do not mean the user can finish. Concurrent exact reads worked, but a real steward verification timed out after 45 s and a writer waited 41.31 s. Separate graph/fidelity finalization from the full-audit lane, allow per-ID verification on a bounded native snapshot, and let readers see either side of the atomic Touch 1 batch. Actual identical journeys then verified in 3.13/4.09 s. Repeated six actors × two windows × three native domains produced 101 genuine calls, peak 12 outstanding, five distinct admissions, six correct wrong-project ID refusals and three clean audits (167 positions). Preserve evidence from unsuccessful or partial journeys, not merely exit codes. See the release ORT report. Long rank/replay queues, user-facing diagnostics, live installation qualification and data cleanup are separate release realities. Never infer total knowledge or enrichment completion from one successful retrieval.

### Concurrent intake, interruption, diagnostics and receipt boundaries (0.6.32 — 2026-12-01)

**Retained implementation example (2026-12-14).** Cancellation had released a reader permit while the native worker still ran. The existing worker shields execution and drains it before propagating cancellation. Actual code — [mcp_seam.py](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/8077896d3fb0866bc5e193d2e711918c655be934/knowledge-positions/research/ladybug/mcp_seam.py):

```python
async def native_worker(fn,*args,interrupt_read=False):
    """Do not release an owner/reader permit while its thread is still native."""
    from anyio import CancelScope, to_thread
    cancellation=QueryCancellation() if interrupt_read else None
    task=asyncio.create_task(to_thread.run_sync(native_call,fn,args,cancellation))
    try: return await asyncio.shield(task)
    except asyncio.CancelledError:
        if cancellation is not None: cancellation.cancel()
        # AnyIO uses level cancellation; asyncio.cancel() can also be issued
        # repeatedly. Neither may cancel the worker or release its permit.
        with CancelScope(shield=True):
            while not task.done():
                try: await asyncio.shield(task)
                except asyncio.CancelledError: continue
                except Exception: break
        if task.done() and not task.cancelled(): task.exception()
        raise
```

This is a concrete worker-lifetime correction, not a claim that all native calls are cancellable.

- Canonical identity does not prescribe one writer. Proven independent ordinary transactions are usable; bulk COPY/checkpoint conflicts are a separate pinned-engine property. Overlap source preparation, protect actual source/version/request identity, and serialize only the measured publication conflict. Revalidate canonical source after waiting for a lease (symlink retarget race). Do not publish incomplete graph or Touch 1.
- Query interruption is cooperative and local to its connection; a deadline is not a transaction outcome. Never interrupt transaction control merely to satisfy a client deadline. Separate source, queue, native execution, materialization and transport clocks. Profile native measurements before selecting further optimization.
- Report queued/running and durable exact receipt independently of unrelated intake. Never infer success, rollback or replay safety from disconnect, cancellation or terminal-receipt persistence failure. Unknown durable intent must be reconciled; authorization and exact digest first. An audit-like request ID is still a user request ID.
- Test like concurrent humans: twelve independent sessions across three owners, independent red challenges and package ORT. Candidate 86 calls/172 checks, no failures; acquisition overlap 2 vs 1, replay 0.212 vs 15.90s, greater memory/thread footprint to monitor. Do not conflate fixture recovery with actual Mac/Cloudflare uptime. Preserve the existing gateway mission; verified TLS recovery does not justify automatic replacement. Reconcile independently landed file-specific/account-wide Dropbox support and its tests rather than overwriting collaborators' work.
- Release distinct from deployment: exact candidate can be published after installed-package tests; actual target installation and live original evidence are mandatory before default promotion. Preserve existing databases, credentials and authority.

### HTML context load and parser-specific grouping verification — 2026-12-02

Actual live `jitk-knowledge` Cloudflare Workers best-practices reference (144,121 native positions): scoped ranked query about memory/streaming returned one exact matching source passage, 1,400 evidence bytes and ~3.9 KB total structured response; hybrid ranked/lexical/vector/structural plus one graph hop returned two distinct IDs, 1,400 evidence bytes and ~5.5 KB response; bounded three-hop graph returned 11 IDs and ~12.4 KB; broad structural source-key listing returned 50 distinct leads, ~27.3 KB, explicitly incomplete. Working-set grouping by native kind showed many tag/punctuation/attribute leads. Ranked exact evidence answered the question despite incidental markup; lexical is honestly partial for reference-only text. These are serialized JSON payload sizes, not model token counts. Preserve both grouped and raw native access; no evidence of context-volume overload in these tests.

Actual live pinned MCP TypeScript SDK `docs/serving/web-standard.md` (revision 5ee54ee30ddc00a914a3d981880f87fdce0e6246): all 167 admitted identities retrieved with exact currency and native working-set grouping showed all 167 at Touch 1. Existing induced `part_of` graph returned 100 recorded edges, its advertised bound; full edge count unverified. This confirms live Markdown deterministic enrichment and grouping, not all parsers nor the whole domain. A mutable MISSION.md source reported source_changed; prior domain audit poll returned invalid native MCP JSON response, so global pass totals remain unverified. Do not force updates or manufacture source currency.

Actual isolated 0.6.32 regression suites passed: `test_touch1_worker.py`, `test_touch1_eligibility.py`, `test_native_retrieval_formats.py` (both reference/ingest, exact original evidence across supported formats), `test_remote_html_format.py` (extensionless HTML native hierarchy and exact rebuild). Fixtures removed. Existing HTML Tree-sitter hierarchy is already captured at Touch 0; current deterministic worker adds Markdown/Office group shortcuts only where useful and does not invent another HTML hierarchy. No parser, runtime or gateway change from this test. Continue optimizing when measured usefulness/context or resource costs justify it, not merely because there are many native positions.


## 2026-12-02 stabilization review — hold feature expansion

The four Pareto corrections are established candidate behavior, not an invitation to replace the portable design or start another optimization cycle. Six critical release blobs (`jitk_ladybug.py`, `mcp_seam.py`, `native_query.py`, `shared_service.py`, `managed_service.py`, `deterministic_enrichment.py`) matched the published 0.6.32 candidate. Actual-engine regressions `test_native_query_control.py`, `test_operation_receipts.py`, `test_terminal_receipt_failure.py`, `test_managed_service.py`, `test_status_audit.py` all passed; gateway 0.6.17 unit suite 7/7. A committed receipt returned in 0.009 s before a held acquisition released, a cancelled native read released its permit in 0.169 s, and a 50 ms native cooperative budget interrupted a real query after 0.703 s. Terminal receipt publication failure preserved the durable intent and source without automatic replay. Small-domain actual HTTP fresh audit returned running in 1.01 s and completed with one execution, responsive readiness and a fresh next audit. No runtime/gateway changes were necessary for these checks.

**Unresolved real-domain audit response incident:** the live owner reports implementation 0.6.32. Exact poll of forwarded knowledge-domain audit `status-audit-8cf44e7179a54554846d7310166d8ee4` again returned MCP -32000, “Invalid native MCP JSON response.” A subsequent read returned a valid native envelope. No complete health/coverage verdict, cause or target install-byte certification follows. Prior source_changed work remains blocked until the real original is reconciled. In a separate disposable real-engine scale test, ingest of Markdown produced 7,504 KPs; changing that fixture produced 7,504 source_changed findings in 2.801 s. The unique issue list serialized to 795,425 bytes; the structured status to 1,599,203 bytes, and the MCP structured-plus-text wire representation to 3,319,258 bytes. Process peak RSS over ingestion and audit was 434,928 KiB. Findings are duplicated at status.freshness.issues and status.maintenance.issues, then in the protocol text compatibility representation. This demonstrates avoidable wire expansion, not the cause of the live failure. All disposable native fixtures were removed. Before changing response structure or timeout/connection policy, correlate the original owner logs and gateway body/HTTP phase at the actual operation; measure response size and peak memory; preserve full finding access and exact counts. An invalid response is not a healthy audit or evidence of data loss. Keep 0.6.32 candidate/default-promotion decision separate. No speculative patch, forced reset, destructive repair or gateway redeployment; otherwise stop feature engineering and proceed with mission use/UI.

## Release 1 default promotion and documentation cleanup — 2026-12-02

Failure mode: the tested Release 1 package was on a separately named ref, while the normal installer still fetched an older main package. The operator explicitly approved default promotion rather than requiring a release-selector override. Merge the verified runtime and package metadata onto main without replacing the newer SDF or other work. The frozen Release 1 ref remains an exact archival/reproducibility checkpoint, not the ordinary installer input. Keep package manifest, Python distribution, runtime MCP identity, dependency pins and both packaged skills in one selected release; verify all of them before registration. Do not maintain an independent hard-coded installer commit or drift the ordinary install path away from the current released runtime.

Actual disposable Linux acceptance used the unchanged standard installer/menu with no release/action override, real uv dependency/package installation, a real native extractor, pinned PDFium and a staged main ref of the merged release. The initial installation installed 0.6.32 and both skills. Created an explicit native test domain, admitted a Markdown original (7 positions), then ran the standard installer again. An initial attempt reached installed MCP 0.6.32 but test host Codex configuration was read-only; corrected the isolated test environment (`CODEX_HOME`) rather than mutating host settings. The successful reinstall registered actual Codex and Antigravity clients on isolated configuration, reported native MCP 0.6.32/23 local tools, kept all seven canonical records byte-for-byte and completed a fresh healthy native audit. Linux tested standalone MCP (no active systemd user manager); production Mac supervision and the existing full-domain audit response incident are not certified by this test. Exact runtime source/skills remain identical to Release 1. Installer additionally checks that discovered MCP implementation version equals installed distribution version before registration. Release selection guard regressions pass (default/explicit ref, invalid/missing ref, expected revision mismatch). The runbook now describes current behavior instead of repeating version history; historical detailed procedures remain in repository history and lessons. This is packaging/operations cleanup, not further architecture or feature development.


**Published-path verification:** The public raw main installer was fetched and matched the staged installer byte-for-byte. Actual GitHub main resolved merge `53e08c1de19ea131aa701bc4c3575e97b3ff4961`, package/MCP 0.6.32 (23 local tools), both packaged skills and actual isolated Codex/Antigravity registrations; all seven native records were unchanged. The actual Git package also ran through `uvx --from git+https://github.com/l00p3rl00p/barely-passable-ai-stuff.git#subdirectory=knowledge-positions/research/ladybug` and exact-commit-pinned uvx; native capabilities verified 0.6.32 for each. This is Git package distribution, not a PyPI registry release or full managed owner setup via uvx. Tests were isolated; no production database change. Full production Mac supervision and full-domain audit remain separate.


## 0.6.33 — review coverage and reference lifecycle recovery (2026-12-06)

The first remote-reference refresh candidate was rejected; the corrected [merged release](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/099955f0b9c7459cd6b95ce62f03b98130a34534) is the authority. The repair retained the existing source identity, immutable source-version and accepted-evidence contracts: explicit changed-mutable-reference refresh must reconcile or disclose partial state after interruption, and immutable commit selectors must fail closed even when percent-escaped. An inaccessible dependent original is not authorization to silently detach an accepted finding. Repeating the same digest must not obscure unfinished reconciliation. See the [scoped release evidence](../../RELEASE-1.md#0633-scoped-maintenance-acceptance--2026-12-06).

**Applied review lesson:** a green report with zero applicable checked files does not demonstrate conformance. Verify scope and coverage before accepting a pass. Native knowledge-only source discovery can expose the same selected risks before target execution, but prior knowledge of the defects and intelligence-selected queries mean the retrospective experiment is not evidence of blind detection. Keep source-local evidence, deterministic checks and actual runtime claims separate. The reusable method and bounded comparison are retained in the [existing portable release-assurance record](https://github.com/l00p3rl00p/quatrus-scratchpad/blob/52d58f91c655dd367631d83113ac6c24e57dcc39/jitk/release-assurance/README.md#retrospective-comparison-with-actual-guardian-proof-and-independent-review--2026-12-06). No new mandatory review stage, database, specification or service follows from it.

The ordinary KEEP upgrade was reported complete and native 0.6.33 identity was independently observed; successful availability and release-specific acceptance do not certify populated-domain health. A subsequent read-only source-inventory request timed out: reference currency for these documentation updates remains unverified. Do not substitute cached knowledge, force a reset, or infer loss or fault cause from the timeout.


## Internal MCP upgrades — keep the ordinary upgrade ordinary (2026-12-07)

**Observed failure:** The ordinary native MCP upgrade path was already established and working. The operator reported losing approximately three hours while the agent repeatedly investigated hosting, proposed new execution contexts, and withheld or repeated the known installer. The normal in-place upgrade succeeded again, retaining the database and gateway. The live native connection and updated guide were verified; a newly added client tool remained absent from the exposed catalog. Tool refresh had not been verified. Do not conflate those two observations or claim full acceptance.

**Owner direction:** Server upgrade and client tool refresh are two small steps of ONE routine update, not two engineering projects. Git is source control; execute tests here or on the authorized operator machine, not GitHub Actions. The agent builds and tests, gives the operator the normal installation command, and verifies after installation. Consult the established working path before claiming a capability unavailable; test the actual interface rather than infer a restriction from an unfamiliar label. A missing action in the current interface is not evidence that the established upgrade workflow is impossible. Do not require a different interaction mode, new gateway, or new publishing process without verified necessity.

**Check → Write → Check → Write:** Before each meaningful write check mission, accumulated knowledge/decisions, native capabilities (including Agentgateway), smallest action, actual verification, and learning. Carry relevant KPs forward. The operational instructions are in the [ordinary internal MCP upgrade runbook](RUNBOOK.md#ordinary-internal-mcp-upgrade-and-tool-refresh); the existing [installation contract](../../conformance/install-update-checklist.md) remains the authority. This is application of existing practice, not a new release ceremony.

## 0.6.34rc2 — operational retrieval recovery (2026-12-07)

These are confirmed from code and live owner evidence. Applied without resets, new stores, dependencies or longer timeouts.

- **One shared lock made routing wait behind unrelated maintenance.** Workspace routing opened every idle domain under the same lock that background Touch 1 and Refresh hold. A route could therefore wait 8 s or more behind work on another domain.
  - Applied: per-file locks; non-blocking catalog rows (`database_busy`); a direct exact-name route.
  - Alias ambiguity rules are unchanged.
- **A known-changed source was re-downloaded every minute.** `source_changed` was retried every 60 s with a full download and parse of the original.
  - Applied: hold the skip with one native receipt read until the admitted version changes.
  - Blocked sources and their reasons are now visible, and profile-backfill failures keep their reason.
- **Unclassified native failures were swallowed.** They became `native_failure` with no log line.
  - Applied: tag the failing maintenance or status phase and a credential-safe category, log it, and return it in `data.failure`.
- **Every discovery method read every candidate's original, and only ranked had a background job.**
  - Applied: an opt-in `verification:"candidate"` mode, which returns leads only and no evidence.
  - Applied: background jobs for hybrid searches that include ranked.
- **Not established (still open):**
  - the root cause of the Knowledge audit `native_failure`;
  - why Handar has 0 proximity profiles;
  - `answer` is still synchronous;
  - ranked results are source-root records, not fine-grained KPs;
  - each routed call still makes two owner handshakes.

### 0.6.34rc2 addendum — red-team corrections and hybrid retrieval quality (2026-12-07)

**Corrections found by the independent audit and existing tests:**
- **An indefinite `source_changed` hold stranded reverted originals.** Replaced with exponential backoff (60 s → 1 h) plus immediate release on a new admitted version.
- **The blocked list disappeared from status after any healthy batch.** It is now published directly.
- **Background work had been switched to a non-blocking skip on its own file.** That starved Touch 1 while a client polled the same domain; `test_touch1_worker` caught it. Background work now waits for its own file, which keeps the routing fix intact (other files never wait).

**Hybrid retrieval quality.** Measured on the live installation (read-only) and on disposable fixtures built from the same pinned originals.

- **December 3 PyPI-badge cluster: not reproduced.** Today, 0 badges appear in the top 20 of `vector`, `ngram_vector` and `semantic_vector`.
- **Agreement between methods: none.** The live top-20 overlap between those three methods is zero.
- **Coverage gap.** Only 11,799 positions have n-gram or semantic profiles; 603,380 are pending.
  - This is a coverage condition, aggravated by the Touch 1 churn fixed above, not a scoring defect.
  - The new profiles cannot yet be judged on the live corpus.
- **Defect: tied raw scores got unequal fusion weight by identity order.** Nine tied legacy-vector scores received weights from 1/12 down to 1/20.
  - Fixed with fractional ranking.
  - The reciprocal-rank form itself was kept, because with zero cross-method overlap no change to its constant can alter the live ordering. No replacement was justified.
- **Defect measured, code deliberately not changed: proximity inputs include the source path.**
  - `knowledge_input` prefixes the source key. For "chaos monkey agents", every result in the semantic top 10 came from `agent/agents/red-team-agent.md` and none from the personas file. With the path removed, 6 of the 10 are persona passages.
  - It is not changed here because the same input feeds the legacy-vector integrity audit, and n-gram profile staleness is bound only to `logicalHash`. A change would therefore flag every legacy vector, or silently mix old and new n-gram profiles.
  - A correct fix needs a versioned profile-input space with self-healing re-derivation. That is follow-up work.
- **Expansive behavior was preserved.** Passages that echo an earlier query rank first under the legacy vector. That is mathematically correct and is not filtered.
- **"Could not find it in JITK".** In the right domain (`jitk-release-assurance`), `ranked` and `fuzzy` place the personas file first.
  - The live failure came from querying the wrong domain first, plus the routing wait behind maintenance (fixed above), plus path crowding in semantic results.

**Correction (Red Team Mini, same day).** Three points in the addendum above were wrong or incomplete:
- "Fractional ranking" (1/average rank) did not preserve each method's total weight. Twenty tied hits summed to 1.08 instead of 3.60. Applied instead: each tied group gets the mean of its own reciprocal ranks, so totals are exact.
- The idle-domain Touch 1 path built a fresh Worker after every blocked batch. That defect existed before this PR, and it meant idle domains still re-read changed originals every cycle. Applied: one Worker per idle domain for the owner's lifetime, with newly blocked idle sources logged once.
- `answer` silently accepted `verification:"candidate"`. It is now search-only.

**Correction (senior engineer final gate, same day).** These supersede the text above where they conflict.
- The 0.6.34rc2 body says "hold the skip … until the admitted version changes". The applied behavior is exponential backoff (60 s to 1 h) with immediate release on a new admitted version.
- Fusion ties use the mean of each tied group's own reciprocal ranks, not fractional ranking.
- Ranked results now also carry fine-grained `positions`. "Ranked results are source-root records" is no longer an open gap; the hit `id` itself is still the source root.
- **Idle domains.** A new failure no longer imposes the 60 s domain retry, so several changed sources in one idle domain are classified at once instead of one per minute. Idle results carry their domain for logging.
- **Ranked snapshots.** They stay within their byte bound now that `positions` are part of each row.

## 0.6.34rc3 — database names and copied authorities (2026-12-07)

- **Lesson: a copy's name and its identity are different things.** A human can copy a `.lbdb` file and give it any filename, but the copy keeps the original native authority, and every KP ID hashes that authority. Renaming the authority would rewrite every KP ID, so it is not a naming fix.
- **Applied: block names at the door.** The MCP `create_database` refuses an existing name ("Same name blocked", `name_in_use`) instead of quietly returning the existing database. Registration refuses a copy whose authority belongs to another existing database.
- **Applied: the maintainer owns the exception, not retrieval.** Diagnosis reports copied authorities and unmanageable copy filenames. Refresh and owner start give an idle, unbound copy the next free physical name (`name-2`). Routing and search do no extra catalog work.
- **Applied: the canonical file stays selectable.** The catalog now matches the exact-name route: the file named as its authority stays available, and only copies are marked `ambiguous_project`.
- **Lesson: "is it open?" needs the native signals.** A Ladybug file that is open has a `.wal` next to it and holds an exclusive file lock; `.lock` exists even when closed. The rename checks both, plus default, token, service and client registration.
- **Applied: advertise what is implemented.** Capabilities now say that hybrid searches that include ranked also run in the background, and describe candidate verification. The Q JITK DSH plugin still talks to the older `jitk_serve.py` server; the RUNBOOK lists what it must change to use these features.
- **Test environment note.** On macOS, tests that compare temp paths fail when the temp folder sits behind the `/var` → `/private/var` symlink. This happens on `main` too. Run them with `TMPDIR` set to a non-symlinked folder. `test_database_binding` fails on `main` as well, independent of this work.

### 0.6.34rc3 — independent merge review (2026-12-07)

- Candidate exact search called the full reference-record unpacker; resonance called `get()` to recover an already-recorded location. Both acquired remote originals, contradicting the candidate contract. Exact candidate search now selects scoped, bounded native IDs using the existing exact predicate; resonance candidate search uses recorded positions. Original verification and explicit resolution are unchanged. The new real TLS/native MCP seam integration test reproduced the unexpected original GET before the fix and proves zero GETs afterward for exact, resonance, structural/graph and hybrid leads; resolving a selected lead still contacts the original.
- Hybrid now forwards the fine-grained ranked positions with its evidence.
- The copy-name maintainer holds the application and native file locks until the physical rename completes, protects the actual default even under a per-owner `JITK_DB` override and declines database-bound provider credentials. No overwrite or identity rewrite; tests cover the pre-native-open application lock, provider binding and default protection.
- Routed hybrid jobs continue with the same task and request, reject mismatches and expired handles; ranked page 2 reuses the verified snapshot. Hybrid job completion is not hybrid result pagination.
- The external native Q JITK client catalog still needs its existing refresh/verification after owner upgrade. It is distinct from the older DSH adapter.
- Independent Linux acceptance: current release dependencies, verified matching native adapter sources and lockfile, the release's verified semantic-model artifact, isolated temporary native databases. 22 distinct suites passed: operational recovery, workspace, registration collision, database binding, database rename, evolving discovery, ranked continuation, remote reference refresh, status audit, Touch 1 worker/eligibility/profiles, shared MCP, MCP personas/skills, lifecycle chaos, Refresh/Refresh chaos, workspace route profiling, routed hybrid continuation, naming chaos and candidate reference. Source-access failed at the same get/receipt assertion on unchanged main (`303d349`) and the candidate; not introduced by this PR. Live Mac deployment, audit failure root cause and real corpus performance remain unverified.

## Database health review — audit memory and false mismatches (2026-12-07)

**Retained implementation example (2026-12-14).** A shared original that could not be loaded was retried for every native record and Dropbox authorization failure was misclassified as payload mismatch. The catch branch now preserves source failure classification and memoizes the failed observation. Actual code excerpt — [jitk_ladybug.py](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/8077896d3fb0866bc5e193d2e711918c655be934/knowledge-positions/research/ladybug/jitk_ladybug.py):

```python
            except (ValueError,TypeError,KeyError) as error:
                issue=str(error) if str(error) in ('source_changed','source_inaccessible') else 'native_payload_mismatch'
                # Missing provider access says nothing about the stored record.
                if str(error)=='dropbox_read_access_unconfigured': issue='source_inaccessible'
                problems.append({'id':id,'source_key':key,'issue':issue})
                # The shared observation itself could not load (for example an
                # unreachable original): do not retry it once per record.
                if ref not in cache: failed[ref]=issue
```

This correction does not prove the earlier live native crash was corruption or establish its root cause.

Reviewed on 0.6.34rc3 against disposable copy-on-write copies of the real local databases. No database was repaired, reset or deleted, and nothing was deployed.

**Verdict: no corruption found.** Every row of every table read back from copies of all eight databases. The old audit query fails on the three databases over 600,000 records and succeeds on the other five. All eight were then audited with the fix: seven reported only `source_changed` (originals whose live content no longer matches the admitted version) or nothing at all. The eighth could not be verified against originals, because every one of its Dropbox sources is currently inaccessible, to the live owner as well. The memory failures and false mismatches were ours.

- **Lesson: one query over the whole database is not an audit plan.** `status` and `maintain` read every active record, three vector columns and a global `ORDER BY` in one query, whatever scope was asked for. On the 650k-record database that query fails with "buffer pool is full" at the default 1 GB; unsorted or per source it succeeds. **Applied:** audit whole sources in groups of about 20,000 records, then discard each group. A single larger source still loads whole.
- **Lesson: never compare process-local identifiers.** `verify_record` compared tree-sitter `native_id`, a new value on every parse. Reference sources are reparsed on read, so healthy records were reported `record_field_mismatch:native` (433,739 of 521,710 on one database) and their repairs were refused. The result also depended on what the observation cache happened to hold. **Applied:** compare with the existing `stable_unit`.
- **Applied:** `maintain apply:true` runs its second full audit only when the first pass could have written.
- **Applied:** when a source's stored observation cannot load, its other records take the same verdict without reading it again.
- **Applied:** missing Dropbox read access is reported `source_inaccessible`, not `native_payload_mismatch`.

Same copy, old then fixed code: 534 s and 7.7 GB peak footprint became about 275 s and 2.8–3.2 GB. With the 433,739 false findings removed, the old finding list equals the new one exactly.

**Not changed, still open:**
- **Know before installing:** large idle domains used to fail within seconds and will now run to completion (about 11 and 17 minutes on two of them), holding that domain's lock throughout, including during the nightly Refresh.
- A full audit still takes minutes (about 4.5 and 11 on the two databases). Scheduled Refresh blocks reads for that whole time, and default `status` holds the owner's anchor lock. This is the likely cause of an owner looking unresponsive; it was not observed directly.
- Both long-running services do background work over idle managed domains. A request for a domain the other process holds at that moment gets `database_busy` immediately.
- The checkpoint "buffer pool is full" warnings in the owner log come from an earlier build and were not reproduced or explained here.
- Sources reported `source_changed` need an explicit rescan.
- One database holds a Dropbox access token with no refresh token. Dropbox access tokens are short-lived, so expiry is the likely cause (inferred); it needs access provisioned again.

**Probe note.** Auditing private raw GitHub sources needs the owner's `JITK_LADYBUG_REMOTE_HOSTS`. Without it they all read as `source_inaccessible`, which says nothing about the database.

### Follow-up — live logs, warm owner and nightly Refresh (2026-12-07)

JITK retrieval led to the 0.6.30 connection-lifetime lesson and the 2026-12-01 status-audit lesson; both were checked against current source. Every `COPY` caller still runs inside a scoped bulk transaction.

- **Observed in the two owner logs** (named by log file hash prefix): every scheduled Refresh line found is `unknown` / `unknown_outcome` (`0dcf`: 6; `4f00`: 5). Those lines have no `failure=` field, so they come from earlier builds and their cause is not recorded. `status` and `maintain` failures with `phase=audit_snapshot category=native_buffer_pool_exhausted` appear at `0dcf` lines 35214 and 35231 and `4f00` lines 4546, 4597, 4614 and 4623. The log does not name the database.
- **Checkpoint "buffer pool is full" warnings** (`0dcf` lines 8895–9045, WAL 134–143 MB) are interleaved with a message the installed build no longer prints, so an earlier build wrote them. On a disposable copy, 476 real Touch 1 steps with this code checkpointed twice at the 128 MB threshold without a warning. Not reproduced; root cause still unknown, and nothing here changes that path.
- **Warm owner:** after those steps, in the same process, the full audit completed: 521,710 records, only `source_changed` (57,874), 123 s, about 2 GB peak resident memory. An audit with concurrent search traffic was not tested.
- **Applied:** a failed or unrunnable idle-domain Refresh was logged only at INFO with no database name. It is now a warning with database, outcome and error code. With two owners sweeping the same idle domains, expect `database_busy` warnings; they are accurate.

**Also open:**
- A Refresh that fails while reading for the audit has written nothing, yet reports `unknown_outcome` ("reconcile before retry"). Changing intent and receipt semantics was left out of this change.
- Profile backfill retries an inaccessible source at a fixed interval and logs it as newly blocked each time; only `source_changed` backs off.


### 2026-12-07 — Operator interruption is a native lifecycle acceptance test

A physical Knowledge overwrite of 191 reference locators succeeded; the operator interrupted the independent intake after 63 printed completions (64 admitted on readback). A repeat using the old inventory correctly refused a second reset, but the native owner could not recover the 127 absent registrations without agent reconstruction. Eleven further sources were admitted via MCP with no failures (75 total). Two original locators were inaccessible on the Mac despite the exact GitHub revision being readable to an authorized GitHub connector. No source copy or substituted payload is a repair. A physical refresh must record the complete authorized source identity set *before* starting admission. The existing owner resumes using native receipts, preserves failed registrations and discloses backoff; ordinary unregistered sources are never inferred. Repeat maintenance resumes, not reinstalls or resets. See `REBUILD-RECOVERY-HANDOFF.md` for reproducible acceptance and live limitations.

## 0.6.34rc4 — proximity profile input without the source path (2026-12-07)

**Retained implementation example (2026-12-14).** Repeated source path tokens biased new proximity profiles. The correction removes only the leading source key for the new profile; legacy input and canonical identity remain unchanged. Actual code — [proximity_candidates.py](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/8077896d3fb0866bc5e193d2e711918c655be934/knowledge-positions/research/ladybug/proximity_candidates.py):

```python
PROFILE_MARKER = "pi2:"
# Native predicate; every query using it passes profile_marker=PROFILE_MARKER.
BOUND = "n.candidateInput=concat($profile_marker,n.logicalHash)"

def profile_binding(digest):
    return PROFILE_MARKER+digest

def profile_input(r):
    """knowledge_input(r) without its leading source key: name, content and
    resolved findings exactly as knowledge_input joins them."""
    from jitk_ladybug import knowledge_input
    text=knowledge_input(r); key=r['source']['key']
    if not text.startswith(key+' '): raise ValueError('unexpected knowledge input layout')
    return text[len(key)+1:]
```

Profile migration/version evidence is above; do not silently re-interpret older stored vectors.

Follow-up to the rc2 finding "proximity inputs include the source path". Applied here.

- **Defect (measured, real native fixtures).** `expected_profiles` built `ngramVec` and `semanticVec` from `knowledge_input(r)`, which starts with the source key. On short units the path tokens dominated both profiles. For "chaos monkey agents":
  - the operator's two real files (a personas file and an agent file from a private repository, measured on a local copy, not committed): base `88e9aad` gives 0/10 persona passages in the semantic and in the n-gram top 10; this change gives 8/10 semantic and 10/10 n-gram;
  - committed made-up fixture that reproduces the same condition (`tests/fixtures/path-crowding`): base gives 0/10 semantic and 1/10 n-gram; this change gives 9/10 semantic and 5/10 n-gram;
  - 42-source private fixture: base 0/10 for both; this change gives 7/10 semantic and 1/10 n-gram. The n-gram top 10 now spreads over skills documents instead of one path.
- **Applied.** Only the n-gram and semantic profile input changed: `profile_input(r)` is `knowledge_input(r)` without its leading source key. `knowledge_input`, the legacy `vec` and the `vector_profile_mismatch` audit are unchanged, so no legacy record is flagged. Query-side encoding was already the raw query text through the same encoders, so it needed no change.
- **Versioned, self-healing.** The binding `candidateInput` became `pi2:` + `logicalHash`. One native predicate (`BOUND`) is shared by search scope, coverage and backfill; `publish_rows` writes and compares the new marker.
  - A previous-version profile is never searched, so old and new profiles are never mixed.
  - `profile_coverage` reports it in `stale_profiles`, with the subset in `stale_input_version`.
  - The existing backfill re-derives it.
  - With the model unavailable, a v1 semantic vector is dropped rather than carried into the new binding.
- **Lesson: a version change is a coverage condition, not corruption.** Returning `candidate_profile_stale` for previous-version bindings would have put every existing profile (about 380k) into maintain as a physical fault: the same mass-flag problem that made changing `knowledge_input` unacceptable. `audit_profiles` treats a binding equal to the record's `logicalHash` as pending migration. Any other mismatch remains `candidate_profile_stale`.
- **Checked, not a problem.** Units whose only content was their path never had profiles: `record_vector_candidate` already excludes them. Coverage on the 42-source fixture is identical before and after (2,087 available, 57,122 assessed without a vector, per method). The 32 KiB input cap now measures the shorter input.
- **Cost disclosed, not deployed.** About 380k existing live profiles must pass through the backfill. It runs behind about 603k pending Touch 1 positions, which are derived at v2 once. It re-reads or re-downloads each source's original. The fixture rate of about 31–46 positions per second, which is dominated by `Kit.get` record unpacking, suggests roughly 2.3–3.4 hours of owner CPU; the live rate is unmeasured. During migration, semantic and n-gram results shrink in unmigrated domains and say so in coverage.
- **Tests.** `tests/test_profile_input_version.py` uses real native databases, made-up originals that reproduce the condition, and the pinned local model. It fails on `88e9aad` with `('semantic_vector', 0, 10)` and passes here. It also rebuilds v1 state exactly as the unversioned code derived it, then checks stale reporting, exclusion, maintain health, re-derivation with and without the model, and equality with a fresh v2 derivation. A separate manual check, on the local copy of the two real files, built a database with the base code and opened it with this code:
  - before backfill: 554 of 554 bindings stale by version and 0 hits;
  - maintain `ok`;
  - backfill took 11.9 s;
  - after backfill: 0 stale, 8/10 semantic and 10/10 n-gram persona hits, maintain `ok`.

## 0.6.34rc4 — consolidated release: where the three changes meet (2026-12-08)

The audit, rebuild-recovery and profile-input changes were each reviewed alone. Combining them, and running them on copies of the live databases, showed problems none of them showed separately. Applied in this release:

- **Refresh blocked every read.** Scheduled and explicit `apply:true` maintenance held the exclusive read gate for the whole audit. Readiness probes still answered, so the service looked healthy while every search waited. The gate is now taken only around the writes.
- **One failing rebuild source could stop all background work.** A native memory error is not an access error, so it escaped without a backoff and the same source ran again ahead of Touch 1. Any failure now backs the source off.
- **Re-derivation waited behind the Touch 1 queue**, and ran at about 1 position per second on a large source because every record re-parsed that source. It now takes a regular turn and parses each source once (487 per second measured).
- **Refresh could not finish once the audit worked.** With 202,014 `source_changed` findings, comparing the before and after lists was quadratic, then saving every finding several times over in the operation receipt exhausted memory and left the outcome unknown. Neither was visible while the audit itself still failed. The comparison now uses a set, and results list at most 500 findings with counts for all of them.
- **Observed, not fixed:** a native out-of-memory failure on the very first admission into an empty database made later admissions in that process fail until it was reopened. Seen with a 64 MB test buffer pool; the managed default is 1 GB.
### 0.6.34rc3 — closeout record (2026-12-08)

- **Merged:** PR #14 into `main` as `d3c74d4` on 2026-12-07. It includes the naming and copied-database maintainer (`e8f5d92`), the two review-thread fixes (`0577f53`: background hybrid keeps the scan publication gate; routed status reads the idle domain's persistent worker) and the independent merge-review corrections (`c2036b2`).
- **Review threads:** both automated review findings were fixed in `0577f53`. The threads were not marked resolved on GitHub.
- **Not part of this evidence:** the haiku Chaos Monkey users, Red Team Mini and the senior engineer review launched on `e8f5d92` were stopped before reporting, so they are not counted here. The independent Linux acceptance above is the merge evidence.
- **Not verified or deployed:** live Mac installation (follows the ordinary KEEP upgrade), the Q JITK client catalog refresh, audit failure root cause and real-corpus performance.
- **Separate work:** proximity profiles without source paths (PR #17) and database health (PR #16) are open on their own branches; this record does not cover them.
- The working branch `fix/ladybug-retrieval-operational-recovery` is closed: it was deleted from GitHub after the merge, and the local branch and worktree were removed after this record was pushed.

## 2026-12-08: reference retrieval and open release state

**State.** PRs #15, #16, #17 and #18 are open. `release/ladybug-0.6.34rc4` consolidates #15 to #17. `release/ladybug-0.6.34rc5` is rc4 plus a version bump and parallel web reads in ranked search; it has had no full test run. Neither is merged or installed. #19 was merged into the #16 branch after the consolidation and is **not** in rc4 or rc5.

**Reference retrieval, observed on a copy of a live database and in the code:**

- Reference sources store locators, digests, positions and structure, not the words. Markdown text and heading names are not stored; code symbol names are.
- Ranked search, which default hybrid includes, reads every remote original on each query. A record lookup for a reference source also reads and reparses its original.
- The SDF does not require a stored copy of the source. Its example locates a likely source from recorded values and then reads the relevant section. Reading every original per query is an implementation choice, not an SDF requirement.
- With candidate verification, lexical, fuzzy and token methods have little to match on reference sources. After the rc4 profile input change, semantic and n-gram methods returned nothing on the copy until profiles were re-derived.

**Open, not fixed:** status and source listing stayed unanswered for minutes on a disposable rc4 server after rebuild, kill and restart. The follow-up investigation stopped before reporting.

### Independent rc5 consolidation review (2026-12-08)

This supersedes the open-release state and the prior profile-exclusion and destructive rebuild decisions above. #19 has been incorporated alongside #15–18. New physical refreshes stage and validate all admissions and reconciliation before publication; they retain accepted findings (including retained anchors), resonance observations and durable deferrals. A blocked source leaves the original database unchanged. Previously published recovery intents still resume. On disposable native databases, both the missing-source refusal and successful preservation were tested.

Valid previous-input vectors remain qualified migration leads. In mixed migration, each input version is ordered independently and combined by reciprocal rank; raw native similarity scores and version are exposed separately. Previous binding is not a corruption condition. Backfill retains its normal convergence and the new path-crowding fixture still ranks the intended passages. A real TLS test verifies parallel ranked reads against the sequential implementation at the same bounds, including changed and inaccessible sources and zero acquisition during candidate hybrid.

The parallel read improvement does not eliminate default ranked corpus acquisition. The previously observed live-size server hang and reference Get failure are not claimed fixed. A missing original is an access/currency fact, not by itself corruption. No live installation, database reset or throughput claim is part of this review.

## 2026-12-10 — Why composite retrieval exists (owner clarification)

The owner clarified the original rationale for hybrid retrieval during the Semble interoperability investigation. The objective was not that hybrid always ranks the direct answer better. Different search methods can independently return the same answer, while returning different additional Knowledge Positions. Both can therefore be strong searches but excellent JITK retrieval: additional source-backed positions can expose relations, implications, contradictions, transferable structures and promising avenues the intelligence otherwise would not consider. This can deepen the resulting answer and improve task-specific understanding. The knowledge representation and composition of available computational capabilities are the innovation; implementing novel constituent algorithms is not a requirement.

A strong answer is more likely than not to be correct and includes additional context sufficient to support an informed answer. This is the baseline for strong retrieval and reasoning, not a claim of calibrated probability or certainty. Context is already part of a strong answer; excellent JITK is distinguished by the further useful knowledge that expands the intelligence's understanding beyond what it would otherwise consider. Treat direct-answer quality (including supporting context) and expansive knowledge value as distinct evaluation dimensions. Compare direct evidence accuracy/completeness, additional distinct verified evidence and relationships, useful newly discovered implications or questions, demonstrated changes in the intelligence's understanding and depth of answer, irrelevant/redundant context, time and token cost. A new KP ID alone is not new knowledge; compare actual source spans, identities and provenance. Do not reward raw hit counts, fabricated links, gratuitous breadth, or method participation for its own sake. Two equally strong direct answers can differ substantially in expansive value. An additional method is useful when its marginal contribution justifies the cost, even if it does not improve immediate answer accuracy. No fixed sequence or compulsory method set; explicit individual methods remain appropriate. This is an implementation evaluation clarification of existing SDF 1.6.1 expansive working knowledge and MCP-14, not a new SDF requirement or a claim that current runtime produces these outcomes.

Operational acceptance of default hybrid: replay the same broad design and maintenance questions under matched corpus/bounds; compare individual and combined results and method contributions; verify returned distinct evidence; assess direct-answer quality separately from the additional knowledge actually used. Record where the additional knowledge changes understanding or the next inquiry. No external substitution for the intended live-domain test.

### Focused correction PR #23

**Retained implementation example (2026-12-14).** The previous text-coverage test loaded original body columns merely to detect missing text. The corrected native existence predicate projects an ID and LIMIT 1, preserving explicit coverage disclosure. Actual code — [retrieval.py](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/8077896d3fb0866bc5e193d2e711918c655be934/knowledge-positions/research/ladybug/retrieval.py):

```python
    def check_native_text_coverage(m):
        if m not in ('lexical','fuzzy','token_overlap'): return
        # These existing column-only methods cannot inspect non-persisted native
        # reference text. Ranked explicitly reads and verifies original content.
        rows=k.q("MATCH (n:JItem),(s:JNative) WHERE s.id=n.nativeId AND n.active=true AND n.kind='source' AND n.sourceKey STARTS WITH $p AND s.sourceText IS NULL RETURN n.id LIMIT 1",p=prefix)
        if rows:
            limitations.append(m+' native text not present in columns; use ranked')
```

This reduces unnecessary data movement; the live buffer exhaustion cause is still unconfirmed.

Native general-discovery guidance now recommends the existing default hybrid without caller-side algorithm selection. Native text-coverage checks no longer fetch entire original body columns simply to detect missing text. Wide audit record projection is paged by canonical ID while preserving whole-source observation caching and verification. Retrieval failures carry constituent phase labels. The real native Linux regression run [48670817012](https://github.com/l00p3rl00p/quatrus-scratchpad/actions/runs/48670817012) checked exact code revision 262c3f9d0ade89efba7c7c33c655d7bd21114b47, actual Rust extractor, Ladybug and installed semantic model: audit grouping and projection parity, Touch 1 profiles/default hybrid via native MCP, and operational recovery all passed. These tests do not establish that the live Mac buffer-pool failure is fixed, or that current ChatGPT catalog accepts all native methods. Live gateway source is the existing hosted project; its historical repository snapshot is not the deployment authority. No live database reset, source substitution or deployment was performed.


## 2026-12-14 — PR #23 installation recovery: exact owner, exact dependencies, actual user journey

**Disposition: APPLIED / VERIFIED for the failed installation and Knowledge routing journey; not whole-corpus certification.** Owner-local installation of [8077896](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/8077896d3fb0866bc5e193d2e711918c655be934) (0.6.34rc5) succeeded with the existing Knowledge and Handar files, ports and client registrations retained. The human terminal report and subsequent ChatGPT native source inventory are the evidence; the full private terminal log is not committed.

| Observation and cause | Correction and prevention | Evidence |
| --- | --- | --- |
| INSTALLATION — Semble was tested at 0.9.0 but declared without a version constraint. The PR #23 install resolved an incompatible API and failed importing DEFAULT_SPARSE_MODEL_NAME. | Pin the exercised dependency ([5756b34](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/5756b34bbf0f8c5a8a70d71437eaf6e1379b1907)); test the actual resolved installation environment and provisioning/API calls, not merely a previously working development environment. Record resolved versions and model artifacts; review dependency upgrades deliberately. | Actual Mac: Semble 0.9.0 ready, Model2Vec 0.12.1, static semantic profile verified. |
| IMPLEMENTATION — owner-to-owner verification called workspace-wide list_projects, which can reenter the original owner and recursively traverse the workspace. It also required a singleton result from an intentionally multi-project operation. Local initialize/readiness could succeed while Knowledge was unavailable through Handar. | [8077896](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/8077896d3fb0866bc5e193d2e711918c655be934): advertise the actual bound native authority as owner_project in capabilities; validate identity, exact binding and contract; use that authority directly. Legacy non-workspace owners may use their local singleton project list only. Do not use discovery, catalog enumeration or another database as an identity handshake. | Before: hosted timeout and invalid_scope/database_unavailable despite both local listeners reporting ready. After: Handar → Knowledge list_sources completed in 0.249 s, 251 sources, no errors. |
| IMPLEMENTATION — installation probe selected projects[0] from a workspace catalog rather than the selected owner's actual project. Passing or failing another domain cannot establish selected-domain acceptance. | [8077896](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/8077896d3fb0866bc5e193d2e711918c655be934): probe the bound owner_project, not catalog ordering or a guessed default. Keep default selection, file identity, native project authority and workspace enumeration distinct. | Actual install reported Shared MCP bound project: jitk-knowledge; 246/251 sources searched, five exact excerpts, source_changed limitation; exit 0. |
| IMPLEMENTATION — retrieval probe discarded underlying error codes; operator received a generic exception and was asked repeatedly to reinstall. | [b375850](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/b375850ba83cbd14a9f047ba5a367c9817dede9f): report bounded protocol error codes, outcome and data presence without original excerpts or credentials. Diagnose current state before changing it; give the operator one coherent, evidence-producing package when local execution is required. | Actual repair package ran ordinary keep upgrade plus existing diagnostics; no reset, re-ingestion, new gateway or credential change in this repair. |

**Operational acceptance evidence (owner log, Dec 14 local / Dec 15 UTC):** both managed services ready; two owner configurations with no duplicate ports or database paths; direct capabilities, project discovery, source inventory and summary succeeded for both owners. Knowledge retained 251 admitted sources (41 ingest, 210 reference, zero pending admission). Workspace catalog completed in 5.524 s; Knowledge advertised as shared and available. Independently, ChatGPT list_sources_ladybug explicitly scoped to jitk-knowledge returned completed, 251 sources, zero operation errors and zero pending admission.

**Regression gate:** before promoting future installer, dependency, owner identity or routing changes, run the existing installer probe tests and real reciprocal-owner suite (tests/test_workspace.py), including concurrent capabilities, list_projects, cross-domain sources, catalog and exact binding checks; use two distinct authorities with workspace enabled. Execute the ordinary upgrade on a representative existing populated target with the actual resolved dependencies, prove direct selected-owner retrieval and remote cross-owner retrieval via the existing gateway, and verify database/source counts and preserved registration. Also exercise fresh-install/default selection separately, dependency/API failure before disruption, clear diagnostic output and recovery of the prior working service on failed promotion. Failures and unexecuted gates must be disclosed, not marked green. The reciprocal-owner regression was extended in [8077896](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/8077896d3fb0866bc5e193d2e711918c655be934); its separate automated run has not been observed. Actual owner journey and live read above did pass. Transactional installation rollback/preflight improvements beyond these fixes remain unverified; documentation is not an implementation of rollback.

**Boundaries:** The initial default domain is created only on a truly empty ordinary installation, not because a configured domain is inaccessible. Do not treat default name, local ready, source_changed, a busy owner or a timeout as evidence of corruption. The earlier native crash/reconstruction and buffer-pool investigation have different, incompletely established causes; this routing repair does not prove those resolved. Five sources were excluded from ranked coverage; diagnostics showed two currently blocked Knowledge sources and 17 Handar source-access blocks (different measures, not interchangeable). Bhakta Vintage Society reported database_busy in the local catalog; background enrichment was still working; no full audit or Semble retrieval-quality benchmark was run. Dropbox remains deferred. No new SDF requirement, alternate storage, artificial algorithm restriction or gateway redesign is justified by this incident.

### Actual code and engineering mechanisms (not a checklist)

The code below is extracted from the failing or corrected Git revisions. Omitted surrounding code is explicitly identified; examples are not replacement files. Historical examples use the repaired runtime at 8077896 unless a different revision is linked. Do not confuse a source-level mechanism with an independently replayed historical test.

#### 1. Dependency resolution: the tested API was not the installed API

The observed error was `ImportError: cannot import name 'DEFAULT_SPARSE_MODEL_NAME' from 'semble.utils'`. The successful experiment used Semble 0.9.0, but the package declared no version. The failed install's exact resolved Semble version was not captured. The actual [dependency correction](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/5756b34bbf0f8c5a8a70d71437eaf6e1379b1907) is:

```diff
 model2vec[sparse]>=0.12.1
-semble
+semble==0.9.0
```

The unchanged provisioning import requires both constants:

```python
from semble.utils import DEFAULT_MODEL_NAME,DEFAULT_SPARSE_MODEL_NAME
```

Both exist in [upstream Semble v0.9.0](https://github.com/MinishLab/semble/blob/v0.9.0/src/semble/utils.py). The repair selected the previously exercised dependency rather than inventing a compatibility shim or replacing the algorithm. Mac output subsequently reported Semble 0.9.0 ready and Model2Vec 0.12.1. This proves the provisioning fix; it is not a full transitive lock or Semble search-quality test.

#### 2. Routing: a workspace catalog was mistakenly used as a bound-owner identity

Before — [workspace.py](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/b375850ba83cbd14a9f047ba5a367c9817dede9f/knowledge-positions/research/ladybug/workspace.py#L220-L228):

```python
            projects=call('list_projects',{})
            rows=projects.get('data',{}).get('projects',[])
            if projects.get('outcome')!='completed' or len(rows)!=1 or not isinstance(rows[0].get('project'),str) or not rows[0]['project'].strip():
                raise WorkspaceError('database_unavailable','Native owner did not verify one exact project authority')
            yield rows[0]['project'],call
```

The target's existing `list_projects` handler actually enumerates its workspace, including peers. Relevant excerpt from [mcp_seam.py](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/8077896d3fb0866bc5e193d2e711918c655be934/knowledge-positions/research/ladybug/mcp_seam.py#L1321-L1330):

```python
        if op=='list_projects':
            if self.workspace is not None and self.workspace_authorized():
                rows=self.workspace.inventory()
                projects={self.project()['project']}
                projects.update(row['project'] for row in rows if row.get('available') and row.get('project'))
                unavailable=[{'name':row['name'],'reason':row.get('error','database_unavailable')} for row in rows if not row.get('available')]
                return done,{'projects':[{'project':name} for name in sorted(projects)],
                             'coverage':{'complete':not unavailable,'unavailable':unavailable,'basis':'verified authorized native workspace scopes'}}
            return done,{'projects':[self.project()]}
```

Derived call graph (source analysis, not a captured trace):

```text
Handar inventory → verify Knowledge owner → Knowledge list_projects
  → Knowledge inventory → verify Handar owner → Handar list_projects → …
```

This was defective even without recursion: a correct multi-project catalog cannot satisfy the old singleton requirement. A local initialize could succeed while the actual routed operation returned database_unavailable. No data reconstruction can fix this control flow.

After — [mcp_seam.py](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/8077896d3fb0866bc5e193d2e711918c655be934/knowledge-positions/research/ladybug/mcp_seam.py#L1302-L1304) adds the following field to the existing capabilities dictionary (field excerpt, not the whole dictionary):

```python
'owner_project':self.project()['project'],
```

The underlying native authority remains the existing `project()` method:

```python
def project(self): return {'project':self.k.authority}
```

After — [workspace.py](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/8077896d3fb0866bc5e193d2e711918c655be934/knowledge-positions/research/ladybug/workspace.py#L220-L240) uses that field **after** the existing binding, implementation-version, framework and record-contract checks:

```python
            # The bound owner advertises its actual native authority in the
            # immutable capability handshake. Workspace-wide list_projects
            # can call this owner back recursively and is not an identity probe.
            project=caps.get('data',{}).get('owner_project')
            if project is None and caps.get('data',{}).get('workspace',{}).get('enabled') is False:
                # Legacy non-workspace owners have only a local project list.
                projects=call('list_projects',{})
                rows=projects.get('data',{}).get('projects',[])
                if projects.get('outcome')=='completed' and len(rows)==1:
                    project=rows[0].get('project')
            if not isinstance(project,str) or not project.strip():
                raise WorkspaceError('database_unavailable','Native owner did not verify one exact project authority')
            yield project,call
```

The non-workspace compatibility branch is explicitly guarded. Workspace owners no longer call catalog discovery to establish identity, and no binding or authorization check is removed. The actual Handar → Knowledge request after repair took 0.249 s and returned 251 registrations without errors. This establishes the corrected journey, not the exact historical recursion depth or duration.

#### 3. Installer: selecting the first catalog item verified the wrong domain

Before — [install_probe.py](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d47549f5a8a9fb96f6f78b2a7032e78db2222a17/knowledge-positions/research/ladybug/install_probe.py#L104-L111):

```python
            projects = await session.call_tool('list_projects_ladybug', {})
            if projects.is_error or not projects.structured_content or projects.structured_content.get('outcome') != 'completed':
                raise RuntimeError('Shared MCP project discovery failed')
            project = projects.structured_content['data']['projects'][0]['project']
            result = await wait_ranked(session, {'scope': {'project': project}, 'query': 'installation verification', 'method': 'ranked', 'options': {'limit': 5}})
```

After — [install_probe.py](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/8077896d3fb0866bc5e193d2e711918c655be934/knowledge-positions/research/ladybug/install_probe.py#L100-L117); the capability call is now unconditional, and the existing semantic-profile check remains between capability validation and project selection:

```python
            capability = await session.call_tool('capabilities_ladybug', {})
            if capability.is_error or not capability.structured_content or capability.structured_content.get('outcome')!='completed':
                raise RuntimeError('Shared MCP capability verification failed')
            data=capability.structured_content.get('data',{})
            # Existing semantic-profile check omitted here.
            # Verify the installed bound owner, not the first alphabetically
            # sorted project from a workspace-wide catalog.
            project=data.get('owner_project')
            if not isinstance(project,str) or not project.strip():
                raise RuntimeError('Shared MCP bound project authority missing')
            print(f'Shared MCP bound project: {project}')
            result = await wait_ranked(session, {'scope': {'project': project}, 'query': 'installation verification', 'method': 'ranked', 'options': {'limit': 5}})
            print(retrieval_message(result))
```

The probe obtains the actual bound authority from the selected native owner. It does not assume that a database filename, default pointer or first alphabetically listed project is authoritative. Mac output now explicitly identifies jitk-knowledge; five exact excerpts from 246/251 sources and exit 0 demonstrate the corrected selected-owner test.

#### 4. Diagnostics: native failure information was discarded

Before — [install_probe.py](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d47549f5a8a9fb96f6f78b2a7032e78db2222a17/knowledge-positions/research/ladybug/install_probe.py#L39-L42):

```python
    if not isinstance(data, dict) or errors != []:
        raise RuntimeError('Shared MCP retrieval failed: operation errors or missing result data; inspect live MCP')
```

After — [b375850](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/b375850ba83cbd14a9f047ba5a367c9817dede9f), same failure branch:

```python
    if not isinstance(data, dict) or errors != []:
        # Report bounded protocol error codes, not source paths, excerpts, or credentials.
        import re
        codes = sorted({e['code'] for e in errors
                        if isinstance(e, dict) and isinstance(e.get('code'), str)
                        and re.fullmatch(r'[a-z][a-z0-9_]{0,79}', e['code'])}) if isinstance(errors, list) else []
        state = outcome if outcome in ('completed','no_op','accepted','running','partial','failed','blocked','unsupported','unknown') else 'unavailable'
        raise RuntimeError(f'Shared MCP retrieval failed (outcome={state}; error_codes={",".join(codes) or "unavailable"}; data_present={isinstance(data, dict)}); inspect live MCP')
```

The condition still rejects failed results. Only known outcome names and bounded protocol error codes are emitted; raw response bodies, credentials and evidence are not printed. The diagnostic fix is not an error suppression or a substitute for fixing routing. Live MCP supplied invalid_scope/database_unavailable during diagnosis; the successful installer did not exercise the new exception branch.

#### 5. Regression: actual reciprocal owners, not a singleton catalog fixture

The existing native two-owner regression was extended in [tests/test_workspace.py](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/8077896d3fb0866bc5e193d2e711918c655be934/knowledge-positions/research/ladybug/tests/test_workspace.py#L312-L326) with simultaneous capabilities and project discovery, retaining the real cross-owner source checks:

```python
            one,two=pair(('alpha','capabilities',{}),('beta','capabilities',{}))
            assert one['owner_project']=='alpha' and two['owner_project']=='beta'
            one,two=pair(('alpha','list_projects',{}),('beta','list_projects',{}))
            for result in (one,two):
                assert {row['project'] for row in result['projects']}=={'alpha','beta'},result
            one,two=pair(('alpha','list_sources',{'scope':{'project':'beta'}}),
                         ('beta','list_sources',{'scope':{'project':'alpha'}}))
            assert one['database_binding']==database_binding(paths['beta'])
            assert two['database_binding']==database_binding(paths['alpha'])
```

This is actual committed regression code; its new automated execution has not been observed. The actual Mac and ChatGPT journey did pass. Do not equate these two forms of evidence.

### Native Rust deployment — committed lock and reusable build cache (2026-12-19)

- **Observed failure:** the Mac upgrade at `09045d2` refused to build because `cargo build --locked` could not reconcile the committed Cargo.lock. The earlier macOS build had compiled successfully using a generated lockfile, but its attempted Git push failed DNS resolution. The exact generated lock artifact was recovered, verified, and committed as [c0833e0](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/c0833e096f2ca289ab0657df3dfa8f93bd1e7b5d). A successful build of an uncommitted dependency graph is not deployment evidence.
- **Applied standard:** invoke the existing manual-only [Ladybug Rust build workflow](../../../../.github/workflows/ladybug-rust-read-build.yml) when a candidate is ready for deployment. Do not skip this workflow, duplicate it, or issue a deployment command before validating the exact candidate revision. Intermediate pushes do not trigger builds. The workflow validates the committed lock before compiling the runtime and shared Rust crates. Never silently resolve dependencies during installation. If a lock repair is required, produce an artifact, commit it through the normal development path and validate the resulting exact source revision before handing the human an upgrade command. CI credentials need not write to the repository.
- **Build reuse:** preserve the existing Cargo target location, keep incremental compilation enabled and compile the application and its dependency graph together. Never clean, move the cache or rebuild unrelated components by default. The existing upgrade script reports the target directory and toolchain, and retains Cargo fingerprint invalidation diagnostics and build timings in the target directory. A changed dependency, compiler, feature graph or cache location can still require compilation; establish the actual reason from diagnostics, not inference. Use a verified published platform binary when the release process supports it.
- **Acceptance:** the existing macOS workflow must pass with the committed lock, publish the binary and show repeat-build reuse; live owner and MCP validation remain the final upgrade boundary. Do not send the human another command solely because a script-only change was committed while a valid current build is running.
