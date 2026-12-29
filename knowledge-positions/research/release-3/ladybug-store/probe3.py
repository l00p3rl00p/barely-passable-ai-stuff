from lb import q

print([r['name']+" "+r['signature'] for r in q("CALL show_functions() RETURN *", max_rows=100000, max_chars=10000000) if 'JSON' in r['name'].upper()])
line='{"data":{"id":"a","n":3,"v":[0.5,-1.25],"s":"it\'s \\"q\\" a\\\\b\\nc","l":["x","y"]}}'
for e in ["json_extract($l,'$.data.missing')","[json_extract($l,'$.data.missing'), 'z']","size(cast(json_extract($l,'$.data.missing'),'STRING'))","typeof(json_extract($l,'$.data.missing'))",
  "cast(json($l),'STRUCT(data STRUCT(id STRING, n INT64))')", "cast($l, 'STRUCT(data STRUCT(id STRING, n INT64))')","json_keys(json_extract($l,'$.data'))","json_structure($l)",
  "json_extract($l,['$.data.id','$.data.n','$.data.missing','$.data.s'])","json_extract($l,'$.data.s')","cast(json_extract($l,'$.data.s'),'STRING')","to_json(cast(json_extract($l,'$.data.l'),'STRING[]'))","cast(json_extract($l,'$.data.l'),'STRING[]')"]:
    print(e, "->", repr(q(f"RETURN {e} AS x", {"l": line}))[:250])
print(q("CREATE NODE TABLE IF NOT EXISTS Probe(id STRING PRIMARY KEY, s STRING, m STRING, n INT64, v FLOAT[2], t TIMESTAMP, b BOOL)", tool="write"))
print(q("UNWIND [$l] AS l MERGE (k:Probe {id:'a'}) SET k.s=json_extract(l,'$.data.s'), k.m=json_extract(l,'$.data.missing'), k.n=json_extract(l,'$.data.n'), k.v=json_extract(l,'$.data.v')", {"l": line}, tool="write"))
print(q("MATCH (k:Probe) RETURN k.s AS s, k.m AS m, k.n AS n, k.v AS v, k.m IS NULL AS mnull"))
print(q("MATCH (k:Probe) SET k.t=$t, k.v=$v, k.s=$s RETURN k.t AS t, k.v AS v", {"t":"2026-12-29T09:00:00.123Z","v":[0.1,0.2],"s":"z"}, tool="write"))
