# Contributing to JITK

## Before contributing

Read the [mission](knowledge-positions/MISSION.md), [architecture](knowledge-positions/ARCHITECTURE.md) and [SDF](knowledge-positions/SDF/README.md). Examine the existing implementation. Build on existing work; do not introduce alternative architectures, duplicate capabilities or reorganize working components unnecessarily.

## Where contributions belong

- **Documentation:** architecture, SDF, methods, contracts and supporting knowledge.
- **Application:** shared executable software and reusable capabilities.
- **Distribution and packaging:** installation, configuration and implementation-specific resources.

Follow the existing repository organization. These are separate purposes, not a requirement to move files or introduce new folders.

## Contributing an implementation

Supply the minimum resources needed to install, configure and use the implementation:

- Installation instructions or script.
- Implementation configuration, with required setting names, meanings and minimum values or supported ranges.
- Schema or equivalent storage configuration where applicable, including applicable vector configuration.
- A README with installation, configuration, implementation decisions, known limitations and operating/maintenance instructions.

Name implementation-specific files so that their purpose and destination are immediately recognizable (for example, install-ladybug, schema-ladybug, implement-ladybug or the corresponding OmniGraph names). Reuse existing resources; do not add directories, scripts, adapters or other code without an established purpose. Explain how to establish JITK alongside existing systems without disrupting their data or work. Document why choices were made, discoveries, resource considerations and lessons.

## Code and implementation

**Every contributed code component must be commented to explain why it is architecturally necessary, what responsibility it fulfills, and why existing capabilities do not already satisfy that responsibility.** Comments explain why the code exists, not merely what it does. For implementation-specific code, explain why configuration or an existing shared capability is insufficient. Keep these explanations current when code changes.

Prefer configuration, reuse and simplicity over additional code. Remove unnecessary complexity and duplication. Do not introduce speculative features or arbitrary restrictions.

## Making changes and submitting a pull request

1. Begin with the intended outcome, concrete question, failure or reproducible experiment. Describe the smallest useful change.
2. Keep original source material and evidence intact; preserve working capabilities. Avoid unrelated changes.
3. Use existing tests and add focused tests where necessary. Record actual results, measured elapsed times (separate execution from build/startup overhead), and known limitations. Documentation is not proof of implementation.
4. Credit upstream work in [ATTRIBUTION.md](knowledge-positions/ATTRIBUTION.md), respect licenses and source ownership, and never commit credentials or private material.
5. Submit a focused pull request describing what changed and why, reproducible commands, actual results, and unresolved issues. Document applicable coverage in [COVERAGE.md](knowledge-positions/COVERAGE.md).

The [Knowledge Positions contribution notes](knowledge-positions/CONTRIBUTING.md) contain framework-specific context.

## Dependency versions

Dependencies follow the newest release. An exact version pin is allowed only for a specific architectural reason, recorded in [ARCHITECTURE.md](knowledge-positions/ARCHITECTURE.md). Storage engine versions are never pinned.
