"""Read-time, evidence-qualified history of an existing canonical source.

Historical vertices are transient source references, not KPs. Ancestry is
not event time, and neither an observed absence nor an edge implies causality.
"""
from collections import Counter
from hashlib import sha1, sha256
import json
import os
import re
import subprocess
import time
from urllib.parse import urlsplit
import remote_sources as remote
from ranked_pages import PAGE_BYTES

COMMIT = re.compile(r'^[a-f0-9]{40}$')

def git(root, *args, check=True):
    env = {k:v for k,v in os.environ.items() if not k.startswith('GIT_')}
    env['GIT_OPTIONAL_LOCKS'] = '0'
    env['GIT_NO_LAZY_FETCH'] = '1'
    env['GIT_GRAFT_FILE'] = os.devnull
    proc = subprocess.run(['git','--no-replace-objects','--literal-pathspecs','-C',str(root),*args],
                          env=env,capture_output=True,timeout=20)
    if check and proc.returncode:
        raise ValueError('git_history_unavailable')
    return proc

def local_history(k,key):
    from pathlib import Path
    source = k.path(key)
    if source != k.root / key:
        raise ValueError('source_path_alias_not_supported')
    root = Path(os.fsdecode(git(source.parent,'rev-parse','--show-toplevel').stdout.rstrip(b'\n'))).resolve()
    path = source.relative_to(root).as_posix()
    # Verify content-addressed objects actually match their identifiers.
    # The selected commit and tree path are checked without scanning the corpus.
    def object_bytes(kind,obj):
        size=int(git(root,'cat-file','-s',obj).stdout)
        if size>remote.byte_limit():
            raise ValueError('source_too_large')
        raw=git(root,'cat-file',kind,obj).stdout
        if len(raw)!=size:
            raise ValueError('source_size_mismatch')
        digest=sha1(kind.encode()+b' '+str(size).encode()+b'\0'+raw).hexdigest()
        if digest!=obj:
            raise ValueError('git_object_integrity_mismatch')
        return raw
    def tree_entry(obj,name):
        raw=object_bytes('tree',obj)
        cursor=0
        entries=[]
        while cursor<len(raw):
            stop=raw.find(b'\0',cursor)
            if stop<0 or stop+21>len(raw):
                raise ValueError('git_tree_integrity_mismatch')
            mode,sep,entry=raw[cursor:stop].partition(b' ')
            if not sep:
                raise ValueError('git_tree_integrity_mismatch')
            if entry==name:
                entries.append((mode,raw[stop+1:stop+21].hex()))
            cursor=stop+21
        if len(entries)!=1:
            raise ValueError('regular_source_blob_unavailable')
        return entries[0]
    # No historical symlink, submodule, alias or alternate path.
    def read(rev):
        commit=object_bytes('commit',rev)
        line=commit.partition(b'\n')[0]
        if not line.startswith(b'tree ') or not COMMIT.fullmatch(line[5:].decode('ascii')):
            raise ValueError('git_commit_integrity_mismatch')
        obj=line[5:].decode('ascii')
        parts=os.fsencode(path).split(b'/')
        for index,name in enumerate(parts):
            mode,obj=tree_entry(obj,name)
            if index<len(parts)-1 and mode!=b'40000':
                raise ValueError('regular_source_blob_unavailable')
            if index==len(parts)-1 and mode not in (b'100644',b'100755'):
                raise ValueError('regular_source_blob_unavailable')
        return object_bytes('blob',obj)
    shallow=git(root,'rev-parse','--is-shallow-repository').stdout.strip()==b'true'
    def ancestry(a,b):
        try:
            result=git(root,'merge-base','--is-ancestor',a,b,check=False).returncode
        except (OSError,subprocess.SubprocessError):
            return 'unknown'
        return {0:'ancestor',1:'unknown' if shallow else 'not_ancestor'}.get(result,'unknown')
    return read,ancestry,'local_git',path

def github_history(k,key,meta,authorized):
    # The caller must already have owner/workspace/source-history authority.
    # An anonymous read of a registered file does not grant older revisions.
    if not authorized:
        raise ValueError('historical_source_access_not_authorized')
    u=urlsplit(meta['url'])
    parts=u.path.lstrip('/').split('/',3)
    if u.hostname!='raw.githubusercontent.com' or len(parts)!=4 or not COMMIT.fullmatch(parts[2]):
        raise ValueError('commit_pinned_github_source_required')
    owner,repo,_,path=parts
    def read(rev):
        return remote.fetch(f'https://raw.githubusercontent.com/{owner}/{repo}/{rev}/{path}',k.remote_credential_db)
    def ancestry(a,b):
        try:
            body=json.loads(remote.fetch(f'https://api.github.com/repos/{owner}/{repo}/compare/{a}...{b}',k.remote_credential_db))
            if body['base_commit']['sha']!=a:
                return 'unknown'
            commits=body['commits']
            # A truncated compare cannot attest to the exact requested head.
            if body['total_commits']!=len(commits) or not commits or commits[-1]['sha']!=b:
                return 'unknown'
            if body['status']=='ahead' and body['behind_by']==0 and body['merge_base_commit']['sha']==a:
                return 'ancestor'
            if body['status']=='diverged' and body['behind_by']>0:
                return 'not_ancestor'
        except (OSError,ValueError,KeyError,TypeError,IndexError):
            pass
        return 'unknown'
    return read,ancestry,'github_pinned',f'{owner}/{repo}/{path}'

