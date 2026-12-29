# Release 3 methods on OmniGraph (work in progress, iss-r3-10)

Text only: no database, binary or token is in Git. Board: iss-r3-10-mvp on the OmniGraph `dev` graph, comments cmt-r3-10-m*.

## Server setup that ran (2026-12-29, Mac arm64)
- Release 3 Mac bundle of CI run 52460025972 (commit 0b30167c): `jitk-universal-extractor`, `xberg.toml`; models from the same folder (HF_HUB_OFFLINE=1).
- `omnigraph` / `omnigraph-server` from /opt/homebrew/bin; schema and policies from `knowledge-positions/research/omnigraph/`.
- `serve.py` applies a throwaway cluster, starts the server on a free port with a token it generates into its own folder,
  creates branch `release3-proof`, writes core/lifecycle.md and SDF/TOKEN-NOMICS..., then waits for a `stop` file.
- Result: lifecycle.md 121 positions / 12 vectors; TOKEN-NOMICS 115 / 4 vectors.

    env -i HOME=$M/home TMPDIR=$M/tmp PATH=/usr/bin:/bin:/usr/sbin:/sbin LANG=en_US.UTF-8 /usr/bin/python3 -u $M/serve.py > $M/serve.log 2>&1

`og.py` is the client: `from og import q; q("<GQ>", {params})` calls the server's MCP `query` tool.
Paths inside both files are this session's scratch paths (S, M); change them to yours.
