"""Target-independent MCP stdio transport for the shared conformance runner.

Two clients, both taken from the Ladybug runtime's recorded-run tools (runtime/conformance-runs):
- Session: the official Python MCP client (package `mcp`), from drive.py. Calls one tool at a time
  and returns its structured result with timing, so a runner can choose the next call from the
  last reply.
- raw_session: newline-delimited JSON-RPC with no SDK, from probe.py. Used for protocol checks
  the SDK would hide (bad JSON, unknown methods, version negotiation).
Nothing here knows a destination; the target adapter supplies the command, args and env.
"""
import json, select, subprocess, time
from contextlib import asynccontextmanager

from mcp import ClientSession, StdioServerParameters
from mcp.client.stdio import stdio_client


class Session:
    """One live MCP session over stdio; call() records each call the same way drive.py did."""

    def __init__(self, session, protocol):
        self.s, self.protocol, self.log = session, protocol, []

    async def call(self, tool, args=None, why=None):
        t = time.monotonic()
        res = await self.s.call_tool(tool, args or {})
        ms = round((time.monotonic() - t) * 1000, 1)
        sc = res.structured_content
        rec = {'tool': tool, 'args': args or {}, 'why': why, 'ms': ms, 'reply_bytes': len(json.dumps(sc)),
               'protocol': self.protocol, 'result': sc}
        self.log.append(rec)
        return sc or {}


@asynccontextmanager
async def open_session(command, args, env):
    """Start the target's MCP entry point and yield a Session after initialize."""
    async with stdio_client(StdioServerParameters(command=command, args=args, env=env)) as (r, w):
        async with ClientSession(r, w) as s:
            init = await s.initialize()
            yield Session(s, init.protocol_version)


def raw_session(command, args, env, version, steps, wait_s=5):
    """probe.py's raw JSON-RPC session. steps: (method | 'RAW:<line>', params, expect_reply).
    A reply not seen within wait_s is recorded as null rather than waited for forever."""
    p = subprocess.Popen([command, *args], env=env, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                         stderr=subprocess.DEVNULL, text=True, bufsize=1)
    log = []

    def send(raw, expect_reply=True):
        p.stdin.write(raw + '\n'); p.stdin.flush()
        reply = None
        if expect_reply:
            r, _, _ = select.select([p.stdout], [], [], wait_s)
            reply = p.stdout.readline().strip() if r else None
        log.append({'sent': raw[:400], 'reply': json.loads(reply) if reply else None, 'waited_for_reply': expect_reply})
        return log[-1]['reply']

    send(json.dumps({'jsonrpc': '2.0', 'id': 0, 'method': 'initialize', 'params': {
        'protocolVersion': version, 'capabilities': {}, 'clientInfo': {'name': 'conformance-probe', 'version': '1'}}}))
    send(json.dumps({'jsonrpc': '2.0', 'method': 'notifications/initialized'}), False)
    for i, (m, params, reply) in enumerate(steps, 1):
        if m.startswith('RAW:'):
            send(m[4:], reply)
            continue
        d = {'jsonrpc': '2.0', 'method': m}
        if reply: d['id'] = i
        if params is not None: d['params'] = params
        send(json.dumps(d), reply)
    p.stdin.close()
    try: p.wait(timeout=15)
    except subprocess.TimeoutExpired: p.kill()
    return log
