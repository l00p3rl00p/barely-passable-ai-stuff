# Release packaging runbook

Start here before changing release engineering. Reuse the existing implementation; do not create another release branch, installer, service, or pipeline.

## Existing implementation

- Permanent publication branch: [release](https://github.com/l00p3rl00p/barely-passable-ai-stuff/tree/release).
- Canonical release YAML: [jitk-release.yml](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/release/.github/workflows/jitk-release.yml).
- Original reusable build and acceptance workflow: `.github/workflows/ladybug-rust-read-build.yml`.
- Existing in-place installer: `research/ladybug/runtime/upgrade-q-jitk-workspace.sh` (currently consumes successful CI artifacts; adapt package consumption in development, not on the user's machine).
- Existing acceptance harness: `research/ladybug/runtime/check-scan-and-answer.py`.
- First candidate record: [0.7.0-rc.1](RELEASE-0.7.0-rc.1.md).
- First packaging commit: 4f20974a9f927ea7fc6140784813e8bd6df2ecc2; [first run](https://github.com/l00p3rl00p/barely-passable-ai-stuff/actions/runs/52330199581).

## Release procedure

1. Select an explicitly approved integrated development revision and record why it merits a candidate. Record the release promotion on the development branch.
2. Use the existing permanent release branch. Do not publish ordinary CI builds or experiments. Keep application fixes in development.
3. Set the unique candidate version consistently in runtime Cargo.toml, implementation.json, lockfile and package metadata. Retain prior releases. Stable tags require operational acceptance.
4. Reuse the canonical YAML, native Ladybug dependency checksum, Rust build cache and macOS arm64 runner. Reconcile and commit lockfiles; require locked builds for reproducibility. The initial YAML temporarily permits dependency resolution and hardcodes rc.1; correct these before reuse. Its current push path filter triggers only when the release YAML changes; make deliberate promotion the trigger before subsequent candidates.
5. Build once, package the binary with revision, checksums, required runtime dependencies and configuration/installation material. Test the actual package with the exact human installation command on a matching clean macOS runner, then run the existing native scan/search/resolve acceptance harness with the pinned model and tracing enabled. Verify startup, revision, endpoint, storage compatibility and elapsed operation times separately from build/install overhead.
6. Publish immutable versioned GitHub Release assets only after all acceptance gates pass. Maintain the personal Homebrew tap/version-specific installation definitions; retain rollback versions. Do not overwrite a published candidate.
7. Give the human and installation agent the exact tested command. Installation is configuration and package consumption only; no application code changes or local compilation. Preserve existing endpoint, service, credentials, registrations, model, configuration and databases. Never silently reset storage. Enable tracing from startup and verify installed revision and native operations.
8. Record package checksum, source revision, workflow run, acceptance evidence, installation command and disposition in the release record. Failed candidates remain attempts; fix in development and select the next candidate.

## Current state — not yet accepted

The first release workflow is committed and was observed queued. It tests an extracted executable, not the complete human installation procedure. Homebrew tap, identical-command acceptance, branch protection, committed lockfile reconciliation and successful publication are outstanding. Do not describe these as implemented or provide an untested install command. Inspect the existing run and workflow before making changes. Do not duplicate the pipeline.

See [CONTRIBUTING.md](CONTRIBUTING.md) for release discipline and post-upgrade checks.
