"""Real native owner and HTTP transport; deliberately slow same audit handler.
The delay exercises transport timing, not a fabricated integrity result.
"""
import asyncio, os, socket, subprocess, sys, tempfile, time
from pathlib import Path
from unittest.mock import patch
import httpx2 as httpx
HERE=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(HERE))
from jitk_ladybug import Kit
from shared_service import database_binding, token_for
from mcp_seam import Seam

async def main():
    with tempfile.TemporaryDirectory() as d, patch.dict(os.environ,{'JITK_HOME':d,'HOME':d,'JITK_LADYBUG_BUFFER_MB':'128'}):
        root=Path(d)/'sources'; root.mkdir()
        db=Path(d)/'databases/jitk-knowledge/jitk-knowledge.lbdb'; db.parent.mkdir(parents=True)
        # Native count fixture: active stages, unknown/invalid stages, historical KP.
        fixture=Kit(Path(d)/'counts.lbdb',root,'counts')
        try:
            for i,t in enumerate([0,1,2,3,None,4,2]):
                fixture.q('CREATE (n:JItem {id:$id,active:$active,touch:$touch})',id=str(i),active=i!=6,touch=t)
            summary=fixture.status_summary()
            assert summary['records']['total']==7 and summary['deterministic_enrichment']['active']==6
            assert summary['deterministic_enrichment']['by_touch']==dict.fromkeys(['0','1','2','3','unknown','other'],1)
            assert summary['storage']['files']['database']['apparent_bytes']==fixture.dbpath.stat().st_size
        finally:
            fixture.close()
        k=Kit(db,root,'jitk-knowledge'); k.close()
        with socket.socket() as sock:
            sock.bind(('127.0.0.1',0)); port=sock.getsockname()[1]
        # Observe every invocation of the original real audit and lengthen it.
        marker=Path(d)/'audit-count'; marker.touch()
        code='''from jitk_ladybug import Kit
import time, os
original=Kit.maintain
def slow(self,*a,**kw):
    with open(os.environ['TEST_AUDIT_MARKER'],'a') as f: f.write('audit\\n')
    time.sleep(3)
    return original(self,*a,**kw)
Kit.maintain=slow
from entrypoint import main
main()
'''
        env=dict(os.environ,JITK_DB='jitk-knowledge',PYTHONPATH=str(HERE),TEST_AUDIT_MARKER=str(marker))
        process=subprocess.Popen([sys.executable,'-c',code,'shared-service',str(port)],env=env)
        try:
            endpoint=f'http://127.0.0.1:{port}/mcp'
            async with httpx.AsyncClient(trust_env=False,timeout=8) as client:
                for _ in range(100):
                    try:
                        if (await client.post(endpoint)).status_code==401: break
                    except httpx.ConnectError: pass
                    assert process.poll() is None; await asyncio.sleep(.1)
                else: raise AssertionError('not ready')
                headers={'Authorization':'Bearer '+token_for(db),'X-JITK-Database-Binding':database_binding(db),'Accept':'application/json, text/event-stream'}
                scope={'project':'jitk-knowledge'}
                n=0
                async def rpc(method,params):
                    nonlocal n
                    n+=1; r=await client.post(endpoint,headers=headers,json={'jsonrpc':'2.0','id':n,'method':method,'params':params});r.raise_for_status();return r.json()['result']
                async def call(op,args): return (await rpc('tools/call',{'name':op+'_ladybug','arguments':args}))['structuredContent']
                started=time.monotonic()
                summary=await call('status',{'scope':scope,'mode':'summary'})
                assert summary['outcome']=='completed' and summary['data']['status']['health']=='unknown',summary
                h=summary['data']['status']['summary']
                assert h['records']['total']==0 and summary['data']['deterministic_enrichment']['by_touch']==dict.fromkeys(['0','1','2','3','unknown','other'],0)
                assert h['storage']['apparent_bytes']>=db.stat().st_size
                assert time.monotonic()-started<2 and not marker.read_text(),summary
                print('PASS summary: native bytes and touch counts, no audit invocation')
                started=time.monotonic(); first=await call('status',{'scope':scope}); latency=time.monotonic()-started
                assert first['outcome']=='running' and latency<2,first
                oid=first['operation_id']; assert oid and first['data']['database_binding']==database_binding(db)
                again=await call('status',{'scope':scope}); assert again['operation_id']==oid
                running=await call('status',{'scope':scope,'operation_id':oid}); assert running['outcome']=='running'
                # Readiness remains responsive while the actual owner is locked.
                handshake=await asyncio.wait_for(rpc('initialize',{'protocolVersion':'2025-03-26','capabilities':{},'clientInfo':{'name':'audit-test','version':'1'}}),2)
                assert handshake['serverInfo']['name']=='just-in-time-knowledge-ladybug'
                for _ in range(50):
                    done=await call('status',{'scope':scope,'operation_id':oid})
                    if done['outcome']!='running': break
                    await asyncio.sleep(.1)
                assert done['outcome']=='completed' and done['data']['status']['health']=='ok' and done['data']['status']['maintenance']['records']==0,done
                assert marker.read_text().splitlines()==['audit']
                next_job=await call('status',{'scope':scope}); assert next_job['operation_id']!=oid and next_job['outcome']=='running'
                for _ in range(50):
                    done=await call('status',{'scope':scope,'operation_id':next_job['operation_id']})
                    if done['outcome']!='running': break
                    await asyncio.sleep(.1)
                assert done['outcome']=='completed' and marker.read_text().splitlines()==['audit','audit']
                print(f'PASS actual HTTP audit: returned running in {latency:.2f}s, same handler completed, polls no duplicate audit, next status fresh, readiness responsive')
        finally:
            process.terminate(); process.wait(timeout=15)

if __name__=='__main__': asyncio.run(main())
