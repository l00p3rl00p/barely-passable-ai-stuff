"""Call stock Semble over admitted KP spans, without a new persistent index.

Semble and semantic_vector share the installed Model2Vec package and native
owner process. Their distinct trained models remain independent computational
signals. Model loading uses local provisioned paths; no runtime downloads.
"""
import hashlib
import json
import os
from pathlib import Path
import sys
from bisect import bisect_right
from importlib.metadata import version
from threading import RLock
from collections import OrderedDict
from time import perf_counter


def state_path():
    return Path(os.environ.get('JITK_HOME',Path.home()/'jitk/jit-ladybug'))


def available():
    state=state_path()
    try:
        config=json.loads((state/'models/semble-config.json').read_text())
        return (version('semble')==config['version'] and version('model2vec')==config['model2vec']
                and all(Path(config[key]).is_dir() for key in ('dense','sparse')))
    except (OSError,ValueError,KeyError,ImportError): return False


def provision(state):
    from huggingface_hub import snapshot_download
    from importlib.metadata import version
    from semble.utils import DEFAULT_MODEL_NAME,DEFAULT_SPARSE_MODEL_NAME
    from semble.index.dense import load_model
    from semble.index.sparse_index import load_sparse_model
    state=Path(state)
    cache=state/'models/semble-cache'
    def acquire(repo):
        return snapshot_download(repo_id=repo,cache_dir=cache,
                                 allow_patterns=['*.json','*.safetensors','README.md'])
    dense=acquire(DEFAULT_MODEL_NAME); sparse=acquire(DEFAULT_SPARSE_MODEL_NAME)
    os.environ['SEMBLE_MODEL_NAME']=dense
    os.environ['SEMBLE_SPARSE_MODEL_NAME']=sparse
    load_model(dense); load_sparse_model()
    config={'dense':dense,'sparse':sparse,'version':version('semble'),
            'model2vec':version('model2vec')}
    target=state/'models/semble-config.json'
    target.parent.mkdir(parents=True,exist_ok=True)
    pending=target.with_suffix('.new')
    pending.write_text(json.dumps(config)); pending.replace(target)
    print('Semble',config['version'],'ready')


def prepare_chunks(config_path,rows):
    config=json.loads(Path(config_path).read_text())
    from importlib.metadata import version
    if version('semble')!=config['version'] or version('model2vec')!=config['model2vec']:
        raise RuntimeError('Semble dependency/model provisioning must be refreshed')
    os.environ['HF_HUB_OFFLINE']='1'
    os.environ['SEMBLE_MODEL_NAME']=config['dense']
    os.environ['SEMBLE_SPARSE_MODEL_NAME']=config['sparse']
    from semble.types import Chunk,ContentType
    from semble.index.dense import load_model,embed_chunks,SelectableBasicBackend
    from semble.index.sparse_index import SparseIndex
    from semble.index.sparse import enrich_for_sparse
    from semble.index.files import detect_language,get_extensions
    from vicinity.backends.basic import BasicArgs
    by_chunk={}
    for row in rows:
        chunk=Chunk(row['text'],row['key'],row['start_line'],row['end_line'],
                    detect_language(Path(row['key'])))
        by_chunk.setdefault(chunk,[]).append(row['id'])
    chunks=list(by_chunk)
    model=dense=sparse=None
    rerank=False
    if chunks:
        model,_=load_model(config['dense'])
        sparse=SparseIndex.empty()
        ids=[]
        for chunk in chunks:
            id=by_chunk[chunk][0]; ids.append(id)
            sparse.add_document(id,enrich_for_sparse(chunk))
        sparse.set_doc_order(ids)
        dense=SelectableBasicBackend(embed_chunks(model,chunks),BasicArgs())
        code_extensions=set(get_extensions((ContentType.CODE,)))
        rerank=all(Path(chunk.file_path).suffix.lower() in code_extensions for chunk in chunks)
    return (model,dense,sparse,chunks,by_chunk,rerank), {
        'unique_chunks':len(chunks),'version':config['version'],
        'dense_model':Path(config['dense']).name,'sparse_model':Path(config['sparse']).name}


def search_prepared(prepared,request):
    from semble.search import search
    model,dense,sparse,chunks,by_chunk,rerank=prepared
    hits=[]
    if chunks:
        for result in search(request['query'],model,dense,sparse,chunks,
                             top_k=min(request['limit'],len(chunks)),rerank=rerank):
            hits.extend((id,float(result.score)) for id in by_chunk[result.chunk])
    return sorted(hits,key=lambda x:(-x[1],x[0]))[:request['limit']]


def rank_chunks(config_path,request,rows):
    prepared,metadata=prepare_chunks(config_path,rows)
    return {'hits':search_prepared(prepared,request),**metadata}


