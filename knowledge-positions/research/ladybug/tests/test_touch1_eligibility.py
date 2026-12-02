"""Actual manual and background Touch 1 share the evidence-based access rule."""
from pathlib import Path
import sys
from tempfile import TemporaryDirectory
sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from jitk_ladybug import Kit
from deterministic_enrichment import Worker,stats,RULE,record_vector_candidate
from mcp_seam import Seam


def settle(k):
    worker=Worker()
    while True:
        result=worker.step(k)
        if result['state']=='idle': return
        assert result['state']=='working',result


def run():
    with TemporaryDirectory() as folder:
        p=Path(folder); root=p/'originals'; root.mkdir()
        originals={'impossible_dragon_claim.txt':b'A plain literal fact.',
                   'filename_only.txt':b'!!! --- ... ___',
                   'actual.md':b'# Heading\n\nA grounded **Beta** statement.\n'}
        for name,raw in originals.items(): (root/name).write_bytes(raw)
        with_automatic=Kit(p/'automatic.lbdb',root,'same-authority',True)
        with_manual=Kit(p/'explicit.lbdb',root,'same-authority',True)
        try:
            for k in (with_automatic,with_manual): assert k.scan()['status']=='complete'
            before={r['id']:r for r in with_manual.records()}
            assert before=={r['id']:r for r in with_automatic.records()}
            settle(with_automatic)
            expected={r['id']:r for r in with_automatic.records()}
            k=with_manual; seam=Seam(k); scope=seam.project()
            empty=next(r for r in before.values() if r['source']['key']=='impossible_dragon_claim.txt'
                       and r['kind']=='text' and not r['values']['lexical'])
            punctuation=next(r for r in before.values() if r['source']['key']=='filename_only.txt'
                             and r['kind']=='source')
            group=next(r for r in before.values() if r['kind']=='markdown_event'
                       and k.deterministic_group_edge(r) and not record_vector_candidate(r)
                       and k.resolve(r['id'])['status']=='exact')
            for r in (empty,punctuation):
                # Reproduce the original red-team sequence: an explicitly
                # selected already-assessed background no-op remains a no-op.
                auto=Seam(with_automatic)
                repeated=auto.invoke('enrich_deterministic',{'scope':auto.project(),'ids':[r['id']]})
                assert repeated['outcome']=='no_op' and with_automatic.get(r['id'])==expected[r['id']],repeated
                out=seam.invoke('enrich_deterministic',{'scope':scope,'ids':[r['id']]})
                assert out['outcome']=='no_op' and out['data']['receipt']['affected']==0,out
                assert out['data']['receipt']['results'][0]['reason']=='no_useful_delta',out
                assert k.get(r['id'])==r, r
                assert k.q('MATCH (n:JItem {id:$id}) RETURN n.vec,n.deterministicAssessment',id=r['id'])==[[None,RULE]]
            actual=seam.invoke('enrich_deterministic',{'scope':scope,'ids':[group['id']]})
            assert actual['outcome']=='completed',actual
            enriched=k.get(group['id'])
            assert enriched['lifecycle']['touch']==1 and enriched['proximity']=={'status':'unknown'}
            edge=k.deterministic_group_edge(enriched)
            assert edge in k.neighbors(group['id'])
            assert enriched['evolution']==group['evolution']
            assert seam.invoke('enrich_deterministic',{'scope':scope,'ids':[group['id']]})['outcome']=='no_op'
            # All explicitly resolvable positions produce the exact same
            # records/edges/vectors as the autonomous owner. Remaining native
            # positions are assessed by the existing worker, not forced.
            for r in before.values():
                if k.resolve(r['id'])['status']=='exact':
                    result=k.enrich_deterministic(r['id'])
                    assert result['status'] in ('complete','unchanged'),result
            settle(k)
            assert {r['id']:r for r in k.records()}==expected
            assert k.q('MATCH (n:JItem) RETURN n.id,n.vec ORDER BY n.id')==with_automatic.q('MATCH (n:JItem) RETURN n.id,n.vec ORDER BY n.id')
            assert stats(k)==stats(with_automatic)
            assert stats(k)['pending']==0 and stats(k)['assessed_noop']>0
            # The original filename can still find its genuinely textual root;
            # the empty native unit cannot win via a filename-only vector.
            hits=k.search('impossible dragon claim','vector',limit=20)
            assert empty['id'] not in {x['id'] for x in hits},hits
            assert k.vector_ok(k.get(group['id']))
            assert not k.maintain()['issues'],k.maintain()
            assert Worker().step(k)['state']=='idle'
            for name,raw in originals.items(): assert (root/name).read_bytes()==raw
            print('PASS actual manual/worker parity, no-op empty and punctuation source, real group-only edge, no filename-only vector, no changed IDs/hashes, restart, integrity',flush=True)
            # Emulate the old unconditional explicit refresh in this disposable
            # store. Upgrade alone must not delete historic access; an explicitly
            # authorized reconstruction must not manufacture it again.
            with k.tx(): k.refresh(k.get(empty['id']))
            assert k.get(empty['id'])['lifecycle']['touch']==1
            assert k.enrich_deterministic(empty['id'])['status']=='unchanged'
            assert k.get(empty['id'])['lifecycle']['touch']==1
            rebuilt=k.reset_knowledge(empty['source']['key'],'reset_knowledge_ladybug')
            assert rebuilt['scan']['status']=='complete',rebuilt
            assert empty['id'] not in rebuilt['deterministic_restored']
            assert k.get(empty['id'])==empty
            assert k.q('MATCH (n:JItem {id:$id}) RETURN n.vec',id=empty['id'])==[[None]]
            print('PASS historical no-op retained until authorized reconstruction; no false Touch 1 replay',flush=True)
        finally:
            with_manual.close(); with_automatic.close()


if __name__=='__main__': run()
