"""Real Release 3 Capture -> native MCP -> storage -> universal Read. No mock storage."""
import difflib
import json
import os
import socket
import subprocess
import sys
import tempfile
import time
import urllib.request
from pathlib import Path

capture, native = map(lambda p: str(Path(p).resolve()), sys.argv[1:3])
here = Path(__file__).resolve().parents[1]
schema = here.parents[2] / "research/ladybug/schema.cypher"
version = "2026-07-28"
with tempfile.TemporaryDirectory() as directory:
    tmp = Path(directory)
    with socket.socket() as sock:
        sock.bind(("127.0.0.1", 0))
        port = sock.getsockname()[1]
    url = f"http://127.0.0.1:{port}/mcp"
    config = json.loads((here.parent / "storages/storages.example.json").read_text())
    config["mcpServers"]["ladybug"]["url"] = url
    stores = tmp / "storages.json"
    stores.write_text(json.dumps(config))
    env = dict(os.environ, JITK_STORAGE="ladybug", JITK_STORAGES=str(stores),
               JITK_AUTHORITY="wire-verification", JITK_PARSER="xberg-1.1.0",
               JITK_PARSER_CONFIG=str(here / "xberg.toml"), JITK_OKF_FRONTMATTER="type: Document",
               JITK_VECTOR_SPACE="ladybug-model2vec-0.11.0-e894d7bca4ea79148bc7294370eae5b1fee1e0deff4dad689c3e9729b41802b4",
               JITK_HOME=str(tmp))
    began = time.monotonic()
    def http(method, params):
        meta = {"io.modelcontextprotocol/protocolVersion": version,
                "io.modelcontextprotocol/clientCapabilities": {},
                "io.modelcontextprotocol/clientInfo": {"name":"wire", "version":"1"}}
        body = {"jsonrpc":"2.0","id":1,"method":method,"params":dict(params, _meta=meta)}
        headers = {"Content-Type":"application/json","Accept":"application/json, text/event-stream",
                   "MCP-Protocol-Version":version,"Mcp-Method":method}
        if "name" in params:
            headers["Mcp-Name"] = params["name"]
        with urllib.request.urlopen(urllib.request.Request(url, json.dumps(body).encode(), headers), timeout=120) as reply:
            text = reply.read().decode()
        if text.startswith("data:") or "\ndata:" in text:
            text = [line[5:].strip() for line in text.splitlines() if line.startswith("data:")][-1]
        res = json.loads(text)
        assert "error" not in res, res
        return res["result"]
    with subprocess.Popen([native, "--db-path", str(tmp / "wire.lbdb"), "--port", str(port), "--trace"]) as server:
        reader = None
        try:
            for attempt in range(600):
                try:
                    http("server/discover", {})
                    break
                except OSError:
                    assert server.poll() is None
                    time.sleep(.1)
            else:
                raise AssertionError("native MCP did not start")
            # Native schema provisioning is configuration, not maintenance or a second writer.
            statements = [{"query": query.strip()} for query in "\n".join(
                line for line in schema.read_text().splitlines() if not line.lstrip().startswith("//")
            ).split(";") if query.strip()]
            for statement in statements:
                result = http("tools/call", {"name":"write","arguments":statement})
                assert not result.get("isError"), result
            print(f"native start + schema: {time.monotonic()-began:.3f}s", flush=True)
            fixture = tmp / "source.txt"
            original = 'The wire sentinel is ultramarine. Quotes "must survive", as must café and paths C:\\test.'
            reference = os.environ.get("JITK_REFERENCE")
            evidence = Path(os.environ["JITK_EVIDENCE"]) if reference else None
            if reference:
                fixture = tmp / Path(reference).name
                fixture.write_bytes(Path(reference).read_bytes())
                try:
                    original = fixture.read_bytes().decode("utf-8")
                except UnicodeDecodeError:
                    original = None
            else:
                fixture.write_text(original)
            def write():
                started = time.monotonic()
                output = subprocess.check_output([capture, str(fixture)], env=env, text=True, timeout=600)
                print(f"capture {time.monotonic()-started:.3f}s: {output.strip()}", flush=True)
                return output
            write()
            reader = subprocess.Popen([capture, "read-mcp"], env=env, text=True,
                                      stdin=subprocess.PIPE, stdout=subprocess.PIPE, bufsize=1)
            sequence = 0
            def rpc(method, params, notification=False):
                global sequence
                sequence += 1
                msg = {"jsonrpc":"2.0","method":method,"params":params}
                if not notification:
                    msg["id"] = sequence
                reader.stdin.write(json.dumps(msg)+"\n")
                reader.stdin.flush()
                if notification:
                    return None
                while line := reader.stdout.readline():
                    response = json.loads(line)
                    if response.get("id") == sequence:
                        assert "error" not in response, response
                        return response["result"]
                raise AssertionError("universal reader stopped")
            rpc("initialize", {"protocolVersion":"2025-11-25","capabilities":{},
                               "clientInfo":{"name":"wire","version":"1"}})
            rpc("notifications/initialized", {}, True)
            def call(name, arguments):
                started = time.monotonic()
                result = rpc("tools/call", {"name":name,"arguments":arguments})
                assert not result.get("isError"), result
                print(f"{name}: {time.monotonic()-started:.3f}s", flush=True)
                return result["structuredContent"]
            discovered = call("read_capabilities", {})
            assert "read" in [t["name"] for t in discovered["tools"]]
            def read(query, **params):
                rows = []
                while True:
                    answer = call("read", {"tool":"read","arguments":{"query":query,"params":params,"offset":len(rows)}})
                    assert answer["offset"] == len(rows), answer
                    rows.extend(answer["rows"])
                    if not answer["truncated"]:
                        assert len(rows) == answer["row_count"], answer
                        return rows
                    assert answer["rows"], "pagination made no progress"
            def verify():
                rows = read("MATCH (n:KnowledgeItem) WHERE n.owner_namespace=$owner AND n.status='stable' "
                            "RETURN n.id AS id,n.kind AS kind,n.values_json AS passage,n.terms AS terms,n.native_json AS native,n.vector_model2vec_256_status AS vector_status ORDER BY n.id", owner="wire-verification")
                if evidence:
                    (evidence / "kp.json").write_text(json.dumps(rows, ensure_ascii=False, indent=2))
                assert rows and len({r["id"] for r in rows}) == len(rows), rows
                sources = [r for r in rows if r["kind"] == "source"]
                assert len(sources) == 1, sources
                metadata = json.loads(sources[0]["native"])
                pieces = read("MATCH (n:NativeOutput) WHERE n.source=$id RETURN n.seq AS seq,n.payload AS payload ORDER BY n.seq", id=sources[0]["id"])
                assert [p["seq"] for p in pieces] == list(range(metadata["values_pieces"])), metadata
                observations = json.loads("".join(p["payload"] for p in pieces))
                if evidence:
                    (evidence / "native.json").write_text(json.dumps(observations, ensure_ascii=False, indent=2))
                assert any(o["encoding"] == "json" for o in observations), observations
                if original is not None:
                    assert any(o["encoding"] == "source-text" and o["payload"] == original for o in observations), observations
                    assert json.loads(sources[0]["passage"]) == {"text":original}, sources
                for row in rows:
                    if row["passage"] is not None:
                        assert set(json.loads(row["passage"])) == {"text"}, row
                if reference:
                    extracted = json.loads(next(o["payload"] for o in observations if o["encoding"] == "json"))
                    expected = next(evidence.glob("expected.*"), None)
                    actual = json.loads(sources[0]["passage"])["text"]
                    if expected:
                        (evidence / "ground-truth.diff").write_text("".join(difflib.unified_diff(
                            expected.read_text(errors="replace").splitlines(keepends=True),
                            actual.splitlines(keepends=True), fromfile="upstream expected", tofile="source KP")))
                    assert not {"processing_warnings", "quality_score"}.intersection(extracted), "operational fields in native knowledge package"
                    if original is None:
                        body = extracted.get("content", "")
                        if body.startswith("---\n"):
                            body = body.partition("\n---\n")[2]
                        assert actual.strip("\n") == body.strip("\n"), "native content != source KP text"
                    assert sum(r["kind"] == "group" for r in rows) == len(extracted.get("chunks") or []), "native chunk/group KP count differs"
                else:
                    assert "ultramarine" in sources[0]["terms"], sources
                    result = read("MATCH (n:KnowledgeItem) WHERE n.status='stable' AND n.terms CONTAINS $term RETURN n.id AS id,n.values_json AS passage", term="ultramarine")
                    assert result and any(original in json.loads(r["passage"])["text"] for r in result if r["passage"]), result
                if any(r["passage"] and json.loads(r["passage"])["text"].strip() for r in rows):
                    assert any(r["vector_status"] == "known" for r in rows), "no vector stored"
                return rows
            first = verify()
            write()
            assert verify() == first, "unchanged source produced different or duplicate KPs"
            print(f"PASS: source text, native output, unique KPs and repeat consistency; elapsed {time.monotonic()-began:.3f}s", flush=True)
        finally:
            if reader is not None:
                reader.terminate()
                reader.wait(timeout=10)
            server.terminate()
            server.wait(timeout=30)
