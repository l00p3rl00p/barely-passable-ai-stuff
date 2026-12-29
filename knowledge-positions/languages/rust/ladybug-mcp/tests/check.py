"""Real processes, a disposable database, MCP 2026-07-28 over HTTP and stdio. Usage: check.py BINARY"""
import gzip
import json
import os
import signal
import socket
import subprocess
import sys
import tempfile
import time
import urllib.error
import urllib.request
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

BINARY = os.path.abspath(sys.argv[1])
HERE = Path(__file__).parent
TMP = Path(tempfile.mkdtemp())
DB, PORT = TMP / "test.lbdb", 8899
URL = f"http://127.0.0.1:{PORT}/mcp"
VERSION = "2026-07-28"
RESULTS, SCHEMAS = [], {}
SLOW = "UNWIND range(1,100000) AS a UNWIND range(1,100000) AS b "
SLOW_READ = SLOW + "RETURN count(a*b)"
SLOW_WRITE = SLOW + "WITH a, b WHERE a*b < 0 CREATE (:W {id: CAST(a AS STRING)})"


def start(*extra, log="server.log"):
    with open(TMP / log, "a") as errors:  # the child keeps its own copy of the handle
        p = subprocess.Popen([BINARY, "--db-path", str(DB), "--port", str(PORT), *extra], stderr=errors)
    for _ in range(600):
        try:
            rpc("server/discover", {})
            return p
        except OSError:
            assert p.poll() is None, (TMP / log).read_text()[-2000:]
            time.sleep(0.1)
    raise AssertionError("server did not answer")


def stop(p, how=signal.SIGTERM):
    p.send_signal(how)
    p.wait(60)


def message(method, params, client="check"):
    meta = {"io.modelcontextprotocol/protocolVersion": VERSION, "io.modelcontextprotocol/clientCapabilities": {},
            "io.modelcontextprotocol/clientInfo": {"name": client, "version": "1"}}
    return json.dumps({"jsonrpc": "2.0", "id": 1, "method": method, "params": {**params, "_meta": meta}}).encode()


def headers(method, params):
    found = {"Content-Type": "application/json", "Accept": "application/json, text/event-stream", "MCP-Protocol-Version": VERSION,
             "Mcp-Method": method, "User-Agent": "check/1", "Authorization": "Bearer do-not-record"}
    if "name" in params:
        found["Mcp-Name"] = params["name"]
    return found


def rpc(method, params, client="check"):
    request = urllib.request.Request(URL, message(method, params, client), headers(method, params))
    try:
        response = urllib.request.urlopen(request, timeout=90)
    except urllib.error.HTTPError as error:
        response = error
    with response:
        assert not response.headers.get("Mcp-Session-Id"), "a session"
        body = response.read().decode()
    if body.startswith("data:") or "\ndata:" in body:
        body = [line[5:] for line in body.splitlines() if line.startswith("data:") and line[5:].strip()][-1]
    return json.loads(body)


def fits(value, schema, at="$"):
    """The part of JSON Schema the output schema uses."""
    kinds = {"object": dict, "array": list, "integer": int, "number": (int, float), "boolean": bool, "string": str}
    if "type" in schema:
        assert isinstance(value, kinds[schema["type"]]), (at, value, schema["type"])
    for key in schema.get("required", []):
        assert key in value, (at, "lacks", key)
    for key, inner in schema.get("properties", {}).items():
        if isinstance(value, dict) and key in value:
            fits(value[key], inner, f"{at}.{key}")
    if "items" in schema:
        for n, item in enumerate(value):
            fits(item, schema["items"], f"{at}[{n}]")


def call(tool, query=None, client="check", **arguments):
    if query is not None:
        arguments["query"] = query
    reply = rpc("tools/call", {"name": tool, "arguments": arguments}, client)
    result = reply.get("result")
    assert result and result["resultType"] == "complete", reply
    if result["isError"]:
        return result["content"][0]["text"]
    answer = result["structuredContent"]
    assert json.loads(result["content"][0]["text"]) == answer, "the text copy differs"
    fits(answer, SCHEMAS[tool])
    return answer


