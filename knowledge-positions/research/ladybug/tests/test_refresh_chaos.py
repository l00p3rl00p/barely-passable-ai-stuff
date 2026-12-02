"""Refresh repairs only verified recorded access; actual disposable native DB and extractor."""
from pathlib import Path
import sys
from tempfile import TemporaryDirectory
sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from jitk_ladybug import Kit, dump, sha, decode, encode
from deterministic_enrichment import record_vector_candidate
from mcp_seam import Seam

RAW=b'# Grounds\n\nThe sentence from evidence.\n\nAnother **grounded** line.\n'

def setup(t,project):
    p=Path(t); src=p/'source'; src.mkdir(); source=src/'actual.md'; source.write_bytes(RAW)
    db=p/'databases'/project/(project+'.lbdb'); db.parent.mkdir(parents=True)
    k=Kit(db,src,project,admin=True)
    assert k.scan()['status']=='complete'
    return db, source, k

def refresh(k,project):
    out=Seam(k).invoke('maintain',{'scope':{'project':project},'apply':True})
    assert out['outcome']=='completed',out
    return out['data']

def unsafe_physical_repairs():
    with TemporaryDirectory() as t:
        db,source,k=setup(t,'refresh-chaos')
        try:
            records=k.records()
            touched=[r for r in records if r['kind']=='markdown_event' and k.deterministic_group_edge(r) and r['location']['span']]
            b=next(r for r in touched if record_vector_candidate(r))
            a,c=[r for r in touched if r['id']!=b['id']][:2]
            root=next(r for r in records if r['kind']=='source')
            aid,bid,cid,rid=[x['id'] for x in (a,b,c,root)]
            for id in (aid,bid,rid): assert k.enrich_deterministic(id)['status']=='complete'
            assert not k.maintain()['issues']
            # A declaration removed entirely is not authority to create a new one.
            ar=k.get(aid); edge=k.deterministic_group_edge(ar); ar['relations'].remove(edge)
            with k.tx():
                k.save(ar); k.q('MATCH ()-[e:JEdge]->() WHERE e.edgeKey=$key DELETE e',key=sha(dump(edge)))
            # A spurious digest and missing vector cannot establish recorded access.
            br=k.get(bid); br['proximity']['input_sha256']='0'*64
            with k.tx():
                k.save(br); k.q('MATCH (n:JItem {id:$id}) SET n.vec=NULL',id=bid)
            # An author-field corruption changes the reconstructed vector. The
            # original source still has the exact same bytes/span; independent
            # record evidence must block writes from this false native value.
            rr=k.get(rid); rr['values']['name']='CHAOS unsupported author value'
            with k.tx():
                k.save(rr); k.q('MATCH (n:JItem {id:$id}) SET n.vec=NULL',id=rid)
            touches={r['id']:r['lifecycle']['touch'] for r in k.records()}
        finally: k.close()
        k=Kit(db,None,None,admin=False,allow_create=False)
        try:
            out=refresh(k,'refresh-chaos'); assert not out['verification']['valid']
            remaining=lambda id: {v['issue'] for v in out['verification']['remaining'] if v.get('id')==id}
            assert 'deterministic_scope_mismatch' in remaining(aid)
            assert {'deterministic_access_unverified','vector_profile_mismatch','missing_or_invalid_vector'}<=remaining(bid)
            assert {'record_field_mismatch:values','deterministic_access_unverified','missing_or_invalid_vector'}<=remaining(rid)
            for id in (bid,rid): assert k.q('MATCH (n:JItem {id:$id}) RETURN n.vec',id=id)==[[None]]
            assert edge not in k.neighbors(aid)
            assert not out['repairs']
            assert source.read_bytes()==RAW
            assert {r['id']:r['lifecycle']['touch'] for r in k.records()}==touches and k.get(cid)['lifecycle']['touch']==0
        finally: k.close()
    print('PASS actual Refresh: invalid author value, input digest and undeclared group unchanged; missing projections reported, no new touch')

def accepted(k,operation):
    root=next(r for r in k.records() if r['kind']=='source'); id=root['id']
    out=k.enrich(id,root['source']['version'],'critical_insight','Source contains the quoted grounded sentence',id,operation,qualification='quoted source',evidence_quote='The sentence from evidence.')
    assert out['status']=='complete' and k.get(id)['lifecycle']['touch']==2
    return id

