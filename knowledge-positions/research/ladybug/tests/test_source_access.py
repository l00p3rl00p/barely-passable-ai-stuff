"""Real TLS source with existing CLI auth -> same Rust adapter -> native MCP.

Not an impersonation of a managed provider or live private GitHub acceptance.
"""
import asyncio, base64, hashlib, http.server, json, os, shutil, socket, ssl
import subprocess, sys, tempfile, threading
from pathlib import Path
import httpx2 as httpx

HERE=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(HERE))
from jitk_ladybug import Kit
from shared_service import database_binding, token_for
from remote_sources import acquire, AccessFailure
from unittest.mock import patch

async def main():
    assert shutil.which('curl') and shutil.which('openssl') and os.environ.get('JITK_LADYBUG_EXTRACTOR')
    with tempfile.TemporaryDirectory() as d:
        root=Path(d); original=root/'evidence.md'
        original.write_text('# Original evidence\n\nThe amber source checker preserves the exact northern passage.\n')
        expected='sha256:'+hashlib.sha256(original.read_bytes()).hexdigest()
        entered=threading.Event(); released=threading.Event(); deny_original=threading.Event(); reads=[]
        token='Basic '+base64.b64encode(b'local-reader:fixture-password').decode()
        class Handler(http.server.BaseHTTPRequestHandler):
            def log_message(self,*_): pass
            def do_GET(self):
                if self.headers.get('Authorization')!=token or self.path=='/denied.md' or deny_original.is_set():
                    self.send_response(401); self.end_headers(); return
                if self.path!='/evidence.md':
                    self.send_response(404); self.end_headers(); return
                reads.append(self.path)
                if len(reads)==1:
                    entered.set()
                    if not released.wait(10): self.send_response(503); self.end_headers(); return
                data=original.read_bytes(); self.send_response(200)
                self.send_header('Content-Type','text/markdown');self.send_header('Content-Length',str(len(data)));self.end_headers();self.wfile.write(data)
        cert,key=root/'cert.pem',root/'key.pem'
        subprocess.run(['openssl','req','-x509','-nodes','-newkey','rsa:2048','-keyout',str(key),'-out',str(cert),'-days','1','-subj','/CN=localhost','-addext','subjectAltName=DNS:localhost'],check=True,capture_output=True)
        origin=http.server.ThreadingHTTPServer(('127.0.0.1',0),Handler)
        tls=ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER); tls.load_cert_chain(cert,key)
        origin.socket=tls.wrap_socket(origin.socket,server_side=True)
        thread=threading.Thread(target=origin.serve_forever,daemon=True); thread.start()
        try:
            host=f'localhost:{origin.server_port}'; url=f'https://{host}/evidence.md'
            netrc=root/'netrc'; netrc.write_text('machine localhost login local-reader password fixture-password\n'); netrc.chmod(0o600)
            configuration={host:{'argv':['curl','--silent','--show-error','--fail','--proto','=https','--cacert',str(cert),'--netrc-file',str(netrc),'{url}']}}
            env=dict(os.environ,JITK_HOME=d,JITK_DB='access-test',JITK_LADYBUG_REMOTE_HOSTS=host,JITK_LADYBUG_SOURCE_READERS=json.dumps(configuration),JITK_MCP_WORKSPACE='1',SSL_CERT_FILE=str(cert),PYTHONPATH=str(HERE))
            # Actual missing executable failure before parser invocation, not a
            # simulated successful read or a source admission.
            with patch.dict(os.environ,{'JITK_LADYBUG_REMOTE_HOSTS':host,'JITK_LADYBUG_SOURCE_READERS':json.dumps({host:{'argv':['jitk-missing-reader-123','{url}']}})}):
                try:
                    with acquire(url): raise AssertionError('Missing executable yielded bytes')
                except AccessFailure as e: assert e.details['reason']=='source_reader_missing',e.details
            source_root=root/'sources'; source_root.mkdir(); db=root/'databases/access-test/access-test.lbdb'; db.parent.mkdir(parents=True)
            kit=Kit(db,source_root,'access-test'); kit.close()
            legacy=token_for(db,create=True,admission=True)
            with socket.socket() as listener:
                listener.bind(('127.0.0.1',0)); port=listener.getsockname()[1]
            process=subprocess.Popen([sys.executable,'-c','from entrypoint import main; main()','shared-service',str(port)],env=env)
            try:
                endpoint=f'http://127.0.0.1:{port}/mcp'; n=0
                async with httpx.AsyncClient(trust_env=False,timeout=30) as client:
                    for _ in range(100):
                        try:
                            if (await client.post(endpoint)).status_code==401: break
                        except httpx.ConnectError: pass
                        assert process.poll() is None; await asyncio.sleep(.1)
                    else: raise AssertionError('Native service did not start')
                    headers={'Authorization':'Bearer '+token_for(db),'X-JITK-Database-Binding':database_binding(db),'Accept':'application/json, text/event-stream'}
                    async def rpc(method,params):
                        nonlocal n
                        n+=1; i=n
                        reply=await client.post(endpoint,headers=headers,json={'jsonrpc':'2.0','id':i,'method':method,'params':params})
                        assert reply.status_code==200,reply.text
                        result=reply.json(); assert result['id']==i and 'error' not in result,result
                        return result['result']
                    scope={'project':'access-test'}
                    async def call(op,args):
                        return (await rpc('tools/call',{'name':op+'_ladybug','arguments':args}))['structuredContent']
                    args={'scope':scope,'sources':[url],'source_mode':'reference'}
                    # Narrow legacy remote admission does not acquire the owner's CLI rights.
                    owner_token=headers['Authorization']; headers['Authorization']='Bearer '+legacy
                    legacy_read=await call('scan',args)
                    assert legacy_read['data']['receipt']['admitted']==0 and legacy_read['data']['receipt']['failures'][0]['access']['reason']=='http_access_denied',legacy_read
                    headers['Authorization']=owner_token
                    task=asyncio.create_task(call('scan',args))
                    try:
                        assert await asyncio.to_thread(entered.wait,5),'Reader did not reach origin'
                        # Readiness must respond while the same owner is waiting
                        # for a real CLI read. The database operation stays locked.
                        handshake=await asyncio.wait_for(rpc('initialize',{'protocolVersion':'2025-03-26','capabilities':{},'clientInfo':{'name':'readiness-test','version':'1'}}),3)
                        assert handshake['serverInfo']['name']=='just-in-time-knowledge-ladybug'
                        caps=await asyncio.wait_for(call('capabilities',{}),3)
                        assert caps['outcome']=='completed' and caps['data']['remote_sources']['source_access']['configured_readers']
                    finally: released.set()
                    ok=await task
                    assert ok['outcome']=='completed' and ok['data']['receipt']['admitted']>0,ok
                    assert len(reads)==1,reads
                    failed=await call('scan',{'scope':scope,'sources':[f'https://{host}/denied.md'],'source_mode':'reference'})
                    failure=failed['data']['receipt']['failures'][0]
                    assert failed['outcome']=='partial' and failure['error']=='source_inaccessible' and failure['access']['reason']=='source_reader_failed',failed
                    assert failed['data']['receipt']['admitted']==0,failed
                    again=await call('rescan',args); assert again['outcome']=='no_op',again
                    rows=(await call('list_sources',{'scope':scope}))['data']['sources']; assert len(rows)==1 and rows[0]['version']==expected,rows
                    search=await call('search',{'scope':scope,'query':'amber source checker northern passage','method':'ranked'})
                    assert search['data']['results'],search
                    result=await call('resolve',{'scope':scope,'id':search['data']['results'][0]['id']})
                    assert result['outcome']=='completed' and result['data']['source']['version']==expected,result
                    kp=search['data']['results'][0]['id']
                    deny_original.set()
                    try:
                        denied=await call('resolve',{'scope':scope,'id':kp})
                        assert denied['outcome']=='failed' and denied['errors'][0]['code']=='source_inaccessible',denied
                        assert denied['data']['access']['reason']=='source_reader_failed',denied
                        assert 'source' not in denied['data'] and 'bytes_base64' not in denied['data'],denied
                        assert 'fixture-password' not in json.dumps(denied),denied
                        got=await call('get',{'scope':scope,'id':kp})
                        assert got['outcome']=='partial' and got['data']['source_status']=='unverified',got
                        assert got['data']['record']['id']==kp and got['data']['record']['source']['version']==expected,got
                        assert not got['data']['coverage']['complete'],got
                        assert got['data']['record']['native']['value'] is None,got
                        count=await call('answer',{'scope':scope,'question':{'kind':'count','method':'exact','query':kp}})
                        assert count['data']['answer']['value']==1 and count['data']['coverage']['original_freshness']=='not_checked',count
                        answer=await call('answer',{'scope':scope,'question':{'kind':'resolve','id':kp}})
                        assert answer['outcome']=='failed' and answer['errors'][0]['code']=='source_inaccessible',answer
                        assert answer['data']['access']['reason']=='source_reader_failed',answer
                        rows=(await call('list_sources',{'scope':scope}))['data']['sources']
                        assert len(rows)==1 and rows[0]['version']==expected,rows
                    finally: deny_original.clear()
                    restored=await call('resolve',{'scope':scope,'id':kp})
                    assert restored['outcome']=='completed' and restored['data']['source']['version']==expected,restored
                    original.write_text(original.read_text()+'Changed original\n')
                    changed=await call('scan',args); assert changed['outcome']=='partial' and changed['data']['receipt']['failures'][0]['error']=='source_changed',changed
                    assert (await call('list_sources',{'scope':scope}))['data']['sources'][0]['version']==expected
                    refreshed=await call('rescan',args); assert refreshed['outcome']=='completed' and refreshed['data']['receipt']['pruned_records']>0,refreshed
                    new_version='sha256:'+hashlib.sha256(original.read_bytes()).hexdigest()
                    rows=(await call('list_sources',{'scope':scope}))['data']['sources']; assert len(rows)==1 and rows[0]['version']==new_version,rows
                    assert (await call('rescan',args))['outcome']=='no_op'
                    search=await call('search',{'scope':scope,'query':'amber source checker northern passage','method':'ranked'})
                    result=await call('resolve',{'scope':scope,'id':search['data']['results'][0]['id']})
                    assert result['outcome']=='completed' and result['data']['source']['version']==new_version,result
                    print('PASS: real configured authenticated CLI read, exact source digest, no-op rescan, denied source not admitted, source-backed resolution, changed scan refusal, explicit refresh, owner readiness during the read',flush=True)
            finally:
                released.set(); process.terminate(); process.wait(timeout=15)
        finally: origin.shutdown(); origin.server_close(); thread.join(timeout=10)

if __name__=='__main__': asyncio.run(main())
