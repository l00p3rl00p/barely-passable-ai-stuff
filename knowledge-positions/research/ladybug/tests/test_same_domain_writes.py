"""Actual pinned native write constraints and two independent MCP admissions.

Disposable original TLS data; no production writes, fake parser, or replacement
storage. Observe a second full native admission commit while a first source
acquisition is still held by the independent origin.
"""
import asyncio
import hashlib
import http.server
import os
import socket
import ssl
import subprocess
import sys
import tempfile
import threading
import time
from pathlib import Path

import httpx2 as httpx
import pyarrow as pa
import ladybug as lb

HERE=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(HERE))
from jitk_ladybug import Kit
from mcp_seam import Seam
from native_values import encode
from shared_service import database_binding, token_for
from test_remote_html_format import Handler

class HeldOrigin(Handler):
    def do_GET(self):
        if self.path=='/slow.md':
            self.server.started.set()
            if not self.server.release.wait(25):
                self.send_error(503)
                return
        super().do_GET()

def native_constraints_and_receipts():
    with tempfile.TemporaryDirectory() as folder:
        root=Path(folder)/'originals'; root.mkdir()
        k=Kit(Path(folder)/'fixture.lbdb',root,'fixture',True)
        try:
            # Real native COPY of independent IDs into different tables. Both
            # COPY statements succeed, but the checkpoint commit excludes the
            # other transaction, rejecting it instead of silently duplicating.
            k.q('CREATE NODE TABLE CopyProbeA(id STRING PRIMARY KEY)')
            k.q('CREATE NODE TABLE CopyProbeB(id STRING PRIMARY KEY)')
            both=threading.Barrier(2); result={}
            def copy_commit(name):
                c=lb.Connection(k.db); c.set_query_timeout(5000)
                try:
                    c.execute('BEGIN TRANSACTION').close()
                    c.execute('COPY CopyProbe'+name+' FROM $batch',{'batch':pa.table({'id':[name]})}).close()
                    both.wait(5)
                    c.execute('COMMIT').close()
                    result[name]='committed'
                except Exception as error:
                    result[name]=str(error)
                finally: c.close()
            threads=[threading.Thread(target=copy_commit,args=(name,)) for name in ('A','B')]
            for t in threads:t.start()
            for t in threads:t.join(10)
            assert len(result)==2 and sum(v=='committed' for v in result.values())==1,result
            assert any('rolled back' in v and ('another transaction' in v.lower() or 'timeout' in v.lower()) for v in result.values()),result
            assert sum(k.q('MATCH (n:CopyProbe'+name+') RETURN count(n)')[0][0] for name in ('A','B'))==1
            print('PASS COPY checkpoint contention limits concurrent bulk commits (even different tables)',flush=True)
            # Actual durable native JConfig operations on independent receipt
            # IDs overlap in the same Kit's ordinary write lane. No external
            # waiting belongs inside real production receipt transactions; the
            # barrier only demonstrates both uncommitted native writes exist.
            both=threading.Barrier(2); result={}
            def receipt_commit(name):
                with k.intake_connection() as facade:
                    try:
                        with facade.scan_publish_lock.receipt_write(),facade.tx():
                            facade.q("MERGE (n:JConfig {id:$k}) SET n.value=$v",k='mcp:fixture-'+name,
                                     v=encode({'digest':hashlib.sha256(name.encode()).hexdigest(),'operation':'scan','state':'pending','admin':True}))
                            both.wait(5)
                        result[name]='committed'
                    except Exception as error: result[name]=str(error)
            threads=[threading.Thread(target=receipt_commit,args=(name,)) for name in ('one','two')]
            for t in threads:t.start()
            for t in threads:t.join(10)
            assert result=={'one':'committed','two':'committed'},result
            seam=Seam(k)
            assert all(seam.request('fixture-'+name)['state']=='pending' for name in ('one','two'))
            print('PASS two real simultaneous ordinary native request-intent transactions committed in one owner',flush=True)
        finally:k.close()

