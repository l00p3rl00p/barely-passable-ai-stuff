# Ladybug JITK — current runbook

**Release 1: Ladybug 0.6.33 · Q JITK gateway 0.6.17.** This is the operating guide, not a release history. See [Release 1](../../RELEASE-1.md) for what is packaged, [lessons learned](LESSONS-LEARNED-AND-APPLIED.md) for why decisions were made and [ORT evidence](ORT_REPORT.md) for what was tested. The SDF remains the mission; routine use is not formal whole-SDF certification.

<a id="release-1--ordinary-installation-and-recovery"></a>
## 1. Install or reinstall

**First installation:** install Git, Rust (cargo), and the platform's C/C++ build tools (macOS Xcode Command Line Tools; Linux compiler, OpenSSL development headers, and pkg-config). Use the command below. The installer builds the verified public native adapter, installs the runtime, and creates the default domain on an empty installation. Existing knowledge is preserved.

One standard installation entry point for macOS and Linux:

This command installs the older Python server, which is not maintained on this branch. The Rust server is updated with [upgrade-q-jitk-workspace.sh](runtime/upgrade-q-jitk-workspace.sh); see [Native Ladybug Rust deployment](../../../AGENTS.md#native-ladybug-rust-deployment).

```bash
bash <(curl -fsSL https://raw.githubusercontent.com/l00p3rl00p/barely-passable-ai-stuff/main/knowledge-positions/research/ladybug/install.sh)
```

Choose **1 — Upgrade (preserve existing databases and configuration)**. Use it for installation, software updates and same-version reinstalls. No release selector, token, database reset or Git checkout is required for an existing installation. Main is the normal release; the installer fetches it once, prints its resolved revision and validates the actual installed package. The installer uses uv, installs the two current skills from that package, and updates existing managed native owners and client registrations. The gateway is a separate deployed transport and does not require reinstalling.

| Menu choice | Effect |
|---|---|
| 1. Upgrade | Keep knowledge, originals, configuration, default and existing owner policy. |
| 2. Overwrite | Empty the selected database after a recovery inventory. |
| 3. Refresh | Stage a fresh native database from all source registrations and preserve durable knowledge. Publish only after re-admission and reconciliation succeed; inaccessible sources leave the original database unchanged. Not part of an ordinary upgrade. |
| 4. Complete Clean Build | Remove all Ladybug installation state, databases, credentials and registrations, then install; requires explicit interactive confirmation. Keep originals outside the installation directory. |
| 5. Exit | No installation changes. |

The default state is `~/jitk/jit-ladybug`. An existing database is never renamed or silently replaced. An empty first installation without an explicit domain selection creates `jitk-knowledge`; if an explicitly selected or previously configured domain is missing, it does not create or replace it. The installer builds the bundled universal extractor and validates pinned PDFium. See [Native adapter](#upgrade-the-native-adapter).

Optional, not required: `JITK_DATABASE_ACTION=keep` makes the same install noninteractive; `JITK_DB` selects an exact existing database; `JITK_RELEASE_REF` selects a deliberate branch, tag or exact commit; `JITK_EXPECTED_RELEASE_REVISION` asserts the resolved commit. Invalid/missing refs or mismatches fail before installation changes. Do not use force, reset or overwrite for an ordinary upgrade.

The Python package is named `jitk-ladybug` (Python 3.12; managed installation uses uv). For direct ephemeral CLI use, the actual public Git package also works:

```bash
uvx --python 3.12 --from 'git+https://github.com/l00p3rl00p/barely-passable-ai-stuff.git#subdirectory=knowledge-positions/research/ladybug' jitk-ladybug --help
```

An exact commit can optionally be inserted after `.git@`. No pin is necessary for ordinary use. This is direct package execution, not a second managed installer or a published registry name. It does not itself configure native owners, extractor, PDFium or IDE skills; use the standard installer above for complete managed setup and avoid a second direct connection to an active database.



### Rebuild one database without reinstalling

> **Which runtime (added 2026-12-09).** `jitk-ladybug rebuild-database` below is an operator command of the
> Python package's command line. It is not an MCP operation, and no agent can call it through MCP.
> Through MCP, the Rust runtime ([runtime/](runtime/)) reports the canonical `rebuild` operation as
> `unsupported` in `capabilities_ladybug`, because it is a privileged administrative call
> (`contracts/mcp-operations.md:17`). That runtime's tool for rebuilding knowledge from its originals is
> `reset_knowledge_ladybug` (workspace mode, `confirm: true`). It re-admits the selected sources in one
> native transaction, keeps accepted discoveries, and rolls back in full on any failure.

Use an explicitly selected existing database, in the local authorized owner context:

```bash
JITK_DB=jitk-knowledge jitk-ladybug rebuild-database --confirm
```

This is a maintenance operation, not installation: stop only the selected owner, capture its source-only inventory, stage a fresh physical database from every exact locator, preserve accepted findings, resonance and durable deferrals, and atomically replace only after all source receipts and reconciliation succeed. If a source is blocked, the old database remains unchanged. No original bytes or database backup are copied. For an already-published pending recovery intent, resume the existing owner rather than wiping it again. In that recovery mode the native owner takes one source per step independently of the client, and blocked sources are retained and retried with a five-minute backoff. Successful source receipts and completed reconciliation are the completion authority. `list_sources_ladybug` exposes registered pending sources and `status_ladybug` summary/audit includes `deterministic_enrichment.source_rebuild` (requested, admitted, pending, blocked). Routine maintenance does not admit arbitrary new sources. Only an explicitly authorized native rebuild intent permits these admissions. Explicit source deletion cancels its pending rebuild authorization. No new worker process or sidecar knowledge store is involved.

To recover a pre-0.6.34rc4 interrupted physical overwrite from its exact source-only inventory, without resetting already admitted KPs:

```bash
JITK_DB=jitk-knowledge jitk-ladybug rebuild-database --confirm --resume-inventory /path/to/exact-source-inventory.bak
```

The command validates database, authority, source root, and existing source bindings against that inventory before scheduling. An incomplete or mismatched inventory is refused. The native owner retains progress across client interruption and service restart. A source-access failure is not evidence of a missing original or database corruption. Verify completion separately from service readiness; a rebuild with blocked sources is incomplete, not success.

### Ordinary internal MCP upgrade and tool refresh

**One routine: build/test → existing installer (Upgrade/KEEP) → refresh existing client tools → invoke the changed capability.** Do not expand this into a deployment or architecture project. The agent builds and tests in the current authorized execution environment or on the operator's machine; Git is source control, not execution. Give the operator the actual supported upgrade command promptly. For Ladybug use the command and menu choice 1 above; for another existing MCP use its own established installer from its repository. Preserve the database, configuration, owner, gateway, credentials and permissions. No new installation path or registration for an ordinary update.

After the installation receipt, verify actual native identity/capabilities and refresh tools in the existing connected MCP client (or restart/reload the existing IDE connection as documented). Inspect the resulting live tool catalog and invoke the requested capability with its existing authorization and proportionate regression checks. Client tool refresh is part of the same upgrade. Do not confuse it with Ladybug's database Refresh menu choice 3. If a new tool is still missing AFTER a confirmed refresh, compare the actual native and adapter/client catalogs; correct only the first divergent boundary through its existing update path. Do not repeat a successful install, assume refresh happened, invent publishing commands, change permission mode, or require Work mode without evidence. A specific inaccessible control is a bounded blocker, not proof the established integration is impossible. Provide the exact remaining action if one is genuinely required. Close on a live result, not a build, registration, or guide alone.

Before meaningful writes use Check → Write → Check → Write: mission, relevant established KPs and decisions, native capability reuse, smallest change, verification, learning. Keep the useful KPs in working context. See [the recorded lesson](LESSONS-LEARNED-AND-APPLIED.md#internal-mcp-upgrades--keep-the-ordinary-upgrade-ordinary-2026-12-07).

### First local document (no AI required)

After installation, start a new terminal so `jitk-ladybug` is on PATH. This example uses the initial `jitk-knowledge` domain. Place your example file inside its `sources/` directory. If a managed owner is running (check `jitk-ladybug service-status`), stop that owner with `jitk-ladybug service-stop` before the direct CLI commands and restart it with `jitk-ladybug service-start` afterwards. On standalone Linux, no service stop/start is needed.

```bash
printf '# First document\n\nA copperleaf example.\n' > ~/jitk/jit-ladybug/databases/jitk-knowledge/sources/first.md
jitk-ladybug --admin request '{"operation":"scan","args":{"scope":{"project":"jitk-knowledge"},"sources":["first.md"],"source_mode":"ingest","request_id":"first-document-1"}}'
jitk-ladybug request '{"operation":"search","args":{"scope":{"project":"jitk-knowledge"},"method":"lexical","query":"copperleaf","options":{"limit":5}}}'
```

The scan should return `outcome: completed` and admitted knowledge positions. The ordinary search should return KPs with their canonical IDs. Replace `KP_ID` with one returned ID to verify the original:

```bash
jitk-ladybug request '{"operation":"resolve","args":{"scope":{"project":"jitk-knowledge"},"id":"KP_ID"}}'
```

Administrative source admission and ordinary retrieval are intentionally separate. The example uses local ingest mode; reference mode applies to explicit supported remote originals. An unauthorized scan is not an installation error. When repeating a changed request, use a new request ID. These calls are the same native operation boundary available through MCP.

## 2. Manage knowledge domains

```bash
jitk-ladybug databases
jitk-ladybug create-database NAME
jitk-ladybug set-default NAME
jitk-ladybug register-database NAME codex
```

Replace NAME with an intentional new or existing domain (for example, `jitk-knowledge`). Use `claude` or `antigravity` in place of `codex` if applicable. Creation is explicit and does not change the default until requested. Each new database has its own `databases/NAME/NAME.lbdb`, authority and `sources/` directory. Existing absolute paths and source roots remain unchanged. `JITK_DB=NAME` selects an exact database for a local command without changing the default. No supported in-place rename; changing a filename breaks path-bound authorization and does not change canonical authority. For a populated domain, separately authorize a new domain and admit its actual originals; verify evidence rather than treating a source inventory as content.

Local MCP tools expose `list_databases_ladybug`, `create_database_ladybug` and `register_database_ladybug`; request explicit confirmation for creation/registration, not implicit federation. For `reset`, `replace`, `find`, `connect` or ambiguous operational intent, call `guide_ladybug` and present its real choices before destructive operations.

<a id="shared-owner-0610"></a>
## 3. Local clients and shared owner

```bash
jitk-ladybug service-status
jitk-ladybug service-stop
jitk-ladybug service-start
```

The selected domain comes from the configured default; prefix a command with `JITK_DB=NAME` to operate another. On macOS launchd (or Linux systemd user service), the installer keeps a native owner running without an open terminal and registers local client proxies. On Linux without a user service manager it explicitly uses standalone stdio. Restart the IDE after registration; `codex mcp list` or `claude mcp list` checks the actual registrations. The entry point without arguments starts stdio MCP; do not open a second direct owner for a running database. Stop the selected managed owner before direct administrative CLI work; restart afterward. Existing ports, credentials and policies are preserved per owner; unrelated services are untouched. A held file lock or port is an explicit blocker: never delete the lock or kill an unrelated process. `JITK_SHARED_PORT` optionally selects a new loopback port.

<a id="owner-workspace--ordinary-knowledge-operations-0624"></a>
## 4. Owner workspace and gateway configuration

The optional gateway is authenticated transport, not a database, VPN, second copy of knowledge or new authorization system. In the private owner-workspace mode, set `JITK_MCP_WORKSPACE=1` on the intended managed native owner. List domains, then select **exactly one** authorized `scope.project` per call. The anchor binding does not change; separately running owners retain their own policy. Cross-domain intelligence assembles separately retrieved evidence; no implicit federation. An idle domain opens only for its exact operation. Unavailable or ambiguous domains fail closed.

### Gateway configuration pattern

| Protected setting | What it does |
|---|---|
| `JITK_MCP_URL` | Exact authorized HTTPS native MCP endpoint |
| `JITK_MCP_TOKEN` | Existing native bearer secret |
| `JITK_EXPECTED_DATABASE` | Exact anchor filename including extension |
| `JITK_DATABASE_BINDING` | SHA-256 of the resolved native DB path; required for workspace |
| `JITK_MCP_ADMISSION_TOKEN` | Optional legacy explicit-remote-locator grant; not needed for ordinary owner workspace |

Use the existing trusted inbound authentication, HTTPS, exact binding and native capability discovery; never expose plain forwarding as an anonymous endpoint. Keep all actual endpoint/bearer/config values in operator-controlled secret storage. A legacy non-workspace consumer connection is scoped to the one bound database; explicitly authorized remote scan/rescan only can use `JITK_DB=NAME jitk-ladybug source-admission-token create` and `revoke`. That grant is not admin, local filesystem or reset authority. Never print/share bearer or provider credentials. Verify `capabilities_ladybug`, `list_projects_ladybug`, `list_sources_ladybug` and the intended domain after configuration; check real authenticated retrieval and wrong-binding denial.

<a id="scoped-remote-source-admission"></a>
## 5. Admit and verify originals

Scan admitted sources with the explicitly selected project and stable caller `request_id`. Choose reference (original remains where it is; record native observations and content/version integrity) or ingest (authorized native intake) intentionally; do not silently change a source's mode or replace stale evidence. Relative local sources are confined to the selected root. Ordinary public HTTPS originals require no per-host provisioning. Direct acquisition validates every resolved address, connects to a validated numeric destination, verifies TLS for the original hostname, sends no provider credentials, uses no environment proxy, and refuses redirects. Direct HTTPS uses one 20-second deadline across DNS, connect/TLS, response headers and body; source_request_timeout is a typed failure. Up to four DNS-only workers may remain in non-cancellable system resolution; no late socket connections or unbounded resolver queue. Direct HTTPS rejects invalid or contradictory response framing (`source_response_invalid`) and truncated declared-length or chunked responses (`source_response_incomplete`); neither failure admits bytes or triggers an alternate reader. A valid response without declared framing remains close-delimited: transport EOF is its boundary, not independent proof of publisher completeness. The deadline is separate from existing protected provider-reader and Dropbox authorization/transport policies. Private or local destinations are denied unless an explicit owner-approved literal or localhost endpoint applies; named protected services require an explicitly authorized read-only provider reader. No substitute exports. Resolve real originals and compare version and evidence; an unavailable parser, permission, changed content or partial coverage is not successful admission. For a registered mutable HTTPS source whose content has changed, use explicit `rescan_ladybug` with the exact source locator and scope; the verified new digest becomes current while old evidence is preserved or reported unresolved. Ordinary scan and changed immutable commit/revision pins fail closed. Inspect the rescan receipt for unresolved findings or blocked pruning before claiming full reconciliation.

<a id="macos-secure-input-appears-stuck"></a>
### Private Dropbox references

**External Dropbox authorization (2026-12-14):** use the standalone [provider authorization tool](../../tools/dropbox-authorize.py) with ordinary Python 3; it does not import JITK, open databases, install packages, start/stop owners or call MCP. In the Dropbox App Console use Full Dropbox and files.content.read, then copy the app key, secret and browser authorization code when prompted. It verifies refresh before atomically writing the existing private `$JITK_HOME/dropbox-read.json` credential interface. Run again to check existing offline authorization or use `--replace` for deliberate reauthorization. All managed domains use that grant on the next source read; no restart or installer is necessary on the reader supporting the shared credential. Legacy per-database credentials remain compatible when no shared grant exists. The native reader only consumes/refreshes credentials for source reads. Original source access, admission scope and digest verification remain independent. Never commit credentials or originals. Access token lifetime is reported; refresh is automatic until revoked.


```bash
JITK_DB=NAME jitk-ladybug dropbox-read configure
```

Use `--replace` only to deliberately change existing configuration; choose `account` at the access-scope prompt and `keep` at the credential prompt to reuse an existing credential for explicitly permitted read-only account access. Alternatively restrict individual file IDs. The owner stores authorization in its mode-0600 database-bound configuration, not in chat, CLI arguments or the gateway. Only read credentials and the correct `files.content.read` provider permission. See [Dropbox OAuth](https://developers.dropbox.com/oauth-guide) and [files/download](https://www.dropbox.com/developers/documentation/http/documentation#files-download). Use the exact provider `id`, `rev`, filename and percent-encoded locator `dropbox://file/id:example/REV/example%20document.docx`; Dropbox requires reference mode. The native reader verifies provider identity, pinned revision, name, size and content hash before access. `dropbox_read_access_unconfigured` means configure the exact database, not install another CLI. If secure terminal input is stuck, cancel; [the verified local clipboard workaround](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/9a07fbefc9e93baf80e5fecc1b2801d682eef498/knowledge-positions/research/ladybug/RUNBOOK.md#macos-secure-input-appears-stuck) remains available. Never paste a token into chat.

### Owner-context source-access checker

For an allowlisted exact commit-pinned raw GitHub locator, an ordinary owner or local administrative read may reuse authorized `gh` after HTTP access denial. Verify the owner execution context, not only terminal login. Another authorized read-only CLI can be configured using `JITK_LADYBUG_SOURCE_READERS`, an exact-host JSON map of executable `argv` with a standalone `{url}` argument and optional `media_type`; host must already be in `JITK_LADYBUG_REMOTE_HOSTS`. It receives the original URL and emits original bytes on stdout, fails nonzero on denial and must not follow unauthorized redirects. No shell/credentials from MCP arguments. Managed configuration is preserved per database. Browser-only sessions are not automatically supported. A failed original remains failed; report the safe `access` details. Exact resolution and answer-by-resolution preserve the existing failure code and expose known credential-safe causes in `data.access`; get exposes the same known cause beside `source_status`. In particular, distinguish missing database-bound Dropbox authorization from provider access unavailability. Never infer successful original retrieval from a readable record; an unavailable source remains unavailable, with no original bytes or retrieval receipt. See [detailed reader configuration](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/9a07fbefc9e93baf80e5fecc1b2801d682eef498/knowledge-positions/research/ladybug/RUNBOOK.md#owner-context-source-access-checker) if provisioning a new reader.

<a id="evolving-retrieval-and-working-sets"></a>
<a id="automatic-deterministic-touch-1"></a>
<a id="native-text-retrieval-and-delivery-metrics"></a>
## 6. Retrieve, explore and enrich

Load [JITK](../../skills/jitk/SKILL.md) and [Ladybug](skills/jitk-ladybug/SKILL.md) skills, and discover current MCP capabilities. The prompt supplies the initial direction. Combine available methods and graph algorithms to expand understanding, follow relations/clusters/outliers and test generative or transferable insights; premature filtering can hide useful possibilities. Choose methods as the evolving use case calls for, not by prescribed sequence or percentage. Carry useful canonical IDs into other searches, working sets, graph algorithms and actual original resolution.

- Ranked retrieves verified original passages, including native Office XML/PDF/transcoded text. Structural/graph/proximity/lexical/resonance offer distinct outcomes. Native Office/PDF coordinates are not offsets into the compressed original. Root resolution may return the whole source; request a relevant native position instead when useful. No OCR or dynamic browser support is implied.
- Search defaults to 50 returned KPs, maximum 200 per page. Ranked running/ready continuations use the same query/scope/method/options plus the actual `data.pagination.next_cursor` in `options.cursor`. Wait for the advertised interval; never restart or invent a cursor. Page bounds and snapshot truncation are reported. Resolve independently for fresh original proof. Native working set supports exact ID set comparison, deterministic grouping, filtering and bounded existing induced graph; it never silently changes records.
- Automatic deterministic post-intake assessment uses original evidence and native groups after complete publication. A useful access delta advances Touch 1; assessed no-op remains Touch 0. Stale/inaccessible positions remain blocked, unrelated work continues. Inspect `data.deterministic_enrichment` for pending, touch, no-op/deferred and last batch. No forced vector, automatic semantic inference or reset. Retrieval itself never advances touch; qualified enrichment and explicit evidence-backed resonance use their existing operations.
- Retrieval receipts describe actual returned evidence, not truth, success rate or model token count. Optional `native_retrieval_feedback_ladybug` uses the actual receipt `event_id` and observed outcome; no fake feedback. Inspect bounded owner-window metrics in status.

<a id="routine-refresh-0623"></a>
<a id="native-arrow-transaction-lifetime-0630"></a>
<a id="same-domain-concurrent-intake-query-policy-and-receipts-0632"></a>
## 7. Maintenance and recovery

| What you need | Actual operation |
|---|---|
| Is the owner reachable? | `jitk-ladybug service-status` or live MCP capabilities; not corpus health. |
| What sources are admitted? | Native `list_sources_ladybug`; inventory without fetching originals. |
| Fresh full native health audit | `status_ladybug` with exact scope; poll returned operation ID if running. |
| Routine Refresh / repair recorded access | `maintain_ladybug` with `apply:true` and exact scope. `apply:false` audits only. |
| Mutation completed/unknown? | Same scoped `status_ladybug` with exact operation ID; inspect authoritative receipt, not transport alone. |

Automatic Refresh runs at 00:00 UTC through the existing owner maintenance task; idle managed domains use the same policy. It checks actual original/version and previously recorded access, restores only supported verified access and reports remaining issues. No first-time enrichment, new source admission, LLM call, automatic reset or source modification. Native source-only recovery inventory and metadata exports are not alternate knowledge stores; original documents and accepted findings must remain recoverable. No automatic database copy. Native checkpointing is not a promise of file-space compaction.

Independent source preparation and eligible read snapshots overlap within one native database owner; actual bulk COPY/checkpoint publication remains gated for the pinned engine conflict. Use stable distinct request IDs, inspect queued/running and exact committed receipts. An unknown outcome, interrupted connection or receipt-publication failure is not proof of rollback; reconcile before any retry. The native per-query cooperative budget defaults to 60,000 ms; `JITK_LADYBUG_QUERY_TIMEOUT_MS` (1–300000) is owner policy, not a hard wall-clock or transport timeout. Transaction finalization is never interrupted. Optional `JITK_LADYBUG_QUERY_PROFILE=1` exposes aggregate native timing; no knowledge or secrets in logs. The same opt-in owner log records workspace route stage durations: catalog inventory and each domain description, idle lock/open/close and dispatch, shared owner initialize/capabilities/projects/dispatch, and selected dispatch. It logs only managed database name, stage, elapsed milliseconds and outcome; no source contents, credentials, request arguments, receipt modifications or new store. Use these together with native query timings to isolate cross-owner delays before changing routing.

<a id="slow-status-and-database-naming--operational-acceptance"></a>
### Troubleshoot

- **Interrupted install:** repeat the same installer, choose 1. Check each intended owner with service-status; inspect owner log (launchd StandardOutPath/StandardErrorPath or systemd journal). No reset. The installer verifies package identity, actual MCP where available, skills and managed owner readiness; failures are explicit. Without a service manager only direct stdio is verified. A native read probe with partial verified evidence is explicitly partial, not corpus acceptance.
- **Connection failure:** verify actual owner readiness, binding, selected project, then gateway initialization. No repeated authentication or blind restart of unrelated owners. Check exact source permissions separately.
- **Known full-domain audit response issue:** live status polling can return invalid native MCP JSON. This does not establish healthy or damaged data. Record the exact operation ID and correlate native owner and gateway body/HTTP logs, response size and memory. Ordinary reads may still work. Do not erase, truncate evidence, increase timeouts blindly or retry a mutation. See [release limitations](../../RELEASE-1.md#known-limitations--deliberately-separate-claims).

### Operational diagnostics and slow-retrieval recovery — 0.6.34rc2

**Read-only diagnostics.** Both entry points run the same module. It talks only to the authenticated owners over loopback. It never opens a database, repairs, rescans or restarts anything, and it never prints credentials.

```bash
jitk-ladybug diagnostics --audit --audit-wait 120 --query "copilotkit agent ui" --project jitk-knowledge --project quadris-knowledge
```

```bash
./diagnostics.sh --audit --audit-wait 120
```

`diagnostics.sh` fetches `diagnostics.py` from `main`, so these flags reach it only after this change is merged. The installed `jitk-ladybug diagnostics` uses the installed copy.

| Flag | Effect |
|---|---|
| `--audit --audit-wait N` | Starts fresh read-only audits; polls a fresh status audit for up to N seconds (1–600). Reports `total_seconds`, `polls` and `still_running`; a running audit is not a result. |
| `--project P` | Repeatable. Adds a read-only candidate discovery probe for this exact project, routed through the owner that holds it. |
| `--source-filter a,b` | Admitted-source substrings to report per owner (default `copilotkit,ag-ui`). |
| `--query Q` | Text for the candidate probe (semantic, n-gram, vector and exact; no originals read). |
| `--resolve-candidates N` | 0–5. Separately timed original reads for the top N candidates. |

The final `readout` line summarizes the following:

- per owner: connection, readiness, a native query, the audit, enrichment, pending count, blocked sources (count and codes) and pending profiles;
- the workspace catalog and route;
- candidate discovery.

The operation log now records:

- each source that becomes blocked, once, with its source and code (`JITK Touch 1 source blocked`);
- each unclassified native failure, with its phase and category (`JITK native operation failed`).

The failure envelope carries `data.failure` with `phase`, `exception` and `category`, for example `audit_snapshot` / `native_buffer_pool_exhausted`.

**Blocked sources.**
- `status_ladybug` → `data.deterministic_enrichment.blocked` lists each skipped source: `code`, `stage` (`touch1` or `profile_backfill`) and `retry`.
- `source_changed` shows `retry: after_rescan_or_backoff`. The original no longer matches the admitted version.
  - Re-verification backs off: 60 s, doubling, up to 1 h, instead of a full download and parse every minute.
  - A reverted or fixed original heals at its next backoff attempt, at most 1 h later.
  - The same holds for idle managed domains: each keeps its own skips for the owner's lifetime.
  - A new failure in an idle domain moves straight on to that domain's other pending sources. Only a domain with nothing left outside its skips waits 60 s.
  - A rescan that publishes a new admitted version releases the skip at once.
  - Skips live in memory: after an owner restart, each changed original is read once more.
- A mutable locator (a `/main/` branch or a docs website) that changed upstream needs an explicit scoped `rescan_ladybug` by the operator. Commit-pinned locators reject changed content by design.
- Other codes retry after 60 s.
- A newly blocked source in an idle domain is logged once as `JITK Touch 1 idle domain source blocked`.

**Candidate discovery without original reads.**
- `search_ladybug` with `method:"hybrid"` and `options:{"methods":["semantic_vector","ngram_vector","exact"],"verification":"candidate"}` returns KPs from indexed native records only. You get `currency:"unverified"`, locator and kind, and `data.verification.originals_read:false`.
- Exact and resonance candidate discovery uses recorded native identities and locations without reconstructing full reference records. Candidates are leads, not evidence. Call `resolve_ladybug` on the selected IDs to verify them against the original.
- `ranked` always reads originals. It is rejected with candidate verification and excluded from candidate hybrid.

**Ranked fine-grained positions.**
- A ranked hit over a whole original keeps its source-root `id` and verified `byte_span`.
- It now also carries `positions`: up to 8 existing KPs from the same source version, `contains_evidence` first (finest first), then `overlaps_evidence` in source order.
- The same verified `positions` accompany ranked evidence when included in hybrid results. Use these IDs with `get`, `resolve`, `neighbors` or `native_working_set`.
- Positions are mapped with one native query per ranked call or snapshot. They count toward the snapshot byte bound: rows that no longer fit are left to continuation, as with any bounded snapshot.

**Hybrid fusion ties.** Positions with identical raw scores in one method now share the mean of their own reciprocal-rank weights, so equal similarity gets equal weight and each method's total weight is exactly preserved.

**Background hybrid.** A hybrid search whose methods include `ranked` (the default set does) now returns a `hybrid-search-…` job instead of blocking until the transport times out. Poll it with `options.cursor` set to the returned cursor, keeping the same scope, query, method and options. `answer_ladybug` remains synchronous.

**Routing.**
- A project whose managed file name equals its authority is now verified directly. Routing no longer opens every idle domain or waits behind Touch 1 or Refresh on unrelated domains.
- Catalog rows report `database_busy` instead of waiting.
- Alias authorities still use the full inventory and still reject ambiguity.
- An exact name route no longer rejects when another file also claims the same authority. That ambiguity is still reported by `list_databases_ladybug`.
- A foreground request and background work on *different* idle domains can now each hold one open database. Peak buffer-pool memory is therefore up to twice `JITK_LADYBUG_BUFFER_MB` (default 1024). Read the owner's resident memory during acceptance.
- Background work still waits for its own domain, so a request for the domain being maintained waits for one bounded step.

**Where knowledge lives.** The CopilotKit / AG-UI sources are admitted in `quadris-knowledge`, which has no managed owner, not in `jitk-knowledge`. Use diagnostics `--project quadris-knowledge` to see where they are. An absent result in another domain is not proof of absence.

**Acceptance procedure for this release (operator-run).**

1. Install the upgrade by the ordinary installer: choose 1, keep databases.
2. Run `jitk-ladybug service-status` for each owner.
3. Call `capabilities_ladybug` on each MCP. It should report `0.6.34rc3` (rc2 before the naming corrections below).
4. Run `jitk-ladybug diagnostics --audit --audit-wait 300 --query "<known topic>" --project <each project>`. Confirm:
   - the readout shows both owners ready;
   - the blocked sources are listed with codes;
   - the audit completes, or reports a `failure` phase and category instead of an unexplained `native_failure`.
5. Run a candidate hybrid search, then `resolve_ladybug` on one of its IDs.
6. Run a default hybrid search and poll its `hybrid-search-` cursor to ready.
7. Record the exact operation IDs and timings. Do not raise timeouts.

### Database names and copied databases — 0.6.34rc3

**No two managed databases share a name.**
- `create_database_ladybug` refuses an existing name with `name_in_use` and the message "Same name blocked". In workspace mode it also refuses a name that is already another database's native authority. Nothing is created or reopened. The `jitk-ladybug create-database` CLI, which the installer uses, keeps its existing behavior: an existing name returns `created: false` and creates nothing.
- `register_database_ladybug` refuses a database whose native authority belongs to another existing database ("Same authority blocked"). No client configuration is changed.

**A human copies a database on disk.** A copy keeps the original native authority, and every KP ID contains that authority. The existing maintainer handles it; retrieval and routing do no extra catalog work.
- Diagnosis (`maintain_ladybug` with `apply:false`) reports `data.workspace_naming.findings` and changes nothing:
  - `unmanaged_copy_name`: a native copy whose filename cannot be managed (for example Finder's `research copy.lbdb`), with the proposed next free name (`research-2.lbdb`).
  - `duplicate_authority`: every file that shares one authority, and which one is canonical (the anchor, or the file named exactly as its authority).
- Refresh (`maintain_ladybug` with `apply:true`, the daily Refresh, and owner start) renames an `unmanaged_copy_name` file to its proposed name, but only when the copy is provably idle: no `.wal`, no native or application lock held by another owner, not the anchor or operator default, and no service, token, provider credential or client registration. The maintainer holds both owner locks throughout the rename. Only the `.lbdb` file and its `.lock` move; the recorded source root does not. It never overwrites an existing file.
- The canonical file keeps routing and stays available in `list_databases_ladybug`. Copies show `ambiguous_project` and are never routed.
- KP identities are never rewritten. To turn a copy into an independent domain, create a distinct domain and admit its sources there.
- Owner logs show `JITK database naming:` for each finding at start.

**What consuming agents need (native MCP clients).** The native MCP is the capability authority. The existing external Q JITK gateway may expose an older client tool catalog even when it reaches the native MCP. After upgrading the owner, refresh the existing client registration/catalog and verify that the exposed search schema includes the native methods and options; do not create another MCP or gateway. The older DSH corpus adapter is a separate integration. To use the native features, a consumer must:
1. Call `capabilities_ladybug` once per connection and read `methods`, `profiles`, `ranked_continuation` and `candidate_verification`.
2. Send `scope: {"project": "<exact project>"}` on every scoped call. Choose the project from `list_databases_ladybug`; never search across projects implicitly.
3. Handle `outcome: "running"` for `ranked` searches and for `hybrid` searches whose methods include `ranked` (the default hybrid does): repeat the identical search, scope and options with `options.cursor` set to `data.pagination.next_cursor` until ready, then page with the next cursor. Treat `retrieval_cursor_scope_mismatch` as a caller error, not an empty result.
4. Use `options.verification: "candidate"` for fast leads without reading originals (not with `ranked`, search only), then `resolve_ladybug` the chosen IDs for verified evidence.
5. Read `errors[].code`, including `name_in_use` and `database_busy`, rather than treating a non-completed envelope as empty.
Client-catalog refresh and live acceptance are separate from this native code merge. A running hybrid job cursor resumes the same job; completed hybrid results are bounded to the requested limit and do not have a second result page. Ranked snapshots continue to support ready-page cursors.

### Proximity profile input v2 (no source path) — 0.6.34rc4

This release supersedes the version in step 3 above: `capabilities_ladybug` should report `0.6.34rc4`.

**What changed.** The `ngram_vector` and `semantic_vector` profiles are now derived from the unit's name, content and resolved findings. The source key is no longer part of that input (`profile_input = knowledge_input` without its leading source key).
- **Unchanged:** `knowledge_input`, the legacy `vector` method and its `vector_profile_mismatch` audit, `lexical`, `exact`, `location`, `ranked` and `fuzzy`. Path lookup still works through those methods.
- **Why:** on short units the path tokens dominated both profiles. For "chaos monkey agents" every semantic top-10 hit came from the one file whose path holds the query words. Now 8 of 10 come from the personas file on a local copy of those two files, 7 of 10 on a 42-source private copy, and 9 of 10 on the committed made-up test fixture.

**Versioning.** The profile binding `candidateInput` is now `pi2:` + `logicalHash` (`PROFILE_MARKER`, `PROFILE_INPUT = ladybug-profile-input-v2-without-source-key`). Profiles written by earlier releases (binding equal to `logicalHash`) are:
- **available as qualified migration leads** in `ngram_vector` and `semantic_vector` results if the previous binding and encoder space are valid. Rank each input version independently, then combine by reciprocal rank without equating raw similarity scores;
- **reported** in `status_ladybug` → `data.deterministic_enrichment.proximity_profiles.<method>`. They count in `stale_profiles`, and the new `stale_input_version` gives the previous-version subset and `legacy_available` counts its usable vectors. There is also a limitation line, "bound to a previous profile input". `capabilities_ladybug` profile descriptors carry `profile_input`;
- **not an integrity fault.** `maintain_ladybug` does not report them; a wrong binding at the current version is still `candidate_profile_stale`;
- **re-derived automatically** by the existing Touch 1 worker's profile backfill. No command is needed and nothing is reset.

**What to expect after upgrade (measured on copy-on-write copies of the live databases).**
- About 405k positions in `jitk-knowledge` are previous-version. All go through the backfill, including those that hold no vector, because it re-verifies each record and re-marks its binding.
- Backfill takes every fourth Touch 1 step while Touch 1 has a queue, and every step otherwise. It does not wait for the queue to empty.
- Measured: all 405,149 previous-version positions on a copy of `jitk-knowledge` were re-derived in 16.5 minutes by one worker, leaving none stale. The pre-release code managed about 1 per second on a 14,000-unit source because it re-parsed the source for every position.
- Each source is prepared from its original again: local files are read and remote locators are downloaded. Changed mutable locators block with `source_changed`; their previous profiles remain qualified candidates (not verified evidence) until a scoped `rescan_ladybug`.
- Until then `ngram_vector` and `semantic_vector` (and hybrid's share from them) return fewer results, and say so in coverage. Other methods are unaffected.

**Check after upgrade.**
1. `status_ladybug`: `proximity_profiles.ngram_vector.stale_input_version` should be non-zero at first and fall over time. It reaches 0 only after changed sources are rescanned.
2. `maintain_ladybug` (read-only) must not report `candidate_profile_stale` for previous-version profiles.
3. Once `stale_input_version` is 0, a semantic search for a known short topic should no longer be dominated by one file whose path contains the query words.

## 8. Upgrade the native adapter

The canonical [universal extractor](../../languages/rust/extractor/) and [shared serialization](../../languages/rust/serialization/) are bundled in this public repository. The installer builds the exact verified native adapter in a temporary release directory before stopping existing owners or erasing a clean-build installation, then installs the executable. Clean builds use the bundled adapter and reject an explicit executable override before deletion. No private Scratchpad checkout or credentials are required. An explicitly supplied executable via `JITK_LADYBUG_EXTRACTOR` remains supported; the old `JITK_EXTRACTOR_CHECKOUT` override is retired. For source builds directly, run `bash native-adapter/build.sh /absolute/build-directory` from this directory (Cargo dependencies are locked).

## 9. Verify a release

Normal install checks identity and actual native MCP where selected. For full target acceptance: verify the exact intended package/owners, gateway authentication, named scope inventory, original evidence, fresh audit completion, representative simultaneous intake/retrieval and operation recovery. Do not claim a full SDF pass from installation, unit tests or a successful read. The [release record](../../RELEASE-1.md) and [ORT](ORT_REPORT.md) hold current evidence, known limitations and prior results. For actual private-provider acceptance the existing opt-in [test script](tests/test_private_dropbox_live.py) admits a deliberately selected authorized source; use actual owner/locator, not fixture substitution.

### Existing-owner upgrade and routing acceptance (2026-12-14)

Use the normal keep upgrade. On failure, keep the original database and configuration; do not reset or rebuild because an owner is unavailable. Use the existing `jitk-ladybug diagnostics --timeout 30 --source-filter ""` to separate direct owner checks from workspace routing; capture installer exit and native error codes together. The exact bound owner authority is `capabilities.data.owner_project` on the corrected runtime. It is not the first item of the workspace project list. A healthy local initialize is necessary but not sufficient: verify direct bound-owner retrieval and the intended gateway's explicit named-domain source inventory/retrieval, with the original source and client configuration retained. For two active workspace owners, catalog/identity checks must not recursively enumerate each other.

Before approving an installer/dependency/routing release, execute the existing reciprocal-owner and installer-probe regressions and the actual upgrade journey on the supported target using the resolved tested package/model versions (Semble 0.9.0 for this correction). A fresh install and ordinary keep upgrade are separate cases. Require actual recovery verification if a candidate fails after disrupting a previously working service; do not assume rollback exists. Do not repeat a full build for an unchanged diagnostic. See [the observed recovery and regression gates](LESSONS-LEARNED-AND-APPLIED.md#2026-12-14--pr-23-installation-recovery-exact-owner-exact-dependencies-actual-user-journey).

### Reading audit results

- `source_changed` and `source_inaccessible` describe the original, not the database. Rescan the source, or fix its access, in the owner's environment.
- A full `status` or `maintain` can take minutes on a large database. Use `status` with `mode:"summary"` for a quick check.
- `native_buffer_pool_exhausted` is a memory limit, not corruption.
- Since 0.6.34rc4 `maintain` and the full `status` list at most 500 findings and repairs; `finding_counts`, `issue_total`, `repair_total` and `verification.remaining_total` cover all of them.


## RC2.1 — payload tracing

The owner diagnostics subscriber starts disabled. Enable focused TRACE explicitly only when needed; the independent work-event spans remain enabled by default. `admit_one` traces the existing position batch immediately before insertion; MCP dispatch traces the existing response object. Use `logging_clear_ladybug` before an isolated admission and `logging_read_ladybug` afterward; `logging_disable_ladybug` disables diagnostics. The owner-local buffer retains 500 events and may contain source content; restrict access accordingly. Debug formatting of the position batch must be checked against direct storage inspection for completeness. No retrieval or storage schema changes. Build and runtime verification remain required.


## Use the logging commands correctly

Call the existing Q JITK MCP tools, not shell commands. Check `logging_status_ladybug({})`; enable with `logging_enable_ladybug({})`. For focused payload tracing, call `logging_deep_analysis_ladybug({"filter":"warn,jitk_ladybug::mcp=trace,jitk_ladybug::admit=trace"})`. Clear the owner-local buffer with `logging_clear_ladybug({})` immediately before an isolated operation (only when existing diagnostic evidence is no longer needed). Execute the actual admission or retrieval, then immediately call `logging_read_ladybug({})`. Inspect `fields.kp_payload` on write events and `fields.payload` on response events. The buffer retains only 500 events; unrestricted TRACE includes library traffic and may evict relevant events. Disable with `logging_disable_ladybug({})` when finished. Treat payloads as potentially sensitive source content; do not publish them. A response payload is not proof of the persisted KP; verify against native storage. Runtime filter changes are owner-local and do not survive restart. Check the actual installed runtime's logging status rather than assuming its startup default. Verify payload availability against the actual operation and installed version.
