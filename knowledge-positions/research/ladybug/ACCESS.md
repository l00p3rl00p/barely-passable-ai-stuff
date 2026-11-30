---
type: MarkdownDocument
title: "Native access"
---
# Native access

**Current JITK:** use the scoped `just-in-time-knowledge-ladybug` MCP or the same `jitk_ladybug.py` CLI. The native database is not a consumer interface. See [implementation](IMPLEMENTATION.md) and [installation/cutover](MCP-UPGRADE.md#060-clean-rebuild-upgrade). Only explicitly authorized host maintenance or independent native tests should inspect native state directly.

## Hosted MCP access

Use the deployed private gateway's connection information from your private
installation configuration. Do not publish deployment URLs, account
identifiers, credentials, private source inventories or connection details in
this public repository. For a Sites-hosted MCP, use its provisioned plugin for
ChatGPT and Codex rather than manual OAuth client registration. Verify live
capabilities, source inventory and source-backed retrieval after connecting.
For direct native local registration, see [MCP upgrade](MCP-UPGRADE.md).

## Install the existing JITK skills

Install both complete skill directories, not only the MCP registration:
- Generic framework: `knowledge-positions/skills/knowledge-positions/` from the authoritative SDF main branch.
- Ladybug binding: `knowledge-positions/research/ladybug/skills/knowledge-positions-ladybug/` from the installed Ladybug release.

Reuse the existing verified checkouts; do not switch an active development
worktree. Copy or link the complete directories into the actual client skill
locations (resolve customized homes and existing entries before updating):

| Client | Default user-level skills directory |
| --- | --- |
| Codex | `~/.agents/skills/` |
| Claude Code | `~/.claude/skills/` |
| Antigravity App | `~/.gemini/config/skills/` |

For each client, verify both skills are discovered and that invoking the
Ladybug binding uses the intended live MCP. Do not install duplicate same-name
skills or overwrite unrelated customizations. Keep Git as the authoritative
skill source; update installed copies or links as part of release cutover.
For hosted clients, use the supported account/plugin skill installation rather
than assuming the Mac's local skills are visible in the cloud.

Official discovery guidance: [Codex](https://developers.openai.com/codex/skills),
[Claude Code](https://code.claude.com/docs/en/skills),
[Antigravity](https://antigravity.google/docs/skills).

## Stable installation and isolated testing

Keep the working installation's code, pinned dependencies, extractor binary,
virtual environment and native database together. Start one persistent owner
process with its explicit virtual-environment interpreter; clients share the
service rather than opening the same database independently. Developers use
separate Git worktrees/checkouts, their own `.venv` and isolated disposable
test databases. A virtual environment alone isolates Python dependencies, not
source changes or database state. Do not point experimental code at the live
database. Test, verify and explicitly cut over only after acceptance; retain
the working release until the new one is demonstrated. See
[MCP upgrade and local Codex registration](MCP-UPGRADE.md).

## Historical native schema experiment

LadybugDB is embedded. Do not manufacture equivalents to OmniGraph policy YAML, identities or branches. Use native opening modes and OS permissions.

Read-only human or agent CLI:

```bash
lbug --read_only /path/to/knowledge.lbdb
```

Authorized contributor/maintenance: lbug /path/to/knowledge.lbdb (read-write). Raw write access also permits schema changes; no separate schema privilege is implied. The official MCP exposes general Cypher and its documented CLI options have no read-only switch. Do not grant unrestricted MCP or writable file access to a read-only actor. Use existing host/service authorization where needed or native read-only clients. No new authorization service is required by this representation.

Respect native concurrency: one owning read-write database process; multiple connections in it as supported. Separate processes may be blocked by locks, including readers. Do not bypass locks. Agents sharing live knowledge should use the existing common connection/service rather than competing write-mode MCP instances. Host coordination is optional; no native coordination or protected branch equivalent is assumed.

References: https://docs.ladybugdb.com/client-apis/cli/ ; https://docs.ladybugdb.com/concurrency/ ; https://github.com/LadybugDB/mcp-server-ladybug .
