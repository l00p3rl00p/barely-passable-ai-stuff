"""Resonance methods from the KPs the search order found, as plain store queries. Scratch only.
Each call is timed alone, then the same calls are run together (parallel). Writes queries.log."""
import json, re, time, unicodedata
from concurrent.futures import ThreadPoolExecutor
from lib import *
LOG = open(M / "queries.log", "w")
def log(*a): LOG.write(" ".join(str(x) for x in a) + "\n"); LOG.flush()
l = Ladybug(str(M / "db/documents.lbdb"))
g = None
try:
    g = Graph()
    def lq(q, tool="read"):
        t = time.perf_counter(); r = post(l.url, tool, {"query": q}); ms = (time.perf_counter() - t) * 1000
        text = r["content"][0]["text"]
        return (not r["isError"]), [x.split("|") for x in text.split("\n")[1:] if x], text, ms
    def gq(query, params=None):
        a = dict(AT, query=query)
        if params: a["params"] = params
        t = time.perf_counter(); r = g.mcp("query", a); ms = (time.perf_counter() - t) * 1000
        return ("rows" in r), r.get("rows"), json.dumps(r), ms
    for q in ("LOAD EXTENSION fts", "LOAD EXTENSION vector"): lq(q, "maintain")

    log("## inputs")
    for q in ("CALL show_tables() RETURN *", "MATCH (n:JItem) RETURN count(*), count(n.lexical), count(n.semanticVec), count(n.ngramVec), count(n.vec)",
              "MATCH (u:JUse) RETURN count(u)", "MATCH ()-[e:JEdge]->() RETURN count(e)"):
        ok, rows, text, ms = lq(q); log("ladybug:", q, "->", text.replace("\n", " ; "))
    # text used by each store, same ids
    lb, last_id = {}, ""   # paged: the read tool cuts its output at 50000 characters
    while True:
        t = lq(f"MATCH (n:JItem) WHERE n.id > '{last_id}' RETURN n.id, n.lexical ORDER BY n.id LIMIT 8")[2]
        assert "Output truncated" not in t
        page = re.split(r"\n(?=ukc:v1:)", t)[1:]
        if not page: break
        for chunk in page:
            last_id, _, x = chunk.partition("|"); lb[last_id] = x.rstrip("\n")
    assert len(lb) == 236, len(lb)
    og, last, have = {}, "", {"vector_lexical_hash_512": 0}
    while True:
        rows = g.q('query x($a: String) { match { $k: KnowledgeItem $k.id > $a } return { $k.id, $k.terms, $k.kind, $k.vector_lexical_hash_512_status } order { $k.id } limit 8 }', {"a": last})
        if not rows: break
        for r in rows:
            og[r["k.id"]] = (r.get("k.terms") or "", r["k.kind"]); have["vector_lexical_hash_512"] += r.get("k.vector_lexical_hash_512_status") == "known"
        last = rows[-1]["k.id"]
    W = lambda t: set(re.findall(r"\w+", t.casefold()))
    body = [i for i in og if og[i][1] != "source"]
    same = sum(W(lb.get(i, "")) == W(og[i][0]) for i in body)
    log(f"inputs: same word set ladybug lexical vs omnigraph terms on {same} of {len(body)} non-source KPs; omnigraph vector_lexical_hash_512 known: {have}")
    print("same words", same, "of", len(body), have)

    for i in [i for i in body if W(lb.get(i, "")) != W(og[i][0])][:2]:
        print("LB:", repr(lb.get(i, "")[:200]), "\nOG terms:", repr(og[i][0][:200]))
    short = lambda i: f"{i[7:15]}:{og[i][1][:4]}"
    RX = "[\\\\p{L}\\\\p{N}_]+"
    words = lambda e: f"list_distinct(regexp_extract_all(lower({e}), '{RX}'))"
    grams = lambda t: f"list_distinct(list_transform(range(1, size({t}) - 2), i -> substring({t}, i, 3)))"
    FORMULA = {"overlap": "cast(x,'DOUBLE') / (CASE WHEN na < nb THEN na ELSE nb END)",
               "jaccard": "cast(x,'DOUBLE') / (na + nb - x)",
               "tversky a1 b1 (RC2 default)": "x / (x + 1.0*(na-x) + 1.0*(nb-x))",
               "tversky a1 b0": "x / (x + 1.0*(na-x) + 0.0*(nb-x))"}
    TAIL = "WITH n, size(a) AS na, size(b) AS nb, size(list_filter(a, w -> list_contains(b, w))) AS x WHERE na > 0 AND nb > 0 RETURN n.id, {f} AS s ORDER BY s DESC, n.id LIMIT 5"
    def lb_from_question(question, ids, f, toks=words):
        lit = "'" + question.lower().replace("'", " ") + "'"
        a = words(lit) if toks is words else grams(f"a0")
        head = f"MATCH (n:JItem) WHERE n.id IN {json.dumps(ids)} "
        if toks is words: return head + f"WITH n, {a} AS a, {words('n.lexical')} AS b " + TAIL.format(f=f)
        return head + f"WITH n, {lit} AS a0, lower(n.lexical) AS b0 WITH n, {grams('a0')} AS a, {grams('b0')} AS b " + TAIL.format(f=f)
    def lb_from_seed(seed, f, toks=words):
        head = f"MATCH (s:JItem {{id:'{seed}'}}), (n:JItem) WHERE n.id <> s.id "
        if toks is words: return head + f"WITH n, {words('s.lexical')} AS a, {words('n.lexical')} AS b " + TAIL.format(f=f)
        return head + f"WITH n, lower(s.lexical) AS a0, lower(n.lexical) AS b0 WITH n, {grams('a0')} AS a, {grams('b0')} AS b " + TAIL.format(f=f)

    out = {}
    for label in ("Q1", "Q2"):
        f = json.loads((M / f"found-{label}.json").read_text())
        seeds = f["omnigraph"]["first"][:3]; assert seeds == f["ladybug"]["first"][:3]
        found = sorted(set(f["omnigraph"]["found"]) | set(f["ladybug"]["found"]))
        q, v, exp = f["question"].rstrip("?"), f["vector"], f["expected"]
        log(f"\n## {label} seeds {[short(i) for i in seeds]} found-union {len(found)} (og {len(f['omnigraph']['found'])}, lb {len(f['ladybug']['found'])})")
        calls = {}  # (method, store) -> list of thunks
        for m, fm in FORMULA.items():
            calls[(f"{m}: question vs found", "ladybug")] = [("lb", lb_from_question(q, found, fm))]
            calls[(f"{m}: seed KP vs all", "ladybug")] = [("lb", lb_from_seed(s, fm)) for s in seeds]
        calls[("char-trigram jaccard: question vs found", "ladybug")] = [("lb", lb_from_question(q, found, FORMULA["jaccard"], grams))]
        calls[("char-trigram jaccard: seed KP vs all", "ladybug")] = [("lb", lb_from_seed(s, FORMULA["jaccard"], grams)) for s in seeds]
        calls[("cosine (one input of lucid_core): question vs found", "ladybug")] = [("lb", f"MATCH (n:JItem) WHERE n.id IN {json.dumps(found)} AND n.semanticVec IS NOT NULL RETURN n.id, array_cosine_similarity(n.semanticVec, CAST({v}, 'FLOAT[256]')) AS s ORDER BY s DESC, n.id LIMIT 5")]
        calls[("cosine (one input of lucid_core): question vs found", "omnigraph")] = [("og", 'query x($ids: [String], $v: Vector(256)) { match { $k: KnowledgeItem $k.id in $ids } return { $k.id } order { nearest($k.vector_model2vec_256, $v) } limit 5 }', {"ids": found, "v": v})]
        calls[("traversal 1-2 hops either direction (not spreading activation)", "ladybug")] = [("lb", f"MATCH (a:JItem {{id:'{s}'}})-[:JEdge*1..2]-(b:JItem) WHERE b.id <> a.id RETURN DISTINCT b.id ORDER BY b.id") for s in seeds]
        calls[("traversal 1-2 hops either direction (not spreading activation)", "omnigraph")] = [("og", 'query x($i: String) { match { $a: KnowledgeItem { id: $i } $a <relationship>{1,2} $b $b.id != $i } return distinct { $b.id } order { $b.id asc } }', {"i": s}) for s in seeds]
        def one(c):
            if c[0] == "lb": ok, rows, text, ms = lq(c[1]); return ok, [r[0] for r in rows] if ok else [], text, ms
            ok, rows, text, ms = gq(c[1], c[2]); return ok, [list(r.values())[0] for r in rows] if ok else [], text, ms
        for key, cs in calls.items():
            res = [one(c) for c in cs]
            log(f"\n### {label} | {key[0]} | {key[1]}")
            for c, r in zip(cs, res):
                log("query:", c[1].replace(json.dumps(found), "<found ids>").replace(str(v), "<question vector>"))
                log("result:", f"{r[3]:.0f} ms", [short(i) for i in r[1]] if r[0] else "ERROR " + r[2])
            ids = list(dict.fromkeys(i for r in res for i in r[1]))
            out[(label,) + key] = (all(r[0] for r in res), [r[1] for r in res], ids, sum(r[3] for r in res))
        flat = [c for cs in calls.values() for c in cs]
        t = time.perf_counter()
        with ThreadPoolExecutor(8) as pool: par = list(pool.map(one, flat))
        wall = (time.perf_counter() - t) * 1000
        alone = [x for k, x in out.items() if k[0] == label]
        print(f"\n## {label} expected {[short(i) for i in exp]} seeds {[short(i) for i in seeds]} found-union {len(found)}")
        print(f"parallel: {len(flat)} calls, {wall:.0f} ms wall; all ok {all(p[0] for p in par)}; same as alone {[p[1] for p in par] == [r for x in alone for r in x[1]]}")
        for key in calls:
            ok, lists, ids, ms = out[(label,) + key]
            print(f"{key[1][:2]} | {key[0]} | {'ok' if ok else 'ERR'} | {len(ids)} KPs {[short(i) for i in ids]} | expected in: {bool(set(ids) & set(exp))} | {ms:.0f} ms")
        entry = list(dict.fromkeys(i for k, x in out.items() if k[0] == label for i in x[2]))
        (M / f"handover-{label}.json").write_text(json.dumps({"question": f["question"], "one_entry_per_kp_collapsed_in_script": [{"id": i, "from": [f"{k[2]}:{k[1]}" for k, x in out.items() if k[0] == label and i in x[2]]} for i in entry]}, indent=1))
        print("one entry per KP (collapsed in script):", len(entry))
        # check only, outside the store: the same set formulas in Python over the same text
        qa = W(q)
        def jac(a, b): x = len(a & b); return x / (len(a) + len(b) - x) if a and b else -1
        mine = sorted([i for i in found if W(lb.get(i, ""))], key=lambda i: (-jac(qa, W(lb[i])), i))[:5]
        print("check (python, not a result): jaccard question vs found matches store:", mine == out[(label, "jaccard: question vs found", "ladybug")][2])
        print("  python", [short(i) for i in mine])

    log("\n## daily-bucket-v1 (SDF profile) on ladybug: needs recorded use")
    q = ("MATCH (u:JUse) WITH u.item AS item, u.cue AS cue, sum(pow(1.0 + date_diff('day', CAST(u.day,'DATE'), current_date()), -0.5)) AS m "
         "WITH item, cue, m, list_distinct(string_split(lower(cue), ' ')) AS c, ['operational','batching'] AS qw "
         "WITH item, m, cast(size(list_filter(qw, w -> list_contains(c, w))),'DOUBLE') / (sqrt(size(qw)) * sqrt(size(c))) AS s WHERE s > 0 RETURN item, max(ln(m) + ln(s)) AS a ORDER BY a DESC, item LIMIT 5")
    log("attempt 1 query:", q); log("attempt 1:", lq(q)[2].replace("\n", " ; "))
    q = q.replace("date_diff('day', CAST(u.day,'DATE'), current_date())", "(current_date() - CAST(u.day,'DATE'))")
    ok, rows, text, ms = lq(q); log("query:", q); log("result:", f"{ms:.0f} ms", text.replace("\n", " ; ")); print("\ndaily-bucket ladybug:", ok, len(rows), "rows", f"{ms:.0f} ms", "" if ok else text[:300])

    log("\n## omnigraph attempts for methods not expressed")
    T = {
      "overlap #1": 'query x($q: String) { match { $k: KnowledgeItem } return { $k.id, overlap($k.terms, $q) as s } order { s desc } limit 5 }',
      "overlap #2": 'query x($q: [String]) { match { $k: KnowledgeItem $k.terms contains $q } return { $k.id } limit 5 }',
      "jaccard #1": 'query x($q: String) { match { $k: KnowledgeItem } return { $k.id, jaccard($k.terms, $q) as s } order { s desc } limit 5 }',
      "jaccard #2": 'query x($q: [String]) { match { $k: KnowledgeItem } return { $k.id, size(split($k.terms, " ")) as s } limit 5 }',
      "tversky #1": 'query x($q: String) { match { $k: KnowledgeItem } return { $k.id, tversky($k.terms, $q, 1.0, 0.0) as s } order { s desc } limit 5 }',
      "tversky #2 (arithmetic)": 'query x() { match { $k: KnowledgeItem } return { $k.id, $k.enrichment_touches / 2 as s } limit 5 }',
      "ngram #1": 'query x($q: String) { match { $k: KnowledgeItem } return { $k.id } order { ngram($k.terms, $q) } limit 5 }',
      "ngram #2": 'query x($v: Vector(512)) { match { $k: KnowledgeItem } return { $k.id } order { nearest($k.vector_ngram_512, $v) } limit 5 }',
      "learned use #1": 'query x() { match { $u: JUse } return { $u.id } limit 5 }',
      "learned use #2": 'query x($c: String) { match { $k: KnowledgeItem } return { $k.id, $k.resonance } limit 5 }',
    }
    for name, q in T.items():
        p = {}
        if "$q: String" in q: p = {"q": "operational batching"}
        if "$q: [String]" in q: p = {"q": ["operational", "batching"]}
        if "$c: String" in q: p = {"c": "x"}
        if "Vector(512)" in q: p = {"v": [0.0] * 512}
        ok, rows, text, ms = gq(q, p)
        log(f"\n{name}\nquery: {q}\nresult: {ms:.0f} ms {'rows ' + str(len(rows)) if ok else 'ERROR ' + text}")
        print("og", name, "OK " + str(rows)[:200] if ok else text[:330])
finally:
    l.stop()
    if g: g.stop()
