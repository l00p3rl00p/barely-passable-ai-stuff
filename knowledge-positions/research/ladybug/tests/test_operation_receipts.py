"""Actual native owner/extractor and authenticated wire receipt-latency test.

The original HTTPS fixture is intentionally gated. No fake ledger or mocked
receipt. Baseline uses the previous real implementation, over the same path.
"""
import asyncio
import http.server
import os
from pathlib import Path
import socket
import ssl
import subprocess
import sys
import tempfile
import threading
from time import monotonic

import httpx2 as httpx
HERE=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(HERE))
from jitk_ladybug import Kit
from shared_service import database_binding, token_for
from test_request_concurrency import GatedHandler

class ReceiptHandler(GatedHandler):
    def do_GET(self):
        try: super().do_GET()
        except (BrokenPipeError,ConnectionResetError):
            # The forced owner-kill acceptance intentionally disconnects the
            # provider before the gate releases; not a native test failure.
            pass

async def run(previous=None):
    with tempfile.TemporaryDirectory(prefix='jreceipt-') as d:
        p=Path(d); root=p/'originals'; root.mkdir()
        (root/'seed.md').write_text('# Seed\n\nDurable seed.\n')
        db=p/'databases'/'domain'/'domain.lbdb'; db.parent.mkdir(parents=True)
        k=Kit(db,root,'domain',True)
        try: assert k.scan()['status']=='complete'
        finally: k.close()
        cert,key=p/'cert.pem',p/'key.pem'
        subprocess.run(['openssl','req','-x509','-nodes','-newkey','rsa:2048','-keyout',str(key),'-out',str(cert),'-days','1','-subj','/CN=localhost','-addext','subjectAltName=DNS:localhost'],check=True,capture_output=True)
        server=http.server.ThreadingHTTPServer(('127.0.0.1',0),ReceiptHandler)
        ctx=ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER); ctx.load_cert_chain(cert,key)
        server.socket=ctx.wrap_socket(server.socket,server_side=True)
        server.routes={'/prior.md':(b'# Prior\n\nActual prior original.\n','text/markdown'),
                       '/next.md':(b'# Next\n\nActual blocked original.\n','text/markdown')}
        server.started=threading.Event(); server.release=threading.Event()
        thread=threading.Thread(target=server.serve_forever,daemon=True); thread.start()
        with socket.socket() as sock: sock.bind(('127.0.0.1',0)); port=sock.getsockname()[1]
        owner=Path(previous).resolve() if previous else HERE
        env=dict(os.environ,HOME=d,JITK_HOME=d,JITK_DB='domain',PYTHONPATH=str(owner),
                 JITK_LADYBUG_REMOTE_HOSTS=f'localhost:{server.server_port}',SSL_CERT_FILE=str(cert))
        launcher=[sys.executable,'-c','from entrypoint import main; main()']
        subprocess.run([*launcher,'source-admission-token','create'],cwd=owner,env=env,check=True,capture_output=True)
        proc=subprocess.Popen([*launcher,'shared-service',str(port)],cwd=owner,env=env,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
        tasks=[]
        try:
            endpoint=f'http://127.0.0.1:{port}/mcp'
            binding=database_binding(db); consumer=token_for(db); auth=token_for(db,admission=True)
            scope={'project':'domain'}; n=0
            async with httpx.AsyncClient(trust_env=False,timeout=35) as client:
                for _ in range(150):
                    try:
                        if (await client.post(endpoint)).status_code==401: break
                    except httpx.ConnectError: pass
                    assert proc.poll() is None
                    await asyncio.sleep(.1)
                else: raise AssertionError('native owner not ready')
                async def call(op,args,bearer=auth):
                    nonlocal n
                    n+=1
                    res=await client.post(endpoint,headers={'Authorization':'Bearer '+bearer,'X-JITK-Database-Binding':binding,
                        'Accept':'application/json, text/event-stream'},json={'jsonrpc':'2.0','id':n,'method':'tools/call','params':{'name':op+'_ladybug','arguments':{'scope':scope,**args}}})
                    res.raise_for_status()
                    return res.json()['result']['structuredContent']
                prior={'sources':[f'https://localhost:{server.server_port}/prior.md'],'source_mode':'reference','request_id':'status-audit-caller-request'}
                first=await call('scan',prior); assert first['outcome']=='completed',first
                if not previous:
                    status=await call('status',{'operation_id':prior['request_id']})
                    assert status['data']['status']['state']=='completed',status
                    audit=await call('status',{})
                    audit_id=audit['operation_id']
                    assert audit_id.startswith('status-audit-'),audit
                    collision=await call('scan',{**prior,'request_id':audit_id})
                    assert collision['errors'][0]['code']=='operation_conflict',collision
                    hidden=await call('maintain',{'apply':True,'request_id':prior['request_id']},consumer)
                    assert hidden['errors'][0]['code']=='invalid_input',hidden
                    missing=await call('status',{'operation_id':'status-audit-expired-nonexistent'})
                    assert missing['outcome']=='unknown' and missing['errors'][0]['code']=='unknown_outcome' and missing['operation_id']=='status-audit-expired-nonexistent',missing
                blocked={'sources':[f'https://localhost:{server.server_port}/next.md'],'source_mode':'reference','request_id':'blocking-original'}
                intake=asyncio.create_task(call('scan',blocked)); tasks.append(intake)
                assert await asyncio.to_thread(server.started.wait,8),'actual source did not stall'
                started=monotonic(); replay=asyncio.create_task(call('scan',prior)); tasks.append(replay)
                if previous:
                    ready,_=await asyncio.wait({replay},timeout=2)
                    assert not ready,'baseline unexpectedly returned committed duplicate during held intake'
                    server.release.set()
                    done,duplicate=await asyncio.gather(intake,replay)
                    assert done['outcome']=='completed' and first==duplicate,(done,duplicate)
                    print('BASELINE: committed duplicate waited for blocked intake >=2.0s, returned in %.3fs'%(monotonic()-started),flush=True)
                else:
                    duplicate=await asyncio.wait_for(replay,2)
                    elapsed=monotonic()-started
                    assert duplicate==first and not intake.done(),(duplicate,first)
                    print('CANDIDATE: identical committed receipt retrieved in %.3fs before held source released'%elapsed,flush=True)
                    live=await call('status',{'operation_id':blocked['request_id']})
                    assert live['outcome']=='running' and live['data']['status']['state']=='running',live
                    assert live['data']['status']['queue_wait_ms']>=0
                    denied=await call('status',{'operation_id':blocked['request_id']},consumer)
                    assert denied['outcome']=='failed' and denied['errors'][0]['code']=='invalid_input',denied
                    hidden=await call('maintain',{'apply':True,'request_id':blocked['request_id']},consumer)
                    assert hidden['errors'][0]['code']=='invalid_input',hidden
                    same=await call('scan',blocked)
                    assert same['outcome']=='running' and same['operation_id']==blocked['request_id'],same
                    mismatch=await call('scan',{**blocked,'source_mode':'ingest'})
                    assert mismatch['errors'][0]['code']=='operation_conflict',mismatch
                    # Rescan is a lifecycle-exclusive operation: it must queue
                    # behind active intake even when distinct scans overlap.
                    queued={**prior,'request_id':'queued-exclusive-rescan'}
                    rescan=asyncio.create_task(call('rescan',queued)); tasks.append(rescan)
                    for _ in range(100):
                        q=await call('status',{'operation_id':queued['request_id']})
                        if q.get('data',{}).get('status',{}).get('state')=='queued': break
                        await asyncio.sleep(.01)
                    else: raise AssertionError('queued status never visible')
                    assert q['data']['status']['queue_wait_ms']>=0,q
                    same_queued=await call('rescan',queued)
                    assert same_queued['outcome']=='running' and same_queued['data']['status']['state']=='queued',same_queued
                    diff=await call('rescan',{**queued,'source_mode':'ingest'})
                    assert diff['errors'][0]['code']=='operation_conflict',diff
                    server.release.set()
                    done,rescanned=await asyncio.gather(intake,rescan)
                    assert done['outcome']=='completed' and rescanned['outcome'] in ('completed','no_op'),(done,rescanned)
                    assert await call('scan',blocked)==done
                    assert await call('rescan',queued)==rescanned
                    terminal=await call('status',{'operation_id':queued['request_id']})
                    assert terminal['data']['status']['outcome']==rescanned['outcome'],terminal
                    print('PASS live running/queued status, immediate identical duplicate, conflicting digest, unauthorized receipt, audit-prefixed user ID and expired audit, terminal exact replay',flush=True)
                    # Kill a real owner after its acknowledged native pending
                    # intent is persisted, while the next provider fetch stalls.
                    server.started.clear(); server.release.clear()
                    interrupted={**blocked,'request_id':'interrupted-native-receipt'}
                    pending=asyncio.create_task(call('scan',interrupted)); tasks.append(pending)
                    assert await asyncio.to_thread(server.started.wait,8)
                    running=await call('status',{'operation_id':interrupted['request_id']})
                    assert running['data']['status']['state']=='running',running
                    proc.kill(); proc.wait(timeout=15); server.release.set()
                    await asyncio.gather(pending,return_exceptions=True)
                    # Re-open exactly the same native owner; no synthesized
                    # result or retry after the unconfirmed mutation.
                    from mcp_seam import Seam, _remote_source_authorized
                    k=Kit(db,root,'domain',False,allow_create=False)
                    try:
                        seam=Seam(k,remote_source_enabled=True)
                        token=_remote_source_authorized.set(True)
                        try:
                            state=await seam.invoke_sdk('status',{'scope':scope,'operation_id':interrupted['request_id']})
                            assert state['data']['status']['state']=='unknown' and state['data']['recovery']['action']=='reconcile_native_state',state
                            prior_again=await seam.invoke_sdk('scan',{'scope':scope,**interrupted})
                            assert prior_again['outcome']=='unknown' and prior_again['errors'][0]['code']=='unknown_outcome',prior_again
                            stable=await seam.invoke_sdk('scan',{'scope':scope,**prior})
                            assert stable==first,(stable,first)
                        finally: _remote_source_authorized.reset(token)
                    finally: k.close()
                    print('PASS actual owner interruption/reopen: unknown pending intent; no automatic mutation replay; prior committed exact receipt survives',flush=True)
        finally:
            server.release.set()
            await asyncio.gather(*tasks,return_exceptions=True)
            if proc.poll() is None: proc.terminate(); proc.wait(timeout=20)
            server.shutdown(); server.server_close(); thread.join(timeout=5)
if __name__=='__main__': asyncio.run(run(os.environ.get('JITK_TEST_PREVIOUS_OWNER')))
