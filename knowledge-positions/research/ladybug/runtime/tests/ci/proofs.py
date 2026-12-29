#!/usr/bin/env python3
"""Release 3 checks on real processes: the built server, the built universal program, the official
filesystem MCP server, a throwaway OmniGraph server, LadybugDB's own MCP server. Nothing is mocked.
Each check prints PASS or FAIL; one failing check does not stop the others.
Environment: SERVER (jitk-ladybug), BUNDLE (folder with jitk-universal-extractor, xberg.toml),
OMNIGRAPH (folder with omnigraph binaries), LADYBUG_MCP (mcp-server-ladybug), REPO (checkout)."""
import base64
import hashlib
import json
import os
import pathlib
import secrets
import socket
import subprocess
import sys
import tempfile
import threading
import time
import traceback
import typing
import urllib.request
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

import jsonschema
from owner import Owner, free_port

SERVER = os.path.abspath(os.environ["SERVER"])
BUNDLE = pathlib.Path(os.environ["BUNDLE"]).resolve()
EXTRACTOR = str(BUNDLE / "jitk-universal-extractor")
REPO = pathlib.Path(os.environ["REPO"]).resolve()
TMP = pathlib.Path(tempfile.mkdtemp(prefix="jitk-proofs-"))
RESULTS = []
MAC = sys.platform == "darwin"
LINKS = ["otool", "-L"] if MAC else ["ldd"]  # the libraries a program links


def check(name):
    def wrap(function):
        print(f"\n=== {name}", flush=True)
        try:
            RESULTS.append((name, function() or "PASS"))
        except Exception as error:  # noqa: BLE001 -- one failing check must not stop the others
            traceback.print_exc()
            RESULTS.append((name, f"FAIL: {type(error).__name__}: {str(error)[:300]}"))
        print(f"--- {name}: {RESULTS[-1][1]}", flush=True)
        return function
    return wrap


def storages(name, servers):
    path = TMP / f"{name}.json"
    path.write_text(json.dumps({"mcpServers": servers}))
    return path


def settings(storage, listing, **more):
    return dict(os.environ, JITK_STORAGE=storage, JITK_STORAGES=str(listing), JITK_AUTHORITY="ci", JITK_PARSER="xberg-1.1.0",
                JITK_PARSER_CONFIG=str(BUNDLE / "xberg.toml"), JITK_OKF_FRONTMATTER="type: Document", **more)


def run(args, env, timeout=600):
    done = subprocess.run([EXTRACTOR, *args], env=env, capture_output=True, text=True, timeout=timeout, check=False)
    print(f"$ jitk-universal-extractor {' '.join(args)} [{env['JITK_STORAGE']}] -> exit {done.returncode}")
    print((done.stdout[-1200:] + done.stderr[-1200:]).strip())
    return done


class Stdio:
    """One MCP server over stdio."""

    def __init__(self, args, env):
        self.p = subprocess.Popen(args, env=env, stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
        self.n = 0
        self.ask("initialize", {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "ci", "version": "1"}})
        self.send({"jsonrpc": "2.0", "method": "notifications/initialized", "params": {}})

    def send(self, message):
        self.p.stdin.write(json.dumps(message) + "\n")
        self.p.stdin.flush()

    def ask(self, method, params):
        self.n += 1
        self.send({"jsonrpc": "2.0", "id": self.n, "method": method, "params": params})
        while True:
            line = self.p.stdout.readline()
            assert line, f"server stopped during {method}"
            reply = json.loads(line)
            if reply.get("id") == self.n:
                return reply

    def close(self):
        self.p.stdin.close()
        self.p.wait(60)


def ladybug_entry(owner, url=None):
    return {"url": url or owner.url, "tokenFile": str(owner.token_file), "headers": {"X-JITK-Database-Binding": owner.binding},
            "timeout": 300000, "write": {"tool": "scan_ladybug", "arguments": {"scope": owner.scope(), "sources": ["$location"]}}}


