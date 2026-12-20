# Universal Access (Rust)
Independent provider access. No MCP, parser, emitter or database dependency.
Apache OpenDAL provides the native provider operators; callers may use their
capabilities directly. GitHub revision-pinned discovery and read use the
official GitHub API via the existing owner-authenticated `gh` CLI, with the
same public API when CLI authentication is unavailable. Permission or rate
limit errors are not silently retried as anonymous access. Private GitHub
access requires explicit owner authorization by the caller; the CLI probe
is public-only.

## Independent tests
Run from this directory:
```sh
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
cargo build --locked
RUST_LOG=jitk_access=debug target/debug/jitk-access list https://github.com/l00p3rl00p/barely-passable-ai-stuff
```
Use `read` with a revision-pinned file URL returned by list; the result reports
byte length and SHA-256, not source contents. The Git blob hash is also verified.
`list file:///absolute/folder`, `list dropbox:///folder`, and
`list gdrive:///folder` use OpenDAL recursive listing; `read` accepts file paths.
Dropbox uses the existing owner-only account-scoped grant at
`$JITK_HOME/dropbox-read.json` (default `~/jitk/jit-ladybug/dropbox-read.json`).
Google Drive uses OpenDAL's existing ADC or configured OAuth access/refresh
credentials and requests a read-only scope. Browser login alone does not
establish API authorization. Neither provider's live traversal is certified yet.
Google Drive path listings are not a substitute for stable Drive file identifiers
when duplicate names or native Google Docs are involved.
Logs go to stderr, never the source byte output. Use `RUST_LOG=off` to disable.

## Observed, 2026-12-19
Linux Rust 1.100.1: standalone tests and Clippy passed. The actual GitHub default
branch snapshot ef17c5aad9203b4a638f0298bc2394f7d9c42a37 returned 548 regular
files and one explicitly omitted symlink. Reading the original nested
`knowledge-positions/research/paper.md` yielded 96,536 bytes and SHA-256
`a572a454d56ea697d013bddd8d4acefebe70aa7e37a9e8a2f2828c4ca535635b`.
This environment used public GitHub API access because its local gh login is
not configured; this does not certify the Mac's keychain or the full scan.
