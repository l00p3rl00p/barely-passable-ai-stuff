"""Review F3 compatibility: a reference-mode database written by the binary BEFORE b6aaa9c (literal
lexical on every position, no stored text) must read correctly with the new binary, exactly as the
same source admitted by the new binary (text once, spans) reads.

Both databases admit the pinned A2A paper in reference mode (OLD_BIN and NEW_BIN respectively);
both are then read with NEW_BIN only: lexical search, structural search, get of every hit,
(native storage fields excepted: since native-ingestion.md:32 the current layout also stores the
observation, asserted separately as native_observation_layout)
resolve, export_okf. Every answer must be equal between the two layouts (ids, values, spans,
resolved bytes, exported records). Network: raw.githubusercontent.com at a pinned commit.

Usage: python legacy_layout.py OLD_BIN NEW_BIN ANCHOR_DB_COPY ORIGINALS_DIR OUT.json
"""
import json, os, shutil, subprocess, sys, tempfile

OLD, NEW, SRC, ORIG, OUT = sys.argv[1:6]
URL = "https://raw.githubusercontent.com/l00p3rl00p/barely-passable-ai-stuff/619967d69283f9cec844affeabcf95025f01371a/knowledge-positions/research/A2A-PAPER-II-TEMPORAL-IMPLEMENTATION.md"
KEY = "remote/d0580f56ea0dcc077be78a29bd383289c5260585dd2e7d66b0fe30ec9293a505/A2A-PAPER-II-TEMPORAL-IMPLEMENTATION.md"
tmp = tempfile.mkdtemp(prefix="jitk-legacy-")
init = {"jsonrpc": "2.0", "id": 0, "method": "initialize", "params": {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "legacy", "version": "0"}}}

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

def session(binary, home, db, calls):
    return stdio_calls(binary, {**os.environ, "JITK_HOME": home, "JITK_DB": db, "JITK_MCP_WORKSPACE": "1"}, calls)

def build(binary, name):
    home = os.path.join(tmp, name); anchor = os.path.join(home, "databases", "jitk-a2a", "jitk-a2a.lbdb")
    os.makedirs(os.path.dirname(anchor)); shutil.copy2(SRC, anchor)
    r = session(binary, home, anchor, [("native_create_database_ladybug", {"name": "kp-ref", "confirm": True, "root": ORIG}),
                                        ("scan_ladybug", {"scope": {"project": "kp-ref"}, "sources": [URL], "source_mode": "reference"})])
    return home, anchor, r[1]["outcome"]

sc = {"project": "kp-ref"}
def read(home, anchor):
    """All reads with the NEW binary."""
    first = session(NEW, home, anchor, [("search_ladybug", {"scope": sc, "method": "lexical", "query": "temporal", "options": {"limit": 200}}),
                                        ("search_ladybug", {"scope": sc, "method": "structural", "query": KEY, "options": {"limit": 200}})])
    ids = sorted({r["id"] for r in first[0]["data"]["results"]} | {r["id"] for r in first[1]["data"]["results"][:40]})
    spanned = [r["id"] for r in first[1]["data"]["results"] if r["location"]["span"] and r["kind"] != "source"][:5]
    rest = session(NEW, home, anchor, [("get_ladybug", {"scope": sc, "id": i}) for i in ids] +
                   [("resolve_ladybug", {"scope": sc, "id": i}) for i in spanned] + [("export_okf_ladybug", {"scope": sc, "ids": ids[:20]})])
    gets, resolves, export = rest[:len(ids)], rest[len(ids):len(ids) + len(spanned)], rest[-1]
    norm = lambda e: {k: e["data"].get(k) for k in ("record",)}
    return {"lexical_ids": [r["id"] for r in first[0]["data"]["results"]], "structural_ids": [r["id"] for r in first[1]["data"]["results"]],
            "gets": {i: norm(g) for i, g in zip(ids, gets)}, "get_outcomes": [g["outcome"] for g in gets],
            "resolves": [(r["outcome"], r["data"].get("source", {}).get("bytes_base64")) for r in resolves],
            # The database binding hashes each database's own file path, so it differs by construction.
            "export": {"outcome": export["outcome"], "errors": export.get("errors"), "data": {k: v for k, v in export["data"].items() if k not in ("database_binding",)}}}

