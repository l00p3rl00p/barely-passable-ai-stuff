import json
from og import q
def show(x): print(json.dumps(x)[:1500])
for s in ['match { $k: KnowledgeItem } return { count($k) as n }',
 'match { $k: KnowledgeItem $k.terms is not null } return { count($k) as n }',
 'match { $k: KnowledgeItem $k.heading is not null } return { count($k) as n }',
 'match { $k: KnowledgeItem $k.vector_model2vec_256 is not null } return { count($k) as n }',
 'match { $a: KnowledgeItem $a relationship $b } return { count($b) as n }',
 'match { $a: KnowledgeItem $a $e: relationship $b } return { $e.relation, count($b) as n }']:
    show(q('query x() { %s }'%s))
r=q('query x() { match { $k: KnowledgeItem } return { $k.id, $k.source_path, $k.source_id, $k.kind, $k.heading, $k.terms, $k.span_sha256, $k.position_coordinates, $k.values_json, $k.native_json, $k.location_coordinates } limit 2 }')
print(json.dumps(r)[:3000])
r=q('query x() { match { $k: KnowledgeItem $k.vector_model2vec_256 is not null } return { $k.id, $k.kind, $k.heading, $k.values_json } order { $k.id } }')
for row in r['rows']: print(row['k.id'][7:19], row['k.kind'], row.get('k.heading'), (row.get('k.values_json') or '')[:200])
