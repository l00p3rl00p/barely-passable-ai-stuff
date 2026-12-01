"""Native scope recovery, and a missing registered file must fail closed."""
import os, subprocess, tempfile, sys
from pathlib import Path
from pathlib import Path
from jitk_ladybug import Kit
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from mcp_seam import Seam
with tempfile.TemporaryDirectory() as tmp:
    state=Path(tmp)
    root=state/'non-default-source-root'; root.mkdir()
    db=state/'custom-name.lbdb'
    k=Kit(db,root,'custom-authority'); k.close()
    os.environ['JITK_HOME']=tmp
    k=Kit(db,None,None)
    assert k.root==root and k.authority=='custom-authority'
    response=Seam(k).invoke('list_projects',{})
    assert response['data']['database']==db.name
    assert response['data']['projects'][0]['project']=='custom-authority'
    guide=Seam(k,local_management=True).invoke('guide',{'intent':'find','target':'missing'})
    assert guide['data']['guidance']['databases'] and not guide['data']['guidance']['matches']
    k.close()
    missing=state/'missing.lbdb'
    proc=subprocess.run(['jitk-ladybug'],env=dict(os.environ,JITK_HOME=tmp,JITK_DB=str(missing)),capture_output=True)
    assert proc.returncode and not missing.exists()
print('PASS: stored native scope restored; exact database provenance; missing MCP file rejected')