def files_entry(folder):
    folder.mkdir(exist_ok=True)
    return {"command": "npx", "args": ["-y", "@modelcontextprotocol/server-filesystem", str(folder)], "cwd": str(folder),
            "timeout": 180000, "readTools": ["read_text_file"],
            "write": {"tool": "write_file", "arguments": {"path": "$name", "content": "$text"}}}


def universal_round_trip(label):
    """Lists tools, writes to and reads from a storage that is not Ladybug, and asks for an absent Ladybug."""
    folder = (TMP / f"store-{label}").resolve()
    listing = storages(label, {"files": files_entry(folder), "ladybug": {"url": f"http://127.0.0.1:{free_port()}/mcp",
                       "write": {"tool": "scan_ladybug", "arguments": {"sources": ["$location"]}}}})
    source = TMP / f"note-{label}.md"
    source.write_text(f"# Note {label}\n\nWritten through the universal program.\n")
    assert run([str(source)], settings("files", listing)).returncode == 0
    assert (folder / source.name).read_text() == source.read_text()
    client = Stdio([EXTRACTOR, "read-mcp"], settings("files", listing))
    names = [t["name"] for t in client.ask("tools/list", {})["result"]["tools"]]
    print("tools:", names)
    got = client.ask("tools/call", {"name": "read", "arguments": {"storage": "files", "tool": "read_text_file", "arguments": {"path": str(folder / source.name)}}})
    assert "Written through the universal program." in json.dumps(got), got
    absent = client.ask("tools/call", {"name": "read_capabilities", "arguments": {"storage": "ladybug"}})
    print("ladybug when off:", json.dumps(absent)[:400])
    assert "cannot connect" in json.dumps(absent), absent
    assert client.ask("tools/list", {})["result"]["tools"], "the server no longer answers after a storage was unreachable"
    client.close()
    refused = run([str(source)], settings("ladybug", listing))
    assert refused.returncode != 0 and "cannot connect" in refused.stderr
    return names


@check("10a: with Ladybug off the program starts, lists, writes, reads; ladybug is one clear error")
def _():
    if MAC:
        assert "Ladybug" not in subprocess.check_output(["brew", "list", "--formula"], text=True)
    linked = subprocess.check_output([*LINKS, EXTRACTOR], text=True)
    print(linked)
    assert "lbug" not in linked
    assert universal_round_trip("off")


@check("10b: brew install and reinstall of ladybug leave the program and its behaviour unchanged")
def _():
    if not MAC:
        return "SKIP"  # Homebrew install and reinstall: macOS only
    before = hashlib.sha256(pathlib.Path(EXTRACTOR).read_bytes()).hexdigest()
    names = universal_round_trip("before")
    for verb in ("install", "reinstall"):
        subprocess.run(["brew", verb, "ladybug"], check=True)
        assert hashlib.sha256(pathlib.Path(EXTRACTOR).read_bytes()).hexdigest() == before
        assert universal_round_trip(verb) == names
    print(subprocess.check_output(["brew", "list", "--versions", "ladybug"], text=True))


@check("10b server: the Ladybug server itself still scans and answers after the reinstall")
def _():
    owner = Owner(SERVER).start()
    try:
        (owner.root / "a.md").write_text("# After reinstall\n\nThe server still answers.\n")
        assert owner.call("scan_ladybug", {"scope": owner.scope(), "sources": ["a.md"]})["outcome"] == "completed"
        linked = subprocess.check_output([*LINKS, SERVER], text=True)
        print(linked)
    finally:
        owner.stop()


