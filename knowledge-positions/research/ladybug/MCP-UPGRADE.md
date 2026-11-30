# Routine compatible update (default)

Do not rebuild or re-ingest a working database for a retrieval, MCP, documentation or skill update. The existing stable install, database path, authority, source inventory, virtual environment, extractor and client registrations stay in place. Use a separate verified release checkout; no new service is required.

## Package and install in one command

The package contains only runtime Python modules, implementation manifest, pinned requirements, schema/index declarations, installer/updater, both JITK skill directories, existing native adapter build recipe and MCP registration/runbook instructions. The verified platform-specific extractor binary is an explicit existing dependency, not rebuilt on a compatible update. No database, source inventory, research files, private endpoint or credentials are packaged.

Run from any directory against the verified release checkout:

```sh
python3 "$JITK_RELEASE/package.py" --install "$JITK_INSTALL" \
  --extractor "$JITK_LADYBUG_EXTRACTOR" \
  --stop "$JITK_STOP" --start "$JITK_START" --verify "$JITK_VERIFY" \
  --skills-dir "$HOME/.agents/skills" --skills-dir "$HOME/.claude/skills"
```

The packager stages the release and invokes the installer directly. For a fresh install omit --stop and supply --configure with the existing client registration command; the installer creates its venv and installs pinned dependencies once. The registration command receives absolute JITK_INSTALL, JITK_PYTHON and JITK_LADYBUG_EXTRACTOR environment variables. For an existing install the installer delegates to update.py and retains the existing registrations. If a particular release needs a configuration change, supply --configure and --undo-configure with the existing host configuration and rollback commands; the installer applies them after copying and before restart, and rolls back on failure. Do not silently rewrite settings. Optional --output creates a reusable package directory; --package-only --output PATH makes a package without installing, then its install.py works from any directory. No permanent staging package is required for a normal run.

These shell variables are the existing installation's absolute directory and host-specific commands, not new configuration files. Resolve them once from the existing service/MCP registration; do not guess the paths. For stdio, stop the owning client/process and restart the client; for a shared service use its existing supervisor. Stop must wait for owner exit. Start must establish readiness. Verify must call the live MCP capabilities, check the version against the incoming implementation.json, list sources and retrieve a known source-backed result, returning nonzero on failure. Add only the actual client skill roots in use. Keep existing generic SDF skills synchronized from their authoritative checkout when changed.

The updater stages files, stops the owner, copies the explicit runtime files and selected Ladybug skills, starts and verifies; a failed verification stops the new owner, restores the previous files and restarts the previous release. It does not open, copy, migrate or erase any database. It rejects changed native layout/storage files or requirements before stopping; review those changes separately and install dependencies only when required. A genuine layout change uses the separate clean rebuild below, not this routine path. Keep the existing entry point and configuration: edit client/service files only when a specific release requires it. Do not introduce an extra daemon, database or permanent update cache.

A private hosted gateway is separately deployed through its existing project; verify the real native connection after updating the owner. A healthy gateway alone does not prove the native service is reachable.

# Ladybug operational MCP 0.4.0 — release evidence

SDF target: 1.4.0, 98779dbfadb4bd3d51485045a8b49207b42cc184.
Official MCP repository 1f91d4918d3ac1bcba1ecfa06832c2ef1429994c; SDK 2.3.0; 2026-07-28 protocol and legacy negotiation.
No extractor, emitter, KP writer, storage schema or enrichment architecture changes.

## Use
- Unknown topic: search_ladybug scope {"project":"..."} query natural-language question, method ranked, options {"limit":5}. Existing root text is ranked by bounded, deterministic term relevance with morphology, source/title matches and a small disclosed heuristic expansion vocabulary. It is not an embedding, semantic oracle, or native FTS index. Each verified excerpt includes root canonical ID, authoritative source/version, byte span and SHA-256. Separate rejected leads identify stale or unverifiable sources; never treat them as evidence. No persistent search index or payload copy.
- Known identity: exact; known structural path: structural; typo: fuzzy; tokens: token_overlap; compatible enriched vectors: vector. Hybrid combines explicitly chosen methods and optional graph expansion. Literal lexical remains explicit fallback, not automatic.
- neighbors_ladybug filters support hops 1–3, relation and direction filters, algorithm and target, bounded result graph. NetworkX operates on returned native graph, not another persisted graph. No-path in a bounded view is not global absence.
- Resource and reusable investigation prompt exposed through standard MCP discovery, prompt completion for method. Stateless signed retrieval receipts use native operational JConfig metadata; reset invalidates previous receipts (currently project-wide, including selected reset). Scope and authorization still apply.
- No requirement to use every method for each question. Prefer a useful first response, then follow the evidence. A ranked report is not proof of truth; obtain original primary source, compare provenance, version and actual executed results before accepting a claim.

