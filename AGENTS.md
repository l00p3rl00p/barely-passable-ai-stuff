## Code tools: USE them, proactively

This applies to Claude and any other agent, in every repo. Do not wait to be asked. Having a tool installed is not the same as using it.

- **Before, during writing, or modifying code or scripts:** USE ast-grep or `ast` to find code by structure, tree-sitter for syntax trees, networkx for dependency or structure questions, and LSP (pyright, vtsls, rust-analyzer, or any other language server available) for definitions, references, types and diagnostics.
- **Match the tool to the language.** Do not default to Python tools, and do not skip files because a tool does not cover them. Cover every file type the task touches (`.rs`, `.ts`, `.py`, `.sh`, `.md`, etc.). For example: Rust gets ripgrep, ast-grep or `syn`, and rust-analyzer; TypeScript gets ast-grep, vtsls and `tsc`; Python gets `ast`, pyright, `ruff` and `ty`; shell gets tree-sitter-bash and `shellcheck`; Markdown gets ripgrep and tree-sitter, and is read and checked like code.
- **After every code change:** RUN the matching check before reporting the work: Python `ruff` and `ty`, TypeScript `tsc`, Rust `cargo clippy`, shell `shellcheck`.
- **If a tool that fits the task is missing or fails:** say so. Do not skip it silently.

## JITK research and specification editing

Before editing the JITK research manuscripts or SDF, read and apply the owner-approved [standing editorial standard](knowledge-positions/research/README.md#standing-editorial-standard--qualify-evidence-not-established-knowledge-2027-01-02), including its five screening criteria, permanent lesson, actual deleted examples, rain test, and sequencing/authorial-voice rules. Preserve the locked canonical manuscripts and SDF; this guidance is not authorization to modify them. Compare proposed manuscript revisions directly against the authoritative original.
