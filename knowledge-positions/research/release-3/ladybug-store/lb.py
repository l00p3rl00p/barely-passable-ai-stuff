"""Calls to the one shared test ladybug-mcp (port 52731)."""
import json
import urllib.request

URL = "http://127.0.0.1:52731/mcp"

def post(tool, args):
    body = json.dumps({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": tool, "arguments": args}}).encode()
    headers = {"Content-Type": "application/json", "Accept": "application/json, text/event-stream", "MCP-Protocol-Version": "2025-06-18"}
    with urllib.request.urlopen(urllib.request.Request(URL, data=body, headers=headers), timeout=600) as r:
        text = r.read().decode()
    answer = json.loads(text[text.index("{"):])
    return answer.get("result", answer)

def q(query, params=None, tool="read", **more):
    args = {"query": query, **more}
    if params is not None:
        args["params"] = params
    r = post(tool, args)
    if r.get("isError"):
        return "ERROR " + r["content"][0]["text"]
    return r["structuredContent"]["rows"]
