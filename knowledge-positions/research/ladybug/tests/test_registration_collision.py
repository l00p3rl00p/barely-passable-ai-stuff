"""Actual install-register entrypoint must preserve an unrelated MCP."""
import json
import os
import subprocess
import tempfile
import sys
from pathlib import Path
HERE=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(HERE))
from jitk_ladybug import Kit
with tempfile.TemporaryDirectory() as t:
    root=Path(t); state=root/'jitk'; db=state/'research.lbdb'
    (state/'bin').mkdir(parents=True); (state/'bin/jitk-ladybug').touch(); sources=root/'source'; sources.mkdir(); k=Kit(db,sources,'test'); k.close()
    env=dict(os.environ,HOME=t,JITK_HOME=str(state))
    config=root/'.gemini/antigravity/mcp_config.json'; config.parent.mkdir(parents=True)
    unrelated={'mcpServers':{'research':{'command':'unrelated-service','args':['valuable']}}}
    config.write_text(json.dumps(unrelated))
    cmd=[sys.executable,str(HERE/'database_management.py'),'install-register',str(db),'antigravity','stdio']
    r=subprocess.run(cmd,env=env,capture_output=True,text=True)
    assert r.returncode!=0 and 'configuration preserved' in r.stderr and json.loads(config.read_text())==unrelated,r
    config.write_text(json.dumps({'mcpServers':{}}))
    subprocess.run(cmd,env=env,check=True)
    subprocess.run(cmd,env=env,check=True)
    assert json.loads(config.read_text())['mcpServers']['research']['env']['JITK_DB']==str(db)
    print('PASS: unowned collision preserved; fresh and repeated actual registration succeeds')
    junk=state/'junk.lbdb'; junk.write_text('not native')
    config_before=config.read_bytes()
    r=subprocess.run([sys.executable,str(HERE/'database_management.py'),'install-register',str(junk),'antigravity','stdio'],env=env,capture_output=True)
    assert r.returncode!=0 and config.read_bytes()==config_before
    external=root/'external.lbdb'; k=Kit(external,sources,'foreign'); k.close()
    companion=external.with_suffix('.toml'); companion.write_text('unrelated = true\n')
    r=subprocess.run([sys.executable,str(HERE/'database_management.py'),'install-register',str(external),'antigravity','stdio'],env=env,capture_output=True)
    assert r.returncode!=0 and companion.read_text()=='unrelated = true\n' and config.read_bytes()==config_before
    print('PASS: invalid DB and unowned metadata companion rejected before registration')
