"""Temporary probe: one official server owning a file, several clients at once, and a restart."""
import asyncio, subprocess, time, urllib.request
from mcp import ClientSession
from mcp.client.sse import sse_client

URL = "http://127.0.0.1:8877/sse"


def start():
    p = subprocess.Popen(["mcp-server-ladybug", "--db-path", "multi.lbdb", "--transport", "sse", "--port", "8877"],
                         stdout=subprocess.DEVNULL, stderr=open("multi.log", "a"))
    time.sleep(3)
    print("server alive:", p.poll() is None)
    return p


async def q(s, c):
    r = await asyncio.wait_for(s.call_tool("query", {"query": c}), 30)
    return (r.isError, r.content[0].text.replace("\n", " ")[-160:])


async def main():
    p = start()
    try:
        async with sse_client(URL) as (r1, w1), ClientSession(r1, w1) as a, sse_client(URL) as (r2, w2), ClientSession(r2, w2) as b:
            await a.initialize()
            await b.initialize()
            print("schema", await q(a, "CREATE NODE TABLE K(id INT64 PRIMARY KEY, body STRING)"))
            t = time.time()

            async def writer():
                return [await q(a, f"UNWIND range({i*1000}, {i*1000+999}) AS x CREATE (:K {{id: x, body: 'kettle'}})") for i in range(20)]

            async def reader():
                return [await q(b, "MATCH (k:K) RETURN count(k)") for _ in range(20)]

            w, r = await asyncio.gather(writer(), reader())
            print("20 writes while 20 reads", round(time.time() - t, 2), "s; write errors", sum(e for e, _ in w), "read errors", sum(e for e, _ in r))
            print("first read", r[0][1], "| final", await q(b, "MATCH (k:K) RETURN count(k)"))
            print("large result", await q(b, "MATCH (k:K) RETURN k.id, k.body"))
            print("two statements", await q(b, "MATCH (k:K {id:1}) RETURN k.id; MATCH (k:K {id:2}) RETURN k.id"))
            p.kill()
            p.wait()
            p = start()
            try:
                print("old session after restart", await q(b, "MATCH (k:K) RETURN count(k)"))
            except BaseException as e:
                print("old session after restart FAILED:", type(e).__name__, str(e)[:200])
    except BaseException as e:
        print("session block ended:", type(e).__name__, str(e)[:300])
    finally:
        p.kill()
        p.wait()
    print("streamable HTTP endpoint:")
    p = start()
    try:
        urllib.request.urlopen(urllib.request.Request("http://127.0.0.1:8877/mcp", b"{}", {"Content-Type": "application/json"}), timeout=5)
        print("/mcp answered")
    except Exception as e:
        print("/mcp", str(e)[:100])
    p.kill()
    print(open("multi.log").read()[-600:])


asyncio.run(main())
