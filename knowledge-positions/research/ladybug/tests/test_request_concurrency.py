"""Pinned native engine + real extractor + two simultaneous HTTP MCP clients.

Only the authoritative HTTPS fixture's delivery timing is controlled. No
parser, transaction, receipt or retrieval replacement. Optional previous
source directory runs the identical blocked-source test against the previous
owner to measure the actual lock bottleneck.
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

HERE=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(HERE))
from jitk_ladybug import Kit
from deterministic_enrichment import Worker
from shared_service import database_binding, token_for
from test_remote_html_format import Handler


class GatedHandler(Handler):
    def do_GET(self):
        if self.path=='/next.md':
            self.server.started.set()
            if not self.server.release.wait(30):
                self.send_error(503)
                return
        super().do_GET()


async def actual_requests(previous=None):
    with tempfile.TemporaryDirectory() as folder:
        p=Path(folder); root=p/'originals'; root.mkdir()
        initial='# First\n\nThe sapphire ledger is the original evidence.\n'
        new=b'# Second\n\nThe cobalt ledger is the next original.\n'
        (root/'first.md').write_text(initial)
        db=p/'databases/domain/domain.lbdb'; db.parent.mkdir(parents=True)
        k=Kit(db,root,'domain',True)
        try:
            assert k.scan()['status']=='complete'
            uid=k.q("MATCH (n:JItem) WHERE n.active=true AND n.kind='source' RETURN n.id")[0][0]
            initial_count=k.q('MATCH (n:JItem) WHERE n.active=true RETURN count(n)')[0][0]
            worker=Worker()
            while True:
                state=worker.step(k)['state']
                if state=='idle': break
                assert state=='working',state
        finally: k.close()
        cert,key=p/'cert.pem',p/'key.pem'
        subprocess.run(['openssl','req','-x509','-nodes','-newkey','rsa:2048',
            '-keyout',str(key),'-out',str(cert),'-days','1','-subj','/CN=localhost',
            '-addext','subjectAltName=DNS:localhost'],check=True,capture_output=True)
        server=http.server.ThreadingHTTPServer(('127.0.0.1',0),GatedHandler)
        tls=ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER); tls.load_cert_chain(cert,key)
        server.socket=tls.wrap_socket(server.socket,server_side=True)
        server.routes={'/next.md':(new,'text/markdown')}
        server.started=threading.Event(); server.release=threading.Event()
        serving=threading.Thread(target=server.serve_forever,daemon=True); serving.start()
        with socket.socket() as sock:
            sock.bind(('127.0.0.1',0)); port=sock.getsockname()[1]
        owner=previous or HERE
        env=dict(os.environ,HOME=folder,JITK_HOME=folder,JITK_DB='domain',PYTHONPATH=str(owner),
                    JITK_LADYBUG_REMOTE_HOSTS=f'localhost:{server.server_port}',SSL_CERT_FILE=str(cert))
        executable=os.environ.get('JITK_TEST_EXECUTABLE') if not previous else None
        launcher=[executable] if executable else [sys.executable,'-c','from entrypoint import main; main()']
        subprocess.run([*launcher,'source-admission-token','create'],cwd=owner,env=env,check=True,capture_output=True)
        proc=subprocess.Popen([*launcher,'shared-service',str(port)],cwd=owner,env=env,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
        try:
            endpoint=f'http://127.0.0.1:{port}/mcp'
            binding=database_binding(db); consumer=token_for(db); authorized=token_for(db,admission=True)
            scope={'project':'domain'}; n=0
            async with httpx.AsyncClient(trust_env=False,timeout=35) as writer, httpx.AsyncClient(trust_env=False,timeout=35) as reader:
                for _ in range(150):
                    try:
                        if (await reader.post(endpoint)).status_code==401: break
                    except httpx.ConnectError: pass
                    assert proc.poll() is None
                    await asyncio.sleep(.1)
                else: raise AssertionError('owner not ready')
                async def call(client,token,op,args):
                    nonlocal n
                    n+=1
                    response=await client.post(endpoint,headers={'Authorization':'Bearer '+token,
                        'X-JITK-Database-Binding':binding,'Accept':'application/json, text/event-stream'},
                        json={'jsonrpc':'2.0','id':n,'method':'tools/call','params':{
                        'name':op+'_ladybug','arguments':{'scope':scope,**args}}})
                    response.raise_for_status()
                    return response.json()['result']['structuredContent']
                request={'sources':[f'https://localhost:{server.server_port}/next.md'],
                         'source_mode':'reference','request_id':'native-concurrent-intake'}
                admission=asyncio.create_task(call(writer,authorized,'scan',request))
                try:
                    assert await asyncio.to_thread(server.started.wait,10),'intake never acquired original'
                    started=time.monotonic()
                    resolve=asyncio.create_task(call(reader,consumer,'resolve',{'id':uid}))
                    ranked=asyncio.create_task(call(reader,consumer,'search',{'query':'sapphire ledger','method':'ranked'}))
                    ready,_=await asyncio.wait({resolve,ranked},timeout=2)
                    if previous:
                        assert resolve not in ready,'previous exclusive owner unexpectedly resolved while intake was blocked'
                        assert ranked in ready and ranked.result()['outcome']=='running', 'ranked job must still be waiting'
                        print('BASELINE: neither retrieval finished during two seconds of blocked acquisition',flush=True)
                        server.release.set()
                    else:
                        assert len(ready)==2,'retrieval waited for unrelated intake'
                        assert not admission.done()
                        print(f'CANDIDATE: both exact and ranked retrieval completed in {time.monotonic()-started:.3f}s with intake still blocked',flush=True)
                        pending=await call(reader,authorized,'status',{'operation_id':request['request_id']})
                        assert pending['outcome']=='running' and pending['data']['status']['state']=='running',pending
                        before=await call(reader,consumer,'list_sources',{})
                        assert len(before['data']['sources'])==1,before
                    exact=await resolve; found=await ranked
                    if found['outcome']=='running':
                        cursor=found['data']['pagination']['next_cursor']
                        for _ in range(100):
                            found=await call(reader,consumer,'search',{'query':'sapphire ledger','method':'ranked','options':{'cursor':cursor}})
                            if found['outcome']!='running': break
                            await asyncio.sleep(.05)
                    assert exact['outcome']=='completed' and exact['data']['source']['text']==initial,exact
                    assert found['outcome']=='completed' and found['data']['results'],found
                    versions={'sha256:'+hashlib.sha256(initial.encode()).hexdigest()}
                    if previous: versions.add('sha256:'+hashlib.sha256(new).hexdigest())
                    assert all(r['source']['version'] in versions for r in found['data']['results'])
                    # A live duplicate returns its running ID promptly; a
                    # completed duplicate must replay the exact terminal native receipt.
                    # Different input under the same key always conflicts.
                    duplicate=asyncio.create_task(call(writer,authorized,'scan',request))
                    conflict=asyncio.create_task(call(writer,authorized,'scan',{**request,'source_mode':'ingest'}))
                    server.release.set()
                    first,again,different=await asyncio.gather(admission,duplicate,conflict)
                    if again['outcome']=='running':
                        assert again['operation_id']==request['request_id'] and again['data']['status']['state'] in ('queued','running'),again
                        again=await call(reader,authorized,'scan',request)
                    assert first['outcome']=='completed' and first==again,(first,again)
                    assert different['errors'][0]['code']=='operation_conflict',different
                    after=await call(reader,consumer,'list_sources',{})
                    assert len(after['data']['sources'])==2 and all(s['state']=='admitted' for s in after['data']['sources']),after
                    denied=await call(reader,consumer,'get',{'scope':{'project':'other'},'id':uid})
                    assert denied['errors'][0]['code']=='invalid_scope',denied
                    (root/'first.md').write_text(initial+'Changed.')
                    stale=await call(reader,consumer,'resolve',{'id':uid})
                    assert stale['errors'][0]['code']=='source_changed',stale
                    (root/'first.md').write_text(initial)
                    print('PASS exact original/version, ranked evidence, independent client, mutation replay/conflict, scope and source drift',flush=True)
                finally:
                    server.release.set()
                    await asyncio.gather(admission,return_exceptions=True)
        finally:
            server.release.set()
            proc.terminate(); proc.wait(timeout=20)
            try:
                if 'first' in locals():
                    # Keep the exact original accessible during the restart audit.
                    # The child-only TLS/host settings must also apply to this
                    # direct native consumer.
                    from unittest.mock import patch
                    with patch.dict(os.environ,{'JITK_LADYBUG_REMOTE_HOSTS':env['JITK_LADYBUG_REMOTE_HOSTS'],
                                                  'SSL_CERT_FILE':str(cert)}):
                        k=Kit(db,root,'domain',True,allow_create=False)
                        try:
                            assert k.q('MATCH (n:JItem) WHERE n.active=true RETURN count(n)')[0][0]==initial_count+first['data']['receipt']['admitted']
                            audit=k.status()
                            assert audit['health']=='ok',audit
                            assert k.resolve(uid)['status']=='exact'
                        finally: k.close()
                    print('PASS durable reopen and native audit',flush=True)
            finally:
                server.shutdown(); server.server_close(); serving.join()


async def publication_and_cancellation():
    """Control scheduling only at actual native phase/worker boundaries."""
    from jitk_ladybug import identity, sha
    from mcp_seam import Seam
    from anyio import CancelScope
    with tempfile.TemporaryDirectory() as d:
        base=Path(d); root=base/'originals'; root.mkdir()
        (root/'a.md').write_text('# A\n\n[Read B](b.md)\n')
        b=root/'b.md'; b.write_text('# B\n\nNative original B.\n')
        k=Kit(base/'domain.lbdb',root,'domain',True)
        try:
            assert k.scan('a.md')['status']=='complete'
            link=k.q('MATCH (n:JItem) WHERE n.active=true AND n.hasLink=true RETURN n.id')[0][0]
            uid=identity('domain','b.md','sha256:'+sha(b.read_bytes()),'source','source')
            seam=Seam(k); emitted=threading.Event(); publish=threading.Event()
            finalizing=threading.Event(); finalize=threading.Event()
            real_emit,real_finalize=k.store_observations,k.finalize_scan
            def delayed_emit(*args,**kwargs):
                result=real_emit(*args,**kwargs); emitted.set()
                assert publish.wait(10)
                return result
            def delayed_finalize(*args,**kwargs):
                finalizing.set(); assert finalize.wait(10)
                return real_finalize(*args,**kwargs)
            k.store_observations=delayed_emit; k.finalize_scan=delayed_finalize
            async def call(op,**args):
                return await seam.invoke_sdk(op,{'scope':{'project':'domain'},**args})
            scan=asyncio.create_task(call('scan',sources=['b.md']))
            graph=[]
            try:
                assert await asyncio.to_thread(emitted.wait,5)
                missing=await call('resolve',id=uid)
                assert missing['errors'][0]['code']=='invalid_identity',missing
                publish.set()
                assert await asyncio.to_thread(finalizing.wait,5)
                # The now-published source is retrievable even though links
                # involving other sources have not reached final publication.
                assert (await call('resolve',id=uid))['outcome']=='completed'
                graph=[asyncio.create_task(call('neighbors',id=link)),
                       asyncio.create_task(call('answer',question={'kind':'neighbors','id':link}))]
                done,_=await asyncio.wait(graph,timeout=.15)
                assert not done,'graph completeness answered before finalization'
                finalize.set(); assert (await scan)['outcome']=='completed'
                neighbors,answer=await asyncio.gather(*graph)
                assert any(row['target']==uid for row in neighbors['data']['edges']),neighbors
                assert answer['outcome']=='completed' and answer['data']['coverage']['complete'],answer
            finally:
                publish.set(); finalize.set()
                await asyncio.gather(scan,*graph,return_exceptions=True)
                k.store_observations=real_emit; k.finalize_scan=real_finalize

            # A graph/fidelity-sensitive verification must wait for scan
            # publication, not a separate read-only full audit.
            auditing=threading.Event(); finish_audit=threading.Event()
            real_maintain=k.maintain
            def slow_audit(*args,**kwargs):
                auditing.set(); assert finish_audit.wait(10)
                return real_maintain(*args,**kwargs)
            k.maintain=slow_audit
            audit=asyncio.create_task(call('status'))
            try:
                assert await asyncio.to_thread(auditing.wait,5)
                exact_answer=await asyncio.wait_for(call('answer',question={'kind':'resolve','id':uid}),2)
                assert exact_answer['outcome']=='completed',exact_answer
                verified=await asyncio.wait_for(call('verify',ids=[uid]),2)
                assert verified['outcome']=='completed' and verified['data']['valid'],verified
                finish_audit.set()
                status=await audit
                while status['outcome']=='running':
                    await asyncio.sleep(.05)
                    status=await call('status',operation_id=status['operation_id'])
                assert status['outcome']=='completed' and status['data']['status']['health']=='ok',status
            finally:
                finish_audit.set(); await asyncio.gather(audit,return_exceptions=True)
                await seam.wait_status_jobs(); k.maintain=real_maintain
            # A background Touch 1 batch is a native atomic delta. A reader
            # can resolve and verify committed Touch 0 while preparation waits.
            from mcp_seam import owner_touch1
            preparing=threading.Event(); finish_prepare=threading.Event()
            real_prepare=seam.touch1_worker.prepare
            def slow_prepare(*args,**kwargs):
                result=real_prepare(*args,**kwargs)
                preparing.set(); assert finish_prepare.wait(10)
                return result
            seam.touch1_worker.prepare=slow_prepare
            worker=asyncio.create_task(owner_touch1(k,seam))
            try:
                assert await asyncio.to_thread(preparing.wait,5)
                assert (await asyncio.wait_for(call('resolve',id=uid),2))['outcome']=='completed'
                verified=await asyncio.wait_for(call('verify',ids=[uid]),2)
                assert verified['outcome']=='completed' and verified['data']['valid'],verified
            finally:
                finish_prepare.set()
                worker.cancel(); await asyncio.gather(worker,return_exceptions=True)
                seam.touch1_worker.prepare=real_prepare
            print('PASS exact deterministic answer and selected verification during real audit/Touch 1 preparation',flush=True)

            # Verify cancellation retains a real read transaction, not a
            # mock slot. The native worker itself must own its permit until exit.
            started=threading.Event(); release=threading.Event(); finished=threading.Event()
            original=seam.invoke_snapshot
            def held(op,args):
                try:
                    with k.read_snapshot() as reader:
                        assert reader.q('MATCH (n:JItem) WHERE n.active=true RETURN count(n)')[0][0]>0
                        started.set(); assert release.wait(10)
                        assert reader.resolve(uid)['status']=='exact'
                    return original(op,args)
                finally: finished.set()
            seam.invoke_snapshot=held
            async def exclusive():
                async with seam.exclusive_reads(): return finished.is_set()
            pending=asyncio.create_task(call('resolve',id=uid))
            drain=None
            try:
                assert await asyncio.to_thread(started.wait,5)
                pending.cancel(); await asyncio.sleep(.02); pending.cancel(); await asyncio.sleep(.02)
                assert not pending.done() and not finished.is_set()
                drain=asyncio.create_task(exclusive())
                done,_=await asyncio.wait({drain},timeout=.1)
                assert not done,'exclusive operation entered while native reader still alive'
                release.set()
                result=(await asyncio.gather(pending,return_exceptions=True))[0]
                assert isinstance(result,asyncio.CancelledError)
                assert await drain
            finally:
                release.set(); await asyncio.gather(pending,*([drain] if drain else []),return_exceptions=True)
            # AnyIO cancellation scope similarly must not release the active
            # reader slot before the underlying native work is done.
            started.clear(); release.clear(); finished.clear()
            scope=CancelScope()
            async def anyio_level_cancel():
                with scope: await call('resolve',id=uid)
            pending=asyncio.create_task(anyio_level_cancel()); drain=None
            try:
                assert await asyncio.to_thread(started.wait,5)
                scope.cancel()
                drain=asyncio.create_task(exclusive())
                done,_=await asyncio.wait({drain},timeout=.1)
                assert not done and not finished.is_set()
                release.set(); await pending; assert await drain
            finally:
                release.set(); await asyncio.gather(pending,*([drain] if drain else []),return_exceptions=True)
            seam.invoke_snapshot=original
            assert k.status()['health']=='ok'
            print('PASS unexposed emitter reservations, published source during finalization, complete graph after finalization, repeated cancellation and level cancellation',flush=True)
        finally: k.close()


if __name__=='__main__':
    previous=os.environ.get('JITK_TEST_PREVIOUS_OWNER')
    asyncio.run(actual_requests(Path(previous).resolve() if previous else None))
    if not previous: asyncio.run(publication_and_cancellation())
