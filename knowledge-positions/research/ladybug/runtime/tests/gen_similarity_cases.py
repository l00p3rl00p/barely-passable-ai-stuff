# Reference values from the installed Python runtime: difflib ratio, retrieval.similarity
# (fuzzy summed in sorted term order to remove hash-order dependence), StaticSemantic encode.
import json, random, sys, math
from difflib import SequenceMatcher
sys.path.insert(0, sys.argv[1])
import retrieval
from retrieval import terms, similarity
random.seed(7)
alpha = list("abcde") + list("éßǅİﬁΣσς日本語ア") + ["\U0001d518", "_", "1", "٣"]
words = ["temporal","temporary","retrieval","retrieve","knowledge","knolwedge","agents","agent","chaos","monkey",
         "straße","strasse","İstanbul","istanbul","ﬁle","file","日本語","日本","x²","½","café","cafe","naïve","naive","","a","aa","abcabcabc","abcbca"]
ratio = []
for a in words:
    for b in words: ratio.append([a, b, SequenceMatcher(None, a, b, autojunk=False).ratio()])
for _ in range(300):
    a = "".join(random.choice(alpha) for _ in range(random.randint(0, 14)))
    b = "".join(random.choice(alpha) for _ in range(random.randint(0, 14)))
    ratio.append([a, b, SequenceMatcher(None, a, b, autojunk=False).ratio()])
def fuzzy_sorted(q, c):
    q = terms(q); c = terms(c)
    if not q or not c: return 0.0
    return sum(max(SequenceMatcher(None, a, b, autojunk=False).ratio() for b in c) for a in sorted(q)) / len(q)
queries = ["handr knolwedge","temporal retrieval","Chaos Monkey agents","Straße İstanbul ﬁle","日本語 テキスト","x² ½ café","", "agents agents agents"]
cands = ["temporal retrieval knowledge graph agents","chaos monkey agent temporary","strasse istanbul file cafe naive","日本 語 テキスト x2","","remote/abc/README.md readme","agents"]
sim = []; maxdev = 0.0
for q in queries:
    for c in cands:
        sim.append([q, c, "token_overlap", similarity(q, c, "token_overlap")])
        fs = fuzzy_sorted(q, c); sim.append([q, c, "fuzzy", fs])
        maxdev = max(maxdev, abs(fs - similarity(q, c, "fuzzy")))
sem = []
from proximity_candidates import StaticSemantic
m = StaticSemantic(sys.argv[2], sys.argv[3])
for q in ["chaos monkey agents", "Get and Resolve are different operations", "日本語のテキスト", "temporal retrieval", "zzzqqq"]:
    p = m.encode([q])[0]
    sem.append({"query": q, "space": m.space, "vector": p["vector"]})
json.dump({"ratio": ratio, "similarity": sim, "semantic": sem, "fuzzy_set_order_max_abs_deviation": maxdev}, open(sys.argv[4], "w"), ensure_ascii=False)
print(len(ratio), len(sim), len(sem), "fuzzy set-order deviation", maxdev)
