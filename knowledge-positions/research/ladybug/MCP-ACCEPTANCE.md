# MCP operational acceptance — native skills
Historical baseline main d78405b38960d008c0cdd29f43cac391eb135348. The original candidate retained implementation 0.6.9 and declared SDF 1.4.0 pin; current SDF documentation is 1.5.0. Tested Python 3.12, MCP SDK 2.3.0, Ladybug 0.23.1, Arrow 26.0.1, NetworkX 3.7. No GitHub Actions.

The actual Q gateway reported native connection not configured (gateway 0.6.2, last native 0.6.1). No persistent corpus was available in the execution environment. The established Rust extractor checkout is private and was inaccessible to git clone; cargo was not available. No substitute parser or corpus was introduced. The following tests used a disposable, empty native Ladybug database and real installed executable. They are interface evidence, not corpus acceptance.

| Checklist | Observed status |
|---|---|
| MCP-01 | Partial: pinned SDK; negotiated legacy stdio 2025-11-25 and modern stateless HTTP 2026-07-28 discovery. Full section-level normative audit remains unverified. |
| MCP-02 | Partial: live tool discovery, typed schemas, annotations, capabilities, scope and structured errors exercised; actual evidence outputs await corpus. |
| MCP-03 | Partial: tools, resources, prompts, completions exercised via installed stdio; modern discovery and tool calls via HTTP. Subscriptions, pagination, cancellation, progress applicability not independently audited. |
| MCP-04 | Partial: independent stdio clients across restarts, HTTP discovery and skill call without session ID; real receipt replay across reconnect requires corpus. |
| MCP-05 | Partial: invalid scope, unauthorized maintain apply and HTTP unauthenticated 401; malformed HTTP metadata rejected. Remaining mutation and interruption tests unverified. |
| MCP-06 | Partial: advertised methods and graph algorithms present in live capability response. Real data exercise and full algorithm crosswalk unverified. |
| MCP-07 | Partial: actual hybrid request executed against empty database and disclosed incomplete signals; source-backed compound and multihop tests blocked. |
| MCP-08 | Partial: discovery guidance and ranked empty query tested; real-ranked relevance and evidence comparison blocked. |
| MCP-09 | Blocked: real graph query and coverage comparison require admitted records. |
| MCP-10 | Blocked: original knowledge base unavailable; no-skill cold client tested only on empty native database. No real investigative metrics inferred. |
| MCP-11 | Passed for this change: target explicitly loads generic skill, native resource and tool distribution, packaged copy, guidance and optional skill cue documented. |
| MCP-12 | No-go: partial and blocked requirements above. Full independent corpus acceptance not established. |

## Executed
- Baseline stdio protocol initialization, discovery, capabilities, project, hybrid empty query and invalid scope.
- Built wheel with both skill bundles sourced from the single generic skill directory and target folder; installed wheel into isolated venv.
- `PATH=<venv>/bin:$PATH python tests/test_mcp_skills.py`: passed cold discovery/search, authorization, skill dependency order, resource/returned-file byte equality and SHA-256, prompt/completion, empty activation, rejected fabricated feedback and reconnect stability.
- Modern HTTP: with valid bearer, protocol metadata and MCP method/name headers: server/discover, tools/list and native_skill tool returned HTTP 200 without session ID; missing bearer returned 401; missing mandatory metadata returned 400.
- Skill-aware resonance is the existing explicit source-evidence feedback, with a cue bound to the skill bundle digest. Positive feedback/recall requires a genuine successful source resolution and remains blocked for this run. No new storage, automatic reinforcement, or SkillOpt training.

To complete acceptance, run the same installed client against the intended populated JITK database (not a replacement), validate positive receipt, appropriate compound retrieval, independent source verification, graph, coverage and latency, and independently finish every remaining checklist item. Do not treat this partial report as conformance.

## Independent regression review — 0.6.7 to 0.6.9

Compared published revisions b80f6f6 and c342208. Parser, emitter, writer, enricher and core retrieval are unchanged. Independent installed stdio tests reproduced an explicit legacy database path being redirected to its canonical sibling. The correction preserves absolute bindings, lists actual paths and rejects ambiguous new registrations. A default unqualified selection still prefers the canonical database. The isolated binding test passed.

The review also found stale 0.6.7 skills surviving installation of renamed skills. The installer now checks the original release-owned file hashes, retires unchanged copies after successful replacement and stops on locally changed copies. Exercised with the actual 0.6.7 files and a modified copy. Empty compound list answers now return the same investigation guidance as empty ranked searches; the dependent skill cue includes its prerequisite digest. Rebuilt wheel and installed stdio suite passed. Native database ownership, busy-inventory failure and closed legacy rename were also independently exercised. Existing limitations remain: a single legacy database is renamed before action confirmation; fresh scanning requires the real shared extractor; full populated-corpus acceptance is unverified.


## Shared owner and canonical default — 0.6.10–0.6.11

0.6.10 commit `9dbd605700ff96ac4fa6520fab568500b4afafc0` added opt-in shared ownership over the existing loopback HTTP MCP. The native locking and consumer authorization boundaries remain intact; no parser, storage or SDF change.

