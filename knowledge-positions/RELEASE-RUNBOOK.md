# JITK release runbook

## Architectural boundaries — application, work and native capabilities

**The MCP is an application consumer, not the permanent owner of a database.** Implement JITK-specific innovation; discover, configure and reuse established capabilities (SDF-NATIVE-01). This applies to software, libraries, frameworks, methodologies, applications and native engines.

| Boundary | Responsibility |
|---|---|
| MCP application | Authenticate, validate scope, invoke authorized capabilities, compose intended outcomes and return results. Retain configuration and identity, not idle database handles. |
| Native capability | Execute its own work using its established interfaces, including storage, transactions, concurrency, durability and maintenance. |
| Background work | Queue identifiers and arguments, not open handles. Acquire resources when execution starts, release them when execution ends, then report outcome. |
| Installer | Prepare, quiesce, close, upgrade in place and resume the application being replaced. Preserve its endpoint, configuration, credentials and registrations. |

A synchronous operation releases its acquired resources before returning its terminal result. An asynchronous submission releases the submission's resources; independently executing work may retain resources for its actual execution. Polling status does not extend the original connection lifetime. Idle applications and queued jobs must not hold databases open. Native engine constraints still apply; do not bypass native locks or transaction safeguards.

An MCP-only upgrade is not a database upgrade. Do not enumerate, copy, checkpoint, reset, migrate or stop databases or independent workers merely to replace the MCP. Quiesce only the application's own work, finish or safely suspend it at a native transaction boundary, release its resources, replace the application and resume. Use existing operating-system service management and native capability interfaces. Any actual database upgrade is a separate explicitly scoped operation.

These are application and operational boundaries, not changes to the Access → Parse → Emit → Write knowledge recording contract or to KP identity. Verify the boundaries by demonstrating that an idle MCP permits independent native access, completed work releases resources, and application replacement preserves existing data and client configuration.

## Operating rules

- Build once.
- Reuse successful results.
- Automate the process.
- Resume at the failed step.
- Avoid duplicate work.

## Mandatory in-place MCP upgrade lifecycle

Apply the same lifecycle to local builds, prebuilt packages and Homebrew. Only package acquisition differs. Treat every stage as a mandatory implementation and acceptance gate, not a manual instruction delegated to the human.

1. **Prepare.** Discover the existing repository, revision, installation, service registrations, database owners, configuration and local dependencies. Build or acquire and verify the candidate before disrupting the application. Reuse existing Model2Vec files; do not silently download a replacement.
2. **Quiesce.** Identify every application process owning the affected databases. Suspend admission of new operations, drain outstanding work and coordinate shutdown of existing owners using supported application lifecycle capabilities.
3. **Close.** Checkpoint outstanding WAL through the native storage capability, gracefully close database connections and verify release of database locks. Stop the managed services and verify their exit. Never delete WAL or lock files to force progress.
4. **Upgrade in place.** Replace the verified application binary and required compatible components at the existing installation location. Preserve databases, models, configuration, credentials, registrations and service identity. Do not create another service or database.
5. **Resume.** Restart the existing services, reopen the same databases, resume operations and verify the intended revision, native MCP connectivity, and actual authorized read/write operations. If a stage fails, restore the previous operational application without discarding committed data; verify recovery before reporting it successful.

Reject any installer or upgrade candidate that omits a stage. Do not label it ready or instruct the human to execute it until the complete lifecycle has passed an actual in-place upgrade test. Record elapsed time and evidence for each stage. Do not substitute a clean installation, compilation success or package checksum for upgrade acceptance.

Current defect: the existing installer does not implement coordinated quiescence, native checkpoint and connection closure. Its restart/rollback failed in the reported Mac upgrade. Local-build support alone does not resolve these defects.

## Installation choices

