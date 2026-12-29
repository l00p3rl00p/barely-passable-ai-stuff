#!/usr/bin/env python3
"""Does this jitk-ladybug really work here? New database, scan, question, answer, open the source; then
kill it around a scan's end and open the database again. Usage: check-scan-and-answer.py BINARY FILE.md"""
import json, os, shutil, subprocess, sys, tempfile, time

binary, document = os.path.abspath(sys.argv[1]), os.path.abspath(sys.argv[2])
home = tempfile.mkdtemp(prefix="jitk-check-")
root = os.path.join(home, "documents"); os.mkdir(root)
shutil.copy(document, os.path.join(root, "a.md"))
env = dict(os.environ, JITK_HOME=home, JITK_MCP_WORKSPACE="1")
made = subprocess.run([binary, "create-database", "check"], env=env, cwd=root, capture_output=True, text=True)
print(made.stdout.strip(), made.stderr.strip()); made.check_returncode()
env["JITK_DB"] = next(os.path.join(d, f) for d, _, names in os.walk(home) for f in names if f.endswith(".lbdb"))


log = open(os.path.join(home, "log"), "w")


class Client:
    def __init__(self):
        self.p = subprocess.Popen([binary, "mcp"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=log, env=env, cwd=root, text=True)
        self.n = 0
        self.ask("initialize", {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "check", "version": "1"}})
        self.write({"jsonrpc": "2.0", "method": "notifications/initialized", "params": {}})

    def write(self, message):
        self.p.stdin.write(json.dumps(message) + "\n"); self.p.stdin.flush()

    def ask(self, method, params, wait=True):
        self.n += 1
        self.write({"jsonrpc": "2.0", "id": self.n, "method": method, "params": params})
        while wait:
            line = self.p.stdout.readline()
            if not line: raise SystemExit(f"jitk-ladybug stopped during {method} {params.get('name', '')}")
            reply = json.loads(line)
            if reply.get("id") == self.n:
                if "error" in reply: raise SystemExit(reply["error"])
                return reply["result"]

    def call(self, tool, arguments, wait=True, project="documents"):
        started = time.time()
        result = self.ask("tools/call", {"name": tool + "_ladybug", "arguments": dict(arguments, **({"scope": {"project": project}} if project else {}))}, wait)
        if not wait: return None
        result = result.get("structuredContent") or json.loads(result["content"][0]["text"])
        print(f"{tool}: {result['outcome']} in {time.time() - started:.1f} s", json.dumps(result.get("errors") or "")[:600])
        if result["outcome"] not in ("completed", "no_op"):
            print(json.dumps(result, ensure_ascii=False, indent=2), file=sys.stderr)
            log.flush()
            with open(log.name) as diagnostics: print(diagnostics.read(), file=sys.stderr)
        return result

    def close(self):
        self.p.stdin.close(); self.p.wait(60)


def expect(ok, what):
    if not ok: raise SystemExit("FAILED: " + what)


c = Client()
made = c.call("native_create_database", {"name": "documents", "root": root, "confirm": True}, project=None)
expect(made["outcome"] == "completed", "a database for one folder")
expect(c.call("scan", {"sources": ["a.md"]})["outcome"] == "completed", "scan")
expect(c.call("scan", {"sources": ["a.md"]})["outcome"] == "no_op", "a repeated scan changes nothing")
expect(c.call("rescan", {"sources": ["a.md"]})["outcome"] in ("completed", "no_op"), "Focus Scan")
for method in ("lexical", "ranked"):
    hits = c.call("search", {"query": "Focus Scan", "method": method})["data"]["results"]
    expect(hits, method + " search finds the document")
opened = c.call("resolve", {"id": hits[0]["id"]})
expect(opened["outcome"] == "completed", "the source of the first result opens")
print("first result:", hits[0]["kind"], json.dumps(opened["data"], ensure_ascii=False)[:300])
c.close()

text = open(document, encoding="utf-8").read()
for n in range(6):  # stop it at different moments of a scan
    name = f"kill{n}.md"
    open(os.path.join(root, name), "w", encoding="utf-8").write(f"# Copy {n}\n\n" + text * 4)
    c = Client(); c.call("scan", {"sources": [name]}, wait=False)
    time.sleep(0.3 + 0.35 * n); c.p.kill(); c.p.wait()
    c = Client()
    expect(c.call("search", {"query": "Focus Scan", "method": "lexical"})["data"]["results"], f"the database still answers after kill {n}")
    expect(c.call("scan", {"sources": [name]})["outcome"] in ("completed", "no_op"), f"the scan can be repeated after kill {n}")
    c.close()
shutil.rmtree(home)
print("OK")