def intentional_reset():
    with TemporaryDirectory() as t:
        db,source,k=setup(t,'refresh-reset')
        try:
            id=accepted(k,'reset-op')
            k.reset_enrichment('.','reset_enrichment_ladybug',ids=[id]); assert k.get(id)['lifecycle']['touch']==0
            assert len(k.retained_entries())==1 and not k.get(id)['findings']
        finally: k.close()
        k=Kit(db,None,None,admin=False,allow_create=False)
        try:
            out=refresh(k,'refresh-reset')
            assert out['health']['retained_refresh_deferred']==[{'operation_id':'reset-op','reason':'explicit_reset'}]
            assert not out['replay']['relinked_findings'] and not out['repairs'] and out['verification']['valid']
            assert k.get(id)['lifecycle']['touch']==0 and len(k.retained_entries())==1 and not k.get(id)['findings']
            # Legacy retention did not encode why materialization was removed.
            raw=k.q('MATCH (n:JRetainedFinding {operationId:$op}) RETURN n.finding',op='reset-op')[0][0]
            legacy=decode(raw); legacy.pop('reason')
            k.q('MATCH (n:JRetainedFinding {operationId:$op}) SET n.finding=$f',op='reset-op',f=encode(legacy))
            out=refresh(k,'refresh-reset')
            assert out['health']['retained_refresh_deferred']==[{'operation_id':'reset-op','reason':'legacy_unknown'}]
            assert k.get(id)['lifecycle']['touch']==0 and len(k.retained_entries())==1
            assert source.read_bytes()==RAW
        finally: k.close()
        # Explicitly requested source reconciliation still has the existing
        # authority to restore durable findings; the Refresh deferral is not deletion.
        k=Kit(db,None,None,admin=True,allow_create=False)
        try:
            result=k.reset_knowledge('.','reset_knowledge_ladybug')
            assert result['relinked_findings']==['reset-op'] and k.get(id)['lifecycle']['touch']==2
            result=k.reset_all('.','reset_all_ladybug'); assert result['durable_findings_retained']
            assert k.scan('actual.md')['status']=='complete' and k.get(id)['lifecycle']['touch']==0
            out=refresh(k,'refresh-reset')
            assert out['health']['retained_refresh_deferred']==[{'operation_id':'reset-op','reason':'explicit_reset'}]
            assert not out['replay']['relinked_findings'] and len(k.retained_entries())==1
            assert k.get(id)['lifecycle']['touch']==0 and source.read_bytes()==RAW
        finally: k.close()
    print('PASS actual Refresh: explicit reset-enrichment/reset-all and ambiguous legacy retention preserved; authorized rebuild still replays durable finding')

def source_reconciliation():
    with TemporaryDirectory() as t:
        db,source,k=setup(t,'refresh-replay')
        try:
            id=accepted(k,'reconcile-op')
            source.write_bytes(b'# Different source\nAll evidence removed.\n')
            result=k.rescan_many(['actual.md']); assert result['unresolved_findings']==['reconcile-op']
            assert len(k.retained_entries())==1
            # While old evidence is unavailable, report the retained finding.
            out=refresh(k,'refresh-replay'); assert not out['verification']['valid']
            assert not out['replay']['relinked_findings'] and len(k.retained_entries())==1
            source.write_bytes(RAW)
            assert k.scan('actual.md')['status']=='complete' and k.get(id)['lifecycle']['touch']==0
        finally: k.close()
        k=Kit(db,None,None,admin=False,allow_create=False)
        try:
            out=refresh(k,'refresh-replay')
            assert out['verification']['valid'] and out['replay']['relinked_findings']==['reconcile-op']
            assert k.get(id)['lifecycle']['touch']==2 and len(k.retained_entries())==0 and source.read_bytes()==RAW
        finally: k.close()
    print('PASS actual Refresh: source-reconciliation retention stays unresolved without original, verified re-admission restores prior accepted finding with visible replay receipt')

if __name__=='__main__':
    unsafe_physical_repairs()
    intentional_reset()
    source_reconciliation()
