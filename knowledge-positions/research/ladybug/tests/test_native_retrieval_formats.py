"""Real pinned extractor + Ladybug + MCP seam, isolated authoritative fixtures.
No replacement of private production sources and no parser mocks.
"""
import base64
import hashlib
import io
import os
from pathlib import Path
import ssl
import subprocess
import sys
import tempfile
import threading
import http.server
import zipfile
sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from jitk_ladybug import Kit
from mcp_seam import Seam
from test_remote_html_format import Handler

def package(part,xml):
    b=io.BytesIO()
    with zipfile.ZipFile(b,'w',zipfile.ZIP_DEFLATED) as z:
        z.writestr(part,xml)
    return b.getvalue()

def pdf():
    stream=b'BT /F1 18 Tf 30 100 Td (Clouse evidence) Tj ET'
    objects=[b'<< /Type /Catalog /Pages 2 0 R >>',
             b'<< /Type /Pages /Kids [3 0 R] /Count 1 >>',
             b'<< /Type /Page /Parent 2 0 R /MediaBox [0 0 300 200] /Resources << /Font << /F1 4 0 R >> >> /Contents 5 0 R >>',
             b'<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>',
             b'<< /Length '+str(len(stream)).encode()+b' >>\nstream\n'+stream+b'\nendstream']
    raw=b'%PDF-1.4\n'; offsets=[0]
    for i,obj in enumerate(objects,1):
        offsets.append(len(raw)); raw+=str(i).encode()+b' 0 obj\n'+obj+b'\nendobj\n'
    xref=len(raw)
    return raw+b'xref\n0 6\n0000000000 65535 f \n'+b''.join(f'{x:010d} 00000 n \n'.encode() for x in offsets[1:])+f'trailer\n<< /Size 6 /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n'.encode()

def assess(k,key,count):
    from deterministic_enrichment import Worker,stats
    pending=stats(k)['pending']
    assert pending==count,(key,pending,count)
    worker=Worker(); done=0
    while True:
        r=worker.step(k)
        if r['state']=='idle': break
        assert r['state']=='working' and r['llm_calls']==0,(key,r)
        done+=r['assessed']
    assert done==count and stats(k)['pending']==0,(key,done,count)
    assert k.q('MATCH (n:JItem) WHERE n.active=true AND n.sourceKey=$k RETURN count(n)',k=key)==[[count]]
    print('PASS Touch 1',key,done,flush=True)

