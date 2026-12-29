"""Temporary (not for release): run the wire for scan to store, previous writer against this one, real files."""
import json, os, pathlib, secrets, socket, subprocess, sys, time

REPO = pathlib.Path(__file__).resolve().parents[1]
BIN = pathlib.Path(sys.argv[1])                       # folder with new, prev, first
OG = pathlib.Path(sys.argv[2])                        # omnigraph binaries
TMP = pathlib.Path(sys.argv[3]); TMP.mkdir()
KP = REPO / "knowledge-positions"
SPACE = "ladybug-model2vec-0.11.0-e894d7bca4ea79148bc7294370eae5b1fee1e0deff4dad689c3e9729b41802b4"
DOCS = TMP / "docs"; DOCS.mkdir()
for name in ("contracts/identity.md", "methods/proximity.md", "core/lifecycle.md"):
    (DOCS / pathlib.Path(name).name).write_bytes(next(KP.glob("**/" + pathlib.Path(name).name)).read_bytes())
(DOCS / "hard.md").write_text("# Quotes \"and\" 'these'\n\nBack\\slash \\n stays, ${data} and $keys stay.\nZwei Zeilen: naïve café, 日本語の文章, emoji ✓.\n")

def new_graph(name, schema):
    d = TMP / name; d.mkdir()
    (d / "schema.pg").write_text(schema)
    for f in ("graph.policy.yaml", "server.policy.yaml"):
        (d / f).write_text((KP / "research/omnigraph" / f).read_text())
    (d / "cluster.yaml").write_text("version: 1\nmetadata:\n  name: proof\ngraphs:\n  knowledge:\n    schema: schema.pg\n"
        "policies:\n  graph-access:\n    file: graph.policy.yaml\n    applies_to: [knowledge]\n  server-access:\n    file: server.policy.yaml\n    applies_to: [cluster]\n")
    env = dict(os.environ, HOME=str(TMP))
    subprocess.run([OG / "omnigraph", "cluster", "apply", "--config", ".", "--target", str(d)], cwd=d, env=env, check=True, capture_output=True)
    token = secrets.token_hex(24)
    for f, content in (("token", token), ("tokens.json", json.dumps({"act-kp-agent": token}))):
        (d / f).touch(mode=0o600); (d / f).write_text(content)
    s = socket.socket(); s.bind(("127.0.0.1", 0)); port = s.getsockname()[1]; s.close()
    server = subprocess.Popen([OG / "omnigraph-server", "--cluster", str(d), "--bind", f"127.0.0.1:{port}"],
        env=dict(env, OMNIGRAPH_SERVER_BEARER_TOKENS_FILE=str(d / "tokens.json")), stdout=subprocess.DEVNULL)
    time.sleep(5)
    example = json.loads((KP / "languages/rust/storages/storages.example.json").read_text())["mcpServers"]["omnigraph"]
    entry = {"url": f"http://127.0.0.1:{port}/mcp", "tokenFile": str(d / "token"), "timeout": 120000, "write": example["write"]}
    (d / "new.json").write_text(json.dumps({"mcpServers": {"og": entry}}))
    plain = dict(entry, write={k: v for k, v in entry["write"].items() if k != "statements"})
    (d / "plain.json").write_text(json.dumps({"mcpServers": {"og": plain}}))
    return d, server

def scan(graph, which, doc, expect_ok=True, space=True):
    env = dict(os.environ, JITK_AUTHORITY="wire", JITK_STORAGE="og", JITK_STORAGES=str(graph / ("new.json" if which == "new" else "plain.json")),
               JITK_PARSER="xberg-1.1.0", JITK_PARSER_CONFIG=str(KP / "languages/rust/universal-extractor/xberg.toml"), JITK_OKF_FRONTMATTER="type: Document")
    if space: env["JITK_VECTOR_SPACE"] = SPACE
    r = subprocess.run([BIN / which, str(doc)], env=env, capture_output=True, text=True, timeout=600)
    line = (r.stdout.strip().split("access_us")[0] if r.returncode == 0 else r.stderr.strip()[:600])
    print(f"  {which} {doc.name}: {line}")
    assert (r.returncode == 0) == expect_ok, r.stderr[-2000:]
    return line

