# Run Ladybug JITK

## 1. Installation and configuration

One installed runtime can serve multiple independent databases. Do not install a separate copy of the runtime for each database.

| Setting | Meaning | Default |
|---|---|---|
| `JITK_HOME` | Installation directory | `~/jitk/jit-ladybug` |
| `JITK_DB` | One database name or absolute path | `knowledge.lbdb` |
| `JITK_MCP_NAME` | Name used by the installer when registering the MCP in clients | `just-in-time-knowledge-ladybug` |
| `JITK_DATABASE_ACTION` | Optional noninteractive installer choice: keep, overwrite, refresh | Interactive choice for existing database |

`JITK_DB` accepts **one** value, not a list. Relative names resolve beneath JITK_HOME; names without an extension receive .lbdb. A shell export affects commands launched from that shell; the installer stores the resolved database path in each named client registration. Changing the shell variable later does not change an existing registration. Explicit CLI --db, --root and --authority may be supplied together to bind an existing database with a nondefault source root or authority. The installer uses the default root (JITK_HOME/sources) and authority (jitk); do not silently rebind a database with a different established scope.

### Install or update the default

```bash
JITK_DB=knowledge.lbdb JITK_MCP_NAME=just-in-time-knowledge-ladybug bash <(curl -fsSL https://raw.githubusercontent.com/l00p3rl00p/barely-passable-ai-stuff/main/knowledge-positions/research/ladybug/install.sh)
```

### Bind two independent databases

Use a distinct MCP name for each database. These example names can be changed. The same installer updates the same runtime and registers only the named connection. Existing other named connections are not removed.

```bash
JITK_DB=q-jitk-reference.lbdb JITK_MCP_NAME=jitk-engineering bash <(curl -fsSL https://raw.githubusercontent.com/l00p3rl00p/barely-passable-ai-stuff/main/knowledge-positions/research/ladybug/install.sh)
```

```bash
JITK_DB=handar.lbdb JITK_MCP_NAME=jitk-handar bash <(curl -fsSL https://raw.githubusercontent.com/l00p3rl00p/barely-passable-ai-stuff/main/knowledge-positions/research/ladybug/install.sh)
```

Run commands separately, choosing keep for any existing database you want to retain. A nonexistent selected database is created. The old default connection, if registered, is not renamed or removed by creating a new named connection. Do not retain two active names for the same file in one client.

If the runtime is already installed and current, register another database without upgrading using the client's supported command. The installed entry point discovers the canonical PDFium library and Rust adapter automatically when present.

Codex:
```bash
codex mcp add jitk-handar --env JITK_DB=handar.lbdb -- "$HOME/jitk/jit-ladybug/bin/jitk-ladybug"
```

Claude Code:
```bash
claude mcp add --scope user --transport stdio jitk-handar -e JITK_DB=handar.lbdb -- "$HOME/jitk/jit-ladybug/bin/jitk-ladybug"
```

For Antigravity or registration in all supported clients, use the installer above. These examples assume the default installation path, source root and authority. An independently configured HTTP service must use its own existing launch configuration; installation does not automatically reconfigure the hosted gateway or tunnel.

## 2. Discover and verify databases

List database files in the default installation directory (not external locations):

```bash
find "$HOME/jitk/jit-ladybug" -type f -name '*.lbdb'
```

List and inspect registered connections:

```bash
codex mcp list
codex mcp get jitk-engineering
claude mcp list
claude mcp get jitk-engineering
```

Antigravity registrations are in ~/.gemini/config/mcp_config.json. Restart the client to load changed registrations. Through each MCP, call capabilities_ladybug and inspect data.identity.database, then list_projects_ladybug and list_sources_ladybug for the returned project. This verifies actual scope rather than relying on a filename or client label. Names are not proof of access to the intended sources.

For CLI inspection, close the MCP owner of that database first:
```bash
JITK_DB=q-jitk-reference.lbdb jitk-ladybug status
JITK_DB=handar.lbdb jitk-ladybug status
```

If PATH has not refreshed, open a new terminal or use the absolute executable path. A missing or misspelled filename may create a new empty database, so check the path before using an existing knowledge base. There is no native list_databases operation; filesystem listing and client configuration are separate inventories.

## 3. Upgrade, reset and recovery

Close all clients/services using the shared installation before replacing its runtime. Run the same installer with the selected database and its existing registration name. Choose:

1. Keep — upgrade runtime, retain selected database.
2. Overwrite — discard selected derived database and create an empty one.
3. Refresh — reconstruct selected database from its registered sources.

The source-only .bak inventory is exported for the selected existing database; only the latest 20 in its directory are retained. It is not a database backup or a continuously maintained side store. Overwrite and refresh affect only the selected file. Other database files remain unchanged. A single runtime upgrade applies to all clients using that executable, but the installer verifies and refreshes only the selected connection; verify other connections before returning them to service.

One native owner per database at a time: if a database is busy, close the active owner before opening it through another client or CLI. Different database files can be opened concurrently. Multiple MCP connections are not native cross-domain search, which is outside the current rollout. Each MCP serves one bound project authority and does not support partitions.

## 4. Dependencies and help

Use `jitk-ladybug --help` for CLI help. The entry point without arguments starts scoped stdio MCP. The installer places pinned PDFium under JITK_HOME/pdfium/8125/lib and supplies JITK_PDFIUM_LIB. It reuses the established Rust extractor; if absent, source admission is unavailable. Reinvoke the installer to repair missing dependencies. No secondary database is necessary for installation.

See [Getting started](README.md) for the authoritative installer and release identity. Full SDF acceptance is not established.
