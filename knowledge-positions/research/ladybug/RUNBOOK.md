# Run Ladybug JITK

## Install or upgrade

Run the [README installer](README.md) once. The default database and MCP name are `jitk-knowledge.lbdb` and `jitk-knowledge`. To select an existing database during installation:

```bash
JITK_DB=research bash <(curl -fsSL https://raw.githubusercontent.com/l00p3rl00p/barely-passable-ai-stuff/main/knowledge-positions/research/ladybug/install.sh)
```

Database names and source scope are operator-owned. JITK_DB selects the exact
file (name or absolute path); the installer never renames it. Select a
persistent default using `jitk-ladybug set-default NAME`. A missing configured
database fails explicitly instead of opening a new blank file. The native
scope record supplies the original root and authority for existing databases.
The initial default is jitk-knowledge.lbdb; a later default is not imposed.
Keep preserves the selected database and existing source inventory; explicit
overwrite or refresh requires a recovery inventory first.

## Upgrade the native adapter

The universal Rust extractor remains pinned to the same parser source. The Office XML serializer now streams all original native fields instead of materializing the entire XML value tree, and the current adapter includes the owner-context source-access checker; existing installations may still have the previous native executable. To build the corrected serializer and adapter, use a separate verified checkout of the existing `quatrus-scratchpad` repository. The exact source revision containing the updated shared serializer is `6d175a657f35d73a8fce7652f5f8de8407fa93f2`, with serializer blob `27ae9ff59179e502cb87f07c4c0b9f68bf10ae79`. The other three pinned extractor files are unchanged. For example, create a detached worktree from an existing authorized checkout without switching or overwriting a working branch:

```bash
git -C /path/to/quatrus-scratchpad fetch origin 6d175a657f35d73a8fce7652f5f8de8407fa93f2
git -C /path/to/quatrus-scratchpad worktree add --detach /path/to/jitk-extractor-release 6d175a657f35d73a8fce7652f5f8de8407fa93f2
JITK_DB=research JITK_DATABASE_ACTION=keep \
  JITK_EXTRACTOR_CHECKOUT=/path/to/jitk-extractor-release \
  bash <(curl -fsSL https://raw.githubusercontent.com/l00p3rl00p/barely-passable-ai-stuff/main/knowledge-positions/research/ladybug/install.sh)
```

Use the exact existing database name and actual authorized checkout/worktree paths. Cargo and the exact source pins are verified before stopping the native owner. An explicit invalid checkout fails instead of silently reusing an outdated executable. An explicitly supplied `JITK_LADYBUG_EXTRACTOR` executable still takes precedence; if using the checkout-build route, do not set that override. Without either explicit setting the installer retains its established executable discovery/reuse behavior. No schema change, database reset, extractor-parser revision change or separate source pipeline is required. Keep the source checkout outside the disposable installation directory. To install a verified specific public package, supply `JITK_RELEASE_REF` with its exact commit to the same installer. `JITK_EXPECTED_RELEASE_REVISION` is an optional independent assertion; a missing or malformed ref or a mismatched revision fails before changing installation state. Without an override, the installer resolves main once. After upgrade, discover capabilities and confirm data.remote_sources.source_access and data.status_audit, not just the version number.

## Manage databases without reinstalling

A fresh installation without an explicit database selection installs software only. Complete Clean Build prompts for a fresh database name (or software only) and registers the explicitly selected database. Additional databases are strictly operator-created and operator-registered; they are not part of installation. For example, `jitk-knowledge` may hold coding and SDF sources, `NovelWriting` may hold characters and manuscripts, `household` may hold cookbooks and home maintenance, and `research` may hold experiments and references. These are examples, not automatically created databases. The operator may combine or separate subject areas as desired.

In the local installed MCP, use:

| Tool | Arguments | Action |
|---|---|---|
| list_databases_ladybug | none | List managed local database names and mark the bound database |
| create_database_ladybug | name, confirm=true | Create a new independent database, leave the current database unchanged |
| register_database_ladybug | name, client, confirm=true | Register an existing database with Codex, Claude Code or Antigravity using its exact filename stem |

Clients: codex, claude, antigravity. Confirm creation/registration explicitly. Registration refuses to replace an existing name. Restart the client to discover the new MCP connection. The direct local stdio MCP retains these tools. In 0.6.24, an explicitly enabled owner workspace additionally exposes list_databases and create_database over native HTTP/shared proxy and permits exact per-call selection by scope.project. Host client registration remains local. No federation or implicit cross-domain search.

Equivalent commands after installation:

```bash
jitk-ladybug databases
jitk-ladybug create-database research
jitk-ladybug register-database research codex
jitk-ladybug register-database research claude
jitk-ladybug register-database research antigravity
```

Use only the clients you have installed. The database uses the exact supplied name, with .lbdb; the MCP connection defaults to its filename stem. No second configuration variable, package installation or database copy. Local management lists/creates named files in the installation directory; the installer can bind an explicitly supplied absolute external database path. Two external paths with the same database name cannot be registered under that same name in one client.

## Shared owner (0.6.10)

Since 0.6.13, the standard installer uses launchd on macOS or an available
systemd user service on Linux. It stops the selected managed owner before
upgrading, waits for its native lock to be released, starts the new shared
owner, registers installed clients with its proxy, and exercises MCP search.
No terminal needs to stay open. On Linux without a usable user systemd
manager the installer explicitly reports standalone stdio mode instead.

For a new service, the OS selects an available loopback port. JITK_SHARED_PORT optionally selects a specific port.
An existing managed service retains its configured port unless overridden.
The service label is derived from the exact database path. Since 0.6.29 a shared package upgrade stops and restarts every configured managed Ladybug owner belonging to this installation, including owners left inactive by a previous failed upgrade. Each existing port and access policy is preserved. Shutdown requires the native supervisor to unload the owner, its database ownership lock to be released, and its loopback listener port to be free; a still-owned lock or port is an explicit blocker, never an excuse to delete the lock inode or kill an unrelated PID. After starting the owners and probing retrieval, the installer waits five seconds and performs the same authenticated readiness check as `service-status` for every configured owner, independently of the others. Installation exits nonzero if restart, registration, retrieval verification, or final owner readiness failed; no false all-ready verdict. This is native loopback readiness, not evidence of cloud gateway reachability or corpus acceptance. Unrelated services outside Ladybug are not stopped. Logs are in JITK_HOME under the service name.
To operate the selected managed service:

```bash
jitk-ladybug service-status
jitk-ladybug service-stop
jitk-ladybug service-start
```

Stop before direct administrative CLI operations, then restart the service
after the operation. The default legacy shared HTTP policy remains unchanged. The ordinary owner workload can be explicitly enabled using the existing bearer and exact database binding (see below); separate revocable legacy source-admission credentials remain supported.
For a development-only foreground test, the existing shared-service and
register-shared commands remain available; never run them alongside a
managed owner of the same database.

