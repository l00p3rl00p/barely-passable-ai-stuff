"""Touch 1 derived proximity profiles; no external store, no network, no LLM.

These are derived-access profiles, not additional knowledge identities.
The established legacy lexical profile remains a separate discovery method.
"""
from collections import Counter
from hashlib import blake2b, sha256
import math
import re
from pathlib import Path
from importlib.metadata import version

LEXICAL_SPACE = "ladybug-lexical-ngram-blake2b-512-v1"
DIMENSIONS = 512

# Profile-input version for the n-gram and semantic access profiles only.
# v1 (unversioned) bound n.candidateInput=n.logicalHash and derived both
# profiles from knowledge_input(r), whose source-key prefix crowded short
# units (all semantic top 10 for "chaos monkey agents" came from the file
# whose path holds "agents"). v2 derives from profile_input(r) and binds
# n.candidateInput=PROFILE_MARKER+n.logicalHash. A v1 binding is therefore
# not current: search qualifies it separately, coverage counts migration,
# and the existing backfill re-derives it. knowledge_input, the legacy vec and its
# vector_profile_mismatch audit are unchanged.
PROFILE_INPUT = "ladybug-profile-input-v2-without-source-key"
PREVIOUS_PROFILE_INPUT = "ladybug-profile-input-v1-with-source-key"
PROFILE_MARKER = "pi2:"
# Native predicate; every query using it passes profile_marker=PROFILE_MARKER.
BOUND = "n.candidateInput=concat($profile_marker,n.logicalHash)"

def profile_binding(digest):
    return PROFILE_MARKER+digest

def profile_input(r):
    """knowledge_input(r) without its leading source key: name, content and
    resolved findings exactly as knowledge_input joins them."""
    from jitk_ladybug import knowledge_input
    text=knowledge_input(r); key=r['source']['key']
    if not text.startswith(key+' '): raise ValueError('unexpected knowledge input layout')
    return text[len(key)+1:]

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
    probe=model.encode(['semantic model dimensional validation'])[0]
    if probe['dimensions']!=256 or probe['vector'] is None: raise ValueError('unsupported Model2Vec dimensions')
    return model

def configured_model():
    path=os.environ.get('JITK_LADYBUG_MODEL_PATH')
    digest=os.environ.get('JITK_LADYBUG_MODEL_DIGEST')
    if not path or not digest: return None
    try: return _model(path,digest)
    except (OSError,ValueError,ImportError,RuntimeError,TypeError,KeyError): return None

def query_profile(method,text):
    if method=='ngram_vector': return 'ngramVec',512,LEXICAL_SPACE,lexical_ngram(text)
    model=configured_model()
    if model is None: return 'semanticVec',256,None,None
    p=model.encode([text])[0]
    if p['dimensions']!=256: raise ValueError('unsupported Model2Vec dimensions')
    return 'semanticVec',256,model.space,p['vector']

def profile_descriptors():
    model=configured_model()
    return [
        {"space":LEXICAL_SPACE,"dimensions":512,"method":"ngram_vector","available":True,"profile_input":PROFILE_INPUT},
        {"space":model.space if model else None,"dimensions":256,"method":"semantic_vector","available":model is not None,"profile_input":PROFILE_INPUT}
    ]

def profile_coverage(k,method,prefix='',kind=None):
    from deterministic_enrichment import DEFERRED
    model=configured_model() if method=='semantic_vector' else None
    col='semanticVec' if method=='semantic_vector' else 'ngramVec'
    params={'prefix':prefix}
    scope=' AND n.sourceKey STARTS WITH $prefix'
    if kind: scope+=' AND n.kind=$kind'; params['kind']=kind
    counts={'available':0,'assessed_no_vector':0,'pending':0,'deferred':0,'unavailable':0,'stale_profiles':0}
    # Subset of stale_profiles: bound to the previous (v1) profile input.
    previous=0; legacy_available=0
    params['deferred']=DEFERRED; params['space']=model.space if model else ''; params['profile_marker']=PROFILE_MARKER
    rows=k.q('MATCH (n:JItem) WHERE n.active=true'+scope+
             f' RETURN n.deterministicAssessment=$deferred,n.candidateInput IS NULL,{BOUND},n.candidateInput=n.logicalHash,n.semanticSpace=$space,n.{col} IS NOT NULL,count(n)',**params)
    for deferred,unassessed,bound,legacy,matching_space,has_vector,count in rows:
        if deferred: bucket='deferred'
        elif method=='semantic_vector' and model is None: bucket='unavailable'
        elif unassessed: bucket='pending'
        elif not bound:
            bucket='stale_profiles'
            if legacy:
                previous+=count
                if has_vector and (method!='semantic_vector' or matching_space): legacy_available+=count
        elif method=='semantic_vector' and not matching_space: bucket='pending'
        elif has_vector: bucket='available'
        else: bucket='assessed_no_vector'
        counts[bucket]+=count
    limitations=[]
    if counts['unavailable'] or method=='semantic_vector' and model is None:
        limitations.append('semantic model unavailable; configure pinned local artifact')
    for bucket in ('pending','deferred','stale_profiles'):
        if counts[bucket]: limitations.append(f"{counts[bucket]} active scoped positions {bucket} for {method}")
    if previous: limitations.append(f"{previous} active scoped positions bound to a previous profile input for {method}; {legacy_available} have usable previous-version vectors, ranked separately until backfill re-derives them as {PROFILE_INPUT}")
    return {**counts,'stale_input_version':previous,'legacy_available':legacy_available,'profile_input':PROFILE_INPUT,'limitations':limitations}

