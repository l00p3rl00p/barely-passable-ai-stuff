"""Gateway-independence lifecycle check, run against the real binary on a disposable DB copy.

Proves, by execution, the upgrade contract:
  1. the owner (shared-service) serves while a client (shared-proxy, as Agent Gateway uses it) is attached;
  2. SIGTERM with a client connection held open exits within the bounded drain window;
  3. while the owner is down, the proxy stays alive and answers "temporarily unavailable";
  4. after the owner restarts, the same proxy process serves again with no client restart.

Usage: python lifecycle.py BINARY DB_COPY OUT.json
Never point DB_COPY at a live database: the script copies it to a temp dir first.
"""
import json, os, shutil, signal, socket, subprocess, sys, tempfile, time

BIN, SRC, OUT = sys.argv[1], sys.argv[2], sys.argv[3]
tmp = tempfile.mkdtemp(prefix="jitk-lifecycle-")
db = os.path.join(tmp, os.path.basename(SRC))
shutil.copytree(SRC, db) if os.path.isdir(SRC) else shutil.copy2(SRC, db)
for ext in (".wal",):
    if os.path.exists(SRC + ext): shutil.copy2(SRC + ext, db + ext)

def free_port():
    s = socket.socket(); s.bind(("127.0.0.1", 0)); p = s.getsockname()[1]; s.close(); return p

port = free_port()
# Workspace mode with a disposable home: the touch-1 step below creates its own small database.
env = {**os.environ, "JITK_DB": db, "JITK_MCP_WORKSPACE": "1", "JITK_HOME": os.path.join(tmp, "home")}
evidence = {"port": port, "source_database": os.path.abspath(SRC), "binary": os.path.abspath(BIN), "steps": []}

def step(name, **kw):
    kw["step"] = name; kw["t"] = round(time.monotonic(), 3); evidence["steps"].append(kw); print(json.dumps(kw))

def start_owner():
    p = subprocess.Popen([BIN, "shared-service", str(port)], env=env, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE)
    deadline = time.monotonic() + 30
    while time.monotonic() < deadline:
        try: socket.create_connection(("127.0.0.1", port), 0.2).close(); return p
        except OSError: time.sleep(0.1)
    raise SystemExit("owner did not listen")

# One long-lived proxy process: this is the gateway's view of Ladybug.
proxy = subprocess.Popen([BIN, "shared-proxy", str(port)], env=env, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True, bufsize=1)
mid = 0
def call(method, params=None):
    global mid; mid += 1
    proxy.stdin.write(json.dumps({"jsonrpc": "2.0", "id": mid, "method": method, "params": params or {}}) + "\n"); proxy.stdin.flush()
    return json.loads(proxy.stdout.readline())

owner = start_owner()
r = call("initialize", {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "lifecycle", "version": "0"}})
step("initialize", ok="result" in r, server=r.get("result", {}).get("serverInfo"))
r = call("tools/call", {"name": "status_ladybug", "arguments": {"scope": {"project": "jitk-a2a"}, "mode": "summary"}})
step("status_before", ok="result" in r and not r["result"].get("isError"), reply=str(r)[:300])

# Hold an idle client connection open on the owner (the gateway-style keepalive that blocked the old owner).
# Authorized (token + database binding), so the owner admits it as in-flight work and the drain must
# bound it; an unauthorized one is rejected at once and would not exercise the drain.
token = open(db + ".mcp-token").read().strip()
binding = r["result"]["structuredContent"]["data"]["database_binding"]
held = socket.create_connection(("127.0.0.1", port))
held.sendall(("POST /mcp HTTP/1.1\r\nHost: 127.0.0.1\r\nAuthorization: Bearer %s\r\nX-JITK-Database-Binding: %s\r\n"
              "Accept: application/json, text/event-stream\r\nContent-Type: application/json\r\nContent-Length: 100000\r\n\r\n{" % (token, binding)).encode())  # incomplete body: held in flight
