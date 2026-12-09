"""Raw JSON-RPC probe of the Rust owner over stdio (jitk-ladybug mcp): one line per message, every
request and reply recorded. usage: probe.py HOME BIN OUT.json"""
import json, os, select, subprocess, sys, time
home, binary, out = sys.argv[1:4]
env = dict(os.environ, HOME=home, JITK_HOME=home, JITK_DB=os.path.join(home, 'databases/anchor/anchor.lbdb'), JITK_MCP_WORKSPACE='1')
def session(version, steps):
    p = subprocess.Popen([binary, 'mcp'], env=env, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True, bufsize=1)
    log = []
    def send(raw, expect_reply=True):
        p.stdin.write(raw + '\n'); p.stdin.flush()
        reply = None
        if expect_reply:  # wait at most 5 s for one reply line; no reply is recorded as null
            r, _, _ = select.select([p.stdout], [], [], 5)
            reply = p.stdout.readline().strip() if r else None
        log.append({'sent': raw[:400], 'reply': json.loads(reply) if reply else None, 'waited_for_reply': expect_reply})
        return log[-1]['reply']
    send(json.dumps({'jsonrpc': '2.0', 'id': 0, 'method': 'initialize', 'params': {'protocolVersion': version, 'capabilities': {}, 'clientInfo': {'name': 'probe', 'version': '1'}}}))
    send(json.dumps({'jsonrpc': '2.0', 'method': 'notifications/initialized'}), False)
    for i, (m, params, reply) in enumerate(steps, 1):
        msg = m if isinstance(m, str) and m.startswith('RAW:') else None
        if msg: send(msg[4:], reply)
        else:
            d = {'jsonrpc': '2.0', 'method': m}
            if reply: d['id'] = i
            if params is not None: d['params'] = params
            send(json.dumps(d), reply)
    p.stdin.close()
    try: p.wait(timeout=15)
    except subprocess.TimeoutExpired: p.kill()
    return log
steps = [('ping', None, True), ('tools/list', {}, True), ('resources/list', {}, True), ('prompts/list', {}, True),
         ('completion/complete', {'ref': {'type': 'ref/prompt', 'name': 'x'}, 'argument': {'name': 'a', 'value': 'b'}}, True),
         ('logging/setLevel', {'level': 'info'}, True), ('no/such/method', {}, True), ('RAW:{not json', None, True),
         ('tools/call', {'name': 'no_such_tool_ladybug', 'arguments': {}}, True),
         ('notifications/cancelled', {'requestId': 999, 'reason': 'probe'}, False), ('ping', None, True)]
res = {'binary': binary, 'sessions': {}}
for v in ['2025-11-25', '2025-06-18', '2024-11-05', '2026-07-28', '1999-01-01']:
    res['sessions'][v] = session(v, steps if v == '2025-11-25' else [('ping', None, True)])
json.dump(res, open(out, 'w'), indent=1)
for v, log in res['sessions'].items():
    r = log[0]['reply']; print(v, '->', (r.get('result') or {}).get('protocolVersion'), (r.get('error') or ''))
for e in res['sessions']['2025-11-25'][2:]:
    r = e['reply']; print(e['sent'][:60], '=>', None if r is None else (r.get('error') or {k: (v if k != 'tools' else len(v)) for k, v in (r.get('result') or {}).items()}))
