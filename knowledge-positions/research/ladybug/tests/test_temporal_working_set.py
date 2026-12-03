"""Native engine integration: explicit histories, no graph materialization."""
import asyncio
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time
HERE=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(HERE))
from jitk_ladybug import Kit
from mcp_seam import Seam
from temporal_graph import local_history
from deterministic_enrichment import Worker

def test():
    with tempfile.TemporaryDirectory() as tmp:
        base=Path(tmp); root=base/'sources'; root.mkdir()
        def git(*args):
            return subprocess.check_output(['git','-C',str(root),*args],stderr=subprocess.STDOUT).decode().strip()
        git('init','-q'); git('config','user.name','Native test'); git('config','user.email','test@example.invalid')
        source=root/'mission.txt'
        def commit(content):
            source.write_text(content)
            git('add','mission.txt'); git('commit','-qm','fixture'); return git('rev-parse','HEAD')
        first=commit('preserve intellectual agency\n')
        second=commit('temporary wording\n')
        third=commit('preserve intellectual agency\n')
        git('branch','original-history')
        git('checkout','-q','--detach',first)
        other=commit('alternative interpretation\n')
        git('checkout','-q','original-history')
        db=base/'test.lbdb'; k=Kit(db,root,'investigation',True)
        try:
            assert k.scan('mission.txt')['status']=='complete'
            worker=Worker()
            while True:
                state=worker.step(k)['state']
                if state=='idle': break
                assert state=='working',state
            seam=Seam(k); scope=seam.project()
            def call(op,**args): return seam.invoke(op,{'scope':scope,**args})
            candidates=call('search',query='mission.txt',method='exact',options={'limit':20,'kind':'source'})
            assert candidates['outcome'] in ('completed','partial'),candidates
            anchor=candidates['data']['results'][0]['id']
            ids=[anchor]
            def counts():
                return {'positions':k.q('MATCH (n:JItem) RETURN count(n),sum(n.touch)'),
                        'edges':k.q('MATCH ()-[e:JEdge]->() RETURN count(e)'),
                        'native':k.q('MATCH (n:JNative) RETURN count(n)')}
            def size():
                return sum(p.stat().st_size for p in base.glob('test.lbdb*') if p.is_file())
            before=counts(); before_size=size()
            ordinary=call('native_working_set',ids=ids,include_graph=True)
            assert ordinary['outcome']=='completed' and 'temporal' not in ordinary['data'],ordinary
            def temporal(revisions,needle='intellectual agency',**opts):
                return call('native_working_set',ids=ids,temporal={'id':anchor,'revisions':revisions,'needle':needle},**opts)
            tick=time.perf_counter()
            response=temporal([first,second,third],include_graph=True)
            elapsed=(time.perf_counter()-tick)*1000
            assert response['outcome']=='completed',response
            result=response['data']['temporal']
            assert result['anchor']==anchor and result['provider']=='local_git'
            assert [n['literal']['present'] for n in result['nodes']]==[True,False,True]
            assert len(result['edges'])==2 and len(result['recurrences'])==1
            assert result['nodes'][0]['source_sha256']==result['nodes'][2]['source_sha256']
            assert result['recurrences'][0]['revisions']==[first,second,third]
            assert result['nodes'][2]['literal']['witness_byte_span']==[9,28]
            assert result['comparisons'][0]['added_lines']==result['comparisons'][0]['removed_lines']==1
            # Non-ancestral revisions cannot produce recurrence or a temporal edge.
            branch=temporal([second,other,third])['data']['temporal']
            assert not branch['recurrences'] and not branch['edges']
            missing=temporal([first,'0'*40,third])
            assert missing['outcome']=='partial' and not missing['data']['temporal']['recurrences']
            assert missing['data']['temporal']['nodes'][1]['status']=='unavailable'
            # Git loose-object corruption must never be treated as verified data.
            import zlib
            blob=git('rev-parse',second+':mission.txt')
            loose=root/'.git/objects'/blob[:2]/blob[2:]
            saved=loose.read_bytes()
            loose.chmod(0o644)
            raw=b'x'*len(b'temporary wording\n')
            loose.write_bytes(zlib.compress(b'blob '+str(len(raw)).encode()+b'\0'+raw))
            try:
                corrupted=temporal([first,second,third])
                assert corrupted['outcome']=='partial' and not corrupted['data']['temporal']['recurrences'],corrupted
                assert corrupted['data']['temporal']['nodes'][1]['reason']=='git_object_integrity_mismatch'
            finally: loose.write_bytes(saved)
            # A Git graft is not an authoritative parent commit.
            graft=root/'.git/info/grafts'
            graft.write_text(other+' '+second+'\n')
            try:
                grafted=temporal([second,other])['data']['temporal']
                assert not grafted['edges']
            finally: graft.unlink()
            # Canonical file path cannot silently alias a different old source.
            alias=root/'another.txt'; alias.write_bytes(source.read_bytes())
            source.unlink(); source.symlink_to(alias)
            try:
                aliased=temporal([first,third])
                assert aliased['outcome']=='partial' and aliased['data']['temporal']['reason']=='source_path_alias_not_supported',aliased
            finally:
                source.unlink(); source.write_bytes(alias.read_bytes()); alias.unlink()
            # Selected scope and source version must remain valid.
            filtered=temporal([first,third],filters={'kind':'text'})
            assert filtered['outcome'] not in ('completed','partial'),filtered
            source.write_text('unadmitted source modification\n')
            stale=temporal([first,third]); assert stale['outcome']=='partial',stale
            assert stale['data']['temporal']['reason']=='source_changed'
            source.write_text('preserve intellectual agency\n')
            # A read-only source consumer cannot explore private past versions.
            k.admin=False
            denied=temporal([first,third]); assert denied['outcome']=='partial',denied
            assert denied['data']['temporal']['reason']=='historical_source_access_not_authorized'
            k.admin=True
            assert counts()==before,(before,counts())
            after_size=size()
            rerun=temporal([first,second,third],include_graph=True)
            assert rerun['data']['temporal']==result
            assert counts()==before
            cap=seam.invoke('capabilities',{}); assert cap['outcome']=='completed',cap
            assert 'temporal_history' in cap['data']['iterative_discovery']
            print(json.dumps({'checks':'native temporal integration','before':before,'after':counts(),
                'database_bytes_before':before_size,'database_bytes_after':after_size,
                'query_ms':round(elapsed,2),'temporal_result':result},indent=2,default=str))
        finally:
            k.close()
        # A shallow checkout can possess both blobs without their connecting ancestry.
        shallow=base/'shallow'
        subprocess.run(['git','clone','-q','--depth=1',root.as_uri(),str(shallow)],check=True)
        subprocess.run(['git','-C',str(shallow),'fetch','-q','--depth=1','origin',first],check=True)
        shallow_db=Kit(base/'shallow.lbdb',shallow,'shallow',True)
        try:
            assert shallow_db.scan('mission.txt')['status']=='complete'
            shallow_anchor=shallow_db.q("MATCH (n:JItem) WHERE n.kind='source' AND n.active=true RETURN n.id")[0][0]
            shallow_seam=Seam(shallow_db)
            result_shallow=shallow_seam.invoke('native_working_set',{'scope':shallow_seam.project(),'ids':[shallow_anchor],
                'temporal':{'id':shallow_anchor,'revisions':[first,third]}})
            assert result_shallow['outcome']=='partial',result_shallow
            assert result_shallow['data']['temporal']['comparisons'][0]['ancestry']=='unknown'
        finally:
            shallow_db.close()
        # Real SDK client across stdio to the normal installed-entrypoint owner.
        from test_mcp_personas import session,call as sdk_call
        async def host():
            env={**os.environ,'HOME':tmp,'JITK_HOME':tmp,'JITK_DB':str(db),
                 'PYTHONPATH':os.pathsep.join([str(HERE),os.environ.get('PYTHONPATH','')])}
            async with session(env,['--admin','mcp']) as client:
                tools={tool.name:tool for tool in (await client.list_tools()).tools}
                assert 'temporal' in tools['native_working_set_ladybug'].input_schema['properties']
                capability=await sdk_call(client,'capabilities')
                assert 'temporal_history' in capability['data']['iterative_discovery']
                answer=await sdk_call(client,'native_working_set',{'scope':scope,'ids':ids,
                        'temporal':{'id':anchor,'revisions':[first,second,third],'needle':'intellectual agency'}})
                assert answer['outcome']=='completed',answer
                assert answer['data']['temporal']==result
                print('PASS normal MCP stdio host discovers and executes native temporal history')
        asyncio.run(host())

if __name__=='__main__': test()
