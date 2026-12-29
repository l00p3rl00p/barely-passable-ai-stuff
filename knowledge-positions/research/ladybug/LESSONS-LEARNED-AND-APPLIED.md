# Ladybug — lessons learned and applied

This is the accumulated engineering understanding gained from implementing and operating Ladybug for JITK. It is organized by lessons, not releases. Each lesson explains what changed in our understanding, how it was applied, and what the evidence establishes. The [complete historical record](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md) preserves the original observations, exact code examples, immutable diffs, measurements and qualifications. Current operating instructions belong in the [runbook](RUNBOOK.md), [release record](../../RELEASE-1.md) and [roadmap](../../ROADMAP.md); portable lessons also belong in the [SDF implementation lessons](../../SDF/IMPLEMENTATION-VERIFICATION-AND-LESSONS.md).

## 1. Preserve the mission and the intended authority

**Learned.** The database is a disposable projection, not the knowledge itself. Protect original sources, canonical identities and accepted discoveries, not incidental implementation arrangements. A user-selected database is an authority, not a suggestion. Knowledge retrieved from another authority may be useful but cannot establish the state of the intended one.

**Applied.** Exact project selection, canonical naming, source identity and version checks replaced implicit default selection and available-copy routing. Copied authorities are diagnosed separately from ordinary retrieval. Cross-domain investigation combines evidence at the point of use without merging authority or permissions. Routine Refresh restores verified access without inventing discoveries or undoing deliberate resets.

**Evidence and evolution.** The early default-name and one-owner corrections established exact selection; later reciprocal-owner and copied-authority tests exposed why a workspace catalog is not a bound-owner identity. PR #23 corrected both routing and the installer probe: use the native owner_project, not the first catalog entry. The actual Handar-to-Knowledge request returned 251 registrations in 0.249 s; the Mac probe returned five exact excerpts from 246/251 sources. The new automated reciprocal-owner regression was committed but its execution was not observed in that record. See [Original engineering evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L18-L38), [Original engineering evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L60-L107), [Original engineering evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L459-L514), and [actual before/after code and regression](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L699-L862).

## 2. Verify the intended outcome, not an adjacent success

**Learned.** Installation is not operational readiness; authentication is not authorization; source discovery is not admission; admission is not retrieval; a successful tool response is not useful knowledge delivery. These are manifestations of one lesson: evidence at an intermediate boundary cannot certify the intended outcome.

**Applied.** Exercise the actual installer, selected native runtime, real original sources and complete user journey. Separate package, runtime, deployment, source currency, retrieval and mutation acceptance. Report partial evidence as partial. Check actual capability discovery rather than inferring it from package metadata. Preserve independent review and negative tests.

**Evidence and evolution.** The public installer initially selected main even when obtained from a candidate branch. The correction selected and verified the exact release ref before modifying installation state. Actual isolated install/reinstall retained seven canonical records and retrieved the original; Linux standalone acceptance did not certify Mac supervision. Later PR #23 found a dependency API mismatch and wrong-domain probe despite earlier component success. The December 19 gateway deployment preserved binding and reported Rust 0.7.0-alpha.1; listing and audit succeeded, but retrieval was partial and the full catalog and controlled write/read-back remained unverified. See [Original engineering evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L115-L122), [Original engineering evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L131-L138), [Original engineering evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L285-L318), [Original engineering evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L410-L419), [Original engineering evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L682-L868).

## 3. Preserve source fidelity while improving the delivery mechanism

**Learned.** A parser, serializer, emitter, writer and retrieval resolver have different responsibilities. Resource exhaustion or inaccessible originals do not justify replacing the source, dropping observations, changing canonical identity or claiming corruption.

**Applied.** Stream the same native values and canonical digest; reject truncated output. Acquire authorized original bytes once, preserve exact locator/version and verify source currency. Use the existing provider access and universal extractor. Reference-mode retrieval resolves native observations against the pinned original rather than decoding compressed Office bytes as text or inventing offsets. Refresh reconciles changed mutable references and protects immutable selectors and accepted evidence.

