# Ladybug JITK

**Release 1 — native implementation 0.6.33; optional Q JITK gateway 0.6.17.**

Ladybug is the first usable native implementation of the storage-independent [Knowledge Positions SDF](../../SDF/README.md). It provides fast, expandable source-backed knowledge, relationships, proximity and experience, so intelligence can discover useful context and unfamiliar connections rather than merely retrieve a predetermined answer.

## Getting started

**First installation:** install Git, Rust (cargo), and the platform's C/C++ build tools (macOS Xcode Command Line Tools; Linux compiler, OpenSSL development headers, and pkg-config). Use the command below. The installer builds the verified public native adapter, installs the runtime, and creates the default domain on an empty installation. Existing knowledge is preserved.

Install, update or reinstall using the one normal command (macOS/Linux):

This command installs the older Python server, which is not maintained on this branch. The Rust server is updated with [upgrade-q-jitk-workspace.sh](runtime/upgrade-q-jitk-workspace.sh); see [Native Ladybug Rust deployment](../../../AGENTS.md#native-ladybug-rust-deployment).

```bash
bash <(curl -fsSL https://raw.githubusercontent.com/l00p3rl00p/barely-passable-ai-stuff/main/knowledge-positions/research/ladybug/install.sh)
```

Choose **1 — Upgrade (preserve existing databases and configuration)**. No release key, branch or commit selection is required. Main is the normal release path. Upgrade from 0.6.32 to obtain the changed-reference rescan fix; current 0.6.33 installations do not need to reinstall. The installer uses uv and verifies the actual Python package and MCP identity and copies the corresponding skills. It preserves the selected database, credentials, defaults and other configured owners. A first installation creates `jitk-knowledge` if no domain or explicit selection exists. The native extractor is compiled from the bundled public source; no private checkout is required.

**[Admit and verify your first document without AI](RUNBOOK.md#first-local-document-no-ai-required).**

## Operate it

Use the **[current runbook](RUNBOOK.md)** for every operating procedure: installation, named domains, local/shared clients, private gateway, source access, retrieval, automatic assessment, Refresh, receipts, and recovery. The runbook is a current guide, not a succession of release notes.

```bash
jitk-ladybug databases
jitk-ladybug service-status
```

For authorized physical database reconstruction without a software reinstall: `JITK_DB=jitk-knowledge jitk-ladybug rebuild-database --confirm`. See the runbook for resumable source admission and recovery of interrupted older rebuilds. This is an operator command of the Python package, not an MCP operation. Over MCP, the Rust runtime reports `rebuild` as unsupported and offers `reset_knowledge_ladybug` instead (see the runbook note).

The default database starts as `jitk-knowledge.lbdb`; the operator can choose another existing domain using `jitk-ladybug set-default NAME`. The installer never silently switches or renames an existing domain. The local command runs the installed CLI; in a shared deployment use the registered MCP connection for normal work. Use exact scoped calls for independently authorized databases and combine the evidence in the investigation.

### Domain and maintenance choices

Create a new named Ladybug domain/database file beside existing databases, rather than changing their schema or data. A single installation can serve many domains; review active owners, memory and file descriptors as the number grows (for example, 10–20 is not a fixed limit). For a full authorized reset, recreate only the selected domain's database file, not the installation or other databases. Keep KP-only reset/re-admission and enrichment-only reset/reconstruction distinct from this full reset; preserve original sources and durable accepted discoveries. Start/stop the selected native owner rather than unrelated owners. The [runbook](RUNBOOK.md) documents available commands; any missing selective reset or owner behavior is an implementation gap, not an instruction to invent another service.

## Current capabilities

- **Native persistence and intake:** universal extractor, native Arrow emitter, deterministic KP writer, graph relationships and native proximity access. Source versions and original evidence are verified; reference and ingest modes preserve their distinct behavior. Explicit rescan of a changed mutable HTTPS source verifies the new version and reconciles evidence; ordinary scan and immutable locators still reject changed content.
- **Expansive knowledge:** ranked original passages, structural, graph, proximity, lexical, fuzzy and resonance access; hybrid retrieval, native graph algorithms, bounded working sets and ranked continuation. Explore combinations, clusters and outliers; premature filtering can restrict intuition. The [JITK skill](../../skills/jitk/SKILL.md) and [Ladybug skill](skills/jitk-ladybug/SKILL.md) ship with the package.
- **Daily use:** independent source intake and read snapshots overlap, durable mutation receipts reconcile exact requests, native query interruption/profiling and managed owner recovery. Only engine-required bulk publication boundaries remain serialized. Automatic deterministic assessment and routine Refresh use verified native access, not invented evidence.
- **Authorization:** authenticated exact-domain owner, source-scoped admission and provider-native read-only source access, including Dropbox and authorized pinned GitHub references. Gateway is transport only, not a second knowledge store.

## Release evidence and limits

- [Release 1 and known limitations](../../RELEASE-1.md)
- [Native implementation manifest](implementation.json) — package identity and exact SDF 1.6.1 pin (UKC/1), not full SDF certification
- [Operational acceptance](MCP-ACCEPTANCE.md), [independent release tests](ORT_REPORT.md), [engineering lessons](LESSONS-LEARNED-AND-APPLIED.md)
- [Current roadmap](../../ROADMAP.md#current-ladybug--mcp--gateway-engineering-roadmap--2026-12-01)

A live full-domain status audit has returned an invalid JSON response; actual cause and whole-domain health remain unverified. It is a known operational issue, not evidence of corruption. The release and normal installer are usable; investigate only demonstrated serious defects. The architecture and other target implementations remain independent.
