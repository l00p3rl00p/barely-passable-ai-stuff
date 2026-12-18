"""Cross-database routing between two running owners, on disposable copies only.

Owner A holds the anchor copy (jitk-a2a); owner B holds a second managed database (kp-b). Each runs
`shared-service` in workspace mode with the same disposable JITK_HOME. A scoped call to A for kp-b
must be answered by B through its announced loopback endpoint (never by opening kp-b in A), and the
reverse; concurrent calls in both directions must not deadlock; a mutation routes too.

Usage: python cross_owner.py BINARY DB_COPY ORIGINALS_DIR OUT.json
"""
import concurrent.futures, hashlib, json, os, shutil, signal, socket, subprocess, sys, tempfile, time, urllib.request

BIN, SRC, ORIG, OUT = sys.argv[1:5]
tmp = tempfile.mkdtemp(prefix="jitk-cross-")
home = os.path.join(tmp, "home")
a_db = os.path.join(home, "databases", "jitk-a2a", "jitk-a2a.lbdb")
os.makedirs(os.path.dirname(a_db)); shutil.copy2(SRC, a_db)
originals = os.path.join(tmp, "originals"); shutil.copytree(ORIG, originals)
base = {**os.environ, "JITK_HOME": home, "JITK_MCP_WORKSPACE": "1"}
evidence = {"binary": os.path.abspath(BIN), "steps": []}

def step(name, ok, **kw):
    kw.update(step=name, ok=bool(ok)); evidence["steps"].append(kw); print(json.dumps(kw)[:400])

def stdio_calls(binary, env, calls):
    """One stdio session; requests are sent one at a time (the server handles stdio requests
    concurrently, so a batch could run a later call before an earlier one finished)."""
    p = subprocess.Popen([binary, "mcp"], env=env, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True, bufsize=1)
    def send(m):
        p.stdin.write(json.dumps(m) + "\n"); p.stdin.flush()
        while True:
            r = json.loads(p.stdout.readline())
            if r.get("id") == m["id"]: return r
    send({"jsonrpc": "2.0", "id": 0, "method": "initialize", "params": {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "t", "version": "0"}}})
    p.stdin.write(json.dumps({"jsonrpc": "2.0", "method": "notifications/initialized"}) + "\n"); p.stdin.flush()
    out = [send({"jsonrpc": "2.0", "id": i + 1, "method": "tools/call", "params": {"name": t, "arguments": a}})["result"]["structuredContent"] for i, (t, a) in enumerate(calls)]
    p.stdin.close(); p.wait(timeout=120)
    return out

r = stdio_calls(BIN, {**base, "JITK_DB": a_db}, [("native_create_database_ladybug", {"name": "kp-b", "confirm": True, "root": originals}),
                                                  ("scan_ladybug", {"scope": {"project": "kp-b"}, "sources": ["guide.md"]})])
b_db = os.path.join(home, "databases", "kp-b", "kp-b.lbdb")
step("setup_kp_b", os.path.isfile(b_db) and r[-1]["outcome"] == "completed", scan=r[-1]["outcome"])

def free_port():
    s = socket.socket(); s.bind(("127.0.0.1", 0)); p = s.getsockname()[1]; s.close(); return p

def owner(db):
    port = free_port()
    p = subprocess.Popen([BIN, "shared-service", str(port)], env={**base, "JITK_DB": db}, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE)
    deadline = time.monotonic() + 60
    while time.monotonic() < deadline and not os.path.exists(db + ".mcp-endpoint"): time.sleep(0.1)
    return p, port

def binding(db): return hashlib.sha256(os.path.realpath(db).encode()).hexdigest()