def ok(tool, query=None, **arguments):
    answer = call(tool, query, **arguments)
    assert isinstance(answer, dict), (str(query)[:200], answer)
    return answer


def rows(query, tool="read", **arguments):
    return ok(tool, query, **arguments)["rows"]


def refused(tool, query=None, says="", **arguments):
    answer = call(tool, query, **arguments)
    assert isinstance(answer, str) and says in answer, (str(query)[:200], str(answer)[:400])
    return answer


def count(label):
    return rows(f"MATCH (n:{label}) RETURN count(n) AS c")[0]["c"]


def tables():
    return {r["name"] for r in rows("CALL show_tables() RETURN name")}


def check(name, fn):
    began = time.time()
    try:
        fn()
        RESULTS.append((name, "PASS"))
    except Exception as e:  # noqa: BLE001 - report every finding, not only the first
        RESULTS.append((name, f"FAIL {type(e).__name__}: {str(e)[:900]}"))
    print(f"{RESULTS[-1]} {time.time() - began:.1f}s", flush=True)


def protocol():
    found = rpc("server/discover", {})["result"]
    assert VERSION in found["supportedVersions"] and "tools" in found["capabilities"], found
    listed = rpc("tools/list", {})["result"]
    assert "ttlMs" in listed and listed["cacheScope"] in ("public", "private"), listed.keys()
    assert [t["name"] for t in listed["tools"]] == ["read", "write", "maintain"]
    SCHEMAS.update({t["name"]: t["outputSchema"] for t in listed["tools"]})
    assert [t["annotations"]["readOnlyHint"] for t in listed["tools"]] == [True, False, False]
    assert rpc("tools/call", {"name": "drop", "arguments": {}})["error"]["code"] == -32602
    refused("read", says="query (a string) is required")
    refused("read", "RETURN 1", says="unknown argument", parms={})
    refused("write", "RETURN 1", says="statements is", statements=[{"query": "RETURN 1"}])
    print(json.dumps(listed["tools"], indent=1))


def page_lines():
    with gzip.open(HERE / "page-write.jsonl.gz", "rt") as page_file:
        return [json.loads(line)["query"] for line in page_file]


def page():
    lines = page_lines()
    done = []

    def reads():
        answers = []
        while not done:
            answers.append(call("read", "CALL show_tables() RETURN name", client="reader"))
        return answers

    began = time.time()
    with ThreadPoolExecutor(3) as pool:
        readers = [pool.submit(reads) for _ in range(3)]
        try:
            for line in lines:
                ok("write", line)
        finally:
            done.append(True)
        answers = [a for r in readers for a in r.result()]
    print(f"{len(lines)} writes in {time.time() - began:.2f} s while {len(answers)} reads ran")
    assert all(isinstance(a, dict) for a in answers)
    assert count("KnowledgeItem") == 121 and rows("MATCH ()-[r:Relationship]->() RETURN count(r) AS c")[0]["c"] == 120


def from_row(fields):
    return ", ".join(f"`{k}`: r.`{k}`" for k in fields)


