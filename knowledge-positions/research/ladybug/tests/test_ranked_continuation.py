"""Actual pinned extractor, HTTPS references, Ladybug and stateless MCP.

Synthetic authoritative fixture originals, not a substitute for production
manuscripts: 303 matching paragraphs across two exact DOCX sources. No parser
or database mocks. Delay only the HTTPS fixture server to exercise slow reads.
"""
import asyncio, hashlib, http.server, os, socket, ssl, subprocess, sys, tempfile, threading, time
from pathlib import Path
from unittest.mock import patch
import httpx2 as httpx
HERE=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(HERE))
from jitk_ladybug import Kit
from mcp_seam import Seam
from deterministic_enrichment import Worker, stats
from shared_service import token_for, database_binding
from test_native_retrieval_formats import package
from test_remote_html_format import Handler

def manuscript(n,start):
    body=''.join(f'<w:p><w:r><w:t>Clouse evidence passage {i} with exact source text.</w:t></w:r></w:p>' for i in range(start,start+n))
    return package('word/document.xml',f'<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body>{body}</w:body></w:document>')

class CountedHandler(Handler):
    def do_GET(self):
        self.server.gets.append(self.path)
        time.sleep(self.server.delay)
        super().do_GET()

async def test():
    with tempfile.TemporaryDirectory() as folder, patch.dict(os.environ,{'JITK_HOME':folder,'HOME':folder,'JITK_LADYBUG_BUFFER_MB':'1024'}):
        p=Path(folder); root=p/'originals'; root.mkdir(); cert=p/'cert.pem'; key=p/'key.pem'
        subprocess.run(['openssl','req','-x509','-nodes','-newkey','rsa:2048','-keyout',str(key),'-out',str(cert),'-days','1','-subj','/CN=localhost','-addext','subjectAltName=DNS:localhost'],check=True,capture_output=True)
        server=http.server.ThreadingHTTPServer(('127.0.0.1',0),CountedHandler)
        tls=ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER); tls.load_cert_chain(cert,key)
        server.socket=tls.wrap_socket(server.socket,server_side=True)
        originals={'/one.docx':manuscript(151,0),'/two.docx':manuscript(152,151)}
        server.routes={path:(raw,'application/octet-stream') for path,raw in originals.items()}
        server.gets=[]; server.delay=0
        threading.Thread(target=server.serve_forever,daemon=True).start()
        os.environ.update(JITK_LADYBUG_REMOTE_HOSTS=f'localhost:{server.server_port}',SSL_CERT_FILE=str(cert))
        db=p/'databases/domain/domain.lbdb'; db.parent.mkdir(parents=True); scope={'project':'domain'}
        process=None
        try:
            k=Kit(db,root,'domain',True)
            try:
                for path in originals: assert k.scan_remote(f'https://localhost:{server.server_port}'+path,'reference')['count']>0
                # Complete existing background work so retrieval-only provider
                # counts cannot include unrelated Touch 1 source acquisition.
                worker=Worker()
                while True:
                    result=worker.step(k)
                    if result['state']=='idle': break
                    assert result['state']=='working',result
                assert stats(k)['pending']==0
                assert k.q('MATCH (n:JNative) WHERE n.sourceText IS NOT NULL RETURN count(n)')==[[0]]
                # Establish direct native ordering and exact evidence on the
                # two actually admitted Office originals.
                seam=Seam(k); request={'scope':scope,'query':'Clouse','method':'ranked','options':{'limit':50}}
                first=seam.invoke('search',request)
                assert first['outcome']=='completed' and len(first['data']['results'])==50,first['errors']
                # Changing selection or admitted source inventory cannot reuse a cursor.
                cursor=first['data']['pagination']['next_cursor']
                wrong=seam.invoke('search',{**request,'query':'different','options':{'cursor':cursor}})
                assert wrong['errors'][0]['code']=='retrieval_cursor_scope_mismatch',wrong
                from retrieval import ranked
                direct=ranked(k,'Clouse',{'limit':50})
                baseline=[r['id'] for r in direct['results']]
                assert baseline==[r['id'] for r in first['data']['results']]
                # Optional exact previous source benchmark; never use this in
                # place of real native admission or current retrieval.
                legacy=os.environ.get('JITK_TEST_PREVIOUS_RETRIEVAL')
                if legacy:
                    previous={}; exec(compile(Path(legacy).read_bytes(),legacy,'exec'),previous)
                    for count in (20,50,57):
                        measurements=[]
                        for method in (previous['ranked'],ranked):
                            k.remote_cache.clear(); k.remote_observation_cache.clear(); k.remote_fetches=0
                            calls=[]; original=k.q
                            def counted(query,**params): calls.append(query); return original(query,**params)
                            k.q=counted; started=time.monotonic()
                            try: data=method(k,'Clouse',{'limit':count})
                            finally: k.q=original
                            measurements.append((data,round(time.monotonic()-started,4),len(calls)))
                        assert [r['id'] for r in measurements[0][0]['results']]==[r['id'] for r in measurements[1][0]['results']]
                        print('Comparison',count,'old/new seconds & native calls:',[(m[1],m[2]) for m in measurements],flush=True)
            finally: k.close()
            server.gets.clear(); server.delay=2.0  # slower than the initial job wait even with parallel reads
            with socket.socket() as sock: sock.bind(('127.0.0.1',0)); port=sock.getsockname()[1]
            env=dict(os.environ,JITK_DB='domain',PYTHONPATH=str(HERE))
            process=subprocess.Popen([sys.executable,'-c','from entrypoint import main; main()','shared-service',str(port)],env=env)
            endpoint=f'http://127.0.0.1:{port}/mcp'
            async with httpx.AsyncClient(trust_env=False,timeout=8) as client:
                for _ in range(100):
                    try:
                        if (await client.post(endpoint)).status_code==401: break
                    except httpx.ConnectError: pass
                    assert process.poll() is None; await asyncio.sleep(.1)
                else: raise AssertionError('not ready')
                headers={'Authorization':'Bearer '+token_for(db),'X-JITK-Database-Binding':database_binding(db),'Accept':'application/json, text/event-stream'}
                seq=0; sizes=[]
                async def call(args,name='search_ladybug'):
                    nonlocal seq
                    seq+=1
                    response=await client.post(endpoint,headers=headers,json={'jsonrpc':'2.0','id':seq,'method':'tools/call','params':{'name':name,'arguments':args}})
                    response.raise_for_status(); sizes.append(len(response.content)); return response.json()['result']['structuredContent']
                async def ready(args):
                    started=time.monotonic(); result=await call(args); ack=time.monotonic()-started
                    assert result['outcome']=='running' and ack<2.5,(ack,result['outcome'],result.get('errors'))
                    cursor=result['data']['pagination']['next_cursor']; assert cursor==result['operation_id']
                    again=await call(args); assert again['operation_id']==cursor
                    for _ in range(100):
                        result=await call({**args,'options':{**args.get('options',{}),'cursor':cursor}})
                        if result['outcome']!='running': break
                        await asyncio.sleep(.1)
                    assert result['outcome']=='completed',result.get('errors')
                    return result,ack
                default={'scope':scope,'query':'Clouse','method':'ranked'}
                first,ack=await ready(default)
                assert len(first['data']['results'])==50 and first['data']['coverage']['matching_positions']==303
                assert [r['id'] for r in first['data']['results']]==baseline
                assert len(server.gets)==2,server.gets
                results=list(first['data']['results']); offsets=[0]; next_times=[]
                page=first
                while page['data']['pagination']['has_more']:
                    cursor=page['data']['pagination']['next_cursor']; t=time.monotonic()
                    page=await call({**default,'options':{'cursor':cursor}})
                    next_times.append(time.monotonic()-t)
                    assert page['outcome']=='completed',page.get('errors')
                    offsets.append(page['data']['pagination']['offset'])
                    results.extend(page['data']['results'])
                assert len(results)==len({r['id'] for r in results})==303
                assert offsets==[0,50,100,150,200,250,300],offsets
                assert len(server.gets)==2,server.gets
                assert all(r['currency']=='exact' and r['evidence']['source_sha256'] in {hashlib.sha256(x).hexdigest() for x in originals.values()} for r in results)
                # Same ready cursor is repeatable with no new source reads.
                first_cursor=first['data']['pagination']['next_cursor']
                repeated=await call({**default,'options':{'cursor':first_cursor}})
                assert [r['id'] for r in repeated['data']['results']]==[r['id'] for r in results[50:100]]
                assert len(server.gets)==2
                # Discover and call the actual native extension over the same HTTP MCP.
                discovery=await client.post(endpoint,headers=headers,json={'jsonrpc':'2.0','id':900,'method':'tools/list','params':{}})
                discovery.raise_for_status()
                exposed={t['name']:t['inputSchema'] for t in discovery.json()['result']['tools']}
                assert 'native_working_set_ladybug' in exposed
                assert 'cursor' in exposed['search_ladybug']['properties']['options']['properties']
                ids=[r['id'] for r in results]
                work=await call({'scope':scope,'ids':ids[:50],'compare_ids':ids[25:75],
                    'group_by':'source','include_graph':True,'limit':200},'native_working_set_ladybug')
                assert work['outcome'] in ('completed','partial'),work['errors']
                data=work['data']
                assert data['comparison']['intersection']==25 and data['comparison']['left_only']==25
                assert data['comparison']['right_only']==25 and data['coverage']['matched']==75
                assert sum(g['count'] for g in data['groups'])==75
                assert len(server.gets)==2
                print('PASS MCP tools/list and native working-set call: 75 unique IDs, 25 intersection, no original GET')
                for count in (20,50,57,200):
                    n=len(server.gets)
                    got,_=await ready({**default,'options':{'limit':count}})
                    assert len(got['data']['results'])==count,(count,got['data']['pagination'])
                    assert len(server.gets)==n+2,server.gets
                invalid=await call({**default,'options':{'limit':201}})
                assert invalid['errors'][0]['code']=='invalid_input',invalid
                invalid=await call({**default,'options':{'cursor':'not-a-real-cursor'}})
                assert invalid['errors'][0]['code']=='retrieval_cursor_expired',invalid
                print(f'PASS native MCP 303 unique exact KPs, 50 default, 20/50/57/200 requested, 201 refused; first running ack {ack:.3f}s; max continuation {max(next_times):.3f}s; max actual HTTP response {max(sizes)} bytes; two original GETs per search and zero per continuation')
                print('Native initial phase timings:',first['data']['timings'])
                binary=os.environ.get('JITK_TEST_INSTALLED_BIN')
                if binary:
                    from install_probe import probe
                    n=len(server.gets)
                    with patch.dict(os.environ,{'JITK_DB':'domain'}):
                        await probe(binary,str(port))
                    assert len(server.gets)==n+2,server.gets
                    print('PASS installed stdio proxy/probe polls one slow native search, no duplicate source GETs')

            process.terminate(); process.wait(timeout=30); process=None
            server.delay=0
            k=Kit(db,root,'domain',True)
            try:
                seam=Seam(k); first=seam.invoke('search',default)
                cursor=first['data']['pagination']['next_cursor']
                server.routes['/three.docx']=(manuscript(1,303),'application/octet-stream')
                assert k.scan_remote(f'https://localhost:{server.server_port}/three.docx','reference')['count']>0
                invalid=seam.invoke('search',{**default,'options':{'cursor':cursor}})
                assert invalid['errors'][0]['code']=='retrieval_snapshot_changed',invalid
                print('PASS continuation refused after actual admitted source inventory changed')
            finally: k.close()
        finally:
            if process:
                process.terminate(); process.wait(timeout=30)
            server.shutdown(); server.server_close()

if __name__=='__main__': asyncio.run(test())
