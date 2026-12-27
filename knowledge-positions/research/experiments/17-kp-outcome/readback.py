"""Read the actual native OmniGraph records. No JITK retrieval application or ranking test."""
import json, os, pathlib, time, urllib.request
out = pathlib.Path(os.environ["EXPERIMENT17_EVIDENCE"])
expected = set(json.loads((out/"constructed-ids.json").read_text()))
def call(q,params):
    t=time.monotonic()
    body={"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"query","arguments":{"graph":"knowledge","branch":"main","query":q,"params":params}}}
    req=urllib.request.Request(os.environ["OMNIGRAPH_MCP_URL"],json.dumps(body).encode(),{"Content-Type":"application/json","Accept":"application/json, text/event-stream","Authorization":"Bearer "+os.environ["OMNIGRAPH_TOKEN"]})
    r=json.load(urllib.request.urlopen(req,timeout=60))
    if r.get("result",{}).get("isError") is not False:raise RuntimeError(r)
    return r["result"]["structuredContent"]["rows"]
start=time.monotonic()
rows=call('query exp17($authority: String) { match { $k: KnowledgeItem {owner_namespace: $authority, status: "stable"} } return { $k.id as id } }',{"authority":os.environ["JITK_AUTHORITY"]})
actual={r["id"] for r in rows}
(out/"omnigraph-ids.json").write_text(json.dumps(sorted(actual),indent=2))
print("OmniGraph native identities",len(rows),"expected",len(expected),"elapsed_ms",round((time.monotonic()-start)*1000,3),flush=True)
if actual!=expected or len(rows)!=len(expected):raise RuntimeError("OmniGraph KP identities differ")
# Inspect native fields for all IDs. Split only to respect the engine's existing response-size limit.
ids=sorted(actual)
q='query exp17_fields($ids: [String]) { match { $k: KnowledgeItem {status: "stable"} $k.id in $ids } return { $k.id as id, $k.kind as kind, $k.start_byte as start_byte, $k.end_byte as end_byte, $k.span_sha256 as span_sha256, $k.source_version_sha256 as version, $k.source_address as source_address, $k.location_coordinates as location_coordinates, $k.vector_model2vec_256 as vector } }'
with (out/"omnigraph-readback.jsonl").open("w") as f:
    for n in range(0,len(ids),20):
        for r in call(q,{"ids":ids[n:n+20]}): f.write(json.dumps(r,ensure_ascii=False)+"\n")
print("OmniGraph field readback elapsed_ms",round((time.monotonic()-start)*1000,3),flush=True)
# The matching paragraph from the actual Ladybug database (same source and canonical identity).
import re
text=(out/"ladybug-readback.txt").read_text()
for row in re.split(r'(?m)^    \[\n',text)[1:]:
    if "The correct answer does not need to be the first result" in row and "\"paragraph\"" in row:
        id=re.search(r'ukc:v1:[0-9a-f]{64}',row).group(0)
        record=call('query exp17_item($id: String) { match { $k: KnowledgeItem {id: $id} } return { $k.id as id, $k.values_json as values_json, $k.start_byte as start_byte, $k.end_byte as end_byte, $k.span_sha256 as span_sha256 } }',{"id":id})
        (out/"omnigraph-paragraph.json").write_text(json.dumps(record,indent=2,ensure_ascii=False))
        print("Direct OmniGraph paragraph:",json.dumps(record,ensure_ascii=False),flush=True)
        assert record and "The correct answer does not need to be the first result" in json.dumps(record)
        break
else: raise RuntimeError("Expected paragraph absent from Ladybug readback")
