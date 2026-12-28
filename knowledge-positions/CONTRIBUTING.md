---
type: MarkdownDocument
title: "Contributing"
---
# Contributing

Read the [repository contribution guide](../CONTRIBUTING.md) first. These additional notes concern the framework and its historical reference library.

This is an experimental framework with a historical reference library, not a finalized universal standard. Start with the [SDF guide](SDF/README.md). Contributions should serve the [mission](MISSION.md) and preserve the [architecture](ARCHITECTURE.md).

1. Start with a concrete question, failure or reproducible experiment.
2. Describe the source, expected outcome, and smallest useful change.
3. Use the target’s native graph operations where possible (NetworkX for the Python reference); do not impose a fixed graph ontology or custom graph-search framework. Parsers are optional adapters.
4. Keep original sources immutable; preserve source/version/span, evidence and relationship qualification. Never present inferred relationships as verified facts.
5. Add a focused test or notebook check; document actual results and limitations in COVERAGE.md. Do not claim that a design document proves an implementation.
6. Credit upstream ideas and code in ATTRIBUTION.md; respect licenses and do not include private material.
7. Submit a pull request with rationale, reproducible commands and test results. Avoid unrelated repository changes.

Pre-standard status: interfaces and terminology may evolve. The existing knowledge documents are design references, not conformance certification.

## Post-upgrade checks

After upgrading an upstream dependency, developers must check existing integration adjustments, determine whether each remains necessary, reapply only those still required, and verify the affected operation. Record results and elapsed times. Start here:

- **Xberg / Model2Vec:** [shared extractor post-upgrade checks](languages/rust/universal-extractor/README.md#post-upgrade-checks-required). Verify the independent pinned encoder, extraction completeness and vector compatibility.
- **OmniGraph:** [upstream skill integration](research/omnigraph/skills/omnigraph-upstream-plus-quatrus/README.md). Obtain the new official skill, reapply JITK appendices and verify native commands and permissions. Check the native graph schema, including vector column compatibility, and existing batch publication behavior against the upgraded engine.
- **Ladybug:** [Windows installation adjustments](research/ladybug/windows-engineering-record-2026-12-14.md). On affected Windows installations, check whether upstream has resolved the documented platform guards and O_NOFOLLOW adjustments before reapplying them. Verify native library and extension loading, existing database access and native reads/writes after engine upgrades.

Keep this index current when an integration-specific adjustment is introduced or retired. Do not treat historical workarounds as automatically necessary on newer versions.

## Release packaging entry point

Before preparing or installing a release, follow [RELEASE-RUNBOOK.md](RELEASE-RUNBOOK.md). Reuse its canonical workflow and existing installer; do not recreate release infrastructure.
