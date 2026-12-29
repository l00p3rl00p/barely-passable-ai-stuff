"""One search order, sent as native calls through ladybug-mcp: vectors; from those KPs n-gram and graph
position neighbours; word search last; one entry per KP. Run after mvp_ladybug.py and comb_ladybug.py
(they leave mvp.lbdb with its indexes and question-copy.lbdb). Usage: search_order.py LADYBUG_MCP"""
import glob
import os
import pathlib
import shutil
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[2] / "ladybug/runtime/tests/ci"))
from lm import M, Server
from owner import Owner

PREFIX = "ukc:v1:"
QUESTIONS = (
    ("Q1", "Which constituent mechanisms of receding horizon control over agent recursion are already demonstrated?", "6ffcf666e1c4"),
    ("Q2", "operational batching transaction boundaries canonical identity", "8a07efe0db4a"),
)


def rows(text):
    return [line.split("|") for line in text.split("\n")[1:] if line.startswith(PREFIX)]


for label, question, expect in QUESTIONS:
    # the question gets its two vectors from the existing writer, in its own throwaway database
    o = Owner(str(M / "bin/jitk-ladybug"), name="q" + label.lower())
    (o.root / "q.md").write_text(question + "\n")
    o.start()
    try:
        o.call("scan_ladybug", {"scope": o.scope(), "sources": [str(o.root / "q.md")]})
        import time
        time.sleep(8)
    finally:
        o.stop()
    copy = str(M / f"run/{label}.lbdb")
    for f in glob.glob(copy + "*"):
        os.remove(f)
    shutil.copy(o.database, copy)
    s = Server(sys.argv[1], copy, "order.log")
    try:
        _, text = s.call("read", "MATCH (n:JItem) WHERE n.kind='paragraph' RETURN n.id, n.semanticVec, n.ngramVec LIMIT 1")
        _, semantic, ngram = rows(text)[0]
    finally:
        s.stop()

    s = Server(sys.argv[1], str(M / "run/mvp.lbdb"), "order.log")
    found, groups = {}, []

    def call(tool, query):
        failed, text = s.call(tool, query)
        assert not failed, (query[:120], text)
        return text

    def note(method, query):
        ids = [r[0][7:19] for r in rows(call("read", query))]
        groups.append((method, ids))
        for i in ids:
            found.setdefault(i, []).append(method)
        return [r for r in ids]

    def index(name, vector, n=5):
        return f"CALL QUERY_VECTOR_INDEX('JItem','{name}', {vector}, {n}) WITH node AS n, distance RETURN n.id, distance ORDER BY distance"

    try:
        call("maintain", "LOAD EXTENSION fts")
        call("maintain", "LOAD EXTENSION vector")
        if label == "Q1":
            call("maintain", "CALL CREATE_VECTOR_INDEX('JItem','jn','ngramVec', metric := 'cosine')")
        first = note("vector", index("jv", semantic))  # 1: vectors pick the KPs
        note("ngram", index("jn", ngram))              # 2: n-gram with the question
        for short in first[:3]:                        # 2: graph neighbours of those KPs, by edge position
            note(f"neighbours-{short}", "MATCH (p:JItem)-[a:JEdge]->(k:JItem) WHERE k.id STARTS WITH "
                 f"'{PREFIX}{short}' MATCH (p)-[b:JEdge]->(n:JItem) WHERE b.ordinal >= a.ordinal - 2 AND "
                 "b.ordinal <= a.ordinal + 2 AND n.id <> k.id RETURN n.id, b.ordinal ORDER BY b.ordinal LIMIT 5")
        words = question.rstrip("?")                   # 3: word search last
        note("word", f"CALL QUERY_FTS_INDEX('JItem','jt','{words}') WITH node AS n, score RETURN n.id, score ORDER BY score DESC LIMIT 5")
        print(f"\n{label}: {question}\nexpected {expect}")
        for method, ids in groups:
            print(f"  {method}: {ids} expected at {ids.index(expect) + 1 if expect in ids else None}")
        print(f"  one entry per KP: {len(found)}; expected found by {found.get(expect)}")
    finally:
        s.stop()
