"""Bounded read-only retrieval over existing canonical records; no persistent index."""
from collections import deque
from concurrent.futures import ThreadPoolExecutor
from itertools import islice
from difflib import SequenceMatcher
import re, math, hashlib, json
from time import monotonic
from collections import Counter
from functools import lru_cache
import networkx as nx
import remote_sources as remote_url

# Web originals read at once by ranked search.
REMOTE_READERS=8
METHODS=('exact','structural','vector','ngram_vector','semantic_vector','fuzzy','token_overlap','ranked','resonance','graph','hybrid','lexical','semble')
ALGORITHMS=('bfs','dfs','shortest_path','reachable','topological_sort','union_find','cycle','connected_components','bipartite','flood_fill','minimum_spanning_forest','ancestors','descendants','neighborhood')
VECTOR_METHODS=('vector','ngram_vector','semantic_vector')
VECTOR_METRICS=('cosine','distance','dot_product','inner_product')
VECTOR_METRIC_GUIDANCE={
    'cosine':'Native cosine similarity, higher is closer; positive-only scores.',
    'distance':'Native Euclidean distance, lower is closer; normalized score is max(0, 1-distance/2) for unit vectors.',
    'dot_product':'Native dot product, higher is closer; positive-only scores for unit vectors.',
    'inner_product':'Native inner product, higher is closer; positive-only scores for unit vectors.'}
DEFAULT_HYBRID_METHODS=('structural','ngram_vector','semantic_vector','resonance')
BASE=('exact','structural','vector','ngram_vector','semantic_vector','fuzzy','token_overlap','ranked','resonance','lexical','semble')
def terms(s): return set(re.findall(r'\w+',str(s).casefold()))
def similarity(query, candidate, method):
    q=terms(query); c=terms(candidate)
    if not q or not c: return 0.0
    if method=='token_overlap': return len(q & c)/len(q | c)
    return sum(max(SequenceMatcher(None,a,b,autojunk=False).ratio() for b in c) for a in q)/len(q)

def traverse(k, root, filters):
    if not k.source_position(root): raise ValueError("unknown_id")
    # Candidate verification traverses recorded edges without reading originals.
    candidate=filters.get('verification')=='candidate'
    direction=filters.get('direction','both'); kinds=filters.get('relation_types',[])
    hops=filters.get('hops',1); budget=filters.get('node_limit',100); limit=filters.get('limit',20)
    seen={root}; queue=deque([(root,0)]); edges={}; truncated=False; stale=False
    currency={}
    def current(i):
        if candidate: return True
        if i not in currency:
            try: currency[i]=k.resolve(i)['status'] in ('exact','unresolved_location')
            except (ValueError,OSError): currency[i]=False
        return currency[i]
    while queue:
        u,depth=queue.popleft()
        if depth>=hops: continue
        if not current(u): stale=True; continue
        rows,more=k.bounded_neighbors(u,direction,kinds,limit)
        if more: truncated=True
        for e in rows:
            if kinds and e['predicate'] not in kinds: continue
            if direction=='outgoing' and e['subject']!=u or direction=='incoming' and e['target']!=u: continue
            v=e['target'] if e['subject']==u else e['subject']
            if not current(v): stale=True; continue
            key=(e['subject'],e['target'],e['predicate'],str(e['evidence']))
            if key not in edges and len(edges)>=limit:
                truncated=True; continue
            if v not in seen:
                if len(seen)>=budget: truncated=True; continue
                seen.add(v);queue.append((v,depth+1))
            key=(e['subject'],e['target'],e['predicate'],str(e['evidence']))
            if key not in edges and len(edges)>=limit:
                truncated=True; continue
            edges[key]=e
    g=nx.DiGraph() if direction!='both' else nx.Graph()
    directed=nx.DiGraph(); directed.add_node(root)
    g.add_node(root)
    for e in edges.values():
        a,b=e['subject'],e['target']; directed.add_edge(a,b)
        g.add_edge(b,a) if direction=='incoming' else g.add_edge(a,b)
    algorithm=filters.get('algorithm','bfs'); target=filters.get('target')
    if algorithm=='shortest_path':
        if not target: raise ValueError('shortest_path requires target')
        if not k.source_position(target): raise ValueError("unknown_id")
        result=nx.shortest_path(g,root,target) if target in g and nx.has_path(g,root,target) else None
    elif algorithm=='dfs': result=list(nx.dfs_preorder_nodes(g,root))
    elif algorithm=='reachable': result=bool(target in g and nx.has_path(g,root,target)) if target else sorted(nx.descendants(g,root))
    elif algorithm=='topological_sort':
        result=list(nx.topological_sort(directed)) if nx.is_directed_acyclic_graph(directed) else None
    elif algorithm=='cycle':
        result=[list(x) for x in nx.find_cycle(directed)] if not nx.is_directed_acyclic_graph(directed) else []
    elif algorithm=='connected_components': result=[sorted(c) for c in nx.connected_components(directed.to_undirected())]
    elif algorithm=='union_find':
        uf=nx.utils.UnionFind(directed.nodes)
        for a,b in directed.edges: uf.union(a,b)
        result=[sorted(c) for c in uf.to_sets()]
    elif algorithm=='bipartite': result=nx.is_bipartite(directed.to_undirected())
    elif algorithm=='flood_fill': result=sorted(nx.node_connected_component(directed.to_undirected(),root))
    elif algorithm=='minimum_spanning_forest': result=[list(x) for x in nx.minimum_spanning_tree(directed.to_undirected()).edges]
    elif algorithm=='ancestors': result=sorted(nx.ancestors(directed,root))
    elif algorithm=='descendants': result=sorted(nx.descendants(directed,root))
    elif algorithm=='neighborhood': result=list(nx.bfs_tree(g,root))
    else: result=list(nx.bfs_tree(g,root))
    limitations=[]
    if truncated: limitations.append('node or edge budget reached')
    if stale: limitations.append('Stale or inaccessible graph endpoints excluded')
    # A bounded view cannot establish absence of a path outside its radius.
    if algorithm=='topological_sort' and result is None: limitations.append('cycle in selected directed graph; topological order not applicable')
    if target and (result is None or result is False): limitations.append('no path in bounded returned graph; global reachability unknown')
    return {'edges':list(edges.values()),'ids':list(nx.bfs_tree(g,root)),'algorithm':algorithm,'result':result,'view':{'direction':direction,'native_edge_direction_preserved':True,'cost':'unit hops' if algorithm in ('shortest_path','minimum_spanning_forest') else None,'scope':'bounded returned subgraph'},
            'coverage':{'complete':not limitations,'limitations':limitations,'hops':hops,'node_limit':budget,'edge_limit':limit}}