def page_through_params():
    """The same records again, now as $rows: every value must come back equal."""
    def strip(n):
        return {k: v for k, v in n.items() if not k.startswith("_") and v is not None}

    items = [strip(r["n"]) for r in rows("MATCH (n:KnowledgeItem) RETURN n ORDER BY n.id", max_chars=10**8)]
    links = [{"a": r["a"], "b": r["b"], **strip(r["r"])} for r in rows("MATCH (a)-[r:Relationship]->(b) RETURN a.id AS a, b.id AS b, r ORDER BY a, b, r.relation", max_chars=10**8)]
    assert len(items) == 121 and len(links) == 120 and len({frozenset(i) for i in items}) > 1, "rows that lack fields"
    node, link = page_lines()[:2]
    ok("write", node.replace("KnowledgeItem", "Copy", 1))
    ok("write", link.replace("Relationship(FROM KnowledgeItem TO KnowledgeItem", "CopyLink(FROM Copy TO Copy"))
    fields = sorted({k for i in items for k in i})
    ok("write", f"UNWIND $rows AS r CREATE (:Copy {{{from_row(fields)}}})", params={"rows": items})
    fields = sorted({k for i in links for k in i} - {"a", "b"})
    ok("write", f"UNWIND $rows AS r MATCH (a:Copy {{id: r.a}}), (b:Copy {{id: r.b}}) CREATE (a)-[:CopyLink {{{from_row(fields)}}}]->(b)", params={"rows": links})
    again = [strip(r["n"]) for r in rows("MATCH (n:Copy) RETURN n ORDER BY n.id", max_chars=10**8)]
    links_again = [{"a": r["a"], "b": r["b"], **strip(r["r"])} for r in rows("MATCH (a)-[r:CopyLink]->(b) RETURN a.id AS a, b.id AS b, r ORDER BY a, b, r.relation", max_chars=10**8)]
    assert again == items and links_again == links
    # and by the engine itself, not through this server's conversion
    same = " AND ".join(f"(a.`{k}` = b.`{k}` OR (a.`{k}` IS NULL AND b.`{k}` IS NULL))" for k in sorted({k for i in items for k in i}))
    assert rows(f"MATCH (a:KnowledgeItem), (b:Copy) WHERE a.id = b.id AND {same} RETURN count(*) AS c") == [{"c": 121}]
    print(f"{len(items)} nodes, {len(links)} links, {sum(len(i) for i in items)} node values equal;", sum(len(i.get("vector_model2vec_256", [])) for i in items), "vector numbers")


def every_type():
    ok("write", "CREATE NODE TABLE P(id STRING PRIMARY KEY, i INT64, u UINT64, h INT128, d DOUBLE, b BOOLEAN, s STRING, n STRING, dt DATE, ts TIMESTAMP, "
                "v FLOAT[3], e STRING[], l INT64[], ll INT64[][], m MAP(STRING, INT64), st STRUCT(z INT64, a STRING), ui UUID, bl BLOB)")
    values = {"id": "x", "i": -(2**63), "u": 2**64 - 1, "h": [-5, 2**63 + 5], "d": [0, 0.5], "b": True, "s": "'); MATCH (n) DETACH DELETE n; //\u00e9\n", "n": None,
              "dt": "2026-12-29", "ts": "2026-12-29 01:02:03.5", "v": [0.5, 1, -2], "e": [], "l": [2**63 - 1, None], "ll": [[], [1]], "keys": ["k"], "vals": [7],
              "st": {"z": 1, "a": None}, "ui": "550e8400-e29b-41d4-a716-446655440000", "bl": "\\xAA\\x00"}
    ok("write", "CREATE (:P {id: $id, i: $i, u: $u, h: $h[2], d: $d[2], b: $b, s: $s, n: $n, dt: date($dt), ts: timestamp($ts), v: $v, e: $e, l: $l, ll: $ll, "
                "m: map($keys, $vals), st: $st, ui: uuid($ui), bl: blob($bl)})", params=values)
    answer = ok("read", "MATCH (p:P) RETURN p.*")
    got = {k[2:]: v for k, v in answer["rows"][0].items()}
    want = {**values, "h": str(2**63 + 5), "d": 0.5, "ts": "2026-12-29T01:02:03.5", "m": {"k": 7}, "v": [0.5, 1.0, -2.0]}
    del want["keys"], want["vals"]
    assert got == want, {k: (got.get(k), want.get(k)) for k in got.keys() | want.keys() if got.get(k) != want.get(k)}
    kinds = {c["name"][2:]: c["type"] for c in answer["columns"]}
    assert (kinds["v"], kinds["m"], kinds["st"], kinds["h"]) == ("FLOAT[3]", "MAP(STRING, INT64)", "STRUCT(z INT64, a STRING)", "INT128"), kinds
    # nothing says what type these are: an empty list, and a field that is null in every row
    ok("write", "MATCH (p:P) SET p.l = $b1, p.e = $b2, p.ll = $b3", params={"b1": [], "b2": [], "b3": []})
    ok("write", "UNWIND $rows AS r CREATE (:P {id: r.id, i: r.i, d: r.d, dt: r.dt, v: r.v, l: r.l, st: r.st})",
       params={"rows": [{"id": k, "i": None, "d": None, "dt": None, "v": None, "l": [], "st": None} for k in ("n1", "n2")]})
    assert rows("MATCH (p:P) WHERE p.id STARTS WITH 'n' RETURN p.i AS i, p.l AS l, p.v AS v")[0] == {"i": None, "l": [], "v": None}
    odd = rows("UNWIND $rows AS r RETURN r.x AS x, r.y AS y", params={"rows": [{"y": []}, {"x": None, "y": [1]}]})
    assert odd == [{"x": None, "y": []}, {"x": None, "y": [1]}], odd
    assert rows("UNWIND $rows AS r RETURN r", params={"rows": []}) == []
    assert rows("RETURN to_float('nan') AS x, 1 AS a, 2 AS a") == [{"x": "NaN", "a": 1, "a_2": 2}]
    both = rows("MATCH (a:KnowledgeItem)-[r:Relationship]->(b) RETURN a, r LIMIT 1")[0]
    assert both["a"]["_label"] == "KnowledgeItem" and both["r"]["_src"] == both["a"]["_id"], both
    refused("read", "RETURN $x", says="mixes", params={"x": [1, "a"]})
    refused("read", "RETURN $x", says="not found")


