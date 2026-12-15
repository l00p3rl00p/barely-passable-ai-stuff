"""Actual adapter smoke test, no database or private inputs."""
import io,json,subprocess,sys,zipfile,tempfile,pathlib
def parse(name,raw):
    result=subprocess.run([sys.argv[1],name],input=raw,capture_output=True,timeout=60,check=True)
    return [(r['kind'],json.loads(r['payload'])) for r in map(json.loads,result.stdout.splitlines())]
marker='JITK document acceptance marker'
rtf=b'{\\rtf1\\ansi JITK document acceptance marker\\par}'
assert any(k=='document_text' and marker in v['text'] for k,v in parse('sample.rtf',rtf))
with tempfile.TemporaryDirectory() as d:
    # Produce a genuine binary Word fixture with the OS writer.
    p=pathlib.Path(d)/'sample.doc'
    subprocess.run(['/usr/bin/textutil','-convert','doc','-format','rtf','-stdin','-output',str(p)],input=rtf,check=True,timeout=60)
    raw=p.read_bytes()
    assert raw.startswith(bytes.fromhex('d0cf11e0a1b11ae1')), 'Not a binary Word fixture'
    assert any(k=='document_text' and marker in v['text'] for k,v in parse('sample.doc',raw))
buf=io.BytesIO()
with zipfile.ZipFile(buf,'w') as z:
    z.writestr('mimetype','application/vnd.oasis.opendocument.text')
    z.writestr('content.xml','<office:document-content xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0"><office:body><office:text><text:p>'+marker+'</text:p></office:text></office:body></office:document-content>')
assert any(k=='office_xml' and marker in v['input'] for k,v in parse('sample.odt',buf.getvalue()))
assert parse('sample.txt',marker.encode())==[('text',marker)]
print('Native RTF, binary DOC, ODT and TXT smoke tests passed.')
