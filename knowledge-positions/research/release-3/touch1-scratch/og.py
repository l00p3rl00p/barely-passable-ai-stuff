"""Scratch: reads of the live OmniGraph with the normal agent login (helper output kept in memory only)."""
import json, os, subprocess, urllib.request
URL = "http://127.0.0.1:8765/mcp"; HELPER = os.path.expanduser("~/.local/bin/kp-agent-headers")
def mcp(tool, args):
    h = json.loads(subprocess.run([HELPER], capture_output=True, text=True, check=True).stdout)
    h.update({"Content-Type": "application/json", "Accept": "application/json, text/event-stream", "MCP-Protocol-Version": "2025-06-18"})
    body = json.dumps({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": tool, "arguments": args}}).encode()
    with urllib.request.urlopen(urllib.request.Request(URL, data=body, headers=h), timeout=120) as r: t = r.read().decode()
    a = json.loads(t[t.index("{"):]); a = a.get("result", a); return a.get("structuredContent", a)
def q(query, params=None, branch="main"):
    a = {"graph": "knowledge", "branch": branch, "query": query}
    if params: a["params"] = params
    r = mcp("query", a); assert "rows" in r, json.dumps(r)[:600]
    return r["rows"]
