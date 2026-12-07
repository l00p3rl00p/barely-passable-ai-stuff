# Mandatory installation and update contract (SDF-INSTALL-01)

Every distributed SDF kit MUST ship a packager and installer/updater. Reuse the host's existing service manager and package facilities; no additional runtime infrastructure is required.

## Package
- [ ] INSTALL-01 Produce a release package from the intended immutable source revision: runtime, existing shared extractor or its verified platform-specific dependency, pinned dependencies, release identity, relevant skills, MCP registration/entry-point instructions and installer. No private endpoints, credentials, source contents, database or research corpus in the package.
- [ ] INSTALL-02 One installation path, entry point, status and log. Fresh install and compatible update use the same installer interface. Establish actual destination paths, client configuration and owning process from existing host state or explicit install arguments; never guess or create competing owners. Install dependencies only when absent or changed.

## Default compatible update
1. Stop existing owner/service and wait for exit.
2. Replace the packaged runtime files in the existing installation.
3. Refresh installed skills and update MCP registration, file paths or dependencies only where required by the release. Preserve all unrelated settings.
4. Restart the same owner/service. Refresh the existing connected client's MCP tool catalog, then verify actual MCP discovery, runtime version, source inventory and source-backed retrieval. Invoke the changed capability with its existing authorization. Native installation and client refresh are one routine update; a missing client tool after confirmed refresh requires diagnosis of the first divergent catalog, not another installation.

- [ ] INSTALL-03 Exercise the above sequence against a previously installed kit and a real source-backed database; prove the same database, source inventory, authority, source paths, unchanged extractor and unchanged dependencies are retained. No re-ingestion or rebuild on a compatible update.
- [ ] INSTALL-04 Simulate verification failure. Stop the new owner, restore previous changed files/configuration and restart the previous release; report any rollback failure instead of claiming success.
- [ ] INSTALL-05 Fresh installation: exercise the packaged installer on a clean destination, install required dependencies and skills, configure the intended MCP client, start the actual runtime and retrieve known source-backed evidence. Repeat installation/update without duplicate registrations or extra owners.
- [ ] INSTALL-06 Incompatible layout or dependency changes: identify before stopping when possible; use the explicit supported upgrade procedure, preserving authoritative sources and durable intelligence. Never assume migration/rebuild is needed merely because version changes.
- [ ] INSTALL-07 Record package identity, actual installed version, commands, target environment, and observed test results. Hosted gateway readiness is not evidence of native connectivity. Required unverified or failed checks block acceptance.

**Execution guidance for INSTALL-02/03/05/07:** Test the intended native domain and exact MCP binding, not just a package installation or a client registration. Include repeated installation, an existing-name collision, a busy native owner and an actionable error. Keep domain creation separate from software installation, avoid personal paths or deployment assumptions, and update the existing runbook and skill where behavior changes. See the [cross-target installation lessons](../SDF/IMPLEMENTATION-VERIFICATION-AND-LESSONS.md#cross-target-lesson-installing-knowledge-software-is-not-creating-or-maintaining-knowledge). These are concrete ways of exercising the existing checks, not a new certification barrier.

For compatible updates on macOS, apply the existing service-manager lifecycle; see the [launchd environment lesson](../SDF/IMPLEMENTATION-VERIFICATION-AND-LESSONS.md#environment-lesson-macos-launchd-lifecycle-for-compatible-in-place-updates). This is an environment-specific application of INSTALL-02/03/04/07, not a new certification gate.

This operational contract does not change the extractor, emitter, KP writer, enrichment, logical record or MCP operation architecture. Existing kits retain their prior framework pin until tested against this release.