def availability(k,method,prefix='',kind=None):
    return profile_coverage(k,method,prefix,kind)['limitations']

_CONFIGURED=object()

def expected_profiles(r,model=_CONFIGURED):
    """Derive from canonical evidence, not from existence of the legacy vector.

    Input is profile_input(r) (PROFILE_INPUT): the source key is location, not
    content, and on short units it dominated both profiles."""
    from deterministic_enrichment import record_vector_candidate
    model=configured_model() if model is _CONFIGURED else model
    space=model.space if model else None
    if not record_vector_candidate(r):
        return None,None,space
    text=profile_input(r)
    # The admission span is bounded in the established eligibility rule.
    # Findings may expand the actual access input; cap that deterministic input.
    if len(text.encode('utf-8'))>32768: return None,None,space
    ngram=lexical_ngram(text)
    semantic=model.encode([text])[0] if model else None
    if semantic and semantic['dimensions']!=256: raise ValueError('unsupported Model2Vec dimensions')
    return ngram,semantic['vector'] if semantic else None,space

def publish_rows(k,rows):
    """Native transaction owned by caller, mark every assessed no-op as well."""
    if not rows: return
    # Avoid parameter typing of lists mixing arrays and null values.
    # Stage the shared logical binding and then publish populated arrays.
    for model_available in (True,False):
        markers=[{'id':i,'digest':d,'binding':profile_binding(d)} for i,d,_,_,space in rows if (space is not None)==model_available]
        if not markers: continue
        # An unavailable encoder is not contrary evidence. Preserve previously
        # derived semantic access only when it is bound to the same input,
        # at the same profile-input version: a v1 vector never carries over.
        semantic=('n.semanticVec=NULL,n.semanticSpace=NULL' if model_available else
                  'n.semanticVec=CASE WHEN n.candidateInput=row.binding THEN n.semanticVec ELSE NULL END,'
                  'n.semanticSpace=CASE WHEN n.candidateInput=row.binding THEN n.semanticSpace ELSE NULL END')
        k.q('UNWIND $rows AS row MATCH (n:JItem {id:row.id}) WHERE n.active=true AND n.logicalHash=row.digest SET n.ngramVec=NULL,'+semantic+',n.candidateInput=row.binding',rows=markers)
    for col,dim,idx in [('ngramVec',512,2),('semanticVec',256,3)]:
        vectors=[{'id':r[0],'digest':r[1],'vector':r[idx]} for r in rows if r[idx] is not None]
        if vectors:
            k.q(f'UNWIND $rows AS row MATCH (n:JItem {{id:row.id}}) WHERE n.active=true AND n.logicalHash=row.digest SET n.{col}=CAST(row.vector AS FLOAT[{dim}])',rows=vectors)
    spaces=[{'id':i,'digest':d,'space':s} for i,d,_,_,s in rows if s is not None]
    if spaces:
        k.q('UNWIND $rows AS row MATCH (n:JItem {id:row.id}) WHERE n.active=true AND n.logicalHash=row.digest SET n.semanticSpace=row.space',rows=spaces)

def publish_profiles(k,r):
    """Caller must already validate the source and open the native transaction."""
    digest=r['evolution']['logical_sha256']
    publish_rows(k,[(r['id'],digest,*expected_profiles(r))])

def _vector_matches(actual,expected):
    if actual is None or expected is None: return actual is None and expected is None
    return len(actual)==len(expected) and all(math.isfinite(a) and abs(a-b)<=2e-6 for a,b in zip(actual,expected))

