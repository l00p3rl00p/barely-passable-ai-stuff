"""Adaptive deterministic combinations, exact evidence and no hypothetical writes."""
import sys,tempfile
from pathlib import Path
HERE=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(HERE))
from jitk_ladybug import Kit
from mcp_seam import Seam
from deterministic_enrichment import Worker

def test():
    with tempfile.TemporaryDirectory() as d:
        p=Path(d); root=p/'sources'; root.mkdir()
        (root/'killian.md').write_text('# Killian\n\nKillian and Clouse met at the river. [Companion evidence](clouse.md)\n')
        (root/'clouse.md').write_text('# Clouse\n\nClouse accompanied Killian across the river.\n')
        (root/'archive.md').write_text('# Archive\n\nAn unrelated entry.\n')
        k=Kit(p/'test.lbdb',root,'investigation',True)
        try:
            assert k.scan()['status']=='complete'
            worker=Worker()
            while True:
                state=worker.step(k)['state']
                if state=='idle': break
                assert state=='working'
            seam=Seam(k); scope=seam.project()
            def invoke(op,**args): return seam.invoke(op,{'scope':scope,**args})
            def search(query, method, **options):
                result=invoke('search',query=query,method=method,options=options)
                assert result['outcome'] in ('completed','partial'),result
                return result['data']
            initial=search('Killian','ranked',limit=50)
            assert len(initial['results'])==2
            # Source resolution and explicit useful cue establish real
            # resonance separately from the read-only investigation.
            seed=next(r for r in initial['results'] if r['source']['key']=='killian.md')
            resolved=invoke('resolve',id=seed['id']); assert resolved['outcome']=='completed'
            receipt=resolved['data']['source']['retrieval_id']
            assert invoke('resonance_reinforce',id=seed['id'],cue='Killian river evidence',retrieval_id=receipt)['outcome']=='completed'
            before=k.q('MATCH (n:JItem) RETURN count(n),sum(n.touch)')
            pairs=k.q('MATCH ()-[e:JEdge]->() RETURN count(e)')
            # Choose the actual cue and next path from previous KPs, not a
            # prescribed method sequence. Native hybrid delegates traversal.
            graph_res=search('Killian river evidence','hybrid',methods=['resonance'],hops=1,node_limit=20,edge_limit=20)
            assert graph_res['context']['method_hits']['resonance']>0 and graph_res['graph']
            assert seed['id'] in {r['id'] for r in graph_res['results']}
            wide=search('Killian river evidence','hybrid',methods=['ranked','resonance'],candidate_limit=5000,limit=200)
            assert wide['context']['method_hits']['resonance']>0 and wide['context']['method_hits']['ranked']>0
            assert 'resonance candidate retrieval limited to 100 observations' in wide['coverage']['limitations']
            vector=search('Killian','vector',limit=50)
            assert vector['results']
            # Deterministic set/field operation over actual returned positions.
            shared={r['source']['key'] for r in vector['results']} & {r['source']['key'] for r in initial['results']}
            assert 'killian.md' in shared
            selected=seed['source']['key']
            location_vector=search(selected,'hybrid',methods=['structural','vector'],limit=200)
            assert location_vector['context']['method_hits']['structural']>0
            assert 'vector' in location_vector['context']['method_hits']
            graph_location=search(selected,'hybrid',methods=['structural'],hops=1,node_limit=20,edge_limit=20)
            assert graph_location['graph'] and graph_location['context']['method_hits']['structural']>0
            left=[r['id'] for r in graph_location['results']]
            right=[r['id'] for r in vector['results']]
            result=invoke('native_working_set',ids=left,compare_ids=right,group_by='source',include_graph=True,limit=200)
            assert result['outcome']=='completed',result.get('errors')
            data=result['data']; comparison=data['comparison']
            assert comparison['intersection']==len(set(left)&set(right)),comparison
            assert comparison['left_only']==len(set(left)-set(right))
            assert comparison['right_only']==len(set(right)-set(left))
            assert sum(row['count'] for row in data['groups'])==len(set(left)|set(right))
            assert data['graph']['edges'] and all(e['subject'] in set(left)|set(right) and e['target'] in set(left)|set(right) for e in data['graph']['edges'])
            filtered=invoke('native_working_set',ids=left,compare_ids=right,filters={'source_prefix':selected},group_by='touch')
            assert filtered['outcome']=='completed' and all(r['source']['key']==selected for r in filtered['data']['results'])
            missing=invoke('native_working_set',ids=[seed['id'],'ukc:v1:'+'0'*64])
            assert missing['outcome']=='partial' and missing['data']['coverage']['unavailable_count']==1
            empty=search('unfindablexyz','ranked')
            assert not empty['results'] # stop: no new useful evidence
            again=invoke('resolve',id=seed['id'])
            assert 'Killian and Clouse' in again['data']['source']['text']
            assert k.q('MATCH (n:JItem) RETURN count(n),sum(n.touch)')==before
            assert k.q('MATCH ()-[e:JEdge]->() RETURN count(e)')==pairs
            # No inference becomes factual merely because a caller proposes it.
            target=next(r for r in initial['results'] if r['id']!=seed['id'])
            rejected=invoke('enrich',target={'id':seed['id'],'expected_source_version':seed['source']['version']},
                delta={'category':'discovery','explanation':'Proposed unsupported conclusion.'},
                evidence=[{'id':target['id'],'qualification':'hypothesis','quote':'invented quote that does not exist'}])
            assert rejected['errors'][0]['code']=='unqualified_relation',rejected
            assert k.q('MATCH (n:JItem) RETURN count(n),sum(n.touch)')==before
            assert k.q('MATCH ()-[e:JEdge]->() RETURN count(e)')==pairs
            print('PASS actual adaptive graph+resonance, vector, location+vector, graph+location, native working-set filter/group/compare/induced graph, exact independent resolution, empty stop, no read-side touch/edge changes and unqualified enrichment refusal')
        finally: k.close()
if __name__=='__main__': test()
