"""Physical reconstruction must not replace recorded knowledge with an empty source registry."""
import os,sys,tempfile
from pathlib import Path
sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from jitk_ladybug import Kit
from source_inventory import write_inventory, reset_database
from rebuild_recovery import status
from mcp_seam import Seam
from deterministic_enrichment import DEFERRED

with tempfile.TemporaryDirectory() as td:
    home=Path(td); root=home/'sources'; root.mkdir(); db=home/'safe.lbdb'
    os.environ.update(JITK_HOME=td,JITK_DB=str(db))
    for key in ('one.md','two.md'):
        (root/key).write_text('# Known evidence\n\nThe sentence from evidence.\n')
    k=Kit(db,root,'safe',True)
    try:
        assert k.scan()['status']=='complete'
        records={r['source']['key']:r for r in k.records() if r['kind']=='source'}
        a,b=[records[key]['id'] for key in ('one.md','two.md')]
        for key,operation in [('one.md','accepted'),('two.md','deferred')]:
            r=records[key]
            assert k.enrich(r['id'],r['source']['version'],'critical_insight','The observed sentence is evidence.',r['id'],operation,qualification='actual original',evidence_quote='The sentence from evidence.')['status']=='complete'
        k.reset_enrichment('.','reset_enrichment_ladybug',ids=[b])
        seam=Seam(k)
        args={'scope':{'project':'safe'},'id':a}
        original=seam.invoke('resolve',args)
        assert original['outcome']=='completed',original
        reinforced=seam.invoke('resonance_reinforce',{**args,'cue':'known evidence','retrieval_id':original['data']['source']['retrieval_id']})
        assert reinforced['outcome']=='completed',reinforced
        events=k.events(); assert len(events)==2
        old_inode=db.stat().st_ino
        inventory=write_inventory(db,root,'safe',k.list_sources())
        original_uses=k.q('MATCH (u:JUse) RETURN u.id,u.item,u.cue,u.day')
    finally: k.close()
    # Missing source is not permission to lose previously admitted knowledge.
    missing=root/'one.md'; body=missing.read_bytes(); missing.unlink()
    try: reset_database(home,inventory,'refresh')
    except RuntimeError as error: assert 'original database unchanged' in str(error),error
    else: raise AssertionError('replaced database with an incomplete source inventory')
    assert db.stat().st_ino==old_inode
    k=Kit(db,None,None)
    try: assert k.events()==events and k.q('MATCH (u:JUse) RETURN u.id,u.item,u.cue,u.day')==original_uses
    finally: k.close()
    missing.write_bytes(body)
    reset_database(home,inventory,'refresh')
    assert db.stat().st_ino!=old_inode
    k=Kit(db,None,None)
    try:
        assert status(k)['state']=='complete'
        assert {e['finding']['operation_id'] for e in k.events()}=={'accepted','deferred'}
        assert [f['operation_id'] for f in k.get(a)['findings']]==['accepted'],k.get(a)
        assert k.get(a)['lifecycle']['touch']==2
        assert not k.get(b)['findings'] and k.get(b)['lifecycle']['touch']==0
        assert k.q('MATCH (n:JItem {id:$id}) RETURN n.deterministicAssessment',id=b)==[[DEFERRED]]
        assert k.refresh_retained(['.'])[1]==[{'operation_id':'deferred','reason':'explicit_reset'}]
        assert k.q('MATCH (u:JUse) RETURN u.id,u.item,u.cue,u.day')==original_uses
        assert k.resolve(a)['status']=='exact'
    finally: k.close()
print('PASS incomplete rebuild leaves original knowledge intact; complete physical replacement preserves accepted and explicitly deferred discoveries, touch state, and resonance')
