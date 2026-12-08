"""Real TLS origins, mixed local/remote scope and hard acquisition budget."""
import http.server, os, ssl, subprocess, sys, tempfile, threading
from collections import Counter
from pathlib import Path
sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from jitk_ladybug import Kit
import retrieval
from test_remote_html_format import Handler

class Counted(Handler):
    def do_GET(self):
        with self.server.guard:
            self.server.reads[self.path]+=1
        return super().do_GET()

def main():
    with tempfile.TemporaryDirectory() as folder:
        p=Path(folder); root=p/'originals'; root.mkdir()
        (root/'aaa.md').write_text('# Retrieval signal\nLocal knowledge.\n')
        cert=p/'cert.pem'; key=p/'key.pem'
        subprocess.run(['openssl','req','-x509','-nodes','-newkey','rsa:2048','-keyout',str(key),'-out',str(cert),'-days','1','-subj','/CN=localhost','-addext','subjectAltName=DNS:localhost'],check=True,capture_output=True)
        server=http.server.ThreadingHTTPServer(('127.0.0.1',0),Counted)
        tls=ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER); tls.load_cert_chain(cert,key); server.socket=tls.wrap_socket(server.socket,server_side=True)
        server.routes={f'/{i}.md':(f'# Retrieval signal {i}\nRemote knowledge.\n'.encode(),'text/plain') for i in range(9)}
        server.guard=threading.Lock(); server.reads=Counter()
        thread=threading.Thread(target=server.serve_forever,daemon=True); thread.start()
        os.environ.update(JITK_LADYBUG_REMOTE_HOSTS=f'localhost:{server.server_port}',SSL_CERT_FILE=str(cert))
        k=Kit(p/'index.lbdb',root,'parallel-test',True)
        try:
            k.scan()
            for path in server.routes: k.scan_remote(f'https://localhost:{server.server_port}'+path,'reference')
            def search(readers,budget):
                retrieval.REMOTE_READERS=readers
                k.remote_cache.clear(); k.remote_observation_cache.clear(); k.remote_fetches=0
                server.reads.clear()
                result=retrieval.ranked(k,'retrieval signal',{'limit':20,'remote_limit':budget})
                assert sum(server.reads.values())==budget,(server.reads,budget)
                assert k.remote_fetches==budget,(k.remote_fetches,budget)
                return result['results'],server.reads.copy(),result['coverage']['limitations']
            assert search(1,3)==search(8,3)
            assert search(1,9)==search(8,9)
            server.routes['/0.md']=(b'# Changed','text/plain')
            del server.routes['/1.md']
            a=search(1,9); b=search(8,9)
            assert a==b and 'source_changed' in b[2] and 'source_inaccessible' in b[2],b[2]
            k.remote_cache.clear(); server.reads.clear()
            retrieval.search(k,'retrieval signal','hybrid',{'limit':10,'verification':'candidate'})
            assert not server.reads,server.reads
        finally:
            k.close(); server.shutdown(); server.server_close()
    print('PASS parallel and sequential exact results, remote budget, changed or missing sources, and offline candidate selection')
if __name__=='__main__': main()
