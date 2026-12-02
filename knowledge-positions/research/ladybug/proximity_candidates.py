"""Candidate Touch 1 proximity encoders; no storage, no network, no LLM.

These are derived-access profiles, not additional knowledge identities.
Keep the release lexical profile unchanged until native integration passes.
"""
from collections import Counter
from hashlib import blake2b, sha256
import math
import re
from pathlib import Path
from importlib.metadata import version

LEXICAL_SPACE = "ladybug-lexical-ngram-blake2b-512-v1"
DIMENSIONS = 512

def _normalize(values):
    norm = math.sqrt(sum(float(v)*float(v) for v in values))
    return [float(v)/norm for v in values] if norm else None

def lexical_ngram(text):
    """Signed word, word-bigram and boundary character trigram hashing."""
    words = re.findall(r"\w+", text.casefold())
    features = Counter(("w:"+word) for word in words)
    features.update("b:"+a+" "+b for a,b in zip(words,words[1:]))
    for word in words:
        token = "^"+word+"$"
        features.update("c:"+token[i:i+3] for i in range(len(token)-2))
    values = [0.0]*DIMENSIONS
    for term,count in features.items():
        h = blake2b(term.encode(),digest_size=8).digest()
        # Weights are part of the immutable profile.
        weight = {"w":1.0,"b":0.5,"c":0.25}[term[0]]
        values[int.from_bytes(h[:4],"little")%DIMENSIONS] += weight*count*(1 if h[4]&1 else -1)
    return _normalize(values)

def lexical_profile(text):
    vector = lexical_ngram(text)
    return {"status":"known" if vector else "unknown","space":LEXICAL_SPACE,
            "encoder":"blake2b signed weighted word/bigram/boundary trigram counts; Unicode casefold; L2",
            "dimensions":DIMENSIONS,"normalization":"l2","dtype":"float32",
            "input_sha256":sha256(text.encode()).hexdigest(),"vector":vector}

class StaticSemantic:
    """Local-only Model2Vec encoder, loaded explicitly from a pinned artifact."""
    def __init__(self, path, expected_digest):
        path = Path(path).resolve(strict=True)
        if not path.is_dir():
            raise ValueError("expected a local model directory")
        digest=sha256()
        for f in sorted(path.rglob("*")):
            if f.is_file() and not any(part.startswith(".") for part in f.relative_to(path).parts):
                rel=f.relative_to(path).as_posix().encode()
                digest.update(len(rel).to_bytes(8,"big")); digest.update(rel)
                digest.update(sha256(f.read_bytes()).digest())
        self.digest=digest.hexdigest()
        if self.digest != expected_digest:
            raise ValueError("model artifact digest mismatch")
        from model2vec import StaticModel
        self.model=StaticModel.from_pretrained(str(path),force_download=False,max_length=None)
        self.library_version=version("model2vec")
        self.space="ladybug-model2vec-"+self.library_version+"-"+self.digest
    def encode(self,texts):
        texts=list(texts)
        if not texts: return []
        vectors=self.model.encode(texts,max_length=None,normalize=False)
        result=[]
        for text,raw in zip(texts,vectors,strict=True):
            v=_normalize(raw)
            if v and not all(math.isfinite(x) for x in v):
                raise ValueError("nonfinite embedding")
            result.append({"status":"known" if v else "unknown","space":self.space,
                           "encoder":"model2vec "+self.library_version+" static local lookup; no truncation; artifact sha256:"+self.digest,
                           "dimensions":len(raw),"normalization":"l2","dtype":"float32",
                           "input_sha256":sha256(text.encode()).hexdigest(),"vector":v})
        return result

def cosine(a,b):
    if a["space"]!=b["space"] or a["dimensions"]!=b["dimensions"]:
        raise ValueError("incompatible proximity spaces")
    if a["status"]!="known" or b["status"]!="known":
        return None
    return sum(x*y for x,y in zip(a["vector"],b["vector"],strict=True))


# One explicitly configured local artifact; failure is an unavailable method,
# never a dependency of admission or of other search methods.
from functools import lru_cache
import os

@lru_cache(maxsize=1)
def _model(path,digest):
    model=StaticSemantic(path,digest)
    if model.library_version!='0.11.0': raise ValueError('unsupported Model2Vec version')
    return model

def configured_model():
    path=os.environ.get('JITK_LADYBUG_MODEL_PATH')
    digest=os.environ.get('JITK_LADYBUG_MODEL_DIGEST')
    if not path or not digest: return None
    try: return _model(path,digest)
    except (OSError,ValueError,ImportError,RuntimeError): return None

def query_profile(method,text):
    if method=='ngram_vector': return 'ngramVec',512,LEXICAL_SPACE,lexical_ngram(text)
    model=configured_model()
    if model is None: return 'semanticVec',256,None,None
    p=model.encode([text])[0]
    if p['dimensions']!=256: raise ValueError('unsupported Model2Vec dimensions')
    return 'semanticVec',256,model.space,p['vector']

def availability(k,method,prefix='',kind=None):
    col,dim,space,_=query_profile(method,'')
    if space is None: return ['semantic model unavailable; configure pinned local artifact']
    params={'prefix':prefix}
    scope=' AND n.sourceKey STARTS WITH $prefix'
    if kind: scope+=' AND n.kind=$kind'; params['kind']=kind
    extra=' OR n.semanticSpace IS NULL OR n.semanticSpace<>$space' if method=='semantic_vector' else ''
    if extra: params['space']=space
    missing=k.q(f'MATCH (n:JItem) WHERE n.active=true'+scope+f' AND (n.{col} IS NULL OR n.candidateInput IS NULL OR n.candidateInput<>n.logicalHash'+extra+') RETURN count(n)',**params)[0][0]
    return [f'{missing} active scoped positions without matching {method} profile'] if missing else []

def backfill(k):
    # Same owner and canonical JItem; do not change identity or logical evidence.
    # Select only already established, bounded Touch 1 vector entry points.
    model=configured_model()
    condition='n.candidateInput IS NULL OR n.candidateInput<>n.logicalHash'
    params={}
    if model:
        condition+=' OR n.semanticSpace IS NULL OR n.semanticSpace<>$space'
        params['space']=model.space
    rows=k.q('MATCH (n:JItem) WHERE n.active=true AND n.touch>=1 AND n.vec IS NOT NULL AND ('+condition+') RETURN n.id,n.logicalHash LIMIT 32',**params)
    if not rows: return 0
    from jitk_ladybug import knowledge_input
    changes=[]
    for i,digest in rows:
        if k.resolve(i)['status']!='exact': continue
        r=k.get(i)
        text=knowledge_input(r)
        if len(text.encode())>32768: continue
        p=lexical_ngram(text)
        q=model.encode([text])[0] if model else None
        if q and q['dimensions']!=256: raise ValueError('unsupported Model2Vec dimensions')
        changes.append((i,digest,p,q))
    with k.tx():
        for i,digest,p,q in changes:
            k.q('MATCH (n:JItem {id:$id}) WHERE n.active=true AND n.logicalHash=$digest SET n.ngramVec=CAST($v AS FLOAT[512]),n.semanticVec=CAST($s AS FLOAT[256]),n.candidateInput=$digest,n.semanticSpace=$space',id=i,digest=digest,v=p,s=q['vector'] if q else None,space=q['space'] if q else None)
    return len(changes)