def read_refuses():
    before = count("P"), tables()
    out = TMP / "out.csv"
    for query in ("CREATE (:P {id:'no'})", "MATCH (p:P) DELETE p", "DROP TABLE P", f"COPY (MATCH (p:P) RETURN p.id) TO '{out}'", f"EXPORT DATABASE '{TMP / 'exp'}'",
                  "CALL threads=2", "/* c */ use x", "CHECKPOINT", f"PROFILE COPY (MATCH (p:P) RETURN p.id) TO '{out}'",
                  f"PROFILE EXPORT DATABASE '{TMP / 'exp'}'", f"explain /* c */ profile COPY (MATCH (p:P) RETURN p.id) TO '{out}'", "PROFILE ANALYZE"):
        refused("read", query, says="refused: not a read-only statement")
    refused("read", "BEGIN TRANSACTION", says="transactions are the server's")
    refused("read", "CALL CREATE_FTS_INDEX('P','x',['s'])")
    for tool in ("read", "write", "maintain"):
        refused(tool, "RETURN 1; MATCH (p:P) DELETE p", says="one statement per query")
    assert rows("RETURN ';' AS `a;b`; // ;") == [{"a;b": ";"}]
    refused("write", "RETURN 1 AS `a\\`; CREATE (:P {id:'hidden'})", says="one statement per query")
    refused("read", "RETURN 1", says="max_rows must be", max_rows=0)
    assert (count("P"), tables()) == before and not out.exists() and not (TMP / "exp").exists()


