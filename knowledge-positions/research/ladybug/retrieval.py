"""Bounded read-only retrieval over existing canonical records; no persistent index."""
from collections import deque
from difflib import SequenceMatcher
import re, math, hashlib
from collections import Counter
from functools import lru_cache
import networkx as nx

METHODS=('exact','structural','vector','fuzzy','token_overlap','ranked','resonance','graph','hybrid','lexical')
ALGORITHMS=('bfs','dfs','shortest_path','reachable','topological_sort','union_find','cycle','connected_components','bipartite','flood_fill','minimum_spanning_forest','ancestors','descendants','neighborhood')
BASE=('exact','structural','vector','fuzzy','token_overlap','ranked','resonance','lexical')
def terms(s): return set(re.findall(r'\w+',str(s).casefold()))
def similarity(query, candidate, method):
    q=terms(query); c=terms(candidate)
    if not q or not c: return 0.0
    if method=='token_overlap': return len(q & c)/len(q | c)
    return sum(max(SequenceMatcher(None,a,b,autojunk=False).ratio() for b in c) for a in q)/len(q)

def traverse(k, root, filters):
    if not k.source_position(root): raise ValueError("unknown_id")
    direction=filters.get('direction','both'); kinds=filters.get('relation_types',[])
    hops=filters.get('hops',1); budget=filters.get('node_limit',100); limit=filters.get('limit',20)
    seen={root}; queue=deque([(root,0)]); edges={}; truncated=False; stale=False
    currency={}
    def current(i):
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

