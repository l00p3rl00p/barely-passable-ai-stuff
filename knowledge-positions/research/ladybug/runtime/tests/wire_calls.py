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
  | {"fs": "hash", "path": P} (sha256 over every file under a directory, or of one file: data.sha,
    data.exists, data.files)
  | {"fs": "replace", "path": P} (copy a file over itself: same bytes, new inode)
  | {"fs": "lock", "path": P} / {"fs": "unlock", "path": P} (hold / release an exclusive flock, as
    another owner process would hold a database's .lock file)
  | {"fs": "symlink", "path": P, "target": T} (a symbolic link P -> T, both inside ${TMP}; e.g. an
    original replaced by a link that escapes the source root)
move/delete/append paths must lie inside ${ORIGINALS}; write, mkdir, link, hash, replace, lock and unlock
(a managed database's sources/ folder, a client config folder, a link to the runtime binary under test,
a managed database file) may lie anywhere inside ${TMP}.
A step occupies an index like a call, so ${N:...} stays aligned.

A path segment [key=value] selects the first list element with that key value; ${N:path} may
appear inside it (resolved before lookup), e.g. data.results.[id=${3:data.results.0.id}].location.
{"list": "tools"} records the live tools/list as data.tools {name: {annotations, description}}
{"list": "resources"} records resources/list as data.resources; {"read_resource": URI} records
resources/read as data.contents (an MCP error reply is outcome failed, code mcp_error)
(MCP-02: asserts can read the advertised annotations), also occupying one index.

Human approval prompts (MCP elicitation/create, server -> client): the client declares the
elicitation capability unless the fixture sets "elicitation": false. A call may carry
`elicit`: the scripted human answer {"action": "accept"|"decline"|"cancel", "content": {...}}
or {"error": MESSAGE} (the client answers the prompt with a JSON-RPC error),
optionally with "before": an fs step applied while the prompt is open. The prompt the server
sent (message and requestedSchema) is recorded in the call's "elicitation" (null when none was
sent), and asserts may read it as elicitation.message / elicitation.schema. A prompt that
arrives for a call without `elicit` is answered cancel and recorded.