async def actual_http(previous=None):
    with tempfile.TemporaryDirectory() as folder:
        p=Path(folder); root=p/'originals'; root.mkdir()
        initial='# Original\n\nInitial admitted material.\n'
        (root/'first.md').write_text(initial)
        db=p/'databases/domain/domain.lbdb'; db.parent.mkdir(parents=True)
        k=Kit(db,root,'domain',True)
        try:
            assert k.scan()['status']=='complete'
            uid=k.q("MATCH (n:JItem) WHERE n.active=true AND n.kind='source' RETURN n.id")[0][0]
            count=k.q('MATCH (n:JItem) WHERE n.active=true RETURN count(n)')[0][0]
        finally:k.close()
        cert,key=p/'cert.pem',p/'key.pem'
        subprocess.run(['openssl','req','-x509','-nodes','-newkey','rsa:2048','-keyout',str(key),'-out',str(cert),'-days','1','-subj','/CN=localhost','-addext','subjectAltName=DNS:localhost'],check=True,capture_output=True)
        server=http.server.ThreadingHTTPServer(('127.0.0.1',0),HeldOrigin)
        tls=ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER); tls.load_cert_chain(cert,key)
        server.socket=tls.wrap_socket(server.socket,server_side=True)
        bodies={'/slow.md':b'# Slow\n\nSlow authoritative original.\n','/fast.md':b'# Fast\n\nIndependent authoritative original.\n'}
        server.routes={path:(body,'text/markdown') for path,body in bodies.items()}
        server.started=threading.Event(); server.release=threading.Event()
        serving=threading.Thread(target=server.serve_forever,daemon=True); serving.start()
        with socket.socket() as sock:
            sock.bind(('127.0.0.1',0)); port=sock.getsockname()[1]
        owner=previous or HERE
        env=dict(os.environ,HOME=folder,JITK_HOME=folder,JITK_DB='domain',PYTHONPATH=str(owner),
                    JITK_LADYBUG_REMOTE_HOSTS=f'localhost:{server.server_port}',SSL_CERT_FILE=str(cert))
        launcher=[sys.executable,'-c','from entrypoint import main; main()']
        log=p/'owner.log'
        subprocess.run([*launcher,'source-admission-token','create'],cwd=owner,env=env,check=True,capture_output=True)
        with log.open('w') as logs:
            proc=subprocess.Popen([*launcher,'shared-service',str(port)],cwd=owner,env=env,stdout=logs,stderr=logs)
        first=second=None
        try:
            endpoint=f'http://127.0.0.1:{port}/mcp'; binding=database_binding(db)
            consumer=token_for(db); authorized=token_for(db,admission=True)
            n=0
            async with httpx.AsyncClient(trust_env=False,timeout=35) as client:
                for _ in range(150):
                    try:
                        if (await client.post(endpoint)).status_code==401: break
                    except httpx.ConnectError: pass
                    assert proc.poll() is None,log.read_text()
                    await asyncio.sleep(.1)
                else: raise AssertionError('owner not ready')
                async def call(token,op,args):
                    nonlocal n
                    n+=1
                    response=await client.post(endpoint,headers={'Authorization':'Bearer '+token,
                        'X-JITK-Database-Binding':binding,'Accept':'application/json, text/event-stream'},
                        json={'jsonrpc':'2.0','id':n,'method':'tools/call','params':{
                        'name':op+'_ladybug','arguments':{'scope':{'project':'domain'},**args}}})
                    response.raise_for_status()
                    return response.json()['result']['structuredContent']
                req=lambda path,rid: {'sources':[f'https://localhost:{server.server_port}'+path],
                                      'source_mode':'reference','request_id':rid}
                slow_req=req('/slow.md','slow-native-intake')
                fast_req=req('/fast.md','fast-native-intake')
                slow=asyncio.create_task(call(authorized,'scan',slow_req))
                tasks=[slow]
                try:
                    assert await asyncio.to_thread(server.started.wait,8),'intake never acquired original'
                    start=time.monotonic()
                    fast=asyncio.create_task(call(authorized,'scan',fast_req)); tasks.append(fast)
                    if previous:
                        done,_=await asyncio.wait({fast},timeout=2)
                        assert not done,'baseline unexpectedly completed independent write'
                        print('BASELINE: independent write did not complete during two seconds of blocked acquisition',flush=True)
                    else:
                        done,_=await asyncio.wait({fast},timeout=4)
                        assert fast in done and not slow.done(),log.read_text()
                        second=fast.result(); assert second['outcome']=='completed',second
                        elapsed=time.monotonic()-start
                        listed=await call(consumer,'list_sources',{})
                        fast_source=next(s for s in listed['data']['sources'] if s['locator'].endswith('/fast.md'))
                        assert fast_source['state']=='admitted'
                        assert len(listed['data']['sources'])==2,listed
                        assert fast_source['version']=='sha256:'+hashlib.sha256(bodies['/fast.md']).hexdigest()
                        from jitk_ladybug import identity
                        fast_id=identity('domain',fast_source['key'],fast_source['version'],'source','source')
                        exact=await call(consumer,'resolve',{'id':fast_id})
                        assert exact['data']['source']['text']==bodies['/fast.md'].decode(),exact
                        graph=asyncio.create_task(call(consumer,'neighbors',{'id':uid,'filters':{'hops':1}})); tasks.append(graph)
                        # Graph completeness waits for the entire intake cohort.
                        done,_=await asyncio.wait({graph},timeout=.15)
                        assert not done,'graph reader ignored still-active source intake'
                        print(f'CANDIDATE: independent same-domain admission durably completed in {elapsed:.3f}s while first original still blocked; exact source resolved',flush=True)
                    # Identical request IDs must not admit a different source,
                    # and competing source-mode changes must not overwrite.
                    conflict=asyncio.create_task(call(authorized,'scan',req('/fast.md','slow-native-intake')));tasks.append(conflict)
                    mode_conflict=asyncio.create_task(call(authorized,'scan',{**slow_req,'request_id':'mode-conflict','source_mode':'ingest'}));tasks.append(mode_conflict)
                    server.release.set()
                    first,second,conflicted,wrong_mode=await asyncio.gather(slow,fast,conflict,mode_conflict)
                    assert first['outcome']=='completed' and second['outcome']=='completed',(first,second)
                    assert conflicted['errors'][0]['code']=='operation_conflict',conflicted
                    assert wrong_mode['outcome']=='partial' and wrong_mode['data']['receipt']['failures'][0]['error']=='version_conflict',wrong_mode
                    latest=await call(consumer,'list_sources',{})
                    assert len(latest['data']['sources'])==3,latest
                    if not previous:
                        after_graph=await graph
                        assert after_graph['outcome'] in ('completed','partial'),after_graph
                    replay=await call(authorized,'scan',slow_req);assert replay==first,(replay,first)
                    print('PASS exact request ID/different source conflict, same-source mode conflict, durable replay, and finalized graph',flush=True)
                finally:
                    server.release.set()
                    await asyncio.gather(*tasks,return_exceptions=True)
        finally:
            server.release.set()
            proc.terminate();proc.wait(timeout=20)
            try:
                if first and second:
                    from unittest.mock import patch
                    with patch.dict(os.environ,{'JITK_LADYBUG_REMOTE_HOSTS':env['JITK_LADYBUG_REMOTE_HOSTS'],'SSL_CERT_FILE':str(cert)}):
                        k=Kit(db,root,'domain',True,allow_create=False)
                        try:
                            expected=count+first['data']['receipt']['admitted']+second['data']['receipt']['admitted']
                            assert k.q('MATCH (n:JItem) WHERE n.active=true RETURN count(n)')[0][0]==expected
                            audit=k.status(); assert audit['health']=='ok',audit
                        finally:k.close()
                    print('PASS reopened independent same-domain commits with exact active count and healthy native audit',flush=True)
            finally:
                server.shutdown();server.server_close();serving.join(5)

