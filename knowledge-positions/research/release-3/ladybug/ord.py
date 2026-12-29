from lb import server
s = server()
def p(n, q):
    err, t = s.call("read", q); print("==", n, "ERR" if err else "", t[:900])
try:
    p("filled", "MATCH (a:JItem)-[e:JEdge]->(k:JItem) RETURN count(e), count(e.ordinal)")
    p("kinds with vector", "MATCH (k:JItem) RETURN k.kind, count(k), count(k.semanticVec) ORDER BY k.kind")
    for n,h,i in (("S1",2990,"ukc:v1:8a07"),("S2",7705,"ukc:v1:6ffc")):
        base = "MATCH (h:JItem {kind:'heading'}) WHERE h.startByte=%d MATCH (src:JItem {kind:'source'})-[e1:JEdge]->(sec:JItem {kind:'section'})-[:JEdge]->(h) " % h
        p(n+" heading section ordinal", base + "RETURN e1.ordinal, substring(src.id,8,12)")
        p(n+" target ordinal", "MATCH (:JItem {kind:'source'})-[e:JEdge]->(k:JItem) WHERE k.id STARTS WITH '%s' RETURN e.ordinal" % i)
        p(n+" paragraphs after", base + "MATCH (src)-[e:JEdge]->(k:JItem {kind:'paragraph'}) WHERE e.ordinal > e1.ordinal RETURN substring(k.id,8,12), e.ordinal ORDER BY e.ordinal LIMIT 5")
        p(n+" sections before target", "MATCH (src:JItem {kind:'source'})-[e:JEdge]->(k:JItem) WHERE k.id STARTS WITH '%s' MATCH (src)-[e1:JEdge]->(sec:JItem {kind:'section'}) WHERE e1.ordinal < e.ordinal RETURN substring(sec.id,8,12), e1.ordinal ORDER BY e1.ordinal DESC LIMIT 5" % i)
finally:
    s.stop()
