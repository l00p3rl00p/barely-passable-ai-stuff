import json

from lb import q

s = 'it\'s "q" a\\b\nc\ttab é ${x}'
line = json.dumps({"data":{"s":s,"e":""}}, ensure_ascii=False)
for e in ["json_extract($l,'$.data.s')", "concat(json_extract($l,'$.data.s'),'')", "string(json_extract($l,'$.data.s'))", "list_element(json_extract($l,['$.data.s']),1)",
          "json_extract(json_extract($l,'$.data'),'s')", "coalesce(json_extract($l,'$.data.s'),'')", "substring(json_extract($l,'$.data.s'),1,1000000)",
          "list_element(string_split(json_extract($l,'$.data.s'),'\\u0001'),1)", "json_extract($l,'$.data.missing')"]:
    q("MATCH (k:Probe) SET k.s=NULL, k.m=NULL", tool="write")
    r = q(f"MATCH (k:Probe) SET k.s={e} RETURN k.s AS x, k.s IS NULL AS n", {"l": line}, tool="write")
    print(e, "->", repr(r)[:200], "| exact" if isinstance(r, list) and r and r[0]['x']==s else "")
