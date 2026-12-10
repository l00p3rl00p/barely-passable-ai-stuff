"""Delete approval on MCP protocol 2026-07-28 (SEP-2322 multi round-trip), over raw stdio JSON-RPC.

usage: mrtr_delete.py BINARY DB_COPY OUT.json

The 2026-07-28 revision has no initialize handshake: every request carries its protocol version
and client capabilities in _meta, and the server may not send requests to the client. Approval
therefore travels as an input_required result (an elicitation form plus an opaque requestState)
and comes back with the client's retry (inputResponses plus the echoed requestState).
This script plays the client host: it shows nothing to a human; it answers the form the way a
human would, so the server's checks can be exercised. Each step records the request, the reply
and what it must show. Exit 1 if any expectation fails.
"""
import json, os, shutil, subprocess, sys, tempfile, time, select

binary, db_copy, out_path = sys.argv[1:4]
V = '2026-07-28'
FORM = {'elicitation': {'form': {}}}

home = tempfile.mkdtemp(prefix='mrtr-')
anchor = os.path.join(home, 'databases', 'anchor', os.path.basename(db_copy))
os.makedirs(os.path.dirname(anchor)); shutil.copy2(db_copy, anchor)
env = dict(os.environ, HOME=home, JITK_HOME=home, JITK_DB=anchor, JITK_MCP_WORKSPACE='1')
p = subprocess.Popen([binary, 'mcp'], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, env=env)
steps, seq = [], [0]


def rpc(method, params, caps=FORM, version=V):
    """One request with 2026-07-28 per-request _meta; returns the reply object."""
    seq[0] += 1
    params = dict(params, _meta={'io.modelcontextprotocol/protocolVersion': version,
                                 'io.modelcontextprotocol/clientCapabilities': caps,
                                 'io.modelcontextprotocol/clientInfo': {'name': 'mrtr-probe', 'version': '1'}})
    msg = {'jsonrpc': '2.0', 'id': seq[0], 'method': method, 'params': params}
    p.stdin.write((json.dumps(msg) + '\n').encode()); p.stdin.flush()
    end = time.time() + 60
    while time.time() < end:
        r, _, _ = select.select([p.stdout], [], [], end - time.time())
        if not r: break
        line = p.stdout.readline()
        if not line: break
        reply = json.loads(line)
        if reply.get('id') == seq[0]: return msg, reply
    return msg, {'error': 'no reply'}


def call(args, caps=FORM, responses=None, state=None):
    params = {'name': 'native_delete_database_ladybug', 'arguments': args}
    if responses is not None: params['inputResponses'] = responses
    if state is not None: params['requestState'] = state
    return rpc('tools/call', params, caps)


def env_of(reply):
    return ((reply.get('result') or {}).get('structuredContent')) or {}


def step(name, msg, reply, ok, note):
    steps.append({'step': name, 'request': msg, 'reply': reply, 'ok': bool(ok), 'note': note})


def answer(choice, typed=None, action='accept'):
    content = {'choice': choice}
    if typed is not None: content['confirm_name'] = typed
    return {'delete_approval': {'action': action, 'content': content} if action == 'accept' else {'action': action}}


def names():
    _, r = rpc('tools/call', {'name': 'native_list_databases_ladybug', 'arguments': {}})
    return [d.get('name') for d in ((env_of(r).get('data') or {}).get('receipt') or {}).get('databases', [])]


