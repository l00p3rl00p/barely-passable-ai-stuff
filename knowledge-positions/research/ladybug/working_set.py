"""Deterministic computation over caller-selected existing native KP identities.

Ordinary mode does not read sources. Optional explicit temporal history verifies
originals without additional indexes, retained working sets or knowledge mutation.
"""
from collections import Counter
import networkx as nx
from compact_record import EDGE_SELECT, unpack_edge
from jitk_ladybug import identity, dump, sha

MAX_SELECTED=2000

def analyze(k,args,history_authorized=False):
    left=set(args['ids']); right=set(args.get('compare_ids',[])); requested=left|right
    if len(requested)>MAX_SELECTED: raise ValueError('working set exceeds 2000 distinct IDs')
    filters=args.get('filters',{})
    low,high=filters.get('min_touch',0),filters.get('max_touch',3)
    if low>high: raise ValueError('invalid touch filter')
    selected={}; corrupt=[]; found=set()
    ordered=sorted(requested)
    for start in range(0,len(ordered),256):
        rows=k.q('UNWIND $rows AS row MATCH (n:JItem {id:row.id}) WHERE n.active=true AND n.touch IS NOT NULL RETURN n.id,n.sourceKey,n.version,n.kind,n.unitKey,n.touch',
                 rows=[{'id':i} for i in ordered[start:start+256]])
        for i,key,version,kind,unit,touch in rows:
            found.add(i)
            if identity(k.authority,key,version,kind,unit)!=i:
                corrupt.append(i); continue
            if (not key.startswith(filters.get('source_prefix','')) or
                    filters.get('kind',kind)!=kind or not low<=touch<=high): continue
            selected[i]={'id':i,'kind':kind,'touch':touch,'source':{'authority':k.authority,'key':key,'version':version},
                         'membership':'both' if i in left and i in right else 'left' if i in left else 'right',
                         'currency':'admitted_metadata'}
    # Distinguish filtered positions from absent/invalid identities.
    result=finish(k,args,requested,left,right,selected,corrupt,found)
    if 'temporal' in args:
        from temporal_graph import history
        request=args['temporal']
        anchor=selected.get(request['id'])
        if anchor is None or anchor['kind']!='source':
            raise ValueError('temporal history requires an active selected source KP')
        result['temporal']=history(k,anchor,request,history_authorized)
        result['coverage']['complete'] &= result['temporal']['complete']
    return result

def finish(k,args,requested,left,right,selected,corrupt,found):
    unavailable=requested-found|set(corrupt)
    rows=sorted(selected.values(),key=lambda r:(r['source']['key'],r['id']))
    limit=args.get('limit',50)
    field=args.get('group_by')
    def grouping(r):
        return r['source']['key'] if field=='source' else r['source']['version'] if field=='source_version' else str(r[field])
    counts=Counter(grouping(r) for r in rows) if field else {}
    groups=[{'key':name,'count':count} for name,count in sorted(counts.items(),key=lambda x:(-x[1],x[0]))[:limit]]
    membership=Counter(r['membership'] for r in rows)
    graph={'requested':bool(args.get('include_graph')),'edges':[],'complete':True,'selected_nodes':len(rows)}
    if graph['requested'] and selected:
        edge_limit=args.get('edge_limit',100)
        params={'roots':[{'id':i} for i in sorted(selected)],'ids':sorted(selected),'limit':edge_limit+1}
        where='b.id IN $ids AND a.active=true AND b.active=true'
        if args.get('relation_types'):
            params['types']=args['relation_types']; where+=' AND e.predicate IN $types'
        edges=k.q('UNWIND $roots AS row MATCH (a:JItem {id:row.id})-[e:JEdge]->(b:JItem) WHERE '+where+' RETURN '+EDGE_SELECT+' ORDER BY e.edgeKey LIMIT $limit',**params)
        graph['complete']=len(edges)<=edge_limit
        graph['edges']=[unpack_edge(row,dump,sha,k.edge_references) for row in edges[:edge_limit]]
        if graph['complete']:
            view=nx.Graph(); view.add_nodes_from(selected)
            view.add_edges_from((e['subject'],e['target']) for e in graph['edges'])
            graph['connected_components']=nx.number_connected_components(view)
        graph['basis']='induced graph of already recorded native edges; no inferred links or original verification'
    return {'results':rows[:limit],'groups':groups,'comparison':{'requested_left':len(left),'requested_right':len(right),
                'left_only':membership['left'],'right_only':membership['right'],'intersection':membership['both'],
                'basis':'active canonical identity membership after filters, not semantic agreement or contradiction'},
            'graph':graph,'coverage':{'complete':not unavailable and graph['complete'],'selected':len(requested),
                'active':len(found)-len(corrupt),'matched':len(rows),'returned_results':min(limit,len(rows)),
                'unavailable_count':len(unavailable),'unavailable_ids':sorted(unavailable)[:limit],
                'results_truncated':len(rows)>limit,'groups_truncated':len(counts)>limit,
                'basis':'native admitted metadata and recorded relationships; resolve original evidence before factual claims'}}
