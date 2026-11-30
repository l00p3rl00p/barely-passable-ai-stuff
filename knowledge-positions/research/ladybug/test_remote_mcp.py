"""Actual TLS source + public MCP operation seam; no mocked extractor or DB."""
import os, tempfile, ssl, subprocess, threading, unittest
from pathlib import Path
from http.server import ThreadingHTTPServer, BaseHTTPRequestHandler
from unittest.mock import patch
from jitk_ladybug import Kit
from mcp_seam import Seam

class RemoteMode(unittest.TestCase):
    def test_remote_reference_and_ingest(self):
        with tempfile.TemporaryDirectory() as td:
            p=Path(td); root=p/'root'; root.mkdir()
            cert=p/'cert.pem'; key=p/'key.pem'
            subprocess.run(['openssl','req','-x509','-newkey','rsa:2048','-nodes','-keyout',str(key),'-out',str(cert),'-days','1','-subj','/CN=localhost','-addext','subjectAltName=DNS:localhost'],check=True,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
            body={'/ref.md':b'# Reference\n\nThe quick brown fox jumped over the lazy dog.\n','/ingest.md':b'# Ingest\n\nThe quick brown fox jumped over the lazy dog.\n'}
            class Handler(BaseHTTPRequestHandler):
                def do_GET(self):
                    self.send_response(200); self.end_headers(); self.wfile.write(body[self.path])
                def log_message(self,*args): pass
            server=ThreadingHTTPServer(('127.0.0.1',0),Handler)
            context=ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER); context.load_cert_chain(cert,key)
            server.socket=context.wrap_socket(server.socket,server_side=True)
            thread=threading.Thread(target=server.serve_forever,daemon=True); thread.start()
            host='localhost:'+str(server.server_port)
            env={'SSL_CERT_FILE':str(cert),'JITK_LADYBUG_REMOTE_HOSTS':host,'JITK_LADYBUG_SOURCE_MODE':'reference','NO_PROXY':'localhost'}
            try:
                with patch.dict(os.environ,env):
                    k=Kit(p/'native.lbdb',root,'fixture',admin=True); s=Seam(k)
                    try:
                        def call(op,**args): return s.invoke(op,{'scope':{'project':'fixture'},**args})
                        ref='https://'+host+'/ref.md'; ing='https://'+host+'/ingest.md'
                        result=call('scan',sources=[ref]); self.assertEqual(result['outcome'],'completed',result)
                        self.assertEqual(result['data']['receipt']['sources'][0]['source_mode'],'reference')
                        result=call('scan',sources=[ing],source_mode='ingest'); self.assertEqual(result['outcome'],'completed',result)
                        self.assertEqual(call('rescan',sources=[ing])['outcome'],'no_op')
                        keys={r[0]:r[1] for r in k.q("MATCH (n:JItem) WHERE n.kind='source' RETURN n.sourceKey,n.id")}
                        ids={key.rsplit('/',1)[-1]:i for key,i in keys.items()}
                        for name,i in ids.items():
                            result=call('resolve',id=i); self.assertEqual(result['outcome'],'completed',result)
                            self.assertEqual(result['data']['source']['text'].encode(),body['/'+name])
                        self.assertEqual(call('get',id=ids['ref.md'])['outcome'],'completed')
                        self.assertEqual(call('verify',ids=[ids['ref.md']])['data']['valid'],True)
                        result=call('search',query='quick brown fox',method='ranked',options={'limit':5})
                        self.assertEqual({x['id'] for x in result['data']['results']},{*ids.values()})
                        self.assertTrue(all(x['evidence'] for x in result['data']['results']))
                        direct=k.search_context('quick brown fox',{'methods':['ranked'],'limit':5})
                        self.assertEqual({x['id'] for x in direct['results']},{*ids.values()})
                        blocked=call('search',query='quick brown fox',method='ranked',options={'limit':5,'remote_limit':0})
                        self.assertFalse(any(x.get('evidence') for x in blocked['data']['results']))
                        self.assertEqual(k.remote_fetches,0)
                        # Independent physical storage inspection, only in test.
                        refkey=next(key for key in keys if key.endswith('/ref.md'))
                        payload=k.q('MATCH (n:JNative) WHERE n.sourceKey=$k RETURN n.payload',k=refkey)[0][0]
                        from native_values import decode
                        self.assertEqual(decode(payload)['storage'],'external-reference-v1'); self.assertNotIn('quick brown fox',str(payload))
                        self.assertEqual(k.q('MATCH (n:JItem) WHERE n.sourceKey=$k AND n.lexical IS NOT NULL RETURN count(n)',k=refkey)[0][0],0)
                        self.assertEqual(list(root.iterdir()),[])
                        self.assertEqual(call('scan',sources=[ref],source_mode='ingest')['outcome'],'partial')
                        body['/ref.md']=b'Modified'
                        stale=call('resolve',id=ids['ref.md']); self.assertEqual(stale['errors'][0]['code'],'source_changed',stale)
                        self.assertEqual(call('rescan',sources=[ref])['outcome'],'partial')
                        checked=call('verify',ids=[ids['ref.md']])
                        self.assertIn({'id':ids['ref.md'],'issue':'source_changed'},checked['data']['findings'])
                        self.assertEqual(k.remote_cache,{})
                    finally: k.close()
            finally: server.shutdown(); server.server_close(); thread.join()

    def test_full_reference_search_coverage(self):
        """Actual HTTPS + native DB, supplied observation fixture at emitter boundary."""
        from jitk_ladybug import sha, identity, dump
        from native_observations import PARSER
        from native_values import encode
        import remote_sources
        with tempfile.TemporaryDirectory() as td:
            p=Path(td); root=p/'root'; root.mkdir()
            cert=p/'cert.pem'; key=p/'key.pem'
            subprocess.run(['openssl','req','-x509','-newkey','rsa:2048','-nodes','-keyout',str(key),'-out',str(cert),'-days','1','-subj','/CN=localhost','-addext','subjectAltName=DNS:localhost'],check=True,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
            bodies={}; requested=[]
            class Handler(BaseHTTPRequestHandler):
                def do_GET(self):
                    requested.append(self.path)
                    self.send_response(200); self.end_headers(); self.wfile.write(bodies[self.path])
                def log_message(self,*args): pass
            server=ThreadingHTTPServer(('127.0.0.1',0),Handler)
            context=ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER); context.load_cert_chain(cert,key)
            server.socket=context.wrap_socket(server.socket,server_side=True)
            thread=threading.Thread(target=server.serve_forever,daemon=True); thread.start()
            host='localhost:'+str(server.server_port)
            try:
                with patch.dict(os.environ,{'SSL_CERT_FILE':str(cert),'JITK_LADYBUG_REMOTE_HOSTS':host,'NO_PROXY':'localhost'}):
                    k=Kit(p/'native.lbdb',root,'fixture',admin=True); s=Seam(k)
                    try:
                        urls=sorted(('https://'+host+'/doc'+str(i)+'.md' for i in range(12)),key=remote_sources.locator)
                        for j,url in enumerate(urls):
                            text='Unique zebraphrase evidence' if j==11 else 'Ordinary unrelated content'
                            raw=text.encode(); bodies[url.split(host)[1]]=raw
                            source=remote_sources.locator(url); version='sha256:'+sha(raw)
                            ident=identity(k.authority,source,version,'native','source')
                            obs={'parser':PARSER,'payload':[{'ordinal':0,'kind':'markdown','payload':dump({'event':{'Text':text},'range':[0,len(raw)]})}],'completion':'complete','diagnostic':None}
                            k.q('CREATE (n:JConfig {id:$id,value:$v})',id='remote:'+source,v=encode({'url':url,'mode':'reference'}))
                            self.assertEqual(k.admit_pending([(ident,source,version,obs,raw)],references={ident:url})[0]['status'],'admitted')
                        requested.clear()
                        def search(**opts):
                            return s.invoke('search',{'scope':{'project':'fixture'},'query':'zebraphrase','method':'ranked','options':{'limit':1,**opts}})
                        r=search(); self.assertEqual(r['outcome'],'completed',r)
                        self.assertEqual(r['data']['coverage']['sources_searched'],12)
                        self.assertEqual(len(requested),12)
                        self.assertEqual(r['data']['results'][0]['source']['url'],urls[-1])
                        self.assertEqual(r['data']['results'][0]['evidence']['text'],'Unique zebraphrase evidence')
                        requested.clear()
                        limited=search(remote_limit=10); self.assertEqual(limited['outcome'],'partial')
                        self.assertEqual(len(requested),10); self.assertEqual(limited['data']['results'],[])
                        self.assertEqual(search(remote_limit=100,batch_size=10)['data']['coverage']['sources_searched'],12)
                        self.assertEqual(search(batch_size=20,limit=150)['outcome'],'completed')
                        requested.clear()
                        many=s.invoke('search',{'scope':{'project':'fixture'},'query':'content','method':'ranked','options':{'limit':1}})
                        self.assertEqual(many['outcome'],'completed'); self.assertTrue(many['data']['coverage']['results_truncated'])
                        self.assertEqual(len(requested),12); self.assertEqual(len(many['data']['results']),1)
                        self.assertEqual(many['data']['coverage']['matching_sources'],11)
                        self.assertEqual(many['data']['coverage']['returned_results'],1)
                    finally: k.close()
            finally: server.shutdown(); server.server_close(); thread.join()
