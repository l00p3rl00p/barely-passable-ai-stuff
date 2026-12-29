"""Temporary probe (not for merge): what LadybugDB's own MCP server can do, by real calls."""
import json, subprocess, time, math

p = subprocess.Popen(["mcp-server-ladybug", "--db-path", "probe.lbdb"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=open("server.log","w"), text=True)
n = 0
def rpc(method, params):
    global n
    n += 1
    p.stdin.write(json.dumps({"jsonrpc": "2.0", "id": n, "method": method, "params": params}) + "\n"); p.stdin.flush()
    while True:
        line = p.stdout.readline()
        if not line.startswith("{"):
            if line: continue
            raise SystemExit("server exited: " + open("server.log").read()[-1500:])
        m = json.loads(line)
        if m.get("id") == n: return m
rpc("initialize", {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "probe", "version": "1"}})
p.stdin.write('{"jsonrpc":"2.0","method":"notifications/initialized"}\n'); p.stdin.flush()
print(json.dumps(rpc("tools/list", {}))[:900])

def q(label, cypher):
    t = time.time(); r = rpc("tools/call", {"name": "query", "arguments": {"query": cypher}})
    body = r.get("result", r.get("error"))
    text = body["content"][0]["text"] if "content" in body else json.dumps(body)
    print(f"\n== {label} ({time.time()-t:.3f}s)\n{text[:900]}")

def vec(a, b):
    v = [0.0] * 256; v[0] = a; v[1] = b; s = math.hypot(a, b); return "[" + ",".join(f"{x/s:.6f}" for x in v) + "]"
q("schema", "CREATE NODE TABLE K(id STRING PRIMARY KEY, body STRING, v FLOAT[256])")
q("edges", "CREATE REL TABLE R(FROM K TO K)")
for i, (body, v) in enumerate([("apple pie baking oven", vec(1, 0)), ("oven cleaning heat", vec(.2, 1)), ("kettle water boil", vec(0, 1))], 1):
    q(f"insert {i}", f"CREATE (:K {{id:'{i}', body:'{body}', v:{v}}})")
q("link", "MATCH (a:K {id:'1'}), (b:K {id:'2'}), (c:K {id:'3'}) CREATE (a)-[:R]->(b), (b)-[:R]->(c)")
q("get by id", "MATCH (k:K {id:'1'}) RETURN k.id, k.body")
q("traverse 1..2", "MATCH (a:K {id:'1'})-[:R*1..2]-(b:K) RETURN DISTINCT b.id")
q("vector, array function, no extension", f"MATCH (k:K) RETURN k.id, array_cosine_similarity(k.v, CAST({vec(1,0)} AS FLOAT[256])) AS s ORDER BY s DESC LIMIT 3")
for ext in ("vector", "fts", "algo"):
    q(f"install {ext}", f"INSTALL {ext}"); q(f"load {ext}", f"LOAD EXTENSION {ext}")
q("vector index", "CALL CREATE_VECTOR_INDEX('K','kv','v', metric := 'cosine')")
q("vector query", f"CALL QUERY_VECTOR_INDEX('K','kv', CAST({vec(1,0)} AS FLOAT[256]), 3) RETURN node.id, distance ORDER BY distance")
q("fts index", "CALL CREATE_FTS_INDEX('K','kt',['body'])")
q("fts query", "CALL QUERY_FTS_INDEX('K','kt','which oven') RETURN node.id, score ORDER BY score DESC")
q("ONE query: vector then around", f"CALL QUERY_VECTOR_INDEX('K','kv', CAST({vec(1,0)} AS FLOAT[256]), 1) WITH node, distance MATCH (node)-[:R*1..2]-(b:K) RETURN node.id, b.id, distance")
q("ONE query: vector, around, then lexical", f"CALL QUERY_VECTOR_INDEX('K','kv', CAST({vec(1,0)} AS FLOAT[256]), 1) WITH node MATCH (node)-[:R*0..2]-(b:K) WITH collect(DISTINCT b.id) AS around CALL QUERY_FTS_INDEX('K','kt','which oven') RETURN around, node.id, score")
q("install llm", "INSTALL llm"); q("load llm", "LOAD EXTENSION llm")
q("text to vector in the engine", "RETURN CREATE_EMBEDDING('which oven', 'ollama', 'nomic-embed-text')")
p.stdin.close()
