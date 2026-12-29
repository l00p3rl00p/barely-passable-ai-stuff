"""Shared by the Mac comparison: throwaway OmniGraph server, universal extractor, ladybug-mcp. Scratch only."""
import glob, json, os, pathlib, secrets, shutil, socket, subprocess, sys, time, urllib.request
M = pathlib.Path(__file__).resolve().parent
S = M.parent
REPO = S / "r3-ci/knowledge-positions"
SPACE = "ladybug-model2vec-0.11.0-e894d7bca4ea79148bc7294370eae5b1fee1e0deff4dad689c3e9729b41802b4"
BASE = {"HOME": str(M / "home"), "TMPDIR": str(M / "tmp"), "PATH": "/usr/bin:/bin:/usr/sbin:/sbin", "LANG": "en_US.UTF-8",
        "HF_HUB_CACHE": str(S / "r3-mac/models/huggingface"), "HF_HUB_OFFLINE": "1", "JITK_VECTOR_SPACE": SPACE, "JITK_LADYBUG_BUFFER_MB": "1500"}
EXE = next((M / "bin").rglob("jitk-universal-extractor"), None)
AT = {"graph": "knowledge", "branch": "release3-proof"}

def free():
    s = socket.socket(); s.bind(("127.0.0.1", 0)); p = s.getsockname()[1]; s.close(); return p

def wait(port, proc, log):
    for _ in range(600):
        try: socket.create_connection(("127.0.0.1", port), 1).close(); return
        except OSError:
            assert proc.poll() is None, pathlib.Path(log).read_text()[-2000:]
            time.sleep(0.2)
    raise SystemExit("no answer on port")

def post(url, tool, args, headers=None):
    body = json.dumps({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": tool, "arguments": args}}).encode()
    h = {"Content-Type": "application/json", "Accept": "application/json, text/event-stream", "MCP-Protocol-Version": "2025-06-18", **(headers or {})}
    with urllib.request.urlopen(urllib.request.Request(url, data=body, headers=h), timeout=300) as r: t = r.read().decode()
    a = json.loads(t[t.index("{"):]); return a.get("result", a)

class Graph:
    """omnigraph-server on a throwaway cluster made from the repository's schema and policies."""
    def __init__(self, create=False):
        self.dir = M / "og"; cl = self.dir / "cluster"
        env = dict(BASE, HOME=str(self.dir))
        if create:
            shutil.rmtree(self.dir, ignore_errors=True); cl.mkdir(parents=True)
            for n in ("schema.pg", "graph.policy.yaml", "server.policy.yaml"): shutil.copy(REPO / "research/omnigraph" / n, cl / n)
            (cl / "cluster.yaml").write_text("version: 1\nmetadata:\n  name: proof\ngraphs:\n  knowledge:\n    schema: schema.pg\npolicies:\n  graph-access:\n    file: graph.policy.yaml\n    applies_to: [knowledge]\n  server-access:\n    file: server.policy.yaml\n    applies_to: [cluster]\n")
            subprocess.run(["/opt/homebrew/bin/omnigraph", "cluster", "apply", "--config", ".", "--target", str(cl)], cwd=cl, env=env, check=True, capture_output=True)
            token = secrets.token_hex(24)
            for n, c in (("token", token), ("tokens.json", json.dumps({"act-kp-agent": token}))):
                (self.dir / n).touch(mode=0o600); (self.dir / n).write_text(c)
        self.token = (self.dir / "token").read_text()
        port = free(); self.url = f"http://127.0.0.1:{port}/mcp"; log = M / "logs/og.log"
        self.p = subprocess.Popen(["/opt/homebrew/bin/omnigraph-server", "--cluster", str(cl), "--bind", f"127.0.0.1:{port}"],
            env=dict(env, OMNIGRAPH_SERVER_BEARER_TOKENS_FILE=str(self.dir / "tokens.json")), stdout=open(log, "a"), stderr=subprocess.STDOUT)
        wait(port, self.p, log)
    def mcp(self, tool, args):
        a = post(self.url, tool, args, {"Authorization": "Bearer " + self.token}); return a.get("structuredContent", a)
    def q(self, query, params=None):
        a = dict(AT, query=query)
        if params: a["params"] = params
        r = self.mcp("query", a); assert "rows" in r, (query, r); return r["rows"]
    def all(self, returns):
        rows, last = [], ""
        while True:
            r = self.q('query x($a: String) { match { $k: KnowledgeItem $k.id > $a } return { $k.id, %s } order { $k.id } limit 8 }' % returns, {"a": last})
            if not r: return rows
            rows += r; last = r[-1]["k.id"]
    def stop(self):
        self.p.terminate(); self.p.wait(60)

def write(graph, address, cwd, authority, at=AT):
    """One document through the universal extractor: the single emit, entry from the bundle's storage list."""
    write = dict(json.loads(next((M / "bin").rglob("storages.example.json")).read_text())["mcpServers"]["omnigraph"]["write"], arguments=at)
    listing = M / "storages.json"
    listing.write_text(json.dumps({"mcpServers": {"omnigraph": {"url": graph.url, "tokenFile": str(graph.dir / "token"), "timeout": 120000, "write": write}}}))
    env = dict(BASE, JITK_STORAGE="omnigraph", JITK_STORAGES=str(listing), JITK_AUTHORITY=authority, JITK_PARSER="xberg-1.1.0",
               JITK_PARSER_CONFIG=str(next((M / "bin").rglob("xberg.toml"))), JITK_OKF_FRONTMATTER="type: Document")
    r = subprocess.run([EXE, address], env=env, cwd=cwd, capture_output=True, text=True, timeout=600)
    assert r.returncode == 0, r.stderr[-1500:]
    return r.stdout.split("access_us")[0].strip()

class Ladybug:
    """ladybug-mcp on one database file."""
    def __init__(self, db):
        port = free(); log = M / "logs/lm.log"
        self.url = f"http://127.0.0.1:{port}/mcp"
        self.p = subprocess.Popen([str(next((M / "bin").rglob("ladybug-mcp"))), "--db-path", db, "--port", str(port)], env=BASE, stderr=open(log, "a"))
        wait(port, self.p, log)
    def rows(self, query, tool="read"):
        r = post(self.url, tool, {"query": query})
        assert not r["isError"], (query[:200], r["content"][0]["text"][:500])
        text = r["content"][0]["text"]
        return [l.split("|") for l in text.split("\n")[1:] if l], text
    def stop(self):
        self.p.terminate(); self.p.wait(60)