Restart those clients. Their existing stdio launch mechanism now forwards MCP
messages to the same service using the SDK transport; it never opens the
database in each client. The owner creates a mode-0600 token alongside the
selected database; the proxy reads it locally. Never print or share that
token. The service stays loopback-only, rejects unauthenticated requests,
and checks the exact selected database binding on every request. Use canonical names for service and registration; a legacy naming collision is rejected. The normal credential exposes the existing remote consumer tool set (including skills);
scoped source admission is separately authorized as described below.
Discretionary reset and local host registration still require an appropriate local context. The explicitly enabled owner workspace can list and create named domains and perform ordinary knowledge operations without a second credential. For a private OpenAI Secure MCP Tunnel, configure
its local stdio command to run `jitk-ladybug shared-proxy 8765` with the same
JITK_HOME and JITK_DB environment (default `jitk-knowledge`). This does not require Tailscale, a public
listener, or handing the cloud the local bearer token. Tunnel provisioning
and actual cloud access must be tested separately.

Use capabilities and list_projects from both clients to verify the same
version, database and authority, then run an actual query. Use service-stop before opening a direct CLI/stdio owner. The standard installer manages the selected service and registrations on upgrade. A custom
database root/authority remains supported by the original explicit HTTP MCP
entry point; the shared owner recovers the actual native root and authority from the selected existing database.

## Scoped remote source admission

Authentication, the native database binding, the MCP transport and the single native owner are unchanged. The operator may explicitly grant ordinary source admission to a remote caller without granting destructive administrative operations. Without explicitly enabled owner workspace, the normal `.mcp-token` remains a consumer credential, including for previously registered stdio proxy clients. The existing owner workspace already grants ordinary scoped scan and rescan; this separate legacy grant is not required for it. Do not replace it on disk or make the service an administrator.

After upgrading the installed package and starting the selected service, create the separate grant locally (use the exact existing database name):

```bash
JITK_DB=research jitk-ladybug source-admission-token create
```

The command identifies the exact owner-only `.mcp-admission-token` credential file and database binding without printing the credential. Configure the explicitly authorized client or private gateway to use the contents of that file as its bearer credential, with the existing exact `X-JITK-Database-Binding` header. Keep the credential in the client/gateway's secret storage; never put it in source locators, tool arguments, logs or source control. The API does not accept a user-supplied role or scope override. Requests authenticate and check the database binding independently of transport; the admission grant is scoped to explicit remote source locators for `scan_ladybug` and `rescan_ladybug`. The grant adds explicit remote scan/rescan only; it does not authorize implicit whole-root scanning, access to arbitrary local filesystem paths, external observation `admit_ladybug` (not implemented), low-level writes, local management or resets/rebuild. Routine maintenance remains governed by the ordinary consumer policy; the grant adds no maintenance privilege. Revocation takes effect for subsequent requests without restarting the service:

```bash
JITK_DB=research jitk-ladybug source-admission-token revoke
```

Verify live `capabilities_ladybug`, `list_projects_ladybug` and `tools/list` using each credential; in legacy mode only the admission credential should be able to request an explicitly authorized remote source; an explicitly enabled owner workspace can also perform authorized ordinary source admission. The `scope.project` must exactly equal the existing authority. An unavailable extractor or source/provider permission still blocks actual admission; a successful MCP connection is not evidence of admission. Keep the existing HTTP host and origin checks and loopback binding.

### Private Dropbox references

A private Dropbox document can be fetched by the native owner using an explicitly provisioned, read-only Dropbox credential rather than making the document public or copying it to a replacement source. The credential configuration is local to the exact database: `<database-path>.dropbox-read.json`, owner-only regular file (mode 0600). Example structure (placeholder values only):

```json
{
  "allowed_file_ids": ["id:example"],
  "refresh_token": "<provisioned Dropbox refresh token>",
  "app_key": "<Dropbox app key>",
  "app_secret": "<Dropbox app secret>"
}
```

Use the local interactive command (no credential is printed or accepted as a command-line argument) to provision the file:

```bash
JITK_DB=research jitk-ladybug dropbox-read configure
```