"owner": "shared-service" in the fixture runs the calls through the HTTP owner instead: the
harness starts COMMAND[0] shared-service PORT and connects over COMMAND[0] shared-proxy PORT.
"""
import asyncio, hashlib, json, os, re, shutil, socket, subprocess, sys, tempfile, time
from pathlib import Path
from mcp import ClientSession, StdioServerParameters
from mcp.client.stdio import stdio_client
import mcp.types as mt
import fcntl
HELD = {}  # path -> open file holding an exclusive flock

REF = re.compile(r"\$\{(TMP|ORIGINALS|(\d+):([^}]+))\}")
WHOLE = re.compile(r"^\$\{(\d+):([^}]+)\}$")
OPS = ['same_ids', 'disjoint', '>=', '<=', '!=', '==', '!~', '~', '>', '<']

def path_get(cur, path):
    """Dotted lookup; a missing key or index yields None (so `== null` asserts absence)."""
    # Segments split on '.', except inside [...] (selector values may contain dots, e.g. file names).
    for k in re.findall(r"\[(?:[^\[\]]|\[[^\]]*\])*\]|[^.]+", path):
        # [key=value] picks the first list element whose key equals value; key may be nested with
        # '/' (e.g. [source/key=notes/a.md]).
        if k.startswith('[') and k.endswith(']') and '=' in k:
            # several conditions joined by '&' must all hold, e.g. [source/key=a.md&location/span=[10,55]]
            conds = [c.split('=', 1) for c in k[1:-1].split('&')]
            def at(x, key):
                for part in key.split('/'): x = x.get(part) if isinstance(x, dict) else None
                return x
            # value compared as text, or as compact JSON (e.g. [location/span=[13,33]])
            match = lambda v, want: str(v) == want or json.dumps(v, separators=(',', ':'), ensure_ascii=False) == want
            cur = next((x for x in cur if isinstance(x, dict) and all(match(at(x, key), want) for key, want in conds)), None) if isinstance(cur, list) else None
            continue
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
    # ${N:path} inside the left path is replaced by that earlier result's value (used in [key=value]).
    left = REF.sub(lambda m: str(path_get(results[int(m.group(2))], m.group(3))) if m.group(2) else m.group(0), left)
    got = len(path_get(result, left[4:-1]) or []) if left.startswith('len(') and left.endswith(')') else path_get(result, left)
    m = WHOLE.match(right)
    parts = right.split('+') if right.startswith('${') and '}+${' in right else None
    if parts:  # ${a:path}+${b:path}+...: the concatenation of earlier lists (pages of one walk)
        want = []
        for p in parts:
            pm = WHOLE.match(p.strip()); want += path_get(results[int(pm.group(1))], pm.group(2)) or []
    else:
        want = path_get(results[int(m.group(1))], m.group(2)) if m else json.loads(right)
    if op == 'same_ids':  # same rows by id in the same order, no duplicates on either side
        ids = lambda xs: [x.get('id') if isinstance(x, dict) else x for x in (xs or [])]
        a, b = ids(got), ids(want)
        return (bool(a) and a == b and len(set(b)) == len(b)), {'left': len(a), 'right': len(b), 'duplicates_right': len(b) - len(set(b))}
    if op == 'disjoint':  # two lists of rows share no `id` (page walk without duplicates)
        ids = lambda xs: {x.get('id') if isinstance(x, dict) else x for x in (xs or [])}
        return (bool(got) and not (ids(got) & ids(want))), {'left': len(got or []), 'right': len(want or []), 'shared': sorted(ids(got) & ids(want))[:5]}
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
    root = td if c['fs'] in ('write', 'mkdir', 'link', 'hash', 'replace', 'lock', 'unlock', 'symlink') else originals
    inside = lambda p: os.path.realpath(p).startswith(os.path.realpath(root) + os.sep)
    paths = [c[k] for k in ('from', 'to', 'path', 'target') if k in c]
    if not all(inside(p) for p in paths): raise SystemExit(f"fs step outside {root}: {c}")
    if c['fs'] in ('write', 'link'): Path(c['path']).parent.mkdir(parents=True, exist_ok=True)
    if c['fs'] == 'move': shutil.move(c['from'], c['to'])
    elif c['fs'] == 'write' and 'hex' in c: Path(c['path']).write_bytes(bytes.fromhex(c['hex']))  # raw bytes (e.g. invalid UTF-8)
    elif c['fs'] == 'write': Path(c['path']).write_text(c['text'], encoding='utf-8')
    elif c['fs'] == 'mkdir': os.makedirs(c['path'], exist_ok=True)
    elif c['fs'] == 'link': os.symlink(shutil.which(binary) or binary, c['path'])  # the runtime under test
    elif c['fs'] == 'delete': os.remove(c['path'])
    elif c['fs'] == 'symlink': os.symlink(c['target'], c['path'])
    elif c['fs'] == 'hash':
        p = Path(c['path']); h = hashlib.sha256()
        files = sorted([p] if p.is_file() else [x for x in p.rglob('*') if x.is_file()])
        for f in files:
            h.update(str(f.relative_to(p.parent if p.is_file() else p)).encode() + b'\0' + f.read_bytes())
        return {'sha': h.hexdigest(), 'exists': p.exists(), 'files': len(files)}
    elif c['fs'] == 'lock':
        f = open(c['path'], 'a'); fcntl.flock(f, fcntl.LOCK_EX | fcntl.LOCK_NB); HELD[c['path']] = f
    elif c['fs'] == 'unlock':
        f = HELD.pop(c['path']); fcntl.flock(f, fcntl.LOCK_UN); f.close()
    elif c['fs'] == 'replace':
        shutil.copy2(c['path'], c['path'] + '.replacing'); os.replace(c['path'] + '.replacing', c['path'])
    elif c['fs'] == 'append':
        with open(c['path'], 'a', encoding='utf-8') as f: f.write(c['text'])
    else: raise SystemExit(f"unknown fs step: {c}")
    return {}

def resolve(v, results, td, originals):
    """Substitute ${...} references in every string of a call's arguments."""
    # {"$concat": [ref, ref, ...]} joins referenced arrays (e.g. every export page into one import bundle).
    if isinstance(v, dict) and list(v) == ['$concat']: return [x for part in v['$concat'] for x in resolve(part, results, td, originals)]
    if isinstance(v, dict): return {k: resolve(x, results, td, originals) for k, x in v.items()}
    if isinstance(v, list): return [resolve(x, results, td, originals) for x in v]
    if not isinstance(v, str): return v
    # A string that is exactly one result reference to an object or array takes that value
    # itself (e.g. export_okf assets fed to import_okf); everything else is substituted as text.
    whole = REF.fullmatch(v)
    if whole and whole.group(1) not in ('TMP', 'ORIGINALS'):
        cur = results[int(whole.group(2))]
        cur = path_get(cur, whole.group(3))  # same lookup as asserts ([key=value] selectors included)
        if isinstance(cur, (dict, list)): return cur
    def one(m):
        if m.group(1) == 'TMP': return td
        if m.group(1) == 'ORIGINALS': return originals
        cur = path_get(results[int(m.group(2))], m.group(3))
        if cur is None: raise KeyError(f"reference {m.group(0)} resolves to nothing")  # fail fast, as before
        return str(cur)
    return REF.sub(one, v)

