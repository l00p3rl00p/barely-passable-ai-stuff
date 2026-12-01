"""Exact, deterministic HTTPS integration for native URL format selection.

The origin is an isolated local TLS server, not a stand-in for any public
documentation provider. Official live origins are exercised separately.
"""
import hashlib
import http.server
import os
from pathlib import Path
import socket
import ssl
import subprocess
import sys
import tempfile
import threading

sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from jitk_ladybug import Kit
import remote_sources as remote

HTML=b'<!doctype html><html><head><title>Native route</title></head><body><h1>Transaction evidence</h1><p>One original source.</p></body></html>'

class Handler(http.server.BaseHTTPRequestHandler):
    def log_message(self,*_): pass
    def do_GET(self):
        if self.path not in self.server.routes:
            self.send_error(404); return
        body,kind=self.server.routes[self.path]
        self.send_response(200)
        if kind is not None: self.send_header('Content-Type',kind)
        self.send_header('Content-Length',str(len(body)))
        self.end_headers(); self.wfile.write(body)

def main():
    with tempfile.TemporaryDirectory() as folder:
        p=Path(folder); cert=p/'cert.pem'; key=p/'key.pem'; root=p/'empty'; root.mkdir()
        subprocess.run(['openssl','req','-x509','-nodes','-newkey','rsa:2048',
                        '-keyout',str(key),'-out',str(cert),'-days','1',
                        '-subj','/CN=localhost','-addext','subjectAltName=DNS:localhost'],
                       check=True,capture_output=True)
        server=http.server.ThreadingHTTPServer(('127.0.0.1',0),Handler)
        tls=ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER); tls.load_cert_chain(cert,key)
        server.socket=tls.wrap_socket(server.socket,server_side=True)
        server.routes={'/documentation/':(HTML,'text/html; charset=utf-8'),
                       '/legacy':(HTML,'text/html'),
                       '/plain':(b'Literal text without a filename suffix.','text/plain'),
                       '/explicit.md':(b'# Existing explicit suffix\n\nDo not reinterpret.', 'text/html'),
                       '/unknown-header':(b'No media type; exact existing text.',None)}
        thread=threading.Thread(target=server.serve_forever,daemon=True); thread.start()
        from unittest.mock import patch
        with patch.dict(os.environ,{'JITK_LADYBUG_REMOTE_HOSTS':f'localhost:{server.server_port}',
                                     'SSL_CERT_FILE':str(cert)}):
            url=lambda path:f'https://localhost:{server.server_port}'+path
            k=Kit(p/'source.lbdb',root,'html-format-test',True)
            try:
                # Explicitly reproduce old release selection for an existing
                # extensionless HTML reference: its IDs/digest remain readable.
                legacy=k.scan_remote(url('/legacy'),'reference',parser_hint=None)
                assert legacy['count']==2
                legacy_id=k.q("MATCH (n:JItem) WHERE n.sourceKey=$k AND n.kind='source' RETURN n.id",k=legacy['key'])[0][0]
                fresh=k.scan_remote(url('/documentation/'),'reference')
                assert fresh['count']>2
                fresh_id=k.q("MATCH (n:JItem) WHERE n.sourceKey=$k AND n.kind='source' RETURN n.id",k=fresh['key'])[0][0]
                plain=k.scan_remote(url('/plain'),'reference')
                explicit=k.scan_remote(url('/explicit.md'),'reference')
                unknown=k.scan_remote(url('/unknown-header'),'reference')
                assert plain['count']==2 and explicit['count']>2 and unknown['count']==2
                rows={r['key']:r for r in k.list_sources()}
                assert 'parser_hint' not in rows[legacy['key']]
                assert 'parser_hint' not in rows[explicit['key']]
                assert 'parser_hint' not in rows[plain['key']]
                assert 'parser_hint' not in rows[unknown['key']]
                row=rows[fresh['key']]
                assert row['parser_hint']=='html' and row['locator']==url('/documentation/')
                assert row['key']==remote.locator(row['locator']) and not row['key'].endswith('.html')
                assert row['version']=='sha256:'+hashlib.sha256(HTML).hexdigest()
                assert k.q('MATCH (n:JNativeChunk) RETURN count(n)')==[[0]]
                assert all(v[0] is None for v in k.q('MATCH (n:JNative) RETURN n.sourceText'))
                assert not list(root.iterdir())
                k.remote_cache.clear(); k.remote_observation_cache.clear()
                # Header changes alone must not change the previously pinned
                # parser interpretation or override the original digest.
                server.routes['/documentation/']=(HTML,'text/plain')
                assert k.scan_remote(url('/documentation/'),'reference')['status']=='unchanged'
                assert k.native_observation(fresh_id)['payload'][0]['kind']=='tree_sitter'
                assert k.native_observation(legacy_id)['payload'][0]['kind']=='text'
                assert k.resolve(fresh_id)['status']=='exact'
                assert not k.verify_record(fresh_id),k.verify_record(fresh_id)
                assert not k.verify_record(legacy_id),k.verify_record(legacy_id)
                # Rebuild from a source inventory: existing no-hint references
                # keep the legacy path; HTML references preserve their pinned hint.
                new=Kit(p/'rebuild.lbdb',root,'html-format-test',True)
                try:
                    for prior in (rows[legacy['key']],row):
                        r=new.scan_remote(prior['locator'],prior['mode'],parser_hint=prior.get('parser_hint'))
                        assert r['count']==prior['count'] and r['key']==prior['key']
                    assert new.get(fresh_id)['id']==fresh_id
                    assert new.get(legacy_id)['id']==legacy_id
                    assert new.native_observation(fresh_id)['payload'][0]['kind']=='tree_sitter'
                    assert new.native_observation(legacy_id)['payload'][0]['kind']=='text'
                finally: new.close()
                assert k.scan_remote(url('/legacy'),'reference')['status']=='unchanged'
                server.routes['/documentation/']=(HTML+b'<!-- changed -->','text/html')
                try: k.scan_remote(url('/documentation/'),'reference')
                except ValueError as e: assert str(e)=='source_changed'
                else: raise AssertionError('Changed original bytes reused admitted version')
                k.remote_cache.clear(); k.remote_observation_cache.clear()
                assert k.resolve(fresh_id)['status']=='source_changed'
                print('PASS: extensionless HTML uses existing universal extractor; canonical URL/key/hash unchanged; declared type only; legacy replay and rebuild exact; reference digest enforced')
                print('HTML native records:',fresh['count'],'legacy text records:',legacy['count'])
            finally:
                k.close(); server.shutdown(); server.server_close(); thread.join(timeout=10)

if __name__=='__main__':
    main()
