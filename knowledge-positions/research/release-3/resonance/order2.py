"""Piece 1: the owner's order, the same on both throwaway stores: vector for the question; from those KPs
graph along recorded edges, structure (document order), n-gram/fuzzy where the store has it; word search
last and only within the KPs found; one entry per KP. Scratch only."""
import json, sys
from concurrent.futures import ThreadPoolExecutor
from lib import *
QUESTIONS = (("Q1", "Which constituent mechanisms of receding horizon control over agent recursion are already demonstrated?", "The constituent mechanisms are already demonstrated"),
             ("Q2", "operational batching transaction boundaries canonical identity", "Operational batching selects"))
state = json.loads((M / "../r3cmp/state.json").read_text()); root = state["root"]
l = Ladybug(str(M / "db/documents.lbdb"))
def lrows(q, tool="read"):
    r = post(l.url, tool, {"query": q}); assert not r["isError"], (q[:200], r["content"][0]["text"][:400])
    return [x.split("|") for x in r["content"][0]["text"].split("\n")[1:] if x.startswith("ukc:")], r["content"][0]["text"]
def ids_(q): return [x[0] for x in lrows(q)[0]]
for q in ("LOAD EXTENSION fts", "LOAD EXTENSION vector"): lrows(q, "maintain")
have = lrows("CALL show_indexes() RETURN *")[1]
if "|jv|" not in have: lrows("CALL CREATE_VECTOR_INDEX('JItem','jv','semanticVec', metric := 'cosine')", "maintain")
if "|jt|" not in have: lrows("CALL CREATE_FTS_INDEX('JItem','jt',['lexical'])", "maintain")
keys = [x.split("|")[0] for x in lrows("MATCH (n:JItem) WHERE n.kind='source' RETURN n.sourceKey")[1].split("\n")[1:] if x]
g = Graph(create=True)
try:
    g.mcp("branches_create", {"graph": "knowledge", "name": AT["branch"]})
    for k in keys: write(g, k, root, "documents")
    kps = g.all("$k.kind, $k.native_seq, $k.source_id")
    by = {k["k.id"]: k for k in kps}
    lb_ids = ids_("MATCH (n:JItem) RETURN n.id LIMIT 1000")
    print(f"KPs ladybug {len(lb_ids)} omnigraph {len(by)} same ids {len(set(lb_ids) & set(by))}")
    text, last = {}, ""
    while True:
        r = g.q('query x($a: String) { match { $k: KnowledgeItem $k.id > $a $k.kind != "source" } return { $k.id, $k.values_json } order { $k.id } limit 8 }', {"a": last})
        if not r: break
        for v in r: text[v["k.id"]] = json.loads(v.get("k.values_json") or "{}").get("text", "")
        last = r[-1]["k.id"]
    g.mcp("branches_create", {"graph": "knowledge", "name": "question"})
    for label, question, start in QUESTIONS:
        expected = sorted(i for i in text if text[i].lstrip("#*->_ ").startswith(start))
        (M / f"tmp/{label}.md").write_text(question + "\n")
        at = dict(AT, branch="question")
        write(g, f"{label}.md", M / "tmp", "documents", at)
        r = g.mcp("query", dict(at, query='query x($s: String) { match { $k: KnowledgeItem { source_id: $s, kind: "group" } } return { $k.vector_model2vec_256 } limit 1 }', params={"s": f"{label}.md"}))
        vector = r["rows"][0]["k.vector_model2vec_256"]; assert len(vector) == 256
        words = question.rstrip("?")
        def place(ids): return next((n + 1 for n, i in enumerate(ids) if i in expected), None)
        def short(ids): return [f"{i[7:15]}:{by[i]['k.kind']}" for i in ids]
        print(f"\n## {label}: {question}\nexpected {short(expected)}")
        # OmniGraph
        def og_vector(): return [x["k.id"] for x in g.q('query x($v: Vector(256)) { match { $k: KnowledgeItem } return { $k.id } order { nearest($k.vector_model2vec_256, $v) } limit 5 }', {"v": vector})]
        def og_graph(i):
            return [x["b.id"] for p in ("$a relationship $b", "$b relationship $a") for x in g.q('query x($i: String) { match { $a: KnowledgeItem { id: $i } %s } return { $b.id } }' % p, {"i": i})]
        def og_struct(i):
            k = by[i]
            return [x["k.id"] for x in g.q('query x($s: String, $a: I64, $b: I64) { match { $k: KnowledgeItem { source_id: $s } $k.native_seq >= $a $k.native_seq <= $b } return { $k.id, $k.native_seq } order { $k.native_seq asc } limit 6 }',
                    {"s": k["k.source_id"], "a": k["k.native_seq"] - 2, "b": k["k.native_seq"] + 2}) if x["k.id"] != i]
        def seed_words(i):
            t = g.q('query x($i: String) { match { $k: KnowledgeItem { id: $i } } return { $k.terms } }', {"i": i})[0].get("k.terms") or ""
            return sorted({w for w in t.lower().split() if len(w) > 4})[:60]
        def og_fuzzy(i):
            q = " ".join(seed_words(i))
            allm = g.q('query x($q: String) { match { $k: KnowledgeItem fuzzy($k.terms, $q, 2) } return { $k.id } limit 1000 }', {"q": q})
            ids = [x["k.id"] for x in allm if x["k.id"] != i]
            return ids[:5], len(ids)
        def og_word(found): return [x["k.id"] for x in g.q('query x($ids: [String], $q: String) { match { $k: KnowledgeItem $k.id in $ids } return { $k.id } order { bm25($k.terms, $q) } limit 5 }', {"ids": found, "q": words})]
        # Ladybug
        def lb_vector(): return ids_(f"CALL QUERY_VECTOR_INDEX('JItem','jv', {vector}, 5) WITH node AS n, distance RETURN n.id, distance ORDER BY distance")
        def lb_graph(i): return ids_(f"MATCH (a:JItem {{id:'{i}'}})-[e:JEdge]->(b:JItem) RETURN b.id") + ids_(f"MATCH (b:JItem)-[e:JEdge]->(a:JItem {{id:'{i}'}}) RETURN b.id")
        def lb_struct(i):
            row = lrows(f"MATCH (p:JItem)-[a:JEdge]->(k:JItem {{id:'{i}'}}) RETURN k.id, k.sourceKey, a.ordinal")[0]
            if not row: return []
            _, key, seq = row[0]
            return ids_(f"MATCH (p:JItem)-[b:JEdge]->(n:JItem) WHERE n.sourceKey = '{key}' AND b.ordinal >= {int(seq) - 2} AND b.ordinal <= {int(seq) + 2} AND n.id <> '{i}' RETURN n.id, b.ordinal ORDER BY b.ordinal LIMIT 5")
        def lb_fuzzy(i):
            m = f"MATCH (n:JItem) WHERE n.id <> '{i}' UNWIND string_split(lower(n.lexical), ' ') AS w WITH n, w WHERE size(w) > 4 AND size(list_filter({json.dumps(seed_words(i))}, q -> levenshtein(q, w) <= 2)) > 0"
            total = lrows(m + " RETURN count(DISTINCT n.id)")[1].split("\n")[1]
            return ids_(m + " RETURN n.id, count(DISTINCT w) AS m ORDER BY m DESC, n.id LIMIT 5"), int(total)
        def lb_word(found):
            return ids_(f"CALL QUERY_FTS_INDEX('JItem','jt','{words}') WITH node AS n, score WHERE n.id IN {json.dumps(found)} RETURN n.id, score ORDER BY score DESC LIMIT 5")
        out = {}
        for store, vec, graph, struct, fuzz, word in (("omnigraph", og_vector, og_graph, og_struct, og_fuzzy, og_word), ("ladybug", lb_vector, lb_graph, lb_struct, lb_fuzzy, lb_word)):
            first = vec()
            with ThreadPoolExecutor(6) as pool:
                gr = list(pool.map(graph, first[:3])); st = list(pool.map(struct, first[:3]))
            fz = [fuzz(i) for i in first[:3]]
            found = list(dict.fromkeys(first + [x for r in gr for x in r] + [x for r in st for x in r] + [x for r, _ in fz for x in r]))
            w = word(found)
            out[store] = (first, gr, st, found, w)
            print(f"[{store}]\n  vector place {place(first)} of {len(first)} {short(first)}")
            for n in range(3):
                print(f"  graph hit{n+1}: {len(gr[n])} connected {short(gr[n])[:8]} (expected among: {bool(set(gr[n]) & set(expected))})")
                print(f"  structure hit{n+1}: {len(st[n])} place {place(st[n])}")
            for n, (r, total) in enumerate(fz): print(f"  fuzzy from hit{n+1}: {total} match, took {len(r)}; expected among taken: {bool(set(r) & set(expected))}")
            print(f"  word within {len(found)} found: place {place(w)} of {len(w)} {short(w)}")
            print(f"  one entry per KP: {len(found)}; expected among them: {bool(set(found) & set(expected))}")
        a, b = out["omnigraph"], out["ladybug"]
        (M / f"found-{label}.json").write_text(json.dumps({"question": question, "expected": expected, "vector": vector, **{k: {"first": v[0], "found": v[3]} for k, v in out.items()}}))
        print("same vector hits", a[0] == b[0], "| same graph sets", [set(x) == set(y) for x, y in zip(a[1], b[1])], "| same structure sets", [set(x) == set(y) for x, y in zip(a[2], b[2])], "| found only og/lb", len(set(a[3]) - set(b[3])), len(set(b[3]) - set(a[3])))
    for q in ("RETURN levenshtein('batching','batchin') AS d", "MATCH (n:JItem) RETURN count(n.ngramVec)"):
        print(q, "->", lrows(q)[1].replace("\n", " "))
finally:
    g.stop(); l.stop()
