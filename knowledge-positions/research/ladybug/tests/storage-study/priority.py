"""Run isolated comparison against an explicit original writer and real source files."""
import base64, hashlib, importlib.util, json, pathlib, shutil, sys, tempfile, time
P=pathlib.Path
sys.path.insert(0,str(P(__file__).resolve().parents[2]))
import jitk_ladybug as candidate
from native_observations import stable_observation_digest
from compact_record import SELECT
spec=importlib.util.spec_from_file_location('baseline',sys.argv[1]);old=importlib.util.module_from_spec(spec);spec.loader.exec_module(old)
def run(klass,source,db):
    k=klass(db,source,'storage-closeout',True)
    try:
        k.checkpoint_if_needed(force=True); initial=db.stat().st_size
        start=time.monotonic(); result=k.scan(); elapsed=time.monotonic()-start
        assert result['status']=='complete',result
        k.checkpoint_if_needed(force=True)
        rows=k.q('MATCH (n:JItem) RETURN '+SELECT+' ORDER BY n.id')
        observations=[(id,stable_observation_digest(k.read_observation(id))) for id, in k.q('MATCH (n:JNative) RETURN n.id ORDER BY n.id')]
        edges=k.q('MATCH (a:JItem)-[e:JEdge]->(b:JItem) RETURN a.id,b.id,e.edgeKey ORDER BY e.edgeKey')
        for id,key in k.q("MATCH (n:JItem) WHERE n.kind='source' RETURN n.id,n.sourceKey"):
            assert base64.b64decode(k.resolve(id)['bytes_base64'])==(source/key).read_bytes()
        assert k.scan()['status']=='complete'
        return dict(initial=initial,bytes=db.stat().st_size,allocated=db.stat().st_blocks*512,seconds=elapsed,kps=len(rows),edges=len(edges)),(rows,observations,edges)
    finally:k.close()
with tempfile.TemporaryDirectory() as d:
    p=P(d)
    for i,filename in enumerate(sys.argv[2:]):
        original=P(filename)
        r=p/str(i); r.mkdir(); f=r/original.name; shutil.copyfile(original,f)
        a,aa=run(old.Kit,r,p/(str(i)+'-old.lbdb'));b,bb=run(candidate.Kit,r,p/(str(i)+'-new.lbdb'))
        assert aa==bb,filename
        print(json.dumps(dict(source=filename,source_bytes=f.stat().st_size,sha256=hashlib.sha256(f.read_bytes()).hexdigest(),baseline=a,candidate=b,exact=True)),flush=True)
