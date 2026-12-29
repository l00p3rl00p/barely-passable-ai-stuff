import random
from lb import server
s = server()
def p(n, q):
    err, t = s.call("read", q); print("==", n, "ERR" if err else "", q, "\n", t[:1200])
L1="ukc:v1:6ffcf666e1c41fd688c6cdc2e967cb43b0b9a1bd1dded9fef66e3c9a50c1eb4b"
L2="ukc:v1:8a07efe0db4a5ca23e73383474497b6c68da79f4af267fe16a579377e52fe6c0"
R="RETURN DISTINCT substring(k.id,8,12), k.kind, k.startByte LIMIT 6"
try:
    for n,i in (("R1",L1),("R2",L2)):
        p(n+" up", "MATCH (k:JItem)-[:JEdge*1..2]->(x:JItem {id:'%s'}) %s" % (i,R))
        p(n+" und", "MATCH (x:JItem {id:'%s'})-[:JEdge*1..2]-(k:JItem) WHERE k.id <> x.id %s" % (i,R))
    Q={"all_shortest":"MATCH (x:JItem {id:'%s'})-[e:JEdge* ALL SHORTEST 1..2]-(k:JItem) WHERE k.id <> x.id RETURN substring(k.id,8,12), k.kind, length(e) LIMIT 5" % L1,
       "degree":"MATCH (k:JItem)-[:JEdge]-(o:JItem) RETURN substring(k.id,8,12), k.kind, count(o) AS n ORDER BY n DESC LIMIT 5",
       "leaves":"MATCH (k:JItem) WHERE NOT EXISTS { MATCH (k)-[:JEdge]->(:JItem) } RETURN substring(k.id,8,12), k.kind ORDER BY k.id LIMIT 5",
       "exact2":"MATCH (a:JItem)-[:JEdge*2..2]->(k:JItem) RETURN substring(a.id,8,12), substring(k.id,8,12), k.kind LIMIT 5",
       "weighted_by_kind":"MATCH (a:JItem)-[:JEdge]->(k:JItem) RETURN a.kind, k.kind, count(*) AS n ORDER BY n DESC LIMIT 5"}
    pick=random.sample(sorted(Q),3); print("picked",pick)
    for n in pick: p(n,Q[n])
    for n,h in (("S1",2990),("S2",7705)):
        key = "(SELECT)"
        src = "lifecycle" if h==2990 else "TOKEN"
        p(n, "MATCH (h:JItem {kind:'heading'}) WHERE h.startByte = %d MATCH (k:JItem {kind:'paragraph', sourceKey: h.sourceKey}) WHERE k.startByte > h.startByte RETURN substring(k.id,8,12), k.startByte ORDER BY k.startByte LIMIT 5" % h)
finally:
    s.stop()