STOP=set("what why how when where does do did is are was were the a an to of in and or for from on with it its can could should we our you your this that be been have has had about which same never really thing learn".split())
@lru_cache(maxsize=8192)
def stem(w):
    for suffix in ('ation','ing','ed','es','s'):
        if w.endswith(suffix) and len(w)-len(suffix)>=4: return w[:-len(suffix)]
    return w
def tokens(text):
    return [stem(w) for w in re.findall(r"[a-z0-9]+",text.lower()) if w not in STOP]
# Explicit, deterministic query expansion; terms are leads, never assertions.
EXPANSIONS={'shrink':['reclaim','compact','reusable','vacuum','physical','size'],
            'twice':['duplicate','duplication','repeat','redundant','copy'],
            'eras':['blank','lost','loss','remove','discard'],
            'stor':['persist','payload','representation']}

def admitted_positions(k, ids):
    """Exact existing native identities, batched through the same native owner's PK lookup."""
    found={}
    for start in range(0,len(ids),256):
        rows=k.q('UNWIND $rows AS row MATCH (n:JItem {id:row.id}) WHERE n.active=true RETURN n.id,n.nativeId,n.unitKey,n.kind,n.sourceKey,n.version',
                 rows=[{'id':i} for i in ids[start:start+256]])
        found.update({r[0]:r[1:] for r in rows})
    return found

POSITION_MAP_LIMIT=8

def map_positions(k,hits):
    """Attach existing active fine-grained KPs for each verified whole-original
    byte_span. Ranked passages are windows that can span several native units,
    so positions that contain the evidence come first (finest first), then
    positions that overlap it, in source order. The hit id (source root) is
    unchanged; these are recorded canonical positions from the same source
    version, never new IDs. One bounded native query per result page."""
    spans=[{'i':n,'key':h['source']['key'],'v':h['source']['version'],'a':h['evidence']['byte_span'][0],'b':h['evidence']['byte_span'][1]}
           for n,h in enumerate(hits) if (h.get('evidence') or {}).get('byte_span')]
    if not spans: return
    rows=k.q('UNWIND $spans AS s MATCH (n:JItem) WHERE n.active=true AND n.sourceKey=s.key AND n.version=s.v '
             "AND n.kind<>'source' AND n.startByte IS NOT NULL AND n.startByte<s.b AND n.endByte>s.a "
             'RETURN s.i,s.a,s.b,n.id,n.kind,n.startByte,n.endByte',spans=spans)
    found={}
    for n,a0,b0,i,kind,a,b in rows:
        contains=a<=a0 and b>=b0
        found.setdefault(n,[]).append(((0,b-a,a) if contains else (1,a,b-a),i,kind,a,b,contains))
    for n,cands in found.items():
        hits[n]['positions']=[{'id':i,'kind':kind,'byte_span':[a,b],'relation':'contains_evidence' if c else 'overlaps_evidence'}
                              for _,i,kind,a,b,c in sorted(cands)[:POSITION_MAP_LIMIT]]

