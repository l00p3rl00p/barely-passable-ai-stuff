"""Drive the Rust MCP over real stdio (jitk-ladybug mcp) against a disposable JITK_HOME.
usage: drive.py HOME BIN LOG.jsonl CALLS.json   (calls: [{"tool":..,"args":..,"why":..}])
Each call and its full reply is appended to LOG.jsonl with elapsed ms and reply bytes.
The MCP session itself lives in the shared runner (conformance/runner/mcp_stdio.py)."""
import asyncio, json, os, sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parents[4] / 'conformance' / 'runner'))
from mcp_stdio import open_session  # noqa: E402
home, binary, log, calls = sys.argv[1], sys.argv[2], sys.argv[3], json.load(open(sys.argv[4]))
env = dict(os.environ, HOME=home, JITK_HOME=home, JITK_DB=os.path.join(home, 'databases/anchor/anchor.lbdb'),
           JITK_MCP_WORKSPACE='1', JITK_LADYBUG_BUFFER_MB=os.environ.get('CR_BUFFER_MB', '256'))
async def main():
    async with open_session(binary, ['mcp'], env) as s:
        with open(log, 'a') as out:
            for c in calls:
                sc = await s.call(c['tool'], c.get('args', {}), c.get('why')); rec = s.log[-1]
                out.write(json.dumps(rec, ensure_ascii=False) + '\n')
                e = (sc.get('errors') or [{}])[0].get('code', '') if sc else ''
                print(f"{c['tool']:30} {sc.get('outcome') if sc else '?'} {e} {rec['ms']}ms {rec['reply_bytes']}B")
asyncio.run(main())