async def queued_alias_retarget():
    """Actual extractor delayed while a second alias waits on the same key."""
    from unittest.mock import patch
    import jitk_ladybug as native
    with tempfile.TemporaryDirectory() as folder:
        p=Path(folder); root=p/'originals';root.mkdir()
        first=root/'first.md';second=root/'second.md';alias=root/'alias.md'
        first.write_text('# First\n\nExact first source.\n')
        second.write_text('# Second\n\nUnadmitted second source.\n')
        alias.symlink_to(first)
        k=Kit(p/'db.lbdb',root,'alias-test',True)
        try:
            seam=Seam(k); started=threading.Event();release=threading.Event(); queued=asyncio.Event()
            real_parse=native.parse
            def held_parse(raw,key):
                if key=='first.md':
                    started.set()
                    assert release.wait(10)
                return real_parse(raw,key)
            real_keys=seam.explicit_intake_keys
            def observe_lease(op,args):
                result=real_keys(op,args)
                if args.get('request_id')=='queued-alias':
                    assert ('source','first.md') in result,result
                    queued.set()
                return result
            seam.explicit_intake_keys=observe_lease
            async def scan(source,rid):
                return await seam.invoke_sdk('scan',{'scope':{'project':'alias-test'},'sources':[source],'request_id':rid})
            tasks=[]
            with patch.object(native,'parse',held_parse):
                task=asyncio.create_task(scan('first.md','first-writer'));tasks.append(task)
                try:
                    assert await asyncio.to_thread(started.wait,5)
                    waiting=asyncio.create_task(scan('alias.md','queued-alias'));tasks.append(waiting)
                    await asyncio.wait_for(queued.wait(),3)
                    assert not waiting.done()
                    alias.unlink();alias.symlink_to(second)
                    release.set()
                    original,retargeted=await asyncio.gather(task,waiting)
                    assert original['outcome']=='completed',original
                    assert retargeted['outcome']=='failed' and retargeted['errors'][0]['code']=='source_changed',retargeted
                    assert seam.request('queued-alias') is None,'retargeted alias recorded a durable mutation intent'
                    assert {s['key'] for s in k.list_sources()}=={'first.md'},k.list_sources()
                    assert not k.q("MATCH (n:JNative) WHERE n.sourceKey='second.md' RETURN n.id"),'stale lease admitted second original'
                    print('PASS queued local alias retarget rejected as source_changed before mutation intent; no stale admission',flush=True)
                finally:
                    release.set();await asyncio.gather(*tasks,return_exceptions=True)
            # Verify the facade boundary itself independently of seam preflight.
            with k.intake_connection() as intake:
                intake.intake_source_keys=frozenset({'first.md'})
                rows=intake.scan_batch([second])
                assert len(rows)==1 and rows[0]['status']=='failed' and rows[0]['error']=='source_changed',rows
                assert {s['key'] for s in k.list_sources()}=={'first.md'}
            assert k.status()['health']=='ok'
            print('PASS Kit scan_batch refuses unleased canonical source before native publication',flush=True)
        finally:k.close()

if __name__=='__main__':
    old=os.environ.get('JITK_TEST_PREVIOUS_OWNER')
    if not old:
        native_constraints_and_receipts()
        asyncio.run(queued_alias_retarget())
    asyncio.run(actual_http(Path(old).resolve() if old else None))
