"""Raw JSON-RPC probe of the Rust owner over stdio (jitk-ladybug mcp): one line per message, every
request and reply recorded. usage: probe.py HOME BIN OUT.json
The raw session is conformance/runner/mcp_stdio.py raw_session."""
import json, os, sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parents[4] / 'conformance' / 'runner'))
from mcp_stdio import raw_session  # noqa: E402  (the raw JSON-RPC session lives in the shared runner)
home, binary, out = sys.argv[1:4]
env = dict(os.environ, HOME=home, JITK_HOME=home, JITK_DB=os.path.join(home, 'databases/anchor/anchor.lbdb'), JITK_MCP_WORKSPACE='1')
def session(version, steps):
    return raw_session(binary, ['mcp'], env, version, steps)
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