t0 = time.monotonic(); owner.send_signal(signal.SIGTERM)
# A new request arriving during the drain must be refused promptly, not left hanging until exit.
time.sleep(1.0); t1 = time.monotonic()
r = call("tools/call", {"name": "status_ladybug", "arguments": {"scope": {"project": "jitk-a2a"}, "mode": "summary"}})
mid_s = round(time.monotonic() - t1, 3)
step("new_request_during_drain", refused=bool(r.get("error")), seconds=mid_s, prompt=mid_s < 2, error=r.get("error"))
try: rc = owner.wait(timeout=30); exit_s = round(time.monotonic() - t0, 3)
except subprocess.TimeoutExpired: owner.kill(); rc, exit_s = None, None
step("sigterm_with_open_connection", exit_code=rc, exit_seconds=exit_s, within_drain=exit_s is not None and exit_s <= 12)
held.close()

r = call("tools/call", {"name": "status_ladybug", "arguments": {"scope": {"project": "jitk-a2a"}, "mode": "summary"}})
step("call_while_owner_down", proxy_alive=proxy.poll() is None, error=r.get("error"))

owner = start_owner()
r = call("tools/call", {"name": "status_ladybug", "arguments": {"scope": {"project": "jitk-a2a"}, "mode": "summary"}})
step("call_after_restart", same_proxy_pid=proxy.pid, ok="result" in r and not r["result"].get("isError"), reply=str(r)[:300])

