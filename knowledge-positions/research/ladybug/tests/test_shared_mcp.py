"""Actual shared native owner and two independent stdio clients."""
import asyncio
import os
from pathlib import Path
import shutil
import sys
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import socket
import subprocess
import tempfile
import httpx2 as httpx
from mcp import ClientSession, StdioServerParameters
from mcp.client.stdio import stdio_client


async def main():
    binary = shutil.which('jitk-ladybug')
    assert binary
    with tempfile.TemporaryDirectory() as d:
        env = dict(os.environ, JITK_HOME=d, JITK_DB='jitk-research')
        db = Path(d) / 'databases/jitk-research/jitk-research.lbdb'
        db.parent.mkdir(parents=True)
        root = Path(d)/'original-source-root'
        root.mkdir()
        from jitk_ladybug import Kit
        k=Kit(db,root,'original-owner'); k.close()
        with socket.socket() as sock:
            sock.bind(('127.0.0.1', 0))
            port = sock.getsockname()[1]
        service = subprocess.Popen([binary, 'shared-service', str(port)], env=env, stderr=subprocess.PIPE, text=True)
        try:
            async with httpx.AsyncClient(trust_env=False) as http:
                for _ in range(100):
                    try:
                        response = await http.post(f'http://127.0.0.1:{port}/mcp')
                        assert response.status_code == 401
                        wrong = await http.post(f'http://127.0.0.1:{port}/mcp', headers={'Authorization':'Bearer wrong'})
                        assert wrong.status_code == 401
                        break
                    except httpx.ConnectError:
                        assert service.poll() is None
                        await asyncio.sleep(.1)
                else:
                    raise AssertionError('Shared MCP never ready')
            assert (Path(str(db)+'.mcp-token').stat().st_mode & 0o777) == 0o600
            from shared_service import check_shared
            await asyncio.to_thread(check_shared, db, port)
            # Even a copied valid token must not permit wrong database routing.
            other = Path(d) / 'other' / db.name
            other.parent.mkdir()
            other.write_bytes(b'not opened by a proxy')
            other_token = Path(str(other)+'.mcp-token')
            other_token.write_bytes(Path(str(db)+'.mcp-token').read_bytes())
            other_token.chmod(0o600)
            try:
                await asyncio.to_thread(check_shared, other, port)
            except ValueError:
                pass
            else:
                raise AssertionError('wrong database binding accepted')
            rejected = subprocess.run([binary,'shared-proxy',str(port)], env=dict(env,JITK_DB=str(other)), capture_output=True, text=True)
            assert rejected.returncode != 0 and 'not ready' in rejected.stderr
            assert other.read_bytes()==b'not opened by a proxy'

            # The actual direct CLI must not open a second native owner.
            blocked = subprocess.run([binary,'status'], env=env, capture_output=True, text=True)
            assert 'database_busy' in blocked.stdout, blocked
            async def query(s):
                init = await s.initialize()
                assert init.server_info.version == __import__('json').loads((Path(__file__).resolve().parents[1]/'implementation.json').read_text())['implementation_version']
                tools = {x.name for x in (await s.list_tools()).tools}
                assert 'native_skill_ladybug' in tools and 'scan_ladybug' not in tools
                assert 'create_database_ladybug' not in tools
                assert 'guide_ladybug' in tools
                guide = (await s.call_tool('guide_ladybug', {'intent':'reset'})).structured_content
                options = guide['data']['guidance']['choices']
                assert len(options)==4 and all(x['arguments']['confirm'] is False for x in options)
                assert all(x['availability']['availability']=='blocked' for x in options)
                assert guide['data']['database']==db.name
                discovery = (await s.call_tool('guide_ladybug', {'intent':'find','target':'missing'})).structured_content['data']['guidance']
                assert discovery['available_sources']==[] and 'local_database_discovery' in discovery
                assert (db.parent/(db.stem+'-sources.jsonl')).is_file()
                cap = (await s.call_tool('capabilities_ladybug', {})).structured_content
                assert cap['data']['identity']['database'] == db.name
                projects = (await s.call_tool('list_projects_ladybug', {})).structured_content
                project = projects['data']['projects'][0]['project']
                assert project == 'original-owner'
                assert projects['data']['database'] == db.name
                args={'scope':{'project':project}, 'query':'a missing topic', 'method':'ranked'}
                for _ in range(100):
                    result = await s.call_tool('search_ladybug', args)
                    envelope=result.structured_content
                    if envelope['outcome']=='completed': break
                    assert envelope['outcome']=='running',envelope
                    args['options']={'cursor':envelope['data']['pagination']['next_cursor']}
                    await asyncio.sleep(.05)
                else: raise AssertionError('ranked search did not complete')
                assert (await s.list_resources()).resources
                return project
            config = StdioServerParameters(command=binary, args=['shared-proxy',str(port)], env=env)
            async with stdio_client(config) as (r1,w1), stdio_client(config) as (r2,w2):
                async with ClientSession(r1,w1) as a, ClientSession(r2,w2) as b:
                    x,y = await asyncio.gather(query(a),query(b))
                    assert x == y
            async with stdio_client(config) as (r,w):
                async with ClientSession(r,w) as s:
                    assert await query(s) == x
            print('PASS: two simultaneous clients, same native database, protected token, direct owner blocked, real discovery/retrieval/resources/reconnect')
        finally:
            service.terminate()
            _, logs=service.communicate(timeout=15)
            assert "checkpoint complete" in logs and "database closed" in logs,logs
            assert not Path(str(db)+".wal").exists(),logs
        # Reopen the identical database and listener after a real SIGTERM.
        service = subprocess.Popen([binary, 'shared-service', str(port)], env=env, stderr=subprocess.PIPE, text=True)
        try:
            for _ in range(100):
                try:
                    await asyncio.to_thread(check_shared, db, port)
                    break
                except (ValueError, OSError):
                    assert service.poll() is None
                    await asyncio.sleep(.1)
            else:
                raise AssertionError('Restarted owner not ready')
            duplicate = subprocess.run([binary,'shared-service',str(port)], env=env, capture_output=True, timeout=15)
            assert duplicate.returncode != 0
            async with stdio_client(config) as (r,w):
                async with ClientSession(r,w) as s:
                    assert await query(s) == x
            print('PASS: same database and port after SIGTERM; duplicate owner rejected')
        finally:
            service.terminate()
            _, logs=service.communicate(timeout=15)
            assert "checkpoint complete" in logs and "database closed" in logs,logs
            assert not Path(str(db)+".wal").exists(),logs

if __name__ == '__main__':
    asyncio.run(main())
