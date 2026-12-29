"""Scratch: give one stored source to the Release 3 writer on branch r3-rescan, with before/after snapshots.
Usage: rescan.py trial SHA8 SHA8 | rescan.py batch"""
import hashlib, json, math, os, pathlib, subprocess, sys, time
from og import q, mcp, HELPER
M = pathlib.Path(__file__).resolve().parent; S = M.parent
BRANCH = "r3-rescan"
BIN = M / "bin/jitk-universal-extractor-macos-arm64"
SPACE = "ladybug-model2vec-0.11.0-e894d7bca4ea79148bc7294370eae5b1fee1e0deff4dad689c3e9729b41802b4"

def originals():
    """(authority, source_id) -> (bytes path, recorded version) for every original found by sha256."""
    d = json.load(open(M / "inv.json")); o = json.load(open(M / "originals.json")); more = json.load(open(M / "more.json"))
    found = {f[0]: f[1] for f in o["found"]}; found.update(more)
    out = {("jitk-knowledge", s["s"]): (found[s["s"]], s["v"]) for s in d["sources"] if s["a"] == "jitk-knowledge" and s["s"] in found}
    # Test sources. An absolute source key is read where it is; the others come from extra.json.
    extra = json.load(open(M / "extra.json"))
    for s in d["sources"]:
        if s["a"] in ("release3-proof", "r3scratch") and s["s"] in extra: out[(s["a"], s["s"])] = (extra[s["s"]], s["v"])
    return out

def stage(key, where, version):
    """A private copy under the recorded relative address; refused unless its sha256 is the recorded version."""
    if key.startswith("/"):  # recorded under its own absolute path: check it, write nothing
        assert where == key and "sha256:" + hashlib.sha256(pathlib.Path(key).read_bytes()).hexdigest() == version, ("original differs, not written", key)
        return
    dest = M / "src" / key; assert dest.resolve().is_relative_to((M / "src").resolve()); dest.parent.mkdir(parents=True, exist_ok=True)
    if where.startswith("git:"):
        _, repo, blob, _ = where.split(":", 3)
        data = subprocess.run(["git", "-C", repo, "cat-file", "blob", blob], capture_output=True, check=True).stdout
    else: data = pathlib.Path(where).read_bytes()
    assert "sha256:" + hashlib.sha256(data).hexdigest() == version, ("original differs, not written", key)
    dest.write_bytes(data)

def write(authority, key):
    entry = json.loads((BIN / "storages.example.json").read_text())["mcpServers"]["omnigraph"]["write"]
    listing = M / "storages.json"
    listing.write_text(json.dumps({"mcpServers": {"omnigraph": {"url": "http://127.0.0.1:8765/mcp", "headersHelper": HELPER, "timeout": 120000,
        "write": dict(entry, arguments={"graph": "knowledge", "branch": BRANCH})}}}))
    env = {"HOME": os.environ["HOME"], "TMPDIR": str(M / "tmp"), "PATH": "/usr/bin:/bin:/usr/sbin:/sbin", "LANG": "en_US.UTF-8",
           "HF_HUB_CACHE": str(S / "r3-mac/models/huggingface"), "HF_HUB_OFFLINE": "1", "JITK_VECTOR_SPACE": SPACE,
           "JITK_STORAGE": "omnigraph", "JITK_STORAGES": str(listing), "JITK_AUTHORITY": authority, "JITK_PARSER": "xberg-1.1.0",
           "JITK_PARSER_CONFIG": str(BIN / "xberg.toml"), "JITK_OKF_FRONTMATTER": "type: Document"}
    r = subprocess.run([str(BIN / "jitk-universal-extractor"), key], env=env, cwd=M / "src", capture_output=True, text=True, timeout=900)
    return r.returncode, (r.stdout + ("\nSTDERR: " + r.stderr[-1500:] if r.stderr.strip() else "")).strip()

FIELDS = ("status", "kind", "start_byte", "end_byte", "span_sha256", "enrichment_touches", "enrichment", "generated_at", "source_version_sha256", "vector_model2vec_256_status")

def snap(authority, key, branch, vectors=True):
    rows, last = {}, ""
    cols = ", ".join("$k.%s as %s" % (f, f) for f in FIELDS) + (", $k.vector_model2vec_256 as vec" if vectors else "")
    while True:
        r = q('query s($a: String, $s: String, $l: String) { match { $k: KnowledgeItem { owner_namespace: $a, source_id: $s } $k.@id > $l } return { $k.@id as id, %s } order { id } limit 8 }' % cols, {"a": authority, "s": key, "l": last}, branch)
        if not r: return rows
        for x in r: rows[x.pop("id")] = x
        last = r[-1].get("id") or max(rows)