try:
    m, r = rpc('tools/list', {})
    step('tools/list without initialize', m, {'tools': len((r.get('result') or {}).get('tools', []))},
         len((r.get('result') or {}).get('tools', [])) > 0, '2026-07-28: no handshake; per-request _meta only')
    for n in ('kp-mrtr-a', 'kp-mrtr-b'):
        m, r = rpc('tools/call', {'name': 'native_create_database_ladybug', 'arguments': {'name': n, 'confirm': True}})
        step(f'create {n}', m, r, env_of(r).get('outcome') == 'completed', 'disposable database to delete')

    # 1. First call: input_required with the form and a sealed state; nothing deleted.
    m, r = call({'name': 'kp-mrtr-a'})
    res = r.get('result') or {}
    ask = (res.get('inputRequests') or {}).get('delete_approval') or {}
    st1 = res.get('requestState')
    step('first call asks through the client', m, r,
         res.get('resultType') == 'input_required' and ask.get('method') == 'elicitation/create'
         and ask.get('params', {}).get('mode') == 'form' and isinstance(st1, str) and 'kp-mrtr-a' in names(),
         'input_required; the approval form is an elicitation request for the client to show; the database still exists')

    # 2. Decline: refused, kept.
    m, r = call({'name': 'kp-mrtr-a'}, responses=answer(None, action='decline'), state=st1)
    e = env_of(r)
    step('decline is refused', m, r, e.get('outcome') == 'blocked' and (e.get('errors') or [{}])[0].get('code') == 'approval_declined'
         and 'kp-mrtr-a' in names(), 'nothing deleted')

    # 3. Replaying the redeemed state with an accept: refused (single use).
    m, r = call({'name': 'kp-mrtr-a'}, responses=answer('delete', 'kp-mrtr-a'), state=st1)
    e = env_of(r)
    step('redeemed state cannot be replayed', m, r, e.get('outcome') == 'blocked' and (e.get('errors') or [{}])[0].get('code') == 'approval_unavailable'
         and 'kp-mrtr-a' in names(), 'the nonce was consumed by the decline')

    # 4. Accept without any state (an agent cannot approve by sending an answer alone).
    m, r = call({'name': 'kp-mrtr-a'}, responses=answer('delete', 'kp-mrtr-a'))
    e = env_of(r)
    step('answer without requestState is refused', m, r, e.get('outcome') == 'blocked' and 'kp-mrtr-a' in names(), 'nothing deleted')

    # 5. Tampered state: refused.
    _, r = call({'name': 'kp-mrtr-a'}); st = (r.get('result') or {}).get('requestState') or ''
    bad = st[:-2] + ('AA' if not st.endswith('AA') else 'BB')
    m, r = call({'name': 'kp-mrtr-a'}, responses=answer('delete', 'kp-mrtr-a'), state=bad)
    e = env_of(r)
    step('tampered state is refused', m, r, e.get('outcome') == 'blocked' and 'kp-mrtr-a' in names(), 'signature check fails; nothing deleted')

    # 6. State issued for database a used for database b: refused (bound to name and arguments).
    _, r = call({'name': 'kp-mrtr-a'}); st_a = (r.get('result') or {}).get('requestState')
    m, r = call({'name': 'kp-mrtr-b'}, responses=answer('delete', 'kp-mrtr-b'), state=st_a)
    e = env_of(r)
    step('state is bound to the database and arguments', m, r, e.get('outcome') == 'blocked' and 'kp-mrtr-b' in names(), 'nothing deleted')

    # 7. Wrong typed name: refused.
    _, r = call({'name': 'kp-mrtr-a'}); st = (r.get('result') or {}).get('requestState')
    m, r = call({'name': 'kp-mrtr-a'}, responses=answer('delete', 'kp-mrtr-x'), state=st)
    e = env_of(r)
    step('typed name must match', m, r, (e.get('errors') or [{}])[0].get('code') == 'approval_declined' and 'kp-mrtr-a' in names(), 'nothing deleted')

    # 8. Client without form elicitation: refused before any prompt.
    m, r = call({'name': 'kp-mrtr-a'}, caps={})
    e = env_of(r)
    step('no elicitation capability: approval_unavailable', m, r, (e.get('errors') or [{}])[0].get('code') == 'approval_unavailable'
         and 'kp-mrtr-a' in names(), 'fails closed')

    # 8b. Watchdog #32: prompt, then the database file is replaced (new inode), then accept.
    # The approval was for the file shown at the prompt; the replacement must not be deleted.
    import glob
    files = [f for f in glob.glob(os.path.join(home, 'databases', '**', 'kp-mrtr-a*'), recursive=True) if os.path.isfile(f) and f.endswith('.lbdb')]
    _, r = call({'name': 'kp-mrtr-a'}); st = (r.get('result') or {}).get('requestState')
    before = [(os.stat(f).st_ino, os.path.getsize(f)) for f in files]
    for f in files: shutil.copy2(f, f + '.replacing'); os.replace(f + '.replacing', f)
    after = [(os.stat(f).st_ino, os.path.getsize(f)) for f in files]
    m, r = call({'name': 'kp-mrtr-a'}, responses=answer('delete', 'kp-mrtr-a'), state=st)
    e = env_of(r)
    step('file replaced between prompt and answer: refused', m, dict(r, replaced=files, inode_size_before=before, inode_size_after=after),
         len(files) == 1 and before[0][0] != after[0][0] and e.get('outcome') == 'blocked' and (e.get('data') or {}).get('deleted') is False
         and all(os.path.isfile(f) for f in files) and 'kp-mrtr-a' in names(),
         'executed against the round-1 plan: the on-disk file is not the approved one; nothing removed, still listed')

    # 9. Accept with the matching name and a fresh state: deleted.
    _, r = call({'name': 'kp-mrtr-a'}); st = (r.get('result') or {}).get('requestState')
    m, r = call({'name': 'kp-mrtr-a'}, responses=answer('delete', 'kp-mrtr-a'), state=st)
    e = env_of(r)
    step('accepted approval deletes', m, r, e.get('outcome') == 'completed' and 'kp-mrtr-a' not in names() and 'kp-mrtr-b' in names(),
         'the approved database only')