def ranked(k,query,options):
    """Rank bounded passages over existing native root text, no durable index.
    Return verified verbatim source excerpts and byte coordinates, not generated summaries.
    """
    original=set(tokens(query)); q=Counter({w:1.0 for w in original})
    for w in original:
        for synonym in EXPANSIONS.get(w,[]): q.setdefault(stem(synonym),0.35)
    limit=options.get('limit',20); cap=options.get('candidate_limit')
    if options.get('kind') not in (None,'source'): raise ValueError('ranked supports source root positions')
    if 'threshold' in options: raise ValueError('ranked scores are not normalized; threshold not applicable')
    if not q: return {'results':[], 'coverage':{'complete':False,'limitations':['No discriminating query terms']},'graph':None}
    query_rows="MATCH (n:JItem),(s:JNative) WHERE s.id=n.nativeId AND n.active=true AND n.kind='source' AND n.sourceKey STARTS WITH $p RETURN n.id,n.sourceKey,n.version,s.sourceText ORDER BY n.sourceKey,n.id SKIP $skip LIMIT $batch"
    batch_size=options.get('batch_size',20)
    if type(batch_size) is not int or batch_size<1: raise ValueError('invalid batch size')
    df=Counter(); docs=[]; limitations=[]; remote_attempts=0
    k.remote_fetch_budget=options.get('remote_limit')
    considered=0; searched=0
    def source_rows():
        skip=0
        while True:
            # One extra row only when an explicit scope budget needs a coverage check.
            batch=batch_size if cap is None else min(batch_size,cap+1-skip)
            rows=k.q(query_rows,p=options.get('source_prefix',''),skip=skip,batch=batch)
            for row in rows:
                if cap is not None and skip>=cap:
                    limitations.append('Source candidate budget reached'); return
                skip+=1
                yield row
            if len(rows)<batch: return
    for i,path,version,body in source_rows():
        considered+=1
        verified_remote=False
        if not body and path.startswith('remote/') and k.remote_meta(path):
            if k.remote_fetch_budget is not None and remote_attempts>=k.remote_fetch_budget:
                limitations.append('Remote candidate fetch budget reached'); continue
            remote_attempts+=1
            try:
                raw=k.source_bytes(path)
                if 'sha256:'+hashlib.sha256(raw).hexdigest()!=version: limitations.append('source_changed'); continue
                body=raw.decode('utf8'); verified_remote=True
            except (ValueError,OSError,UnicodeError): limitations.append('remote source inaccessible or not UTF-8 text'); continue
        if not body:
            limitations.append('Some source roots have no native text'); continue
        searched+=1
        title=Counter(tokens(path)); lines=body.splitlines(keepends=True)
        # Sliding bounded passages, with overlap to preserve adjacent context.
        passages=[]; start=0
        for n in range(0,len(lines),3):
            passage=''.join(lines[n:n+6]); offset=start
            start+=sum(len(x) for x in lines[n:n+3])
            if len(passage)>1400: 
                for j in range(0,len(passage),1000): passages.append((offset+j,passage[j:j+1400]))
            else: passages.append((offset,passage))
        seen=set(title)
        scored=[]
        for offset,p in passages:
            counts=Counter(tokens(p)); seen.update(counts)
            matched=set(q)&(counts.keys()|title.keys())
            if matched: scored.append((len(body[:offset].encode('utf8')),p,Counter({w:counts[w] for w in matched}),matched))
        df.update(seen & q.keys())
        if scored: docs.append((i,path,version,title,scored,verified_remote))
    idf={w:math.log(1+(searched-df[w]+.5)/(df[w]+.5)) for w in q}
    hits=[]
    for i,path,v,title,passages,verified_remote in docs:
        best=None
        for offset,p,counts,matched in passages:
            # Saturating term frequency, inverse source frequency and coverage.
            score=sum(q[w]*idf[w]*(counts[w]/(counts[w]+.8+len(tokens(p))/180)+1.5*bool(title[w])) for w in matched)
            score*=sum(q[w] for w in matched)/sum(q.values())
            if query.casefold() in p.casefold(): score+=sum(idf.values())
            if len(original & matched)>=2: score*=1.25
            if best is None or score>best[0]: best=(score,offset,p,matched)
        hits.append((best[0],i,path,v,*best[1:],verified_remote))
    results=[]; rejected=[]
    for score,i,path,v,bstart,p,matched,verified_remote in sorted(hits,key=lambda h:(-h[0],h[2])):
        if len(results)>=limit: break
        try: raw=None if verified_remote else k.source_bytes(path)
        except (OSError,ValueError): raw=None
        currency='exact' if verified_remote else 'source_inaccessible' if raw is None else 'source_changed' if 'sha256:'+hashlib.sha256(raw).hexdigest()!=v else 'exact'
        evidence=None
        if currency=='exact':
            # Native root text may be transformed for non-text sources. Only expose verified bytes.
            snippet=p[:1400]; b=snippet.encode('utf8')
            if verified_remote or raw[bstart:bstart+len(b)]==b:
                evidence={'text':snippet,'byte_span':[bstart,bstart+len(b)],'span_sha256':hashlib.sha256(b).hexdigest()}
            else:
                currency='unresolved_location'; limitations.append('Some native text cannot be mapped to exact source bytes')
        else: limitations.append(currency)
        hit={'id':i,'source':{'authority':k.authority,'key':path,'version':v},'method':'ranked','matched_methods':['ranked'],'score':score,'currency':currency,'matched_terms':sorted(matched),'excerpt_matches':sorted(set(tokens(evidence['text'])) & set(q)) if evidence else [],'title_matches':sorted(set(tokens(path)) & set(q)),'expanded_terms':sorted(set(q)-original),'evidence':evidence}
        if path.startswith('remote/') and k.remote_meta(path): hit['source']['url']=k.remote_meta(path)['url']; hit['source']['mode']=k.remote_meta(path)['mode']
        if evidence is None: rejected.append(hit)
        else: results.append(hit)
    if len(results)<limit: results.extend(rejected[:limit-len(results)])
    return {'results':results,'coverage':{'complete':not limitations,'limitations':sorted(set(limitations)),'sources_considered':considered,'batch_size':batch_size,'sources_searched':searched,'remote_attempted':remote_attempts,'matching_sources':len(hits),'returned_results':len(results),'results_truncated':len(hits)>limit},'rejected_leads':rejected,'graph':None}