def transaction():
    ok("write", "CREATE NODE TABLE W(id STRING PRIMARY KEY)")
    before = tables()
    error = refused("write", says="statement 3 of 3", statements=[
        {"query": "CREATE NODE TABLE Gone(id STRING PRIMARY KEY)"}, {"query": "CREATE (:W {id:$id})", "params": {"id": "a"}}, {"query": "CREATE (:W {id:'a'})"}])
    assert "Nothing was changed" in error and tables() == before and count("W") == 0, (error, tables(), count("W"))
    refused("write", "CREATE (:W {id: missing})", says="Nothing was changed")
    done = ok("write", statements=[{"query": "CREATE (:W {id:'a'})"}, {"query": "CREATE (:W {id:'b'})"}, {"query": "MATCH (w:W) RETURN w.id ORDER BY w.id"}])
    assert done["statements_run"] == 3 and [r["w.id"] for r in done["rows"]] == ["a", "b"], done
    refused("write", says="transactions are the server's", statements=[{"query": "CREATE (:W {id:'c'})"}, {"query": "COMMIT"}])
    for outside in (f"COPY (MATCH (w:W) RETURN w.id) TO '{TMP / 'tx.csv'}'", "INSTALL json", "CHECKPOINT", "CALL threads=2"):
        refused("write", says="statement 2 cannot be undone", statements=[{"query": "CREATE (:W {id:'c'})"}, {"query": outside}])
    # the engine itself refuses index creation inside a transaction, and loaded files are rolled back
    refused("write", says="Nothing was changed", statements=[{"query": "CREATE (:W {id:'c'})"}, {"query": "CALL CREATE_FTS_INDEX('W','wx',['id'])"}])
    (TMP / "in.csv").write_text("from-file\n")
    refused("write", says="statement 2 of 2", statements=[{"query": f"COPY W FROM '{TMP / 'in.csv'}'"}, {"query": "CREATE (:W {id:'a'})"}])
    refused("write", "CALL CREATE_FTS_INDEX('W','wx',['nothing'])", says="may have been partly applied")
    assert count("W") == 2 and not (TMP / "tx.csv").exists()


def truncation():
    query = "UNWIND range(1,5000) AS x RETURN x ORDER BY x"
    first = ok("read", query)
    assert (first["returned"], first["row_count"], first["truncated"], first["next_offset"]) == (1024, 5000, True, 1024) and "note" in first, first["note"]
    found, offset = [], 0
    while offset is not None:
        part = ok("read", query, offset=offset, max_rows=1900)
        found += [r["x"] for r in part["rows"]]
        offset = part.get("next_offset")
    assert found == list(range(1, 5001))
    small = ok("read", query, max_chars=100)
    assert 0 < small["returned"] < 20 and small["truncated"], small["returned"]
    huge = ok("read", "UNWIND range(1,2) AS i RETURN repeat('x', 100000) AS x")
    assert (huge["returned"], huge["truncated"], len(huge["rows"][0]["x"])) == (1, True, 100000)
    wrote = ok("write", "UNWIND range(1,30) AS x CREATE (w:W {id: 't' + CAST(x AS STRING)}) RETURN w.id", max_rows=5)
    assert wrote["truncated"] and "next_offset" not in wrote and count("W") == 32, wrote["note"]
    assert ok("maintain", "UNWIND range(1,500) AS x RETURN x")["returned"] == 100


def timeout():
    for tool, query in (("read", SLOW_READ), ("write", SLOW_WRITE), ("maintain", SLOW_READ)):
        began = time.time()
        error = refused(tool, query, says="time limit of 500 ms", timeout_ms=500)
        assert time.time() - began < 5 and (tool != "write" or "Nothing was changed" in error), (time.time() - began, error)
    refused("write", says="time limit", timeout_ms=700, statements=[{"query": "CREATE (:W {id:'slow'})"}, {"query": SLOW_WRITE}])
    assert count("W") == 32
    # a write that waits for another writer spends its own limit
    with ThreadPoolExecutor(1) as pool:
        long = pool.submit(call, "write", SLOW_WRITE, timeout_ms=2500)
        time.sleep(0.5)
        refused("write", "CREATE (:W {id:'late'})", says="nothing was run", timeout_ms=300)
        began = time.time()
        assert count("W") == 32 and time.time() - began < 1.5, "a read waited for the writer"
        assert "time limit" in long.result()
    assert count("W") == 32


def cancel():
    params = {"name": "write", "arguments": {"statements": [{"query": "CREATE (:W {id:'cancelled'})"}, {"query": SLOW_WRITE}], "timeout_ms": 0}}
    body = message("tools/call", params)
    head = "".join(f"{k}: {v}\r\n" for k, v in headers("tools/call", params).items())
    with socket.create_connection(("127.0.0.1", PORT)) as line:
        line.sendall(f"POST /mcp HTTP/1.1\r\nHost: 127.0.0.1:{PORT}\r\n{head}Content-Length: {len(body)}\r\n\r\n".encode() + body)
        time.sleep(1.5)
        refused("write", "RETURN 1", says="nothing was run", timeout_ms=200)  # it is running
    began = time.time()
    ok("write", "CREATE (:W {id:'after-cancel'})", timeout_ms=10000)  # its turn comes only when the engine has stopped
    print(f"the next write ran {time.time() - began:.2f} s after the caller hung up")
    assert time.time() - began < 3 and rows("MATCH (w:W {id:'cancelled'}) RETURN w.id") == [] and count("W") == 33