## Observed evidence
- Native stdio contract suite: seven tests passed (scope, authorization, discovery, retries, reset, evidence, actual loopback transport). Independent test: modern raw HTTP 2026-07-28 server/discover, tools/call, resources/list and prompts/list passed without initialize or session header, fresh client for each request. No paid APIs.
- Independent real MCP fixture: ranked source/excerpt and exact byte hash; stale text rejected; fuzzy serialization typo; ranked + graph expansion; no-hit case. Additional ranked acceptance test in test_ranked_mcp.py.
- Initial real-corpus run, 173k positions: 0.5–0.9 seconds per natural-language question, verified text immediately; full-text search and vector documentation reached; memory documentation reached. Shrinkage, duplicate text and erased-text ranking needed refinement. This is a discovery improvement, not a 5/5 truth claim.
- Current SDF all-checklist acceptance remains NO-GO. Independent one-record trial found both native markdown text and root lexical value via public readback; exact physical duplication remains to be verified. No storage architecture change attempted. Native physical shrink not proven. Full protocol optionality matrix, all algorithms, holdouts, modern cross-process receipt and complete checklist remain independently unverified.

## 0.6.0 clean rebuild upgrade

The physical database is disposable; authoritative sources and accepted intelligence/learned-use evidence are not. Do not migrate derived physical layouts or introduce a second knowledge store. Old layout opens fail closed with `native_layout_upgrade_required`. No extension installation is necessary for the new layout.

1. Stop the old MCP so the native ownership lock is released. Record exact source root, authority, approved remote source references/modes, and old release identity.
2. If accepted discoveries or learned resonance exist, retain those through the existing runtime/maintenance interfaces **before** retiring that database. Rebuild supports supplied accepted findings. The explicit clean_rebuild host operation captures accepted findings and learned-use events through the old installed Kit, rescans authoritative sources, restores durable evidence via existing maintenance methods and reports unresolved findings. The native fresh-to-fresh boundary is tested; the actual 0.5.0 installed cross-layout command is not yet verified. Do not retire the old instance until transfer and identity verification pass. If no durable contributions exist, rebuild directly.
3. Update the existing branch checkout (no new branch), install pinned requirements, and reuse the existing verified universal extractor binary. If missing, use the existing native-adapter/build.sh against the pinned upstream checkout; do not replace the extractor.
4. Build into a fresh disposable path and scan. Use the same authority, roots and source modes. Restore applicable accepted findings and learned-use state; verify all source versions, IDs, native observations, graph integrity, touch state and resonance. Unresolved records are not silently accepted or dropped.
5. Stop the test owner; point the same named MCP entry at the verified new database and restart. Initialize, list tools, call capabilities, list_projects and run evidence-bearing ranked/hybrid and exact tests. Only after those gates pass retire the disposable old projection.

Example (replace absolute paths and authority with the existing installation's actual values; do not use these placeholders literally):

```sh
git switch ladybug-sdf-1.2.0-conformance
git pull --ff-only
cd knowledge-positions/research/ladybug
. .venv/bin/activate
python -m pip install -r requirements.txt
export JITK_LADYBUG_EXTRACTOR=/absolute/adapter-build/target/release/jitk-ladybug-native-adapter
# If there are no accepted discoveries or learned-use events:
python jitk_ladybug.py --db /absolute/state/rebuild-0.6.0.lbdb --root /absolute/source --authority my-repository --admin scan_ladybug
# Otherwise, use a DIFFERENT fresh destination and the unchanged old installation.
# No old database is deleted or altered by the new runtime.
python jitk_ladybug.py --db /absolute/state/rebuild-0.6.0-durable.lbdb --root /absolute/source --authority my-repository --admin clean_rebuild_ladybug '{"old_db":"/absolute/state/old.lbdb","old_install":"/absolute/old/ladybug","old_python":"/absolute/old/ladybug/.venv/bin/python","confirm":true}'
python jitk_ladybug.py --db /absolute/state/rebuild-0.6.0.lbdb --root /absolute/source --authority my-repository status_ladybug
```

Consumer MCP copy command for Codex (replace paths; existing registration must be removed/replaced only on cutover):

```sh
codex mcp add just-in-time-knowledge-ladybug --env JITK_LADYBUG_EXTRACTOR=/absolute/adapter-build/target/release/jitk-ladybug-native-adapter -- /absolute/ladybug/.venv/bin/python /absolute/ladybug/jitk_ladybug.py --db /absolute/state/rebuild-0.6.0.lbdb --root /absolute/source --authority my-repository mcp
```

Use the verified destination path in the MCP command (including the durable rebuild path when used). Equivalent existing MCP host JSON configuration is in IMPLEMENTATION.md. No paid endpoint, background service, sidecar or JSON extension was introduced. This is a pre-1.0 candidate; full SDF acceptance and target-host upgrade are not presumed.
