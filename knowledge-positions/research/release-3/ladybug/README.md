# Release 3 MVP, Ladybug: setup and calls (iss-r3-10-mvp, agent:r3-mvp)

State 2026-12-29: documents written and coverage listed (ran). `mvp_ladybug.py` (word search, vector index,
graph) has NOT run yet: it waits for a Mac ladybug-mcp built with 1ec4e334. Questions and expected KPs:
dev graph comments cmt-r3-10-02 and cmt-r3-10-03. No databases, binaries or tokens are kept here.

## Setup

    M=<new empty folder>; mkdir -p $M/{bin,bundle,home,tmp,logs,docs,run,models,art}
    # writer: artifact jitk-ladybug-macos-arm64 of run 52460025972 (needs Homebrew openssl@3) -> $M/bin/
    # models: minishlab/potion-base-8M revision bf8b056651a2c21b8d2565580b8569da283cab23 -> $M/models/potion
    cp knowledge-positions/core/lifecycle.md knowledge-positions/SDF/TOKEN-NOMICS-OF-AGENTIC-ORCHESTRATION.md $M/docs/
    CLEAN=(env -i M=$M HOME=$M/home TMPDIR=$M/tmp PATH=/usr/bin:/bin:/usr/sbin:/sbin LANG=en_US.UTF-8 \
      JITK_LADYBUG_BUFFER_MB=1500 JITK_LADYBUG_MODEL_PATH=$M/models/potion \
      JITK_LADYBUG_MODEL_DIGEST=e894d7bca4ea79148bc7294370eae5b1fee1e0deff4dad689c3e9729b41802b4 HF_HUB_OFFLINE=1)

## Run

    D=knowledge-positions/research/release-3/ladybug
    "${CLEAN[@]}" /usr/bin/python3 $D/write_ladybug.py                 # 236 KPs, 234 contains edges; writes $M/run/state.json
    gh run download 52468626300 -n ladybug-mcp-macos-arm64 -D $M/art   # binary with the Mac link fix
    chmod +x $M/art/ladybug-mcp
    "${CLEAN[@]}" /usr/bin/python3 $D/mvp_ladybug.py $M/art/ladybug-mcp

The last command copies the database, then sends these through ladybug-mcp (MCP `tools/call`, argument `query`):

- `maintain`: `INSTALL fts`, `LOAD EXTENSION fts`, `INSTALL vector`, `LOAD EXTENSION vector`,
  `CALL CREATE_FTS_INDEX('JItem','jt',['lexical'])`,
  `CALL CREATE_VECTOR_INDEX('JItem','jv','semanticVec', metric := 'cosine')`
- word search, `read`: `CALL QUERY_FTS_INDEX('JItem','jt','<words>') WITH node AS n, score RETURN ... ORDER BY score DESC LIMIT 5`
- vector, `read` twice: `MATCH (a:JItem {id:'<seed>'}) RETURN a.semanticVec`, then
  `CALL QUERY_VECTOR_INDEX('JItem','jv', <those 256 numbers>, 6) WITH node AS n, distance RETURN ... ORDER BY distance`

Schema of this database: nodes `JItem` (text in `lexical`, vector in `semanticVec`, `searchable` is NULL on
all 236), edges `JEdge`. Paragraphs whose parser text differs from the file have no byte span.
