"""Real universal-extractor + Ladybug integration acceptance slice.
Uses supplied actual source directory, isolated database and no mocks.
"""
import json, os, sys, tempfile
from pathlib import Path
sys.path.insert(0,str(Path(__file__).resolve().parent.parent))
from jitk_ladybug import Kit
from native_observations import extract,stable_observation

def run(root):
    root=Path(root).resolve()
    with tempfile.TemporaryDirectory() as d:
        db=Path(d)/'test.lbdb'
        k=Kit(db,root,'integration-test',True)
        try:
            initial=k.scan()
            assert initial['status']=='complete', initial
            records=k.records()
            assert records and all(r['lifecycle']['touch']==0 for r in records)
            assert not k.verify()['issues']
            for r in records:
                if r['kind']=='source':
                    actual=k.native_observation(r['id'])
                    expected=extract(k.path(r['source']['key']).read_bytes(),r['source']['key'])
                    assert stable_observation(actual)==stable_observation(expected)
            before={r['id'] for r in records}
            again=k.scan()
            assert all(row['status']=='unchanged' for row in again['results'])
            assert before=={r['id'] for r in k.records()}
            target=next(r for r in records if r['location']['span'] and r['values']['lexical'].strip())
            enrichment=k.enrich_deterministic(target['id'])
            assert enrichment['touch']==1
            assert k.enrich_deterministic(target['id'])['status']=='unchanged'
            assert not k.verify()['issues']
            k.checkpoint_if_needed(force=True)
            storage=k.status()['native_storage']
        finally:
            k.close()
        k=Kit(db,root,'integration-test',True)
        try:
            assert before=={r['id'] for r in k.records()}
            assert not k.verify()['issues']
        finally:k.close()
        return {'initial':initial,'repeat':again,'records':len(before),'reopened':True,'enrichment':enrichment,
                'source_bytes':sum(p.stat().st_size for p in root.rglob('*') if p.is_file()),
                'database_bytes':db.stat().st_size,'native_storage':storage,'verification':'no issues in tested slice'}
if __name__=='__main__':
    print(json.dumps(run(sys.argv[1]),indent=2))
