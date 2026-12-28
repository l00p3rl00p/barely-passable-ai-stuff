# JITK release runbook

## Operating rules

Build once. Reuse successful results. Automate the process. Resume at the failed step. Don't duplicate work.

## Release steps

The outcome is a working Homebrew installation command, not a compiled binary.

1. **Select:** Identify the approved source revision, version and reason for release. Use the existing permanent release branch.
2. **Build and test:** GitHub Actions builds once using Cargo and existing caches and runs the existing application acceptance tests. Reuse successful results for the same binary.
3. **Package:** Make the tested binary available through Homebrew, including its release asset, checksum, runtime dependencies and versioned formula. Keep the formula in the existing release branch. No additional repository or compilation.
4. **Install and use:** GitHub Actions executes the exact Homebrew command intended for the human, using the normal authenticated package path, and verifies the installed MCP can start and perform its intended operation. Reuse existing acceptance tests; do not repeat build tests. Preserve existing configuration, service, credentials and databases on upgrades. Keep previous versions selectable.
5. **Deliver:** Provide the successful installation command, version, source revision, workflow evidence and measured installation time. Only say READY TO INSTALL after step 4 passes.

If a step fails, resume at that step. Do not rebuild unchanged binaries or transfer engineering work to the installation agent. Installation agents install and configure only. Stable releases require acceptance of the intended functionality; candidate numbers identify attempts.

## Existing implementation

- [Permanent release branch](https://github.com/l00p3rl00p/barely-passable-ai-stuff/tree/release)
- [Build workflow](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/release/.github/workflows/jitk-release.yml)
- [Homebrew packaging workflow](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/release/.github/workflows/jitk-homebrew.yml)
- Existing installer: `research/ladybug/runtime/upgrade-q-jitk-workspace.sh`
- Existing acceptance harness: `research/ladybug/runtime/check-scan-and-answer.py`
- [First candidate record](RELEASE-0.7.0-rc.1.md)

RC.1 build and publication passed [run 52330199581](https://github.com/l00p3rl00p/barely-passable-ai-stuff/actions/runs/52330199581). Homebrew acceptance is not yet established: [run 52343690966](https://github.com/l00p3rl00p/barely-passable-ai-stuff/actions/runs/52343690966) initially uses a preloaded cache, which does not establish the normal authenticated installation path. Inspect and finish that workflow rather than rebuilding.

See [CONTRIBUTING.md](CONTRIBUTING.md) for release discipline.
