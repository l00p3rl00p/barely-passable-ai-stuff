"""Real private-loopback HTTPS origin -> native MCP -> universal Rust extractor.

This is a deterministic local integration test of transport, authorization,
source acquisition and reference-mode retrieval. It does not impersonate
Dropbox or claim live private-provider acceptance.
"""
import asyncio
import hashlib
import http.server
import json
import os
from pathlib import Path
import shutil
import socket
import ssl
import subprocess
import sys
import tempfile
import threading

import httpx2 as httpx

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from jitk_ladybug import Kit
from shared_service import database_binding, token_for


class QuietHandler(http.server.SimpleHTTPRequestHandler):
    def log_message(self, *_):
        pass


async def main():
    binary = shutil.which('jitk-ladybug')
    assert binary and shutil.which('openssl')
    with tempfile.TemporaryDirectory() as d:
        base = Path(d)
        origin = base/'origin'; origin.mkdir()
        text = '# Amaranth Evidence\n\nThe cobalt cartographer verifies the northern passage.\n'
        source = origin/'evidence.md'; source.write_text(text)
        cert, key = base/'certificate.pem', base/'key.pem'
        subprocess.run(['openssl','req','-x509','-nodes','-newkey','rsa:2048',
                        '-keyout',str(key),'-out',str(cert),'-days','1',
                        '-subj','/CN=localhost','-addext','subjectAltName=DNS:localhost'],
                       check=True,capture_output=True)
        server = http.server.ThreadingHTTPServer(('127.0.0.1',0),
                    lambda *args, **kw: QuietHandler(*args, directory=str(origin), **kw))
        tls = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
        tls.load_cert_chain(cert,key)
        server.socket=tls.wrap_socket(server.socket,server_side=True)
        thread=threading.Thread(target=server.serve_forever,daemon=True); thread.start()
        try:
            origin_port=server.server_port
            env=dict(os.environ,JITK_HOME=d,JITK_DB='remote-admission-integration',
                     JITK_LADYBUG_REMOTE_HOSTS=f'localhost:{origin_port}',
                     SSL_CERT_FILE=str(cert))
            root=base/'root'; root.mkdir()
            db=base/'databases/remote-admission-integration/remote-admission-integration.lbdb'
            db.parent.mkdir(parents=True)
            k=Kit(db,root,'remote-admission-integration'); k.close()
            grant=subprocess.run([binary,'source-admission-token','create'],env=env,
                                 check=True,capture_output=True,text=True)
            assert json.loads(grant.stdout)['authorization']=='granted'
            with socket.socket() as sock:
                sock.bind(('127.0.0.1',0)); port=sock.getsockname()[1]
            service=subprocess.Popen([binary,'shared-service',str(port)],env=env)
            try:
                endpoint=f'http://127.0.0.1:{port}/mcp'
                async with httpx.AsyncClient(trust_env=False,timeout=30) as client:
                    for _ in range(100):
                        try:
                            assert (await client.post(endpoint)).status_code==401
                            break
                        except httpx.ConnectError:
                            assert service.poll() is None
                            await asyncio.sleep(.1)
                    else:
                        raise AssertionError('Native service not ready')
                    binding=database_binding(db); consumer=token_for(db); scoped=token_for(db,admission=True)
                    scope={'project':'remote-admission-integration'}
                    url=f'https://localhost:{origin_port}/evidence.md'
                    args={'scope':scope,'sources':[url],'source_mode':'reference'}
                    n=0
                    async def call(token,op,arg):
                        nonlocal n
                        n+=1
                        result=await client.post(endpoint,headers={'Authorization':'Bearer '+token,
                            'X-JITK-Database-Binding':binding,'Accept':'application/json, text/event-stream'},
                            json={'jsonrpc':'2.0','id':n,'method':'tools/call','params':{
                                'name':op+'_ladybug','arguments':arg}})
                        assert result.status_code==200, result.text
                        return result.json()['result']['structuredContent']
                    denied=await call(consumer,'scan',args)
                    assert denied['outcome']=='blocked'
                    ok=await call(scoped,'scan',args)
                    assert ok['outcome']=='completed' and ok['data']['receipt']['admitted']>0,ok
                    again=await call(scoped,'rescan',args)
                    assert again['outcome']=='no_op', again
                    rows=(await call(consumer,'list_sources',{'scope':scope}))['data']['sources']
                    expected_version='sha256:'+hashlib.sha256(source.read_bytes()).hexdigest()
                    assert len(rows)==1 and rows[0]['locator']==url and rows[0]['mode']=='reference'
                    assert rows[0]['version']==expected_version and rows[0]['state']=='admitted'
                    search=await call(consumer,'search',{'scope':scope,'query':'cobalt cartographer northern passage',
                                                       'method':'ranked'})
                    assert search['data']['results'],search
                    top=search['data']['results'][0]
                    resolved=await call(consumer,'resolve',{'scope':scope,'id':top['id']})
                    assert resolved['outcome']=='completed',resolved
                    assert resolved['data']['source']['version']==expected_version, resolved
                    assert 'cobalt cartographer' in resolved['data']['source']['text'],resolved
                    source.write_text(text+'Changed source version\n')
                    changed=await call(scoped,'scan',args)
                    assert changed['outcome']=='partial' and changed['data']['receipt']['failures'][0]['error']=='source_changed',changed
                    assert (await call(consumer,'list_sources',{'scope':scope}))['data']['sources'][0]['version']==expected_version
                    assert (await call(consumer,'rescan',args))['outcome']=='blocked'
                    refreshed=await call(scoped,'rescan',args)
                    assert refreshed['outcome']=='completed' and refreshed['data']['receipt']['pruned_records']>0,refreshed
                    new_version='sha256:'+hashlib.sha256(source.read_bytes()).hexdigest()
                    rows=(await call(consumer,'list_sources',{'scope':scope}))['data']['sources']
                    assert len(rows)==1 and rows[0]['version']==new_version,rows
                    assert (await call(scoped,'rescan',args))['outcome']=='no_op'
                    stale=await call(consumer,'resolve',{'scope':scope,'id':top['id']})
                    assert stale['outcome']!='completed',stale
                    search=await call(consumer,'search',{'scope':scope,'query':'cobalt cartographer northern passage','method':'ranked'})
                    resolved=await call(consumer,'resolve',{'scope':scope,'id':search['data']['results'][0]['id']})
                    assert resolved['outcome']=='completed' and resolved['data']['source']['version']==new_version,resolved
                    print('PASS: actual HTTPS source, authorized native scan and no-op rescan, exact reference version, ranked retrieval, changed scan refusal, explicit refresh and new identity')
                    print('Admitted native records:',ok['data']['receipt']['admitted'])
            finally:
                service.terminate(); service.wait(timeout=15)
        finally:
            server.shutdown(); server.server_close(); thread.join(timeout=10)


if __name__=='__main__':
    asyncio.run(main())
