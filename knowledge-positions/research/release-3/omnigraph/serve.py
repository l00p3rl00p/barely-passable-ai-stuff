import json, os, pathlib, secrets, shutil, socket, subprocess, sys, time, urllib.request
S = pathlib.Path("/private/tmp/claude-501/s/523216809936/scratchpad/r3-mac"); M = pathlib.Path("/private/tmp/claude-501/s/523216809936/scratchpad/r3m")
repo = S / "wt/knowledge-positions"
W = M / "og"; shutil.rmtree(W, ignore_errors=True); cl = W / "cluster"; cl.mkdir(parents=True)
for n in ("schema.pg", "graph.policy.yaml", "server.policy.yaml"):
    shutil.copy(repo / "research/omnigraph" / n, cl / n)
(cl / "cluster.yaml").write_text("version: 1\nmetadata:\n  name: proof\ngraphs:\n  knowledge:\n    schema: schema.pg\npolicies:\n  graph-access:\n    file: graph.policy.yaml\n    applies_to: [knowledge]\n  server-access:\n    file: server.policy.yaml\n    applies_to: [cluster]\n")
env = dict(os.environ, HOME=str(W))
OG = pathlib.Path("/opt/homebrew/bin")
a = subprocess.run([OG / "omnigraph", "cluster", "apply", "--config", ".", "--target", str(cl)], cwd=cl, env=env, capture_output=True, text=True)
print("cluster apply exit", a.returncode, (a.stderr or "")[-300:])
token = secrets.token_hex(24)
for n, c in (("token", token), ("tokens.json", json.dumps({"act-kp-agent": token}))):
    (W / n).touch(mode=0o600); (W / n).write_text(c)
def free():
    s = socket.socket(); s.bind(("127.0.0.1", 0)); p = s.getsockname()[1]; s.close(); return p
port = free(); url = f"http://127.0.0.1:{port}/mcp"
srv = subprocess.Popen([OG / "omnigraph-server", "--cluster", str(cl), "--bind", f"127.0.0.1:{port}"], env=dict(env, OMNIGRAPH_SERVER_BEARER_TOKENS_FILE=str(W / "tokens.json")), stdout=open(W / "server.log", "w"), stderr=subprocess.STDOUT)
print("my omnigraph-server pid", srv.pid, "port", port)
def mcp(tool, args):
    body = json.dumps({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": tool, "arguments": args}}).encode()
    h = {"Content-Type": "application/json", "Accept": "application/json, text/event-stream", "MCP-Protocol-Version": "2025-06-18", "Authorization": "Bearer " + token}
    with urllib.request.urlopen(urllib.request.Request(url, data=body, headers=h), timeout=120) as r: t = r.read().decode()
    ans = json.loads(t[t.index("{"):])
    ans = ans.get("result", ans)
    return ans.get("structuredContent", ans)
EXE = str(S / "bundle/jitk-universal-extractor")
for _ in range(100):
    try: socket.create_connection(("127.0.0.1", port), 1).close(); break
    except OSError: time.sleep(0.2)
at = {"graph": "knowledge", "branch": "release3-proof"}
print("branch", json.dumps(mcp("branches_create", {"graph": "knowledge", "name": "release3-proof"}))[:200])
listing = W / "storages.json"
listing.write_text(json.dumps({"mcpServers": {"omnigraph": {"url": url, "tokenFile": str(W / "token"), "timeout": 120000, "write": {"records": "KnowledgeItem", "arguments": at, "requestBytes": 65536}}}}))
space = "ladybug-model2vec-0.11.0-e894d7bca4ea79148bc7294370eae5b1fee1e0deff4dad689c3e9729b41802b4"
e = dict(os.environ, JITK_STORAGE="omnigraph", JITK_STORAGES=str(listing), JITK_AUTHORITY="mac-check", JITK_PARSER="xberg-1.1.0",
         JITK_PARSER_CONFIG=str(S / "bundle/xberg.toml"), JITK_OKF_FRONTMATTER="type: Document", JITK_VECTOR_SPACE=space,
         HF_HUB_CACHE=str(S / "r3-mac/models/huggingface") if False else str(S / "models/huggingface"), HF_HUB_OFFLINE="1")
for d in (repo / "core/lifecycle.md", repo / "SDF/TOKEN-NOMICS-OF-AGENTIC-ORCHESTRATION.md"):
    r = subprocess.run([EXE, str(d)], env=e, capture_output=True, text=True, timeout=600, cwd=W)
    print(d.name, "exit", r.returncode, (r.stdout[-400:] + r.stderr[-400:]).strip())
(W / "state.json").write_text(json.dumps({"url": url, "pid": srv.pid}))
print("ready", flush=True)
while not (M / "stop").exists() and srv.poll() is None: time.sleep(1)
srv.terminate(); print("omnigraph-server exit", srv.wait(60))