def history(k,anchor,request,authorized=False):
    revisions=request['revisions']
    if len(revisions)<2 or len(set(revisions))!=len(revisions) or any(not COMMIT.fullmatch(r) for r in revisions):
        raise ValueError('distinct full Git commit IDs required')
    if request.get('id')!=anchor['id'] or anchor['kind']!='source':
        raise ValueError('temporal history requires a selected source KP')
    key=anchor['source']['key']
    result={'anchor':anchor['id'],'provider':None,'nodes':[],'edges':[],'comparisons':[],
            'recurrences':[],'complete':False,'basis':'explicit selected Git revisions; source bytes and verified ancestry only; no persistent KPs'}
    if not authorized:
        result['reason']='historical_source_access_not_authorized'
        return result
    # Resolve the selected active source against its authoritative current bytes.
    # A stale source is not permission to reinterpret the canonical anchor.
    try:
        verified=k.resolve(anchor['id'])['status']
        if verified!='exact':
            result['reason']=verified
            return result
        meta=k.remote_meta(key) if key.startswith('remote/') else None
        if meta:
            read,ancestry,provider,path=github_history(k,key,meta,authorized)
        else:
            read,ancestry,provider,path=local_history(k,key)
    except (OSError,ValueError,subprocess.SubprocessError) as e:
        result['reason']=str(e) if isinstance(e,ValueError) else 'history_provider_unavailable'
        return result
    result['provider']=provider
    needle=request.get('needle')
    literal=needle.encode('utf-8') if needle is not None else None
    if literal==b'':
        raise ValueError('empty temporal literal')
    if literal is not None and len(literal)>remote.byte_limit():
        raise ValueError('temporal_literal_too_large')
    deadline=time.monotonic()+20 # same cooperative read period as native remote source access
    previous=None
    # Only two adjacent source versions are held for transition comparison.
    run=[]
    # Reuse the existing retrieval response byte budget, reserving continuation IDs.
    used=4096+43*len(revisions)
    arrays=('nodes','edges','comparisons','recurrences')
    for rev in revisions:
        if time.monotonic()>=deadline:
            result['reason']='history_read_period_exhausted'
            result['remaining_revisions']=revisions[len(result['nodes']):]
            break
        checkpoints={name:len(result[name]) for name in arrays}
        node={'revision':rev,'source_key':key,'path':path,'status':'unavailable'}
        try:
            raw=read(rev)
            node.update(status='verified',source_sha256=sha256(raw).hexdigest(),source_bytes=len(raw))
            if literal is not None:
                offset=raw.find(literal)
                node['literal']={'present':offset>=0,'witness_byte_span':[offset,offset+len(literal)] if offset>=0 else None}
            lines=Counter(raw.splitlines(keepends=True))
        except (OSError,ValueError,subprocess.SubprocessError) as e:
            node['reason']=str(e) if isinstance(e,ValueError) else 'revision_read_unavailable'
            lines=None
        result['nodes'].append(node)
        if previous is not None:
            prior,old=previous
            relation=ancestry(prior['revision'],rev) if time.monotonic()<deadline else 'unknown'
            pair={'from':prior['revision'],'to':rev,'ancestry':relation,'status':'unavailable'}
            if old is not None and lines is not None:
                pair.update(status='verified',added_lines=sum((lines-old).values()),
                            removed_lines=sum((old-lines).values()),
                            same_bytes=prior['source_sha256']==node['source_sha256'])
            result['comparisons'].append(pair)
            if relation=='ancestor' and pair['status']=='verified':
                result['edges'].append({'from':prior['revision'],'to':rev,'relation':'verified_ancestor',
                                        'source_versions':[prior['source_sha256'],node['source_sha256']]})
            else:
                run=[]
        if node['status']=='verified' and literal is not None:
            if node['literal']['present']:
                if len(run)>=2 and not run[-1]['literal']['present'] and run[0]['literal']['present']:
                    result['recurrences'].append({'revisions':[n['revision'] for n in run]+[rev],
                        'witnesses':[{'revision':n['revision'],'source_sha256':n['source_sha256'],**n['literal']} for n in run+[node]]})
                run=[node]
            elif run:
                run.append(node)
        else:
            run=[]
        used+=sum(len(json.dumps(item,separators=(',',':')).encode('utf-8'))+1
                  for name in arrays for item in result[name][checkpoints[name]:])
        if used>PAGE_BYTES:
            for name in arrays: del result[name][checkpoints[name]:]
            result['reason']='history_response_byte_budget_exhausted'
            result['remaining_revisions']=revisions[len(result['nodes']):]
            break
        previous=(node,lines)
    result['complete']=len(result['nodes'])==len(revisions) and all(n['status']=='verified' for n in result['nodes']) and all(p['ancestry']!='unknown' for p in result['comparisons'])
    return result