def export(graph, server):
    server.terminate(); server.wait(60)
    out = subprocess.run([OG / "omnigraph", "export", "--target", str(graph), "--graph", "knowledge"], env=dict(os.environ, HOME=str(TMP)), capture_output=True, text=True, check=True).stdout
    rows = [json.loads(l) for l in out.splitlines() if l.startswith("{")]
    items = {r["data"]["id"]: r["data"] for r in rows if r.get("type") == "KnowledgeItem"}
    links = {(r["from"], r["to"], r["data"]["evidence_key"]) for r in rows if r.get("edge")}
    pieces = sum(r.get("type") == "NativeOutput" for r in rows)
    vectors = sum(bool(i.get("vector_model2vec_256")) for i in items.values())
    print(f"  stored entries={len(items)} links={len(links)} vectors={vectors} pieces={pieces}")
    return items, links, vectors, pieces

schema = (KP / "research/omnigraph/schema.pg").read_text()
docs = sorted(DOCS.iterdir())
results = {}
for which in ("prev", "new"):
    print(f"== fresh graph, {which} writer")
    graph, server = new_graph("fresh-" + which, schema)
    lines = [scan(graph, which, d) for d in docs]
    if which == "new":
        assert all(l.startswith("unchanged") for l in (scan(graph, which, d) for d in docs))
    results[which] = export(graph, server) + (lines,)
(a, al, av, ap, _), (b, bl, bv, bp, lines) = results["prev"], results["new"]
drop = lambda items: {k: {f: v for f, v in i.items() if f != "generated_at"} for k, i in items.items()}
emitted = sum(int(l.split("vectors=")[1].split()[0]) for l in lines)
assert al == bl and ap == bp and av == bv == emitted > 0, (av, bv, emitted)
differ = [k for k in set(a) | set(b) if drop(a).get(k) != drop(b).get(k)]
assert not differ, (len(differ), {f for k in differ for f in set(a[k]) | set(b[k]) if a[k].get(f) != b[k].get(f)})
print(f"SAME as previous writer: {len(b)} entries, {len(bl)} links, {bv} vectors (emitted {emitted}), {bp} pieces")
hard = [i.get("values_json", "") for i in b.values() if i["source_id"].endswith("hard.md")]
assert any("日本語" in v and "${data}" in v and "Back\\\\slash" in v for v in hard), hard

print("== entries stored before vectors, then this writer (backfill), then a changed file")
graph, server = new_graph("backfill", schema)
for d in docs: scan(graph, "first", d)
for d in docs: scan(graph, "new", d)
changed = docs[0]; changed.write_text(changed.read_text() + "\nOne more sentence.\n")
scan(graph, "new", changed)
items, links, vectors, _ = export(graph, server)
spaced = sum(SPACE in i["x_ukc_record_json"] for i in items.values() if i.get("vector_model2vec_256"))
old = sum(i["status"] == "deprecated" for i in items.values())
print(f"  vectors with their space={spaced} of {vectors}; deprecated by the change={old}")
assert vectors >= emitted and spaced == vectors and old > 0

print("== refusal: a graph without the vector columns")
lacking = "\n".join(l for l in schema.splitlines() if not any(n in l for n in ("vector_model2vec_256", "native_seq")))
graph, server = new_graph("refuse", lacking)
message = scan(graph, "new", docs[1], expect_ok=False)
assert "nothing written" in message and "native_seq" in message and "vector_model2vec_256_status" in message, message
assert not export(graph, server)[0]
print("== a wrong place for the rows in the storage list")
graph, server = new_graph("wrongrows", schema)
bad = json.loads((graph / "new.json").read_text()); bad["mcpServers"]["og"]["write"]["statements"]["answer"]["rows"] = "/structuredContent/nothing"
(graph / "new.json").write_text(json.dumps(bad))
message = scan(graph, "new", docs[1], expect_ok=False)
assert "no list of rows at /structuredContent/nothing" in message, message
assert not export(graph, server)[0]
print("PASS: scan reaches the store through the entry point; same entries, links and vectors; same refusal")
