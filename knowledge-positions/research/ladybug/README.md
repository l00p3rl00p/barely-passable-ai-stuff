# Ladybug JITK

Install from the authoritative main branch on macOS or Linux:

```bash
bash <(curl -fsSL https://raw.githubusercontent.com/l00p3rl00p/barely-passable-ai-stuff/main/knowledge-positions/research/ladybug/install.sh)
```

The command uses uv to install the Python package, verifies native MCP discovery, installs both skills, and registers installed Codex/Claude clients when they have no existing Ladybug registration. It reuses the existing shared extractor or builds it from the established local scratchpad checkout when present. If the extractor is absent, the MCP can start but source admission is unavailable until the verified extractor is supplied. Existing registrations are retained rather than redirected to a different database.

The default database is `~/.local/share/jitk-ladybug/knowledge.lbdb`; its default source directory is `~/.local/share/jitk-ladybug/sources`. The installed entry point is `jitk-ladybug`. Run `jitk-ladybug status` to inspect it. To bind an existing authorized database, supply its actual `--db`, `--root` and `--authority` rather than using the default. No database is deleted or rebuilt by installation.

The same command reinstalls the package from main through uv. Stop any running owner of the selected database before updating, then restart the client. For scanning, the existing extractor is required. Do not substitute a parser. The public package contains no private access configuration.

Implementation identity is declared in implementation.json. Full SDF acceptance is not established.
