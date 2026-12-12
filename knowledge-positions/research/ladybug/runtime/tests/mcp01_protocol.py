"""MCP-01 protocol sections as a stamped check (conformance-runs/mcp01-protocol-probe.json made
repeatable, with asserts). Raw JSON-RPC over stdio through the shared runner's raw_session (the
same session probe.py used), one disposable home per run.
usage: mcp01_protocol.py BIN DB_COPY OUT.json      (python with the `mcp` package: mcp_stdio imports it)
Exit 1 if any assert fails; every request, reply and assert is written to OUT.json."""
import json, os, shutil, sys, tempfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[4] / 'conformance' / 'runner'))
from mcp_stdio import raw_session  # noqa: E402  (shared raw JSON-RPC session)

binary, db, out = sys.argv[1:4]
home = tempfile.mkdtemp(prefix='mcp01-')
os.makedirs(os.path.join(home, 'databases', 'anchor'))
shutil.copy2(db, os.path.join(home, 'databases', 'anchor', 'anchor.lbdb'))
env = dict(os.environ, HOME=home, JITK_HOME=home, JITK_DB=os.path.join(home, 'databases/anchor/anchor.lbdb'), JITK_MCP_WORKSPACE='1')

# The probe.py step list, plus resources/read (defect 3: resources are now served).
steps = [('ping', None, True), ('tools/list', {}, True), ('resources/list', {}, True), ('prompts/list', {}, True),
         ('completion/complete', {'ref': {'type': 'ref/prompt', 'name': 'x'}, 'argument': {'name': 'a', 'value': 'b'}}, True),
         ('logging/setLevel', {'level': 'info'}, True), ('no/such/method', {}, True), ('RAW:{not json', None, True),
         ('tools/call', {'name': 'no_such_tool_ladybug', 'arguments': {}}, True),
         ('notifications/cancelled', {'requestId': 999, 'reason': 'probe'}, False), ('ping', None, True),
         ('resources/read', {'uri': 'jitk://skills/jitk-ladybug/SKILL.md'}, True),
         ('resources/read', {'uri': 'jitk://skills/none/SKILL.md'}, True)]
res = {'binary': binary, 'sessions': {}, 'checks': []}
try:
    for v in ['2025-11-25', '2025-06-18', '2024-11-05', '2026-07-28', '1999-01-01']:
        res['sessions'][v] = raw_session(binary, ['mcp'], env, v, steps if v == '2025-11-25' else [('ping', None, True)])
finally:
    shutil.rmtree(home, ignore_errors=True)


def check(name, ok, got=None):
    res['checks'].append({'check': name, 'ok': bool(ok), 'got': got})
    print('PASS' if ok else 'FAIL', name)


S = res['sessions']['2025-11-25']
# Step i of `steps` is S[i + 2] (S[0] initialize, S[1] notifications/initialized); request ids are i + 1.
step = lambda i: S[i + 1]
reply = lambda i: step(i)['reply'] or {}
init = lambda v: ((res['sessions'][v][0]['reply'] or {}).get('result') or {})
# Version negotiation: known revisions echoed; initialize with 2026-07-28 (a revision without
# initialize) or an unknown one is answered with the server's latest initialize revision.
for v in ['2025-11-25', '2025-06-18', '2024-11-05']:
    check(f'initialize {v} echoed', init(v).get('protocolVersion') == v, init(v).get('protocolVersion'))
for v in ['2026-07-28', '1999-01-01']:
    check(f'initialize {v} answered with 2025-11-25', init(v).get('protocolVersion') == '2025-11-25', init(v).get('protocolVersion'))
caps = init('2025-11-25').get('capabilities') or {}
check('capabilities declare tools and resources, no prompts', 'tools' in caps and 'resources' in caps and 'prompts' not in caps, caps)
check('ping answers {}', (reply(1).get('result')) == {}, reply(1))
tools = (reply(2).get('result') or {}).get('tools') or []
check('tools/list: 31 tools, all with outputSchema', len(tools) == 31 and all('outputSchema' in t for t in tools), len(tools))
delete = [t for t in tools if t['name'] == 'native_delete_database_ladybug']
check('delete annotated destructiveHint', bool(delete) and (delete[0].get('annotations') or {}).get('destructiveHint') is True, delete[0].get('annotations') if delete else None)
listed = [r['uri'] for r in (reply(3).get('result') or {}).get('resources') or []]
check('resources/list serves the jitk://skills files', len(listed) == 7 and 'jitk://skills/jitk-ladybug/SKILL.md' in listed, listed)
for i, m in [(4, 'prompts/list'), (5, 'completion/complete'), (6, 'logging/setLevel'), (7, 'no/such/method')]:
    check(f'{m}: -32601', (reply(i).get('error') or {}).get('code') == -32601, reply(i).get('error'))
# Malformed JSON on stdio: rmcp skips the line by design (rust-sdk #938); recorded, not fixed.
check('malformed JSON line: no reply (rmcp stdio skips it), session continues', step(8)['reply'] is None and reply(11).get('result') == {}, step(8)['reply'])
tc = reply(9).get('result') or {}
check('unknown tool: isError + unsupported_operation', tc.get('isError') is True and ((tc.get('structuredContent') or {}).get('errors') or [{}])[0].get('code') == 'unsupported_operation')
check('notifications/cancelled for an unknown id: no reply', step(10)['reply'] is None)
rd = (reply(12).get('result') or {}).get('contents') or [{}]
check('resources/read returns the skill text', rd[0].get('uri') == 'jitk://skills/jitk-ladybug/SKILL.md' and len(rd[0].get('text') or '') > 1000, {k: v for k, v in rd[0].items() if k != 'text'})
check('resources/read of an unknown URI is an error', bool(reply(13).get('error')), reply(13).get('error'))
for e in S:  # keep the evidence small: tool schemas and skill text are summarised
    r = (e['reply'] or {}).get('result') or {}
    if 'tools' in r: r['tools'] = {'count': len(r['tools'])}
    for c in r.get('contents') or []:
        if 'text' in c: c['text'] = {'chars': len(c['text'])}
json.dump(res, open(out, 'w'), indent=1)
sys.exit(0 if all(c['ok'] for c in res['checks']) else 1)