def post(db, port, name, args):
    body = json.dumps({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": name, "arguments": args}}).encode()
    req = urllib.request.Request(f"http://127.0.0.1:{port}/mcp", body, {"Authorization": "Bearer " + open(db + ".mcp-token").read().strip(),
        "X-JITK-Database-Binding": binding(db), "Content-Type": "application/json", "Accept": "application/json, text/event-stream",
        "MCP-Protocol-Version": "2025-06-18"})
    t = time.monotonic()
    raw = urllib.request.urlopen(req, timeout=300).read().decode()
    replies.append(raw)  # every wire reply, checked below for leaked tokens
    env = json.loads(raw)["result"]["structuredContent"]
    return env, round((time.monotonic() - t) * 1000, 1)
replies = []

A, pa = owner(a_db); B, pb = owner(b_db)
try:
    step("two_owners_running", A.poll() is None and B.poll() is None and os.path.exists(a_db + ".mcp-endpoint") and os.path.exists(b_db + ".mcp-endpoint"),
         endpoint_mode=oct(os.stat(b_db + ".mcp-endpoint").st_mode & 0o777))
    # A -> B: read
    env, ms = post(a_db, pa, "search_ladybug", {"scope": {"project": "kp-b"}, "method": "lexical", "query": "Temporal retrieval", "options": {"limit": 5}})
    step("a_routes_read_to_b", env["outcome"] == "completed" and env["data"]["database"] == "kp-b.lbdb" and env["data"]["database_binding"] == binding(b_db)
         and "routed_via" in env["data"] and len(env["data"]["results"]) > 0, ms=ms, database=env["data"].get("database"), routed_via=env["data"].get("routed_via"), errors=env.get("errors"), outcome=env["outcome"], hits=len(env["data"].get("results") or []), limitations=env["data"].get("coverage", {}).get("limitations"))
    # B -> A: read
    env, ms = post(b_db, pb, "status_ladybug", {"scope": {"project": "jitk-a2a"}, "mode": "summary"})
    step("b_routes_read_to_a", env["outcome"] == "completed" and env["data"]["database"] == "jitk-a2a.lbdb" and env["data"]["database_binding"] == binding(a_db),
         ms=ms, database=env["data"].get("database"), errors=env.get("errors"))
    # A -> B: mutation, applied by B
    env, ms = post(a_db, pa, "scan_ladybug", {"scope": {"project": "kp-b"}, "sources": ["tool.py"]})
    step("a_routes_mutation_to_b", env["outcome"] == "completed" and env["data"]["database"] == "kp-b.lbdb", ms=ms, receipt=env["data"].get("receipt", {}).get("sources"))
    env, _ = post(b_db, pb, "search_ladybug", {"scope": {"project": "kp-b"}, "method": "structural", "query": "tool.py", "options": {"limit": 5}})
    step("mutation_visible_at_b", env["outcome"] in ("completed", "partial") and len(env["data"]["results"]) > 0)
    # Reciprocal concurrent routing: 8 calls each way at once must all complete (no deadlock).
    with concurrent.futures.ThreadPoolExecutor(16) as ex:
        fs = [ex.submit(post, a_db, pa, "status_ladybug", {"scope": {"project": "kp-b"}, "mode": "summary"}) for _ in range(8)]
        fs += [ex.submit(post, b_db, pb, "status_ladybug", {"scope": {"project": "jitk-a2a"}, "mode": "summary"}) for _ in range(8)]
        envs = [f.result(timeout=120)[0] for f in fs]
    outs = [e["outcome"] for e in envs]
    step("reciprocal_concurrent", outs.count("completed") == 16 and all("routed_via" in e["data"] for e in envs)
         and [e["data"]["database"] for e in envs] == ["kp-b.lbdb"] * 8 + ["jitk-a2a.lbdb"] * 8, outcomes=outs)
    # No owner token ever appears in a routed answer (forwarding uses it only as a request header).
    tokens = [open(d + ".mcp-token").read().strip() for d in (a_db, b_db)]
    step("no_token_in_any_result", all(t not in r for t in tokens for r in replies), replies_checked=len(replies))
    # Owner B gone: A reports the database unavailable/busy honestly and never opens it while B's lock... (B exits, lock released)
    B.send_signal(signal.SIGTERM); B.wait(timeout=30)
    step("b_endpoint_removed_on_exit", not os.path.exists(b_db + ".mcp-endpoint"))
    env, _ = post(a_db, pa, "status_ladybug", {"scope": {"project": "kp-b"}, "mode": "summary"})
    step("a_opens_kp_b_when_no_owner", env["outcome"] == "completed" and "routed_via" not in env["data"], database=env["data"].get("database"))
finally:
    for p in (A, B):
        if p.poll() is None: p.send_signal(signal.SIGTERM); p.wait(timeout=30)
    shutil.rmtree(tmp, ignore_errors=True)
json.dump(evidence, open(OUT, "w"), indent=1)
sys.exit(0 if all(s["ok"] for s in evidence["steps"]) else 1)