@check("1: grammars fetched into an empty cache, then a real .rs scanned with no network to them")
def _():
    cache = TMP / "grammars"
    env = dict(os.environ, TREE_SITTER_LANGUAGE_PACK_CACHE_DIR=str(cache), JITK_HOME=str(TMP / "prefetch-home"))
    start = time.time()
    subprocess.run([SERVER, "prefetch-grammars"], env=env, check=True)
    print(f"prefetch took {time.time() - start:.1f} s")
    assert any(cache.rglob("*.tar.zst")), "no checked bundle kept"
    dead = "http://127.0.0.1:9"
    owner = Owner(SERVER, {"TREE_SITTER_LANGUAGE_PACK_CACHE_DIR": str(cache), "HTTPS_PROXY": dead, "https_proxy": dead, "NO_PROXY": "127.0.0.1"}).start()
    try:
        (owner.root / "db.rs").write_text((REPO / "knowledge-positions/research/ladybug/runtime/src/db.rs").read_text())
        scan = owner.call("scan_ladybug", {"scope": owner.scope(), "sources": ["db.rs"]})
        print(json.dumps(scan)[:600])
        assert scan["outcome"] == "completed", scan
        hits = owner.call("search_ladybug", {"scope": owner.scope(), "query": "db.rs", "method": "structural"})["data"]["results"]
        print(f"{len(hits)} positions; kinds {sorted({h.get('kind') for h in hits})}")
        record = owner.call("get_ladybug", {"scope": owner.scope(), "id": hits[1]["id"]})
        print(json.dumps(record["data"])[:1500])
        assert len(hits) > 5
    finally:
        owner.stop()


@check("2: the server's own scan writes through the storage list's tool")
def _():
    folder = (TMP / "server-files").resolve()
    listing = storages("server", {"files": files_entry(folder)})
    owner = Owner(SERVER, {"JITK_STORAGE": "files", "JITK_STORAGES": str(listing)}).start()
    try:
        (owner.root / "handed.md").write_text("# Handed over\n\nTo the files storage.\n")
        scan = owner.call("scan_ladybug", {"scope": owner.scope(), "sources": ["handed.md"]})
        print(json.dumps(scan)[:900])
        assert scan["outcome"] == "completed", scan
        assert (folder / "handed.md").read_text().startswith("# Handed over")
    finally:
        owner.stop()
        print(owner.log()[-1500:])


@check("3: a partial scan exits non-zero and keeps its receipt")
def _():
    owner = Owner(SERVER).start()
    try:
        picture = owner.root / "dot.png"
        picture.write_bytes(base64.b64decode("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg=="))
        done = run([str(picture)], settings("ladybug", storages("png", {"ladybug": ladybug_entry(owner)})))
        assert "structuredContent" in done.stdout, "the receipt is hidden"
        outcome = json.loads(done.stdout.splitlines()[0])["structuredContent"]["outcome"]
        print("outcome", outcome)
        assert (done.returncode != 0) == (outcome not in ("completed", "no_op"))
        assert outcome == "partial", "this file no longer gives a partial scan: the check proved nothing"
    finally:
        owner.stop()


@check("4: search over several projects matches the published output schema")
def _():
    owner = Owner(SERVER).start()
    try:
        (owner.root / "a.md").write_text("# Scope\n\nresonance across projects\n")
        owner.call("scan_ladybug", {"scope": owner.scope(), "sources": ["a.md"]})
        schema = next(t for t in owner.rpc("tools/list", {})["result"]["tools"] if t["name"] == "search_ladybug")["outputSchema"]
        for scope in ({"all": True}, {"projects": [owner.name]}, owner.scope()):
            answer = owner.call("search_ladybug", {"scope": scope, "query": "resonance", "method": "exact"})
            print(scope, answer.get("outcome"), list(answer.get("data", {})))
            jsonschema.Draft202012Validator(schema).validate(answer)
    finally:
        owner.stop()


