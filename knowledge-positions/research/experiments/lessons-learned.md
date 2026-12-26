# Transferable lessons: extraction to persistence

- Use native parser dispatch and renderer hooks before creating adapters. Experiment 13 uses Xberg Renderer and okf-core directly (commit 941c84d75f4e6211a424f4a9a4d48f7cef4c2d3a).
- Preserve native observations separately from rendered content. OKF is not itself a KP constructor. Experiment 14 reparsed OKF, so it does not establish native structural fidelity.
- Reuse the existing KP constructor and Arrow schema; destination-specific work is mapping to the advertised tool contract.
- MCP is an application boundary, not a requirement to implement storage operations in the transport. Native bulk operations remain available through appropriate tools.
- Experiment 15 initially failed on nullable mixed Cypher struct types. Explicit CAST per column fixed it (9cba2a41064578659a5f2653cf39b4bd74ccdda8). Do not infer a nullable column's type from its value.
- Use the official Rust MCP SDK for the Rust bundle; do not introduce a Python client bridge (877b433728482e28dc73b6a372020109963843d3). The official Ladybug destination server itself is Python; that is external to the Rust client.
- Measure actual access-to-write time on the same fixture. Separate build/startup overhead. Do not sum independent probes and call the result an end-to-end measurement.
- YAGNI/KISS: one executable path, no readback or enrichment in this timing experiment. A deliberate failure gate is not an execution test.

Architecture: access → native extraction → OKF emission → existing KP constructor → Arrow → standard MCP client → native destination operation. Experiment 16 removed the OKF reparse; integrated execution passed, but group-only construction has not established equivalent structural coverage, complete carriers or full native fidelity.

## Experiment 16 lessons

- The unit of reuse is working capability plus its proven configuration. Restoring the exact cache path list recovered the prior cache; seeding its compatible lockfile enabled Xberg ZIP 8.6.0 alongside legacy ZIP 9.10.1. Do not globally force one ZIP major version.
- Measure monotonic stage boundaries; CI log timestamps can be distorted by large payload logging. Separate MCP startup from steady-state write. A successful write with fewer positions and no vectors is not equivalent knowledge admission.
- See [Experiment 16 evidence and bundle-owner corrections](16-universal-bundle/README.md).
