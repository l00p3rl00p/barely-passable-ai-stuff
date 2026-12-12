"""Source-backed Touch 1 profile integration, corruption, reset and reconstruction."""
import os,sys,tempfile
from pathlib import Path
sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from jitk_ladybug import Kit
from deterministic_enrichment import Worker

def settle(k):
    w=Worker()
    for _ in range(100):
        state=w.step(k)
        if state['state']=='idle': return
        assert state['state']=='working',state
    raise AssertionError('worker did not settle')

def main():
    assert os.environ.get('JITK_LADYBUG_MODEL_PATH'),'real local model required'
    with tempfile.TemporaryDirectory() as t:
        home=Path(t); root=home/'originals'; root.mkdir()
        a=root/'a.md'; a.write_text('# Network\n\n'+'Router Ethernet switching IP address.\n\n'*80)
        k=Kit(home/'work.lbdb',root,'work',True)
        try:
            assert k.scan()['status']=='complete'
            ids={r['id'] for r in k.records()}
            assert k.q('MATCH (n:JItem) WHERE n.active=true RETURN sum(n.touch)')==[[0]]
            settle(k)
            assert {r['id'] for r in k.records()}==ids
            # Simulate an admitted derived profile produced by the prior
            # library version. The existing backfill must refresh the space
            # without changing a KP or advancing its logical lifecycle.
            from proximity_candidates import configured_model
            model=configured_model()
            assert model is not None
            before={r['id']:r['evolution'] for r in k.records()}
            previous='ladybug-model2vec-0.11.0-'+model.digest
            assert model.space!=previous
            with k.tx():
                k.q('MATCH (n:JItem) WHERE n.active=true AND n.semanticSpace=$space SET n.semanticSpace=$previous',space=model.space,previous=previous)
            assert k.q('MATCH (n:JItem) WHERE n.active=true AND n.semanticSpace=$space RETURN count(n)',space=previous)[0][0]>0
            settle(k)
            assert k.q('MATCH (n:JItem) WHERE n.active=true AND n.semanticSpace=$space RETURN count(n)',space=previous)==[[0]]
            assert {r['id']:r['evolution'] for r in k.records()}==before

            b=root/'z.md'; b.write_text('# Budget\n\nFinancial forecasting and annual revenue.')
            a.write_text('Stale original')
            assert k.scan('z.md')['status']=='complete'
            settle(k)
            fresh=k.search('financial budget','semantic_vector',source_prefix='z.md')
            assert fresh,fresh
            id=fresh[0]['id']
            result=k.search('financial budget','ngram_vector',source_prefix='z.md')
            assert result
            with k.tx(): k.q('MATCH (n:JItem {id:$id}) SET n.semanticVec=CAST($v AS FLOAT[256])',id=id,v=[0.0]*256)
            assert 'candidate_semantic_invalid' in k.verify_record(id),k.verify_record(id)
            assert k.maintain('z.md')['health']=='issues'
            assert k.maintain('z.md',apply=True)['health']['health']=='ok'
            assert 'candidate_semantic_invalid' not in k.verify_record(id)
            with k.tx(): k.q('MATCH (n:JItem) WHERE n.sourceKey=\'z.md\' SET n.vec=NULL')
            for method in ('ngram_vector','semantic_vector'):
                for metric in ('cosine','distance','dot_product','inner_product'):
                    assert k.search('financial budget',method,source_prefix='z.md',vector_metric=metric),(method,metric)
            hybrid=k.search_context('financial budget',{'source_prefix':'z.md','limit':20})
            hits=hybrid['context']['method_hits']
            assert set(hits)=={'structural','ngram_vector','semantic_vector','resonance'},hits
            assert hits['ngram_vector'] and hits['semantic_vector'],hits
            assert any(row.get('evidence',{}).get('text') for row in hybrid['results']),hybrid
            from mcp_seam import Seam, TOOL_DESCRIPTIONS
            assert 'method=hybrid' in TOOL_DESCRIPTIONS['search']
            reply=Seam(k).invoke('search',{'scope':{'project':'work'},'query':'financial budget','method':'hybrid','options':{'source_prefix':'z.md','limit':20}})
            assert reply['outcome'] in ('completed','partial'),reply
            assert set(reply['data']['context']['method_hits'])==set(hits),reply
            assert reply['data']['context']['method_hits']['semantic_vector'] and reply['data']['context']['method_hits']['ngram_vector'],reply
            # Default composite results must continue without rerunning any method.
            seam=Seam(k)
            req={'scope':{'project':'work'},'query':'z.md','method':'hybrid','options':{'source_prefix':'z.md','limit':1}}
            first=seam.invoke('search',req)
            assert first['data']['pagination']['has_more'],first
            assert set(first['data']['context']['method_hits'])=={'structural','ngram_vector','semantic_vector','resonance'},first
            second=seam.invoke('search',{**req,'options':{**req['options'],'cursor':first['data']['pagination']['next_cursor']}})
            assert second['data']['pagination']['offset']==1,second
            assert first['data']['results'][0]['id']!=second['data']['results'][0]['id'],second
            for method in ('vector','semantic_vector'):
                explicit=k.search_context('financial budget',{'source_prefix':'z.md','methods':[method]})
                assert set(explicit['context']['method_hits'])=={method},explicit
            k.reset_enrichment('z.md','reset_enrichment_ladybug',ids=[id])
            settle(k)
            assert id not in [x['id'] for x in k.search('financial budget','semantic_vector',source_prefix='z.md')]
            assert k.resolve(id)['status']=='exact'
            k.enrich_deterministic(id); settle(k)
            assert id in [x['id'] for x in k.search('financial budget','semantic_vector',source_prefix='z.md')]
            print('PASS Touch 0, same identities, fresh source behind stale source, profiles, native metrics, corruption repair, reset, reconstruction')
        finally:k.close()
if __name__=='__main__':main()