**Evidence and evolution.** The Office serializer was killed at about 6.1 GiB peak RSS. The lossless correction completed the original 505,450-byte DOCX at about 1.16 GiB in 7.78 s; complete output equivalence was tested on controls. The native writer admitted 211,371 positions and 211,370 containment relationships in 124.6 s; reopened reference retrieval passed. These are one-document measurements, not universal performance claims. Later live Dropbox admission and retrieval demonstrated separate provider authorization and original-currency boundaries. See [Original engineering evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L39-L59), [Original engineering evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L101-L107), [Original engineering evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L123-L138), [Original engineering evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L395-L403), [Original engineering evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L420-L428); [serializer correction](https://github.com/l00p3rl00p/quatrus-scratchpad/commit/6d175a657f35d73a8fce7652f5f8de8407fa93f2), [native correction](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/ec798621c2503f8fd1d16eaa526fedc584b40bbc).

## 4. Use native capabilities; constrain only demonstrated conflicts

**Learned.** The portable knowledge contract does not prescribe a connection count, global request serialization, transaction partition or language. Native constraints are engineering facts, not universal architecture requirements. Measure the actual bottleneck before changing the design.

**Applied.** Retain one native file owner where required, while using independent native request snapshots, scoped connections and native bulk operations. Scope Arrow COPY connections over the complete transaction and release them at the terminal boundary. Overlap independent acquisition and reads; serialize demonstrated publication conflicts. Preserve graph finalization and atomic enrichment boundaries.

**Evidence and evolution.** Persistent Arrow plans retained allocations across transactions. In a paired 25,000-row test, peak RSS fell from 895.24 to 154.52 MiB with identical checkpointed allocation; the scoped run also committed 75,000 rows. Native snapshot testing retained seven records while a writer committed seven more. In a held-acquisition HTTP fixture, corrected evidence calls completed in 38 ms while the old path did not finish within two seconds. Cancellation and finalization tests exposed additional real boundaries; production latency and the cause of earlier ingress failures were not established. See [actual transaction code and measurements](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L230-L284), [Original engineering evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L328-L394).

## 5. Treat interruption as an unknown outcome until reconciled

**Learned.** Transport failure, cancellation, native interruption and transaction outcome are distinct. Retrying a timed-out write can repeat a committed operation. Readiness is not a full audit.

**Applied.** Use exact scoped receipts, native inventory and read-back before replay. Keep durable mutation intent and terminal outcomes distinct; preserve unknown outcomes when evidence is missing. Poll long-running audits and retrieval using their original operation identity. Keep cancellation local to its connection and hold resource permits until actual work exits. Separate acquisition, queue, native execution, materialization and transport clocks.

**Evidence and evolution.** A two-document Dropbox admission completed after the cloud connector's 120-second timeout; the original receipt and native inventory established 422,186 positions. A later live full-domain audit returned invalid MCP JSON; a separate scale test demonstrated wire expansion but did not establish the live cause. Native tests demonstrated receipt availability before unrelated acquisition finished and cooperative cancellation. Later audit work reduced redundant passes and distinguished inaccessible originals from payload mismatch. See [Original engineering evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L108-L114), [Original engineering evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L127-L130), [Original engineering evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L363-L394), [Original engineering evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L404-L409), [Original engineering evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L515-L567).

## 6. Retrieve knowledge for intelligence, not hit counts

**Learned.** Different methods can independently answer the same question while exposing different additional knowledge. The value of composite retrieval includes relations, contradictions, implications, transferable structures and discoveries useful to later questions. Resonance records useful experience, not authority or factual agreement.

**Applied.** Combine supported methods according to the investigation; retain provenance and distinguish evidence from leads. Preserve broad discovery and bounded continuation rather than treating a limit as a complete search. Extend working sets without manufacturing relations. Reinforce only independently retrieved and actually useful knowledge. Keep query-side and stored profile inputs semantically compatible; do not allow misleading filenames to dominate original evidence.

**Evidence and evolution.** In 96 paired randomized searches, broad discovery surfaced later-question evidence in 24 cases that known-source filtering lost. A corrected matched 16-scenario experiment produced ten immediate answers and seven later-question findings. Native continuation paged 303 fixture hits without duplicates using two original reads; live Handar retrieval returned 20 passages from 230 matches across two originals, not the entire manuscripts. Later profile-input and hybrid corrections refined the mechanism. These experiments do not prove universal ranking superiority or production latency. See [Original engineering evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L79-L94), [Original engineering evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L139-L188), [Original engineering evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L319-L327), [Original engineering evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L429-L495), [Original engineering evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L568-L615), [Original engineering evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L634-L681).

## 7. Enrichment must add useful access without manufacturing knowledge

**Learned.** Canonical position count is not a quota for vectors, model calls or touches. Deterministic integrity is necessary but does not prove semantic entailment. A genuine quotation can still be irrelevant to a proposed claim.

**Applied.** Assess pending positions after whole intake; write useful missing deterministic access only. Preserve canonical positions, mark successful no-ops, resume interrupted work, and distinguish first assessment from repair. Require actual original lexical tokens for vector eligibility; preserve group-only access. Keep evidence-qualified intelligence enrichment distinct from deterministic projection repair.

**Evidence and evolution.** The 136-case extractor matrix assessed 1,390 positions without changing canonical count or reference storage. A live investigation reproduced an explicit enrichment path that promoted a misleading filename and a separate Touch 2 case that accepted irrelevant genuine evidence. The deterministic eligibility correction addressed the first; semantic poisoning remains a distinct unresolved trust question. Live Markdown grouping confirmed 167 positions at Touch 1, not universal parser completion. See [Original engineering evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L139-L188), [Original engineering evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L395-L403).

## 8. Make ordinary operations ordinary; keep diagnostics truthful

**Learned.** An incidental privilege, packaging or deployment mismatch must not turn routine knowledge work into administration or redesign. Diagnostics should identify the actual failing boundary without leaking secrets or suppressing failure.

**Applied.** Reuse the existing installer, authenticated gateway, provider access and owner lifecycle. Restore configured inactive owners as well as active ones; verify each exact binding. Distinguish catalog discovery, client metadata, native capability, package version and live runtime. Keep secrets local. Report bounded native error codes, database identity and execution phase. Refresh is routine nondestructive maintenance, not a reset or intelligence operation.

**Evidence and evolution.** Clean Linux registration and owner recovery tests established the mechanism but not Mac launchd acceptance. Later Mac PR #23 recovery identified Semble dependency resolution, recursive catalog routing, wrong-owner verification and discarded error codes. The actual corrected journey passed; the exact failed Semble version and automated execution of the newly committed regression were not captured. See [Original engineering evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L18-L38), [Original engineering evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L95-L107), [Original engineering evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L123-L126), [Original engineering evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L189-L229), [Original engineering evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L324-L327), [Original engineering evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L420-L436), [Original engineering evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L554-L571), [actual failing and corrected code](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L699-L862).

## 9. Apply existing lessons to the current task before creating another lesson

**Learned (2026-12-21).** A baseline task exposed a failure of intent preservation: the requested work concerned the selected fresh database, barely-passable-ai-stuff-baseline, but the agent investigated tools and repository files instead of establishing and updating the relevant stored Knowledge Position. Recording a lesson in Markdown is not applying it in the database. This is the same authority and outcome-verification failure described in lessons 1 and 2, now observed at the agent execution boundary.

**Application.** Use the selected database and its supported knowledge operations. For the deliberately independent baseline, do not use existing databases or the MCP. Find the relevant stored position, write the intended lesson and read it back. Do not substitute filename discovery, file existence or a repository edit for that outcome. Preserve the human's baseline milestones and verification boundary.

**Evidence and limit.** The supplied December 21 incident report states that an accidental Markdown entry was removed and that baseline search and update were not verified. This establishes a reported process failure, not its underlying model or runtime cause. The application above is a required correction in behavior, not a claim that it has already been executed. This documentation rewrite does not mutate the baseline database.

## Maintaining this log

Extend the relevant lesson when new evidence deepens, qualifies or contradicts it. Add a new lesson only when the understanding is genuinely distinct. Preserve the actual failing mechanism, corrected code or immutable diff, measured effect and unresolved uncertainty. Keep release chronology, operational procedures and raw test evidence in their existing records; link them here rather than duplicating them. Distinguish observed, applied and verified throughout. Do not convert a hypothesis into an applied lesson or an isolated result into production certification.

## Historical reference compatibility

The following legacy headings remain as navigation anchors for existing repository references. They point to the original immutable evidence, not duplicate lessons.

## Installation and operational readiness (0.6.3–0.6.9)

[Historical evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L18).

## Shared ownership and exact default identity (0.6.10–0.6.11)

[Historical evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L33).

## Remote source admission and private reference fidelity (0.6.21 → 0.6.22, 2026-12-01)

[Historical evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L39).

## 2026-12-01 — Refresh is routine, not an administrative or intelligence operation

[Historical evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L60).

## 2026-12-01 — Test the owner's mission, not the label on a credential

[Historical evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L69).

### Resonance is accumulated experience, not authority

[Historical evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L79).

### Segregate authoritative knowledge; aggregate evidence at the point of use

[Historical evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L84).

### Discovery and source transfer (2026-12-01)

[Historical evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L88).

### Simplify the operational lifecycle — 2026-12-01

[Historical evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L95).

### Source access before parsing — 2026-12-01

[Historical evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L101).

### Database status is not a loopback readiness probe — 2026-12-01

[Historical evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L108).

### Installation execution is not source-freshness acceptance — 2026-12-01

[Historical evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L115).

### Secure credential prompt can block; keep the secret local — 2026-12-01

[Historical evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L123).

### A cloud scan timeout is not a failed admission — 2026-12-01

[Historical evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L127).

## Native retrieval and MCP-owned guidance — 2026-12-01

[Historical evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L131).

### Automatic Touch 1: assess all, write only useful missing access (2026-12-01)

[Historical evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L139).

### Actual contract, whole intake, bounded retrieval — 2026-12-01

[Historical evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L143).

### Bounded result continuation and evolving investigation — 2026-12-01

[Historical evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L150).

### Post-upgrade Touch 1 eligibility and knowledge integrity — 2026-12-01

[Historical evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L156).

### Managed owner recovery and readiness (0.6.29 — 2026-12-01)

[Historical evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L189).

### Native Arrow transaction lifetime (0.6.30 — 2026-12-01)

[Historical evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L230).

## Installer release selection — ORT correction (2026-12-01)

[Historical evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L285).

### Expansive intelligence, not hit counting — 2026-12-01

[Historical evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L319).

### Gateway request amplification and prompt-led intuition — 2026-12-01

[Historical evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L324).

### Native request concurrency (0.6.31 — 2026-12-01)

[Historical evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L328).

### Concurrent intake, interruption, diagnostics and receipt boundaries (0.6.32 — 2026-12-01)

[Historical evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L363).

### HTML context load and parser-specific grouping verification — 2026-12-02

[Historical evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L395).

## 2026-12-02 stabilization review — hold feature expansion

[Historical evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L404).

## Release 1 default promotion and documentation cleanup — 2026-12-02

[Historical evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L410).

## 0.6.33 — review coverage and reference lifecycle recovery (2026-12-06)

[Historical evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L420).

## Internal MCP upgrades — keep the ordinary upgrade ordinary (2026-12-07)

[Historical evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L429).

## 0.6.34rc2 — operational retrieval recovery (2026-12-07)

[Historical evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L437).

### 0.6.34rc2 addendum — red-team corrections and hybrid retrieval quality (2026-12-07)

[Historical evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L459).

## 0.6.34rc3 — database names and copied authorities (2026-12-07)

[Historical evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L496).

### 0.6.34rc3 — independent merge review (2026-12-07)

[Historical evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L506).

## Database health review — audit memory and false mismatches (2026-12-07)

[Historical evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L515).

### Follow-up — live logs, warm owner and nightly Refresh (2026-12-07)

[Historical evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L554).

### 2026-12-07 — Operator interruption is a native lifecycle acceptance test

[Historical evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L568).

## 0.6.34rc4 — proximity profile input without the source path (2026-12-07)

[Historical evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L572).

## 0.6.34rc4 — consolidated release: where the three changes meet (2026-12-08)

[Historical evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L616).

### 0.6.34rc3 — closeout record (2026-12-08)

[Historical evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L625).

## 2026-12-08: reference retrieval and open release state

[Historical evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L634).

### Independent rc5 consolidation review (2026-12-08)

[Historical evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L647).

## 2026-12-10 — Why composite retrieval exists (owner clarification)

[Historical evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L655).

### Focused correction PR #23

[Historical evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L663).

## 2026-12-14 — PR #23 installation recovery: exact owner, exact dependencies, actual user journey

[Historical evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L682).

### Actual code and engineering mechanisms (not a checklist)

[Historical evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L699).

#### 1. Dependency resolution: the tested API was not the installed API

[Historical evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L703).

#### 2. Routing: a workspace catalog was mistakenly used as a bound-owner identity

[Historical evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L721).

#### 3. Installer: selecting the first catalog item verified the wrong domain

[Historical evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L788).

#### 4. Diagnostics: native failure information was discarded

[Historical evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L820).

#### 5. Regression: actual reciprocal owners, not a singleton catalog fixture

[Historical evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L844).

## 2026-12-19 — Q JITK gateway 0.6.29 deployment

[Historical evidence](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/d5785225048b3ac696905b635c8a18abfe90ca11/knowledge-positions/research/ladybug/LESSONS-LEARNED-AND-APPLIED.md#L863).

## 2026-12-28 — 0.7.0-rc.2: database_locked when two calls overlap

- **Observed:** RC2 installed and reported ready, but the first ordinary client calls failed with `database_locked: another native owner holds this database`. The installer's single readiness call could not show this.
- **Cause:** To avoid owning the database while idle, each MCP call opened the database for itself (`IdleMcp::call_tool`, from commit 7410bac7) and took an exclusive lock that does not wait (`Db::open`). Any call arriving during another was refused. Here the holder was a `lexical` search whose client had gone away; it was still running after more than 10 minutes. Alpha 1 kept one shared database open.
- **Applied:** Commit [bf55732a](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/bf55732a). Overlapping calls share the one open database, and the last call to finish closes it, so nothing is held while idle. A call that arrives during closing waits up to 2 seconds, then reports the lock. Do not delete the `.lock` file: it is not the fault, and removing it could let two owners write one database.
- **Verified:** On the live MCP, two rounds of four simultaneous calls succeeded, and `resonance_search` ran its four branches.
- **Still open:** A `lexical` search can outlive its client and run for many minutes. From the source, the background enrichment worker still opens the database separately, so calls may be refused while it runs; this has not been tested.
- **Lesson:** Ready is not usable. Accept a release only after several clients call it at the same time, and check that before changing how a database is opened or owned.
