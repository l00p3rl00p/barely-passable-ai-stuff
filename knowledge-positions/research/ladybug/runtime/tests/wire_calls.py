"""Wire-level MCP harness: run the same tool calls through any JITK Ladybug executable
over real MCP stdio, against a disposable copy of a database, and record the outputs.

Used to (1) capture the Python runtime's reference behaviour and (2) drive the Rust
binary through the identical host entrypoint. Never touches a live database.

usage: python wire_calls.py CALLS.json DB_COPY OUT.json -- COMMAND [ARGS...]
"""
import asyncio, json, os, shutil, sys, tempfile, time
from pathlib import Path
from mcp import ClientSession, StdioServerParameters
from mcp.client.stdio import stdio_client

async def run(calls, db_copy, command, env_extra):
    with tempfile.TemporaryDirectory() as td:
        name = Path(db_copy).stem
        db = Path(td) / 'databases' / name / (name + '.lbdb')
        db.parent.mkdir(parents=True)
        shutil.copy2(db_copy, db)  # disposable copy; the given file is never opened for write
        env = dict(os.environ, HOME=td, JITK_HOME=td, JITK_DB=str(db), JITK_LADYBUG_BUFFER_MB='256',
                   JITK_LADYBUG_EXTRACTOR='/missing-test-extractor', **env_extra)
        out = {'tools': None, 'calls': []}
        async with stdio_client(StdioServerParameters(command=command[0], args=command[1:], env=env)) as (r, w):
            async with ClientSession(r, w) as s:
                await s.initialize()
                out['tools'] = sorted(t.name for t in (await s.list_tools()).tools)
                for c in calls:
                    t = time.monotonic()
                    res = await s.call_tool(c['tool'], c.get('args', {}))
                    out['calls'].append({'tool': c['tool'], 'args': c.get('args', {}), 'ms': round((time.monotonic() - t) * 1000, 1),
                                         'result': res.structured_content if res.structured_content is not None else [x.model_dump(mode='json') for x in res.content]})
        return out

if __name__ == '__main__':
    calls_path, db_copy, out_path, sep, *command = sys.argv[1:]
    assert sep == '--' and command
    calls = json.loads(Path(calls_path).read_text())
    result = asyncio.run(run(calls['calls'], db_copy, command, calls.get('env', {})))
    Path(out_path).write_text(json.dumps(result, indent=1, ensure_ascii=False, sort_keys=True))
    for c in result['calls']:
        r = c['result']; o = r.get('outcome') if isinstance(r, dict) else 'content'
        print(f"{c['tool']:32} {o:12} {c['ms']:>9}ms", flush=True)
