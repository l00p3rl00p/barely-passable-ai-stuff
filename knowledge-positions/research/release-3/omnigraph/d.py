from m import *
for p in ["3974783700e8","33a3377b3fc7","3876830eff33","6f9450b1557b","1e153b1adda5","044c23ca487a","e25febaf7fe4"]:
    i=full(p)
    a=q('query x($i: String) { match { $s: KnowledgeItem { id: $i } $k: KnowledgeItem $k $e: relationship $s } return { $k.id, $k.kind, $e.relation, $e.origin } limit 8 }',{"i":i})
    b=q('query x($i: String) { match { $s: KnowledgeItem { id: $i } $k: KnowledgeItem $s relationship $k } return { $k.id, $k.kind } limit 8 }',{"i":i})
    me=q('query x($i: String) { match { $k: KnowledgeItem { id: $i } } return { $k.kind, $k.start_byte, $k.end_byte, $k.position_unit, $k.sibling_index, $k.within_path } }',{"i":i})
    print(p, me["rows"][0]); print("   in ",short(a)[0]); print("   out",short(b)[0])
