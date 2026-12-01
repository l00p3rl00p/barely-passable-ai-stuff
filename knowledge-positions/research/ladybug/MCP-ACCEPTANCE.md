# MCP operational acceptance — native skills
Historical baseline main d78405b38960d008c0cdd29f43cac391eb135348. The original candidate retained implementation 0.6.9 and declared SDF 1.4.0 pin; current SDF documentation is 1.5.0. Tested Python 3.12, MCP SDK 2.3.0, Ladybug 0.23.1, Arrow 26.0.1, NetworkX 3.7. No GitHub Actions.

The gateway under test reported native connection not configured (gateway 0.6.2, last native 0.6.1). No persistent corpus was available in the execution environment. The established Rust extractor checkout is private and was inaccessible to git clone; cargo was not available. No substitute parser or corpus was introduced. The following tests used a disposable, empty native Ladybug database and real installed executable. They are interface evidence, not corpus acceptance.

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

## Scoped remote source admission — repair investigation (2026-12-01)

Baseline: the installed 0.6.21 native MCP authenticated and identified the correct database, and ordinary legacy `initialize`/tool/resource calls worked. Source admission failed in the native operation authorization seam and again at the native remote-scan authorization check; the restriction was independent of network/proxy transport. The existing gateway does not expose scan/rescan merely because the native SDK supports them. `server/discover` is not part of the negotiated older protocol and is independent of admission. The historical shared-owner consumer-only acceptance above refers to the original credential, not a claim about a separately granted admission credential.

