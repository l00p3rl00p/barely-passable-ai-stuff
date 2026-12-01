"""Native post-admission assessment: exact KPs, bounded work and real MCP host."""
import asyncio
import json
import subprocess
import time
import os
import sys
import tempfile
from pathlib import Path
sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from jitk_ladybug import Kit,sha,dump
from deterministic_enrichment import Worker,stats,BATCH
from test_native_retrieval_formats import package
from test_mcp_personas import session,call

def direct():
    with tempfile.TemporaryDirectory() as td:
        home=Path(td); root=home/'originals'; root.mkdir()
        doc=root/'facts.md'; raw=('# Heading\n\n'+'An exact fact.\n\n'*100).encode(); doc.write_bytes(raw)
        word=root/'word.docx'; word.write_bytes(package('word/document.xml',
            '<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body><w:p><w:r><w:t>Exact</w:t></w:r><w:r><w:t> fact</w:t></w:r></w:p></w:body></w:document>'))
        db=home/'bulk.lbdb'; k=Kit(db,root,'bulk',True)
        try:
            assert k.scan()['status']=='complete'
            before=stats(k); assert before['pending']>BATCH and before['pending']==before['active']
            assert k.q('MATCH (n:JItem) WHERE n.active=true RETURN count(n),sum(n.touch)')==[[before['active'],0]]
            chosen=next(r for r in k.records() if r['kind']=='markdown_event' and k.deterministic_group_edge(r))
            k.enrich_deterministic(chosen['id'])
            reads=[]; read=k.source_bytes
            def counted(key): reads.append(key); return read(key)
            k.source_bytes=counted
            worker=Worker(); total=0; batches=0; groups=0; noops=0
            while True:
                result=worker.step(k)
                if result['state']=='idle': break
                assert result['state']=='working' and 0<result['assessed']<=BATCH and result['llm_calls']==0,result
                total+=result['assessed']; batches+=1; groups+=result['groups']; noops+=result['no_op']
            final=stats(k)
            assert total==before['active']-1 and batches>=2 and groups>0 and noops>0,(total,final)
            assert final['pending']==0 and final['active']==before['active']
            assert reads.count('facts.md')==1 and reads.count('word.docx')==1,reads
            assert k.status()['health']=='ok', k.status()
            office=next(r for r in k.records() if r['kind']=='office_xml_node' and k.deterministic_group_edge(r))
            edge=k.deterministic_group_edge(office); assert edge in k.neighbors(office['id'])
            with k.tx(): k.q('MATCH ()-[e:JEdge]->() WHERE e.edgeKey=$key DELETE e',key=sha(dump(edge)))
            assert k.maintain(apply=True)['health']['health']=='ok'
            assert edge in k.neighbors(office['id'])
            original_reads=len(reads); assert Worker().step(k)['state']=='idle' and len(reads)==original_reads
            k.reset_enrichment('.', 'reset_enrichment_ladybug', ids=[chosen['id']])
            assert stats(k)['deferred']==1 and Worker().step(k)['state']=='idle'
            assert k.rescan()['status']=='complete' and Worker().step(k)['state']=='idle'
            fresh=root/'fresh.txt'; fresh.write_text('New exact fact.')
            k.scan(); pending=stats(k)['pending']; assert pending>0
            fresh.write_text('Changed since admission.')
            blocked=Worker().step(k); assert blocked['state']=='blocked' and blocked['error']=='source_changed',blocked
            assert stats(k)['pending']==pending and stats(k)['deferred']==1
            fresh.write_text('New exact fact.')
            with k.tx():
                k.q("MATCH (n:JItem) WHERE n.sourceKey='fresh.txt' AND n.kind='text' SET n.machineHash='broken'")
            corrupt=Worker().step(k)
            assert corrupt['state']=='blocked' and corrupt['error']=='corrupt_record',corrupt
            assert stats(k)['pending']==pending
            assert doc.read_bytes()==raw
            print('PASS native bounded batches, one preparation per source, skip touched/no-op, restart, Office group repair, unchanged rescan, reset, stale original',flush=True)
        finally: k.close()

