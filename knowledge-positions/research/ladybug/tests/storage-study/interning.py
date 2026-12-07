"""Native payload-only literal interning experiment; no schema/runtime change."""
import copy,hashlib,json,pathlib,shutil,sys,tempfile,time
P=pathlib.Path;sys.path.insert(0,str(P(__file__).resolve().parents[2]))
import jitk_ladybug as j
from native_values import encode,decode
from native_observations import stable_observation_digest
def intern(value,source_text=None):
    rows=encode(value,source_text)
    seen={}
    for i,r in enumerate(rows):
        if r['tag']=='string' and r['text']:
            s=r['text']
            if s in seen:r.update(tag='literal_ref',integer=seen[s],text='')
            else:seen[s]=i
    return rows
def restore(rows,source_text=None):
    # Preserve row order and typed field names; only literal bytes shared.
    if any(r['tag']=='literal_ref' for r in rows):
        rows=[dict(r) for r in rows]
        for i,r in enumerate(rows):
            if r['tag']=='literal_ref':
                n=r['integer'];assert 0<=n<i and rows[n]['tag']=='string'
                r.update(tag='string',integer=0,text=rows[n]['text'])
    return decode(rows,source_text)
class Probe(j.Kit):
    def store_observations(self,*a,**kw):
        super().store_observations(*a,**kw)
        self.checkpoint_if_needed(force=True)
        self.native_size=self.dbpath.stat().st_size
def run(source,db,compressed):
    old_encode,old_decode=j.encode,j.decode
    # Intern only complete native observations, not record values used in Cypher.
    if compressed:
        j.encode=lambda v,source_text=None:intern(v,source_text) if isinstance(v,dict) and {'parser','payload','completion','diagnostic'}<=v.keys() else encode(v,source_text)
        j.decode=restore
    k=Probe(db,source,'intern-study',True)
    try:
        t=time.monotonic();res=k.scan();elapsed=time.monotonic()-t
        assert res['status']=='complete',res
        k.checkpoint_if_needed(force=True)
        obs=[(id,stable_observation_digest(k.read_observation(id))) for id, in k.q('MATCH (n:JNative) RETURN n.id ORDER BY n.id')]
        links=k.q('MATCH (a:JItem)-[e:JEdge]->(b:JItem) RETURN a.id,b.id,e.edgeKey ORDER BY e.edgeKey')
        return dict(native_bytes=k.native_size,total_bytes=db.stat().st_size,seconds=elapsed,edges=len(links)),(obs,links)
    finally:k.close();j.encode,j.decode=old_encode,old_decode
with tempfile.TemporaryDirectory() as d:
    p=P(d)
    for i,file in enumerate(sys.argv[1:]):
        r=p/str(i);r.mkdir();shutil.copyfile(file,r/P(file).name)
        a,aa=run(r,p/(str(i)+'-a.lbdb'),False);b,bb=run(r,p/(str(i)+'-b.lbdb'),True)
        assert aa==bb
        print(json.dumps(dict(file=file,source_bytes=P(file).stat().st_size,baseline=a,intern=b,exact=True)),flush=True)
