---
name: jitk-ladybug
description: Use a named Ladybug JITK MCP connection for source-backed local knowledge discovery, retrieval, evidence verification, qualified enrichment, resonance and authorized maintenance. Invoke when the task calls for Ladybug JITK, or when a relevant local knowledge question needs more context and this MCP is available. Not a native database administration or schema-design skill.
---
# Use Ladybug JITK

First load and apply the existing generic [JITK skill](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/main/knowledge-positions/skills/jitk/SKILL.md) as the storage-independent working method, unless it is already in context. If the host has no local skill, use the MCP skill resource or native_skill_ladybug tool to retrieve the chain. This skill is its Ladybug MCP binding, not a second knowledge framework. Retrieve technical, domain and SDF knowledge through JITK itself; do not preload the manual or duplicate the knowledge in this skill.

For installation or upgrade, use the [single supported runbook](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/main/knowledge-positions/research/ladybug/RUNBOOK.md). Verify the live implementation version; never substitute the general-purpose Ladybug MCP, old schema experiment or a different database. A stale installation is not a retrieval-method failure.

## Skill selection

Use `jitk` for knowledge methodology and `jitk-ladybug` for the actual implementation's operations. Capabilities exposes skill discovery and the MCP may return a short skill pointer when a search is incomplete or an operational action needs diagnosis. Load only what is relevant and not already in context.

