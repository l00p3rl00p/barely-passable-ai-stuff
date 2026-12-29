"""Real processes, a disposable database. Usage: check.py BINARY"""
import gzip, json, os, signal, subprocess, sys, tempfile, time, urllib.request
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

BINARY = os.path.abspath(sys.argv[1])
HERE = Path(__file__).parent
TMP = Path(tempfile.mkdtemp())
DB, PORT = TMP / "test.lbdb", 8899
URL = f"http://127.0.0.1:{PORT}/mcp"
RESULTS = []


def start(*extra, log="server.log"):
    p = subprocess.Popen([BINARY, "--db-path", str(DB), "--port", str(PORT), *extra], stderr=open(TMP / log, "a"))
    for _ in range(300):
        try:
            rpc("tools/list", {})
            return p
        except OSError:
            assert p.poll() is None, (TMP / log).read_text()[-2000:]
            time.sleep(0.1)
    raise AssertionError("server did not answer")


def stop(p, how=signal.SIGTERM):
    p.send_signal(how)
    p.wait(60)


def rpc(method, params):
    body = json.dumps({"jsonrpc": "2.0", "id": 1, "method": method, "params": params}).encode()
    request = urllib.request.Request(URL, body, {"Content-Type": "application/json", "Accept": "application/json, text/event-stream",
                                                 "User-Agent": "check/1", "Authorization": "Bearer do-not-record"})
    with urllib.request.urlopen(request, timeout=120) as response:
        return json.loads(response.read())


def call(tool, query):
    reply = rpc("tools/call", {"name": tool, "arguments": {"query": query}})
    result = reply.get("result")
    assert result, reply
    return result["isError"], result["content"][0]["text"]


def ok(tool, query):
    failed, text = call(tool, query)
    assert not failed, (query[:200], text)
    return text


def check(name, fn):
    try:
        fn()
        RESULTS.append((name, "PASS"))
    except Exception as e:  # report every finding, not only the first
        RESULTS.append((name, f"FAIL {type(e).__name__}: {str(e)[:600]}"))
    print(RESULTS[-1], flush=True)


server = start()


def tools():
    listed = rpc("tools/list", {})["result"]["tools"]
    assert [t["name"] for t in listed] == ["read", "write", "maintain"], listed


def scan_record():
    lines = gzip.open(HERE / "page-write.jsonl.gz", "rt").read().splitlines()
    started = time.time()
    done = []

    def reads():
        answers = []
        while time.time() - started < 600 and not done:
            answers.append(call("read", "CALL show_tables() RETURN name"))
        return answers

    with ThreadPoolExecutor(4) as pool:
        readers = [pool.submit(reads) for _ in range(3)]
        for line in lines:
            ok("write", json.loads(line)["query"])
        done.append(True)
        answers = [a for r in readers for a in r.result()]
    print(f"{len(lines)} writes in {time.time() - started:.2f} s while {len(answers)} reads ran, {sum(f for f, _ in answers)} failed")
    assert not any(f for f, _ in answers)
    counts = ok("read", "MATCH (n:KnowledgeItem) RETURN count(n), count(n.vector_model2vec_256)")
    links = ok("read", "MATCH ()-[r:Relationship]->() RETURN count(r)")
    print(counts.replace("\n", " = "), "|", links.replace("\n", " = "))
    assert counts.split("\n")[1] == "121|12" and links.split("\n")[1] == "120", (counts, links)


def found_again():
    one = ok("read", "MATCH (n:KnowledgeItem) WHERE n.vector_model2vec_256 IS NOT NULL RETURN n.id ORDER BY n.id LIMIT 1").split("\n")[1]
    near = ok("read", f"MATCH (a:KnowledgeItem {{id:'{one}'}}), (n:KnowledgeItem) WHERE n.vector_model2vec_256 IS NOT NULL "
                      "RETURN n.id, array_cosine_similarity(n.vector_model2vec_256, a.vector_model2vec_256) AS s ORDER BY s DESC LIMIT 3")
    assert near.split("\n")[1].startswith(one + "|"), near
    around = ok("read", f"MATCH (a:KnowledgeItem {{id:'{one}'}})-[:Relationship*1..2]-(b) RETURN count(DISTINCT b.id)")
    print("nearest:", near.replace("\n", " ; "), "| around:", around.replace("\n", " = "))


