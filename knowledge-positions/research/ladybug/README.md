# Ladybug JITK

## Getting started

Install from the authoritative main branch on macOS or Linux:

```bash
bash <(curl -fsSL https://raw.githubusercontent.com/l00p3rl00p/barely-passable-ai-stuff/main/knowledge-positions/research/ladybug/install.sh)
```

The command uses uv to install the Python package, verifies native MCP discovery, installs both skills, and refreshes the named MCP registrations in Codex, Claude and Antigravity. It installs or reuses the pinned PDFium 8125 shared library and passes its path to each MCP client. It reuses the existing shared extractor or builds it from the established local scratchpad checkout when present. If the extractor is absent, the MCP can start but source admission is unavailable until the verified extractor is supplied. Unrelated registrations are unchanged. Close clients using the selected database before upgrading.

**For multiple databases, follow the [database selection and registration runbook](RUNBOOK.md#1-installation-and-configuration).** Each named MCP registration selects one database; `JITK_DB` is not a list. Use a different MCP connection name for each database, not another software installation.

Set `JITK_DB` to a database name (relative to the installation directory) or an absolute path before installation or invocation. Names without an extension receive `.lbdb`. For example, `export JITK_DB=research.lbdb` then run the same installer. All three MCP registrations, inventory, overwrite and refresh use that selection. If unset, the default is used. Set `JITK_MCP_NAME` during installation to register an additional named MCP connection with a different `JITK_DB` value to access multiple databases; each connection serves one database, and concurrent ownership of the same database remains blocked. MCP capabilities and status identify the selected database by name.

**Domain isolation:** This release supports independent Ladybug database files using the same installed software and separately named MCP connections. Each connection is bound to one database and one project authority; the current MCP rejects other projects and partitions. A database may contain sources from several subject areas, but this is not independently scoped multi-project storage. Native cross-database and cross-domain retrieval is not implemented. An agent may explicitly query separate authorized connections and reason over their results; that is client-side orchestration, not native cross-domain search. Database separation is an operator choice for independent maintenance, recovery and corruption boundaries.

The default database is `~/jitk/jit-ladybug/knowledge.lbdb`; its default source directory is `~/jitk/jit-ladybug/sources`. The installed entry point is `~/jitk/jit-ladybug/bin/jitk-ladybug`. The installer adds its executable directory to PATH using uv. Open a new terminal and run `jitk-ladybug status` to inspect it. To bind an existing authorized database, supply its actual `--db`, `--root` and `--authority` rather than using the default. No database is deleted or rebuilt by a keep/default installation.

The same command upgrades the package from main through uv. If a database already exists, choose keep (normal upgrade), overwrite (empty database) or refresh (recreate from its registered source inventory). Every upgrade exports a timestamped source-only `sources-*.bak`; only the latest 20 are retained. Ordinary scans do not create backups. Whole-database reset operations also save a source inventory. No database copies or continuous JSON inventory. Refresh reuses the existing extractor and reports any failed source; the .bak remains available for inspection. Stop any running owner of the selected database before updating, then restart the client. For scanning, the existing extractor is required. Do not substitute a parser. The public package contains no private access configuration.

For operation and recovery, see [RUNBOOK.md](RUNBOOK.md).

Implementation identity is declared in implementation.json. Full SDF acceptance is not established.
