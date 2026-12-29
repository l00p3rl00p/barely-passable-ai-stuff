from lb import q

line = '{"type":"KnowledgeItem","data":{"id":"x\'y","t":"a\\nb \\"q\\" ${x} é","n":3,"v":[0.5,-1.25],"b":false,"ts":"2026-12-29T09:00:00.123Z"}}'
print(q(r"UNWIND string_split($d, '\n') AS l WITH l WHERE l <> '' RETURN count(*) AS rows", {"d": line+"\n"+line+"\n"}))
for e in ["json_extract($l, '$.data.t')", "cast(json_extract($l, '$.data.t'), 'STRING')", "typeof(json_extract($l,'$.data.t'))", "json_extract($l,'$.data.missing')",
          "json_extract($l,'$.data.v')", "cast(json_extract($l,'$.data.v'),'FLOAT[2]')", "cast(json_extract($l,'$.data.n'),'INT64')", "cast(json_extract($l,'$.data.b'),'BOOL')",
          "cast(cast(json_extract($l,'$.data.ts'),'STRING'),'TIMESTAMP')", "json_extract($l,'$.data.ts')", "cast(json_extract($l,'$.data.missing'),'INT64')", "cast(json_extract($l,'$.data.missing'),'FLOAT[2]')", "json_extract($l,'$.data.missing') IS NULL",
          "json_extract($l,'data.id')", "json_extract($l,'data','id')", "cast($l,'JSON').data.t", "cast(cast($l,'JSON'),'STRUCT(type STRING, data STRUCT(id STRING, t STRING, n INT64, v FLOAT[2], b BOOL, ts TIMESTAMP, missing STRING))')",
          "cast(json($l),'STRUCT(type STRING, data STRUCT(id STRING, t STRING, n INT64, v FLOAT[2], b BOOL, ts TIMESTAMP, missing STRING, mv FLOAT[2], mi INT64))')"]:
    print(e[:70], "->", str(q(f"RETURN {e} AS x", {"l": line}))[:300])
