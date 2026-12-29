"""Temporary probe: can LadybugDB's MCP server use a file another process holds, or a read-only one, and an 0.24.1 file?"""
import json, os, subprocess, sys, time

def serve(db):
    p = subprocess.Popen(["mcp-server-ladybug", "--db-path", db], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
    n = [0]
    def rpc(method, params):
        n[0] += 1
        p.stdin.write(json.dumps({"jsonrpc": "2.0", "id": n[0], "method": method, "params": params}) + "\n"); p.stdin.flush()
        while True:
            line = p.stdout.readline()
            if not line: raise RuntimeError("server exited: " + p.stderr.read()[-900:])
            if not line.startswith("{"): print("  non-protocol stdout:", line.strip()[:200]); continue
            m = json.loads(line)
            if m.get("id") == n[0]: return m
    rpc("initialize", {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "probe", "version": "1"}})
    p.stdin.write('{"jsonrpc":"2.0","method":"notifications/initialized"}\n'); p.stdin.flush()
    return p, lambda c: rpc("tools/call", {"name": "query", "arguments": {"query": c}})

def attempt(label, db, cypher="MATCH (k:K) RETURN count(k)"):
    print(f"\n== {label}")
    try:
        p, q = serve(db)
        print(json.dumps(q(cypher))[:500]); p.kill(); p.wait()
    except Exception as e:
        print("FAILED:", str(e)[-900:])

OLD = os.environ["OLD_PY"]
subprocess.run([OLD, "-c", "import ladybug as lb; print('writer engine', lb.__version__, 'storage', getattr(lb,'storage_version',None)); c=lb.Connection(lb.Database('old.lbdb')); c.execute('CREATE NODE TABLE K(id STRING PRIMARY KEY)'); c.execute(\"CREATE (:K {id:'1'})\")"], check=True)
import shutil, ladybug as lb
print("MCP engine", lb.__version__, "storage", getattr(lb, "storage_version", None))
shutil.copy("old.lbdb", "old-copy.lbdb")
attempt("newest MCP server on a file written by engine 0.24.1 (copy)", "old-copy.lbdb")
print("\n== can engine 0.24.1 still open it afterwards")
r = subprocess.run([OLD, "-c", "import ladybug as lb; print(lb.Connection(lb.Database('old-copy.lbdb')).execute('MATCH (k:K) RETURN count(k)').get_next())"], capture_output=True, text=True)
print(r.stdout[-300:], r.stderr[-500:])
for mode in ("False", "True"):
    holder = subprocess.Popen([OLD, "-c", f"import ladybug as lb,sys,time; d=lb.Database('old.lbdb', read_only={mode}); c=lb.Connection(d); print('held', flush=True); time.sleep(120)"], stdout=subprocess.PIPE, text=True)
    holder.stdout.readline()
    attempt(f"file held by another process (holder read_only={mode})", "old.lbdb")
    holder.kill(); holder.wait()
os.chmod("old.lbdb", 0o444)
attempt("read-only file: read", "old.lbdb")
attempt("read-only file: LOAD fts then read", "old.lbdb", "LOAD EXTENSION fts")
attempt("read-only file: write", "old.lbdb", "CREATE (:K {id:'2'})")
print(subprocess.run(["mcp-server-ladybug", "--help"], capture_output=True, text=True).stdout)