def ranked(k,query,options,*,collect_limit=None,collect_bytes=None):
    """Rank verified original text or the existing native text positions.
    No new persistent representation. Native coordinates are never ZIP/PDF offsets.
    """
    from pathlib import Path
    from jitk_ladybug import identity
    from native_retrieval import BINARY_SUFFIXES, native_text_units, evidence as native_evidence
    original=set(tokens(query)); q=Counter({w:1.0 for w in original})
    for w in original:
        for synonym in EXPANSIONS.get(w,[]): q.setdefault(stem(synonym),0.35)
    started=monotonic(); timings=Counter(); metadata={}
    limit=collect_limit if collect_limit is not None else options.get('limit',50); cap=options.get('candidate_limit')
    if options.get('kind') not in (None,'source','office_xml_node','pdf_page_text','text','rendered_dom','document_text'):
        raise ValueError('ranked supports source roots and native text positions')
    if 'threshold' in options: raise ValueError('ranked scores are not normalized; threshold not applicable')
    if not q: return {'results':[], 'coverage':{'complete':False,'limitations':['No discriminating query terms']},'graph':None}
    query_rows="MATCH (n:JItem),(s:JNative) WHERE s.id=n.nativeId AND n.active=true AND n.kind='source' AND n.sourceKey STARTS WITH $p RETURN n.id,n.sourceKey,n.version,s.id ORDER BY n.sourceKey,n.id SKIP $skip LIMIT $batch"
    batch_size=options.get('batch_size',20)
    if type(batch_size) is not int or batch_size<1: raise ValueError('invalid batch size')
    df=Counter(); docs=[]; limitations=[]; remote_attempts=0
    k.remote_fetch_budget=options.get('remote_limit')
    considered=0; searched=0
    def source_rows():
        skip=0
        while True:
            batch=batch_size if cap is None else min(batch_size,cap+1-skip)
            t=monotonic(); rows=k.q(query_rows,p=options.get('source_prefix',''),skip=skip,batch=batch); timings['source_query_seconds']+=monotonic()-t
            for row in rows:
                if cap is not None and skip>=cap:
                    limitations.append('Source candidate budget reached'); return
                skip+=1
                yield row
            if len(rows)<batch: return
    def passages(body,title,byte_offsets=False):
        lines=body.splitlines(keepends=True); seen=set(title); scored=[]; start=0; byte_start=0
        for n in range(0,len(lines),3):
            passage=''.join(lines[n:n+6]); offset=start
            step=''.join(lines[n:n+3]); start+=len(step)
            byte_offset=byte_start
            if byte_offsets: byte_start+=len(step.encode('utf8'))
            windows=((offset+j,passage[j:j+1400]) for j in range(0,len(passage),1000)) if len(passage)>1400 else [(offset,passage)]
            for off,text in windows:
                counts=Counter(tokens(text)); seen.update(counts)
                matched=set(q)&(counts.keys()|title.keys())
                if matched: scored.append((byte_offset+len(passage[:off-offset].encode('utf8')) if byte_offsets else off,text,Counter({w:counts[w] for w in matched}),matched,sum(counts.values())))
        return scored,seen
    def read_ahead(pool):
        """Same rows in the same order; the next few web originals are read at once.

        Only the network read runs in the pool. Native queries, budgets and the
        version check stay on this thread.
        """
        rows=source_rows()
        while chunk:=list(islice(rows,REMOTE_READERS)):
            started_reads=0; seen_remote=0; pending=[]
            for row in chunk:
                path=row[1]; meta=k.remote_meta(path) if path.startswith('remote/') else None
                read=None
                budget=k.remote_fetch_budget
                if meta: seen_remote+=1
                if (meta and meta['url'].startswith('https://') and path not in k.remote_cache
                        and (budget is None or (remote_attempts+seen_remote<=budget and k.remote_fetches+started_reads<budget))):
                    # A locator that no longer matches is left to source_bytes to reject.
                    try: matches=remote_url.locator(meta['url'])==path
                    except ValueError: matches=False
                    if matches: read=pool.submit(remote_url.fetch,meta['url'],k.remote_credential_db); started_reads+=1
                pending.append((row,meta,read))
            yield from pending
    with ThreadPoolExecutor(REMOTE_READERS) as pool:
     for (root,path,version,ref),remote,read in read_ahead(pool):
        considered+=1
        if remote: metadata[path]=remote
        if remote:
            if k.remote_fetch_budget is not None and remote_attempts>=k.remote_fetch_budget:
                limitations.append('Remote candidate fetch budget reached'); continue
            remote_attempts+=1
        t=monotonic()
        try:
            if read is not None:
                k.remote_fetches+=1
                if len(k.remote_cache)>=4: k.remote_cache.clear()
                k.remote_cache[path]=read.result()
            raw=k.source_bytes(path)
        except (ValueError,OSError):
            limitations.append('source_inaccessible'); continue
        finally: timings['source_read_seconds']+=monotonic()-t
        if 'sha256:'+hashlib.sha256(raw).hexdigest()!=version:
            limitations.append('source_changed'); continue
        title=Counter(tokens(path)); body=None
        if Path(k.extractor_key(path)).suffix.lower() not in BINARY_SUFFIXES:
            try: body=raw.decode('utf8')
            except UnicodeError: pass
        if body is not None:
            searched+=1
            if options.get('kind') not in (None,'source'): continue
            t=monotonic(); scored,seen=passages(body,title,byte_offsets=True); timings['projection_seconds']+=monotonic()-t
            df.update(seen & q.keys())
            if scored: docs.append((root,path,version,title,scored,None,ref,len(raw)))
            continue
        # The previously admitted native observation is independently verified
        # against the current original, including its stable parser digest.
        try:
            t=monotonic(); obs=k.read_observation(ref); timings['native_observation_seconds']+=monotonic()-t
            t=monotonic()
            if obs['completion']!='complete': raise ValueError('incomplete_native_payload')
            seen=set(); found_native_text=False; eligible=False; pending=[]
            for unit in native_text_units(obs):
                found_native_text=True
                if options.get('kind') not in (None,unit['kind']): continue
                eligible=True
                scored,terms=passages(unit['text'],Counter())
                seen.update(terms)
                if scored:
                    i=identity(k.authority,path,version,unit['kind'],unit['unit_key'])
                    pending.append((i,path,version,Counter(),scored,unit,ref,len(raw)))
            if not found_native_text:
                limitations.append('native_output_has_no_searchable_text'); continue
            if not eligible and options.get('kind')=='source': limitations.append('native_text_positions_excluded_by_kind')
            searched+=1
            df.update(seen & q.keys()); docs.extend(pending)
            timings['projection_seconds']+=monotonic()-t
        except (ValueError,KeyError,TypeError,OSError,UnicodeError) as exc:
            code=str(exc)
            limitations.append(code if code in ('source_changed','source_inaccessible','corrupt_record','incomplete_native_payload') else 'native_text_retrieval_failed')
    t=monotonic(); idf={w:math.log(1+(searched-df[w]+.5)/(df[w]+.5)) for w in q}
    hits=[]
    for i,path,v,title,scored,unit,ref,source_size in docs:
        best=None
        for offset,p,counts,matched,token_count in scored:
            score=sum(q[w]*idf[w]*(counts[w]/(counts[w]+.8+token_count/180)+1.5*bool(title[w])) for w in matched)
            score*=sum(q[w] for w in matched)/sum(q.values())
            if query.casefold() in p.casefold(): score+=sum(idf.values())
            if len(original & matched)>=2: score*=1.25
            if best is None or score>best[0]: best=(score,offset,p,matched)
        hits.append((best[0],i,path,v,*best[1:],unit,ref,title,source_size))
    ordered=sorted(hits,key=lambda h:(-h[0],h[2],h[1]))
    timings['rank_seconds']=monotonic()-t
    results=[]; rejected=[]; result_bytes=0; snapshot_bound=False; verified={}; evidence_started=monotonic()
    for index,(score,i,path,v,offset,p,matched,unit,ref,title,source_size) in enumerate(ordered):
        if len(results)>=limit: break
        if index%256==0:
            # Verify each bounded block once, preserving the existing rank and
            # exact admitted identity check (including corrupt/rejected leads).
            ids=[h[1] for h in ordered[index:index+256] if h[7] is not None]
            t=monotonic(); verified=admitted_positions(k,ids); timings['identity_query_seconds']+=monotonic()-t
            timings['identity_query_batches']+=bool(ids)
        currency='exact'; evidence=None
        if unit is not None:
            # The candidate must be an existing active KP from this precise
            # observation. Never invent an ID from a newly parsed source.
            if verified.get(i)!=[ref,unit['unit_key'],unit['kind'],path,v]:
                currency='corrupt_record'; limitations.append('native_position_not_admitted')
            else:
                bstart=len(unit['text'][:offset].encode('utf8')); b=p.encode('utf8')
                evidence={'text':p,'native_span':unit['location'],
                          'text_range_utf8_byte':[bstart,bstart+len(b)],
                          'excerpt_sha256':hashlib.sha256(b).hexdigest(),
                          **native_evidence(unit,v)}
        else:
            # The original was already fetched, hash-verified and strictly
            # decoded before scoring. These bytes are its exact selected span.
            b=p.encode('utf8')
            evidence={'text':p,'byte_span':[offset,offset+len(b)],'extent':'whole_original' if offset==0 and len(b)==source_size else 'source_span','span_sha256':hashlib.sha256(b).hexdigest()}
        hit={'id':i,'source':{'authority':k.authority,'key':path,'version':v},'kind':unit['kind'] if unit else 'source','method':'ranked','matched_methods':['ranked'],'score':score,'currency':currency,'matched_terms':sorted(matched),'excerpt_matches':sorted(set(tokens(evidence['text'])) & set(q)) if evidence else [],'title_matches':sorted(set(title)&set(q)),'expanded_terms':sorted(set(q)-original),'evidence':evidence}
        if path in metadata: hit['source'].update(url=metadata[path]['url'],mode=metadata[path]['mode'])
        if evidence is None:
            if collect_limit is not None and len(rejected)>=collect_limit:
                snapshot_bound=True; break
            rejected.append(hit)
        else:
            if collect_bytes is not None:
                size=len(json.dumps(hit,ensure_ascii=False,separators=(',',':')).encode('utf8'))
                if result_bytes+size>collect_bytes:
                    snapshot_bound=True; break
                result_bytes+=size
            results.append(hit)
    if len(results)<limit and not snapshot_bound:
        for hit in rejected[:limit-len(results)]:
            if collect_bytes is not None:
                size=len(json.dumps(hit,ensure_ascii=False,separators=(',',':')).encode('utf8'))
                if result_bytes+size>collect_bytes:
                    snapshot_bound=True; break
                result_bytes+=size
            results.append(hit)
    timings['evidence_seconds']=monotonic()-evidence_started
    t=monotonic(); map_positions(k,results); timings['position_map_seconds']=monotonic()-t
    if collect_bytes is not None:
        # positions are part of each stored row: keep the snapshot within its
        # byte bound by dropping trailing rows (the bounded-snapshot contract).
        total=sum(len(json.dumps(h,ensure_ascii=False,separators=(',',':')).encode('utf8')) for h in results)
        while results and total>collect_bytes:
            total-=len(json.dumps(results.pop(),ensure_ascii=False,separators=(',',':')).encode('utf8')); snapshot_bound=True
    timings['total_seconds']=monotonic()-started
    return {'results':results,'timings':{key:round(value,6) for key,value in timings.items()},'coverage':{'complete':not limitations,'limitations':sorted(set(limitations)),'sources_considered':considered,'batch_size':batch_size,'sources_searched':searched,'remote_attempted':remote_attempts,'matching_sources':len(set(h[2] for h in hits)),'matching_positions':len(hits),'returned_results':len(results),'results_truncated':len(hits)>limit or snapshot_bound},'rejected_leads':rejected,'graph':None}

