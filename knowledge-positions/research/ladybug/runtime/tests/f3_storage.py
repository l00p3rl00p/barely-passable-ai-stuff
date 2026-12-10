"""Review F3 storage measurement, stamped: the pinned A2A paper admitted in reference mode by the
last binary before the layout change (OLD) and by this binary (NEW), each into a fresh disposable
JITK_HOME; then read-only Cypher sums (cargo test storage_measure). The text must be stored once
(no literal lexical or name bytes on positions) and the total stored text must shrink.

Usage: python f3_storage.py OLD_BIN NEW_BIN ANCHOR_DB_COPY ORIGINALS_DIR RUNTIME_DIR CARGO_TARGET_DIR OUT.json
"""
import json, os, re, shutil, subprocess, sys, tempfile, hashlib

OLD, NEW, SRC, ORIG, RUNTIME, TGT, OUT = sys.argv[1:8]
URL = "https://raw.githubusercontent.com/l00p3rl00p/barely-passable-ai-stuff/619967d69283f9cec844affeabcf95025f01371a/knowledge-positions/research/A2A-PAPER-II-TEMPORAL-IMPLEMENTATION.md"
tmp = tempfile.mkdtemp(prefix="jitk-f3-")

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

def measure(binary, name):
    home = os.path.join(tmp, name); a = os.path.join(home, "databases", "jitk-a2a", "jitk-a2a.lbdb")
    os.makedirs(os.path.dirname(a)); shutil.copy2(SRC, a)
    r = stdio_calls(binary, {**os.environ, "JITK_HOME": home, "JITK_DB": a, "JITK_MCP_WORKSPACE": "1"},
                    [("native_create_database_ladybug", {"name": "kp-meas", "confirm": True, "root": ORIG}),
                     ("scan_ladybug", {"scope": {"project": "kp-meas"}, "sources": [URL], "source_mode": "reference"})])
    db = os.path.join(home, "databases", "kp-meas", "kp-meas.lbdb")
    out = subprocess.run(["cargo", "test", "--release", "storage_measure", "--", "--ignored", "--nocapture"], cwd=RUNTIME,
                         env={**os.environ, "CARGO_TARGET_DIR": TGT, "JITK_MEASURE_DB": db}, capture_output=True, text=True, timeout=1800).stdout
    m = json.loads(re.search(r"MEASURE (\{.*\})", out).group(1)); m.pop("database", None)
    m["scan_outcome"] = r[1]["outcome"]; m["binary_sha256"] = hashlib.sha256(open(binary, "rb").read()).hexdigest()
    return m

b, a = measure(OLD, "before"), measure(NEW, "after")
lit = lambda m: sum(int(r[2]) + int(r[3]) for r in m["per_source"])
text = lambda m: sum(int(r[1]) for r in m["stored_text"])
summary = {"literal_text_bytes_on_positions": {"before": lit(b), "after": lit(a)}, "stored_source_text_bytes": {"before": text(b), "after": text(a)},
           "total_text_bytes": {"before": lit(b) + text(b), "after": lit(a) + text(a)}, "lbdb_file_bytes": {"before": b["file_bytes"]["lbdb"], "after": a["file_bytes"]["lbdb"]},
           "positions": {"before": sum(int(r[1]) for r in b["per_source"]), "after": sum(int(r[1]) for r in a["per_source"])}}
steps = [{"step": "both_admitted", "ok": b["scan_outcome"] == "completed" and a["scan_outcome"] == "completed"},
         {"step": "same_positions", "ok": summary["positions"]["before"] == summary["positions"]["after"] > 0},
         {"step": "text_stored_once", "ok": lit(a) == 0 and text(a) > 0},
         {"step": "total_text_smaller", "ok": lit(a) + text(a) < lit(b) + text(b)}]
shutil.rmtree(tmp, ignore_errors=True)
json.dump({"check": "review F3 reference-mode storage, same corpus before and after", "before": b, "after": a, "summary": summary, "steps": steps}, open(OUT, "w"), indent=1)
print(json.dumps(summary))
sys.exit(0 if all(s["ok"] for s in steps) else 1)