- Installed real native database and two independent stdio clients forwarding over the actual authenticated HTTP transport: simultaneous initialization, tool discovery, capabilities, matching database and project, empty ranked retrieval, resource discovery and client reconnect passed.
- Missing and incorrect bearer rejected with HTTP 401; mode-0600 token; a competing direct CLI owner was blocked. Existing installed stdio skill integrity, scope, authorization, prompt/completion and reconnect tests passed.
- 0.6.11 corrects the surviving unprefixed default and tests fresh canonical selection, legacy-only refusal, closed migration preserving bytes, both-file binding and explicit absolute path selection.

Reproduce with `python tests/test_shared_mcp.py`, `python tests/test_mcp_skills.py` and `python tests/test_database_binding.py` against the installed release. These are interface tests on an isolated empty native database; no populated-corpus, Mac client or private cloud tunnel acceptance is claimed. MCP-12 remains no-go until its full requirements are observed.

## Shared-owner regression review (0.6.10 → 0.6.12)
Independent review of 9dbd605 reproduced three defects: clean dependency installation lacks httpx (SDK 2.3.0 uses httpx2); a copied valid token could route a proxy to another database; shared registration bypassed legacy-name collision rejection. Corrected the SDK transport import, authenticated exact-path binding on each shared HTTP request, same-release startup check and collision rejection. No database schema or knowledge processing changed.

Installed candidate in an isolated environment: actual simultaneous independent stdio proxies against one native database, unauthenticated and wrong-token rejection, competing owner rejection, reconnect, wrong-path rejection even with a copied credential, and direct stdio skill and database-binding regressions passed. Actual Codex CLI registration was verified in isolated CODEX_HOME. Claude CLI and live Mac/cloud connection were not available. Shared mode remains consumer-only; local administrative operations require an appropriate separate execution context after stopping the owner. Request handlers serialize synchronous database operations, so long queries can block other clients; no parallel native execution or cancellation performance is claimed. Populated-corpus acceptance remains outstanding.

## 0.6.13 — native service lifecycle

Executed in isolated Linux Python 3.12 environment: installed package,
database binding/registration collision regression, stdio skill and search
regression, two simultaneous authenticated shared MCP clients, actual
SIGTERM/restart of the same native database and port, duplicate native owner
rejection, and generated launchd/systemd definitions with stable per-database
identity and restart throttling. Installer shell syntax and Git whitespace
checks passed. The service definition tests mock service-manager calls;
this environment has no active systemd user bus and no launchd. Actual
service-manager registration, automatic crash restart, repeated Mac install,
populated-source retrieval, tunnel connection and full SDF-INSTALL-01
(including automatic rollback of updated runtime files) remain unverified.
No extractor, emitter, writer, enricher, schema or SDF changes.

## 0.6.15 — operator-owned database binding
Isolated installed-package tests passed for exact filename selection without
renaming, persistent operator-selected default, missing database rejection
without file creation, native scope discovery using non-default root and
authority, database provenance in MCP responses, generated service definitions,
stdio skill/search regressions and simultaneous shared clients on that original
non-default scope. Actual owner termination/restart and duplicate rejection
passed. No user-specific paths or names; no change to extractor, emission,
writing, enrichment or stored knowledge schema. Live Mac recovery, populated
source retrieval and full installer rollback remain unverified.

## 0.6.16 — guided operations and operational inventory

Guidance is read-only and stateless. The shared HTTP consumer returns four reset choices with false confirmation and actual authorization state; no administrative permissions widened. Snapshot regression covers retained source attachment after empty projection and ten daily backups with configuration separate. Existing source files and knowledge schema unchanged. Live Mac acceptance and full SDF conformance remain unverified.

## 0.6.20 independent persona and adversarial review (2026-12-01)

Reusable persona definitions: [MCP test personas](../../conformance/mcp-test-personas.md). The persona harness is deliberately not a runtime feature: run it through the packaged executable as documented in the conformance register. Three independent persona agents, a wiring auditor and a senior five-lens Doctor reviewed the actual running MCP and lifecycle findings. No live Mac or production database was modified.

Executed evidence: actual packaged console script / native Ladybug database / MCP SDK stdio / shared HTTP proxy; independent concurrent clients, incomplete coverage and no fabricated evidence, malformed/unauthorized/scope errors, confirmed reset replay/conflict and receipt after reconnect, live token removal/replacement denial. Actual native lifecycle chaos includes installer-lock rename and second-owner attempt during reset publication; both blocked. Actual installation-registration entrypoint preserves unrelated same-name registration, rejects nonnative file and unowned metadata companion. Independent actual CLI creation confirms newly created named databases have independent source roots/authorities. Native supervisor definitions/discovery and clean retirement tested via simulated OS commands. Existing owner version skew was reproduced; coordinated restart of other active Ladybug units is wired into installer, but real multi-owner native service manager upgrade remains unverified.

Known limits: no universal extractor executable in this environment; empty/native metadata fixture is not populated source-backed retrieval evidence. Physical Mac sleep/wake, real launchd clean build, first-source end-to-end and private hosted gateway remain unverified. Source-reconstruction preflight blocks missing extractor and allows registered remote selectors; failure during a later real populated MCP reconstruction is still a separate acceptance gap. Explicit same-user manipulation of both independent lock guards is outside ordinary lock rename recovery; don't claim protection against a fully privileged user. Full SDF acceptance is not established.
