"""Search combinatrix on Ladybug: a written order of native calls, the same order as omnigraph/comb.py.
Run after mvp_ladybug.py (it made $M/run/mvp.lbdb and its indexes). Usage: comb_ladybug.py LADYBUG_MCP"""
import glob
import os
import pathlib
import shutil
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[2] / "ladybug/runtime/tests/ci"))
from lm import M, Server
from owner import Owner

QUESTION = "Which constituent mechanisms of receding horizon control over agent recursion are already demonstrated?"
EXPECT = "ukc:v1:6ffcf666e1c41fd688c6cdc2e967cb43b0b9a1bd1dded9fef66e3c9a50c1eb4b"  # the L1 paragraph

# The question becomes a vector with the existing writer, in its own throwaway database.
o = Owner(str(M / "bin/jitk-ladybug"), name="question")
(o.root / "question.md").write_text(QUESTION + "\n")
o.start()
try:
    print(str(o.call("scan_ladybug", {"scope": o.scope(), "sources": [str(o.root / "question.md")]}))[:200])
    import time
    for _ in range(30):
        time.sleep(2)
        if "'state': 'completed'" in str(o.call("status_ladybug", {"scope": o.scope(), "mode": "summary"})):
            break
finally:
    o.stop()
copy = str(M / "run/question-copy.lbdb")
for f in glob.glob(copy + "*"):
    os.remove(f)
shutil.copy(o.database, copy)


def rows(text):
    return [line.split("|") for line in text.split("\n")[1:] if line.startswith("ukc:")]


s = Server(sys.argv[1], copy, "question.log")
try:
    failed, text = s.call("read", "MATCH (n:JItem) WHERE n.kind = 'paragraph' AND n.semanticVec IS NOT NULL RETURN n.id, n.semanticVec LIMIT 1")
    assert not failed, text
    question_vector = rows(text)[0][1]
finally:
    s.stop()

found, groups, calls = {}, [], 0
s = Server(sys.argv[1], str(M / "run/mvp.lbdb"), "comb.log")


def note(method, query):
    global calls
    failed, text = s.call("read", query)
    assert not failed, (method, text)
    calls += 1
    ids = [r[0] for r in rows(text)]
    groups.append((method, ids))
    print(method, [i[7:19] for i in ids])
    for i in ids:
        found.setdefault(i, []).append(method)
    return ids


def near(vector, n):
    return f"CALL QUERY_VECTOR_INDEX('JItem','jv', {vector}, {n}) WITH node AS n, distance RETURN n.id, distance ORDER BY distance"


def words(n):
    return f"CALL QUERY_FTS_INDEX('JItem','jt','{QUESTION.rstrip('?')}') WITH node AS n, score RETURN n.id, score ORDER BY score DESC LIMIT {n}"


def vector_of(i):
    return s.call("read", f"MATCH (a:JItem {{id:'{i}'}}) RETURN a.semanticVec")[1].split("\n")[1]


try:
    for name in ("fts", "vector"):
        assert not s.call("maintain", f"LOAD EXTENSION {name}")[0], name
    done = []
    for r in (1, 2):  # round 2 is the repeat: wider, and around KPs not yet searched around
        area = note(f"vector-question-r{r}", near(question_vector, 5 * r))  # 1: get to the area
        for seed in [a for a in area if a not in done][:3]:  # 2: around those KPs
            done.append(seed)
            vector = vector_of(seed)
            if vector:
                note(f"vector-around-{seed[7:19]}", near(vector, 6))
        note(f"word-r{r}", words(5 * r))  # 3: word search last
    # collapse: one entry per KP with the methods that found it, listed under each method in that
    # method's own order; nothing dropped and no count of calls deciding the order
    for method, ids in groups:
        print(f"group {method}: expected place {ids.index(EXPECT) + 1 if EXPECT in ids else None} of {len(ids)}")
    print("calls", calls, "distinct KPs", len(found))
    for i, methods in found.items():
        print("  ", i[7:19], methods)
    print("expected found by", found.get(EXPECT))
finally:
    s.stop()
