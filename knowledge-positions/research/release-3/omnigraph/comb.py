# Search combinatrix on OmniGraph as a written order of native calls. Expected KP fixed below, before any run.
# Question -> vector with the existing universal extractor (it parses a one-line file onto its own branch).
import json, pathlib, subprocess
from m import *
from og import W
M = W.parent; S = M.parent / "r3-mac"
QUESTION = "Which constituent mechanisms of receding horizon control over agent recursion are already demonstrated?"
EXPECT = "3974783700e8"   # the L1 paragraph
F = M / "question.md"; F.write_text(QUESTION + "\n")
at = {"graph": "knowledge", "branch": "question"}
print(json.dumps(mcp("branches_create", {"graph": "knowledge", "name": "question"}))[:120])
lst = W / "storages-q.json"
lst.write_text(json.dumps({"mcpServers": {"omnigraph": {"url": json.loads((W/"state.json").read_text())["url"], "tokenFile": str(W/"token"), "timeout": 120000, "write": {"records": "KnowledgeItem", "arguments": at, "requestBytes": 65536}}}}))
e = {"HOME": str(M/"home"), "TMPDIR": str(M/"tmp"), "PATH": "/usr/bin:/bin", "LANG": "en_US.UTF-8", "JITK_STORAGE": "omnigraph", "JITK_STORAGES": str(lst),
     "JITK_AUTHORITY": "question", "JITK_PARSER": "xberg-1.1.0", "JITK_PARSER_CONFIG": str(S/"bundle/xberg.toml"), "JITK_OKF_FRONTMATTER": "type: Document",
     "JITK_VECTOR_SPACE": "ladybug-model2vec-0.11.0-e894d7bca4ea79148bc7294370eae5b1fee1e0deff4dad689c3e9729b41802b4",
     "HF_HUB_CACHE": str(S/"models/huggingface"), "HF_HUB_OFFLINE": "1"}
r = subprocess.run([str(S/"bundle/jitk-universal-extractor"), str(F)], env=e, capture_output=True, text=True, cwd=M)
print(r.stdout.strip()[-200:], r.stderr[-300:])
v = mcp("query", {**at, "query": 'query x($s: String) { match { $k: KnowledgeItem { source_id: $s } $k.vector_model2vec_256 is not null } return { $k.vector_model2vec_256 } limit 1 }', "params": {"s": str(F)}})["rows"][0]["k.vector_model2vec_256"]
R = "return { $k.id, $k.kind }"
found = {}
def note(method, r):
    l = [x["k.id"][7:19] for x in r["rows"]]; print(method, l)
    for i in l: found.setdefault(i, []).append(method)
    return l
def near(vector, n): return q('query x($v: Vector(256)) { match { $k: KnowledgeItem } '+R+' order { nearest($k.vector_model2vec_256, $v) } limit %d }' % n, {"v": vector})
def words(n): return q('query x($q: String) { match { $k: KnowledgeItem } '+R+' order { bm25($k.terms, $q) } limit %d }' % n, {"q": QUESTION})
def vector_of(i): return q('query x($i: String) { match { $k: KnowledgeItem { id: $i } } return { $k.vector_model2vec_256 } }', {"i": full(i)})["rows"][0]["k.vector_model2vec_256"]
done = []
for rnd in (1, 2):   # round 2 is the repeat: wider, and around KPs not yet searched around
    area = note("vector-question-r%d" % rnd, near(v, 5 * rnd))                                   # 1: get to the area
    for s in [a for a in area if a not in done][:3]:                                            # 2: around those KPs
        done.append(s); note("vector-around-%s" % s, near(vector_of(s), 6))
    note("bm25-r%d" % rnd, words(5 * rnd))                                                      # 3: lexical last
order = sorted(found, key=lambda i: -len(found[i]))   # collapse: one entry per KP, nothing dropped
print("distinct KPs", len(order), "first five", order[:5], "expected place", order.index(EXPECT)+1 if EXPECT in order else None, found.get(EXPECT))
n = note("native-rrf", q('query x($v: Vector(256), $q: String) { match { $k: KnowledgeItem } '+R+' order { rrf(nearest($k.vector_model2vec_256, $v), bm25($k.terms, $q)) } limit 10 }', {"v": v, "q": QUESTION}))
print("rrf expected place", n.index(EXPECT)+1 if EXPECT in n else None)