Adjust only the repository/clone location and selected Git revision or package version to match your setup. Replace `<YOUR_REPOSITORY_PATH>` with the absolute path to your existing local Git clone (not your home directory). If already inside the clone, use `git rev-parse --show-toplevel` to find it. Verify `git remote get-url origin` identifies the intended repository. Do not paste terminal prompts or output. Do not record personal filesystem paths, credentials or tokens in the runbook. Use the same MCP service, configuration and storage locations.

### Option 1 — Build locally and install

```bash
cd "<YOUR_REPOSITORY_PATH>" || exit 1
git fetch origin fix/rust-kp-read-mcp:refs/remotes/origin/fix/rust-kp-read-mcp && \
git show origin/fix/rust-kp-read-mcp:knowledge-positions/research/ladybug/runtime/connect-chatgpt.sh | bash -s -- "$PWD"
```

Use the established local compilation and installation command above. Select the intended repository and revision. This historical command was used for the Rust LaunchAgent installation; the named script is absent from the current development branch, so do not represent it as a verified current-revision installation path.

### Option 2 — Install the prebuilt GitHub package

```bash
cd "<YOUR_REPOSITORY_PATH>" || exit 1
git fetch origin release:refs/remotes/origin/release && \
WORKFLOW=jitk-release.yml bash <(git show origin/release:knowledge-positions/research/ladybug/runtime/upgrade-q-jitk-workspace.sh) "$PWD" release 4f20974a9f927ea7fc6140784813e8bd6df2ecc2
```

Select the repository and revision matching the desired successful build. Use artifact 18067601742 from run 52330199581 for this example. Do not compile locally. RC.1 is a rejected candidate available for explicitly authorized investigation; Mac installation remains unverified.

### Option 3 — Install or upgrade with Homebrew

```bash
brew install l00p3rl00p/jitk/jitk
brew upgrade l00p3rl00p/jitk/jitk
```

Use install for initial installation and upgrade for an existing installation. Point the tap at the intended repository. These are the intended commands, not currently verified commands: the formula has not been published and the Homebrew job was cancelled before recorded execution. Finish the authenticated installation path without rebuilding the binary or bypassing the download cache.

## Release steps

The outcome is a working Homebrew installation command, not a compiled binary.

1. **Select:** Identify the approved source revision, version and reason for release. Use the existing permanent release branch.
2. **Build and test:** GitHub Actions builds once using Cargo and existing caches and runs the existing application acceptance tests. Reuse successful results for the same binary.
3. **Package:** Make the tested binary available through Homebrew, including its release asset, checksum, runtime dependencies and versioned formula. Keep the formula in the existing release branch. No additional repository or compilation.
4. **Install and use:** GitHub Actions executes the exact Homebrew command intended for the human, using the normal authenticated package path, and verifies the installed MCP can start and perform its intended operation. Reuse existing acceptance tests; do not repeat build tests. Preserve existing configuration, service, credentials and databases on upgrades. Keep previous versions selectable.
5. **Deliver:** Provide the successful installation command, version, source revision, workflow evidence and measured installation time. Only say READY TO INSTALL after step 4 passes.

If a step fails, resume at that step. Do not rebuild unchanged binaries or transfer engineering work to the installation agent. Installation agents install and configure only. Stable releases require acceptance of the intended functionality; candidate numbers identify attempts.

## Execution instructions

### 1. Select
- Record the approved integrated development commit, candidate version and reason in the release record.
- Promote deliberately to the existing permanent release branch; do not publish experiments or ordinary CI builds.
- Keep application fixes in development.
- Set the same version in `research/ladybug/runtime/Cargo.toml`, `implementation.json`, Cargo.lock and package/formula metadata.
- Reconcile and commit lockfiles; build with `--locked`.
- Use the runtime build.rs version consistency check.
- Retain earlier candidates; use the next RC number for changed application code and stable tags only after functional acceptance.

