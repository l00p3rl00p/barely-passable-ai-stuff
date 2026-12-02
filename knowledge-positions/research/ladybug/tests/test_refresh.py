"""Real native DB and extractor, authenticated HTTP Refresh, same scheduled owner path."""
import asyncio
import os
from pathlib import Path
import socket
import subprocess
import sys
import tempfile

import httpx2 as httpx
sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from jitk_ladybug import Kit, dump, sha
from deterministic_enrichment import record_vector_candidate
from mcp_seam import Seam, owner_maintenance
from shared_service import database_binding, token_for

HERE=Path(__file__).resolve().parents[1]

async def main():
    with tempfile.TemporaryDirectory() as d:
        root=Path(d)/'source'; root.mkdir()
        doc=root/'source.md'; original=b'# Findings\n\nA **grounded statement** with context.\n\nAnother paragraph.\n'
        doc.write_bytes(original)
        db=Path(d)/'databases/refresh-test/refresh-test.lbdb'; db.parent.mkdir(parents=True)
        k=Kit(db,root,'refresh-test',admin=True)
        assert k.scan()['status']=='complete'
        records=k.records()
        # This test deliberately destroys both a declared vector and group.
        # Select a unit eligible for both, rather than assume every group has a vector.
        touched=next(r for r in records if r['kind']=='markdown_event' and k.deterministic_group_edge(r) and record_vector_candidate(r))
        id=touched['id']
        assert k.enrich_deterministic(id)['status']=='complete'
        touched=k.get(id); edge=k.deterministic_group_edge(touched)
        before={r['id']:r['lifecycle']['touch'] for r in k.records()}
        assert before[id]==1 and 0 in before.values()
        assert not k.maintain()['issues'], k.maintain()
        def break_projection(kit):
            with kit.tx():
                kit.q('MATCH ()-[e:JEdge]->() WHERE e.edgeKey=$key DELETE e',key=sha(dump(edge)))
                kit.q('MATCH (n:JItem {id:$id}) SET n.vec=NULL',id=id)
        # Keep the test of independent Refresh isolated from newly automatic
        # post-admission assessment. Explicitly reset only the not-yet-touched
        # positions; they must remain deferred even when a hosted owner starts.
        k.reset_enrichment('.', 'reset_enrichment_ladybug', ids=[i for i,t in before.items() if t==0])
        break_projection(k); k.close()
        with socket.socket() as sock:
            sock.bind(('127.0.0.1',0)); port=sock.getsockname()[1]
        env=dict(os.environ,JITK_HOME=d,JITK_DB='refresh-test',PYTHONPATH=str(HERE),JITK_LADYBUG_BUFFER_MB='128')
        service=subprocess.Popen([sys.executable,'-c','from entrypoint import main; main()','shared-service',str(port)],env=env)
        try:
            async with httpx.AsyncClient(trust_env=False,timeout=45) as http:
                endpoint=f'http://127.0.0.1:{port}/mcp'
                for _ in range(100):
                    try:
                        assert (await http.post(endpoint)).status_code==401
                        break
                    except httpx.ConnectError:
                        assert service.poll() is None
                        await asyncio.sleep(.1)
                else: raise AssertionError('native service not ready')
                token=token_for(db); binding=database_binding(db)
                scope={'project':'refresh-test'}
                counter=0
                async def call(op='maintain',args=None,auth=token,bound=binding,status=200):
                    nonlocal counter
                    counter+=1
                    response=await http.post(endpoint,json={'jsonrpc':'2.0','id':counter,'method':'tools/call',
                        'params':{'name':op+'_ladybug','arguments':args if args is not None else {'scope':scope,'apply':True}}},
                        headers={'Authorization':'Bearer '+auth,'X-JITK-Database-Binding':bound,'Accept':'application/json, text/event-stream'})
                    assert response.status_code==status,response.text
                    if status==200: return response.json()['result']['structuredContent']
                await call(auth='not-the-token',status=401)
                await call(bound='wrong-database',status=403)
                assert (await call(args={'scope':{'project':'different'},'apply':True}))['errors'][0]['code']=='invalid_scope'
                audit=await call(args={'scope':scope,'apply':False})
                assert {'missing_edge','missing_or_invalid_vector'}<={x['issue'] for x in audit['data']['findings']},audit
                assert not audit['data']['verification']['applied']
                refresh=await call()
                assert refresh['outcome']=='completed' and refresh['data']['verification']['valid'],refresh
                assert {'missing_edge','missing_or_invalid_vector'}<={x['issue'] for x in refresh['data']['repairs']},refresh
                again=await call()
                assert again['data']['verification']['valid'] and again['data']['repairs']==[],again
                reset=await call('reset_all',{'scope':scope,'confirm':True})
                assert reset['errors'][0]['code']=='unauthorized',reset
                print('PASS actual HTTP: auth/binding/scope, audit, repaired edge/vector, repeat, reset denied',flush=True)
        finally:
            service.terminate(); service.wait(timeout=20)
        k=Kit(db,None,None,admin=False,allow_create=False)
        try:
            assert {r['id']:r['lifecycle']['touch'] for r in k.records()}==before
            assert doc.read_bytes()==original and not k.maintain()['issues']
            break_projection(k)
            count=0
            class EndCycle(Exception): pass
            async def next_cycle(seconds):
                nonlocal count
                assert 0<seconds<=86400
                count+=1
                if count==2: raise EndCycle()
            try: await owner_maintenance(k,Seam(k),sleep=next_cycle)
            except EndCycle: pass
            assert count==2 and not k.maintain()['issues']
            assert k.vector_ok(k.get(id)) and edge in k.neighbors(id)
            assert {r['id']:r['lifecycle']['touch'] for r in k.records()}==before
            assert doc.read_bytes()==original
            # Stale source is reported, not treated as authority for a repair.
            doc.write_bytes(original+b'Changed externally.\n')
            stale=Seam(k).invoke('maintain',{'scope':{'project':'refresh-test'},'apply':True})
            assert not stale['data']['verification']['valid']
            assert 'source_changed' in {x['issue'] for x in stale['data']['verification']['remaining']}
            assert doc.read_bytes()==original+b'Changed externally.\n'
            print('PASS actual scheduled Refresh (controlled clock), original preserved, touch unchanged, stale reported',flush=True)
        finally: k.close()

if __name__=='__main__': asyncio.run(main())