class PreparedIndexes:
    """Bounded derived state owned by one native database, shared by its facades."""
    def __init__(self):
        self.lock=RLock()
        self.entries=OrderedDict()

    def select(self,key,prepare):
        with self.lock:
            if key in self.entries:
                self.entries.move_to_end(key)
                return self.entries[key],True
            value=prepare()
            self.entries[key]=value
            while len(self.entries)>2:
                self.entries.popitem(last=False)
            return value,False


def discover(k,query,options,limit):
    """Recorded source spans only; selected evidence is resolved by retrieval.py."""
    if not available():
        return [],{'indexed_positions':0,'limitations':['Semble engine not provisioned; run ordinary upgrade']}
    state=state_path(); prefix=options.get('source_prefix',''); kind=options.get('kind')
    indexed=0; unavailable=0; invalid=0
    roots=k.q("MATCH (n:JItem) WHERE n.active=true AND n.kind='source' AND n.sourceKey STARTS WITH $p RETURN n.sourceKey,n.nativeId ORDER BY n.sourceKey",p=prefix)
    # Read each admitted source text only once; no second store, worker
    # process or original acquisition. The upstream library constructs its
    # transient in-memory search data from these admitted spans.
    def admitted_rows():
        nonlocal indexed,unavailable,invalid
        for key,ref in roots:
            row=k.q('MATCH (s:JNative {id:$ref}) RETURN s.sourceText',ref=ref)
            body=row[0][0] if row else None
            params={'ref':ref,**({'kind':kind} if kind else {})}
            spans=k.q('MATCH (n:JItem) WHERE n.active=true AND n.nativeId=$ref'+
                      (' AND n.kind=$kind' if kind else '')+
                      ' RETURN n.id,n.startChar,n.endChar,n.spanHash ORDER BY n.id',**params)
            if body is None:
                unavailable+=len(spans); continue
            newlines=[i for i,c in enumerate(body) if c=='\n']
            for id,a,b,digest in spans:
                if a is None or b is None:
                    unavailable+=1; continue
                if not 0<=a<=b<=len(body):
                    invalid+=1; continue
                text=body[a:b]
                if not text.strip(): continue
                if hashlib.sha256(text.encode('utf8')).hexdigest()!=digest:
                    invalid+=1; continue
                indexed+=1
                yield {'id':id,'key':key,'text':text,
                       'start_line':bisect_right(newlines,a-1)+1,
                       'end_line':bisect_right(newlines,b-2)+1}
    # Snapshot-bound identity uses the admitted source versions and the active
    # span coordinates, not filesystem mtimes or an unrelated owner's cache.
    # It reads only metadata on a warm search, not text or embeddings.
    try:
        config_path=state/'models/semble-config.json'
        signature=hashlib.sha256(config_path.read_bytes())
        for row in k.q("MATCH (n:JItem) WHERE n.active=true AND n.sourceKey STARTS WITH $p"
                       +(" AND (n.kind=$kind OR n.kind='source')" if kind else "")+
                       " RETURN n.id,n.nativeId,n.startChar,n.endChar,n.spanHash ORDER BY n.id",
                       p=prefix,**({'kind':kind} if kind else {})):
            signature.update(json.dumps(row,separators=(',',':')).encode())
            signature.update(b'\\n')
        # Include native text availability, which differs between reference
        # and ingest even when the original source version is identical.
        for row in k.q("MATCH (n:JItem),(s:JNative) WHERE n.active=true AND n.kind='source' AND n.sourceKey STARTS WITH $p AND s.id=n.nativeId RETURN n.id,s.version,s.sourceText IS NOT NULL ORDER BY n.id",p=prefix):
            signature.update(json.dumps(row,separators=(',',':')).encode())
            signature.update(b'\\n')
        key=(prefix,kind,signature.hexdigest())
        def build():
            started=perf_counter()
            prepared,metadata=prepare_chunks(config_path,admitted_rows())
            return prepared,{**metadata,'indexed_positions':indexed,
                             'unavailable':unavailable,'invalid':invalid,
                             'prepare_seconds':perf_counter()-started}
        (prepared,metadata),reused=k.semble_indexes.select(key,build)
        started=perf_counter()
        hits=search_prepared(prepared,{'query':query,'limit':limit})
        data={**metadata,'hits':hits,'index_reused':reused,
              'search_seconds':perf_counter()-started}
        indexed=data.pop('indexed_positions')
        unavailable=data.pop('unavailable')
        invalid=data.pop('invalid')
    except (ImportError,OSError,ValueError,RuntimeError,KeyError):
        return [],{'indexed_positions':indexed,'limitations':['Semble engine execution failed; no substitute used']}
    limitations=[]
    if unavailable: limitations.append(f'{unavailable} positions have no admitted text span for Semble')
    if invalid: limitations.append(f'{invalid} admitted spans failed integrity checks')
    hits=data.pop('hits')
    if len(hits)>=limit: limitations.append('semble candidate result bound reached')
    return hits,{**data,'indexed_positions':indexed,'limitations':limitations}


if __name__=='__main__':
    if sys.argv[1]=='provision': provision(sys.argv[2])
    else: raise SystemExit('unknown Semble engine operation')
