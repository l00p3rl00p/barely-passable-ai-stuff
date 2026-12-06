"""Changed reference lifecycle through real TLS and the native extractor/writer.

The immutable-URL case uses a controlled acquisition fixture, not live GitHub.
All database projections and evidence checks use the existing native Kit.
"""
import hashlib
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
import remote_sources as remote
from test_remote_html_format import Handler

def digest(raw):
    return 'sha256:'+hashlib.sha256(raw).hexdigest()

def main():
    with tempfile.TemporaryDirectory() as folder:
        p=Path(folder); cert=p/'cert.pem'; key=p/'key.pem'; root=p/'originals'; root.mkdir()
        subprocess.run(['openssl','req','-x509','-nodes','-newkey','rsa:2048',
                        '-keyout',str(key),'-out',str(cert),'-days','1',
                        '-subj','/CN=localhost','-addext','subjectAltName=DNS:localhost'],
                       check=True,capture_output=True)
        server=http.server.ThreadingHTTPServer(('127.0.0.1',0),Handler)
        tls=ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER); tls.load_cert_chain(cert,key)
        server.socket=tls.wrap_socket(server.socket,server_side=True)
        old=b'# Evidence\n\nOriginal cobalt passage.\n'; new=b'# Evidence\n\nRevised amber passage.\n'
        server.routes={'/evidence.md':(old,'text/markdown')}
        thread=threading.Thread(target=server.serve_forever,daemon=True); thread.start()
        host=f'localhost:{server.server_port}'; url=f'https://{host}/evidence.md'
        with patch.dict(os.environ,{'JITK_LADYBUG_REMOTE_HOSTS':host+',raw.githubusercontent.com',
                                     'SSL_CERT_FILE':str(cert)}):
            k=Kit(p/'refresh.lbdb',root,'refresh-test',True)
            try:
                local=b'# Independent\n\nLocal original survives.\n'
                (root/'local.md').write_bytes(local)
                k.scan('local.md')
                def source_id(source):
                    return k.q("MATCH (n:JItem) WHERE n.sourceKey=$k AND n.kind='source' AND n.active=true RETURN n.id",k=source)[0][0]
                local_id=source_id('local.md')
                initial=k.rescan_remote_many([url],'reference')
                assert initial['status']=='complete' and initial['results'][0]['status']=='admitted',initial
                source=remote.locator(url); original_id=source_id(source)
                assert k.resolve(original_id)['status']=='exact'
                assert k.enrich(original_id,digest(old),'discovery','Original passage evidence accepted.',original_id,'old-op','Original content','Original cobalt passage.')['status']=='complete'
                assert k.enrich(local_id,digest(local),'discovery','Cross-source evidence accepted.',original_id,'cross-op','Original content','Original cobalt passage.')['status']=='complete'
                assert k.enrich(local_id,digest(local),'discovery','Independent evidence accepted.',local_id,'local-op','Local content','Local original survives.')['status']=='complete'
                prior=k.events()
                # Remote source acquisition failure must leave the old receipt and
                # all accepted findings, including cross-source evidence, intact.
                del server.routes['/evidence.md']
                failed=k.rescan_remote_many([url],'reference')
                assert failed['status']=='partial' and failed['results'][0]['status']=='failed',failed
                assert source_id(source)==original_id and k.events()==prior
                assert next(r for r in k.list_sources() if r['key']==source)['version']==digest(old)
                server.routes['/evidence.md']=(new,'text/markdown')
                # Fault injection at the real parse boundary: no publication of
                # a digest without a complete source-native observation.
                with patch.object(remote.DirectRead,'parse',side_effect=ValueError('fixture_parse_failure')):
                    failed=k.rescan_remote_many([url],'reference')
                assert failed['status']=='partial' and failed['results'][0]['error']=='fixture_parse_failure',failed
                assert source_id(source)==original_id and k.events()==prior
                assert next(r for r in k.list_sources() if r['key']==source)['version']==digest(old)
                try: k.scan_remote(url,'reference')
                except ValueError as e: assert str(e)=='source_changed'
                else: raise AssertionError('ordinary scan accepted changed content')
                refreshed=k.rescan_remote_many([url],'reference')
                assert refreshed['status']=='partial',refreshed
                assert refreshed['unresolved_findings']==['cross-op','old-op'],refreshed
                assert refreshed['pruned_records']==initial['results'][0]['count'] and refreshed['pruned_observations']==1,refreshed
                assert not refreshed['prune_blocked_sources'],refreshed
                next_id=source_id(source)
                assert next_id!=original_id and k.resolve(next_id)['status']=='exact'
                assert k.source_position(original_id) is None
                rows=[r for r in k.list_sources() if r['key']==source]
                assert len(rows)==1 and rows[0]['version']==digest(new),rows
                assert k.q('MATCH (n:JItem) WHERE n.sourceKey=$k RETURN count(n)',k=source)==[[rows[0]['count']]]
                retained=k.retained_entries()
                assert set(retained)=={'old-op','cross-op'},retained
                assert retained['old-op'][0]['id']==original_id
                assert retained['old-op'][0]['version']==digest(old)
                assert retained['old-op'][1][original_id]['context'] is None
                assert {f['operation_id'] for f in k.get(local_id)['findings']}=={'local-op'}
                assert len(k.events())==len(prior),k.events()
                unchanged=k.rescan_remote_many([url],'reference')
                assert unchanged['status']=='complete' and unchanged['results'][0]['status']=='unchanged',unchanged
                # Return to the exact old original: prove exact old evidence can
                # be restored without an invented cross-version equivalence.
                server.routes['/evidence.md']=(old,'text/markdown')
                restored=k.rescan_remote_many([url],'reference')
                assert restored['status']=='complete' and restored['relinked_findings']==['cross-op','old-op'],restored
                assert source_id(source)==original_id and not k.retained_entries()
                assert {f['operation_id'] for f in k.get(local_id)['findings']}=={'cross-op','local-op'}
                # Interrupted after native publication, before retirement.
                # Reopen the same database so recovery depends on native state.
                server.routes['/evidence.md']=(new,'text/markdown')
                with patch.object(k,'finish_rescan',side_effect=RuntimeError('interrupted_after_publication')):
                    try: k.rescan_remote_many([url],'reference')
                    except RuntimeError as error: assert str(error)=='interrupted_after_publication'
                    else: raise AssertionError('publication interruption not reached')
                assert k.source_position(original_id) is not None
                k.close(); k=Kit(p/'refresh.lbdb',root,'refresh-test',True)
                retry=k.rescan_remote_many([url],'reference')
                assert retry['status']=='partial' and retry['results'][0]['status']=='unchanged',retry
                assert retry['unresolved_findings']==['cross-op','old-op'] and retry['pruned_records']>0,retry
                assert k.source_position(original_id) is None
                assert set(k.retained_entries())=={'cross-op','old-op'}
                # Interrupted after retirement but before exact retained replay.
                server.routes['/evidence.md']=(old,'text/markdown')
                with patch.object(k,'reconcile_lifecycle',side_effect=RuntimeError('interrupted_after_prune')):
                    try: k.rescan_remote_many([url],'reference')
                    except RuntimeError as error: assert str(error)=='interrupted_after_prune'
                    else: raise AssertionError('prune interruption not reached')
                k.close(); k=Kit(p/'refresh.lbdb',root,'refresh-test',True)
                retry=k.rescan_remote_many([url],'reference')
                assert retry['status']=='complete' and retry['relinked_findings']==['cross-op','old-op'],retry
                assert not k.retained_entries() and source_id(source)==original_id
                # Failure after native emission, before publication. Return to
                # the original digest and clean the abandoned candidate.
                server.routes['/evidence.md']=(new,'text/markdown')
                def abort_publication(pending,results=None,references=None):
                    k.store_observations(pending,references)
                    raise ValueError('interrupted_after_emission')
                with patch.object(k,'admit_pending',side_effect=abort_publication):
                    failed=k.rescan_remote_many([url],'reference')
                assert failed['status']=='partial' and source_id(source)==original_id,failed
                assert k.q('MATCH (n:JNative) WHERE n.sourceKey=$k RETURN count(n)',k=source)==[[2]]
                server.routes['/evidence.md']=(old,'text/markdown')
                retry=k.rescan_remote_many([url],'reference')
                assert retry['status']=='complete' and retry['pruned_observations']==1,retry
                assert k.q('MATCH (n:JItem) WHERE n.sourceKey=$k AND n.active=false RETURN count(n)',k=source)==[[0]]
                assert {f['operation_id'] for f in k.get(local_id)['findings']}=={'cross-op','local-op'}
                # A surviving remote owner can be inaccessible during detach.
                # It must retain its actual original finding and old endpoint
                # until a subsequent explicit rescan can reconcile them.
                owner_url=f'https://{host}/owner.md'; owner=b'# Owner\n\nOther original.\n'
                server.routes['/owner.md']=(owner,'text/markdown')
                assert k.scan_remote(owner_url,'reference')['status']=='admitted'
                owner_id=source_id(remote.locator(owner_url))
                assert k.enrich(owner_id,digest(owner),'discovery','Remote owner evidence accepted.',original_id,'remote-cross','Original content','Original cobalt passage.')['status']=='complete'
                k.close(); k=Kit(p/'refresh.lbdb',root,'refresh-test',True)
                server.routes['/evidence.md']=(new,'text/markdown')
                del server.routes['/owner.md']
                blocked=k.rescan_remote_many([url],'reference')
                assert blocked['status']=='partial' and blocked['prune_blocked_sources']==[source],blocked
                assert 'remote-cross' in blocked['unresolved_findings'] and k.source_position(original_id) is not None
                assert any(e['finding']['operation_id']=='remote-cross' and e['id']==owner_id for e in k.events())
                server.routes['/owner.md']=(owner,'text/markdown')
                retry=k.rescan_remote_many([url],'reference')
                assert retry['status']=='partial' and not retry['prune_blocked_sources'],retry
                assert set(k.retained_entries())=={'cross-op','old-op','remote-cross'} and k.source_position(original_id) is None
                assert not k.get(owner_id)['findings']
                # A changed response for an immutable raw commit pin is a
                # deliberate negative acquisition fixture; it must fail closed.
                pinned='https://raw.githubusercontent.com/org/repo/'+'a'*40+'/file.md'
                assert remote.immutable_locator(pinned) and not remote.immutable_locator(url)
                with patch.object(remote,'direct_https',return_value=(old,'text/markdown')):
                    pin=k.rescan_remote_many([pinned],'reference')
                assert pin['status']=='complete',pin
                with patch.object(remote,'direct_https',return_value=(new,'text/markdown')):
                    rejected=k.rescan_remote_many([pinned],'reference')
                assert rejected['status']=='partial' and rejected['results'][0]['error']=='source_changed',rejected
                assert next(r for r in k.list_sources() if r['locator']==pinned)['version']==digest(old)
                escaped='https://raw.githubusercontent.com/org/repo/%61'+'a'*39+'/file.md'
                assert remote.immutable_locator(escaped)
                with patch.object(remote,'direct_https',return_value=(old,'text/markdown')):
                    assert k.rescan_remote_many([escaped],'reference')['status']=='complete'
                with patch.object(remote,'direct_https',return_value=(new,'text/markdown')):
                    rejected=k.rescan_remote_many([escaped],'reference')
                assert rejected['status']=='partial' and rejected['results'][0]['error']=='source_changed',rejected
                assert next(r for r in k.list_sources() if r['locator']==escaped)['version']==digest(old)
                print('PASS: initial admission, unchanged rescan, acquisition/parse failure preserved receipt, changed scan refused, explicit refresh retained qualified old and cross-source evidence, original restored exactly, interrupted emission/publication/replay recover, unavailable dependant blocks prune, immutable and percent-encoded commit pins rejected')
            finally:
                k.close(); server.shutdown(); server.server_close(); thread.join(timeout=10)

if __name__=='__main__': main()
