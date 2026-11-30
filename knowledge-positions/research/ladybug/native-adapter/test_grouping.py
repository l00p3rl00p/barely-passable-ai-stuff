"""Real shared extractor + native Ladybug deterministic touch-1 grouping."""
import sys,tempfile
from pathlib import Path
sys.path.insert(0,str(Path(__file__).resolve().parent.parent))
from jitk_ladybug import Kit
with tempfile.TemporaryDirectory() as d:
    p=Path(d); (p/'src').mkdir(); (p/'src'/'a.md').write_text('# H\n\nA **bold** note.\n')
    k=Kit(p/'db',p/'src','test',True)
    try:
        assert k.scan()['status']=='complete'
        r=next(r for r in k.records() if r['kind']=='markdown_event' and r['native']['value']['event']=={'Text':'bold'})
        assert r['lifecycle']['touch']==0
        assert k.enrich_deterministic(r['id'])['touch']==1
        edges=[e for e in k.neighbors(r['id']) if e['predicate']=='part_of']
        assert len(edges)==1 and edges[0]['evidence']['member_event']==6
        assert k.get(edges[0]['target'])['native']['value']['event']=={'Start':'Strong'}
        assert k.enrich_deterministic(r['id'])['status']=='unchanged'
        assert not k.verify()['issues']
        print('PASS: deterministic grouping, original observations, native edge and idempotence')
    finally:k.close()
