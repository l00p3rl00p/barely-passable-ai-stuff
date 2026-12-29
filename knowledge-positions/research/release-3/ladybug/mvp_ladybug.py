"""The three ways on Ladybug, plain native queries through ladybug-mcp. Usage: mvp_ladybug.py BINARY"""
import os, glob, hashlib, json, shutil, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lm import Server, M
st = json.loads((M / "run/state.json").read_text())
db = str(M / "run/mvp.lbdb")
for f in glob.glob(db + "*"): __import__("os").remove(f)
for f in (st["db"], st["db"] + ".wal"):
    if glob.glob(f): shutil.copy(f, db + f[len(st["db"]):])
L1 = "ukc:v1:6ffcf666e1c41fd688c6cdc2e967cb43b0b9a1bd1dded9fef66e3c9a50c1eb4b"
L2 = "ukc:v1:8a07efe0db4a5ca23e73383474497b6c68da79f4af267fe16a579377e52fe6c0"
X = {"R1": L1, "R2": L2,
     "P1": "ukc:v1:11a9f1dccb262524dc2f2d978a90c5d639f60661f05788ef5f28d8c4c91ebbed",
     "P2": "ukc:v1:bcf8fa80809e85e8430e1d66d31b88a6068c7bf9388ecf081fca53d7c5880ec6"}
COLS = "n.kind, n.sourceKey, substring(n.version,1,19), n.startByte, n.endByte, n.spanHash, replace(substring(n.lexical,1,60), '\\n', ' ')"
s = Server(sys.argv[1], db, "mvp.log")
def run(tool, q, label):
    failed, text = s.call(tool, q)
    print(f"\n### {label} [{tool}] {q if len(q) < 700 else q[:250] + ' ... ' + q[-200:]}\n{'ERROR ' if failed else ''}{text}")
    return failed, text
def rows(text): return [l.split("|") for l in text.split("\n")[1:] if l.startswith("ukc:")]
try:
    for q in ["INSTALL fts", "LOAD EXTENSION fts", "INSTALL vector", "LOAD EXTENSION vector",
              "CALL CREATE_FTS_INDEX('JItem','jt',['lexical'])", "CALL CREATE_VECTOR_INDEX('JItem','jv','semanticVec', metric := 'cosine')"]:
        run("maintain", q, "setup")
    run("read", "MATCH (n:JItem) RETURN count(n) AS kps, sum(CASE WHEN size(coalesce(n.lexical,'')) > 0 THEN 1 ELSE 0 END) AS with_text, count(n.semanticVec) AS with_vector", "rows searched")
    run("read", "MATCH ()-[e:JEdge]->() RETURN count(e) AS edges", "rows searched")
    for label, words, want in (("L1", "receding horizon control", L1), ("L2", "operational batching transaction boundaries canonical identity", L2)):
        f, t = run("read", f"CALL QUERY_FTS_INDEX('JItem','jt','{words}') WITH node AS n, score RETURN n.id, score, {COLS} ORDER BY score DESC LIMIT 5", label)
        ids = [r[0] for r in rows(t)]
        print(label, "returned", len(ids), "expected at", ids.index(want) + 1 if want in ids else "NOT IN TOP 5")
    for label, seed, head in (("R1", L1, "## A bounded way"), ("R2", L2, "### Native write efficiency")):
        f, t = run("read", f"MATCH (a:JItem {{id:'{seed}'}})-[e:JEdge*1..2]-(n:JItem) WHERE n.id <> a.id WITH n, min(size(rels(e))) AS hops RETURN n.id, hops, {COLS} ORDER BY hops, n.id LIMIT 5", label)
        ids = [r[0] for r in rows(t)]
        run("read", f"MATCH (p:JItem)-[e:JEdge]->(a:JItem {{id:'{seed}'}}) RETURN p.id, p.kind, e.predicate, e.origin, p.lexical STARTS WITH '{head}' AS is_expected_section", label + " direct container")
        f, t = s.call("read", f"MATCH (n:JItem) WHERE n.lexical STARTS WITH '{head}' RETURN n.id, n.kind")
        heads = {r[0]: r[1] for r in rows(t)}
        print(label, "KPs that start with the expected heading:", heads, "in top 5 at", [i + 1 for i, x in enumerate(ids) if x in heads])
    for label, seed, want in (("P1", L1, X["P1"]), ("P2", L2, X["P2"])):
        f, t = s.call("read", f"MATCH (a:JItem {{id:'{seed}'}}) RETURN a.semanticVec")
        vector = t.split("\n")[1]
        print(f"\n### {label} seed vector [read] MATCH (a:JItem {{id:'{seed}'}}) RETURN a.semanticVec -> {len(vector.split(','))} numbers")
        f, t = run("read", f"CALL QUERY_VECTOR_INDEX('JItem','jv', {vector}, 6) WITH node AS n, distance RETURN n.id, distance, {COLS} ORDER BY distance", label)
        ids = [r[0] for r in rows(t) if r[0] != seed][:5]
        print(label, "returned after self", len(ids), "expected at", ids.index(want) + 1 if want in ids else "NOT IN TOP 5")
    f, t = s.call("read", "MATCH (n:JItem) WHERE n.startByte IS NOT NULL RETURN n.id, n.sourceKey, n.startByte, n.endByte, n.spanHash, n.version, n.kind ORDER BY n.sourceKey, n.startByte")
    spans = rows(t)
    ok = []
    for i_, key, a, b, h, ver, kind in spans:
        raw = (M / "docs" / key).read_bytes()
        assert ver == "sha256:" + hashlib.sha256(raw).hexdigest(), ("version differs", key)
        if hashlib.sha256(raw[int(a):int(b)]).hexdigest() == h: ok.append((i_, key, a, b, h, kind))
    print(f"\n### spans against original bytes: {len(spans)} KPs carry a byte span, {len(ok)} match the sha256 of those bytes; versions match both files")
    one = next(x for x in ok if x[5] == "paragraph")
    print("resolved:", one, "->", (M / "docs" / one[1]).read_bytes()[int(one[2]):int(one[3])][:200])
finally:
    s.stop()
    print("server exit", s.p.returncode)
