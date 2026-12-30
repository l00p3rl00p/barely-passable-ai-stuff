## Code tools: USE them, proactively

This applies to Claude and any other agent, in every repo. Do not wait to be asked. Having a tool installed is not the same as using it.

- **Before, during writing, or modifying code or scripts:** USE ast-grep or `ast` to find code by structure, tree-sitter for syntax trees, networkx for dependency or structure questions, and LSP (pyright, vtsls, rust-analyzer, or any other language server available) for definitions, references, types and diagnostics.
- **Match the tool to the language.** Do not default to Python tools, and do not skip files because a tool does not cover them. Cover every file type the task touches (`.rs`, `.ts`, `.py`, `.sh`, `.md`, etc.). For example: Rust gets ripgrep, ast-grep or `syn`, and rust-analyzer; TypeScript gets ast-grep, vtsls and `tsc`; Python gets `ast`, pyright, `ruff` and `ty`; shell gets tree-sitter-bash and `shellcheck`; Markdown gets ripgrep and tree-sitter, and is read and checked like code.
- **After every code change:** RUN the matching check before reporting the work: Python `ruff` and `ty`, TypeScript `tsc`, Rust `cargo clippy`, shell `shellcheck`.
- **If a tool that fits the task is missing or fails:** say so. Do not skip it silently.

## RC3 Capture and storage-native MCP deployment

- The manual Capture validation workflow is [`.github/workflows/jitk-capture.yml`](.github/workflows/jitk-capture.yml). Keep it `workflow_dispatch` only: intermediate implementation pushes must not launch Capture builds.
- When a candidate is ready to deploy, dispatch that exact branch/revision and inspect locked resolution, successful build, focused tests, warm rebuild, dependency isolation, and the binary artifact. If the lock is stale, commit the generated repair and validate the corrected revision first. Do not give the human installation instructions for an unvalidated candidate.
- The native Ladybug MCP has its own [workflow](.github/workflows/ladybug-mcp.yml), independent of Capture. Do not build or install the retired RC2 `jitk-ladybug` Rust runtime on RC3. Preserve RC2 and its existing installation. After an authorized installation, verify through the actual intended MCP connection and retrieve/resolve original evidence from the intended knowledge storage; do not substitute another provider. Report incomplete validation or source admission explicitly.

**Receiving-release ownership (owner clarification, 2026-12-30; SDF-RECON-01):** Once any capability, option, implementation, configuration, test or decision is integrated into a receiving release, that release owns it, including its defects and limitations, regardless of its origin or quality. Preserve provenance and historical evidence without creating legacy runtime dependencies or treating inherited behavior as somebody else’s responsibility. Preserve established behavior and evidence; do not knowingly or inadvertently regress it. Any intentional supersession requires an explicit justified decision and applicable conformance evidence; a discovered regression belongs to the receiving release and remains an open defect until corrected and verified. Ownership is not acceptance.