# Binding gate on the real owner: a token alone must not be enough (no header and a wrong header are
# both refused); the exact binding is served.
import urllib.request, urllib.error
def raw(bind):
    h = {"Authorization": "Bearer " + token, "Accept": "application/json, text/event-stream", "Content-Type": "application/json"}
    if bind is not None: h["X-JITK-Database-Binding"] = bind
    body = json.dumps({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": "status_ladybug", "arguments": {"scope": {"project": "jitk-a2a"}, "mode": "summary"}}}).encode()
    try:
        r = urllib.request.urlopen(urllib.request.Request("http://127.0.0.1:%d/mcp" % port, body, h), timeout=30)
        return {"http": r.status, "body": r.read().decode()[:400]}
    except urllib.error.HTTPError as e: return {"http": e.code, "body": e.read().decode()[:160]}
cases = {"no_binding": raw(None), "wrong_binding": raw("0" * 64), "exact_binding": raw(binding)}
step("binding_gate", cases=cases, ok=cases["no_binding"]["http"] == 409 and "X-JITK-Database-Binding" in cases["no_binding"]["body"]
     and cases["wrong_binding"]["http"] == 409 and cases["exact_binding"]["http"] == 200 and '"result"' in cases["exact_binding"]["body"] and 'outcome' in cases["exact_binding"]["body"])

# Automatic touch 1 when hosted (lifecycle.md:70): a scan through the HTTP owner reaches touch 1
# with no explicit enrich call. The scan receipt says it is pending or running; status reports it.
originals = os.path.join(tmp, "touch1-originals")
shutil.copytree(os.path.join(os.path.dirname(os.path.abspath(__file__)), "fixtures", "parsers-originals"), originals)
def tool(name, args):
    r = call("tools/call", {"name": name, "arguments": args}); return r.get("result", {}).get("structuredContent") or r
tool("native_create_database_ladybug", {"name": "kp-touch1", "root": originals, "confirm": True})
sc = {"project": "kp-touch1"}
scan = tool("scan_ladybug", {"scope": sc})
queued = (scan.get("data", {}).get("receipt", {}).get("deterministic_enrichment") or {}).get("state")
# SDF-1.3: answers while background enrichment has not finished. Ask right after the scan, then
# read the worker state; after the worker completes, ask again: the answers must be identical.
cq = {"kind": "count", "query": "tool.py", "method": "structural"}
early_count = tool("answer_ladybug", {"scope": sc, "question": cq})
early_state = (tool("status_ladybug", {"scope": sc, "mode": "summary"}).get("data", {}).get("deterministic_enrichment") or {}).get("state")
deadline = time.monotonic() + 120; st = {}
while time.monotonic() < deadline:
    st = tool("status_ladybug", {"scope": sc, "mode": "summary"}).get("data", {})
    if (st.get("deterministic_enrichment") or {}).get("state") in ("completed", "no_op", "partial", "failed"): break
    time.sleep(0.5)
de = st.get("deterministic_enrichment") or {}
touch1 = (st.get("status", {}).get("records", {}).get("by_touch") or {}).get("1", 0)
late_count = tool("answer_ladybug", {"scope": sc, "question": cq})
ans = lambda r: (r.get("data") or {}).get("answer")
step("sdf13_answer_during_background_enrichment", early_outcome=early_count.get("outcome"), early_answer=ans(early_count),
     worker_state_after_early_answer=early_state, late_outcome=late_count.get("outcome"), late_answer=ans(late_count),
     ok=early_count.get("outcome") == "completed" and early_state in ("pending", "running")
        and ans(early_count) is not None and ans(early_count) == ans(late_count) and (ans(early_count) or {}).get("value", 0) > 0)
step("automatic_touch1_after_hosted_scan", scan_outcome=scan.get("outcome"), receipt_state=queued, worker=de, touch1_positions=touch1,
     ok=queued in ("pending", "running") and de.get("state") in ("completed", "partial") and de.get("affected", 0) > 0 and touch1 > 0)

# N2: a JSON original nested 200000 arrays deep once held the owner near 190% CPU for minutes.
# Admission bounds the work per source (positioned bytes of the native tree); the scan reports a
# typed source_limit_exceeded for that source and continues, and a second client attached to the
# same owner is answered during and after the scan.
import threading
deep = os.path.join(tmp, "deep-originals"); os.makedirs(deep)
open(os.path.join(deep, "deep.json"), "w").write("[" * 200000 + "]" * 200000)
open(os.path.join(deep, "note.md"), "w").write("# Note\n\nA normal source next to the hostile one.\n")
tool("native_create_database_ladybug", {"name": "kp-deep", "root": deep, "confirm": True})
other = subprocess.Popen([BIN, "shared-proxy", str(port)], env=env, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True, bufsize=1)
answers, stop = [], threading.Event()
def poll():
    i = 0
    while not stop.is_set():
        i += 1; t0 = time.monotonic()
        other.stdin.write(json.dumps({"jsonrpc": "2.0", "id": i, "method": "tools/call", "params": {"name": "status_ladybug", "arguments": {"scope": {"project": "kp-touch1"}, "mode": "summary"}}}) + "\n"); other.stdin.flush()
        r = json.loads(other.stdout.readline()); answers.append((t0, time.monotonic() - t0, "result" in r and not r["result"].get("isError")))
th = threading.Thread(target=poll); th.start()
time.sleep(0.5); t_scan = time.monotonic()
dscan = tool("scan_ladybug", {"scope": {"project": "kp-deep"}})
t_done = time.monotonic(); time.sleep(0.5); stop.set(); th.join(timeout=30)
after = tool("status_ladybug", {"scope": {"project": "kp-deep"}, "mode": "summary"})
srcs = {r.get("key"): r for r in dscan.get("data", {}).get("receipt", {}).get("sources", [])}
during = [a for a in answers if t_scan <= a[0] <= t_done]
step("bounded_deep_json_owner_responsive", scan_outcome=dscan.get("outcome"), scan_seconds=round(t_done - t_scan, 3),
     deep=srcs.get("deep.json"), note_status=(srcs.get("note.md") or {}).get("status"), other_client_answers=len(answers),
     answers_during_scan=len(during), max_answer_seconds=round(max((a[1] for a in answers), default=0), 3),
     all_answers_ok=all(a[2] for a in answers), after_ok=after.get("outcome") == "completed",
     ok=dscan.get("outcome") == "partial" and str((srcs.get("deep.json") or {}).get("error", "")).startswith("source_limit_exceeded")
        and (srcs.get("note.md") or {}).get("status") == "admitted" and len(answers) > 0 and all(a[2] for a in answers) and after.get("outcome") == "completed")
other.stdin.close(); other.wait(timeout=10)

owner.send_signal(signal.SIGTERM); owner.wait(timeout=30)
proxy.stdin.close(); proxy.wait(timeout=10)
s = evidence["steps"]
evidence["passed"] = bool(s[0]["ok"] and s[1]["ok"] and s[2]["refused"] and s[2]["prompt"] and s[3]["within_drain"] and s[4]["proxy_alive"] and s[4]["error"] and s[5]["ok"] and s[6]["ok"] and s[7]["ok"] and s[8]["ok"])
json.dump(evidence, open(OUT, "w"), indent=1)
shutil.rmtree(tmp)
print("PASSED" if evidence["passed"] else "FAILED")
sys.exit(0 if evidence["passed"] else 1)