def search(k,query,method,options,*,collect=False):
    from jitk_ladybug import failure_phase
    if method=='ranked':
        with failure_phase('retrieval_ranked'): return ranked(k,query,options)
    limit=options.get('limit',50); prefix=options.get('source_prefix',''); kind=options.get('kind')
    threshold=options.get('threshold',0.72 if method=='fuzzy' else 0.1)
    limitations=[]; candidates={}; ranks={}; method_counts={}; ranked_coverage=None; profile_coverages={}; vector_signals={}; vector_diagnostics={}
    methods=options.get('methods',list(DEFAULT_HYBRID_METHODS)) if method=='hybrid' else [method]
    if method=='hybrid' and 'lexical' in methods:
        methods=[m for m in methods if m!='lexical']+['lexical']
    # Candidate verification: discover recorded identities, scores, metadata
    # and method contributions without acquiring any original. Results are
    # leads (currency 'unverified'), never evidence; resolve to verify.
    candidate=options.get('verification','original')=='candidate'
    # Fuse recorded candidates first; only the selected results need original
    # resolution. Explicit ranked remains an independent original-content search.
    deferred_verification=method in ('hybrid','graph','semble')
    if candidate:
        if 'ranked' in methods:
            if method=='ranked': raise ValueError('candidate verification excludes ranked, which reads originals')
            methods=[m for m in methods if m!='ranked']
            limitations.append('ranked excluded: candidate verification reads no originals')
    metric=options.get('vector_metric','cosine')
    if metric not in VECTOR_METRICS: raise ValueError('unsupported_vector_metric')
    if 'vector_metric' in options and not any(m in VECTOR_METHODS for m in methods): raise ValueError('vector_metric requires a vector retrieval method')
    def accept(i,score,m,raw_score=None):
        if i in ranks:
            r={'source':ranks[i]['source'],'kind':ranks[i]['kind']}
        else: r=k.source_position(i)
        if not r: return
        if prefix and not r['source']['key'].startswith(prefix) or kind and r['kind']!=kind: return
        if i not in candidates:
            candidates[i]={'id':i,'source':r['source'],'kind':r['kind'],'method':method,'currency':ranks[i]['currency'] if i in ranks else ('unverified' if candidate or deferred_verification else k.resolve(i)['status']),'score':0,'matched_methods':[],'signals':{}}
            if candidate:
                meta=k.remote_meta(r['source']['key']) if r['source']['key'].startswith('remote/') else None
                candidates[i].update(verification='candidate',kind=r.get('kind'),location=r.get('location'),
                                     **({'locator':meta['url'],'mode':meta.get('mode')} if meta else {}))
        if m in candidates[i]['matched_methods']: return
        candidates[i]['matched_methods'].append(m)
        candidates[i]['score']+=score
        candidates[i]['signals'][m]={'score':raw_score if raw_score is not None else score,'fusion_contribution':score}
        if (i,m) in vector_signals: candidates[i]['signals'][m].update(vector_signals[i,m])
        if i in ranks:
            candidates[i]['currency']=ranks[i]['currency']
            candidates[i]['evidence']=ranks[i]['evidence']; candidates[i]['matched_terms']=ranks[i]['matched_terms']
            if 'positions' in ranks[i]: candidates[i]['positions']=ranks[i]['positions']
    def check_native_text_coverage(m):
        if m not in ('lexical','fuzzy','token_overlap'): return
        # These existing column-only methods cannot inspect non-persisted native
        # reference text. Ranked explicitly reads and verifies original content.
        rows=k.q("MATCH (n:JItem),(s:JNative) WHERE s.id=n.nativeId AND n.active=true AND n.kind='source' AND n.sourceKey STARTS WITH $p AND s.sourceText IS NULL RETURN n.id LIMIT 1",p=prefix)
        if rows:
            limitations.append(m+' native text not present in columns; use ranked')
    def base(m):
        nonlocal ranked_coverage
        if m=='lexical':
            cap=min(200,options.get('candidate_limit',max(limit*3,10)))
            diagnostics={}
            scope_ids=None
            if method=='hybrid':
                scope_ids=[r['id'] for r in sorted(candidates.values(),key=lambda r:(-r['score'],r['id']))[:cap]]
                if not scope_ids:
                    limitations.append('lexical skipped: no preceding candidates')
                    return []
            ids=k.lexical_ids(query,cap,prefix,kind,candidate_ids=scope_ids,diagnostics=diagnostics)
            limitations.extend(diagnostics.get('limitations',[]))
            if diagnostics.get('candidate_bound_reached'): limitations.append('lexical candidate result bound reached')
            return [(i,1.0) for i in ids]
        check_native_text_coverage(m)
        if m=='semble':
            from semble_retrieval import discover
            cap=min(200,options.get('candidate_limit',max(limit*3,10)))
            hits,coverage=discover(k,query,options,cap)
            profile_coverages[m]=coverage
            limitations.extend(coverage.get('limitations',[]))
            return hits
        if m=='resonance':
            requested=options.get('candidate_limit',limit)
            if requested>100: limitations.append('resonance candidate retrieval limited to 100 observations')
            rows=k.activation(query,limit=min(100,requested),verify=not (candidate or deferred_verification))
            if not rows: limitations.append('No matching learned-use observations; resonance cannot corroborate')
            return [(r['id'],r['score']) for r in rows]
        if m=='ranked':
            r=ranked(k,query,options); ranked_coverage=r['coverage']; limitations.extend(r['coverage']['limitations']); ranks.update({x['id']:x for x in r['results']}); return [(x['id'],x['score']) for x in r['results']]
        if m in ('fuzzy','token_overlap'):
            # Scope and bound are enforced before deterministic scoring. Native source
            # root text and named units are reused, never copied into another index.
            cap=options.get('candidate_limit',5000)
            rows=k.q("MATCH (n:JItem),(s:JNative) WHERE s.id=n.nativeId AND n.active=true AND (n.kind='source' OR n.name IS NOT NULL OR n.nameFromSpan=true) AND n.sourceKey STARTS WITH $p RETURN n.id,n.sourceKey,coalesce(n.name,CASE WHEN n.nameFromSpan=true THEN substring(s.sourceText,n.startChar+1,n.endChar-n.startChar) ELSE NULL END),coalesce(n.lexical,substring(s.sourceText,n.startChar+1,n.endChar-n.startChar)),n.kind ORDER BY n.sourceKey,n.id LIMIT $cap",p=prefix,cap=cap+1)
            if len(rows)>cap: limitations.append('similarity candidate budget reached')
            scored=[]
            for i,p,name,lex,typ in rows[:cap]:
                if kind and typ!=kind: continue
                text=' '.join(x for x in (p,name,lex) if x)
                tokens=terms(text)
                if len(tokens)>2000:
                    tokens=set(sorted(tokens)[:2000]);limitations.append('similarity text token budget reached')
                score=similarity(query,' '.join(tokens),m)
                floor=options.get('threshold',0.72 if m=='fuzzy' else 0.1)
                if score>=floor: scored.append((score,i))
            return [(i,s) for s,i in sorted(scored,key=lambda x:(-x[0],x[1]))[:limit]]
        cap=min(200,options.get('candidate_limit',max(limit*3,10)))
        if m in VECTOR_METHODS:
            diagnostics={}
            rows=k.search(query,m,cap,source_prefix=prefix,kind=kind,vector_metric=metric,diagnostics=diagnostics,verify=not (candidate or deferred_verification))
            vector_diagnostics[m]=diagnostics
            limitations.extend(diagnostics.get('limitations',[]))
            if diagnostics.get('stale_excluded'): limitations.append(f"{m}: {diagnostics['stale_excluded']} stale/unresolved candidate positions excluded")
            if diagnostics.get('candidate_bound_reached'): limitations.append(m+' native candidate verification bound reached')
            if diagnostics.get('invalid_excluded'): limitations.append(f"{m}: {diagnostics['invalid_excluded']} invalid native scores excluded")
            if diagnostics.get('unavailable'): limitations.append(m+' encoder unavailable')
            if m in ('ngram_vector','semantic_vector'):
                from proximity_candidates import profile_coverage
                pc=profile_coverage(k,m,prefix,kind); profile_coverages[m]=pc
                limitations.extend(pc.get('limitations',[]))
            else:
                filt=" AND n.sourceKey STARTS WITH $prefix"+(" AND n.kind=$kind" if kind else '')
                counts=k.q("MATCH (n:JItem) WHERE n.active=true AND n.vec IS NULL"+filt+" RETURN count(n)",prefix=prefix,**({'kind':kind} if kind else {}))[0][0]
                if counts: limitations.append('unenriched scoped records lack legacy vectors')
            for r in rows:
                vector_signals[r['id'],m]={'vector_metric':metric,'native_raw_score':r.get('raw_score',r.get('score'))}
                if 'profile_input' in r: vector_signals[r['id'],m]['profile_input']=r['profile_input']
                if 'rank_score' in r: vector_signals[r['id'],m].update(migration_rank_score=r['rank_score'],native_normalized_score=r['score'])
            if 'threshold' in options: rows=[r for r in rows if r.get('score',0)>=options['threshold']]
        else:
            rows=k.search(query,'location' if m=='structural' else m,cap,source_prefix=prefix,kind=kind,verify=not (candidate or deferred_verification))
        if len(rows)>=cap: limitations.append(m+' candidate result bound reached')
        return [(r['id'],r.get('rank_score',r.get('score',1.0))) for r in rows]
    if method=='graph':
        with failure_phase('retrieval_graph'):
            view=traverse(k,query,{**options,'verification':'candidate','limit':options.get('edge_limit',100),'hops':options.get('hops',3)})
        for i in view['ids']: accept(i,1.0,'graph')
        limitations+=view['coverage']['limitations']
    else:
        for m in methods:
            with failure_phase('retrieval_'+m):
                hits=base(m)
                method_counts[m]=len(hits)
            # Tied raw scores share equal reciprocal-rank weight: each tied
            # group receives the mean of its own 1/rank values, so equal
            # similarity never gets unequal weight from identity order (nine
            # tied vector scores previously spread 1/12..1/20) and each
            # method's total weight is exactly preserved.
            weights=[0.0]*len(hits); start=0
            while start<len(hits):
                end=start
                while end+1<len(hits) and hits[end+1][1]==hits[start][1]: end+=1
                share=sum(1/(r+1) for r in range(start,end+1))/(end-start+1)
                for r in range(start,end+1): weights[r]=share
                start=end+1
            for rank,(i,score) in enumerate(hits):
                accept(i,weights[rank] if method=='hybrid' else score,m,score)
        view=None
        if options.get('hops',0):
            view=[]
            seed=sorted(candidates.values(),key=lambda r:(-r['score'],r['id']))[:min(limit,5)]
            for r in seed:
                with failure_phase('retrieval_graph_expansion'):
                    g=traverse(k,r['id'],{**options,'verification':'candidate','limit':options.get('edge_limit',100)})
                view.append(g)
                limitations+=g['coverage']['limitations']
                for i in g['ids'][1:]: accept(i,0.1,'graph')
    results=sorted(candidates.values(),key=lambda r:(-r['score'],r['id']))
    out={'results':results,'coverage':{'complete':not limitations,'limitations':sorted(set(limitations)),
         'matching_positions':len(results),'enumeration_basis':'fused candidates within advertised method bounds'},
         'graph':view,'context':{'ranked_coverage':ranked_coverage,'method_hits':method_counts,
         'profile_coverage':profile_coverages,'vector_diagnostics':vector_diagnostics,
         'interpretation':'Matching signals are investigation leads, not independent factual corroboration; compare source provenance, exact evidence and graph relations.'}}
    out['verification']=({'mode':'candidate','originals_read':False,
                          'meaning':'recorded identities, scores, metadata and locators; resolve an ID to verify its original'}
                         if candidate else {'mode':'original'})
    if collect:
        # Keep the already enumerated, ordered rows for the existing transient
        # continuation store. Do not resolve unreturned candidates.
        return out
    if len(results)>limit: limitations.append('result limit reached')
    return materialize_page(k,out,results[:limit],limitations,
                            resolve=deferred_verification and not candidate)

