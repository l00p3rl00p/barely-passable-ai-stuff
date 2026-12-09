"""Drive the Rust MCP over real stdio (jitk-ladybug mcp) against a disposable JITK_HOME.
usage: drive.py HOME BIN LOG.jsonl CALLS.json   (calls: [{"tool":..,"args":..,"why":..}])
Each call and its full reply is appended to LOG.jsonl with elapsed ms and reply bytes."""
import asyncio, json, os, sys, time
from mcp import ClientSession, StdioServerParameters
from mcp.client.stdio import stdio_client
home, binary, log, calls = sys.argv[1], sys.argv[2], sys.argv[3], json.load(open(sys.argv[4]))
env = dict(os.environ, HOME=home, JITK_HOME=home, JITK_DB=os.path.join(home, 'databases/anchor/anchor.lbdb'),
           JITK_MCP_WORKSPACE='1', JITK_LADYBUG_BUFFER_MB=os.environ.get('CR_BUFFER_MB', '256'))
async def main():
    async with stdio_client(StdioServerParameters(command=binary, args=['mcp'], env=env)) as (r, w):
        async with ClientSession(r, w) as s:
            init = await s.initialize()
            with open(log, 'a') as out:
                for c in calls:
                    t = time.monotonic(); res = await s.call_tool(c['tool'], c.get('args', {}))
                    ms = round((time.monotonic() - t) * 1000, 1); sc = res.structured_content
                    rec = {'tool': c['tool'], 'args': c.get('args', {}), 'why': c.get('why'), 'ms': ms,
                           'reply_bytes': len(json.dumps(sc)), 'protocol': init.protocol_version, 'result': sc}
                    out.write(json.dumps(rec, ensure_ascii=False) + '\n')
                    e = (sc.get('errors') or [{}])[0].get('code', '') if sc else ''
                    print(f"{c['tool']:30} {sc.get('outcome') if sc else '?'} {e} {ms}ms {rec['reply_bytes']}B")
asyncio.run(main())
