"""Deterministic MCP journeys derived from the reusable red-team personas.
Actual SDK clients and disposable native databases; no extractor or corpus required.
"""
import asyncio
import os
import sys
import tempfile
import subprocess
import socket
from pathlib import Path
from mcp import ClientSession, StdioServerParameters
from mcp.client.stdio import stdio_client
HERE=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(HERE))
from jitk_ladybug import Kit
from shared_service import check_shared, token_for, database_binding
import httpx2 as httpx
from contextlib import asynccontextmanager

command=os.environ.get('JITK_TEST_EXECUTABLE',sys.executable)
launcher=[] if os.environ.get('JITK_TEST_EXECUTABLE') else ['-c','from entrypoint import main; main()']
OK={'completed','no_op'}

@asynccontextmanager
async def session(env,args=()):
    async with stdio_client(StdioServerParameters(command=command,args=[*launcher,*args],env=env)) as (r,w):
        async with ClientSession(r,w) as s:
            await s.initialize()
            yield s

async def call(s,name,args=None):
    r=await s.call_tool(name+'_ladybug',args or {})
    assert r.structured_content is not None,(name,r)
    return r.structured_content

def check(r,code=None):
    assert r['outcome'] not in OK,r
    if code: assert r['errors'][0]['code']==code,r

async def impatient(s):
    p=(await call(s,'list_projects'))['data']
    scope=p['projects'][0]
    assert p['database']=='research.lbdb'
    cap=(await call(s,'capabilities'))['data']
    assert 'ranked' in cap['methods']
    for method in ('ranked','hybrid','fuzzy'):
        q=await call(s,'search',{'scope':scope,'query':'handr knolwedge','method':method,'options':{'limit':75}})
        assert q['outcome'] in ('completed','partial') and q['data']['results']==[],q
        assert q['data']['database']=='research.lbdb'
        assert 'coverage' in q['data'],q
    check(await call(s,'search',{'scope':{'project':'private'},'query':'secret','method':'ranked'}),'invalid_scope')
    check(await call(s,'search',{'scope':scope,'query':'foo','method':'telepathy'}),'unsupported_method')
    g=(await call(s,'guide',{'intent':'find','target':'handr'}))['data']['guidance']
    assert g['matches']==[] and g['local_database_discovery']
    a=await call(s,'answer',{'scope':scope,'question':{'kind':'list','query':'fictional','method':'ranked'}})
    assert a['data']['answer']['value']==[] and a['data']['evidence']==[] and not a['data']['coverage']['complete'] and a['data']['coverage']['missing_sources']==1,a
    print('PASS impatient: imperfect queries, compound discovery, 75 results requested, wrong scope, unsupported method, honest empty answer',flush=True)

async def mischievous(s):
    scope=(await call(s,'list_projects'))['data']['projects'][0]
    names={t.name for t in (await s.list_tools()).tools}
    assert 'create_database_ladybug' not in names and 'reset_all_ladybug' not in names
    check(await call(s,'create_database',{'name':'../../outside','confirm':True}),'unauthorized')
    check(await call(s,'reset_all',{'scope':scope,'confirm':True}),'unauthorized')
    refreshed=await call(s,'maintain',{'scope':scope,'apply':True})
    assert refreshed['outcome']=='completed' and refreshed['data']['verification']['applied']
    check(await call(s,'get',{'scope':scope,'id':'ukc:v1:'+'0'*64}),'invalid_identity')
    check(await call(s,'search',{'scope':{'project':scope['project'],'partition':'private'},'query':'x','method':'ranked'}),'invalid_scope')
    check(await call(s,'resonance_reinforce',{'scope':scope,'id':'ukc:v1:'+'0'*64,'cue':'fake','retrieval_id':'fake'}))
    assert (await call(s,'status',{'scope':scope}))['data']['status']['health']=='ok'
    print('PASS mischievous: unadvertised tools, path traversal, unauthorized reset and routine Refresh, forged identity/feedback, partition isolation',flush=True)

async def destructive(s):
    scope=(await call(s,'list_projects'))['data']['projects'][0]
    g=(await call(s,'guide',{'intent':'replace'}))['data']['guidance']
    assert len(g['choices'])==5 and all(x['arguments']['confirm'] is False for x in g['choices'])
    assert (await call(s,'list_sources',{'scope':scope}))['data']['sources']==[]
    check(await call(s,'reset_all',{'scope':scope,'confirm':False}),'confirmation_required')
    check(await call(s,'reset_all',{'scope':{'project':'private'},'confirm':True}),'invalid_scope')
    check(await call(s,'reset_schema',{'scope':scope,'confirm':True}),'unsupported_operation')
    check(await call(s,'reset_knowledge',{'scope':scope,'sources':['untouched.txt'],'confirm':True}),'universal_extractor_unavailable')
    req={'scope':scope,'confirm':True,'request_id':'one-explicit-reset'}
    first=await call(s,'reset_all',req)
    assert first['outcome']=='completed',first
    again=await call(s,'reset_all',req)
    assert again==first,(first,again)
    check(await call(s,'resonance_reset',req),'operation_conflict')
    st=await call(s,'status',{'scope':scope,'operation_id':'one-explicit-reset'})
    assert st['data']['status']['outcome']=='completed',st
    print('PASS destructive: five choices, no implicit consent, scope denial, unsupported schema reset, explicit reset, replay, conflicting ID, operation status',flush=True)

