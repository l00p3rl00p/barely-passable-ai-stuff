"""Candidate search must not acquire a remote original, even on exact ID or resonance.

The HTTPS origin, Ladybug database, native extractor and MCP seam are real;
the source is deliberately made unavailable after admission and reinforcement.
"""
import asyncio
import http.server
import os
from pathlib import Path
import ssl
import subprocess
import sys
import tempfile
import threading
from unittest.mock import patch

sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from jitk_ladybug import Kit
from mcp_seam import Seam
from test_remote_html_format import Handler


class CountingHandler(Handler):
    def do_GET(self):
        self.server.reads.append(self.path)
        super().do_GET()


async def exercise(k,server,url):
    admitted=k.scan_remote(url,'reference')
    source=admitted['key']
    iid=k.q("MATCH (n:JItem) WHERE n.sourceKey=$k AND n.kind='source' AND n.active=true RETURN n.id",k=source)[0][0]
    assert k.retrieve(iid,'candidate-test')['status']=='exact'
    assert k.reinforce(iid,'cobalt passage','candidate-test')['status']=='complete'
    k.remote_cache.clear(); k.remote_observation_cache.clear()
    server.reads.clear()
    del server.routes['/evidence.md']
    seam=Seam(k); scope={'project':'candidate-remote'}
    options={'verification':'candidate','limit':10,'source_prefix':source,'kind':'source'}
    for method,query,extra in (
        ('exact',iid,{}),
        ('exact',source,{}),
        ('resonance','cobalt passage',{}),
        ('hybrid',iid,{'methods':['exact','structural']}),
        ('hybrid','cobalt passage',{'methods':['resonance','vector']}),
        ('graph',iid,{'hops':1}),
    ):
        result=await seam.invoke_sdk('search',{'scope':scope,'method':method,'query':query,'options':{**options,**extra}})
        assert not server.reads,(method,'candidate acquired original',server.reads)
        assert result['outcome'] in ('completed','partial'),(method,result)
        assert result['data']['verification']['originals_read'] is False,result
        hits=result['data']['results']
        assert any(hit['id']==iid for hit in hits),(method,result)
        assert all(hit['currency']=='unverified' and hit.get('locator')==url and 'evidence' not in hit for hit in hits),hits
    # Verification remains explicit and actually reads the original.
    unavailable=await seam.invoke_sdk('resolve',{'scope':scope,'id':iid})
    assert unavailable['outcome']!='completed' and server.reads,(unavailable,server.reads)
    server.routes['/evidence.md']=(b'# Evidence\n\nOriginal cobalt passage.\n','text/markdown')
    available=await seam.invoke_sdk('resolve',{'scope':scope,'id':iid})
    assert available['outcome']=='completed' and 'Original cobalt passage.' in available['data']['source']['text'],available


def main():
    with tempfile.TemporaryDirectory() as folder:
        p=Path(folder); cert=p/'cert.pem'; key=p/'key.pem'; root=p/'originals'; root.mkdir()
        subprocess.run(['openssl','req','-x509','-nodes','-newkey','rsa:2048',
                        '-keyout',str(key),'-out',str(cert),'-days','1',
                        '-subj','/CN=localhost','-addext','subjectAltName=DNS:localhost'],
                       check=True,capture_output=True)
        server=http.server.ThreadingHTTPServer(('127.0.0.1',0),CountingHandler)
        tls=ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER); tls.load_cert_chain(cert,key)
        server.socket=tls.wrap_socket(server.socket,server_side=True)
        server.routes={'/evidence.md':(b'# Evidence\n\nOriginal cobalt passage.\n','text/markdown')}
        server.reads=[]
        thread=threading.Thread(target=server.serve_forever,daemon=True); thread.start()
        host=f'localhost:{server.server_port}'
        try:
            with patch.dict(os.environ,{'JITK_LADYBUG_REMOTE_HOSTS':host,'SSL_CERT_FILE':str(cert)}):
                k=Kit(p/'candidate.lbdb',root,'candidate-remote',True)
                try: asyncio.run(exercise(k,server,f'https://{host}/evidence.md'))
                finally: k.close()
        finally:
            server.shutdown(); server.server_close(); thread.join()
    print('PASS candidate reference: exact, resonance, graph and hybrid perform zero original reads; resolve still verifies')

if __name__=='__main__': main()