def edges(authority, key, branch):
    r = q('query e($a: String, $s: String) { match { $k: KnowledgeItem { owner_namespace: $a, source_id: $s } $k relationship $b } return { count($b) as n } }', {"a": authority, "s": key}, branch)
    return r[0]["n"] if r else 0

def compare(before, after):
    new, gone = set(after) - set(before), set(before) - set(after)
    changed = {f: sum(1 for i in set(before) & set(after) if before[i].get(f) != after[i].get(f)) for f in FIELDS}
    vec = [after[i]["vec"] for i in after if after[i].get("vec")]
    norms = [math.sqrt(sum(x * x for x in v)) for v in vec]
    spans = {(r.get("kind"), r.get("start_byte"), r.get("end_byte")) for r in before.values() if r.get("start_byte") is not None}
    return {"rows_before": len(before), "rows_after": len(after), "gone": sorted(gone), "new": sorted(new),
            "new_at_an_old_span": sum((after[i].get("kind"), after[i].get("start_byte"), after[i].get("end_byte")) in spans for i in new),
            "changed": {k: v for k, v in changed.items() if v}, "vectors_before": sum(bool(r.get("vec")) for r in before.values()), "vectors_after": len(vec),
            "norm_min_max": [round(min(norms), 4), round(max(norms), 4)] if norms else None,
            "span_digest_replaced": sum(bool(before[i].get("span_sha256")) and before[i].get("span_sha256") != after[i].get("span_sha256") for i in set(before) & set(after)),
            "deprecated_after": sum(r["status"] != "stable" for r in after.values())}

def one(authority, key, where, version):
    stage(key, where, version)
    before, eb = snap(authority, key, BRANCH), edges(authority, key, BRANCH)
    t = time.time(); code, out = write(authority, key); secs = round(time.time() - t, 1)
    res = {"key": key, "authority": authority, "exit": code, "seconds": secs, "writer": out}
    if code == 0:
        after = snap(authority, key, BRANCH)
        res.update(compare(before, after), edges=[eb, edges(authority, key, BRANCH)])
    return res

def bad(res):
    """Anything that must stop the run."""
    if res["exit"] != 0 or not res["writer"].startswith("admitted"): return "writer did not admit"
    if res["gone"] or res["new_at_an_old_span"]: return "ids changed"
    if res["span_digest_replaced"]: return "a recorded span digest was replaced"
    if set(res["changed"]) & {"status", "enrichment_touches", "enrichment", "source_version_sha256"}: return "status, enrichment or version changed"
    if not res["vectors_after"] or res["norm_min_max"][0] < 0.99: return "no vectors, or zero vectors"

if __name__ == "__main__":
    o = originals()
    if sys.argv[1] == "trial":
        picks = [(a, k) for p in sys.argv[2:] for (a, k) in o if k.split("/")[1].startswith(p)]
        for a, k in picks:
            res = one(a, k, *o[(a, k)])
            with open(M / "logs/results.jsonl", "a") as f: f.write(json.dumps(res) + "\n")
            show = dict(res, new=res.get("new", [])[:5], gone=res.get("gone", [])[:5], n_new=len(res.get("new", [])))
            print(json.dumps(show, indent=1)); print("STOP:" if bad(res) else "OK", bad(res) or "")
            if bad(res): break
    else:
        log = M / "logs/results.jsonl"
        done = {(r["authority"], r["key"]) for r in map(json.loads, open(log)) if r["exit"] == 0 and r["writer"].startswith(("admitted", "unchanged"))}
        todo = [x for x in o if x not in done]
        print("todo", len(todo), "done", len(done), flush=True)
        for n, (a, k) in enumerate(todo, 1):
            res = one(a, k, *o[(a, k)])
            with open(log, "a") as f: f.write(json.dumps(res) + "\n")
            why = bad(res)
            print(n, k.split("/")[1][:8], k.split("/")[-1], res["exit"], res["seconds"], "rows", res.get("rows_before"), res.get("rows_after"), "vec", res.get("vectors_after"), "STOP " + why if why else "", flush=True)
            if why: print(res["writer"][-1500:]); sys.exit(1)
        print("BATCH COMPLETE", flush=True)
