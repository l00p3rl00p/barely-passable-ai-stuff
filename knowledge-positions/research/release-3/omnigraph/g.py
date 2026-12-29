from m import *
import json, random
L1,L2=full("3974783700e8"),full("33a3377b3fc7")
def p(n,r): print(n, json.dumps(short(r)))
# chosen algorithm, requery once: undirected, up to 2 hops
for n,i in (("R1und",L1),("R2und",L2)):
    p(n, q('query x($i: String) { match { $s: KnowledgeItem { id: $i } $k: KnowledgeItem $s <relationship>{1,2} $k } '+RET+' limit 5 }',{"i":i}))
pool=["degree","leaves","exact2","sibling_count","filter_exists"]
pick=random.sample(pool,3); print("picked",pick)
Q={
"degree":'query x() { match { $k: KnowledgeItem $k relationship $c } return { $k.id, $k.kind, count($c) as n } order { n desc } limit 5 }',
"leaves":'query x() { match { $k: KnowledgeItem not { $k relationship $_ } } return { $k.id, $k.kind } order { $k.id } limit 5 }',
"exact2":'query x() { match { $a: KnowledgeItem $a relationship{2,2} $k } return { $a.id, $k.id, $k.kind } limit 5 }',
"sibling_count":'query x() { match { $k: KnowledgeItem $p: KnowledgeItem $p relationship $k $p relationship $o } return { $k.id, $k.kind, count($o) as n } order { n desc } limit 5 }',
"filter_exists":'query x() { match { $k: KnowledgeItem count { $k relationship $c } > 1 } return { $k.id, $k.kind } order { $k.id } limit 5 }'}
for n in pick: p(n, q(Q[n]))
p("V1full", vec("f304c79f7806",16))
