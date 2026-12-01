"""Validate generated native service definitions without host service registration."""
import os
import plistlib
import socket
import sys
import tempfile
from pathlib import Path
from unittest.mock import patch
from subprocess import CompletedProcess

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from managed_service import Service

with tempfile.TemporaryDirectory() as tmp, patch.dict(os.environ, {'HOME': tmp}):
    state = Path(tmp) / 'installation'
    state.mkdir()
    db = state / 'jitk-knowledge.lbdb'
    db.write_bytes(b'preserved')
    with socket.socket() as s:
        s.bind(('127.0.0.1', 0))
        port = s.getsockname()[1]
    for platform in ('darwin', 'linux'):
        with patch('managed_service.sys.platform', platform), patch('managed_service.check_shared'), patch('managed_service.run') as run:
            run.return_value = CompletedProcess([], 1, '', '')
            service = Service(state, db)
            service.start(port)
            assert service.configured_port() == port
            assert service.name == Service(state, db).name
            assert service.name != Service(state, state/'other.lbdb').name
            if platform == 'darwin':
                config = plistlib.loads(service.path.read_bytes())
                assert config['KeepAlive'] and config['ThrottleInterval'] == 10
                assert config['ProgramArguments'] == [str(state/'bin/jitk-ladybug'), 'shared-service', str(port)]
                assert config['EnvironmentVariables']['JITK_DB'] == str(db)
                assert config['StandardOutPath'] == config['StandardErrorPath']
            else:
                config = service.path.read_text()
                assert 'KillMode=control-group' in config and 'RestartSec=10' in config
                assert 'Restart=always' in config and 'StartLimitBurst=5' in config
            service.stop()
            assert db.read_bytes() == b'preserved'
print('PASS: stable per-database unit, native service definitions, restart throttling and preserved DB')

# Exercise cross-database owner discovery from actual generated unit files.
from managed_service import other_services
with tempfile.TemporaryDirectory() as t, patch.dict(os.environ,{'HOME':t}):
    state=Path(t)/'state'; state.mkdir()
    a=state/'a.lbdb'; b=state/'b.lbdb'; a.touch(); b.touch()
    for platform in ('darwin','linux'):
        with patch('managed_service.sys.platform',platform),patch('managed_service.check_shared'),patch('managed_service.run') as run:
            run.return_value=CompletedProcess([],1,'','')
            for db in (a,b):
                with socket.socket() as sock:
                    sock.bind(('127.0.0.1',0)); p=sock.getsockname()[1]
                Service(state,db).start(p)
            run.return_value=CompletedProcess([],0,'','')
            others=other_services(state,a)
            assert [x.db for x in others]==[b]
    print('PASS: other active managed owner discovered on Darwin/Linux unit definitions')

# Upgrade persists explicit settings on the selected owner and never inherits
# those settings on other restarted database owners.
from managed_service import configured_environment
with tempfile.TemporaryDirectory() as t, patch.dict(os.environ,{'HOME':t}):
    state=Path(t)/'state'; state.mkdir()
    a=state/'a.lbdb'; b=state/'b.lbdb'; a.touch(); b.touch()
    with socket.socket() as sock:
        sock.bind(('127.0.0.1',0)); p=sock.getsockname()[1]
    for platform in ('darwin','linux'):
        with patch('managed_service.sys.platform',platform),patch('managed_service.check_shared'),patch('managed_service.run') as run:
            run.return_value=CompletedProcess([],1,'','')
            owner=Service(state,a); other=Service(state,b)
            readers_a='{"one.example":{"argv":["curl","{url}"]}}'
            readers_b='{"other.example":{"argv":["curl","{url}"]}}'
            with patch.dict(os.environ,{'JITK_MCP_WORKSPACE':'0','JITK_LADYBUG_REMOTE_HOSTS':'other.example','JITK_LADYBUG_SOURCE_READERS':readers_b}):
                other.start(p)
            with patch.dict(os.environ,{'JITK_MCP_WORKSPACE':'1','JITK_LADYBUG_REMOTE_HOSTS':'one.example,two.example','JITK_LADYBUG_SOURCE_READERS':readers_a}):
                owner.start(p)
                other.start(p,inherit_policy=False)
            assert configured_environment(other.path,other.mac)['JITK_MCP_WORKSPACE']=='0'
            assert configured_environment(other.path,other.mac)['JITK_LADYBUG_REMOTE_HOSTS']=='other.example'
            assert configured_environment(other.path,other.mac)['JITK_LADYBUG_SOURCE_READERS']==readers_b
            with patch.dict(os.environ,{},clear=True):
                owner.start(p)
            assert configured_environment(owner.path,owner.mac)['JITK_MCP_WORKSPACE']=='1'
            assert configured_environment(owner.path,owner.mac)['JITK_LADYBUG_REMOTE_HOSTS']=='one.example,two.example'
            assert configured_environment(owner.path,owner.mac)['JITK_LADYBUG_SOURCE_READERS']==readers_a
            with patch.dict(os.environ,{'JITK_MCP_WORKSPACE':'0','JITK_LADYBUG_REMOTE_HOSTS':'','JITK_LADYBUG_SOURCE_READERS':''}):
                owner.start(p)
            assert configured_environment(owner.path,owner.mac)['JITK_MCP_WORKSPACE']=='0'
            assert configured_environment(owner.path,owner.mac)['JITK_LADYBUG_REMOTE_HOSTS']==''
            assert configured_environment(owner.path,owner.mac)['JITK_LADYBUG_SOURCE_READERS']==''
print('PASS: selected owner policy persists on upgrade, explicit disable works; unaffected owner policy isolated')
