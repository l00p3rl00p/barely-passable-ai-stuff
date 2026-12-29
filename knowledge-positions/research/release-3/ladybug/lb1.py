from lb import server
s = server()
def p(n, q):
    err, t = s.call("read", q); print(n, "ERR" if err else "", t[:900])
try:
    p("counts", "MATCH (n:JItem) RETURN count(n), count(n.startByte), count(n.semanticVec)")
    p("edges", "MATCH ()-[e:JEdge]->() RETURN e.predicate, count(e)")
    for n, i in (("L1", "ukc:v1:6ffcf666e1c41fd688c6cdc2e967cb43b0b9a1bd1dded9fef66e3c9a50c1eb4b"), ("L2", "ukc:v1:8a07efe0db4a5ca23e73383474497b6c68da79f4af267fe16a579377e52fe6c0")):
        p(n+" in", "MATCH (a:JItem)-[e:JEdge]->(b:JItem {id:'%s'}) RETURN substring(a.id,8,12), a.kind, b.kind" % i)
    p("heads", "MATCH (n:JItem) WHERE size(n.lexical) < 90 AND (n.lexical CONTAINS 'A bounded way to elicit' OR n.lexical CONTAINS 'Native write efficiency and grouping') RETURN n.id, n.kind, n.startByte")
    p("ext", "CALL show_loaded_extensions() RETURN *")
    p("algo", "LOAD EXTENSION algo")
finally:
    s.stop()