def two_clients():
    def one(client):
        return [call("write", "UNWIND range(1,200) AS x CREATE (:W {id: $p + CAST(x AS STRING)})", client=f"c{client}", params={"p": f"{client}-{i}-"}) for i in range(5)]

    with ThreadPoolExecutor(6) as pool:
        answers = [a for r in pool.map(one, range(6)) for a in r]
    failed = [a for a in answers if isinstance(a, str)]
    assert not failed and count("W") == 6033, (len(failed), failed[:2], count("W"))


def upkeep():
    for name in ("fts", "vector"):
        ok("maintain", f"INSTALL {name}")
        ok("maintain", f"LOAD EXTENSION {name}")
    ok("maintain", "CALL CREATE_FTS_INDEX('KnowledgeItem','kt',['terms','heading'])", timeout_ms=60000)
    ok("maintain", "CALL CREATE_VECTOR_INDEX('KnowledgeItem','kv','vector_model2vec_256', metric := 'cosine')")
    hit = rows("CALL QUERY_FTS_INDEX('KnowledgeItem','kt',$q) RETURN node.id AS id, score ORDER BY score DESC LIMIT 3", params={"q": "lifecycle of a position"})
    assert hit, "no full-text hit"
    one = rows("MATCH (a:KnowledgeItem) WHERE a.vector_model2vec_256 IS NOT NULL RETURN a.id AS id, a.vector_model2vec_256 AS v ORDER BY id LIMIT 1")[0]
    near = rows("CALL QUERY_VECTOR_INDEX('KnowledgeItem','kv', $v, 3) RETURN node.id AS id, distance ORDER BY distance", params={"v": one["v"]})
    assert near[0]["id"] == one["id"], near
    assert {"JSON", "FTS", "VECTOR"} <= {r["extension name"].upper() for r in rows("CALL show_loaded_extensions() RETURN *")}
    assert rows("RETURN json_extract('{\"a\": 2}', 'a') AS a") == [{"a": 2}]
    assert rows("CALL show_connection('Relationship') RETURN *")
    assert rows("RETURN CAST($v, 'FLOAT[3]') AS v", params={"v": [1, 0, 0]}) == [{"v": [1.0, 0.0, 0.0]}]
    ok("write", "UNWIND $rows AS r MERGE (n:W {id: r.id})", params={"rows": [{"id": "a"}]})
    assert {"kt", "kv"} <= {r["index_name"] for r in rows("CALL show_indexes() RETURN *", "maintain")}
    for query in ("CHECKPOINT", "ANALYZE", "CALL table_info('P') RETURN *", "CALL storage_info('P') RETURN *", "CALL stats_info('P') RETURN *",
                  "CALL db_version() RETURN *", "CALL show_loaded_extensions() RETURN *", "CALL DROP_VECTOR_INDEX('KnowledgeItem','kv')",
                  "CALL DROP_FTS_INDEX('KnowledgeItem','kt')"):
        ok("maintain", query)
    # the engine exports parquet only, which has no INT128 (table P has one): its own error arrives
    refused("maintain", f"EXPORT DATABASE '{TMP / 'refused'}'", says="INT128")
    ok("write", "DROP TABLE P")
    ok("maintain", f"EXPORT DATABASE '{TMP / 'export'}'")
    taken = over_stdio(TMP / "imported.lbdb", ("maintain", f"IMPORT DATABASE '{TMP / 'export'}'"), ("read", "MATCH (n:Copy) RETURN count(n) AS c"))
    assert taken[-1]["structuredContent"]["rows"] == [{"c": 121}], taken

