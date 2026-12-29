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

## Exact calls that ran (GQ, through the MCP `query` tool, branch release3-proof)
Word search (PASSES, expected KP 1st for L1 and L2; 218 of 236 KPs have `terms`):

    query x($q: String) { match { $k: KnowledgeItem } return { $k.id, $k.kind, $k.start_byte, $k.heading } order { bm25($k.terms, $q) } limit 5 }

Vector (16 KPs have vectors, all kind `group`; V2 passes 3rd after self, V1 fails 10th after self):

    query x($v: Vector(256)) { match { $k: KnowledgeItem } return { $k.id, $k.kind } order { nearest($k.vector_model2vec_256, $v) } limit 6 }

Graph (FAILS R1/R2: paragraphs and groups hang directly under the source; no group/section -> paragraph edge):

    match { $s: KnowledgeItem { id: $i } $k: KnowledgeItem $k relationship{1,2} $s }      (and $s <relationship>{1,2} $k)

Structure by byte position (FAILS S1/S2: only 35 of 92 paragraphs have start_byte): see `after()` in m.py.

Run: `python3 run.py` (word, vector, graph, structure), `python3 g.py` (graph requery, 3 random others), `d.py` edges, `s.py` positions.

## Search combinatrix (`comb.py`, a written order of native calls)
Question vector: the existing universal extractor parses a one-line file onto branch `question`. Then, twice: nearest to the
question; nearest around 3 found KPs; bm25 last. Collapse by KP id, ordered by number of calls that found it; nothing dropped.
Native fusion also run: `order { rrf(nearest($k.vector_model2vec_256, $v), bm25($k.terms, $q)) }`.
Graph and structure are left out: they did not pass (iss-r3-10). `rescan.py`: rescan on a fresh branch, 236 KPs, 16 vectors.

## Structure by document order (PASSES on both storages; replaces the byte-position NO)
`ord_og.py`: paragraphs of the same source with `native_seq` greater than the heading's, ascending, limit 5.
Ladybug (`../ladybug/ord.py`): the same with `JEdge.ordinal` of the source's `contains` edges.
S1: expected 2nd; S2: expected 3rd, on both.
