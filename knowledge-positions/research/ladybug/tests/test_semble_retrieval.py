"""Exercise real Semble models against native admitted KP spans through the MCP."""
import os,sys,tempfile
from pathlib import Path
sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from jitk_ladybug import Kit
from mcp_seam import Seam
from semble_retrieval import available

def main():
    assert available(),'real installed Semble engine required'
    with tempfile.TemporaryDirectory() as d:
        home=Path(d); root=home/'originals'; root.mkdir()
        (root/'turbine.md').write_text('# Turbine\n\nInspect the turbine blades and rotor for fatigue cracks.\n')
        (root/'budget.md').write_text('# Budget\n\nAnnual revenue and financial forecasting.\n')
        k=Kit(home/'work.lbdb',root,'work',True)
        try:
            assert k.scan()['status']=='complete'
            seam=Seam(k); scope={'project':'work'}
            reads=[]; original=k.source_bytes
            def counted(key): reads.append(key); return original(key)
            k.source_bytes=counted
            req={'scope':scope,'query':'turbine rotor blade fatigue','method':'semble',
                 'options':{'source_prefix':'turbine.md','verification':'candidate','limit':1}}
            first=seam.invoke('search',req)
            assert first['outcome'] in ('completed','partial'),first
            data=first['data']; assert data['results'] and data['pagination']['has_more'],data
            assert data['context']['profile_coverage']['semble']['indexed_positions']>0,data
            assert data['context']['profile_coverage']['semble']['version'],data
            assert not reads,reads
            second=seam.invoke('search',{**req,'options':{**req['options'],'cursor':data['pagination']['next_cursor']}})
            assert second['data']['pagination']['offset']==1 and not reads,second
            assert second['data']['results'][0]['id']!=data['results'][0]['id'],second
            for r in data['results']+second['data']['results']:
                assert k.source_position(r['id'])['source']==r['source'],r
                assert r['source']['key']=='turbine.md' and r['currency']=='unverified',r
            warm=seam.invoke('search',{**req,'query':'blade fatigue'})
            coverage=warm['data']['context']['profile_coverage']['semble']
            assert coverage['index_reused'] is True,coverage
            assert warm['data']['results'],warm
            print('Warm Semble native search seconds:',coverage['search_seconds'])
            (root/'turbine.md').write_text('# Turbine\\n\\nInspect a different blade for corrosion.\\n')
            k.rescan('turbine.md')
            changed=seam.invoke('search',{**req,'query':'blade corrosion'})
            coverage=changed['data']['context']['profile_coverage']['semble']
            assert coverage['index_reused'] is False,coverage
            assert changed['data']['results'],changed
            mixed=seam.invoke('search',{'scope':scope,'query':'turbine.md','method':'hybrid',
                 'options':{'methods':['structural','semble'],'source_prefix':'turbine.md','verification':'candidate','limit':5}})
            assert mixed['data']['context']['method_hits']['semble']>0,mixed
            assert mixed['data']['context']['method_hits']['structural']>0,mixed
            reads.clear()
            verified=seam.invoke('search',{**req,'options':{'source_prefix':'turbine.md','limit':1}})
            assert verified['data']['results'][0]['currency']=='exact',verified
            assert reads and reads[-1]=='turbine.md',reads
            print('PASS: real Semble dense/sparse, canonical identities, scope, candidate-only paging, hybrid composition and selected original verification')
        finally: k.close()

if __name__=='__main__': main()
