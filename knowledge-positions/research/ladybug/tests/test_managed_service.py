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
