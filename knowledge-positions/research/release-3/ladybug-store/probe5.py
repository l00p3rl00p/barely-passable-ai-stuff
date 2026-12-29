import json

from lb import q

# every escape serde_json can write, plus literal backslashes next to them
s = 'it\'s "q" a\\b\\\\c\\n \\u0001 d\ne\tf\r g\x08h\x0ci\x01j\x1fk é ${x} 😀 {"text":"a\\nb"} end\\'
line = json.dumps({"data":{"s":s,"e":""}}, ensure_ascii=False)
BS = chr(92)
def lit(x): return "'" + x.replace(BS, BS*2).replace("'", BS+"'").replace("\n", BS+"n") + "'"
pairs = [('"','"'),('n','\n'),('t','\t'),('r','\r'),('b','\x08'),('f','\x0c'),('/','/')]
ctl = [('u%04x' % i, chr(i)) for i in range(1,32) if chr(i) not in '\n\t\r\x08\x0c']
expr = "p"
for k, v in pairs:
    r = v if v in '"/' else {'\n':BS+'n','\t':BS+'t','\r':BS+'r','\x08':BS+'b','\x0c':BS+'f'}[v]
    expr = f"replace({expr}, {lit(BS+k)}, '{r}')"
probe = q(f"RETURN list_to_string({lit(BS)}, list_transform(string_split($t, {lit(BS+BS)}), p -> {expr})) AS x", {"t": json.dumps(s, ensure_ascii=False)[1:-1]})
print(repr(probe)[:600])
if isinstance(probe, list):
    want = s
    for k,v in ctl: pass
    print("equal ignoring rare controls:", probe[0]['x'].replace(BS+'u0001', '\x01').replace(BS+'u001f','\x1f') == s)
