import json,pathlib,urllib.request
W=pathlib.Path("/private/tmp/claude-501/s/523216809936/scratchpad/r3m/og"); st=json.loads((W/"state.json").read_text()); tok=(W/"token").read_text()
def mcp(tool,args):
    body=json.dumps({"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":tool,"arguments":args}}).encode()
    h={"Content-Type":"application/json","Accept":"application/json, text/event-stream","MCP-Protocol-Version":"2025-06-18","Authorization":"Bearer "+tok}
    with urllib.request.urlopen(urllib.request.Request(st["url"],data=body,headers=h),timeout=120) as r: t=r.read().decode()
    a=json.loads(t[t.index("{"):]); a=a.get("result",a); return a.get("structuredContent",a)
def q(query,params=None,**kw):
    a={"graph":"knowledge","branch":"release3-proof","query":query}
    if params: a["params"]=params
    a.update(kw); return mcp("query",a)
