"""Red-team cleanup using actual temporary files and simulated OS supervisor."""
import json
import os
import sys
import tempfile
from pathlib import Path
from subprocess import CompletedProcess
from unittest.mock import patch
sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from clean_install import clean, PREFIX

with tempfile.TemporaryDirectory() as tmp, patch.dict(os.environ, {'HOME':tmp}):
    h=Path(tmp)
    root=h/'jitk/jit-ladybug'
    root.mkdir(parents=True)
    (root/'old.lbdb').write_text('old')
    external=h/'original.md'; external.write_text('durable')
    agents=h/'Library/LaunchAgents'; agents.mkdir(parents=True)
    label=PREFIX+'a'*24
    (agents/(label+'.plist')).write_text('old')
    other=agents/'com.quatrus.omnigraph-server.plist'; other.write_text('other')
    cfg=h/'.claude.json'
    cfg.write_text(json.dumps({'mcpServers':{'old':{'command':str(root/'bin/jitk-ladybug')},'other':{'command':'omnigraph-server'}}}))
    skills=h/'.agents/skills'; skills.mkdir(parents=True)
    for name in ('jitk','jitk-ladybug'):
        (skills/name).mkdir()
    alive={label}
    calls=[]
    def run(*args,check=True):
        calls.append(args)
        if args[:2]==('launchctl','list'):
            return CompletedProcess(args,0,'\n'.join('123 0 '+x for x in alive),'')
        if args[:2]==('launchctl','print'):
            return CompletedProcess(args,0 if args[2].startswith('gui/') and label in alive else 1,'','')
        if args[:2]==('launchctl','bootout'):
            alive.clear()
            return CompletedProcess(args,0,'','')
        if args[0]=='lsof':
            assert not alive, 'must unload before testing open files'
            return CompletedProcess(args,1,'','')
        raise AssertionError(args)
    with patch('clean_install.sys.platform','darwin'),patch('clean_install.run',run):
        clean(root)
    assert not root.exists() and not alive
    assert other.exists() and external.read_text()=='durable'
    assert cfg.exists() and set(json.loads(cfg.read_text())['mcpServers'])=={'other'}
    assert (skills/'jitk').exists() and not (skills/'jitk-ladybug').exists()
    root.mkdir()
    (root/'data').write_text('keep')
    def busy(*args,check=True):
        return CompletedProcess(args,0,'busy','') if args[0]=='lsof' else run(*args,check=check)
    with patch('clean_install.sys.platform','darwin'),patch('clean_install.run',busy),patch('clean_install.time.sleep'):
        try: clean(root)
        except RuntimeError: pass
        else: raise AssertionError('busy owner not rejected')
    assert (root/'data').read_text()=='keep'
    try: clean(h)
    except ValueError: pass
    else: raise AssertionError('unsafe path accepted')
print('PASS: supervisor-first removal, unrelated services/sources preserved, active file owner blocks deletion, unsafe root rejected')

# A human moves the install directory and puts something else at the same path
# while cleanup is waiting for a process. Never erase the replacement.
with tempfile.TemporaryDirectory() as tmp, patch.dict(os.environ, {'HOME':tmp}):
    h=Path(tmp); root=h/'jitk/jit-ladybug'; root.mkdir(parents=True)
    (root/'old').write_text('old')
    moved=root.with_name('old-install')
    def swap(*args,check=True):
        if args[0]=='lsof':
            root.rename(moved)
            root.mkdir()
            (root/'new').write_text('new')
            return CompletedProcess(args,1,'','')
        if args[:2]==('launchctl','list'):
            return CompletedProcess(args,0,'','')
        raise AssertionError(args)
    with patch('clean_install.sys.platform','darwin'),patch('clean_install.run',swap):
        try: clean(root)
        except RuntimeError as e: assert 'path changed' in str(e)
        else: raise AssertionError('replacement directory deleted')
    assert (root/'new').read_text()=='new' and (moved/'old').read_text()=='old'
    print('PASS: renamed/replaced clean-build directory is not deleted')

# Supervisor reappears after initial shutdown; keep all installation files.
with tempfile.TemporaryDirectory() as tmp, patch.dict(os.environ, {'HOME':tmp}):
    h=Path(tmp); root=h/'jitk/jit-ladybug'; root.mkdir(parents=True)
    (root/'data').write_text('old')
    restarted=False
    def relaunch(*args,check=True):
        global restarted
        if args[0]=='lsof':
            restarted=True
            return CompletedProcess(args,1,'','')
        if args[:2]==('launchctl','list'):
            return CompletedProcess(args,0,'123 0 '+PREFIX+'a'*24 if restarted else '','')
        raise AssertionError(args)
    with patch('clean_install.sys.platform','darwin'),patch('clean_install.run',relaunch):
        try: clean(root)
        except RuntimeError as e: assert 'restarted' in str(e)
        else: raise AssertionError('restarted supervisor not detected')
    assert (root/'data').read_text()=='old'
    print('PASS: service restarted midway through clean build blocks deletion')
