import json
from og import q
rows=[]
last=""
while True:
    r=q('query x($a: String) { match { $k: KnowledgeItem $k.id > $a } return { $k.id, $k.kind, $k.source_id, $k.values_json, $k.heading, $k.vector_model2vec_256_status } order { $k.id } limit 1 }',{"a":last})
    if "rows" not in r: print(r); break
    if not r["rows"]: break
    rows+=r["rows"]; last=r["rows"][-1]["k.id"]
print("rows",len(rows))
def text(x):
    try: return json.loads(x["k.values_json"]).get("text","") or ""
    except Exception: return ""
want={"L1":"The constituent mechanisms are already demonstrated","L2":"Operational batching selects","P1t":"Existing methods provide starting points","P2t":"The scanner is destination-independent","R1s":"A bounded way to elicit","R2s":"Native write efficiency"}
for x in rows:
    t=text(x); h=x.get("k.heading") or ""
    tag=[n for n,s in want.items() if t.lstrip("#*- ").startswith(s) or h.startswith(s)]
    if tag or x.get("k.vector_model2vec_256_status")=="known":
        print(",".join(tag) or "-", "V" if x.get("k.vector_model2vec_256_status")=="known" else " ", x["k.id"][7:19], x["k.kind"], x["k.source_id"].rsplit("/",1)[-1][:5], repr((t or h)[:70]))
