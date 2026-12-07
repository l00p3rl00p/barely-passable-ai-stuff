"""Opt-in live source reference acceptance against actual original documents.

Default URLs are official Ladybug, MCP, Rust, and JITK documentation. Supply
--url to test another exact public original URL. No fixture, saved response,
search snippet, redirect, or fallback source is used. The temporary database
is deleted at exit and source response bytes are not copied into the root.
"""
import argparse
import base64
import hashlib
import json
import os
from pathlib import Path
import sys
import tempfile
from urllib.parse import urlsplit

sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from jitk_ladybug import Kit
from mcp_seam import Seam
import remote_sources as remote

OFFICIAL=[
    'https://docs.ladybugdb.com/cypher/transaction/',
    'https://modelcontextprotocol.io/specification/2025-03-26/basic/transports',
    'https://py.sdk.modelcontextprotocol.io/run/authorization/',
    'https://doc.rust-lang.org/std/io/struct.BufWriter.html',
    'https://raw.githubusercontent.com/l00p3rl00p/barely-passable-ai-stuff/main/knowledge-positions/MISSION.md',
]

def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--url',action='append',dest='urls',help='Exact original documentation URL; use more than once')
    urls=parser.parse_args().urls or OFFICIAL
    # Prove public access does not depend on prior owner host provisioning,
    # a delegated CLI, or GitHub credential fallback. Keep all exact-source
    # admission, native observation, digest and resolution checks below.
    os.environ['JITK_LADYBUG_REMOTE_HOSTS']=''
    os.environ['JITK_LADYBUG_SOURCE_READERS']=''
    with tempfile.TemporaryDirectory() as d:
        folder=Path(d); root=folder/'empty-source-root'; root.mkdir(); db=folder/'documentation.lbdb'
        k=Kit(db,root,'live-documentation-acceptance')
        seam=Seam(k,workspace_local=True)
        scope={'project':k.authority}
        failed=[]
        try:
            for url in urls:
                try:
                    result=seam.invoke('scan',{'scope':scope,'sources':[url],'source_mode':'reference'})
                    assert result['outcome']=='completed',result
                    scan=result['data']['receipt']['sources'][0]
                    assert scan['status']=='admitted' and scan['count']>2
                    key=remote.locator(url)
                    row=next(r for r in k.list_sources() if r['key']==key)
                    assert row['locator']==url and row['mode']=='reference' and row['state']=='admitted'
                    root_id=k.q("MATCH (n:JItem) WHERE n.sourceKey=$k AND n.kind='source' AND n.active=true RETURN n.id",k=key)[0][0]
                    k.remote_cache.clear(); k.remote_observation_cache.clear()
                    resolved=k.resolve(root_id)
                    assert resolved['status']=='exact',resolved['status']
                    raw=base64.b64decode(resolved['bytes_base64'],validate=True)
                    assert row['version']=='sha256:'+hashlib.sha256(raw).hexdigest()
                    observation=k.native_observation(root_id)
                    kinds=sorted({r['kind'] for r in observation['payload']})
                    assert observation['completion']=='complete'
                    if urlsplit(url).path.endswith('.md'): assert 'markdown' in kinds
                    else: assert 'tree_sitter' in kinds
                    if not Path(key).suffix: assert row.get('parser_hint')=='html'
                    issues=k.verify_record(root_id)
                    assert not issues,issues
                    print(json.dumps({'url':url,'outcome':'admitted-and-exact-retrieval',
                        'records':row['count'],'bytes':len(raw),'version':row['version'],
                        'native_kinds':kinds,'parser_hint':row.get('parser_hint'),
                        'verification_issues':issues}),flush=True)
                    del raw,observation,resolved
                except (ValueError,AssertionError,OSError,StopIteration) as error:
                    # Explicitly fail, rather than manufacturing a pass from an
                    # unavailable or changed original. No replacement URL.
                    failed.append(url)
                    print(json.dumps({'url':url,'outcome':'failed','error':str(error)}),flush=True)
                finally:
                    k.remote_cache.clear();k.remote_observation_cache.clear()
            if not failed:
                result=seam.invoke('rescan',{'scope':scope})
                receipt=result['data']['receipt']
                assert result['outcome']=='no_op' and receipt['completion'],result
                assert receipt['sources_completed']==receipt['unchanged']==len(urls),receipt
                print(json.dumps({'full_rescan':result['outcome'],'unchanged_sources':receipt['unchanged']}),flush=True)
            assert k.q('MATCH (n:JNativeChunk) RETURN count(n)')==[[0]]
            assert all(row[0] is None for row in k.q('MATCH (n:JNative) RETURN n.sourceText'))
            assert not list(root.iterdir())
            print(json.dumps({'reference_source_copies':0,'native_chunks':0,'failed_urls':failed}),flush=True)
        finally:k.close()
        if failed: raise SystemExit(1)

if __name__=='__main__':
    main()
