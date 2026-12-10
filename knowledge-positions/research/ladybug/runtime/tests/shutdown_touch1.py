"""Review F5: owner shutdown while background touch 1 runs, then restart. Disposable copies only.

1. A database kp-t (anchor of its own hosted owner) admits a corpus large enough that touch 1
   takes several batches; SIGTERM arrives while the worker state is "running".
2. The owner must exit within the drain window, stopping touch 1 at a batch boundary.
3. Read-only consistency (cargo test touch1_consistency): no position is half-written, and some
   are still pending (it really stopped mid-way).
4. Restart: touch 1 resumes on its own (trigger owner_start) and completes; consistency again,
   with nothing pending.

Usage: python shutdown_touch1.py BINARY ANCHOR_DB_COPY CORPUS(dir or file:file:...) RUNTIME_DIR CARGO_TARGET_DIR OUT.json
"""
import json, os, re, shutil, signal, socket, subprocess, sys, tempfile, time, urllib.request, hashlib

BIN, SRC, CORPUS, RUNTIME, TGT, OUT = sys.argv[1:7]
tmp = tempfile.mkdtemp(prefix="jitk-f5-")
home = os.path.join(tmp, "home")
anchor = os.path.join(home, "databases", "jitk-a2a", "jitk-a2a.lbdb")
os.makedirs(os.path.dirname(anchor)); shutil.copy2(SRC, anchor)
# CORPUS: a directory, or several files joined by ':' (copied flat).
originals = os.path.join(tmp, "originals")
if os.path.isdir(CORPUS): shutil.copytree(CORPUS, originals)
else:
    os.makedirs(originals)
    for f in CORPUS.split(":"): shutil.copy2(f, originals)
base = {**os.environ, "JITK_HOME": home, "JITK_MCP_WORKSPACE": "1"}
evidence = {"binary": os.path.abspath(BIN), "corpus": os.path.abspath(CORPUS), "steps": []}

def step(name, ok, **kw):
    kw.update(step=name, ok=bool(ok)); evidence["steps"].append(kw); print(json.dumps(kw)[:400])

init = {"jsonrpc": "2.0", "id": 0, "method": "initialize", "params": {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "f5", "version": "0"}}}
r = subprocess.run([BIN, "mcp"], env={**base, "JITK_DB": anchor}, capture_output=True, text=True, timeout=300,
    input=json.dumps(init) + "\n" + json.dumps({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": "native_create_database_ladybug", "arguments": {"name": "kp-t", "confirm": True, "root": originals}}}) + "\n")
db = os.path.join(home, "databases", "kp-t", "kp-t.lbdb")
step("setup", os.path.isfile(db))

def free_port():
    s = socket.socket(); s.bind(("127.0.0.1", 0)); p = s.getsockname()[1]; s.close(); return p
port = free_port()

def start():
    if os.path.exists(db + ".mcp-endpoint"): os.remove(db + ".mcp-endpoint")
    p = subprocess.Popen([BIN, "shared-service", str(port)], env={**base, "JITK_DB": db}, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, text=True)
    deadline = time.monotonic() + 60
    while time.monotonic() < deadline and not os.path.exists(db + ".mcp-endpoint"): time.sleep(0.05)
    return p

def call(name, args):
    body = json.dumps({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": name, "arguments": args}}).encode()
    req = urllib.request.Request(f"http://127.0.0.1:{port}/mcp", body, {"Authorization": "Bearer " + open(db + ".mcp-token").read().strip(),
        "X-JITK-Database-Binding": hashlib.sha256(os.path.realpath(db).encode()).hexdigest(), "Content-Type": "application/json",
        "Accept": "application/json, text/event-stream", "MCP-Protocol-Version": "2025-06-18"})
    return json.loads(urllib.request.urlopen(req, timeout=600).read())["result"]["structuredContent"]

def worker():
    return call("status_ladybug", {"scope": {"project": "kp-t"}, "mode": "summary"})["data"].get("deterministic_enrichment") or {}

def consistency():
    out = subprocess.run(["cargo", "test", "--release", "touch1_consistency", "--", "--ignored", "--nocapture"], cwd=RUNTIME,
                         env={**os.environ, "CARGO_TARGET_DIR": TGT, "JITK_MEASURE_DB": db}, capture_output=True, text=True, timeout=1800).stdout
    m = re.search(r"CONSISTENCY (\{.*\})", out)
    return json.loads(m.group(1)) if m else {"error": out[-500:]}

owner = start()
scan = call("scan_ladybug", {"scope": {"project": "kp-t"}, "sources": ["."]})
admitted = scan["data"]["receipt"].get("admitted")
state, t = {}, time.monotonic()
while time.monotonic() - t < 120:
    state = worker()
    if state.get("state") == "running" and state.get("trigger") == "scan" or state.get("state") in ("completed", "partial", "failed"): break
    time.sleep(0.05)
step("touch1_running_before_sigterm", state.get("state") == "running", admitted=admitted, worker=state)
t0 = time.monotonic(); owner.send_signal(signal.SIGTERM)
try: rc = owner.wait(timeout=60); exit_s = round(time.monotonic() - t0, 3)
except subprocess.TimeoutExpired: owner.kill(); rc, exit_s = None, None
log = owner.stderr.read()
step("exit_within_drain_window", rc == 0 and exit_s is not None and exit_s <= 12, exit_code=rc, exit_seconds=exit_s,
     touch1_line=[l for l in log.splitlines() if "touch 1" in l])
c1 = consistency()
# Whole batches only: completed positions are a multiple of the batch size (each batch is one
# transaction and the stop came mid-run), and no derived edge hangs off a still-pending position.
step("no_partial_commit_after_stop", c1.get("half_written") == 0 and c1.get("pending", 0) > 0 and c1.get("complete", -1) >= 0
     and c1["pending"] + c1["complete"] == c1["active"] and c1["complete"] % c1["batch_size"] == 0 and c1.get("derived_edges_on_pending") == 0, consistency=c1)

owner = start()
t = time.monotonic()
while time.monotonic() - t < 600:
    state = worker()
    if state.get("trigger") == "owner_start" and state.get("state") in ("completed", "partial", "failed", "no_op"): break
    time.sleep(0.2)
step("touch1_resumes_after_restart", state.get("trigger") == "owner_start" and state.get("state") == "completed" and state.get("affected", 0) > 0, worker=state)
owner.send_signal(signal.SIGTERM); owner.wait(timeout=60)
c2 = consistency()
step("complete_and_consistent_after_resume", c2.get("half_written") == 0 and c2.get("pending") == 0 and c2.get("complete") == c2.get("active")
     and c2.get("derived_edges_on_pending") == 0 and c2.get("derived_edges", -1) >= c1.get("derived_edges", 0), consistency=c2)
shutil.rmtree(tmp, ignore_errors=True)
json.dump(evidence, open(OUT, "w"), indent=1)
sys.exit(0 if all(s["ok"] for s in evidence["steps"]) else 1)
