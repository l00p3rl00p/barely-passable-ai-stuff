import json
import tempfile
from datetime import datetime, timezone, timedelta
from pathlib import Path
import sys
sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from source_inventory import snapshot_registry

with tempfile.TemporaryDirectory() as tmp:
    state=Path(tmp)
    db=state/'custom.lbdb'
    source={'key':'one','locator':'one','mode':'reference','kind':'file'}
    now=datetime(2026,1,1,tzinfo=timezone.utc)
    path=snapshot_registry(db,state/'root','owner',[source],state,now)
    for day in range(1,13):
        snapshot_registry(db,state/'root','owner',[],state,now+timedelta(days=day))
    rows=[json.loads(line) for line in path.read_text().splitlines()]
    assert len(rows)==1
    prior=path.parent/'backups/custom-sources-2026-01-01.jsonl'
    assert not prior.exists()
    assert len(list((path.parent/'backups').glob('*.jsonl')))==10
    assert len(list((path.parent/'backups').glob('*.toml')))==10
    assert not db.exists()
print('PASS: export reflects native projection only, ten daily backups, separate configuration')