For explicitly authorized native engine development, driver integration or isolated diagnostics only, the official upstream [ladybug-skill](https://github.com/LadybugDB/ladybug-skill) is discoverable by name through native_skill_ladybug. It does not grant permission to open or query a live JITK store directly, replace the shared extractor or change the architecture.

## 1. Ground the operation in the live MCP

- Reuse a sufficient working context or existing host-supplied JIT packet. If the source or ID is known, go directly to it. Otherwise prefer Ladybug JITK as the first local discovery route when available.
- At first use of an unfamiliar connection, inspect the actual MCP tool list and call `capabilities_ladybug({})` and `list_projects_ladybug({})`. Reuse known discovery within the same connection; do not repeat it on every lookup. Select the actual authorized project, not a guessed filesystem path or another database. Knowledge-scoped calls take `scope: {"project": "<actual project>"}`; partitions are not supported by the current implementation. Inspect the live input/output schemas before unfamiliar operations.
- Check `status_ladybug` if admission, coverage, health, identity or currency matters. A ready server is not proof the requested sources have been admitted. A full fresh audit may return `running` with an operation ID; poll that operation on the same explicit scope using the most recently returned ID. Do not interpret running/unknown as healthy, start duplicate audits, or substitute a source inventory for integrity checks.
- Use the configured MCP whose name matches the selected managed database filename without .lbdb, or the explicitly enabled owner workspace on its exact anchor binding. In workspace mode discover `list_databases_ladybug`, use the returned project authority in each scoped request, and create named domains only on explicit human request; never silently change the default or federate search. All currently exposed tool names end in `_ladybug`. Availability and role are discovered, never assumed. Do not issue raw Cypher, open the DB, start a competing owner, invent a method or use a different store as a substitute. If MCP is unavailable, diagnose it; use the existing validated public CLI `request` or `session` seam only against the intended authorized database when it is safe and no MCP owner holds its lock. Report the actual limitation if those are unavailable. Known authoritative source files can still be read directly to resolve an evidence gap, without claiming a JITK result.

The canonical default is `jitk-knowledge` (file `jitk-knowledge.lbdb`). Never shorten the default connection name to `knowledge`, assume a legacy file is the default, or silently create a replacement. A legacy-only default requires the documented keep-mode migration or an explicit absolute binding.

For simultaneous clients, use the existing [shared-owner mode](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/main/knowledge-positions/research/ladybug/RUNBOOK.md#shared-owner-0610): one native read-write owner, clients forward through the authenticated MCP. The standard installer manages this service with launchd or an available systemd user manager; use `jitk-ladybug service-status`, `service-stop` and `service-start` for the selected database. Stop before direct administrative operations and restart afterward. If `database_busy` occurs, diagnose the owning process and selected binding; do not bypass the lock or start another owner. After a shared registration, verify capabilities and project scope from each client. In a legacy single-domain consumer connection, local registration and creation are not exposed; the narrower legacy admission grant may enable explicit remote scans. In an explicitly enabled owner workspace (0.6.24+), the existing bearer and exact anchor binding expose list/create and ordinary scoped scan/rescan/deterministic enrichment. Discover live capabilities, not transport labels, before choosing the operation. For private references follow the [scoped admission runbook](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/main/knowledge-positions/research/ladybug/RUNBOOK.md#scoped-remote-source-admission). Never obtain, print, or pass provider/MCP credentials as tool data. Do not assume a cloud tunnel is configured because local access works.

For local database management, discover `list_databases_ladybug`, `create_database_ladybug` and `register_database_ladybug`. The operator chooses the exact database filename; its registration name defaults to the filename stem. Never rename a database, recreate a missing file, or override its stored native scope. The latter two require explicit user authorization and confirmation. Register with the requested client and restart it; do not reinstall or switch the currently bound database. Owner workspace connections can list/create through HTTP or shared proxies and explicitly query distinct available domains. Host client registration remains local. Keep stores segregated; combine evidence in context, not implicit federation.

## 2. Choose the smallest useful route

Examples below show arguments in addition to the actual project scope. Use the live schemas as authority, and substitute real queries/IDs returned by the MCP.

| Need | MCP tool and relevant arguments |
|---|---|
| Count or bounded list | `answer_ladybug`: `question: {"kind":"count","query":"<term>","method":"lexical"}`; for list use `kind:"list"` and `options:{"limit":5}` inside question. |
| Candidate discovery | `search_ladybug`: `query:"<natural-language question>", method:"ranked", options:{"limit":5}`. |
| Known canonical identity | `get_ladybug`: `id:"<returned ukc ID>"`. |
| Original evidence | `resolve_ladybug`: `id:"<returned ukc ID>"`; check exact source/version/span and integrity. |
| Native relationships | `neighbors_ladybug`: `id:"<returned ukc ID>", filters:{"direction":"both","limit":5}`; optionally restrict relation types. |
| Native parser output needed for investigation | `native_observation_ladybug`: `id:"<returned ukc ID>"`. Not a separate knowledge record. |
| Independent integrity check | `verify_ladybug`: `ids:["<returned ukc ID>"]`. |

Choose `ranked` for unknown topics and natural-language questions; it returns ranked verbatim verified excerpts and source positions. Choose `exact` for known identities/names, `structural` for source/location, `fuzzy` for imperfect names, `graph` for bounded traversal, `hybrid` for complementary methods and `vector` for compatible proximity where present. Literal `lexical` is last-resort fallback. Pivot among these and native relationships using the same canonical IDs. Tree-sitter structure is available through observed records and relationships; detached graph algorithms or fuzzy ranking may operate on retrieved data when useful, but are not invented MCP methods or new persistent stores. Similarity is a lead, not evidence. Usually return at most five useful items and traverse no more than three hops; stop earlier when sufficient.

Inspect the returned envelope (`outcome`, `data`, `errors`, `operation_id`), not just transport success. For deterministic answers check `data.coverage.complete`, limitations, evidence and leads before claiming counts or completeness. A partial/unknown result, stale source, unsupported method or failed resolution is not a negative fact. Return the best grounded answer and enough canonical IDs/source references to continue. Read actual original evidence for consequential claims; no unnecessary retrieval or corpus-wide discovery.

## 3. Evolve only what was actually learned

- Read-only requests never enrich, reinforce, rescan or apply maintenance. When writes are authorized, preserve a useful new finding through `enrich_ladybug` with the actual target ID and expected source version, a qualified `delta` (category, explanation and optional supported facts/relations), and nonempty `evidence` containing actual IDs, qualification and exact verified quotes. Keep a stable `request_id` for the same mutation; never manufacture evidence or a new ID to retry an uncertain operation. Admission is touch 0, deterministic access touch 1, qualified contributions touches 2 and 3; do not force touches or rewrite frozen records. Accept native receipts and verification, not assumed success.
- Use `resonance_activate_ladybug` with the actual activity `cue` as an optional read-only lead, independently retrieve relevant evidence, and reinforce only knowledge actually used when authorized. `resolve_ladybug` returns an independent `retrieval_id` for active exact evidence; pass that ID with the record ID and cue to `resonance_reinforce_ladybug` in the same server session. Never reinforce activation alone or reward mere candidate discovery. Resonance is distinct from enrichment.
- For an unknown mutation outcome inspect `status_ladybug` with the returned `operation_id`; reconcile before retrying. Identical confirmed replay uses the identical request ID and arguments; changed intent requires a new operation. Do not silently hide failed or unresolved evidence.

## 4. Use the existing operational boundary

Use the native authorization advertised for the requested operation and explicit domain. Owner workspace ordinary operations use the existing authenticated connection; destructive resets and lower-level administrative operations require the applicable explicit authorization and confirmation. Do not escalate privileges yourself. Use scoped `scan_ladybug` / `rescan_ladybug` to admit or refresh authorized sources, `enrich_deterministic_ladybug` on selected IDs/sources, and `maintain_ladybug` with `apply:false` for read-only diagnosis. When the human asks to Refresh, call `maintain_ladybug` with the bound project and `apply:true`; the normal authenticated MCP credential suffices. Report remaining findings instead of automatically assigning them to an LLM. The owner also runs this routine daily. Resets remain explicitly selected, authorized operations using their exact scope and confirmation schema. `reset_knowledge_ladybug` reconstructs selected source knowledge and reconciles retained enrichment; inspect unresolved findings and failures. Enrichment and resonance resets have distinct effects; never substitute a full reset. Do not infer physical reclamation from successful deletion. No raw database writes, duplicate extractor, auxiliary persisted knowledge file, or new service.

If the user asks about how the implementation works, use JITK to retrieve the relevant implementation/SDF source and verify it. For an actual installation or interface failure only, consult the existing [implementation runbook](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/main/knowledge-positions/research/ladybug/RUNBOOK.md) and the live code. Historical native schema examples under references/ are not instructions for the current consumer MCP.

## Host-provided automatic JITK (when implemented)

A host may bypass automatic discovery for prompts under 15 trimmed characters and supply up to five relevant source-backed results separately from the unchanged prompt. Use an existing packet without repeating its discovery; incorporate agent handoffs and reassess sufficiency. Do not assume such a hook is installed, simulate it, or interpret an empty packet as proof of absence. Ordinary MCP use works independently of that host integration.

## Known retrieval limits (observed 2026-11-30)

Source: [M] round-2 self-use log and the documentation reingest of 2026-11-30; the large-database timing is from the round-2 DSH run only.

- Literal lexical results remain unranked; use ranked discovery first. Inspect matched terms, verified evidence and coverage; a missing hit is not proof of absent knowledge.
- Historical pre-0.4 search hits carried only identity and source. Current ranked/hybrid hits include verified excerpts when original source bytes are accessible; a missing excerpt requires diagnosis or resolve, not a claim that the source is absent.
- Historical pre-0.5 vector searches could return completed with no hits on unenriched records. Current vector coverage can be partial; inspect limitations and enrich only when authorized.
- Historical DSH literal lexical timing reached minutes at about 600 thousand records; do not apply that timing to current ranked/hybrid operations without measuring.

For deep investigations, prefer one deterministic hybrid context request with selected methods (ranked, fuzzy, vector, resonance) and bounded graph hops; inspect method signals, source groups, verified evidence and limitations. Direct code callers use kit.search_context; neither MCP nor model execution is required to assemble context. Use source_mode for approved HTTPS scans; see REMOTE-SOURCES.md.

For hybrid requests use base methods such as ranked, fuzzy, vector, resonance and specify `hops` independently for native graph expansion. A missing source file after workspace recovery is not a retrieval miss. Check the actual release and project, and resolve an original evidence span before judging the installation.

## Optional skill-aware resonance

If skill guidance helped retrieve useful source evidence, use the skill bundle's resonance_cue from capabilities, resolve the actual record, and explicitly reinforce that record using its successful retrieval receipt. Activate the same cue to recall useful evidence. Do not reinforce merely because a skill was loaded, or interpret use as proof of effectiveness.

For ambiguous operational intent use `guide_ladybug` with intent reset, replace, find, connect or help. Present its numbered choices, preservation and authorization state to the human. Guide is read-only; do not treat its confirm=false argument as consent. Single-domain HTTP cannot enumerate unrelated databases. An explicitly enabled owner workspace may enumerate and select authorized domains; destructive administrative resets are not ordinary workspace operations. Use authorized local administration when required.
