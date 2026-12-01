# Ladybug JITK

## Getting started

Install from the authoritative main branch on macOS or Linux:

```bash
bash <(curl -fsSL https://raw.githubusercontent.com/l00p3rl00p/barely-passable-ai-stuff/main/knowledge-positions/research/ladybug/install.sh)
```

The command uses uv to install the Python package, verifies native MCP discovery, installs both skills, and refreshes the named MCP registrations in Codex, Claude and Antigravity. It installs or reuses the pinned PDFium 8125 shared library and passes its path to each MCP client. It reuses the existing shared extractor or builds it from the verified shared source checkout explicitly supplied through JITK_EXTRACTOR_CHECKOUT. If the extractor is absent, the MCP can start but source admission is unavailable until the verified extractor is supplied. Unrelated registrations are unchanged. If the installer reports the selected database is in use, close the IDE or MCP client holding its connection, then rerun the installer. Other IDEs can remain open.

**One database name determines its MCP connection name: `jitk-<database-name>`.** Set `JITK_DB=handar` to select `jitk-handar.lbdb` and register `jitk-handar` during installation. Default: `jitk-knowledge.lbdb` / `jitk-knowledge` (canonical, never an implicit legacy alias). On upgrade, the selected legacy managed database is renamed in place when closed, not copied or rebuilt. If only `knowledge.lbdb` exists, canonical access stops rather than silently binding the legacy file or creating an empty replacement; the keep-mode installer migrates it when closed. An explicitly supplied absolute legacy path remains an exact binding. No second installation is needed to create another database. Use the [runbook](RUNBOOK.md) for local MCP database management and CLI commands.

**Domain isolation:** This release supports independent Ladybug database files using the same installed software and separately named MCP connections. Each connection is bound to one database and one project authority; the current MCP rejects other projects and partitions. A database may contain sources from several subject areas, but this is not independently scoped multi-project storage. Native cross-database and cross-domain retrieval is not implemented. An agent may explicitly query separate authorized connections and reason over their results; that is client-side orchestration, not native cross-domain search. Database separation is an operator choice for independent maintenance, recovery and corruption boundaries.

The default database is `~/jitk/jit-ladybug/jitk-knowledge.lbdb`; its default source directory is `~/jitk/jit-ladybug/sources`. The installed entry point is `~/jitk/jit-ladybug/bin/jitk-ladybug`. The installer adds its executable directory to PATH using uv. Open a new terminal and run `jitk-ladybug status` to inspect it. To bind an existing authorized database, supply its actual `--db`, `--root` and `--authority` rather than using the default. No database is deleted or rebuilt by a keep/default installation.

The same command upgrades the package from main through uv. If a database already exists, choose keep (normal upgrade), overwrite (empty database) or refresh (recreate from its registered source inventory). Every upgrade exports a timestamped source-only `sources-*.bak`; only the latest 20 are retained. Ordinary scans do not create backups. Whole-database reset operations also save a source inventory. No database copies or continuous JSON inventory. Refresh reuses the existing extractor and reports any failed source; the .bak remains available for inspection. Stop any running owner of the selected database before updating, then restart the client. For scanning, the existing extractor is required. Do not substitute a parser. The public package contains no private access configuration.

The installer automatically manages a shared service using launchd on macOS or systemd user services on Linux where available. No terminal needs to remain open. Close any existing direct owner before the first managed installation. Use `jitk-ladybug service-status` to check readiness. For simultaneous access from multiple MCP clients, see the [shared owner mode](RUNBOOK.md#shared-owner-0610) introduced in 0.6.10. It retains a single native database owner and the same JITK interface. For operation and recovery, see [RUNBOOK.md](RUNBOOK.md).

Implementation identity is declared in implementation.json. Full SDF acceptance is not established.