Correction: keep the native database owner, approved SDK version, existing bearer validation and exact database binding. A distinct owner-provisioned, request-scoped bearer may grant scan/rescan for explicit remote locators; the original consumer credential retains its privileges, and no local operator/reset authority is conferred. The separate private Dropbox provider acquisition uses read-only API calls, allows only explicit provider IDs and pins the exact provider revision and content digest. It passes original bytes to the established native adapter in reference mode. See [runbook](RUNBOOK.md#scoped-remote-source-admission) for configuration and verification. This is not a new MCP authentication system or a change to the UKC/SDF record contract.

Executed build evidence: downloaded the official Rust toolchain (verified installer SHA-256), installed Rust 1.100.1, verified the four existing upstream extractor/serializer Git-blob pins at the pinned source revision, and ran the existing `native-adapter/build.sh` unchanged with `cargo build --locked --release`. The actual binary compiled and extracted a Markdown smoke document with three native Markdown observations. This verifies the existing extractor is available in the isolated development environment; it is not evidence of successful remote source admission by itself.

No private provider credential, document identity, content or live gateway secret belongs in this public evidence register. Complete acceptance requires executed authorized/denied/wrong-database/revoked calls, verified original-byte extraction and source-backed retrieval, private Dropbox reference-mode admission using the real provider API, and the deployed gateway and native package rediscovering the actual tool set. A source adapter test, direct original-byte parse or native local test alone does not certify deployed private provider access.

Executed scoped-authorization regression: packaged native shared HTTP MCP and SDK against isolated native databases. Consumer and source-admission credentials retain distinct tool discovery and grant scope during concurrent requests; denied untrusted callers, wrong database binding, wrong project, missing/implicit/local selectors, unrelated privileged operations, malformed credential permissions and revoked grant. Authorized explicit public HTTPS reference admitted through the real native extractor and returned source-backed results. Existing baseline suite scripts and shared MCP baseline passed, including native scope, independent proxy clients, service definitions, lock/lifecycle/refusal behavior and skill discovery. Local candidate gateway-to-native TLS integration passed with seven native knowledge positions; this is not the deployed private gateway. Dropbox provider boundary unit tests and abnormal native-child termination handling tests passed; unit test results do not establish actual Dropbox API authorization or live private reference retrieval.

An actual original private Word document obtained in an authorized read-only connector session exposed an unrelated native serializer defect: the untouched pinned Rust adapter was killed by SIGKILL, with approximately 6.1 GiB peak resident memory, after three complete native observations and a truncated fourth. The same result was independently reproduced after freeing approximately 2.5 GiB of RAM-backed build intermediates. The pinned shared Office serializer materializes a whole XML document's node-value vectors, including the native inherited namespace fields, before JSON serialization. This previously unverified populated document path is a distinct implementation/resource gap. It is not corrected by extending MCP privileges, and a truncated native stream must not count as successful admission.

Serializer correction: reuse the exact shared extractor and all original Office payload fields; stream each existing native XML node through the shared serializer just as the tree-sitter path does. No replacement parser or output reduction. The separately built correction produced byte-for-byte identical complete wire output on a generated real DOCX (18 observations, 31,144,970 serialized bytes; matching SHA-256) and an independent rich Office fixture. A reusable native roxmltree regression compares streamed serialization against the original complete native payload for rich XML with namespace rebinding, processing instructions, comments, attributes, Unicode and tail text; it passed in the separately built candidate. On the actual previously failing private document, the candidate completed 16 newline-terminated observations (668,046,275 serialized bytes), exit status 0 and no stderr, in 7.78 seconds at approximately 1.16 GiB peak resident memory. These are original-byte extractor results only; private provider acquisition, native admission and subsequent retrieval must still be observed. Temporary private diagnostic output was deleted after measuring aggregates. Large native wire payload remains a separate downstream resource-pressure risk; no successful database admission is implied by extractor completion.

The shared serializer correction was published upstream in `quatrus-scratchpad` commit `6d175a657f35d73a8fce7652f5f8de8407fa93f2`; the authoritative Git tree confirms all four native-adapter source pins, with only the serializer blob changed. The native-adapter build preflight accepts these exact pins without creating a build directory and rejects the previous serializer blob. Executed invalid explicit checkout and invalid explicit executable cases against the installer function: both failed before installation state or supervisor activity. Isolated shell selection checks retained default existing-PATH discovery and chose a valid explicit executable even with an invalid checkout setting. The full native build and serializer tests above used the actual pinned-source adapter; full live installer upgrade on the Mac remains unverified. Shell syntax and Git whitespace checks passed.

Executed downstream correction and original-document evidence: native subprocess transport now consumes each adapter row without accumulating the full wire stream, rejects a truncated or nonzero-exit stream, and reuses repeated Office XML namespace values in the decoded payload without changing its content. Canonical JSON hashing streams the identical logical serialization rather than allocating a second giant serialized string. Independent byte/digest/observation equivalence checks and abnormal-child termination checks passed. The actual original private DOCX obtained from the authorized connector was delivered at the native emitter boundary in an isolated database, using the corrected Rust adapter and existing Knowledge Positions writer. The deliberately reduced 128 MiB database buffer failed on the native writer; using the established default 1024 MiB buffer succeeded in 124.6 seconds, with 211,371 knowledge positions, 211,369 Office XML nodes, 211,370 observed containment edges and a matching canonical native digest. Native database allocation was 128,937,984 bytes. No native chunks or source text were persisted in reference mode; source identity/version, parser pin and reference storage metadata were retained. Reopening the owner and reconstructing the exact reference with the authorized original bytes passed root get, source SHA-backed resolve, and bounded Office node get (236.3 seconds cumulative including admission). Private original bytes, wire payload and isolated database were removed. This proves the actual extractor/emitter/writer/reconstruction path on the original document, not direct private Dropbox API authentication or deployed remote MCP acceptance. Full ranked body-text retrieval on Office XML is not established; existing ranked UTF-8 source retrieval, exact filename discovery and native structural node access are distinct capabilities. The opt-in real-provider acceptance test remains necessary after Mac deployment and per-database read-only Dropbox credential configuration.


### Published release and post-deployment verification

Native 0.6.22 was committed to the authoritative main branch at [ec798621](https://github.com/l00p3rl00p/barely-passable-ai-stuff/commit/ec798621c2503f8fd1d16eaa526fedc584b40bbc). The final candidate passed seven targeted suites: `test_source_admission_auth.py`, `test_source_admission_https.py`, `test_shared_mcp.py`, `test_native_scope.py`, `test_dropbox_sources.py` (six provider boundary unit tests), `test_native_reference_digest.py` and `test_native_transport_failure.py`. Local TLS gateway integration and seven gateway regression tests passed with real 0.6.21 and 0.6.22 upstream runtimes; interrupted admission response reconciliation uses the native operation receipt, without blind replay.

Gateway 0.6.10 passed actual native compatibility against 0.6.21. Tests confirmed truthful connection/status, legacy consumer discovery and denied remote scan without a grant. This is evidence of backwards compatibility, not private-source admission or deployment-specific readiness.

Installation-specific native upgrade and authenticated provider call remain independent acceptance gates. Actual original-byte component execution is not evidence of live provider-to-MCP admission. Test the exact original locator, native receipt and source-backed resolution on the intended installation.

## Routine Refresh — native 0.6.23 (2026-12-01)

Executed on Ladybug 0.23.1 with the established Rust native adapter and a disposable original Markdown source, real native KP records, and the actual shared HTTP MCP server. `tests/test_refresh.py` deletes a previously evaluated native grouping edge and vector **only in the disposable fixture**. It verifies unauthenticated caller rejection, wrong database binding/project rejection, audit-only findings, ordinary authenticated consumer applied Refresh, restored actual edge and vector, harmless repeat, reset denial, unchanged original bytes and touch counts. The same owner scheduler is exercised with controlled timing (two daily-cycle boundaries, not a real 24-hour wait) and real repair; external source change is reported, not treated as verified evidence. No model work or synthetic tool response. Production Mac upgrade and elapsed daily operation are not implied.

Gateway 0.6.11 passed real isolated HTTPS-to-native 0.6.23 integration, including ordinary consumer Refresh, admission, retrieval and receipt regressions. Native 0.6.21 backward compatibility was verified. Current runtime version and operational readiness must be established per installation; package compatibility is not an upgrade attestation.


## 2026-12-01 — 0.6.24 ordinary owner workspace acceptance

**Scope:** disposable real native databases and a separate persistent scratch documentation database, actual MCP 2.3.0 SDK/HTTP and existing universal Rust extractor; gateway 0.6.12 tested over cert-verified HTTPS to native. No production Mac modification or provider-to-production admission. No full SDF certification.

| Actual experiment | Result |
| --- | --- |
| Unauthorized consumer source admission, wrong bearer/binding/project; legacy grant containment | Pass |
| Existing bearer + explicit workspace policy, create/select two independent managed domains, scan actual original, resolve/search, rescan (including registered references), stable operation status | Pass |
| Busy, duplicate authority, wrong filename authority, symlink, unrecognized path and wrong domain | Rejected without substitute |
| Simultaneous two actual native HTTP owners cross-query and catalog, active-owner binding, native single writer | Pass; scheduling/config tests use managed-service state fixtures, not actual launchd |
| Exact binding through gateway with forced same-filename wrong owner; missing binding on workspace; legacy 0.6.21 and narrower admission mode | Pass |
| Routine Refresh + scheduled owner, corrupt record/profile and reset-retention adversarial cases | Pass: verified repairs, no fabricated repairs/first touch, no explicit-reset reversal; remaining issues reported |
| Responsiveness during scheduled anchor/idle Refresh and inventory | Pass with controlled worker barrier and actual native repair/snapshot |
| Reference-only original documentation | 14 original URLs, 223,164 active KPs; [source manifest](documentation-source-manifest.json) |
| Resonance | Independent successful original MISSION.md resolves count 1 then 2; duplicate no-op; fresh MCP activation count 2; wrong database rejected |
| Independent model-level evidence review | Three reviewers actually queried the same temporary knowledge base via native STDIO; source-backed lifecycle, SDK authorization, mission and prior resonance evidence resolved |
| Mac owner and private Dropbox | Pending live activation and provider credentials; earlier isolated real Word extraction is not provider-to-Mac acceptance |

The initially insufficient 128 MiB native test buffer produced unknown receipts with registered-pending sources, zero active rows and no admission versions. The original sources were independently verified; only after checking native target status and registry did the actual same scratch database receive deliberately reissued requests at the normal 1024 MiB default. OpenAI and both Cloudflare originals admitted and resolved with original content SHA-256, 50,427 + 47,306 + 54,494 KPs. The original anchor remains separately empty. Reddit is not admitted because the authoritative endpoint was inaccessible; no substitute data used. The documentation source list is an intentional reconstruction input, not a dump of the temporary DB.

Gateway 0.6.12 passed isolated authenticated HTTPS-to-native 0.6.24 verification and compatibility with actual legacy 0.6.21. Initialize, ping, resources, prompts and completion passed; server/discover remained unsupported by the negotiated legacy protocol. Owner workspace activation requires the exact existing database binding in protected runtime configuration. Installation-specific cutover evidence belongs to private operational notes; the public acceptance record contains reusable test evidence only.


### Actual owner-workspace source-only reconstruction (2026-12-01)

After a live client catalog refresh and correction of the separately active target owner's existing workspace policy, the actual authenticated cloud MCP admitted all 14 original documentation references into the explicitly selected independent native domain (0.6.24, gateway 0.6.12). The native source registry reported 223,181 positions versus 223,164 in the scratch export; source key identity matched all 14, and two original HTML response digests differed (one count +17). Six source-backed ranked retrievals returned exact evidence, including JITK mission, MCP SDK authorization, Rust ownership, Ladybug checkpoint, OKF and Cloudflare secrets; three exact source resolves succeeded with native retrieval receipts and pinned versions. A foreign-scope canonical ID returned invalid_identity; invalid project returned invalid_scope. The original separate anchor remained unchanged. No database or source copy, new credential, alternate extraction pipeline or resonance replay was used. The source export was explicitly replayed through the normal native MCP, not imported as a document.

This is actual native public-documentation domain acceptance, not full SDF compliance or private provider-to-native admission. The original private Dropbox provider acceptance remains pending; inaccessible original sources were not substituted. Deployment-specific identity, configuration, native receipts, original private conversation handling and the operator commands are preserved privately, not included here. The active-secondary-owner configuration and stale client catalog are lessons for simplifying the existing installer/lifecycle and discovery path; do not create a new package manager or command family.

## Owner-context Rust source-access checker (2026-12-01)

Executed against the actual pinned shared extractor/serializer blobs, rebuilt Rust adapter (Rust 1.100.1), Ladybug 0.23.1 and MCP 2.3.0 in an isolated Linux checkout. The source-access unit tests passed real bounded command reads, nonzero exit, missing executable, timeout, size limit, exact GitHub commit locator and literal argv validation.

The new `tests/test_source_access.py` used a real TLS origin requiring authorization, an installed read-only CLI and its existing local fixture authorization, the actual Rust adapter, native database and HTTP MCP. It demonstrated one successful original read before parsing; denied and missing capabilities never admitted a source; the separate legacy grant did not inherit the owner CLI; reference resolution recovered exact original bytes/version; unchanged rescan was a no-op; changed content failed closed. The real owner answered initialize and capabilities while the source read was intentionally held open.

Regression scripts passed: native scope, scoped source admission/auth, actual HTTPS, Dropbox component tests, extensionless HTML, workspace/reciprocal owners, shared MCP, Refresh, incomplete native transport, native digest, managed service configuration, and MCP personas. These are existing tests; no replacement extractor or database. Actual Mac launchd/installed CLI private-provider authorization and service recovery have not been executed in this environment. No new gateway deployment; unchanged canonical MCP tool schema with added truthful per-source access details.

## 2026-12-01 — Source access and slow status/rename follow-up

Live authenticated workspace comparison: two empty domains returned fresh status in 1.3 and 1.9 seconds; a populated domain's status failed after 59.8 seconds, while its 19-source native inventory completed in 1.9 seconds. The latter was not copied from another database: the registered originals were referenced through the native admission pipeline. The implementation invokes full maintenance verification in status; default selection alone is not the cause. Two actual original Dropbox DOCX files were discovered with the connected provider, pinned by returned file ID/revision, and submitted in reference mode to the native owner. Both failed `dropbox_read_access_unconfigured`; zero sources/positions were admitted and the native registry remained empty. No cloud connector result was substituted for native content, and no credential was transmitted.

Development regression gates: `tests/test_status_audit.py` uses actual native Ladybug and authenticated MCP HTTP with a deliberately delayed original audit handler (not a fake audit result). A running receipt returned after 1.00 s, same-handle polling did not start a duplicate audit, initialization responded during the audit, and a new status performed a second fresh audit. `tests/test_database_rename.py` uses actual disposable native database files to verify path binding, stored authority/source root, credential path, default selection and managed service identity; changing the source root fails closed and a correctly created empty domain has the intended authority. These are operational tests, not proof of installed-host large-corpus audit completion or private Dropbox read acceptance. No live database rename or reset was performed.

## Installed-owner verification and source freshness (2026-12-01)

The operator's actual macOS upgrade completed the Rust release build in 8.68 s, reported Ladybug MCP 0.6.24 with 21 tools, installed the six client skill copies, and retained the three existing named client registrations. The final SDK shared-proxy ranked probe then raised the generic `RuntimeError: Shared MCP retrieval failed`.

The existing authenticated cloud connection independently exposed both the new native `data.remote_sources.source_access` and `data.status_audit` capabilities; native inventory returned all 19 registered engineering originals. The identical ranked query (installation verification) on the same selected domain returned `outcome: partial`, no operation errors, coverage 15/19 and six exact source-backed excerpts. Exact per-source queries established four changed published originals (OpenAI's docs MCP and ChatGPT Sites plugin hosting guides, and Cloudflare's Workers Fetch and Secrets guides). The other 15 were searchable. The changed content was not substituted for the admitted versions.

The installer now runs the same actual SDK initialization, project discovery and ranked search through `install_probe.py`. It distinguishes complete execution from partial coverage with verified exact evidence. Test `tests/test_install_probe.py` covers complete empty corpus, partial with exact UTF-8 digest-verified spans, changed/malformed/no verifiable evidence, zero sources searched, failed/unknown outcome, operation errors and MCP tool errors. The corrected verifier was also executed against the actual live response; it reported PARTIAL coverage, 15/19 searched, six exact excerpts, and explicitly NOT full corpus acceptance. No test or classifier performs a corpus repair or silently updates a source.

The actual upgraded owner is reachable and executing ranked retrieval; this is not proof of all-source health, the original loopback timeout cause, native private Dropbox authorization, or a full SDF acceptance. No gateway schema or deployment changes, database rename, replacement, rescan or credential transfer were required.

**Live status follow-up:** the upgraded populated domain returned a valid `running` receipt, and the next poll returned another valid running receipt with the selected owner's operation ID. Subsequent polling of that exact ID twice returned `Invalid native MCP JSON response` through the gateway. The fresh audit's final health is unknown. The gateway's existing implementation attempts to parse the upstream JSON body before forwarding it; its polling request has a shorter deadline than a new audit, and native status retains per-record issues. These are investigation leads, not proven root cause. The old local initialization timeout remains a distinct unproven trigger. No claim of complete status acceptance, gateway repair or final audit success.

## Live private Dropbox acceptance — 2026-12-01

The previously blocked private-provider gate was executed against the actual installed Mac owner (Ladybug MCP 0.6.24). The operator provisioned a short-lived scoped local Dropbox credential for exactly two original DOCX file IDs through the existing owner-only credential writer. The hidden terminal input stalled; reading the local clipboard with macOS pbpaste succeeded (see [runbook](RUNBOOK.md#macos-secure-input-appears-stuck)). The cloud received no credential. The actual Q JITK scan used both exact Dropbox file IDs and provider revisions in reference mode with a stable request ID.

The connector timed out at 120.1 s; no scan was retried. The subsequent native source inventory returned two admitted references, with matching provider identities, revisions and SHA-256 versions (211,371 and 210,815 positions, total 422,186). A scoped status lookup using the original request ID then confirmed completed state and outcome. Independent bounded structural retrieval of each source root (3.6 s and 3.4 s) returned exact currency, complete coverage, matching admitted SHA-256 source versions and no errors. This path independently re-read the pinned original and verified its digest; no adapter, mock, exported original, external connector bytes or persistent second copy was substituted. Private identifiers and receipts remain in the private handoff.

**Acceptance:** PASS for actual native private Dropbox admission and exact source-root retrieval through the existing gateway. Full Office body-text ranked retrieval, full-corpus audit completion, long-lived provider authorization and other private providers remain separate gates. A large scan may complete after the cloud caller's timeout; always reconcile the original request receipt and scoped native inventory before retry. The original owner-side credential remains valid only for the token's lifetime.
