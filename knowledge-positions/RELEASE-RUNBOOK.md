# JITK release runbook

## Operating rules

- Build once.
- Reuse successful results.
- Automate the process.
- Resume at the failed step.
- Avoid duplicate work.

## Installation choices

- Select Option 1 — local build: obtain the selected GitHub revision, compile on the Mac using the established local build procedure, and install into the existing MCP service. Use when no accepted prebuilt artifact exists or when deliberately testing local compilation. Recover and verify the canonical local command before publishing it; do not invent another installer.
- Select Option 2 — prebuilt package: obtain the already compiled, checksum-verified GitHub Actions installation artifact for the selected revision and invoke the existing in-place upgrade script. Do not compile locally.
- Select Option 3 — Homebrew: automate package selection, authenticated download, verification, installation and upgrades using the existing release branch as the tap. Do not claim availability until the genuine human command passes acceptance.

Use the same installation location, service, configuration, credentials, registrations and storage across all three options. Keep the existing installation intact on failure. Record the exact verified command for each option separately; do not confuse a build, package verification or package download with a successful MCP installation.

### Option 2 — current prebuilt candidate

Run from the existing repository clone root on macOS arm64:

```bash
git fetch origin release
WORKFLOW=jitk-release.yml bash <(git show origin/release:knowledge-positions/research/ladybug/runtime/upgrade-q-jitk-workspace.sh) "$PWD" release 4f20974a9f927ea7fc6140784813e8bd6df2ecc2
```

Use artifact 18067601742 from successful run 52330199581. Installer correction f262d818439d7fd68072107454198d25ec6157e6 permits discovery of push-triggered builds. Treat RC.1 as a rejected candidate available only for explicitly authorized investigation; Mac installation remains unverified. Preserve the existing installer rollback behavior.

### Option 3 — current blocker

Record Homebrew job 161921479721 as cancelled before recorded execution; logs unavailable (404 BlobNotFound). Do not rebuild the existing binary. Diagnose runner cancellation and verify normal authenticated installation without cache bypass.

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
