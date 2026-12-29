# The calls that are tried on OmniGraph, one per method. Usage: python3 m.py <name>
import sys, json
from og import q, mcp
ID="ukc:v1:"
F="$k.id, $k.kind, $k.start_byte, $k.heading"
def short(r):
    if "rows" not in r: return r
    return [[ (v[7:19] if isinstance(v,str) and v.startswith(ID) else (v[:50] if isinstance(v,str) else v)) for v in row.values()] for row in r["rows"]], r.get("ranking")
def full(prefix):
    r=q('query x($p: String) { match { $k: KnowledgeItem $k.id starts_with $p } return { $k.id } }',{"p":ID+prefix})
    return r["rows"][0]["k.id"]
RET="return { $k.id, $k.kind, $k.start_byte, $k.heading }"
def bm25(field,words):
    return q('query x($q: String) { match { $k: KnowledgeItem } return { $k.id, $k.kind, $k.start_byte, $k.heading } order { bm25($k.%s, $q) } limit 5 }'%field,{"q":words})
def vec(seed,limit=6):
    s=full(seed)
    v=q('query x($i: String) { match { $k: KnowledgeItem { id: $i } } return { $k.vector_model2vec_256 } }',{"i":s})["rows"][0]["k.vector_model2vec_256"]
    return q('query x($v: Vector(256)) { match { $k: KnowledgeItem } return { $k.id, $k.kind, $k.start_byte, $k.heading } order { nearest($k.vector_model2vec_256, $v) } limit %d }'%limit,{"v":v})
def up(seed):
    return q('query x($i: String) { match { $s: KnowledgeItem { id: $i } $k: KnowledgeItem $k relationship{1,2} $s } '+RET+' limit 6 }',{"i":full(seed)})
def after(head):
    h=q('query x($i: String) { match { $k: KnowledgeItem { id: $i } } return { $k.source_id, $k.start_byte, $k.start_line } }',{"i":full(head)})["rows"][0]
    print("heading", h["k.start_byte"])
    return q('query x($s: String, $b: I64) { match { $k: KnowledgeItem { source_id: $s, kind: "paragraph" } $k.start_byte > $b } '+RET+' order { $k.start_byte asc } limit 5 }',{"s":h["k.source_id"],"b":h["k.start_byte"]})
