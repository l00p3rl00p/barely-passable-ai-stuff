"""Call stock Semble over admitted KP spans, without a new persistent index.

The optional engine has its own dependency environment because the existing
semantic vector profile requires Model2Vec 0.11.0. Runtime uses local models
provisioned by the ordinary installer; it never downloads a replacement model.
"""
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
from bisect import bisect_right
import tempfile


def state_path():
    return Path(os.environ.get('JITK_HOME',Path.home()/'jitk/jit-ladybug'))


def available():
    state=state_path()
    return (state/'semble-engine/bin/python').is_file() and (state/'models/semble-config.json').is_file()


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


def worker(config_path):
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
    from semble.search import search
    from vicinity.backends.basic import BasicArgs
    request=json.loads(sys.stdin.readline())
    by_chunk={}
    for line in sys.stdin:
        row=json.loads(line)
        chunk=Chunk(row['text'],row['key'],row['start_line'],row['end_line'],
                    detect_language(Path(row['key'])))
        by_chunk.setdefault(chunk,[]).append(row['id'])
    chunks=list(by_chunk)
    hits=[]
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
        for result in search(request['query'],model,dense,sparse,chunks,
                             top_k=min(request['limit'],len(chunks)),rerank=rerank):
            hits.extend((id,float(result.score)) for id in by_chunk[result.chunk])
        hits=sorted(hits,key=lambda x:(-x[1],x[0]))[:request['limit']]
    print(json.dumps({'hits':hits,'unique_chunks':len(chunks),'version':config['version'],
                      'dense_model':Path(config['dense']).name,'sparse_model':Path(config['sparse']).name}))


def discover(k,query,options,limit):
    """Recorded source spans only; selected evidence is resolved by retrieval.py."""
    if not available():
        return [],{'indexed_positions':0,'limitations':['Semble engine not provisioned; run ordinary upgrade']}
    state=state_path(); prefix=options.get('source_prefix',''); kind=options.get('kind')
    indexed=0; unavailable=0; invalid=0
    roots=k.q("MATCH (n:JItem) WHERE n.active=true AND n.kind='source' AND n.sourceKey STARTS WITH $p RETURN n.sourceKey,n.nativeId ORDER BY n.sourceKey",p=prefix)
    # Anonymous transient IPC, not a durable second representation or index.
    # Read each admitted source text only once; never fetch an original here.
    with tempfile.TemporaryFile(mode='w+t',encoding='utf8') as request:
        request.write(json.dumps({'query':query,'limit':limit})+'\n')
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
                request.write(json.dumps({'id':id,'key':key,'text':text,
                    'start_line':bisect_right(newlines,a-1)+1,
                    'end_line':bisect_right(newlines,b-2)+1},ensure_ascii=False)+'\n')
                indexed+=1
        request.seek(0)
        proc=subprocess.run([str(state/'semble-engine/bin/python'),str(Path(__file__).resolve()),
                             'worker',str(state/'models/semble-config.json')],
                            stdin=request,stdout=subprocess.PIPE,stderr=subprocess.PIPE,text=True,
                            env={**os.environ,'HF_HUB_OFFLINE':'1'},check=False)
    limitations=[]
    if unavailable: limitations.append(f'{unavailable} positions have no admitted text span for Semble')
    if invalid: limitations.append(f'{invalid} admitted spans failed integrity checks')
    if proc.returncode:
        return [],{'indexed_positions':indexed,'limitations':limitations+['Semble engine execution failed; no substitute used']}
    data=json.loads(proc.stdout); hits=data.pop('hits')
    if len(hits)>=limit: limitations.append('semble candidate result bound reached')
    return hits,{**data,'indexed_positions':indexed,'limitations':limitations}


if __name__=='__main__':
    if sys.argv[1]=='provision': provision(sys.argv[2])
    elif sys.argv[1]=='worker': worker(sys.argv[2])
    else: raise SystemExit('unknown Semble engine operation')
