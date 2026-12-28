---
type: MarkdownDocument
title: "Contributing"
---
# Contributing

This is an experimental framework with a historical reference library, not a finalized universal standard. Start with the [SDF guide](SDF/README.md). Contributions should serve the [mission](MISSION.md) and preserve the [architecture](ARCHITECTURE.md).

1. Start with a concrete question, failure or reproducible experiment.
2. Describe the source, expected outcome, and smallest useful change.
3. Discover, configure, reuse and compose existing means rather than recode or reinvent them. Use established software, software libraries, frameworks, methodologies, applications, algorithm implementations, services, native storage-engine functions and other existing means for AST parsing, graph traversal, fuzzy matching, vector similarity, positional lookup and other required operations. Do not write replacement algorithms for established functionality that satisfies the required behavior. Preserve accumulated engineering knowledge unless compelling evidence justifies replacement. Implement only JITK-specific composition and required integration behavior. Do not impose a fixed graph ontology or custom graph-search framework. Parsers are optional adapters.
4. Keep original sources immutable; preserve source/version/span, evidence and relationship qualification. Never present inferred relationships as verified facts.
5. Add a focused test or notebook check; document actual results and limitations in COVERAGE.md. Do not claim that a design document proves an implementation.
6. Credit upstream ideas and code in ATTRIBUTION.md; respect licenses and do not include private material.
7. Submit a pull request with rationale, reproducible commands and test results. Avoid unrelated repository changes.

Pre-standard status: interfaces and terminology may evolve. The existing knowledge documents are design references, not conformance certification.

## Release discipline

A release candidate is a deliberately selected, integrated implementation representing a meaningful product or architectural milestone, ready for operational acceptance testing. Fixes, experiments, ordinary commits, pull requests and CI builds are not releases and must not automatically publish installable packages.

- Maintain one permanent `release` branch, separate from development. Promote an explicitly approved candidate commit to that branch; do not develop or experiment there.
- Release publication is triggered only by deliberate promotion to `release`. GitHub Actions builds, tests, packages and publishes the selected revision as a versioned GitHub Release and updates the personal Homebrew tap. Ordinary CI remains independent of publication.
- Each published candidate has a unique immutable version, originating commit, precompiled package and checksum. Failed build or release checks prevent publication. Candidate publication is not a claim of operational conformance.
- Retain published packages and version-specific installation definitions for deliberate upgrade and rollback. Check storage compatibility before activation; never silently reset existing storage.
- Installation is package consumption and configuration only. Installation agents must not write or modify application code, compile source, create branches or introduce additional services or databases. Preserve the existing endpoint, registrations, storage and configuration, with tracing enabled from startup. Verify the installed revision and operational result; report failures rather than developing fixes during installation.
- Correct defects in development and promote a new candidate only when explicitly selected for release. Do not overwrite a published version.
