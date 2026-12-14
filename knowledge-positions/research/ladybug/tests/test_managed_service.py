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
from managed_service import Service, OWNER_EXIT_TIMEOUT, OWNER_RELEASE_TIMEOUT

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
                assert config['ExitTimeOut'] == OWNER_EXIT_TIMEOUT
                assert config['ProgramArguments'] == [str(state/'bin/jitk-ladybug'), 'shared-service', str(port)]
                assert config['EnvironmentVariables']['JITK_DB'] == str(db)
                assert config['StandardOutPath'] == config['StandardErrorPath']
            else:
                config = service.path.read_text()
                assert 'KillMode=control-group' in config and 'RestartSec=10' in config
                assert f'TimeoutStopSec={OWNER_EXIT_TIMEOUT}' in config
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
from model_artifact import MODEL_DIGEST, model_path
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
            with patch.dict(os.environ,{'JITK_MCP_WORKSPACE':'0','JITK_LADYBUG_REMOTE_HOSTS':'other.example','JITK_LADYBUG_SOURCE_READERS':readers_b,'JITK_LADYBUG_QUERY_TIMEOUT_MS':'80000','JITK_LADYBUG_QUERY_PROFILE':'0','JITK_LADYBUG_BUFFER_MB':'1536'}):
                other.start(p)
            with patch.dict(os.environ,{'JITK_MCP_WORKSPACE':'1','JITK_LADYBUG_REMOTE_HOSTS':'one.example,two.example','JITK_LADYBUG_SOURCE_READERS':readers_a,'JITK_LADYBUG_QUERY_TIMEOUT_MS':'45000','JITK_LADYBUG_QUERY_PROFILE':'1','JITK_LADYBUG_BUFFER_MB':'2048','JITK_LADYBUG_MODEL_PATH':str(model_path(state)),'JITK_LADYBUG_MODEL_DIGEST':MODEL_DIGEST}):
                owner.start(p)
                other.start(p,inherit_policy=False)
            assert configured_environment(other.path,other.mac)['JITK_MCP_WORKSPACE']=='0'
            assert configured_environment(other.path,other.mac)['JITK_LADYBUG_REMOTE_HOSTS']=='other.example'
            assert configured_environment(other.path,other.mac)['JITK_LADYBUG_SOURCE_READERS']==readers_b
            assert configured_environment(other.path,other.mac)['JITK_LADYBUG_QUERY_TIMEOUT_MS']=='80000'
            assert configured_environment(other.path,other.mac)['JITK_LADYBUG_QUERY_PROFILE']=='0'
            assert configured_environment(owner.path,owner.mac)['JITK_LADYBUG_QUERY_TIMEOUT_MS']=='45000'
            assert configured_environment(owner.path,owner.mac)['JITK_LADYBUG_QUERY_PROFILE']=='1'
            assert configured_environment(owner.path,owner.mac)['JITK_LADYBUG_BUFFER_MB']=='2048'
            assert configured_environment(other.path,other.mac)['JITK_LADYBUG_BUFFER_MB']=='1536'
            for service in (owner,other):
                env=configured_environment(service.path,service.mac)
                assert env['JITK_LADYBUG_MODEL_PATH']==str(model_path(state))
                assert env['JITK_LADYBUG_MODEL_DIGEST']==MODEL_DIGEST
            with patch.dict(os.environ,{},clear=True):
                owner.start(p)
            assert configured_environment(owner.path,owner.mac)['JITK_MCP_WORKSPACE']=='1'
            assert configured_environment(owner.path,owner.mac)['JITK_LADYBUG_REMOTE_HOSTS']=='one.example,two.example'
            assert configured_environment(owner.path,owner.mac)['JITK_LADYBUG_SOURCE_READERS']==readers_a
            assert configured_environment(owner.path,owner.mac)['JITK_LADYBUG_BUFFER_MB']=='2048'
            with patch.dict(os.environ,{'JITK_MCP_WORKSPACE':'0','JITK_LADYBUG_REMOTE_HOSTS':'','JITK_LADYBUG_SOURCE_READERS':''}):
                owner.start(p)
            assert configured_environment(owner.path,owner.mac)['JITK_MCP_WORKSPACE']=='0'
            assert configured_environment(owner.path,owner.mac)['JITK_LADYBUG_REMOTE_HOSTS']==''
            assert configured_environment(owner.path,owner.mac)['JITK_LADYBUG_SOURCE_READERS']==''
