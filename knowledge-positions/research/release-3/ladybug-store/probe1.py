from lb import q

print(q("CALL show_tables() RETURN *"))
print(q("CALL db_version() RETURN *"))
print(q("CALL show_loaded_extensions() RETURN *"))
line = json_line = '{"type":"KnowledgeItem","data":{"id":"x\'y","t":"a\\nb \\"q\\" ${x} é","n":3,"v":[0.5,-1.25],"b":false,"ts":"2026-12-29T09:00:00.123Z"}}'
two = line + "\n" + line + "\n"
print(q("UNWIND string_split($d, '\n') AS l WITH l WHERE l <> '' RETURN l", {"d": two}))
print(q("RETURN json_extract($l, '$.data.t') AS t, cast(json_extract($l, '$.data.t'), 'STRING') AS t2, typeof(json_extract($l,'$.data.t')) AS tt, json_extract($l,'$.data.none') AS none, json_extract($l,'$.data.v') AS v, cast(json_extract($l,'$.data.v'),'FLOAT[2]') AS v2, cast(json_extract($l,'$.data.n'),'INT64') AS n, cast(json_extract($l,'$.data.b'),'BOOL') AS b", {"l": line}))
