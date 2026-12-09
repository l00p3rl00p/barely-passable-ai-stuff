"""Wire-level MCP harness: run the same tool calls through any JITK Ladybug executable
over real MCP stdio, against a disposable copy of a database, and record the outputs.

Used to (1) capture the Python runtime's reference behaviour and (2) drive the Rust
binary through the identical host entrypoint. Never touches a live database.

usage: python wire_calls.py CALLS.json DB_COPY OUT.json -- COMMAND [ARGS...]

Call arguments may reference, inside any string:
  ${TMP}          the disposable home directory of this run
  ${ORIGINALS}    a fresh copy of the CALLS.json "originals" directory (relative to CALLS.json)
  ${N:a.b.0.c}    a value from call N's structured result (0-based), e.g. ${2:data.results.0.id}
"""
import asyncio, json, os, re, shutil, sys, tempfile, time
from pathlib import Path
from mcp import ClientSession, StdioServerParameters
from mcp.client.stdio import stdio_client

REF = re.compile(r"\$\{(TMP|ORIGINALS|(\d+):([^}]+))\}")

def resolve(v, results, td, originals):
    """Substitute ${...} references in every string of a call's arguments."""
    if isinstance(v, dict): return {k: resolve(x, results, td, originals) for k, x in v.items()}
    if isinstance(v, list): return [resolve(x, results, td, originals) for x in v]
    if not isinstance(v, str): return v
    def one(m):
        if m.group(1) == 'TMP': return td
        if m.group(1) == 'ORIGINALS': return originals
        cur = results[int(m.group(2))]
        for k in m.group(3).split('.'): cur = cur[int(k)] if isinstance(cur, list) else cur[k]
        return str(cur)
    return REF.sub(one, v)

async def run(calls, db_copy, command, env_extra, originals_src=None):
    with tempfile.TemporaryDirectory() as td:
        originals = os.path.join(td, 'originals')
        if originals_src: shutil.copytree(originals_src, originals)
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
                results = []
                for c in calls:
                    args = resolve(c.get('args', {}), results, td, originals)
                    t = time.monotonic()
                    res = await s.call_tool(c['tool'], args)
                    results.append(res.structured_content)
                    out['calls'].append({'tool': c['tool'], 'args': args, 'expect': c.get('expect'), 'ms': round((time.monotonic() - t) * 1000, 1),
                                         'result': res.structured_content if res.structured_content is not None else [x.model_dump(mode='json') for x in res.content]})
        return out

if __name__ == '__main__':
    calls_path, db_copy, out_path, sep, *command = sys.argv[1:]
    assert sep == '--' and command
    calls = json.loads(Path(calls_path).read_text())
    src = str(Path(calls_path).parent / calls['originals']) if calls.get('originals') else None
    result = asyncio.run(run(calls['calls'], db_copy, command, calls.get('env', {}), src))
    Path(out_path).write_text(json.dumps(result, indent=1, ensure_ascii=False, sort_keys=True))
    for c in result['calls']:
        r = c['result']; o = r.get('outcome') if isinstance(r, dict) else 'content'
        print(f"{c['tool']:32} {o:12} {c['ms']:>9}ms", flush=True)