finally:
    p.stdin.close()
    try: p.wait(15)
    except subprocess.TimeoutExpired: p.kill()

# Gateway path (Agent Gateway: shared-proxy on stdio -> shared-service owner over HTTP) with a
# 2026-07-28 client: the proxy adds MCP-Protocol-Version and the SEP-2243 headers per request.
# Delete there stays refused (the owner reached over HTTP never asks for approval).
import socket
sk = socket.socket(); sk.bind(('127.0.0.1', 0)); port = sk.getsockname()[1]; sk.close()
owner = subprocess.Popen([binary, 'shared-service', str(port)], env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
try:
    time.sleep(3)
    p = subprocess.Popen([binary, 'shared-proxy', str(port)], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, env=env)
    m, r = rpc('tools/list', {})
    step('gateway: tools/list on 2026-07-28', m, {'tools': len((r.get('result') or {}).get('tools', [])), 'error': r.get('error')},
         len((r.get('result') or {}).get('tools', [])) > 0, 'before: HTTP 400 from the owner (no SEP-2243 headers)')
    m, r = rpc('tools/call', {'name': 'native_list_databases_ladybug', 'arguments': {}})
    step('gateway: tools/call on 2026-07-28', m, r, env_of(r).get('outcome') == 'completed', 'Mcp-Method and Mcp-Name sent by the proxy')
    m, r = call({'name': 'kp-mrtr-b'})
    e = env_of(r)
    step('gateway: delete stays refused', m, r, (e.get('errors') or [{}])[0].get('code') == 'approval_unavailable' and 'kp-mrtr-b' in names(),
         'the HTTP owner never asks; nothing deleted')
    p.stdin.close(); p.wait(15)
finally:
    owner.terminate()
    try: owner.wait(20)
    except subprocess.TimeoutExpired: owner.kill()
    shutil.rmtree(home, ignore_errors=True)

def redact(o):
    """requestState is signed, not secret, but token-shaped: evidence keeps only its length."""
    if isinstance(o, dict): return {k: (f'<sealed requestState, {len(v)} chars>' if k == 'requestState' and isinstance(v, str) else redact(v)) for k, v in o.items()}
    if isinstance(o, list): return [redact(x) for x in o]
    return o


steps = redact(steps)
def scrub(o):
    """Drop database_binding everywhere, including inside tool-result text (JSON in a string),
    which evidence.sh's stamp cannot reach: it is a secret-shaped digest."""
    if isinstance(o, dict): return {k: scrub(v) for k, v in o.items() if k != 'database_binding'}
    if isinstance(o, list): return [scrub(x) for x in o]
    if isinstance(o, str) and o.startswith('{') and 'database_binding' in o:
        try: return json.dumps(scrub(json.loads(o)), ensure_ascii=False)
        except ValueError: return o
    return o


json.dump({'protocol': V, 'steps': scrub(steps), 'ok': all(s['ok'] for s in steps)}, open(out_path, 'w'), indent=1)
for s in steps: print(('PASS ' if s['ok'] else 'FAIL ') + s['step'])
sys.exit(0 if all(s['ok'] for s in steps) else 1)