@check("5: literal search of a large source is bounded and stops at the query timeout")
def _():
    text = "".join(f"## Part {n}\n\nLine {n} of a long source with words to read, \u00e9\u00e8 {n % 101}.\n\n" for n in range(12000))
    # A 1 ms limit also stops the statements around the search, so either wording of the engine's stop counts.
    for limit, expected in (("300000", "answered"), ("1", "stopped")):
        owner = Owner(SERVER).start()
        try:
            (owner.root / "long.md").write_text(text)
            print("scan", owner.call("scan_ladybug", {"scope": owner.scope(), "sources": ["long.md"]}, 900).get("outcome"))
            owner.stop()
            owner.start(JITK_LADYBUG_QUERY_TIMEOUT_MS=limit)
            start = time.time()
            answer = owner.call("search_ladybug", {"scope": owner.scope(), "query": "no such words here", "method": "lexical"}, 600)
            print(f"timeout={limit} ms: {time.time() - start:.1f} s for {len(text)} bytes:", json.dumps(answer)[:500])
            if expected == "answered":
                assert answer.get("outcome") == "completed"
            else:
                assert answer.get("outcome") == "failed" and any(w in json.dumps(answer) for w in ("query_timeout", "Interrupted")), answer
                assert time.time() - start < 10
        finally:
            owner.stop()


@check("7: size of one resonance_search answer")
def _():
    owner = Owner(SERVER).start()
    try:
        (owner.root / "r.md").write_text("".join(f"## R {n}\n\nresonance position {n} " + "relates proximity " * 40 + "\n\n" for n in range(120)))
        owner.call("scan_ladybug", {"scope": owner.scope(), "sources": ["r.md"]})
        client = Stdio([EXTRACTOR, "read-mcp"], settings("ladybug", storages("res", {"ladybug": ladybug_entry(owner)})))
        answer = client.ask("tools/call", {"name": "resonance_search", "arguments": {"question": "resonance proximity", "scope": owner.scope()}})
        client.close()
        result = answer["result"]
        rows = result["structuredContent"]["results"]
        print(f"answer bytes {len(json.dumps(answer))}; per method",
              [(r["capability"], r.get("result_count"), len(json.dumps(r.get("result"))), r.get("error")) for r in rows])
    finally:
        owner.stop()