def free_port():
    s = socket.socket(); s.bind(("127.0.0.1", 0)); p = s.getsockname()[1]; s.close(); return p

async def run(calls, db_copy, command, env_extra, originals_src=None, elicitation=True, owner=None):
    with tempfile.TemporaryDirectory() as td:
        originals = os.path.join(td, 'originals')
        if originals_src: shutil.copytree(originals_src, originals)
        name = Path(db_copy).stem
        db = Path(td) / 'databases' / name / (name + '.lbdb')
        db.parent.mkdir(parents=True)
        shutil.copy2(db_copy, db)  # disposable copy; the given file is never opened for write
        # A fixture's own env may override these defaults (e.g. a larger native buffer pool).
        env = {**os.environ, 'HOME': td, 'JITK_HOME': td, 'JITK_DB': str(db), 'JITK_LADYBUG_BUFFER_MB': '256',
               'JITK_LADYBUG_EXTRACTOR': '/missing-test-extractor', **env_extra}
        out = {'tools': None, 'calls': [], 'client': {'elicitation_capability': elicitation, 'owner': owner or 'stdio'}}
        served = None
        if owner == 'shared-service':
            port = free_port()
            served = subprocess.Popen([command[0], 'shared-service', str(port)], env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
            for _ in range(200):
                try: socket.create_connection(("127.0.0.1", port), 0.2).close(); break
                except OSError: time.sleep(0.1)
            command = [command[0], 'shared-proxy', str(port)]
        # The scripted human: answers the server's approval prompt for the current call.
        current = {'elicit': None, 'seen': None, 'step': None}
        async def human(ctx, params):
            current['seen'] = {'message': params.message, 'schema': params.requested_schema}
            ans = current['elicit']
            if ans is None:
                current['seen']['unexpected'] = True
                return mt.ElicitResult(action='cancel')
            if ans.get('before'):
                fs_step(current['step'](ans['before']), td, originals, command[0])
            if 'error' in ans: return mt.ErrorData(code=-32603, message=ans['error'])
            return mt.ElicitResult(action=ans['action'], content=ans.get('content'))
        opts = {'elicitation_callback': human} if elicitation else {}
        try:
          async with stdio_client(StdioServerParameters(command=command[0], args=command[1:], env=env)) as (r, w):
            async with ClientSession(r, w, **opts) as s:
                init = await s.initialize()
                out['client']['protocol_version'] = init.protocol_version
                out['tools'] = sorted(t.name for t in (await s.list_tools()).tools)
                results = []
                for c in calls:
                    if c.get('list') in ('tools', 'resources') or 'read_resource' in c:
                        # SDK calls outside tools/call: tools/list, resources/list, resources/read.
                        if c.get('list') == 'tools':
                            listed = (await s.list_tools()).tools
                            done = {'outcome': 'completed', 'data': {'tools': {t.name: {'annotations': t.annotations.model_dump(mode='json') if t.annotations else None,
                                                                                        'description': t.description} for t in listed}}}
                        elif c.get('list') == 'resources':
                            done = {'outcome': 'completed', 'data': {'resources': [r.model_dump(mode='json') for r in (await s.list_resources()).resources]}}
                        else:
                            try:
                                got = await s.read_resource(c['read_resource'])
                                done = {'outcome': 'completed', 'data': {'contents': [x.model_dump(mode='json') for x in got.contents]}}
                            except Exception as e:  # an MCP error reply (e.g. unknown URI) is the evidence
                                done = {'outcome': 'failed', 'errors': [{'code': 'mcp_error', 'message': str(e)}], 'data': {}}
                        results.append(done)
                        kind = 'list:' + c['list'] if 'list' in c else 'read:resource'
                        entry = {'tool': kind, 'args': {'uri': c['read_resource']} if 'read_resource' in c else {}, 'expect': c.get('expect', 'completed'), 'ms': 0.0, 'result': done}
                        if c.get('note'): entry['note'] = c['note']
                        if c.get('assert'):
                            entry['asserts'] = [dict(zip(('ok', 'got'), check_assert(x, done, results)), assert_=x) for x in c['assert']]
                            for e in entry['asserts']: e['assert'] = e.pop('assert_')
                        out['calls'].append(entry)
                        continue
                    if 'fs' in c:
                        step = resolve({k: v for k, v in c.items() if k not in ('assert', 'note')}, results, td, originals)
                        got = fs_step(step, td, originals, command[0])
                        done = {'outcome': 'completed', 'data': dict({'fs': step}, **(got or {}))}
                        results.append(done)
                        entry = {'tool': 'fs:' + c['fs'], 'args': step, 'expect': 'completed', 'ms': 0.0, 'result': done}
                        if c.get('note'): entry['note'] = c['note']
                        if c.get('assert'):  # e.g. an originals hash equal to an earlier one
                            entry['asserts'] = [dict(zip(('ok', 'got'), check_assert(x, done, results)), assert_=x) for x in c['assert']]
                            for e in entry['asserts']: e['assert'] = e.pop('assert_')
                        out['calls'].append(entry)
                        continue
                    try:
                        args = resolve(c.get('args', {}), results, td, originals)
                    except KeyError as e:  # an unresolved reference is a recorded failure, not a crash
                        done = {'outcome': 'harness_error', 'errors': [{'code': 'unresolved_reference', 'message': str(e)}], 'data': {}}
                        results.append(done)
                        out['calls'].append({'tool': c['tool'], 'args': c.get('args', {}), 'expect': c.get('expect'), 'ms': 0.0, 'result': done})
                        continue
                    current.update(elicit=c.get('elicit'), seen=None, step=lambda st: resolve(st, results, td, originals))
                    t = time.monotonic()
                    res = await s.call_tool(c['tool'], args)
                    ms = round((time.monotonic() - t) * 1000, 1)
                    results.append(res.structured_content)
                    # wire_bytes: the tool result's text content as returned on the wire (MCP-13 "returned bytes").
                    entry = {'tool': c['tool'], 'args': args, 'expect': c.get('expect'), 'ms': ms,
                             'wire_bytes': sum(len(x.text.encode()) for x in res.content if getattr(x, 'text', None) is not None),
                             'result': res.structured_content if res.structured_content is not None else [x.model_dump(mode='json') for x in res.content]}
                    if c.get('note'): entry['note'] = c['note']
                    if c.get('elicit') or current['seen']: entry['elicit'] = c.get('elicit'); entry['elicitation'] = current['seen']
                    if c.get('assert'):
                        entry['asserts'] = []
                        seen = dict(res.structured_content or {}, elicitation=current['seen'])
                        for a in c['assert']:
                            ok, got = check_assert(a, seen, results)
                            entry['asserts'].append({'assert': a, 'ok': ok, 'got': got})
                    out['calls'].append(entry)
        finally:
            if served: served.terminate(); served.wait(timeout=30)
        return out

if __name__ == '__main__':
    calls_path, db_copy, out_path, sep, *command = sys.argv[1:]
    assert sep == '--' and command
    calls = json.loads(Path(calls_path).read_text())
    src = str(Path(calls_path).parent / calls['originals']) if calls.get('originals') else None
    result = asyncio.run(run(calls['calls'], db_copy, command, calls.get('env', {}), src,
                             calls.get('elicitation', True), calls.get('owner')))
    Path(out_path).write_text(json.dumps(result, indent=1, ensure_ascii=False, sort_keys=True))
    for c in result['calls']:
        r = c['result']; o = r.get('outcome') if isinstance(r, dict) else 'content'
        print(f"{c['tool']:32} {o:12} {c['ms']:>9}ms", flush=True)