def many_writers():
    ok("write", "CREATE NODE TABLE W(id STRING PRIMARY KEY)")

    def one(client):
        return [call("write", f"UNWIND range(1,200) AS x CREATE (:W {{id: '{client}-{i}-' + CAST(x AS STRING)}})") for i in range(10)]

    with ThreadPoolExecutor(6) as pool:
        answers = [a for r in pool.map(one, range(6)) for a in r]
    failed = [t for f, t in answers if f]
    print(f"60 concurrent writes from 6 clients: {len(failed)} failed", failed[:1])
    assert not failed, failed[:2]


def extensions():
    for name in ("fts", "vector"):
        ok("maintain", f"INSTALL {name}")
        ok("maintain", f"LOAD EXTENSION {name}")
    ok("maintain", "CALL CREATE_FTS_INDEX('KnowledgeItem','kt',['terms','heading'])")
    print(ok("read", "CALL QUERY_FTS_INDEX('KnowledgeItem','kt','lifecycle of a position') RETURN node.id, score ORDER BY score DESC LIMIT 3"))
    ok("maintain", "CALL CREATE_VECTOR_INDEX('KnowledgeItem','kv','vector_model2vec_256', metric := 'cosine')")
    # the index takes a literal vector, not one read by the same query
    vector = ok("read", "MATCH (a:KnowledgeItem) WHERE a.vector_model2vec_256 IS NOT NULL RETURN a.vector_model2vec_256 LIMIT 1").split("\n")[1]
    print(ok("read", f"CALL QUERY_VECTOR_INDEX('KnowledgeItem','kv', {vector}, 3) RETURN node.id, distance ORDER BY distance"))


def short_maintenance():
    assert ok("maintain", "CHECKPOINT").startswith("done"), "a status only"
    assert ok("maintain", "MATCH (n:KnowledgeItem) RETURN n.id") == "done: 121 rows", "rows must not reach the caller"


def errors_and_limits():
    failed, text = call("read", "MATCH (x:Nothing) RETURN x")
    assert failed, text
    text = ok("read", "UNWIND range(1,5000) AS x RETURN x")
    assert "truncated at 1024 rows" in text, text[-200:]


def not_enforced():
    ok("read", "CREATE (:W {id:'written-through-read'})")


def restart():
    global server
    for how in (signal.SIGTERM, signal.SIGKILL):
        ok("write", f"CREATE (:W {{id:'before-{int(how)}'}})")
        stop(server, how)
        server = start()
        assert f"before-{int(how)}" in ok("read", f"MATCH (n:W {{id:'before-{int(how)}'}}) RETURN n.id")
    print("kept over SIGTERM and SIGKILL")


def second_process():
    p = subprocess.run([BINARY, "--db-path", str(DB), "--port", str(PORT + 1)], capture_output=True, text=True, timeout=60)
    print("a second process on the same file:", p.returncode, p.stderr[-300:])
    assert p.returncode != 0


def trace():
    global server
    off = (TMP / "server.log").read_text()
    assert "do-not-record" not in off and '"tool"' not in off, "traced while off"
    stop(server)
    server = start("--trace", log="trace.log")
    ok("maintain", "CHECKPOINT")
    rpc("tools/call", {"name": "read", "arguments": {"query": "MATCH (x:Nothing) RETURN x"},
                       "_meta": {"io.modelcontextprotocol/clientInfo": {"name": "agent-x", "version": "1"}}})
    time.sleep(0.5)
    text = (TMP / "trace.log").read_text()
    lines = [json.loads(line)["fields"] for line in text.splitlines() if line.startswith("{")]
    print(json.dumps(lines)[:900])
    assert [(l["tool"], l["failed"]) for l in lines] == [("maintain", False), ("read", True)], lines
    assert lines[0]["client"] == "" and "agent-x" in lines[1]["client"], "the caller as the request names it, never a placeholder"
    assert lines[0]["agent"] == "check/1" and "elapsed_ms" in lines[0] and "do-not-record" not in text


for name, fn in [("three tools", tools), ("a real scan's record written while others read", scan_record), ("found again", found_again),
                 ("six clients writing at once", many_writers), ("extensions and indexes through maintain", extensions),
                 ("maintenance answers a status", short_maintenance), ("errors and limits", errors_and_limits),
                 ("nothing enforced", not_enforced), ("restart", restart), ("second process refused", second_process),
                 ("trace off then on", trace)]:
    check(name, fn)
stop(server)
print("\n=== SUMMARY")
for name, result in RESULTS:
    print(result[:4], name, "" if result == "PASS" else result)
passed = sum(r == "PASS" for _, r in RESULTS)
print(f"{len(RESULTS)} checks: {passed} passed, {len(RESULTS) - passed} failed")
raise SystemExit(not RESULTS or passed != len(RESULTS))