def search(k,query,method,options):
    if method=='ranked': return ranked(k,query,options)
    limit=options.get('limit',20); prefix=options.get('source_prefix',''); kind=options.get('kind')
    threshold=options.get('threshold',0.72 if method=='fuzzy' else 0.1)
    limitations=[]; candidates={}; ranks={}; method_counts={}; ranked_coverage=None
    def accept(i,score,m,raw_score=None):
        if i in ranks:
            r={'source':ranks[i]['source'],'kind':'source'}
        else: r=k.source_position(i)
        if not r: return
        if prefix and not r['source']['key'].startswith(prefix) or kind and r['kind']!=kind: return
        if i not in candidates: candidates[i]={'id':i,'source':r['source'],'method':method,'currency':ranks[i]['currency'] if i in ranks else k.resolve(i)['status'],'score':0,'matched_methods':[],'signals':{}}
        if m in candidates[i]['matched_methods']: return
        candidates[i]['matched_methods'].append(m)
        candidates[i]['score']+=score
        candidates[i]['signals'][m]={'score':raw_score if raw_score is not None else score,'fusion_contribution':score}
        if i in ranks: candidates[i]['evidence']=ranks[i]['evidence']; candidates[i]['matched_terms']=ranks[i]['matched_terms']
    def base(m):
        nonlocal ranked_coverage
        if m=='resonance':
            rows=k.activation(query,limit=min(100,options.get('candidate_limit',limit)))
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
        rows=k.search(query,'location' if m=='structural' else m,min(100,options.get('candidate_limit',max(limit*3,10))),source_prefix=prefix,kind=kind)
        if len(rows)>=min(100,options.get('candidate_limit',max(limit*3,10))): limitations.append(m+' candidate result bound reached')
        if m=='vector':
            if k.q("MATCH (n:JItem) WHERE n.active=true AND n.vec IS NULL RETURN count(n)")[0][0]: limitations.append('unenriched records lack vectors')
            limitations.append('Vector scores are lexical hash proximity, not semantic confidence')
            if 'threshold' in options: rows=[r for r in rows if r.get('score',0)>=options['threshold']]
        return [(r['id'],r.get('score',1.0)) for r in rows]
    if method=='graph':
        view=traverse(k,query,{**options,'limit':options.get('edge_limit',100),'hops':options.get('hops',3)})
        for i in view['ids']: accept(i,1.0,'graph')
        limitations+=view['coverage']['limitations']
    else:
        methods=options.get('methods',['ranked','structural','vector','resonance']) if method=='hybrid' else [method]
        for m in methods:
            hits=base(m); method_counts[m]=len(hits)
            for rank,(i,score) in enumerate(hits):
                accept(i,1/(rank+1) if method=='hybrid' else score,m,score)
        view=None
        if options.get('hops',0):
            view=[]
            seed=sorted(candidates.values(),key=lambda r:(-r['score'],r['id']))[:min(limit,5)]
            for r in seed:
                g=traverse(k,r['id'],{**options,'limit':options.get('edge_limit',100)})
                view.append(g)
                limitations+=g['coverage']['limitations']
                for i in g['ids'][1:]: accept(i,0.1,'graph')
    results=sorted(candidates.values(),key=lambda r:(-r['score'],r['id']))
    if len(results)>limit: limitations.append('result limit reached')
    selected=results[:limit]
    groups={}
    for row in selected:
        group=groups.setdefault(row['source']['key'],{'source':row['source'],'ids':[],'methods':[]})
        group['ids'].append(row['id'])
        group['methods']=sorted(set(group['methods'])|set(row['matched_methods']))
        if method=='hybrid' and row.get('evidence') is None and row['currency']=='exact':
            try:
                resolved=k.resolve(row['id'])
                if resolved['status']=='exact':
                    raw=resolved['text']; record=k.source_position(row['id']); span=record['location']['span']
                    if span and len(raw.encode('utf8'))<=1400 and hashlib.sha256(raw.encode('utf8')).hexdigest()==record['evidence']['span_sha256']:
                        row['evidence']={'text':raw,'byte_span':span,'span_sha256':record['evidence']['span_sha256']}
            except (ValueError,OSError): limitations.append('Some contextual evidence unavailable')
    return {'results':selected,'coverage':{'complete':not limitations,'limitations':sorted(set(limitations))},'graph':view,'context':{'ranked_coverage':ranked_coverage,'method_hits':method_counts,'source_groups':list(groups.values()),'interpretation':'Matching signals are investigation leads, not independent factual corroboration; compare source provenance, exact evidence and graph relations.'}}
