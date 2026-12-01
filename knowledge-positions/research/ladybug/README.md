# Ladybug JITK

## Getting started

Install from the authoritative main branch on macOS or Linux:

```bash
bash <(curl -fsSL https://raw.githubusercontent.com/l00p3rl00p/barely-passable-ai-stuff/main/knowledge-positions/research/ladybug/install.sh)
```

The command uses uv to install the Python package, verifies native MCP discovery, installs both skills, and refreshes the named MCP registrations in Codex, Claude and Antigravity. It installs or reuses the pinned PDFium 8125 shared library and passes its path to each MCP client. It reuses the existing shared extractor or builds it from the verified shared source checkout explicitly supplied through JITK_EXTRACTOR_CHECKOUT. If the extractor is absent, the MCP can start but source admission is unavailable until the verified extractor is supplied. Unrelated registrations are unchanged. If the installer reports the selected database is in use, close the IDE or MCP client holding its connection, then rerun the installer. Other IDEs can remain open.

**The operator owns database names and default selection.** Existing filenames are never renamed. JITK_DB selects an exact filename or absolute path. Initial installation suggests `jitk-knowledge.lbdb`; use `jitk-ladybug set-default NAME` to select another existing file. The default path is persisted in JITK_HOME/default-database. A missing selected database prevents MCP connection; the installer installs software only and does not create or register a database. New managed databases live under databases/NAME/NAME.lbdb. Existing absolute paths are preserved. Create databases explicitly with `jitk-ladybug create-database NAME`. Existing source root and authority are recovered from native database scope metadata. Existing unrelated registrations and files remain untouched.

**Domain isolation:** This release supports independent Ladybug database files using the same installed software and separately named MCP connections. Each connection is bound to one database and one project authority; the current MCP rejects other projects and partitions. A database may contain sources from several subject areas, but this is not independently scoped multi-project storage. Native cross-database and cross-domain retrieval is not implemented. An agent may explicitly query separate authorized connections and reason over their results; that is client-side orchestration, not native cross-domain search. Database separation is an operator choice for independent maintenance, recovery and corruption boundaries.

The default database is `~/jitk/jit-ladybug/jitk-knowledge.lbdb`; its default source directory is `~/jitk/jit-ladybug/sources`. The installed entry point is `~/jitk/jit-ladybug/bin/jitk-ladybug`. The installer adds its executable directory to PATH using uv. Open a new terminal and run `jitk-ladybug status` to inspect it. To bind an existing authorized database, supply its actual `--db`, `--root` and `--authority` rather than using the default. No database is deleted or rebuilt by a keep/default installation.

The same command upgrades the package from main through uv. If a database already exists, choose keep (normal upgrade), overwrite (empty database) or refresh (recreate from its registered source inventory). Explicit overwrite or refresh exports a source-only recovery inventory; keep-mode does not recreate or prune it. Ordinary scans do not create backups. Whole-database reset operations also save a source inventory. No database copies or continuous JSON inventory. Refresh reuses the existing extractor and reports any failed source; the .bak remains available for inspection. Stop any running owner of the selected database before updating, then restart the client. For scanning, the existing extractor is required. Do not substitute a parser. The public package contains no private access configuration.

The installer automatically manages a shared service using launchd on macOS or systemd user services on Linux where available. No terminal needs to remain open. Close any existing direct owner before the first managed installation. Use `jitk-ladybug service-status` to check readiness. For simultaneous access from multiple MCP clients, see the [shared owner mode](RUNBOOK.md#shared-owner-0610) introduced in 0.6.10. It retains a single native database owner and the same JITK interface. For operation and recovery, see [RUNBOOK.md](RUNBOOK.md).

Implementation identity is declared in implementation.json. Full SDF acceptance is not established.