async def hosted():
    with tempfile.TemporaryDirectory() as td:
        home=Path(td); root=home/'originals'; root.mkdir()
        (root/'first.md').write_text('# First\n\nAn exact fact.')
        db=home/'databases/work/work.lbdb'; db.parent.mkdir(parents=True)
        k=Kit(db,root,'work',True); k.scan(); initial=stats(k); k.close()
        assert initial['pending']>0
        idle_root=home/'idle-originals'; idle_root.mkdir()
        (idle_root/'idle.md').write_text('# Idle\n\nAn exact fact.')
        idle_db=home/'databases/idle/idle.lbdb'; idle_db.parent.mkdir(parents=True)
        side=Kit(idle_db,idle_root,'idle',True); side.scan(); idle_initial=stats(side); side.close()
        env=dict(os.environ,JITK_HOME=td,JITK_DB=str(db),PYTHONPATH=str(Path(__file__).resolve().parents[1]),JITK_LADYBUG_BUFFER_MB='128',JITK_MCP_WORKSPACE='1')
        scope={'project':'work'}
        async with session(env,['--admin','mcp']) as s:
            cap=await call(s,'capabilities')
            assert cap['data']['deterministic_enrichment']['llm_calls']==0,cap
            async def settled(scope=scope):
                for _ in range(100):
                    a=await call(s,'status',{'scope':scope})
                    while a['outcome']=='running':
                        await asyncio.sleep(.1)
                        a=await call(s,'status',{'scope':scope,'operation_id':a['operation_id']})
                    assert a['outcome']=='completed',a
                    st=a['data']['deterministic_enrichment']
                    if st['pending']==0: return st
                    await asyncio.sleep(.1)
                raise AssertionError('automatic worker never settled')
            st=await settled(); assert st['active']==initial['active'] and st['touch_1']>0
            (root/'second.md').write_text('# Second\n\nNew exact fact.')
            result=await call(s,'scan',{'scope':scope})
            assert result['outcome'] in ('completed','partial'),result
            st2=await settled(); assert st2['active']>st['active'] and st2['touch_1']>st['touch_1']
            idle_scope={'project':'idle'}
            idle=await settled(idle_scope)
            assert idle['active']==idle_initial['active'] and idle['touch_1']>0
            (idle_root/'new.md').write_text('# New\n\nIndependent idle fact.')
            scanned=await call(s,'scan',{'scope':idle_scope})
            assert scanned['outcome']=='completed',scanned
            idle2=await settled(idle_scope)
            assert idle2['active']>idle['active'] and (await settled())['active']==st2['active']
            print('PASS actual stdio MCP owner: startup backlog, new intake, exact idle-domain assessment and isolation',flush=True)

def persistent_session():
    from test_mcp_personas import command,launcher
    with tempfile.TemporaryDirectory() as td:
        home=Path(td); root=home/'originals'; root.mkdir()
        (root/'one.md').write_text('# One')
        db=home/'databases/session/session.lbdb'; db.parent.mkdir(parents=True)
        k=Kit(db,root,'session',True); k.scan(); k.close()
        env=dict(os.environ,JITK_HOME=td,JITK_DB=str(db),PYTHONPATH=str(Path(__file__).resolve().parents[1]),JITK_LADYBUG_BUFFER_MB='128')
        with subprocess.Popen([command,*launcher,'--admin','session'],env=env,stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True) as proc:
            try:
                for _ in range(100):
                    proc.stdin.write(json.dumps({'operation':'status','args':{'scope':{'project':'session'}}})+'\n'); proc.stdin.flush()
                    response=json.loads(proc.stdout.readline())
                    assert response['outcome']=='completed',response
                    if response['data']['deterministic_enrichment']['pending']==0: break
                    time.sleep(.1)
                else: raise AssertionError('persistent session backlog did not settle')
                assert response['data']['deterministic_enrichment']['touch_1']>0
                print('PASS actual persistent CLI session: background startup assessment',flush=True)
            finally:
                proc.stdin.close(); proc.wait(timeout=20)

if __name__=='__main__':
    direct()
    asyncio.run(hosted())
    persistent_session()
