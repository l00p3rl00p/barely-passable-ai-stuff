"""JITK-PUB-001: identity, destination policy and actual local TLS transport.

The local fixture is not a live public-source or native admission acceptance.
"""
from concurrent.futures import ThreadPoolExecutor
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
import time
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import remote_sources
from remote_sources import AccessFailure, DestinationBoundHTTPS, acquire, direct_https, locator, owner_reader, public_address


class PublicHTTPSLocatorTests(unittest.TestCase):
    def test_unlisted_public_original_has_canonical_identity(self):
        url = 'https://www.rfc-editor.org/rfc/rfc9110.html'
        with patch.dict(os.environ, {'JITK_LADYBUG_REMOTE_HOSTS': ''}):
            self.assertEqual(locator(url), 'remote/' + hashlib.sha256(url.encode()).hexdigest() + '/rfc9110.html')

    def test_credential_bearing_and_non_https_locators_still_refused(self):
        with patch.dict(os.environ, {'JITK_LADYBUG_REMOTE_HOSTS': 'www.rfc-editor.org'}):
            for url in (
                'https://user:secret@www.rfc-editor.org/rfc/rfc9110.html',
                'https://www.rfc-editor.org/rfc/rfc9110.html?token=secret',
                'https://www.rfc-editor.org/rfc/rfc9110.html#section',
                'https://www.rfc-editor.org/rfc/rfc9110.html?',
                'https://www.rfc-editor.org/rfc/rfc9110.html#',
                'https://@www.rfc-editor.org/rfc/rfc9110.html',
                'https://www.rfc-editor.org\\@localhost/rfc/rfc9110.html',
                'http://www.rfc-editor.org/rfc/rfc9110.html',
            ):
                with self.subTest(url=url), self.assertRaises(AccessFailure):
                    locator(url)

    def test_address_classifier(self):
        for address in ('127.0.0.1','10.0.0.1','172.16.1.2','192.168.1.2','169.254.169.254',
                        '100.64.0.1','0.0.0.0','224.0.0.1','240.0.0.1','192.0.2.1',
                        '::1','::','fe80::1','fc00::1','ff02::1','::ffff:127.0.0.1',
                        '2002:0a00:0001::1','2001::1','64:ff9b::a00:1',
                        'fec0::1','fedf::1','feff::1'):
            with self.subTest(address=address): self.assertFalse(public_address(address))
        for address in ('8.8.8.8','1.1.1.1','2606:4700:4700::1111'):
            with self.subTest(address=address): self.assertTrue(public_address(address))

    def test_mixed_dns_answers_and_former_public_host_approval_do_not_grant_private_access(self):
        addresses=[(socket.AF_INET,socket.SOCK_STREAM,socket.IPPROTO_TCP,'',('8.8.8.8',443)),
                   (socket.AF_INET,socket.SOCK_STREAM,socket.IPPROTO_TCP,'',('127.0.0.1',443))]
        with patch.dict(os.environ,{'JITK_LADYBUG_REMOTE_HOSTS':'www.rfc-editor.org'}), \
                patch('socket.getaddrinfo',return_value=addresses), patch('socket.socket') as create:
            with self.assertRaises(AccessFailure) as e: direct_https('https://www.rfc-editor.org/source',100)
            self.assertEqual(e.exception.details['reason'],'source_destination_forbidden')
            create.assert_not_called()

    def test_deprecated_ipv6_site_local_rejected_before_any_connection(self):
        for target in ('fec0::1','fedf::1','feff::1'):
            addresses=[(socket.AF_INET6,socket.SOCK_STREAM,socket.IPPROTO_TCP,'',(target,443,0,0))]
            # Existing public hostname approval is still not private destination authorization.
            for approved_hosts in ('','www.rfc-editor.org'):
                with self.subTest(target=target,approved_hosts=approved_hosts), \
                        patch.dict(os.environ,{'JITK_LADYBUG_REMOTE_HOSTS':approved_hosts}), \
                        patch('socket.getaddrinfo',return_value=addresses), patch('socket.socket') as create:
                    with self.assertRaises(AccessFailure) as e:
                        direct_https('https://www.rfc-editor.org/source',100)
                    self.assertEqual(e.exception.details['reason'],'source_destination_forbidden')
                    create.assert_not_called()

    def test_unlisted_public_connection_is_numeric_and_peer_is_checked_before_tls(self):
        address=('8.8.8.8',443)
        endpoints=[(socket.AF_INET,socket.SOCK_STREAM,socket.IPPROTO_TCP,'',address)]
        for peer in (address,('127.0.0.1',443)):
            with self.subTest(peer=peer), patch('socket.getaddrinfo',return_value=endpoints) as dns, \
                    patch('socket.socket') as create:
                conn=DestinationBoundHTTPS('www.rfc-editor.org',443,approved=False,timeout=20)
                sock=create.return_value; sock.getpeername.return_value=peer
                with patch.object(conn._context,'wrap_socket') as tls:
                    if peer==address:
                        conn.connect()
                        tls.assert_called_once_with(sock,server_hostname='www.rfc-editor.org')
                    else:
                        with self.assertRaises(AccessFailure) as e: conn.connect()
                        self.assertEqual(e.exception.details['reason'],'source_destination_forbidden')
                        tls.assert_not_called()
                    dns.assert_called_once_with('www.rfc-editor.org',443,type=socket.SOCK_STREAM,proto=socket.IPPROTO_TCP)
                    sock.connect.assert_called_once_with(address)
                conn.close()

    def test_configured_reader_remains_host_authorized(self):
        with patch.dict(os.environ,{'JITK_LADYBUG_REMOTE_HOSTS':'', 'JITK_LADYBUG_SOURCE_READERS':
                '{"www.rfc-editor.org":{"argv":["test-reader","{url}"]}}'}):
            with self.assertRaises(AccessFailure) as e: owner_reader('https://www.rfc-editor.org/source')
            self.assertEqual(e.exception.details['reason'],'source_host_not_allowed')
        with patch.dict(os.environ,{'JITK_LADYBUG_REMOTE_HOSTS':'', 'JITK_LADYBUG_SOURCE_READERS':''}), \
                patch('remote_sources.direct_https',side_effect=AccessFailure('http_access_denied',403)), \
                patch('native_observations.acquire_source') as reader:
            with self.assertRaises(AccessFailure):
                with acquire('https://raw.githubusercontent.com/org/repo/'+'a'*40+'/file.md'): pass
            reader.assert_not_called()

    def test_response_integrity_failure_cannot_trigger_original_reader_fallback(self):
        for reason in ('source_response_invalid','source_response_incomplete'):
            with self.subTest(reason=reason), \
                    patch.dict(os.environ,{'JITK_LADYBUG_REMOTE_HOSTS':'raw.githubusercontent.com','JITK_LADYBUG_SOURCE_READERS':''}), \
                    patch('remote_sources.direct_https',side_effect=AccessFailure(reason)), \
                    patch('native_observations.acquire_source') as reader:
                with self.assertRaises(AccessFailure) as error:
                    with acquire('https://raw.githubusercontent.com/org/repo/'+'a'*40+'/file.md'): pass
                self.assertEqual(error.exception.details['reason'],reason)
                reader.assert_not_called()

    def test_dns_deadline_and_recovery_no_connection_after_timeout(self):
        started=threading.Event(); release=threading.Event(); finished=threading.Event()
        def stalled(*args,**kwargs):
            started.set()
            try:
                release.wait(3)
                return [(socket.AF_INET,socket.SOCK_STREAM,socket.IPPROTO_TCP,'',('8.8.8.8',443))]
            finally: finished.set()
        try:
            with patch.object(remote_sources,'SOURCE_REQUEST_TIMEOUT_SECONDS',.15), \
                    patch('socket.getaddrinfo',side_effect=stalled), patch('socket.socket') as create:
                begin=time.monotonic()
                with self.assertRaises(AccessFailure) as e: direct_https('https://www.rfc-editor.org/source',100)
                elapsed=time.monotonic()-begin
                self.assertTrue(started.is_set())
                self.assertEqual(e.exception.details['reason'],'source_request_timeout')
                self.assertLess(elapsed,.8)
                create.assert_not_called()
        finally:
            release.set(); self.assertTrue(finished.wait(1))

    def test_dns_workers_remain_bounded_without_late_connection(self):
        release=threading.Event(); lock=threading.Lock(); started=[]; finished=[]
        def stalled(*args,**kwargs):
            with lock: started.append(1)
            try:
                release.wait(3)
                return [(socket.AF_INET,socket.SOCK_STREAM,socket.IPPROTO_TCP,'',('8.8.8.8',443))]
            finally:
                with lock: finished.append(1)
        def request():
            try: direct_https('https://www.rfc-editor.org/source',100)
            except AccessFailure as e: return e.details['reason']
            return 'unexpected_success'
        try:
            with patch.object(remote_sources,'SOURCE_REQUEST_TIMEOUT_SECONDS',.4), \
                    patch('socket.getaddrinfo',side_effect=stalled), patch('socket.socket') as create:
                with ThreadPoolExecutor(max_workers=6) as callers:
                    outcomes=list(callers.map(lambda _:request(),range(6)))
                self.assertEqual(outcomes,['source_request_timeout']*6)
                self.assertEqual(len(started),4)
                create.assert_not_called()
        finally:
            release.set()
            end=time.monotonic()+1
            while len(finished)<len(started) and time.monotonic()<end: time.sleep(.005)
            self.assertEqual(len(finished),len(started))

    def test_socket_allocation_after_expiry_cannot_start_tcp(self):
        # Control allocation timing, not the actual TCP destination. The
        # listener must see no connection when the timer fired during allocation.
        with socket.socket(socket.AF_INET,socket.SOCK_STREAM) as listener:
            listener.bind(('127.0.0.1',0)); listener.listen(2); listener.settimeout(.25)
            address=listener.getsockname(); port=address[1]
            allocating=threading.Event(); expired=threading.Event(); release=threading.Event()
            real_socket=socket.socket; real_expire=DestinationBoundHTTPS.expire
            def delayed(*args,**kwargs):
                allocating.set(); release.wait(2)
                return real_socket(*args,**kwargs)
            def observe(conn):
                real_expire(conn); expired.set()
            def request():
                with self.assertRaises(AccessFailure) as error:
                    direct_https(f'https://localhost:{port}/late',100)
                self.assertEqual(error.exception.details['reason'],'source_request_timeout')
            try:
                with patch.dict(os.environ,{'JITK_LADYBUG_REMOTE_HOSTS':f'localhost:{port}'}), \
                        patch.object(remote_sources,'SOURCE_REQUEST_TIMEOUT_SECONDS',.2), \
                        patch.object(DestinationBoundHTTPS,'expire',observe), \
                        patch('socket.getaddrinfo',return_value=[(socket.AF_INET,socket.SOCK_STREAM,socket.IPPROTO_TCP,'',address)]), \
                        patch('socket.socket',side_effect=delayed):
                    with ThreadPoolExecutor(max_workers=1) as pool:
                        result=pool.submit(request)
                        try:
                            self.assertTrue(allocating.wait(1))
                            self.assertTrue(expired.wait(1))
                        finally: release.set()
                        result.result(timeout=2)
                with self.assertRaises(TimeoutError):
                    remote,_=listener.accept(); remote.close()
            finally: release.set()

    def test_complete_http_framing_over_real_tls(self):
        bodies={
            '/exact':(b'Content-Length: 7\r\n',b'content'),
            '/duplicate-exact':(b'Content-Length: 7\r\nContent-Length: 7\r\n',b'content'),
            '/short':(b'Content-Length: 25\r\n',b'partial'),
            '/conflict':(b'Content-Length: 7\r\nContent-Length: 25\r\n',b'partial'),
            '/malformed':(b'Content-Length: seven\r\n',b'partial'),
            '/malformed-field':(b'Content-Length : 25\r\n',b'partial'),
            '/hidden-length':(b'Foo : bar\r\nContent-Length: 25\r\n',b'partial'),
            '/negative-length':(b'Content-Length: -1\r\n',b'content'),
            '/signed-length':(b'Content-Length: +7\r\n',b'content'),
            '/ambiguous':(b'Content-Length: 7\r\nTransfer-Encoding: chunked\r\n',b'7\r\ncontent\r\n0\r\n\r\n'),
            '/unsupported-encoding':(b'Transfer-Encoding: gzip, chunked\r\n',b'7\r\ncontent\r\n0\r\n\r\n'),
            '/duplicate-encoding':(b'Transfer-Encoding: identity\r\nTransfer-Encoding: chunked\r\n',b'7\r\ncontent\r\n0\r\n\r\n'),
            '/chunked':(b'Transfer-Encoding: chunked\r\n',b'7\r\ncontent\r\n0\r\n\r\n'),
            '/chunk-short':(b'Transfer-Encoding: chunked\r\n',b'7\r\npart'),
            '/chunk-no-end':(b'Transfer-Encoding: chunked\r\n',b'7\r\ncontent\r\n'),
            '/close':(b'',b'content'),
            '/oversized':(b'Content-Length: 101\r\n',b'x'*101),
        }
        class Handler(http.server.BaseHTTPRequestHandler):
            def log_message(self,*args): pass
            def do_GET(self):
                headers,body=bodies[self.path]
                try: self.connection.sendall(b'HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Type: text/plain\r\n'+headers+b'\r\n'+body)
                except OSError: pass
        with tempfile.TemporaryDirectory() as d:
            cert=Path(d)/'cert.pem'; key=Path(d)/'key.pem'
            subprocess.run(['openssl','req','-x509','-nodes','-newkey','rsa:2048','-keyout',str(key),'-out',str(cert),'-days','1','-subj','/CN=localhost','-addext','subjectAltName=DNS:localhost'],check=True,capture_output=True)
            server=http.server.ThreadingHTTPServer(('127.0.0.1',0),Handler)
            tls=ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER); tls.load_cert_chain(cert,key)
            server.socket=tls.wrap_socket(server.socket,server_side=True)
            thread=threading.Thread(target=server.serve_forever,daemon=True); thread.start()
            base=f'https://localhost:{server.server_port}'
            try:
                with patch.dict(os.environ,{'JITK_LADYBUG_REMOTE_HOSTS':f'localhost:{server.server_port}','SSL_CERT_FILE':str(cert)}):
                    for path in ('/exact','/duplicate-exact','/chunked','/close'):
                        with self.subTest(path=path):
                            self.assertEqual(direct_https(base+path,100),(b'content','text/plain'))
                    for path,reason in (('/short','source_response_incomplete'),('/chunk-short','source_response_incomplete'),
                                        ('/chunk-no-end','source_response_incomplete'),('/conflict','source_response_invalid'),
                                        ('/malformed','source_response_invalid'),('/ambiguous','source_response_invalid'),
                                        ('/malformed-field','source_response_invalid'),('/hidden-length','source_response_invalid'),
                                        ('/negative-length','source_response_invalid'),('/signed-length','source_response_invalid'),
                                        ('/unsupported-encoding','source_response_invalid'),('/duplicate-encoding','source_response_invalid'),
                                        ('/oversized','source_too_large')):
                        with self.subTest(path=path):
                            with self.assertRaises(AccessFailure) as error:
                                direct_https(base+path,100)
                            self.assertEqual(error.exception.details['reason'],reason)
                    self.assertEqual(direct_https(base+'/exact',100),(b'content','text/plain'))
            finally:
                server.shutdown(); server.server_close(); thread.join(timeout=2)

    def test_absolute_deadline_interrupts_real_tls_header_and_body_trickle(self):
        class Handler(http.server.BaseHTTPRequestHandler):
            def log_message(self,*args): pass
            def do_GET(self):
                try:
                    if self.path=='/headers':
                        for byte in b'HTTP/1.0 200 OK\r\nContent-Length: 1\r\n\r\nx':
                            self.connection.sendall(bytes([byte])); time.sleep(.035)
                    elif self.path=='/body':
                        self.send_response(200); self.send_header('Content-Length','12'); self.end_headers()
                        for _ in range(12):
                            self.wfile.write(b'x'); self.wfile.flush(); time.sleep(.05)
                    else:
                        self.send_response(200); self.send_header('Content-Length','2'); self.end_headers()
                        self.wfile.write(b'ok')
                except OSError: pass
        with tempfile.TemporaryDirectory() as d:
            cert=Path(d)/'cert.pem'; key=Path(d)/'key.pem'
            subprocess.run(['openssl','req','-x509','-nodes','-newkey','rsa:2048','-keyout',str(key),'-out',str(cert),'-days','1','-subj','/CN=localhost','-addext','subjectAltName=DNS:localhost'],check=True,capture_output=True)
            server=http.server.ThreadingHTTPServer(('127.0.0.1',0),Handler)
            tls=ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER); tls.load_cert_chain(cert,key)
            server.socket=tls.wrap_socket(server.socket,server_side=True)
            thread=threading.Thread(target=server.serve_forever,daemon=True); thread.start()
            base=f'https://localhost:{server.server_port}'
            try:
                with patch.dict(os.environ,{'JITK_LADYBUG_REMOTE_HOSTS':f'localhost:{server.server_port}','SSL_CERT_FILE':str(cert)}):
                    for path in ('/headers','/body'):
                        with self.subTest(path=path),patch.object(remote_sources,'SOURCE_REQUEST_TIMEOUT_SECONDS',.2):
                            begin=time.monotonic()
                            with self.assertRaises(AccessFailure) as e: direct_https(base+path,100)
                            self.assertEqual(e.exception.details['reason'],'source_request_timeout')
                            self.assertLess(time.monotonic()-begin,.55)
                    self.assertEqual(direct_https(base+'/ok',100),(b'ok',''))
            finally:
                server.shutdown(); server.server_close(); thread.join(timeout=2)

    def test_real_tls_exact_owner_endpoint_and_no_implicit_redirect_or_proxy(self):
        reads=[]
        class Handler(http.server.BaseHTTPRequestHandler):
            def log_message(self,*args): pass
            def do_GET(self):
                reads.append((self.path, self.headers.get('Authorization'),self.headers.get('Cookie')))
                if self.path=='/redirect':
                    self.send_response(302); self.send_header('Location','https://127.0.0.1/other'); self.end_headers(); return
                self.send_response(200); self.send_header('Content-Type','text/plain'); self.end_headers(); self.wfile.write(b'original bytes')
        with tempfile.TemporaryDirectory() as d:
            cert=Path(d)/'cert.pem'; key=Path(d)/'key.pem'
            subprocess.run(['openssl','req','-x509','-nodes','-newkey','rsa:2048','-keyout',str(key),'-out',str(cert),'-days','1','-subj','/CN=localhost','-addext','subjectAltName=DNS:localhost'],check=True,capture_output=True)
            server=http.server.ThreadingHTTPServer(('127.0.0.1',0),Handler)
            tls=ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER); tls.load_cert_chain(cert,key)
            server.socket=tls.wrap_socket(server.socket,server_side=True)
            thread=threading.Thread(target=server.serve_forever,daemon=True); thread.start()
            url=f'https://localhost:{server.server_port}'
            try:
                with patch.dict(os.environ,{'JITK_LADYBUG_REMOTE_HOSTS':'', 'SSL_CERT_FILE':str(cert)}):
                    with self.assertRaises(AccessFailure) as e: direct_https(url+'/source',100)
                    self.assertEqual(e.exception.details['reason'],'source_destination_forbidden')
                    self.assertEqual(reads,[])
                with patch.dict(os.environ,{'JITK_LADYBUG_REMOTE_HOSTS':f'localhost:{server.server_port}',
                        'SSL_CERT_FILE':str(cert),'https_proxy':'http://127.0.0.1:9','HTTPS_PROXY':'http://127.0.0.1:9'}):
                    resolve=socket.getaddrinfo
                    with patch('socket.getaddrinfo',wraps=resolve) as dns:
                        self.assertEqual(direct_https(url+'/source',100),(b'original bytes','text/plain'))
                        self.assertEqual(dns.call_count,1)
                    with self.assertRaises(AccessFailure) as e: direct_https(url+'/redirect',100)
                    self.assertEqual(e.exception.details['reason'],'http_redirect_refused')
                    with self.assertRaises(AccessFailure) as e: direct_https(url+'/source',1)
                    self.assertEqual(e.exception.details['reason'],'source_too_large')
                self.assertEqual(reads,[('/source',None,None),('/redirect',None,None),('/source',None,None)])
            finally:
                server.shutdown(); server.server_close(); thread.join(timeout=2)


if __name__ == '__main__':
    unittest.main()
