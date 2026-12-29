# Structure and graph by document order (native_seq, the order of emission) instead of byte position.
from m import *
import json
def p(n,r): print(n, json.dumps(short(r))[:700])
def n(where): return q('query x() { match { $k: KnowledgeItem %s } return { count($k) as n } }' % where)["rows"][0]["n"]
print("native_seq filled", n("$k.native_seq is not null"), "of", n(""))
kinds={}
for k in ["code","group","heading","list","list_item","metadata_block","paragraph","quote","section","source","table"]:
    kinds[k]=(n('$k.kind = "%s"'%k), n('$k.kind = "%s" $k.vector_model2vec_256 is not null'%k))
print("kinds (KPs, with vector)", kinds)
for name,head,sec,target in (("S1/R2","e25febaf7fe4","1e153b1adda5","33a3377b3fc7"),("S2/R1","044c23ca487a","6f9450b1557b","3974783700e8")):
    g=lambda i: q('query x($i: String) { match { $k: KnowledgeItem { id: $i } } return { $k.native_seq, $k.source_id } }',{"i":full(i)})["rows"][0]
    h,s,t=g(head),g(sec),g(target); print(name,"seq heading",h["k.native_seq"],"section",s["k.native_seq"],"target",t["k.native_seq"])
    p(name+" paragraphs after heading", q('query x($s: String, $n: I64) { match { $k: KnowledgeItem { source_id: $s, kind: "paragraph" } $k.native_seq > $n } return { $k.id, $k.native_seq } order { $k.native_seq asc } limit 5 }',{"s":h["k.source_id"],"n":h["k.native_seq"]}))
    p(name+" sections before target", q('query x($s: String, $n: I64) { match { $k: KnowledgeItem { source_id: $s, kind: "section" } $k.native_seq < $n } return { $k.id, $k.native_seq } order { $k.native_seq desc } limit 5 }',{"s":t["k.source_id"],"n":t["k.native_seq"]}))