evidence = {"old_binary": os.path.abspath(OLD), "new_binary": os.path.abspath(NEW), "steps": []}
def step(name, ok, **kw):
    kw.update(step=name, ok=bool(ok)); evidence["steps"].append(kw); print(json.dumps(kw)[:300])

lh, la, lo = build(OLD, "legacy"); nh, na, no = build(NEW, "current")
step("built_both_layouts", lo == "completed" and no == "completed", legacy_scan=lo, current_scan=no)
L, N = read(lh, la), read(nh, na)
# native-ingestion.md:32 (after F3): the current layout stores the complete native observation in
# reference mode too, so its storage label and exported observation asset differ from the legacy
# layout BY DESIGN. That difference is asserted on its own (native_observation_layout); every other
# served value (ids, names, lexical values, spans, hashes, relations, resolved bytes) must still be equal.
def strip_native(v):
    if isinstance(v, dict): return {k: strip_native(x) for k, x in v.items() if k not in ("native", "native_payload", "native_sha256") and not k.startswith("references/native/")}
    if isinstance(v, list): return [strip_native(x) for x in v if not (isinstance(x, dict) and x.get("id") == "native-observation") and not (isinstance(x, str) and "/references/native/" in x)]
    if isinstance(v, str) and v.startswith("---\n") and "\n---" in v[4:]:
        head, _, rest = v[4:].partition("\n---")
        try: return {"frontmatter": strip_native(json.loads(head)), "body": rest}
        except ValueError: return v
    return v
lg = [g["record"]["native"] for g in L["gets"].values()]; ng = [g["record"]["native"] for g in N["gets"].values()]
step("native_observation_layout", {n.get("storage") for n in lg} == {"external-reference-v1"} and {n.get("storage") for n in ng} == {"native-typed-v1"}
     and all(n.get("observation_id") == m.get("observation_id") for n, m in zip(lg, ng)),
     legacy_storage=sorted({n.get("storage") for n in lg}), current_storage=sorted({n.get("storage") for n in ng}),
     meaning="legacy reference rows kept no observation; current reference rows store the complete observation once (same observation id)")
L["gets"], N["gets"] = strip_native(L["gets"]), strip_native(N["gets"])
L["export"], N["export"] = strip_native(L["export"]), strip_native(N["export"])
step("lexical_search_equal", L["lexical_ids"] == N["lexical_ids"] and len(L["lexical_ids"]) > 0, hits=len(L["lexical_ids"]))
step("structural_search_equal", L["structural_ids"] == N["structural_ids"] and len(L["structural_ids"]) > 0, hits=len(L["structural_ids"]))
step("get_equal", L["gets"] == N["gets"] and set(L["get_outcomes"]) == {"completed"} and all(g["record"]["values"].get("lexical") is not None or g["record"]["kind"] == "source" for g in L["gets"].values()),
     records=len(L["gets"]), differing=[i for i in L["gets"] if L["gets"][i] != N["gets"].get(i)][:3])
step("resolve_equal", L["resolves"] == N["resolves"] and all(o == "completed" and b for o, b in L["resolves"]), resolved=len(L["resolves"]))
def diff(a, b, path=""):
    if type(a) != type(b): return [path]
    if isinstance(a, dict): return [d for k in sorted(set(a) | set(b)) for d in diff(a.get(k), b.get(k), f"{path}.{k}")]
    if isinstance(a, list): return [path] if len(a) != len(b) else [d for i, (x, y) in enumerate(zip(a, b)) for d in diff(x, y, f"{path}[{i}]")]
    return [] if a == b else [path]
step("export_equal", L["export"] == N["export"] and L["export"]["outcome"] == "completed", outcome=L["export"]["outcome"], current_outcome=N["export"]["outcome"], errors=[L["export"]["data"].get("errors"), N["export"].get("errors")], differing=diff(L["export"], N["export"])[:10])
shutil.rmtree(tmp, ignore_errors=True)
json.dump(evidence, open(OUT, "w"), indent=1)
sys.exit(0 if all(s["ok"] for s in evidence["steps"]) else 1)