class Dropper(BaseHTTPRequestHandler):
    """Forwards to a real owner and, for a tool call, closes the client's connection instead of answering."""
    target = ""
    calls: typing.ClassVar[list] = []

    def log_message(self, *_):
        pass

    def do_POST(self):
        body = self.rfile.read(int(self.headers["Content-Length"]))
        headers = {k: v for k, v in self.headers.items() if k.lower() not in ("host", "content-length", "connection")}
        call = json.loads(body).get("method") == "tools/call"
        if call:
            Dropper.calls.append(1)
        try:
            with urllib.request.urlopen(urllib.request.Request(Dropper.target, data=body, headers=headers), timeout=300) as reply:
                status, kind, data = reply.status, reply.headers.get("Content-Type"), reply.read()
        except urllib.error.HTTPError as error:
            status, kind, data = error.code, error.headers.get("Content-Type"), error.read()
        if call:
            self.connection.shutdown(socket.SHUT_RDWR)
            return
        self.send_response(status)
        if kind:
            self.send_header("Content-Type", kind)
        self.send_header("Content-Length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)

    def do_GET(self):
        self.send_response(405)
        self.send_header("Content-Length", "0")
        self.end_headers()


@check("dropped connection during a write: sent once, reported unknown, applied once")
def _():
    owner = Owner(SERVER).start()
    proxy = ThreadingHTTPServer(("127.0.0.1", free_port()), Dropper)
    threading.Thread(target=proxy.serve_forever, daemon=True).start()
    try:
        Dropper.target = owner.url
        source = owner.root / "dropped.md"
        source.write_text("# Dropped\n\nWritten although the answer was lost.\n")
        entry = ladybug_entry(owner, f"http://127.0.0.1:{proxy.server_port}/mcp")
        done = run([str(source)], settings("ladybug", storages("drop", {"ladybug": entry})))
        assert done.returncode != 0 and len(Dropper.calls) == 1, Dropper.calls
        time.sleep(3)
        again = owner.call("scan_ladybug", {"scope": owner.scope(), "sources": ["dropped.md"]})
        print("same scan afterwards:", again["outcome"])
        assert again["outcome"] == "no_op", "the first write did not apply exactly once"
    finally:
        proxy.shutdown()
        owner.stop()


def omnigraph_recipe(graph, branch):
    """The retire recipe of storages.example.json, pointed at the proof branch."""
    recipe = json.loads((REPO / "knowledge-positions/languages/rust/storages/storages.example.json").read_text())["mcpServers"]["omnigraph"]["retire"]
    for part in (recipe, recipe["confirm"]):
        part["arguments"].update(graph=graph, branch=branch)
    return recipe


@check("11 OmniGraph: write, find, retire, not current, evidence kept, repeat, unknown id")
def _():
    binaries = pathlib.Path(os.environ["OMNIGRAPH"]).resolve()
    cluster = TMP / "cluster"
    cluster.mkdir()
    for name in ("schema.pg", "graph.policy.yaml", "server.policy.yaml"):
        (cluster / name).write_text((REPO / "knowledge-positions/research/omnigraph" / name).read_text())
    (cluster / "cluster.yaml").write_text("version: 1\nmetadata:\n  name: proof\ngraphs:\n  knowledge:\n    schema: schema.pg\n"
                                          "policies:\n  graph-access:\n    file: graph.policy.yaml\n    applies_to: [knowledge]\n"
                                          "  server-access:\n    file: server.policy.yaml\n    applies_to: [cluster]\n")
    env = dict(os.environ, HOME=str(TMP))
    subprocess.run([binaries / "omnigraph", "cluster", "apply", "--config", ".", "--target", str(cluster)], cwd=cluster, env=env, check=True, capture_output=True)
    token = secrets.token_hex(24)
    for name, content in (("token", token), ("tokens.json", json.dumps({"act-kp-agent": token}))):
        (TMP / name).touch(mode=0o600)
        (TMP / name).write_text(content)
    port = free_port()
    server = subprocess.Popen([binaries / "omnigraph-server", "--cluster", str(cluster), "--bind", f"127.0.0.1:{port}"],
                              env=dict(env, OMNIGRAPH_SERVER_BEARER_TOKENS_FILE=str(TMP / "tokens.json")), stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)

    def mcp(tool, arguments):
        body = json.dumps({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": tool, "arguments": arguments}}).encode()
        headers = {"Content-Type": "application/json", "Accept": "application/json, text/event-stream", "MCP-Protocol-Version": "2025-06-18", "Authorization": "Bearer " + token}
        with urllib.request.urlopen(urllib.request.Request(f"http://127.0.0.1:{port}/mcp", data=body, headers=headers), timeout=60) as reply:
            text = reply.read().decode()
        answer = json.loads(text[text.index("{"):])["result"]
        return answer.get("structuredContent", answer)

    try:
        time.sleep(5)
        at = {"graph": "knowledge", "branch": "release3-proof"}
        print(mcp("branches_create", {"graph": "knowledge", "name": "release3-proof"}))
        entry = {"url": f"http://127.0.0.1:{port}/mcp", "tokenFile": str(TMP / "token"), "timeout": 120000,
                 "write": {"records": "KnowledgeItem", "arguments": at, "requestBytes": 65536}, "retire": omnigraph_recipe(**at)}
        config = settings("omnigraph", storages("og", {"omnigraph": entry}))
        source = TMP / "kp-source.md"
        source.write_text("# A claim\n\nThe moon is made of green cheese.\n")
        assert run([str(source)], config).returncode == 0
        current = 'query cur() { match { $k: KnowledgeItem { status: "stable" } } return { $k.id } }'
        found = [row["k.id"] for row in mcp("query", {**at, "query": current})["rows"]]
        print("current before:", found)
        assert found
        target = found[0]
        for attempt in ("first", "repeated"):
            assert run(["retire", target], config).returncode == 0, attempt
        now = [row["k.id"] for row in mcp("query", {**at, "query": current})["rows"]]
        assert target not in now, now
        evidence = mcp("query", {**at, "query": "query one($id: String) { match { $k: KnowledgeItem { id: $id } } return { $k.status, $k.source_id, $k.span_sha256, $k.values_json } }", "params": {"id": target}})
        print("evidence:", json.dumps(evidence)[:700])
        assert evidence["rows"][0]["k.status"] == "deprecated"
        assert run(["retire", "ukc:v1:" + "0" * 64], config).returncode != 0, "an unknown id was accepted"
        assert run([str(source)], config).returncode == 0
        after = mcp("query", {**at, "query": "query one($id: String) { match { $k: KnowledgeItem { id: $id } } return { $k.status } }", "params": {"id": target}})
        print("RETIRED KP AFTER WRITING THE SAME UNCHANGED SOURCE AGAIN:", after["rows"])
        assert after["rows"][0]["k.status"] == "deprecated", "writing the same source again brought the retired KP back"
    finally:
        server.terminate()
        server.wait(60)


@check("11 Ladybug: retire through LadybugDB's own MCP server")
def _():
    owner = Owner(SERVER).start()
    try:
        (owner.root / "claim.md").write_text("# A claim\n\n## Cheese\n\nThe moon is made of green cheese.\n")
        assert owner.call("scan_ladybug", {"scope": owner.scope(), "sources": ["claim.md"]})["outcome"] == "completed"

        def current():
            answer = owner.call("search_ladybug", {"scope": owner.scope(), "query": "claim.md", "method": "structural"})
            return [h["id"] for h in answer["data"]["results"]]

        found = current()
        target = found[-1]
        print("current before:", found)
        recipe = json.loads((REPO / "knowledge-positions/languages/rust/storages/storages.example.json").read_text())["mcpServers"]["ladybug-cypher"]["retire"]
        entry = {"command": os.environ["LADYBUG_MCP"], "args": ["--db-path", owner.database], "retire": recipe, "timeout": 180000}
        config = settings("ladybug-cypher", storages("cypher", {"ladybug-cypher": entry}))
        print("both servers on one file (owner running, idle):")
        print("exit", run(["retire", target], config).returncode)
        owner.stop()
        for attempt in ("database closed", "repeated"):
            assert run(["retire", target], config).returncode == 0, attempt
        assert run(["retire", "ukc:v1:" + "0" * 64], config).returncode != 0, "an unknown id was accepted"
        owner.start()
        now = current()
        assert target not in now and len(now) == len(found) - 1, (found, now)
        kept = owner.call("get_ladybug", {"scope": owner.scope(), "id": target})
        print("evidence:", json.dumps(kept["data"])[:900])
        assert kept["data"]["active"] is False
        assert owner.call("scan_ladybug", {"scope": owner.scope(), "sources": ["claim.md"]})["outcome"] in ("completed", "no_op")
        print("retired KP current again after the same scan:", target in current())
    finally:
        owner.stop()


@check("12: initialize and tools/list advertise that the answer belongs in the top five")
def _():
    owner = Owner(SERVER).start()
    try:
        hello = owner.rpc("initialize", {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "ci", "version": "1"}})["result"]
        assert "does not have to be number one: expect it within the top five" in hello["instructions"], hello["instructions"]
        search = next(t for t in owner.rpc("tools/list", {})["result"]["tools"] if t["name"] == "search_ladybug")
        assert "within the top five" in search["description"] and "Do not reorder" in search["description"], search["description"]
        assert "Do not reorder results" in hello["instructions"]
        print("advertised")
    finally:
        owner.stop()


print("\n=== SUMMARY")
for name, result in RESULTS:
    print(f"{result[:4]}  {name}" + (f"  [{result}]" if result.startswith("FAIL") else ""))
raise SystemExit(any(result.startswith("FAIL") for _, result in RESULTS))
