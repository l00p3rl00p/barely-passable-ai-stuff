"""Read actual KPs through native consumer APIs; no ranking requirement."""
import json, os, pathlib, subprocess, sys, time, urllib.request
out = pathlib.Path(os.environ["EXPERIMENT17_EVIDENCE"])
expected = set(json.loads((out/"constructed-ids.json").read_text()))
phrase = "The correct answer does not need to be the first result"
query = "correct answer first result"
def check_hits(label, hits):
    (out/(label+".json")).write_text(json.dumps(hits, indent=2, ensure_ascii=False))
    matching = [(i+1,h) for i,h in enumerate(hits) if phrase.lower() in json.dumps(h,ensure_ascii=False).lower() and h.get("id") in expected]
    print(label, "results",len(hits),"usable evidence ranks",[i for i,_ in matching],flush=True)
    return bool(matching)
if sys.argv[1]=="ladybug":
    p = subprocess.Popen([sys.argv[2],"mcp"],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
    n=0
    def rpc(method,params,notify=False):
        global n
        n+=1; msg={"jsonrpc":"2.0","method":method,"params":params}
        if not notify: msg["id"]=n
        p.stdin.write(json.dumps(msg)+"\n");p.stdin.flush()
        if notify:return
        while True:
            line=p.stdout.readline()
            if not line: raise RuntimeError("MCP stopped")
            v=json.loads(line)
            if v.get("id")==n:
                if "error" in v: raise RuntimeError(v)
                return v["result"]
    try:
        rpc("initialize",{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"experiment17","version":"1"}})
        rpc("notifications/initialized",{},True)
        passed=False
        for method in ["lexical","ranked"]:
            t=time.monotonic()
            r=rpc("tools/call",{"name":"search_ladybug","arguments":{"query":query,"method":method}})
            print(method,"elapsed_ms",round((time.monotonic()-t)*1000,3),flush=True)
            result=r.get("structuredContent") or json.loads(r["content"][0]["text"])
            (out/(method+"-raw.json")).write_text(json.dumps(result,indent=2,ensure_ascii=False))
            hits=result.get("data",{}).get("results",[])
            passed=check_hits(method,hits) or passed
        if not passed: raise RuntimeError("Required evidence not in returned Ladybug results")
    finally:
        p.stdin.close();p.wait(timeout=60)
else:
    def call(q,params):
        t=time.monotonic()
        body={"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"query","arguments":{"graph":"knowledge","branch":"main","query":q,"params":params}}}
        req=urllib.request.Request(os.environ["OMNIGRAPH_MCP_URL"],json.dumps(body).encode(),{"Content-Type":"application/json","Accept":"application/json, text/event-stream","Authorization":"Bearer "+os.environ["OMNIGRAPH_TOKEN"]})
        r=json.load(urllib.request.urlopen(req,timeout=60))
        print("OmniGraph query elapsed_ms",round((time.monotonic()-t)*1000,3),flush=True)
        if r.get("result",{}).get("isError") is not False:raise RuntimeError(r)
        return r["result"]["structuredContent"]["rows"]
    rows=call('query exp17($authority: String) { match { $k: KnowledgeItem {owner_namespace: $authority, status: "stable"} } return { $k.id as id, $k.kind as kind, $k.start_byte as start_byte, $k.end_byte as end_byte } }',{"authority":os.environ["JITK_AUTHORITY"]})
    (out/"omnigraph-readback.json").write_text(json.dumps(rows,indent=2))
    if {r["id"] for r in rows}!=expected or len(rows)!=len(expected):raise RuntimeError("OmniGraph KP identities differ")
    # Use the existing stored query definition, not a new retrieval algorithm.
    text=pathlib.Path(sys.argv[2]).read_text()
    ask=text[text.index("query ask("):].split("// One item",1)[0]
    rows=call(ask,{"q":query})
    if not check_hits("omnigraph-ask",rows):raise RuntimeError("Required evidence not in returned OmniGraph results")