### 2. Build and test
- Use `.github/workflows/jitk-release.yml` as the release entrypoint and reuse the build logic in `.github/workflows/ladybug-rust-read-build.yml`.
- Use the matching macOS arm64 runner, Rust cache, pinned native Ladybug library and verified upstream checksum, OpenSSL and pinned model.
- Build the runtime once with Cargo and run `research/ladybug/runtime/check-scan-and-answer.py` against that binary.
- Record source revision, run and result.
- Do not repeat a successful build for packaging-only corrections.
- Remove hardcoded RC versions and YAML-only promotion triggers before subsequent candidates; derive the version from the selected release metadata.

### 3. Package
- Use the existing GitHub Release asset for the tested binary, its SHA-256, revision and required runtime dependencies/configuration.
- Keep versioned Homebrew formulas under `Formula/` on the permanent release branch.
- Use the existing `.github/workflows/jitk-homebrew.yml` packaging logic; integrate it into the release entrypoint rather than maintaining competing release pipelines.
- Authenticate private GitHub asset access using the existing authorized credentials; never embed tokens in formulas.
- Preserve published versions and do not overwrite a candidate with different application bytes.
- Reuse the existing in-place installer configuration, service and model artifacts; adapt package consumption in development if needed, not on the user's machine.

### 4. Install and use
- Configure the existing repository on the matching macOS runner as the tap tracking the release branch and execute the exact intended human Homebrew command through the normal authenticated asset path.
- Do not preload a cache to bypass that path.
- Verify installed version, linked dependencies, MCP startup and a minimal native scan/read using the existing acceptance harness and pinned model.
- Enable native tracing at startup and verify the intended endpoint and trace controls.
- Preserve existing databases, credentials, registrations, service and configuration during upgrades; verify version selection and storage compatibility for rollback.
- Avoid duplicate services and silent storage resets.
- Reuse previous acceptance evidence where the tested boundary is unchanged.
- Measure installation and native operation time separately from build, queue and infrastructure overhead.

### 5. Deliver
- Record the exact tested tap setup (if required) and Homebrew command, version, source commit, release asset/checksum, workflow evidence, measured installation time and disposition in the release record.
- Only declare READY TO INSTALL after the actual installation path and operational check pass.
- Restrict installation agents to executing the tested command and configuring the installation; prohibit application code changes, compilation and new services.
- Retain failed candidates as attempts; fix the failing step and reuse valid work.

### Repository migration
- Move the release runbook, candidate records, version metadata, lockfiles, existing installer and acceptance harness, formulas and release workflow logic with JITK.
- Preserve the permanent release branch and historical release assets or their verified references.
- Update repository URLs in formula asset URLs, tap setup, workflow checkout/release targets and documentation; update paths to match the new layout and ensure private-repository credentials and workflow permissions work.
- Retain ordinary development CI separately from deliberate release publication.
- Consolidate the build, package and install acceptance into one release entrypoint (reusable workflows are fine); remove superseded duplicate release triggers only after the replacement is verified.
- Do not remove ordinary CI or historical evidence.
- Run the same Homebrew acceptance against the new repository location; reuse the existing binary if unchanged.
- Reuse the existing repository as the tap.

## Existing implementation

- [Permanent release branch](https://github.com/l00p3rl00p/barely-passable-ai-stuff/tree/release)
- [Build workflow](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/release/.github/workflows/jitk-release.yml)
- [Homebrew packaging workflow](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/release/.github/workflows/jitk-homebrew.yml)
- Existing installer: `research/ladybug/runtime/upgrade-q-jitk-workspace.sh`
- Existing acceptance harness: `research/ladybug/runtime/check-scan-and-answer.py`
- [First candidate record](RELEASE-0.7.0-rc.1.md)

RC.1 build and publication passed [run 52330199581](https://github.com/l00p3rl00p/barely-passable-ai-stuff/actions/runs/52330199581). Homebrew acceptance is not yet established: [run 52343690966](https://github.com/l00p3rl00p/barely-passable-ai-stuff/actions/runs/52343690966) initially uses a preloaded cache, which does not establish the normal authenticated installation path. Inspect and finish that workflow rather than rebuilding.

See [CONTRIBUTING.md](CONTRIBUTING.md) for release discipline.