def materialize_page(k,result,selected,limitations=None,*,resolve=True):
    """Assemble page-local context and evidence, without repeating fusion."""
    from copy import deepcopy
    selected=deepcopy(selected)
    limitations=list(result['coverage']['limitations'] if limitations is None else limitations)
    groups={}
    for row in selected:
        group=groups.setdefault(row['source']['key'],{'source':row['source'],'ids':[],'methods':[]})
        group['ids'].append(row['id'])
        group['methods']=sorted(set(group['methods'])|set(row['matched_methods']))
        if resolve and row.get('evidence') is None:
            try:
                resolved=k.resolve(row['id'])
                row['currency']=resolved['status']
                if resolved['status']!='exact': limitations.append('Some selected contextual evidence unavailable or changed')
                if resolved['status']=='exact':
                    raw=resolved['text']; record=k.source_position(row['id']); span=record['location']['span']
                    if resolved.get('location') and len(raw.encode('utf8'))<=1400:
                        row['evidence']={'text':raw,'native_span':resolved['location'],**resolved['integrity']}
                    if span and len(raw.encode('utf8'))<=1400 and hashlib.sha256(raw.encode('utf8')).hexdigest()==record['evidence']['span_sha256']:
                        row['evidence']={'text':raw,'byte_span':span,'span_sha256':record['evidence']['span_sha256']}
            except (ValueError,OSError):
                row['currency']='unverified'
                limitations.append('Some contextual evidence unavailable')
    return {**result,'results':selected,
            'coverage':{**result['coverage'],'complete':not limitations,'limitations':sorted(set(limitations))},
            'context':{**result['context'],'source_groups':list(groups.values())}}