def audit_profiles(k,r,stored):
    """Verify previously assessed access against original-derived canonical record.

    Pending migration is a coverage condition, not corruption; compromised
    published access is an integrity issue. An unavailable model is a coverage
    limitation, not permission to destroy the persisted derived profile.
    """
    from deterministic_enrichment import DEFERRED
    if stored is None: return []
    binding,ngram,semantic,space,marker=stored
    if marker==DEFERRED:
        return ['candidate_profile_deferred'] if any(v is not None for v in (binding,ngram,semantic,space)) else []
    if binding is None:
        return ['candidate_profile_unbound'] if any(v is not None for v in (ngram,semantic,space)) else []
    digest=r['evolution']['logical_sha256']
    # A previous profile-input version bound to the current logical record is
    # pending migration (coverage, excluded from search), not corruption.
    if binding==digest: return []
    if binding!=profile_binding(digest): return ['candidate_profile_stale']
    a,b,s=expected_profiles(r)
    issues=[]
    if not _vector_matches(ngram,a): issues.append('candidate_ngram_invalid')
    if s is not None:
        if space==s and not _vector_matches(semantic,b): issues.append('candidate_semantic_invalid')
        elif space!=s and semantic is not None: issues.append('candidate_semantic_space_mismatch')
    elif semantic is not None:
        if not space or len(semantic)!=256 or not all(math.isfinite(v) for v in semantic) or abs(sum(v*v for v in semantic)-1)>1e-4:
            issues.append('candidate_semantic_invalid')
    return issues

def backfill(k,worker):
    """Bounded migration of already assessed positions; shares worker owner.

    A stale source is retried later and excluded for this worker's next step;
    its positions cannot starve unrelated sources. No Touch counter advances.
    """
    from deterministic_enrichment import RULE,DEFERRED,BATCH
    from jitk_ladybug import sha,dump
    from native_observations import stable_unit
    model=configured_model()
    # Unbound, bound to an older logical record, or bound to a previous
    # profile-input version: all re-derived from the verified original.
    condition='n.candidateInput IS NULL OR NOT '+BOUND
    params={'rule':RULE,'deferred':DEFERRED,'skip':list(worker.blocked),'profile_marker':PROFILE_MARKER}
    if model:
        condition+=' OR n.semanticSpace IS NULL OR n.semanticSpace<>$space'
        params['space']=model.space
    predicate='n.active=true AND (n.touch>=1 OR n.deterministicAssessment=$rule) AND (n.deterministicAssessment IS NULL OR n.deterministicAssessment<>$deferred) AND ('+condition+')'
    rows=k.q('MATCH (n:JItem) WHERE '+predicate+' AND NOT n.sourceKey IN $skip RETURN n.sourceKey,n.version,n.nativeId LIMIT 1',**params)
    if not rows: return 0
    key,version,ref=rows[0]
    try:
        ctx=worker.profile_context
        if ctx is None or ctx['file_identity']!=k.file_identity or (ctx['key'],ctx['version'],ctx['ref'])!=(key,version,ref):
            ctx=worker.profile_context=worker.prepare(k,key,version,ref)
        params.pop('skip'); params.update(key=key,v=version,ref=ref)
        batch=k.q('MATCH (n:JItem) WHERE '+predicate+' AND n.sourceKey=$key AND n.version=$v AND n.nativeId=$ref RETURN n.id,n.logicalHash,n.unitKey LIMIT '+str(BATCH),**params)
        changes=[]
        # Unpack the batch with one cache per prepared source. Kit.get rebuilt
        # the whole source observation for every position (about 1/s on a
        # 14,000-unit source).
        from compact_record import SELECT
        rows=k.q('MATCH (n:JItem) WHERE n.id IN $ids AND n.touch IS NOT NULL RETURN '+SELECT,ids=[i for i,_,_ in batch])
        cache=ctx.setdefault('unpack_cache',{})
        records={}
        for row in rows:
            r=k.unpack_row(row,cache); records[r['id']]=r
        for i,digest,unit in batch:
            r=records.get(i)
            if r is None: raise ValueError('corrupt_record')
            u=ctx['units'].get(unit)
            if u is None or u['span']!=r['location']['span'] or u['kind']!=r['kind']:
                raise ValueError('corrupt_record')
            span=u['span']
            if span and sha(ctx['raw'][span[0]:span[1]])!=r['evidence']['span_sha256']: raise ValueError('corrupt_record')
            body=ctx['raw'][span[0]:span[1]] if span else None
            values={'name':u['name'],'lexical':body.decode('utf-8',errors='replace') if body is not None and ctx['text_output'] else ''}
            author=sha(dump({'kind':u['kind'],'values':values,'native':stable_unit(u['native'])}))
            machine=sha(dump(r['findings']))
            if (r['values']!=values or r['evolution']['author_sha256']!=author or r['evolution']['machine_sha256']!=machine
                    or r['evolution']['logical_sha256']!=digest or digest!=sha(dump([author,machine]))):
                raise ValueError('corrupt_record')
            changes.append((i,digest,*expected_profiles(r,model)))
        with k.tx(): publish_rows(k,changes)
        return len(changes)
    except (ValueError,OSError,RuntimeError,TypeError,KeyError) as error:
        # Same retry interval as Touch 1, but keep the reason: a silent block
        # cannot be diagnosed or reconciled by the operator.
        from deterministic_enrichment import failure_code
        code=failure_code(error)
        worker.block(key,version,code,'profile_backfill')
        worker.newly_blocked={'source_key':key,'code':code,'stage':'profile_backfill'}
        return -1
