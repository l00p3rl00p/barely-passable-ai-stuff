"""Copy whole sources from live main (reads only) to slice/rows.jsonl, for the throwaway server."""
import json, re, pathlib
from og import q
M = pathlib.Path(__file__).resolve().parent
schema = (M / "wt/knowledge-positions/research/omnigraph/schema.pg").read_text()
block = schema[schema.index("node KnowledgeItem"):]; block = block[:block.index("\n}\n")]
props = [p for p in re.findall(r"^    (\w+): ", block, re.M) if not p.startswith(("vector_nomic", "vector_lexical", "embedding"))]
SOURCES = [("repo:quatrus", "jitk/EMITTER-VALIDATION.md"),
           ("export:jitk-omnigraph-source", "barely-passable-ai-stuff@b375496/knowledge-positions/SDF/examples/README.md")]
def read(query, params):
    try: return q(query, params)
    except AssertionError as e:
        assert "read budget" in str(e), e; return None
def nodes(a, ad):
    after, lim, out, dropped = "", 40, [], 0
    while True:
        def page(names, lim):
            ret = ", ".join(f"$k.{p} as {p}" for p in names)
            return read('query x($a: String, $ad: String, $l: String) { match { $k: KnowledgeItem { owner_namespace: $a, source_address: $ad, status: "stable" } $k.id > $l } return { %s } order { $k.id } limit %d }' % (ret, lim), {"a": a, "ad": ad, "l": after})
        rows = page(props, lim)
        if rows is None:
            if lim > 1: lim //= 2; continue
            rows = page([p for p in props if p != "native_json"], 1); dropped += 1
        if not rows: return out, dropped
        out += rows; after = rows[-1]["id"]; lim = min(lim * 2, 40)
with open(M / "slice/rows.jsonl", "w") as f:
    for a, ad in SOURCES:
        rows, dropped = nodes(a, ad)
        for r in rows: f.write(json.dumps({"type": "KnowledgeItem", "data": {k: v for k, v in r.items() if v is not None}}) + "\n")
        ids, edges = {r["id"] for r in rows}, []
        after = ""
        while True:
            page = q('query x($a: String, $ad: String, $l: String) { match { $k: KnowledgeItem { owner_namespace: $a, source_address: $ad, status: "stable" } $k.id > $l $k $e: relationship $b } return { $k.id as s, $b.id as t, $e.relation as relation, $e.evidence_key as evidence_key, $e.evidence as evidence, $e.qualification as qualification, $e.status as status, $e.origin as origin } order { $k.id, $b.id } limit 60 }', {"a": a, "ad": ad, "l": after})
            if not page: break
            edges += page; after = page[-1]["s"]
        for e in edges:
            if e["t"] in ids: f.write(json.dumps({"edge": "Relationship", "from": e.pop("s"), "to": e.pop("t"), "data": {k: v for k, v in e.items() if v is not None}}) + "\n")
        print(a, ad, "rows", len(rows), "edges", len(edges), "without native_json", dropped, "touch", {t: sum(r["enrichment_touches"] == t for r in rows) for t in (0, 1)})
