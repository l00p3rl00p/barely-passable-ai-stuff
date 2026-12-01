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

## Manage databases without reinstalling

A fresh installation without an explicit database selection installs software only. Complete Clean Build prompts for a fresh database name (or software only) and registers the explicitly selected database. Additional databases are strictly operator-created and operator-registered; they are not part of installation. For example, `jitk-knowledge` may hold coding and SDF sources, `NovelWriting` may hold characters and manuscripts, `household` may hold cookbooks and home maintenance, and `research` may hold experiments and references. These are examples, not automatically created databases. The operator may combine or separate subject areas as desired.

In the local installed MCP, use:

| Tool | Arguments | Action |
|---|---|---|
| list_databases_ladybug | none | List managed local database names and mark the bound database |
| create_database_ladybug | name, confirm=true | Create a new independent database, leave the current database unchanged |
| register_database_ladybug | name, client, confirm=true | Register an existing database with Codex, Claude Code or Antigravity using its `jitk-`-prefixed name |

Clients: codex, claude, antigravity. Confirm creation/registration explicitly. Registration refuses to replace an existing name. Restart the client to discover the new MCP connection. These tools are available only on the direct local stdio MCP (not shared proxies); the remote HTTP MCP cannot enumerate or change local database registrations. No federation or cross-domain search.

Equivalent commands after installation:

```bash
jitk-ladybug databases
jitk-ladybug create-database handar
jitk-ladybug register-database handar codex
jitk-ladybug register-database handar claude
jitk-ladybug register-database handar antigravity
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
The service label is derived from the exact database path; unrelated
services are not stopped. Logs are in JITK_HOME under the service name.
To operate the selected managed service:

```bash
jitk-ladybug service-status
jitk-ladybug service-stop
jitk-ladybug service-start
```

Stop before direct administrative CLI operations, then restart the service
after the operation. The shared HTTP tool surface remains consumer-only.
For a development-only foreground test, the existing shared-service and
register-shared commands remain available; never run them alongside a
managed owner of the same database.

Restart those clients. Their existing stdio launch mechanism now forwards MCP
messages to the same service using the SDK transport; it never opens the
database in each client. The owner creates a mode-0600 token alongside the
selected database; the proxy reads it locally. Never print or share that
token. The service stays loopback-only, rejects unauthenticated requests,
and checks the exact selected database binding on every request. Use canonical names for service and registration; a legacy naming collision is rejected. It exposes only the existing remote consumer tool set (including skills);
local administrative/database-management CLI operations still require an
appropriate local context. For a private OpenAI Secure MCP Tunnel, configure
its local stdio command to run `jitk-ladybug shared-proxy 8765` with the same
JITK_HOME and JITK_DB environment (default `jitk-knowledge`). This does not require Tailscale, a public
listener, or handing the cloud the local bearer token. Tunnel provisioning
and actual cloud access must be tested separately.

Use capabilities and list_projects from both clients to verify the same
version, database and authority, then run an actual query. Use service-stop before opening a direct CLI/stdio owner. The standard installer manages the selected service and registrations on upgrade. A custom
database root/authority remains supported by the original explicit HTTP MCP
entry point; shared-service uses the managed default root and authority only.

## Installed skills

The installer copies [jitk](../../skills/jitk/SKILL.md), the storage-independent method, and [jitk-ladybug](skills/jitk-ladybug/SKILL.md), the Ladybug MCP binding, into each client’s global skill directory and verifies the copied SKILL.md.

The generic skill explains how to retrieve, connect and verify knowledge; the Ladybug skill explains how to operate this implementation. Both are distinct from the upstream LadybugDB engine skill.

The installed MCP also publishes both skill bundles through `jitk://skills/<name>/<file>` and the read-only `native_skill_ladybug({"name":"jitk-ladybug"})` tool. The bundle returns generic JITK first, then the target skill, including companion files and content hashes. Clients can copy these files into their own skill directories; remote servers never write client files. The installer copies from the installed package. No separate skill revision is maintained. Capabilities also advertises when each skill applies. The official upstream `ladybug-skill` is discoverable by name through the same tool as a source reference only, for explicitly authorized engine development. It is not automatically installed or loaded, and does not authorize direct queries against a live JITK database. On an empty or partial search, or applicable operational failure, the MCP provides a short relevant skill pointer; ordinary successful calls do not append skill content.

For optional skill-aware resonance, obtain a skill's `resonance_cue` from capabilities or the bundle. If guidance helped retrieve useful evidence, resolve the actual canonical record and explicitly reinforce that record with the cue and its successful retrieval receipt. Activate that same cue to recall useful evidence. This is evidence recall associated with a skill revision, not a score of skill effectiveness; no implicit reinforcement or skill rewriting.

## Verify and use

```bash
codex mcp list
claude mcp list
JITK_DB=handar jitk-ladybug status
```

Close the database's active MCP owner before inspecting it via CLI. Each MCP capabilities response identifies the bound database; list_projects_ladybug and list_sources_ladybug verify project and source scope. New databases use their own databases/NAME/sources directory and authority NAME; pre-existing native scopes are unchanged. Keep original external documents outside the disposable installation boundary. For a database whose existing authority or source root differs, use the explicit CLI --db, --root and --authority together rather than silently rebinding its scope. A missing JITK_DB fails closed.

The entry point without arguments launches stdio MCP. Use jitk-ladybug --help for existing operations. PDFium and the established Rust adapter are discovered at their installed paths. To build a missing adapter, supply the verified shared source checkout with JITK_EXTRACTOR_CHECKOUT, or supply the existing executable with JITK_LADYBUG_EXTRACTOR. Repair missing dependencies using the README installer. Managed shared mode is the installer default where a native user service manager is available. A separately configured HTTP service retains its own launch configuration. Full SDF acceptance is not established.

## Guided operations

Call `guide_ladybug` with intent reset, replace, find, connect or help. Present live choices and consequences before any confirmed action. The same tool is exposed through stdio and shared HTTP; consumer HTTP remains scoped and cannot execute administrative resets or enumerate unrelated databases. The local database list remains available via `jitk-ladybug databases`.

## Durable operational inventory

Each database has a human-readable NAME.toml registration export and NAME-sources.jsonl source export alongside its database file, with ten daily dated metadata snapshots in backups/. The export includes the source mode (reference or ingest). Exports are never read into discovery or automatically imported. The application uses live native data and actual client registrations. Existing databases are not moved; new managed databases use databases/NAME/NAME.lbdb. No database files are backed up. No extra daemon. A missing file fails closed, even with explicit CLI root/authority. An installer without an existing selected database installs software only.

### Interrupted installation and maintenance

Only one installer per installation path may run; the kernel releases its mutex if the process dies. An overwrite or refresh prepares a temporary native replacement under the existing database ownership lock. It publishes only after successful native checkpoint/close; a failed refresh or killed staging process leaves the original intact. A retry under the same ownership lock removes abandoned rebuild staging. Do not manually delete, rename or change permissions on a live lock. If a database path changes while open, MCP rejects requests until the original path is restored or the owner is stopped and explicitly reconnected. Complete Clean Build rechecks the service supervisor and installation directory identity before deleting.