print('PASS: selected owner policy persists on upgrade, explicit disable works; unaffected owner policy isolated')

# Reproduce the failed/interrupted upgrade: all definitions still exist,
# but another owner is inactive. Enumerate it anyway, keep the port and
# policy, and report failed readiness without hiding the healthy owner.
from managed_service import verify_owners
import json
from contextlib import redirect_stdout, redirect_stderr
from io import StringIO
from managed_service import main as service_main
with tempfile.TemporaryDirectory() as t, patch.dict(os.environ,{'HOME':t}):
    root=Path(t); state=root/'state'; state.mkdir(); foreign=root/'foreign'; foreign.mkdir()
    a=state/'a.lbdb'; b=state/'b.lbdb'; c=state/'c.lbdb'; outsider=foreign/'x.lbdb'
    for db in (a,b,c,outsider): db.write_bytes(b'preserved')
    sockets=[socket.socket() for _ in range(4)]
    try:
        for s in sockets: s.bind(('127.0.0.1',0))
        ports=[s.getsockname()[1] for s in sockets]
    finally:
        for s in sockets:s.close()
    for platform in ('darwin','linux'):
        with patch('managed_service.sys.platform',platform),patch('managed_service.check_shared') as check,patch('managed_service.run') as run:
            run.return_value=CompletedProcess([],1,'','')
            for db,port in zip((a,b,c,outsider),ports):
                Service(foreign if db==outsider else state,db).start(port)
            # Both inactive owners must be recovered, even though not loaded.
            assert {o.db for o in other_services(state,a)}=={b,c}
            assert all(not o.loaded() for o in other_services(state,a))
            assert all(x['status']=='not_ready' for x in verify_owners(state,a))
            manifest=root/'others.json'
            with patch.object(sys,'argv',['managed_service.py','stop-others',str(state),str(a),str(manifest)]):
                service_main()
            entries=json.loads(manifest.read_text())
            assert {x['db']:x['port'] for x in entries}=={str(b):ports[1],str(c):ports[2]}
            started=[]
            def restart(owner,port,**kw):
                started.append((owner.db,port,kw))
                if owner.db==b: raise RuntimeError('first owner failed')
            with patch.object(Service,'start',restart),patch.object(sys,'argv',['managed_service.py','start-others',str(state),str(a),str(manifest)]),redirect_stderr(StringIO()):
                try: service_main()
                except SystemExit as e: assert e.code==1
                else: raise AssertionError('restart failure hidden')
            assert {x[0] for x in started}=={b,c}
            assert all(x[2]=={'inherit_policy':False} for x in started)
            # One unhealthy listener must not hide healthy services.
            with patch.object(Service,'loaded',return_value=True):
                check.side_effect=lambda db,port: (_ for _ in ()).throw(ValueError('unready')) if db==b else None
                check.reset_mock()
                text=StringIO()
                with patch.object(sys,'argv',['managed_service.py','verify-all',str(state),str(a)]),redirect_stdout(text):
                    try: service_main()
                    except SystemExit as e: assert e.code==1
                    else: raise AssertionError('unready owner hidden')
                status={x['database']:x['status'] for x in map(json.loads,text.getvalue().splitlines())}
                assert status=={str(a):'ready',str(b):'not_ready',str(c):'ready'}
                assert check.call_count==3
                check.side_effect=None
            # A still-open port may be an unrelated listener: never kill it
            # or remove the native ownership inode to force a restart.
            owner=Service(state,a)
            lock=Path(str(a)+'.lock'); lock.touch(); original=lock.stat().st_ino
            with socket.socket() as listener:
                listener.bind(('127.0.0.1',ports[0])); listener.listen()
                with patch('managed_service.time.monotonic',side_effect=[0,OWNER_RELEASE_TIMEOUT+1]):
                    try: owner.stop()
                    except RuntimeError as e: assert 'port_released=False' in str(e)
                    else: raise AssertionError('active listener ignored')
                assert listener.fileno()>=0
            assert lock.stat().st_ino==original
            assert all(db.read_bytes()==b'preserved' for db in (a,b,c,outsider))
print('PASS: inactive owner recovery; all-owner readiness; failure isolation; foreign installation and live port preserved')