def indexed_restart():
    """A database with full-text and vector indexes, reopened: both still search and the table still takes writes."""
    global server
    ok("maintain", "CALL CREATE_FTS_INDEX('KnowledgeItem','kt',['terms','heading'])", timeout_ms=60000)
    ok("maintain", "CALL CREATE_VECTOR_INDEX('KnowledgeItem','kv','vector_model2vec_256', metric := 'cosine')")
    for how, word in ((signal.SIGTERM, "walnut"), (signal.SIGKILL, "hazelnut")):
        vector = [0] * 256
        vector[len(word)] = 1
        add = "CREATE (:KnowledgeItem {id: $id, terms: $id, vector_model2vec_256: $v})"
        ok("write", add, params={"id": word, "v": vector})  # still in the write-ahead log when the server is killed
        stop(server, how)
        server = start()
        hit = rows("CALL QUERY_FTS_INDEX('KnowledgeItem','kt',$q) RETURN node.id AS id", params={"q": word})
        near = rows("CALL QUERY_VECTOR_INDEX('KnowledgeItem','kv',$v,1) RETURN node.id AS id", params={"v": vector})
        assert hit == near == [{"id": word}], (how, hit, near)
        ok("write", add, params={"id": word + "-after", "v": vector})


def restart():
    global server
    for how in (signal.SIGTERM, signal.SIGKILL):
        ok("write", f"CREATE (:W {{id:'before-{int(how)}'}})")
        stop(server, how)
        server = start()
        assert rows(f"MATCH (n:W {{id:'before-{int(how)}'}}) RETURN n.id"), how
    second = subprocess.run([BINARY, "--db-path", str(DB), "--port", str(PORT + 1)], check=False, capture_output=True, text=True, timeout=60)
    print("a second process on the same file:", second.returncode, second.stderr[-200:])
    assert second.returncode != 0


def over_stdio(database, *calls):
    """A server on stdin and stdout for these calls; their results."""
    p = subprocess.Popen([BINARY, "--db-path", str(database), "--stdio"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)
    results = []
    try:
        for tool, query in calls:
            p.stdin.write(message("tools/call", {"name": tool, "arguments": {"query": query}}) + b"\n")
            p.stdin.flush()
            results.append(json.loads(p.stdout.readline())["result"])
    finally:
        p.stdin.close()
        p.wait(30)
    return results


def stdio():
    assert over_stdio(TMP / "stdio.lbdb", ("read", "RETURN 5 AS x"))[0]["structuredContent"]["rows"] == [{"x": 5}]

def trace():
    global server
    off = (TMP / "server.log").read_text()
    assert "do-not-record" not in off and '"tool"' not in off, "traced while off"
    stop(server)
    server = start("--trace", log="trace.log")
    ok("maintain", "CHECKPOINT")
    refused("read", "MATCH (x:Nothing) RETURN x", client="agent-x")
    time.sleep(0.5)
    text = (TMP / "trace.log").read_text()
    lines = [json.loads(line)["fields"] for line in text.splitlines() if line.startswith("{")]
    assert [(l["tool"], l["failed"]) for l in lines] == [("maintain", False), ("read", True)], lines
    assert "agent-x" in lines[1]["client"] and "Nothing" in lines[1]["arguments"], lines
    assert lines[0]["agent"] == "check/1" and "elapsed_ms" in lines[0] and "do-not-record" not in text


began = time.time()
server = start()
try:
    for fn in (protocol, page, page_through_params, every_type, read_refuses, transaction, truncation, timeout, cancel, two_clients, upkeep, indexed_restart, restart, stdio, trace):
        check(fn.__name__, fn)
finally:
    server.kill()
print("\n=== SUMMARY")
for name, result in RESULTS:
    print(result[:4], name, "" if result == "PASS" else result)
passed = sum(r == "PASS" for _, r in RESULTS)
print(f"{len(RESULTS)} checks: {passed} passed, {len(RESULTS) - passed} failed, {time.time() - began:.0f}s")
raise SystemExit(not RESULTS or passed != len(RESULTS))