def main():
    touch1='--touch1' in sys.argv
    word='<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body><w:p><w:r><w:t>Clo</w:t></w:r><w:r><w:t>use evidence</w:t></w:r></w:p></w:body></w:document>'
    drawing='<a:p xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"><a:r><a:t>Clo</a:t></a:r><a:r><a:t>use evidence</a:t></a:r></a:p>'
    sheet='<sst xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><si><r><t>Clo</t></r><r><t>use evidence</t></r></si></sst>'
    files={'word.docx':(package('word/document.xml',word),'office_xml_node'),
           'slides.pptx':(package('ppt/slides/slide1.xml',drawing),'office_xml_node'),
           'workbook.xlsx':(package('xl/sharedStrings.xml',sheet),'office_xml_node'),
           'paper.pdf':(pdf(),'pdf_page_text'),
           'plain.txt':(b'Clouse evidence','source'),
           'encoded.txt':('Clouse evidence'.encode('utf-16'),'text'),
           'notes.md':(b'# Clouse evidence\n\nA second paragraph.','source'),
           'code.rs':(b'fn main() { let clouse = "Clouse evidence"; }','source'),
           'page.html':(b'<html><body>Clouse evidence</body></html>','source'),
           'data.json':(b'{"name":"Clouse evidence"}','source')}
    # One syntactically plausible example for every admitted tree-sitter grammar.
    more={
        'py':'x = "Clouse evidence"', 'js':'const x = "Clouse evidence";',
        'ts':'const x: string = "Clouse evidence";', 'tsx':'const x = <p>Clouse evidence</p>;',
        'go':'package main\nvar x = "Clouse evidence"', 'c':'char *x = "Clouse evidence";',
        'cpp':'const char *x = "Clouse evidence";', 'java':'class A { String x = "Clouse evidence"; }',
        'sh':'echo "Clouse evidence"', 'rb':'puts "Clouse evidence"',
        'kt':'val x = "Clouse evidence"', 'swift':'let x = "Clouse evidence"',
        'cs':'class A { string x = "Clouse evidence"; }', 'php':'<?php echo "Clouse evidence"; ?>',
        'lua':'x = "Clouse evidence"', 'r':'x <- "Clouse evidence"',
        'jl':'x = "Clouse evidence"', 'scala':'val x = "Clouse evidence"',
        'hs':'x = "Clouse evidence"', 'dart':'var x = "Clouse evidence";',
        'ex':'x = "Clouse evidence"', 'erl':'-module(x).\nfoo() -> "Clouse evidence".',
        'ml':'let x = "Clouse evidence"', 'mli':'(* Clouse evidence *)\nval x : string',
        'zig':'const x = "Clouse evidence";', 'm':'NSString *x = @"Clouse evidence";',
        'fish':'echo "Clouse evidence"', 'ps1':'Write-Host "Clouse evidence"',
        'sql':"SELECT 'Clouse evidence';", 'css':'a { content: "Clouse evidence"; }',
        'scss':'$x: "Clouse evidence";', 'svelte':'<p>Clouse evidence</p>',
        'xml':'<x>Clouse evidence</x>', 'yaml':'x: "Clouse evidence"',
        'toml':'x = "Clouse evidence"', 'ini':'[x]\na=Clouse evidence',
        'cmake':'message("Clouse evidence")', 'diff':'--- a/x\n+++ b/x\n@@ -1 +1 @@\n-old\n+Clouse evidence',
        'graphql':'# Clouse evidence\nquery X { x }', 'proto':'// Clouse evidence\nsyntax = "proto3";',
        'tf':'x = "Clouse evidence"', 'nix':'{ x = "Clouse evidence"; }',
        'lisp':'(print "Clouse evidence")', 'f90':'print *, "Clouse evidence"\nend',
        'groovy':'println "Clouse evidence"', 'mk':'X = Clouse evidence',
        'mdx':'# Clouse evidence', 'cypher':"RETURN 'Clouse evidence'", 'pg':'Clouse evidence', 'gq':'Clouse evidence'
    }
    files.update({'sample.'+ext:(body.encode(),'source') for ext,body in more.items()})
    files['encoded.md']=('# Clouse evidence').encode('utf-16'),'text'
    # Construct valid PNG CRCs instead of depending on a test-only image library.
    import struct,zlib
    def chunk(name,b): return struct.pack('>I',len(b))+name+b+struct.pack('>I',zlib.crc32(name+b))
    png=b'\x89PNG\r\n\x1a\n'+chunk(b'IHDR',struct.pack('>IIBBBBB',1,1,8,2,0,0,0))+chunk(b'IDAT',zlib.compress(b'\0\xff\x00\x00'))+chunk(b'IEND',b'')
    # Tiny genuine files encoded by Pillow; no test dependency on Pillow.
    images={'png':png,**{ext:base64.b64decode(encoded) for ext,encoded in {'jpg': '/9j/4AAQSkZJRgABAQAAAQABAAD/2wBDAAgGBgcGBQgHBwcJCQgKDBQNDAsLDBkSEw8UHRofHh0aHBwgJC4nICIsIxwcKDcpLDAxNDQ0Hyc5PTgyPC4zNDL/2wBDAQkJCQwLDBgNDRgyIRwhMjIyMjIyMjIyMjIyMjIyMjIyMjIyMjIyMjIyMjIyMjIyMjIyMjIyMjIyMjIyMjIyMjL/wAARCAACAAIDASIAAhEBAxEB/8QAHwAAAQUBAQEBAQEAAAAAAAAAAAECAwQFBgcICQoL/8QAtRAAAgEDAwIEAwUFBAQAAAF9AQIDAAQRBRIhMUEGE1FhByJxFDKBkaEII0KxwRVS0fAkM2JyggkKFhcYGRolJicoKSo0NTY3ODk6Q0RFRkdISUpTVFVWV1hZWmNkZWZnaGlqc3R1dnd4eXqDhIWGh4iJipKTlJWWl5iZmqKjpKWmp6ipqrKztLW2t7i5usLDxMXGx8jJytLT1NXW19jZ2uHi4+Tl5ufo6erx8vP09fb3+Pn6/8QAHwEAAwEBAQEBAQEBAQAAAAAAAAECAwQFBgcICQoL/8QAtREAAgECBAQDBAcFBAQAAQJ3AAECAxEEBSExBhJBUQdhcRMiMoEIFEKRobHBCSMzUvAVYnLRChYkNOEl8RcYGRomJygpKjU2Nzg5OkNERUZHSElKU1RVVldYWVpjZGVmZ2hpanN0dXZ3eHl6goOEhYaHiImKkpOUlZaXmJmaoqOkpaanqKmqsrO0tba3uLm6wsPExcbHyMnK0tPU1dbX2Nna4uPk5ebn6Onq8vP09fb3+Pn6/9oADAMBAAIRAxEAPwDi6KKK+ZP3E//Z', 'jpeg': '/9j/4AAQSkZJRgABAQAAAQABAAD/2wBDAAgGBgcGBQgHBwcJCQgKDBQNDAsLDBkSEw8UHRofHh0aHBwgJC4nICIsIxwcKDcpLDAxNDQ0Hyc5PTgyPC4zNDL/2wBDAQkJCQwLDBgNDRgyIRwhMjIyMjIyMjIyMjIyMjIyMjIyMjIyMjIyMjIyMjIyMjIyMjIyMjIyMjIyMjIyMjIyMjL/wAARCAACAAIDASIAAhEBAxEB/8QAHwAAAQUBAQEBAQEAAAAAAAAAAAECAwQFBgcICQoL/8QAtRAAAgEDAwIEAwUFBAQAAAF9AQIDAAQRBRIhMUEGE1FhByJxFDKBkaEII0KxwRVS0fAkM2JyggkKFhcYGRolJicoKSo0NTY3ODk6Q0RFRkdISUpTVFVWV1hZWmNkZWZnaGlqc3R1dnd4eXqDhIWGh4iJipKTlJWWl5iZmqKjpKWmp6ipqrKztLW2t7i5usLDxMXGx8jJytLT1NXW19jZ2uHi4+Tl5ufo6erx8vP09fb3+Pn6/8QAHwEAAwEBAQEBAQEBAQAAAAAAAAECAwQFBgcICQoL/8QAtREAAgECBAQDBAcFBAQAAQJ3AAECAxEEBSExBhJBUQdhcRMiMoEIFEKRobHBCSMzUvAVYnLRChYkNOEl8RcYGRomJygpKjU2Nzg5OkNERUZHSElKU1RVVldYWVpjZGVmZ2hpanN0dXZ3eHl6goOEhYaHiImKkpOUlZaXmJmaoqOkpaanqKmqsrO0tba3uLm6wsPExcbHyMnK0tPU1dbX2Nna4uPk5ebn6Onq8vP09fb3+Pn6/9oADAMBAAIRAxEAPwDi6KKK+ZP3E//Z', 'gif': 'R0lGODdhAgACAIEAAP8AAAAAAAAAAAAAACwAAAAAAgACAAAIBgABCAQQEAA7', 'webp': 'UklGRjwAAABXRUJQVlA4IDAAAADQAQCdASoCAAIAAUAmJaACdLoB+AADsAD+8ut//NgVzXPv9//S4P0uD9Lg/9KQAAA=', 'bmp': 'Qk1GAAAAAAAAADYAAAAoAAAAAgAAAAIAAAABABgAAAAAABAAAADEDgAAxA4AAAAAAAAAAAAAAAD/AAD/AAAAAP8AAP8AAA==', 'tiff': 'SUkqAAgAAAAKAAABBAABAAAAAgAAAAEBBAABAAAAAgAAAAIBAwADAAAAhgAAAAMBAwABAAAAAQAAAAYBAwABAAAAAgAAABEBBAABAAAAjAAAABUBAwABAAAAAwAAABYBBAABAAAAAgAAABcBBAABAAAADAAAABwBAwABAAAAAQAAAAAAAAAIAAgACAD/AAD/AAD/AAD/AAA='}.items()}}
    with tempfile.TemporaryDirectory() as folder:
        p=Path(folder); root=p/'empty'; root.mkdir(); cert=p/'cert.pem'; key=p/'key.pem'
        subprocess.run(['openssl','req','-x509','-nodes','-newkey','rsa:2048','-keyout',str(key),'-out',str(cert),'-days','1','-subj','/CN=localhost','-addext','subjectAltName=DNS:localhost'],check=True,capture_output=True)
        server=http.server.ThreadingHTTPServer(('127.0.0.1',0),Handler)
        tls=ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER); tls.load_cert_chain(cert,key)
        server.socket=tls.wrap_socket(server.socket,server_side=True)
        server.routes={'/'+mode+'/'+name:(body,'application/octet-stream') for mode in ('ingest','reference') for name,(body,_) in files.items()}
        server.routes.update({'/'+mode+'/image.'+ext:(raw,'application/octet-stream') for mode in ('ingest','reference') for ext,raw in images.items()})
        thread=threading.Thread(target=server.serve_forever,daemon=True); thread.start()
        os.environ.update(JITK_LADYBUG_REMOTE_HOSTS=f'localhost:{server.server_port}',SSL_CERT_FILE=str(cert))
        try:
            for mode in ('reference','ingest'):
                k=Kit(p/(mode+'.lbdb'),root,'format-'+mode,True)
                try:
                    seam=Seam(k); scope=seam.project()
                    for index,(name,(raw,kind)) in enumerate(files.items()):
                        if index and index%8==0:
                            k.close(); k=Kit(p/(mode+'.lbdb'),root,'format-'+mode,True); seam=Seam(k)
                        url=f'https://localhost:{server.server_port}/{mode}/{name}'
                        receipt=k.scan_remote(url,mode)
                        assert receipt['count']>0,receipt
                        prefix=receipt['key']; before=k.q('MATCH (n:JItem) RETURN count(n),sum(n.touch)')
                        opts={'source_prefix':prefix,'limit':3}
                        out=seam.invoke('search',{'scope':scope,'query':'Clouse','method':'ranked','options':opts})
                        hits=out['data'].get('results',[])
                        assert out['outcome']=='completed' and hits,(name,mode,out)
                        item=hits[0]; ev=item['evidence']
                        assert item['currency']=='exact' and 'clouse evidence' in ev['text'].lower(),(name,ev)
                        assert k.source_position(item['id'])['kind']==kind,(name,item)
                        r=seam.invoke('resolve',{'scope':scope,'id':item['id']})
                        assert r['outcome']=='completed',(name,r)
                        source=r['data']['source']; integrity=source['integrity']
                        assert integrity['source_sha256']==hashlib.sha256(raw).hexdigest()
                        if kind!='source':
                            assert source['span']==ev['native_span']
                            assert source['span']['basis'] in ('native_parser_input','native_parser_output')
                            assert hashlib.sha256(base64.b64decode(source['bytes_base64'])).hexdigest()==integrity['span_sha256']
                            assert 'Clouse' in source['text']
                            if kind=='office_xml_node':
                                with zipfile.ZipFile(io.BytesIO(raw)) as z:
                                    member=z.read(source['span']['part'])
                                a,b=source['span']['span']; assert member[a:b]==base64.b64decode(source['bytes_base64'])
                            if kind=='pdf_page_text': assert source['span']['page']==1
                        else:
                            a,b=ev['byte_span']; assert raw[a:b]==ev['text'].encode()
                        assert k.q('MATCH (n:JItem) RETURN count(n),sum(n.touch)')==before
                        answer=seam.invoke('answer',{'scope':scope,'question':{'kind':'list','query':'Clouse','method':'ranked','options':opts}})
                        assert answer['data']['answer']['value'][0]['id']==item['id']
                        assert out['data']['retrieval_receipt']['classification']=='verified_passage'
                        assert out['data']['retrieval_receipt']['positions']>0 and out['data']['retrieval_receipt']['evidence_bytes']>0
                        if kind!='source': assert out['data']['retrieval_receipt']['extent']=='bounded_passages'
                        if name=='word.docx':
                            from native_observations import decode_payload
                            root_id=k.q("MATCH (n:JItem) WHERE n.sourceKey=$k AND n.kind='source' RETURN n.id",k=prefix)[0][0]
                            row=next(row for row in k.native_observation(root_id)['payload'] if row['kind']=='office_xml')
                            original=next(n for n in decode_payload(row)['nodes'] if n['node_type']=='Text' and n['text']=='Clo')
                            text_id=k.q("MATCH (n:JItem) WHERE n.sourceKey=$k AND n.unitKey=$u RETURN n.id",k=prefix,u=f"{row['ordinal']}/xml/{original['id']}")[0][0]
                            explicit=seam.invoke('resolve',{'scope':scope,'id':text_id})
                            assert explicit['data']['source']['text']=='Clo',explicit
                            receipt_id=out['data']['retrieval_receipt']['event_id']
                            feedback={'scope':scope,'event_id':receipt_id,'outcome':'jitk_sufficient'}
                            assert seam.invoke('native_retrieval_feedback',feedback)['outcome']=='completed'
                            assert seam.invoke('native_retrieval_feedback',feedback)['outcome']=='no_op'
                            assert seam.invoke('native_retrieval_feedback',{**feedback,'outcome':'external_fallback'})['errors'][0]['code']=='conflicting_retrieval_feedback'
                            assert seam.invoke('native_retrieval_feedback',{**feedback,'event_id':'0'*32})['errors'][0]['code']=='unknown_retrieval_receipt'
                            hybrid=seam.invoke('search',{'scope':scope,'query':'Clouse','method':'hybrid','options':{**opts,'kind':kind,'methods':['ranked']}})
                            assert hybrid['data']['results'][0]['evidence']['text']=='Clouse evidence'
                            lexical=seam.invoke('search',{'scope':scope,'query':'Clouse','method':'lexical','options':{**opts,'kind':kind}})
                            assert lexical['outcome']=='partial' and 'skill_guidance' in lexical['data']
                            assert 'skills' not in lexical['data']
                            resolved_receipt=r['data']['retrieval_receipt']['event_id']
                            assert seam.invoke('native_retrieval_feedback',{'scope':scope,'event_id':resolved_receipt,'outcome':'independent_verification'})['outcome']=='completed'
                            assert seam.invoke('native_retrieval_feedback',{'scope':scope,'event_id':lexical['data']['retrieval_receipt']['event_id'],'outcome':'external_fallback'})['outcome']=='completed'
                            assert not seam.metrics.snapshot()['skill_fetches']
                            seam.invoke('native_skill',{'name':'jitk'})
                            metrics=seam.invoke('status',{'scope':scope})['data']['retrieval_metrics']
                            assert metrics['caller_reported']['jitk_sufficient']==1 and metrics['caller_reported']['external_fallback']==1 and metrics['caller_reported']['independent_verification']==1
                            assert metrics['skill_recommendations']['jitk']>=1 and metrics['skill_fetches']['jitk']==1
                            print('PASS',mode,'observed usage, explicit feedback, idempotency, skill recommendation vs fetch',flush=True)
                        print('PASS',mode,name,kind,flush=True)
                        if touch1: assess(k,prefix,receipt['count'])
                    for ext,raw in images.items():
                        image=k.scan_remote(f'https://localhost:{server.server_port}/{mode}/image.{ext}',mode)
                        out=seam.invoke('search',{'scope':scope,'query':'Clouse','method':'ranked','options':{'source_prefix':image['key']}})
                        assert out['outcome']=='partial' and 'native_output_has_no_searchable_text' in out['data']['coverage']['limitations'],out
                        root_id=k.q("MATCH (n:JItem) WHERE n.sourceKey=$k AND n.kind='source' RETURN n.id",k=image['key'])[0][0]
                        image_resolved=seam.invoke('resolve',{'scope':scope,'id':root_id})
                        assert image_resolved['outcome']=='completed'
                        assert image_resolved['data']['retrieval_receipt']['extent']=='whole_original'
                        assert image_resolved['data']['retrieval_receipt']['evidence_bytes']==len(raw)
                        print('PASS',mode,'image.'+ext,'metadata only; exact original resolve',flush=True)
                        if touch1: assess(k,image['key'],image['count'])
                    if mode=='reference':
                        assert k.q('MATCH (n:JNativeChunk) RETURN count(n)')==[[0]]
                        assert all(v[0] is None for v in k.q('MATCH (n:JNative) RETURN n.sourceText'))
                        # Verify fail-closed for changed authoritative source bytes.
                        path='/reference/word.docx'; server.routes[path]=(files['word.docx'][0]+b'changed','application/octet-stream')
                        wordkey=next(r['key'] for r in k.list_sources() if r['locator'].endswith(path))
                        stale=seam.invoke('search',{'scope':scope,'query':'Clouse','method':'ranked','options':{'source_prefix':wordkey}})
                        assert stale['outcome']=='partial' and stale['data']['results']==[] and 'source_changed' in stale['data']['coverage']['limitations'],stale
                        print('PASS changed original rejected, no retained reference content',flush=True)
                finally: k.close()
        finally: server.shutdown(); server.server_close(); thread.join(timeout=10)
if __name__=='__main__': main()
