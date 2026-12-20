## Code tools: USE them, proactively

This applies to Claude and any other agent, in every repo. Do not wait to be asked. Having a tool installed is not the same as using it.

- **Before, during writing, or modifying code or scripts:** USE ast-grep or `ast` to find code by structure, tree-sitter for syntax trees, networkx for dependency or structure questions, and LSP (pyright, vtsls, rust-analyzer, or any other language server available) for definitions, references, types and diagnostics.
- **Match the tool to the language.** Do not default to Python tools, and do not skip files because a tool does not cover them. Cover every file type the task touches (`.rs`, `.ts`, `.py`, `.sh`, `.md`, etc.). For example: Rust gets ripgrep, ast-grep or `syn`, and rust-analyzer; TypeScript gets ast-grep, vtsls and `tsc`; Python gets `ast`, pyright, `ruff` and `ty`; shell gets tree-sitter-bash and `shellcheck`; Markdown gets ripgrep and tree-sitter, and is read and checked like code.
- **After every code change:** RUN the matching check before reporting the work: Python `ruff` and `ty`, TypeScript `tsc`, Rust `cargo clippy`, shell `shellcheck`.
- **If a tool that fits the task is missing or fails:** say so. Do not skip it silently.

## Native Ladybug Rust deployment

- The existing manual validation workflow is [`.github/workflows/ladybug-rust-read-build.yml`](.github/workflows/ladybug-rust-read-build.yml). Keep it `workflow_dispatch` only: intermediate implementation pushes must not launch builds.
- When a candidate is ready to deploy, dispatch that exact branch/revision and inspect the lockfile gate, successful build, focused tests, warm rebuild and binary artifact. Do not skip the workflow or give the human an installation command for an unvalidated candidate. If the lock is stale, commit the generated repair and validate the corrected revision first.
- Reuse the established upgrade script and build cache. After installation, use the actual Q JITK MCP to verify native capabilities and retrieve/resolve original evidence from the intended knowledge database. Report incomplete validation or source admission explicitly; do not substitute a different provider.