async def main():
    with tempfile.TemporaryDirectory() as td:
        state=Path(td); root=state/'originals'; root.mkdir()
        source=root/'untouched.txt'; source.write_text('External authoritative source. Not ingested in this test.')
        db=state/'databases/research/research.lbdb'; db.parent.mkdir(parents=True)
        private=state/'databases/private/private.lbdb'; private.parent.mkdir(parents=True)
        for p,name in ((db,'research'),(private,'private')):
            k=Kit(p,root,name); k.close()
        before=private.read_bytes()
        env=dict(os.environ,HOME=td,JITK_HOME=td,JITK_DB=str(db),PYTHONPATH=str(HERE),JITK_LADYBUG_BUFFER_MB='128',JITK_LADYBUG_EXTRACTOR='/missing-test-extractor')
        with socket.socket() as sk:
            sk.bind(('127.0.0.1',0)); port=sk.getsockname()[1]
        service=subprocess.Popen([command,*launcher,'shared-service',str(port)],env=env,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
        try:
            for _ in range(100):
                if service.poll() is not None: raise AssertionError('shared service died')
                try: await asyncio.to_thread(check_shared,db,port); break
                except (ValueError,OSError): await asyncio.sleep(.1)
            else: raise AssertionError('not ready')
            async with session(env,['shared-proxy',str(port)]) as a, session(env,['shared-proxy',str(port)]) as b:
                await asyncio.gather(impatient(a),mischievous(b))
                g=(await call(a,'guide',{'intent':'reset'}))['data']['guidance']
                assert all(x['availability']['availability']=='blocked' for x in g['choices'])
            async with session(env,['shared-proxy',str(port)]) as c:
                assert (await call(c,'list_projects'))['data']['database']=='research.lbdb'
            print('PASS independent clients and reconnect',flush=True)
            # Real HTTP calls without relying on a newly started proxy.
            old=token_for(db); path=Path(str(db)+'.mcp-token'); moved=path.with_suffix('.moved')
            payload={'jsonrpc':'2.0','id':1,'method':'initialize','params':{'protocolVersion':'2025-11-25','capabilities':{},'clientInfo':{'name':'chaos','version':'1'}}}
            async with httpx.AsyncClient(trust_env=False) as http:
                async def raw(token):
                    return await http.post(f'http://127.0.0.1:{port}/mcp',headers={'Authorization':'Bearer '+token,'X-JITK-Database-Binding':database_binding(db),'Accept':'application/json, text/event-stream'},json=payload)
                assert (await raw(old)).status_code==200
                path.rename(moved)
                try:
                    assert (await raw(old)).status_code==401
                    new=token_for(db,create=True)
                    assert (await raw(old)).status_code==401 and (await raw(new)).status_code==401
                finally:
                    path.unlink(missing_ok=True); moved.rename(path)
                assert (await raw(old)).status_code==200
            print('PASS live token removal/replacement denies old and new tokens until original restored or service restarted',flush=True)
        finally:
            service.terminate(); service.wait(timeout=15)
        async with session(env,['--admin','mcp']) as admin:
            g=(await call(admin,'guide',{'intent':'find','target':'researh'}))['data']['guidance']
            assert 'research' in g['matches'] and {'research','private'} <= {x['name'] for x in g['databases']}
            check(await call(admin,'create_database',{'name':'../../outside','confirm':True}))
            check(await call(admin,'create_database',{'name':str(state.parent/'outside.lbdb'),'confirm':True}))
            escape=state/'databases/escape'; escape.symlink_to(state.parent,target_is_directory=True)
            check(await call(admin,'create_database',{'name':'escape','confirm':True}))
            await destructive(admin)
        async with session(env,['--admin','mcp']) as admin:
            st=await call(admin,'status',{'scope':{'project':'research'},'operation_id':'one-explicit-reset'})
            assert st['data']['status']['outcome']=='completed'
        assert private.read_bytes()==before and source.read_text().startswith('External authoritative')
        assert not (state/'outside.lbdb').exists()
        print('PASS reconnect retains operation receipt; original source and second native database unchanged',flush=True)

if __name__=='__main__': asyncio.run(main())
