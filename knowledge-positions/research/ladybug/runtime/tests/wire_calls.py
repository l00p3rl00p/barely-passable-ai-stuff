"""Wire-level MCP harness: run the same tool calls through any JITK Ladybug executable
over real MCP stdio, against a disposable copy of a database, and record the outputs.

Used to (1) capture the Python runtime's reference behaviour and (2) drive the Rust
binary through the identical host entrypoint. Never touches a live database.

usage: python wire_calls.py CALLS.json DB_COPY OUT.json -- COMMAND [ARGS...]

Call arguments may reference, inside any string:
  ${TMP}          the disposable home directory of this run
  ${ORIGINALS}    a fresh copy of the CALLS.json "originals" directory (relative to CALLS.json)
  ${N:a.b.0.c}    a value from call N's structured result (0-based), e.g. ${2:data.results.0.id}

A call may carry `assert`: a list of data checks on its own structured result, each
"PATH OP VALUE" where PATH is dotted (data.receipt.affected), or len(PATH); OP is one of
== != > >= < <= ~ (JSON text contains) !~ (does not contain); VALUE is a JSON literal or a
whole ${N:path} reference (compared as the raw value). Results land in each call's
"asserts" with ok/got, and evidence.sh fails on any false.

A fixture entry may instead be a filesystem step between calls (to exercise moved, missing or
changed originals; SDF review §3.2/§4):
  {"fs": "move", "from": P, "to": P} | {"fs": "delete", "path": P} | {"fs": "append", "path": P, "text": T}
  | {"fs": "write", "path": P, "text": T} | {"fs": "write", "path": P, "hex": H (raw bytes)} | {"fs": "mkdir", "path": P} | {"fs": "link", "path": P}
move/delete/append/write paths must lie inside ${ORIGINALS}; mkdir and link (a client config folder,
a link to the runtime binary under test) may lie anywhere inside ${TMP}. A step occupies an index like a call, so ${N:...} stays aligned.
"""
import asyncio, json, os, re, shutil, sys, tempfile, time
from pathlib import Path
from mcp import ClientSession, StdioServerParameters
from mcp.client.stdio import stdio_client

REF = re.compile(r"\$\{(TMP|ORIGINALS|(\d+):([^}]+))\}")
WHOLE = re.compile(r"^\$\{(\d+):([^}]+)\}$")
OPS = ['>=', '<=', '!=', '==', '!~', '~', '>', '<']

def path_get(cur, path):
    """Dotted lookup; a missing key or index yields None (so `== null` asserts absence)."""
    for k in path.split('.'):
        if isinstance(cur, list):
            try: cur = cur[int(k)]
            except (ValueError, IndexError): return None
        elif isinstance(cur, dict): cur = cur.get(k)
        else: return None
    return cur

def check_assert(expr, result, results):
    """Evaluate one "PATH OP VALUE" data check; returns (ok, got)."""
    for op in OPS:
        left, sep, right = expr.partition(' ' + op + ' ')
        if sep: break
    else: return False, 'unparsable assert'
    left, right = left.strip(), right.strip()
    got = len(path_get(result, left[4:-1]) or []) if left.startswith('len(') and left.endswith(')') else path_get(result, left)
    m = WHOLE.match(right)
    want = path_get(results[int(m.group(1))], m.group(2)) if m else json.loads(right)
    if op in ('~', '!~'):
        has = (want if isinstance(want, str) else json.dumps(want)) in json.dumps(got, ensure_ascii=False)
        return (has if op == '~' else not has), got
    # Only the requested comparison is evaluated (ordering dicts or None would raise).
    cmp = {'==': lambda: got == want, '!=': lambda: got != want, '>': lambda: got > want,
           '>=': lambda: got >= want, '<': lambda: got < want, '<=': lambda: got <= want}[op]
    try: ok = cmp()
    except TypeError: ok = False
    return ok, got

def fs_step(c, td, originals, binary):
    """Apply one filesystem step inside the disposable run directory (never outside it)."""
    root = td if c['fs'] in ('mkdir', 'link') else originals
    inside = lambda p: os.path.realpath(p).startswith(os.path.realpath(root) + os.sep)
    paths = [c[k] for k in ('from', 'to', 'path') if k in c]
    if not all(inside(p) for p in paths): raise SystemExit(f"fs step outside {root}: {c}")
    if c['fs'] in ('write', 'link'): Path(c['path']).parent.mkdir(parents=True, exist_ok=True)
    if c['fs'] == 'move': shutil.move(c['from'], c['to'])
    elif c['fs'] == 'write' and 'hex' in c: Path(c['path']).write_bytes(bytes.fromhex(c['hex']))  # raw bytes (e.g. invalid UTF-8)
    elif c['fs'] == 'write': Path(c['path']).write_text(c['text'], encoding='utf-8')
    elif c['fs'] == 'mkdir': os.makedirs(c['path'], exist_ok=True)
    elif c['fs'] == 'link': os.symlink(shutil.which(binary) or binary, c['path'])  # the runtime under test
    elif c['fs'] == 'delete': os.remove(c['path'])
    elif c['fs'] == 'append':
        with open(c['path'], 'a', encoding='utf-8') as f: f.write(c['text'])
    else: raise SystemExit(f"unknown fs step: {c}")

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
                    if 'fs' in c:
                        step = resolve(c, results, td, originals); fs_step(step, td, originals, command[0])
                        done = {'outcome': 'completed', 'data': {'fs': step}}
                        results.append(done)
                        out['calls'].append({'tool': 'fs:' + c['fs'], 'args': step, 'expect': 'completed', 'ms': 0.0, 'result': done})
                        continue
                    args = resolve(c.get('args', {}), results, td, originals)
                    t = time.monotonic()
                    res = await s.call_tool(c['tool'], args)
                    ms = round((time.monotonic() - t) * 1000, 1)
                    results.append(res.structured_content)
                    entry = {'tool': c['tool'], 'args': args, 'expect': c.get('expect'), 'ms': ms,
                             'result': res.structured_content if res.structured_content is not None else [x.model_dump(mode='json') for x in res.content]}
                    if c.get('note'): entry['note'] = c['note']
                    if c.get('assert'):
                        entry['asserts'] = []
                        for a in c['assert']:
                            ok, got = check_assert(a, res.structured_content or {}, results)
                            entry['asserts'].append({'assert': a, 'ok': ok, 'got': got})
                    out['calls'].append(entry)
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