To deliberately replace an existing configuration, use `dropbox-read configure --replace`. To explicitly authorize all files accessible to the existing read-only provider credential, run `JITK_DB=jitk-handar jitk-ladybug dropbox-read configure --replace`, enter `account` at the source scope prompt and `keep` at the credential prompt. This preserves existing credentials and atomically changes only the scope. Account scope is explicit, not the default; it uses `access_scope: account` instead of `allowed_file_ids`. It does not admit sources automatically or grant provider write access. For a short-lived access token, the alternative format has `allowed_file_ids` and `access_token` rather than the refresh credentials. Provision access through the official Dropbox API/OAuth app with `files.content.read` and only the intended account/content; the optional native file allowlist further restricts individual file IDs. Explicit account scope delegates file access to the provider credential. Do not reuse the MCP bearer as a Dropbox credential, ask the model to access secrets, forward client OAuth tokens to another service, create public links, or grant write scopes. Do not commit the credential file. Consult the [official Dropbox HTTP API](https://www.dropbox.com/developers/documentation/http/documentation#files-download) and [OAuth guide](https://developers.dropbox.com/oauth-guide) for provider credential provisioning and refresh.

The private locator identifies the actual provider file ID, revision and name, not a transient download URL or a local filesystem copy:

```text
dropbox://file/id:example/a1b2c3d4e5f6/example%20document.docx
```

Use the exact Dropbox-returned `id`, `rev`, and filename, percent-encoding the filename as a URI path segment. Dropbox sources require `reference` mode; `ingest` is explicitly rejected. A representative ordinary admission call is:

```json
{
  "scope": {"project": "research"},
  "sources": ["dropbox://file/id:example/a1b2c3d4e5f6/example%20document.docx"],
  "source_mode": "reference"
}
```

Send these arguments to `scan_ladybug` through the source-admission credential. The native owner checks the configured authorization scope, uses the pinned revision, verifies the returned provider identity, revision, filename, size and Dropbox content hash, and then hands the original bytes to the same universal extractor/native emitter/KP writer. The source key is tied to the provider file ID; the admission version is the SHA-256 of the original bytes. Reference mode retains native metadata and the digest, not a second persistent content copy; subsequent source-backed retrieval re-fetches the pinned provider revision. If the reference cannot be fetched or validated, report the failure rather than falling back to cached/exported content. A changed provider locator or source mode requires explicit source lifecycle action, not silent replacement.

Inspect the actual outcome and operation ID, then use `list_sources_ladybug`, source-backed search, resolve and verify to establish successful admission and retrieval. Distinguish inaccessible sources, incomplete extraction and exact-scope denial. For a cloud gateway, confirm it exposes the actual native scan/rescan operations and is configured with the intended admission credential—native discovery does not by itself publish new connector tools. Existing clients using the consumer credential continue to discover their original tool surface.


#### macOS: secure input appears stuck

The interactive credential prompt uses Python's hidden terminal input. If pasting a long access token and pressing Return does not complete, cancel with Control+C; do not paste the token into a chat, shell command, process arguments, or log. The following local workaround was exercised on a real Mac. It uses the installed package's existing validated owner-only credential writer and reads the token directly from the macOS clipboard. Substitute the intended existing database name. No new credential store, transport, or provider access is introduced.

```bash
JITK_DB=research ~/jitk/jit-ladybug/tools/jitk-ladybug/bin/python - <<'PY'
import os, sys, subprocess
from pathlib import Path
from jitk_ladybug_runtime import entrypoint
sys.path.insert(0, str(entrypoint.HERE))
from database_selection import selected_database
from remote_sources import write_dropbox_credentials
state = Path(os.environ.get("JITK_HOME", Path.home() / "jitk/jit-ladybug"))
with open("/dev/tty") as tty:
    print("Exact Dropbox file IDs (comma separated): ", end="", flush=True)
    ids = [i.strip() for i in tty.readline().split(",") if i.strip()]
    print("Copy the scoped access token from Dropbox now, then press Return.", flush=True)
    tty.readline()
token = subprocess.check_output(["pbpaste"], text=True).strip()
print(write_dropbox_credentials(selected_database(state),
    {"allowed_file_ids": list(dict.fromkeys(ids)), "access_token": token}))
PY
```

Copy the real token only after the prompt; do not paste it into the terminal. Copy harmless text afterward to replace the credential in the clipboard. The writer refuses to overwrite an existing credential unless explicitly authorized. Its successful receipt confirms local configuration only; the exact provider-authorized original read and native admission must still be tested. This is a fallback for blocked secure input, not a replacement for the ordinary interactive workflow or a long-lived authorization flow.

### Gateway activation and production acceptance

The gateway is an optional authenticated transport adapter, not a knowledge store or an independent authorization engine. Release 0.6.12 supports native 0.6.21–0.6.24; older native releases retain their existing single-domain behavior. See [gateway configuration pattern](#gateway-configuration-pattern) for owner workspace activation. The legacy explicit-locator admission grant is supported on native 0.6.22 and later, without expanding native administrative privileges. The expected native source revision is release metadata, not an attestation of the running host commit.

Verify genuine gateway authentication, native version, exact database binding, project and tool availability before dispatching. Missing/revoked grants or wrong binding must fail closed. Gateway compatibility alone does not authorize scan/rescan. Native receipt reconciliation uses the exact project and operation ID after an interrupted or unknown mutation; no automatic retry.

Execute the opt-in [real private Dropbox acceptance script](tests/test_private_dropbox_live.py) from the authoritative checkout using the installed native Python environment, supplying the **exact existing database path**, **existing shared port**, and **actual pinned provider locator** (not a credential):

```bash
"${JITK_HOME:-$HOME/jitk/jit-ladybug}/tools/jitk-ladybug/bin/python" \
  tests/test_private_dropbox_live.py \
  --db /absolute/path/to/existing.lbdb --port 8765 \
  --source 'dropbox://file/id:example/a1b2c3d4e5f6/example%20document.docx'
```

Run from the Ladybug implementation directory; replace example values with the real authorized selection. This intentionally admits the source into the specified database in reference mode. The test checks authorization and wrong binding, authentic provider admission, exact provider identity and version, original-byte reconstruction, bounded structural access and no-op rescan. Also verify the actual hosted gateway with its grant, source discovery and bounded native retrieval. Do not substitute a mock provider or a copied document; a passed component test is not live provider acceptance. A large original Word-document component test established the default native buffer path and bounded Office XML node retrieval, not ranked body-text retrieval. Avoid requesting unbounded full native observations across a small gateway runtime.

## Installed skills

The installer copies [jitk](../../skills/jitk/SKILL.md), the storage-independent method, and [jitk-ladybug](skills/jitk-ladybug/SKILL.md), the Ladybug MCP binding, into each client’s global skill directory and verifies the copied SKILL.md.

The generic skill explains how to retrieve, connect and verify knowledge; the Ladybug skill explains how to operate this implementation. Both are distinct from the upstream LadybugDB engine skill.

The installed MCP also publishes both skill bundles through `jitk://skills/<name>/<file>` and the read-only `native_skill_ladybug({"name":"jitk-ladybug"})` tool. The bundle returns generic JITK first, then the target skill, including companion files and content hashes. Clients can copy these files into their own skill directories; remote servers never write client files. The installer copies from the installed package. No separate skill revision is maintained. Capabilities also advertises when each skill applies. The official upstream `ladybug-skill` is discoverable by name through the same tool as a source reference only, for explicitly authorized engine development. It is not automatically installed or loaded, and does not authorize direct queries against a live JITK database. On an empty or partial search, or applicable operational failure, the MCP provides a short relevant skill pointer; ordinary successful calls do not append skill content.

For optional skill-aware resonance, obtain a skill's `resonance_cue` from capabilities or the bundle. If guidance helped retrieve useful evidence, resolve the actual canonical record and explicitly reinforce that record with the cue and its successful retrieval receipt. Activate that same cue to recall useful evidence. This is evidence recall associated with a skill revision, not a score of skill effectiveness; no implicit reinforcement or skill rewriting.

## Verify and use

```bash
codex mcp list
claude mcp list
JITK_DB=research jitk-ladybug status
```

Close the database's active MCP owner before inspecting it via CLI. Each MCP capabilities response identifies the bound database; list_projects_ladybug and list_sources_ladybug verify project and source scope. New databases use their own databases/NAME/sources directory and authority NAME; pre-existing native scopes are unchanged. Keep original external documents outside the disposable installation boundary. For a database whose existing authority or source root differs, use the explicit CLI --db, --root and --authority together rather than silently rebinding its scope. A missing JITK_DB fails closed.

The entry point without arguments launches stdio MCP. Use jitk-ladybug --help for existing operations. PDFium and the established Rust adapter are discovered at their installed paths. To build a missing adapter, supply the verified shared source checkout with JITK_EXTRACTOR_CHECKOUT, or supply the existing executable with JITK_LADYBUG_EXTRACTOR. Repair missing dependencies using the README installer. Managed shared mode is the installer default where a native user service manager is available. A separately configured HTTP service retains its own launch configuration. Full SDF acceptance is not established.

## Guided operations

Call `guide_ladybug` with intent reset, replace, find, connect or help. Present live choices and consequences before any confirmed action. The same tool is exposed through stdio and shared HTTP; consumer HTTP remains scoped and cannot execute administrative resets or enumerate unrelated databases. The local database list remains available via `jitk-ladybug databases`.

## Durable operational inventory

Each database has a human-readable NAME.toml registration export and NAME-sources.jsonl source export alongside its database file, with ten daily dated metadata snapshots in backups/. The export includes the source mode (reference or ingest). Exports are never read into discovery or automatically imported. The application uses live native data and actual client registrations. Existing databases are not moved; new managed databases use databases/NAME/NAME.lbdb. No database files are backed up. No extra daemon. A missing file fails closed, even with explicit CLI root/authority. An installer without an existing selected database installs software only.

### Interrupted installation and maintenance

Only one installer per installation path may run; the kernel releases its mutex if the process dies. An overwrite or refresh prepares a temporary native replacement under the existing database ownership lock. It publishes only after successful native checkpoint/close; a failed refresh or killed staging process leaves the original intact. A retry under the same ownership lock removes abandoned rebuild staging. Do not manually delete, rename or change permissions on a live lock. If a database path changes while open, MCP rejects requests until the original path is restored or the owner is stopped and explicitly reconnected. Complete Clean Build rechecks the service supervisor and installation directory identity before deleting.

## Routine Refresh (0.6.23)

- **Native storage:** Ladybug 0.23.1 automatically checkpoints its WAL with the existing configured 128 MiB threshold. See [native configuration](https://docs.ladybugdb.com/cypher/configuration/) and [transaction/checkpoint documentation](https://docs.ladybugdb.com/cypher/transaction/). Checkpointing is not a claim of file-space reclamation.
- **Automatic:** the running shared HTTP owner extends its existing daily source-registry task at 00:00 UTC with the same bound-project Refresh; the initial startup inventory snapshot is unchanged. Ladybug 0.23.1 exposes automatic checkpoint settings and manual CHECKPOINT, but no supported completion callback in the inspected Python SDK. Refresh invokes the existing native checkpoint path when needed; the established daily registry cadence is the fallback, not a mandatory cadence for other targets or an engine checkpoint event. Review any change of cadence with the user. No new launchd job, additional database connection or external agent. It logs the checked/repair counts or remaining issues and continues the inventory task even if Refresh fails.
- **On demand:** ask for “Refresh.” Call `maintain_ladybug` with `{"scope":{"project":"<bound project>"},"apply":true}` using the existing authenticated database-bound consumer credential. `apply:false` (default) remains audit-only. Inspect findings, repairs and verification.remaining; completed means the operation ran, not that all remaining issues are resolved.
- **Scope:** verify source/version, recorded deterministic access (including scope/grouping and expected input digest for touched knowledge), native graph/vector state and retained findings. Restore only supported, previously recorded access from current verified evidence. Report undeclared, stale, inaccessible, ambiguous or unsupported access; first-time deterministic enrichment or rescan uses the existing separate operation when explicitly selected or otherwise authorized under the source/change policy. Do not automatically admit or prune sources, reset, start an intelligence task, or forward an unresolved finding to an LLM. A refresh never consumes an intelligence touch or changes originals. Destructive reset remains separately authorized.
- **Deployment:** upgrade the selected native owner to 0.6.23 with the existing installer/service lifecycle, preserving database and source registry. Confirm version, exact binding, and authenticated audit first. A real apply is an intentional maintenance operation; do not manufacture corruption in production to test it.


## Owner workspace — ordinary knowledge operations (0.6.24)

The default legacy connection remains bound to a single database. For an owner-operated private gateway, enable the ordinary knowledge workload at the existing native owner with `JITK_MCP_WORKSPACE=1`. This is an operator choice of use case, not a new role, identity system or credential. Keep the existing bearer, proxy and exact database binding. Gateway 0.6.12 requires the configured exact anchor binding and the native-reported matching binding for workspace access; legacy 0.6.21–0.6.23 remain usable under their existing single-database behavior. The older separate scan/rescan grant remains explicit-locator-only, confined to its original database, and does not grant workspace selection.

1. List managed domains with `list_databases_ladybug`. A new independent named database is created with `create_database_ladybug` arguments `{"name":"jitk-knowledge","confirm":true,"request_id":"create-jitk-knowledge"}`. Creation does not change the selected default or the anchor.
2. Every scoped call requests exactly one authority, e.g. `{"scope":{"project":"jitk-knowledge"},"query":"MCP authorization","method":"ranked"}`. Scan, rescan, deterministic enrichment, source-backed retrieval, Refresh and evidence-based reinforcement operate on that domain. Use stable request IDs for mutations and query that same project for reconciliation. An unreachable, ambiguous, wrong-name or colliding authority does not select a substitute. Source roots are managed per database; nothing authorizes arbitrary host paths, host registration or reset.
3. An idle domain is opened once for the exact operation by the native runtime; a running managed owner is contacted through its verified existing native connection. A separately running owner retains its own operator policy; enable its workspace explicitly if its ordinary scan/rescan/enrichment is wanted. The anchor opt-in does not silently expand other owner policies. The native owner is the sole writer.
4. HTTPS locators are explicitly allowlisted; no redirects or publicizing private documents. The original response Content-Type may identify the native extractor format for extensionless URLs; identity and pinned version are still derived from the exact URL and original bytes. Private Dropbox references use their separate read-only provider credential and stable file-ID/revision locator. Relative local file scans are confined to the selected native source root.

### Routine Refresh

Automatic Refresh runs the native owner's existing maintenance cadence (00:00 UTC fallback; no supported checkpoint callback in the inspected Ladybug SDK). Active owners run their own scope; the enabled owner also visits idle managed domains without opening a second owner. An owner restart can miss the scheduled run; the explicit human Refresh remains available. The owner uses native checkpoint policy, not an LLM or a new maintenance service. `maintain(apply:true)` verifies existing record integrity and recorded access before repairs; reports unsupported/corrupt/deferred items rather than deriving from unverified evidence. Previously accepted source-reconciliation discoveries can be rebound only after exact current evidence verifies; explicit resets and ambiguous legacy retention are not automatically replayed. No first-time touch advancement, automatic discovery or reset. Separate deterministic enrichment remains callable; automatic post-admission assessment runs independently of Refresh (0.6.25).

### Gateway configuration pattern

This is the reusable procedure for an operator-controlled authenticated MCP gateway, including a hosted Worker. Keep the actual deployment address, account, access settings, private source inventory and credential values in private deployment configuration, not a public repository, README, Issues or tool transcript.

| Protected runtime setting | Purpose |
| --- | --- |
| `JITK_MCP_URL` | Existing exact HTTPS native MCP endpoint, configured by the operator |
| `JITK_MCP_TOKEN` | Existing native bearer secret, injected by the trusted runtime |
| `JITK_EXPECTED_DATABASE` | Exact anchor database filename, including extension |
| `JITK_DATABASE_BINDING` | SHA-256 of the exact resolved native database path; required for workspace |
| `JITK_MCP_ADMISSION_TOKEN` | Optional existing legacy explicit-locator admission grant, not required in owner workspace mode |

The gateway must have its own trusted inbound authentication/authorization boundary; the fixed upstream bearer is not an inbound caller credential. A managed hosting platform may provide and enforce that boundary. A standalone Worker must enforce equivalent access before dispatching any request; do not expose the forwarding code as an anonymous public endpoint. Keep HTTPS, verified exact native identity, scope and binding, no alternate upstream, no manufactured successful results, no secret logging, and native tool discovery. Runtime configuration stays outside Git. The gateway is not the database owner and must not contain a replacement corpus.

Before changing the native owner, use its existing service-status output to derive the actual non-secret binding, rather than guessing its path. For example, substituting the operator's actual already-selected database name for `research`:

```bash
JITK_DB=research jitk-ladybug service-status
JITK_DB=research jitk-ladybug service-status | python3 -c 'import os,sys,json,hashlib; from pathlib import Path; d=json.load(sys.stdin); print(hashlib.sha256(os.fsencode(Path(d["database"]).resolve())).hexdigest())'
```

Check the returned filename, port and service correspond to the intended owner. Configure the exact resulting binding and expected filename in the protected gateway environment before enabling workspace. Preserve the existing authenticated upstream, bearer, proxy and tunnel. Install using `JITK_DATABASE_ACTION=keep`, the actual `JITK_DB` and existing `JITK_SHARED_PORT`, `JITK_MCP_WORKSPACE=1`, the verified adapter checkout and the existing approved HTTPS host allowlist merged with any newly authorized hosts. Follow the [adapter upgrade procedure](#upgrade-the-native-adapter). Existing unrelated owners preserve their policies and configured ports. The older adapter may not include the Office streaming correction.

After upgrade, verify `service-status` and live gateway capabilities. The workspace-enabled native release must report the intended anchor binding, availability and exact per-call selected domain. Verify unauthorized and wrong-database denials; list/create and query independent domains, scan original sources in reference mode, retrieve exact evidence and reconcile actual receipts. Do not substitute a test DB, cached result or export for the selected authority. No whole-database erase or new bearer is required for ordinary operations.

For cross-domain investigations, call the authorized domains independently with their explicit project scope and assemble qualified evidence at the point of use. Do not copy source bodies into the gateway, silently query every domain, or treat previously reinforced leads as factual authority.

Private Dropbox: only when the Mac owner has provider read authorization, use the previously documented provider setup, file ID + revision and exact original locator, now with the ordinary workspace bearer rather than requiring a second admission token. A native reference-only receipt, original span retrieval, and isolated scope are the actual acceptance gates. A cloud connector reading a document is not proof the Mac can fetch those bytes.

### Owner-context source-access checker

The source check is part of the existing Rust adapter. Use the existing installer with the exact verified shared extractor checkout to rebuild that adapter when releasing this change. Do not treat an older binary as support for the new access protocol.

- Direct public HTTPS and the existing pinned-revision Dropbox reader retain their established behavior.
- In ordinary owner workspace mode or a local administrative scan, an allowlisted `https://raw.githubusercontent.com/OWNER/REPO/40_HEX_COMMIT/PATH` locator that receives HTTP 401, 403 or 404 can be read through the installed `gh` CLI. It uses the existing login in the actual owner process, an exact commit/file identity, read-only GitHub API calls and the original bytes. The locator must contain an exact 40-hex commit and path segments consisting of letters, digits, dot, underscore or hyphen (no dot/dot-dot path traversal). No token is supplied to the MCP. If the CLI cannot read the source, use the application's normal authorization flow in that execution context and retry the same locator. A 404 alone does not establish why access failed.
- To use another already-authorized CLI, the operator may configure its read-only capability in `JITK_LADYBUG_SOURCE_READERS` as a JSON object keyed by an **exact already-allowlisted HTTPS host**. The existing JITK_LADYBUG_REMOTE_HOSTS allowlist is comma-separated, with exact hostname or host:port entries. Each reader value has `argv` (an executable and literal arguments, with a standalone `{url}` token for the exact locator) and optionally an authoritative `media_type`. No shell command or credentials are supplied by an MCP caller. No service catalogue is required. The configured reader must emit the original file's bytes on stdout, fail nonzero on denial, and not follow unauthorized redirects. For example, for an operator-approved direct HTTP reader using its existing configuration:

```json
{"source.example":{"argv":["curl","--fail","--silent","--show-error","--proto","=https","{url}"]}}
```

The managed service preserves this operator policy per database through its existing start/stop mechanism. Configure readers in the owner service environment; keep credentials in the application’s authorized credential store, never in reader argv, the JSON configuration, or tool data. Capability configured_readers:false means no additional configured reader, not that public HTTPS, GitHub or Dropbox access is universally unavailable. The CLI is discovered in its actual owner environment (including standard installed-tool paths); a terminal login is not proof of service-context access. Narrow legacy source-admission grants retain their previous rights and do not inherit owner CLI access. Reader failures preserve `source_inaccessible` and add `access.reason`, `access.action`, `access.execution_context`, and observed HTTP status when available. No source bytes or credentials are logged in access errors. Successful references retain their original locator and digest; an unavailable or changed original fails closed. Browser-only sessions and unknown CLI protocols are not automatically supported.

## Slow status and database naming — operational acceptance

`jitk-ladybug service-status` checks authenticated loopback MCP initialization, not corpus integrity. `list_sources_ladybug` reads the native source inventory without fetching originals. `status_ladybug` is the SDF fresh read-only maintenance audit, with native storage information; it uses the same `Kit.maintain()` handler as the maintenance operation. A populated database can take much longer than an empty one. If an SDK status is slow, it returns `outcome: running` and `operation_id` promptly; call **the same** `status_ladybug` with the exact `scope.project` and returned `operation_id` until it reports a final outcome. Use the latest returned operation ID if a workspace route hands off to the selected shared owner's audit. Polling does not start another audit. The result is a fresh audit at its recorded check time, not a cached data substitute. Job handles are bounded and owner-process-local; after restart/eviction the outcome is unknown and a new read-only status can be requested. `maintain_ladybug apply:false` remains the explicit full diagnosis; `apply:true` is repair, not a readiness check. A ready response does not certify all sources, and a long full audit still serializes mutations and graph-finalization/coverage operations, while the bounded native retrieval snapshots introduced in 0.6.31 can retrieve already admitted evidence independently.

The installer's last step is a ranked search through the actual shared proxy, not an all-source acceptance audit. The verifier reports completed coverage or explicitly PARTIAL coverage when at least one exact source-backed excerpt passes its byte-span and SHA-256 check. A failed tool, missing structured result, operation error or partial result without verified evidence remains a verification failure. The prior generic `RuntimeError: Shared MCP retrieval failed` could occur after successful installation: the live 0.6.24 owner reproduced it with 15/19 sources searched, six exact excerpts and four changed content digests. Do not reset or reinstall a running owner just because of this old installer message. Inspect the actual project and source coverage, and refresh/re-admit changed sources only under the existing explicit authorization. See [the installed-owner test](MCP-ACCEPTANCE.md#installed-owner-verification-and-source-freshness-2026-12-01).

When status alone times out, compare authenticated readiness, actual native source inventory, and a fresh scoped audit. Do not rebuild, reset, change default or raise transport timeouts just to get a response. A successful source inventory combined with a slow audit indicates the operation is expensive; it does not establish the reason for an earlier loopback initialization timeout or prove healthy content. Check real audit completion after upgrading the owner. In the live follow-up, running receipts succeeded but subsequent polls returned an invalid native MCP JSON response; final health is not known. Diagnose the actual completed response and the existing transport before changing timeouts, truncating issue details, or updating the gateway.

**Rename:** there is no supported rename operation. Do not rename a managed `.lbdb` file or its containing directory while owners or clients use it. The native project authority and absolute source root are stored in the database; file rename changes the database binding, managed service identity, token/configuration filename references and client/default paths, but not the stored authority. Moving the source directory can make the database fail to open. Canonical record IDs include project authority. For an empty incorrectly named domain, create the correct name explicitly with `jitk-ladybug create-database NAME` (or authorized `create_database_ladybug`); leave the old database intact until the operator explicitly retires it. For a populated domain, export the native source inventory and explicitly scan the original locators in the new domain; verify source versions, counts and original evidence; do not treat the inventory as source content or imply enrichment/resonance automatically migrated. Correcting the default is independent (`jitk-ladybug set-default NAME`).

**Dropbox:** The existing native API read path is independent of third-party CLI installation; [dbxcli](https://github.com/dropbox/dbxcli) and [rclone](https://rclone.org/dropbox/) are CLI options with separate provider authorization. Installing either does not configure Ladybug's pinned-revision Dropbox reader. If `dropbox_read_access_unconfigured` is returned, use the existing local `dropbox-read configure` workflow for the exact selected database (see Private Dropbox references above). Never pass provider tokens through a chat or gateway. Re-run the same two exact private original locators and verify reference receipts and independent source resolution; cloud connector metadata discovery alone is not the test.

### Native text retrieval and delivery metrics

For Office/PDF/reference or ingest documents, use ranked with a bounded limit and explicit source scope where known. Results use the already-admitted native KP, version, original digest and a labelled native coordinate (`native_parser_input` for Office XML member slices, `native_parser_output` for PDF pages or transcoded text). Do not interpret these as byte offsets in the compressed file. Resolve a returned ID for exact native evidence; resolving the source root intentionally returns the whole original. No need to request the full native observation or enrich all positions. Image metadata is supported; image OCR and dynamic browser rendering are not asserted by this file retrieval path. Lexical/fuzzy/token-overlap column limitations do not prove absence; use ranked explicitly.

Use `status_ladybug` on the selected scope to inspect `data.retrieval_metrics`. These are bounded operational counters for the current owner metrics window, not a historical knowledge store. `data.retrieval_receipt` records what was returned: classification, extent, position count, evidence bytes and timestamp. Evidence bytes are delivered passage text or resolved bytes, not provider download bytes or token counts; unrestricted native observations are flagged separately. Call `native_retrieval_feedback_ladybug` once with the same scope, receipt event_id and actual outcome (`jitk_sufficient`, `independent_verification`, `external_fallback`). Never infer external actions or report fake use. Unreported stays unknown; expired/restarted receipts cannot be replayed. Counters reset at owner restart or idle-window eviction. Skill recommendations and explicit native skill fetches are separately counted; fetch counts do not establish application. Reuse loaded skills; recommendations remain short, exceptional response pointers.

After the normal keep upgrade, verify capabilities, refresh the cloud client catalog, query the existing Handar reference sources with ranked and verify exact native spans and receipt metrics. Do not reset, re-admit, rescan or copy manuscripts solely for this retrieval fix. Do not claim production acceptance until the actual owner answers.

## Automatic deterministic Touch 1

The native owner starts the independent worker on stdio MCP, shared HTTP MCP, and persistent JSON-lines session startup. Only terminal scan/rescan or other acknowledged intake wakes it after finalization (including terminal partial failure); periodic checks resume pending work, including pre-upgrade backlog. It uses the existing single owner and 256-position native transactions. An enabled managed workspace also visits exact idle domains; active domains run their own worker. No new daemon, second writer, LLM, provider authorization, source admission or MCP operation is introduced.

- Touch 0 is committed before background work. Ranked and exact source resolution are available irrespective of assessment. The worker yields between batches; original acquisition/verification of one large source can contend for the owner lock. Standalone one-shot CLI intake durably leaves eligibility for the next hosted owner; it does not start a separate daemon. Since 0.6.26, cooperative CLI intake maintains an operational marker in the native domain across document-level owner releases. Foreground reads remain possible, but automatic Touch 1 waits for the complete batch and link finalization. If interrupted, rerun the original cooperative scope after the original process ends; do not reset the database. Existing active owners must use the updated worker to honor this marker.
- Verify original bytes, native observation and complete admission receipt; reuse the writer crosswalk. Evaluate every pending active KP, not only the root. Retain native containment. Missing Markdown event and Office XML enclosing text/container shortcuts use actual native identities. The existing lexical hash space is used only for bounded textual roots, Markdown start spans and named tree-sitter entry points with original lexical evidence. PDF, images, transcoded text and other units without useful additional access can legitimately need no change. Ranked native text retrieval is already independent of this access.
- A substantive delta advances Touch 0 to Touch 1. A completed no-op stays Touch 0 with a native operational assessment marker. No-op and already touched positions are skipped before source acquisition. Explicit reset-enrichment defers those exact IDs; intentional scoped manual enrichment remains available. From 0.6.28, explicit and autonomous assessment use the same original-text token and native-unit eligibility: filenames, empty or punctuation-only source text alone cannot create proximity or advance a touch. A group-only delta remains valid. An explicit no-op returns `no_useful_delta` and records eligibility assessment without changing the canonical record. No automatic deletion or reset of historical enrichment on upgrade. New-version IDs are separately eligible. No extra KP, duplicated original/body, or canonical schema change; one native operational column is migrated on opening an older database.
- Stale, inaccessible, incomplete or corrupt source remains pending; process other sources and retry blocked sources after a delay. Failed batches remain atomic. Supply existing provider authorization or repair the source via established policy; never substitute an export. No forced vectors, synthetic OCR or semantic inference. The lexical vector profile is unchanged; vector coverage can be partial even with zero pending assessment.
- Inspect `capabilities_ladybug.data.deterministic_enrichment` and fresh `status_ladybug.data.deterministic_enrichment`: `pending`, `assessed_noop`, `deferred`, `touch_1`, `touch_2_3`, `active`, `rule`, and last batch where available. `cooperative_intake_pending` identifies a deferred whole-batch boundary. These are selected-domain counts, not inferred LLM use or a promise that every KP has a vector. Poll returned status operation ID as usual. Refresh verifies/repairs recorded access; it never initiates first-time enrichment.
- Upgrade via the ordinary install command. Existing sources, source modes, native adapter and gateway remain in place. Do not rescan or reset to enable assessment. Verify capability and observe selected-domain counts; allow time for a large backlog. Production backlog duration and provider availability are not established by isolated tests.

### Cross-owner compatibility (0.6.26)

Managed native workspace routing verifies the actual authenticated MCP identity, exact database binding and project authority, framework, destination and UKC record contract; a compatible different implementation release is not rejected. Local install/service readiness still verifies the intended installed release; this is deployment verification, not an independent component compatibility requirement. Unsupported operations and mismatched contracts remain unavailable.


## Evolving retrieval and working sets

- Discover live `capabilities_ladybug.data.ranked_continuation` and `iterative_discovery`. The normal search limit is 50 KPs, maximum 200. `batch_size` still controls native source batches, not return count. Other methods retain their advertised candidate/edge bounds; ranked is currently the method supporting continuation.
- Initial ranked search example: `{"scope":{"project":"example"},"query":"Clouse","method":"ranked","options":{"limit":50}}`. If outcome is running, reuse exactly the same query, scope, method and options, adding `"cursor": "<actual data.pagination.next_cursor>"` inside options after the advertised retry interval. A ready page's next cursor works the same way; its limit may be changed between ready pages. Stop on sufficient evidence or exhaustion, not an arbitrary number of passes.
- Each initial ranked search verifies the current authorized originals and native observation, then retains only bounded transient result rows/excerpts in the existing owner's memory. No disk/source copy/index. Snapshot maximum 4,096 rows or 8 MiB; four snapshots per owner, four read jobs; expires after 15 minutes or eviction/restart. Page rows maximum 200; serialized result rows bounded by 2 MiB, transport wrapper adds overhead. Counts and `snapshot_truncated` disclose bounds. Ready pages verify current native admission registry and active identities without re-fetching originals; evidence is explicitly verified as of snapshot creation. Fresh independent source proof uses resolve. Expired, mismatched or changed snapshots are typed failures; no hidden restart. Actual native timings exclude gateway/client transport.
- The installed probe explicitly requests five KPs and follows the existing read handle, preserving partial-coverage acceptance semantics. A completed transport request is not corpus health certification.
- Use the actual `native_working_set_ladybug` extension with canonical `ids` (up to 2,000 distinct across both sets), optional `compare_ids`, `filters` (`source_prefix`, `kind`, `min_touch`, `max_touch`), `group_by` (`source`, `source_version`, `kind`, `touch`), `include_graph:true`, optional relation_types/edge_limit, and limit (50 default, 200 max). It reads only existing active metadata and recorded induced edges; counts, overlap, filtering and graph coverage are deterministic. Unknown IDs are reported, not replaced. Induced graph components are computed only for a complete bounded edge view. This is a transient set and not refreshed original evidence or semantic contradiction detection.
- Select the next method based on received evidence: `hybrid` with `options.methods:["resonance"]` and `hops:1` combines learned-use leads and graph; `vector` explores proximity; `hybrid` with `methods:["structural","vector"]` uses location/proximity; `methods:["structural"]` and `hops:1` adds observed graph structure. These are examples, not a required sequence. Pass selected IDs to deterministic enrichment only where useful and authorized; a rule-backed real delta may advance Touch 1. Semantic proposals use the existing evidence-qualified `enrich` boundary; neither retrieval nor temporary edges advance a touch. Use ordinary deterministic code for arbitrary additional comparisons; do not ask the LLM to process records individually.

## Native Arrow transaction lifetime (0.6.30)

The pinned `ladybug==0.23.1` driver caches prepared plans by distinct Arrow scan object identity. This can retain native memory across many COPYs even though the application closes query results. The native emitter, KP writer, source-link and edge-repair transactions now retain the same single Database/file owner but use a public connection for the entire COPY-bearing transaction, closing it only at its terminal outcome. Non-COPY transactions retain their previous connection. No schema migration, reset, parser rebuild solely for this change, or source rescan is necessary. Use the normal pinned keep-mode installer; it preserves all configured owners and their settings. After install, verify exact running version, all owner readiness, scoped source inventory, fresh status audit receipt and original evidence. A running/unknown audit is not healthy; reconcile any uncertain mutation before retrying.

For a development-only actual pinned-engine regression run `python tests/test_bulk_transaction_lifetime.py` from this directory with the pinned dependencies. The test uses an isolated database and original, checks 150 native typed COPY transactions, rollback, nested-transaction refusal, owner/read-connection continuity and exact reopen. See measured [MCP acceptance](MCP-ACCEPTANCE.md#native-arrow-transaction-lifetime--0630). This correction bounds prepared-plan lifetime *between transactions*; it does not bound one huge source batch or establish a fix for external ingress, status response transport, or same-domain contention. Do not change driver private caches, introduce raw consumer Cypher or turn an unknown commit response into a replay.

## Native request concurrency (0.6.31)

There is no SDF requirement for a single writer connection or global request serialization. One native file/Database owner remains an operational property of this Ladybug adapter. Within that owner, the SDK seam permits up to two concurrent request-local native read-only transactions for retrieval, source inventory and scoped operation receipt lookup. Each transaction sees a coherent committed snapshot; exact evidence still requires current authoritative source version and span checks. Newly emitted but unadmitted positions are not retrievable. The prior source's read can finish before a separate source's intake acknowledges; a subsequent fresh read may observe additional committed sources. Ranked continuation still checks the current admitted registry and active identities and fails closed if the snapshot changed.

Scan mutations remain serialized with other mutations and preserve exact request-ID replay/conflict semantics; new source admission may run concurrently with these read snapshots. Full maintenance audit still owns the mutation lane but need not block unrelated exact/ranked reads. Graph traversal and graph-dependent queries, project-wide count/list answers and export wait for intake/link finalization; answer by exact get/resolve ID can use the read snapshot. Rescan/rebuild/reset, repair and other multi-stage mutations drain readers before proceeding. The atomic background Touch 1 batch can overlap read snapshots; those snapshots see the committed state before or after the complete native delta. Verification by exact ID waits for scan publication, not a separate full audit. No simultaneous same-domain writes are claimed. Separate managed domains retain their own existing owners. A canceled native operation may still finish; query its actual operation receipt before retrying an uncertain write. Do not treat cancellation as rollback.

Run the development-only tests/test_request_concurrency.py with the installed pinned adapter and Ladybug engine in a disposable environment; optional JITK_TEST_PREVIOUS_OWNER points to the exact previous runtime source directory for the same measured comparison. The real local TLS fixture delays delivery of an authoritative original, and the test checks real independent HTTP clients, replay/conflict, source drift and restart audit, as well as emitter/writer publication and repeated cancellation. See [acceptance](MCP-ACCEPTANCE.md#native-request-concurrency--0631). Apply using the existing verified keep-mode installer; no reset/reingestion, source migration, parser rebuild solely for this change or altered credential policy. Production Mac acceptance is distinct: verify the advertised running release, each owner's readiness, source inventories, fresh audit/receipt, and actual original evidence; do not infer deployment from a published Git commit.


### Roadmap and release selection — 2026-12-01

See the [active engineering roadmap](../../ROADMAP.md#current-ladybug--mcp--gateway-engineering-roadmap--2026-12-01) for verified and open native/MCP opportunities. The gateway is deployed independently, so no Mac install is required for a gateway-only correction. Main remains 0.6.30; the 0.6.32 reconciled candidate is available for deliberate keep-mode acceptance through the existing installer using `JITK_RELEASE_REF=refs/heads/native-concurrency` (optional exact commit assertion). A live version string alone does not prove package revision. Do not downgrade an existing 0.6.31 or promote the candidate without ORT acceptance. No reset, domain switch or re-admission is needed.

## Same-domain concurrent intake, query policy and receipts (0.6.32)

The 0.6.31 section above is historical. The current candidate permits two independent source-preparation/admission operations in each active owner, with ordinary native request-intent transactions and read snapshots able to overlap; exact source/request leases protect identity. The pinned Ladybug COPY/checkpoint conflict was reproduced even on different tables. Only the necessary bulk publication and graph/link finalization boundaries remain serialized. Do not equate concurrent intake with simultaneous COPY commits. Complete graph/lifecycle operations still wait for the required publication boundary. The SDF, canonical source/evidence model, deterministic writer, universal extractor and gateway mission are unchanged.

Use a stable caller request ID for each distinct mutation. On an active duplicate, inspect the returned operation ID and queued/running state rather than starting another mutation. Poll scoped operation status with that identifier and inspect the nested authoritative outcome and queue/run timing; exact completed receipts replay without waiting for unrelated intake. Pending durable intents whose owner died or whose terminal receipt could not be stored are unknown and require reconciliation; no automatic write retry. An interrupted caller does not prove rollback. No early acknowledgement is a claim that source admission has completed.

The owner defaults to a 60,000 ms cooperative native per-query budget; configure `JITK_LADYBUG_QUERY_TIMEOUT_MS` (1–300000) in that owner's managed configuration. Not an end-to-end or hard deadline: transaction control is never interrupted and must resolve; read cancellation interrupts only that request's native connection. Query timeout, transport timeout and receipt uncertainty are distinct. Enable optional native summary profiling for the relevant owner with `JITK_LADYBUG_QUERY_PROFILE=1`; keep disabled otherwise. Managed owner policy is preserved across upgrades. Capabilities reports the effective configuration. Read responses provide `data.native_query_profile`: native compilation and execution, materialization, total elapsed, failures, interrupts and counts. Mutation aggregates are logged by the owner without changing replay receipts. No query text, source content or credentials are logged. Compare populated-corpus measurements before optimizing; this instrumentation is not corpus-wide performance certification.

The separately committed account-wide read-only Dropbox implementation and original seven tests are reconciled; existing credentials can be kept. No database reset, re-admission, source migration, extractor rebuild or gateway redeployment is needed solely for 0.6.32. Candidate-only acceptance: use the same main installer with `JITK_DATABASE_ACTION=keep JITK_RELEASE_REF=refs/heads/native-concurrency`; check actual resolved revision and per-owner identity. Main remains 0.6.30 pending actual Mac/Cloudflare and intended-client ORT. Verify each active owner, scoped inventory, fresh audit and original resolution, a representative simultaneous source intake/read, and operation recovery. A source or wheel test is not live deployment proof.


### Stabilization: invalid JSON on a fresh status poll (2026-12-02)

A running job ID acknowledges execution, not health. A native MCP invalid-JSON result on polling must not be interpreted as completed, healthy, rolled back or failed source admission. Keep the exact forwarded operation ID and selected database; correlate the actual owner log (the managed launchd service's StandardOutPath/StandardErrorPath, or systemd journal) and gateway upstream phase/status/elapsed log before retrying. Check for owner exits/restarts, memory pressure, and actual response bytes. Readiness/ordinary retrieval can remain available even when a full audit response fails. Do not reset, automatically retry a mutation, mark unavailable evidence exact, increase timeouts blindly, or change the gateway protocol. A controlled 7,504-position native stale-source audit completed locally but duplicated finding lists in its status envelope; larger real audits require actual transport/resource evidence. Preserve complete access to findings; if duplication is corrected, verify exact counts and full evidence, real large-domain completion and independent ORT before promotion. No new runtime configuration is required for this review.


## Release 1 — ordinary installation and recovery

Release 1 names the verified 0.6.32 implementation and gateway 0.6.17; see [release record](../../RELEASE-1.md). There is no upgrade from 0.6.32 required for this documentation-only package. To reinstall software or install elsewhere, use the same authoritative installer with the named Release 1 reference:

```bash
JITK_DATABASE_ACTION=keep JITK_RELEASE_REF=refs/heads/release-1 \
  bash <(curl -fsSL https://raw.githubusercontent.com/l00p3rl00p/barely-passable-ai-stuff/main/knowledge-positions/research/ladybug/install.sh)
```

The bare installer still selects main (0.6.30). Do not select it to downgrade a running 0.6.32 installation. KEEP leaves existing databases and authorization configuration in place. An interrupted upgrade after managed owners have stopped may leave their services stopped; check actual selected owners with `jitk-ladybug service-status` (use each exact JITK_DB where needed), and repeat the same Release 1 KEEP installation if the upgrade was interrupted. Inspect the owner/installer log for repeated failure; do not overwrite or refresh a database to recover from an installer interruption. An expected revision is optional and can be supplied independently for exact reproducibility. The separate large-audit response incident still requires target logs, not speculative optimization.
