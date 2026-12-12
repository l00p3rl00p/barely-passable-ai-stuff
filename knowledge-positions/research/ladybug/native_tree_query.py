"""Read-only Tree-sitter query over one admitted original, using the existing adapter."""
import json
import os
import subprocess

MAX_SOURCE=64*1024*1024
MAX_QUERY=16384
MAX_CAPTURE_BYTES=1400

def execute(k,args,Fault):
    from jitk_ladybug import identity,sha
    id=args['id']; limit=args.get('limit',50); query=args['query']
    if len(query.encode('utf-8'))>MAX_QUERY:
        raise Fault('invalid_input','Tree-sitter query exceeds 16384 UTF-8 bytes')
    if not k.q('MATCH (n:JItem {id:$id}) WHERE n.active=true RETURN n.id',id=id):
        raise Fault('version_conflict','Select an active canonical KP in the explicit scope')
    seed=k.source_position(id)
    if not seed: raise Fault('invalid_input','No source position for selected KP')
    source=seed['source']; key=source['key']; version=source['version']
    root=k.q("MATCH (n:JItem) WHERE n.active=true AND n.sourceKey=$key AND n.version=$v AND n.unitKey='0/node/0' RETURN n.id",key=key,v=version)
    if not root:
        raise Fault('unsupported_source','Selected source has no admitted Tree-sitter tree','unsupported')
    try: raw=k.source_bytes(key)
    except (OSError,ValueError):
        raise Fault('source_inaccessible','Current authoritative source cannot be read') from None
    if 'sha256:'+sha(raw)!=version:
        raise Fault('source_changed','Original changed; rescan before native query')
    if len(raw)>MAX_SOURCE:
        raise Fault('resource_bound','Source exceeds 64 MiB native query input bound','blocked')
    header=(json.dumps({'query':query,'limit':limit},ensure_ascii=False)+'\n').encode()
    adapter=os.environ.get('JITK_LADYBUG_EXTRACTOR','jitk-ladybug-native-adapter')
    try:
        p=subprocess.run([adapter,'--tree-query',k.extractor_key(key)],input=header+raw,stdout=subprocess.PIPE,stderr=subprocess.DEVNULL,timeout=30)
    except FileNotFoundError:
        raise Fault('adapter_unavailable','Existing native adapter is not installed','unsupported') from None
    except subprocess.TimeoutExpired:
        raise Fault('resource_bound','Native Tree-sitter query exceeded 30 seconds','blocked') from None
    if p.returncode:
        raise Fault('native_tree_query_failed','Native adapter could not execute the query; verify installed adapter version')
    try: result=json.loads(p.stdout)
    except (ValueError,UnicodeError):
        raise Fault('native_tree_query_failed','Invalid native adapter response') from None
    status=result.get('status')
    if status=='invalid_query':
        raise Fault('invalid_query','Tree-sitter rejected the query syntax for this grammar')
    if status in ('unsupported_source','unsupported_predicate'):
        raise Fault(status,'Selected grammar or host-defined predicate is unsupported by the native adapter','unsupported')
    if status!='ok':
        raise Fault('native_tree_query_failed','Unknown native query result')
    matches=result['matches']
    captures=[c for m in matches for c in m['captures']]
    if len(matches)>limit or len(captures)>200:
        raise Fault('native_tree_query_failed','Adapter exceeded result bounds')
    for c in captures:
        c['id']=identity(k.authority,key,version,c['kind'],f"0/node/{c['node_index']}")
    ids=list(dict.fromkeys(c['id'] for c in captures))
    rows=k.q('MATCH (n:JItem) WHERE n.active=true AND n.id IN $ids RETURN n.id,n.sourceKey,n.version,n.kind,n.unitKey,n.startByte,n.endByte,n.spanHash',ids=ids) if ids else []
    by_id={row[0]:row for row in rows}
    for c in captures:
        a,b=c['byte_span']; row=by_id.get(c['id'])
        if not 0<=a<=b<=len(raw) or row is None or tuple(row[1:])!=(key,version,c['kind'],f"0/node/{c['node_index']}",a,b,sha(raw[a:b])):
            raise Fault('native_position_mismatch','Query capture does not match an admitted canonical position; no inferred replacement')
        body=raw[a:b]
        c['source']=source
        c['currency']='exact'
        c['evidence']={'byte_span':[a,b],'span_sha256':sha(body),'source_sha256':version.removeprefix('sha256:')}
        if len(body)<=MAX_CAPTURE_BYTES:
            try: c['evidence']['text']=body.decode('utf-8')
            except UnicodeError: c['evidence']['text_unavailable']='non_utf8_capture'
        else: c['evidence']['text_unavailable']='capture_exceeds_inline_bound; resolve canonical ID'
    limitations=[]
    if result['truncated']: limitations.append('match or capture result limit reached')
    if result['match_limit_exceeded']: limitations.append('native query cursor match-state limit reached')
    if result['has_syntax_errors']: limitations.append('native tree contains syntax errors')
    return ('partial' if limitations else 'completed'),{'results':matches,'source':source,'coverage':{'complete':not limitations,'limitations':limitations,'basis':'one verified original source; native Tree-sitter query','returned_matches':len(matches),'returned_captures':len(captures)},'bounds':{'matches':limit,'captures':200,'source_bytes':MAX_SOURCE,'query_bytes':MAX_QUERY,'timeout_seconds':30,'inline_capture_bytes':MAX_CAPTURE_BYTES,'native_match_states':8192}}
