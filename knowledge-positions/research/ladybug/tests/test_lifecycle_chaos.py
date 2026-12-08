"""Two destructive journeys, only against disposable native test databases."""
import os
import signal
import socket
import subprocess
import sys
import tempfile
import time
from pathlib import Path
sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from jitk_ladybug import Kit
from shared_service import check_shared

HERE=Path(__file__).resolve().parents[1]
def wait_ready(db, port, proc):
    for _ in range(100):
        if proc.poll() is not None: raise AssertionError('owner died')
        try: check_shared(db,port); return
        except (ValueError,OSError): time.sleep(.1)
    raise AssertionError('owner did not become ready')
def check_blocked(db,port):
    try: check_shared(db,port)
    except (ValueError,OSError): return
    raise AssertionError('unexpected successful connection')
def report(n,name): print(f'PASS {n}: {name}',flush=True)
with tempfile.TemporaryDirectory() as tmp:
    state=Path(tmp); root=state/'sources'; root.mkdir()
    db=state/'databases/test/test.lbdb'; db.parent.mkdir(parents=True)
    env=dict(os.environ,JITK_HOME=tmp,JITK_DB=str(db),JITK_LADYBUG_BUFFER_MB='128',PYTHONPATH=str(HERE))
    command=[sys.executable,'-c','from entrypoint import main; main()']
    k=Kit(db,root,'chaos'); k.close()
    lock=Path(str(db)+'.lock'); token=Path(str(db)+'.mcp-token')
    def free_port():
        with socket.socket() as sock:
            sock.bind(('127.0.0.1',0)); return sock.getsockname()[1]
    port=free_port()
    def start():
        p=subprocess.Popen([*command,'shared-service',str(port)],env=env,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
        wait_ready(db,port,p); return p
    def stop(p,hard=False):
        if p.poll() is None:
            p.kill() if hard else p.terminate()
            p.wait(timeout=15)
    def probe(*args):
        return subprocess.run([*command,*args],env=env,capture_output=True,timeout=15)
    # Journey A: ordinary human interference during live service.
    p=start()
    try:
        assert b'database_busy' in probe('status').stdout
        report(1,'start direct MCP/CLI while service owns database')
        assert probe('shared-service',str(port)).returncode != 0
        report(2,'start second shared service on same database')
        os.kill(p.pid,signal.SIGSTOP)
        time.sleep(.1)
        os.kill(p.pid,signal.SIGCONT)
        wait_ready(db,port,p)
        report(3,'suspend/resume process (sleep proxy, not OS sleep)')
        moved=db.with_suffix('.moved')
        db.rename(moved)
        try: check_blocked(db,port)
        finally: moved.rename(db)
        wait_ready(db,port,p)
        report(4,'rename database while owner running; reject until restored')
        old_token=token.with_suffix('.moved')
        token.rename(old_token)
        try: check_blocked(db,port)
        finally: old_token.rename(token)
        wait_ready(db,port,p)
        report(5,'rename authentication token, no fallback')
        stop(p,hard=True)
        p=start()
        report(6,'SIGKILL owner then restart same database and port')
    finally: stop(p)

    # Journey B: maintenance / cold launch disruption.
    if os.getuid()!=0:
        original=lock.stat().st_mode & 0o777
        lock.chmod(0)
        try: assert probe().returncode!=0 and lock.stat().st_mode & 0o777 == 0
        finally: lock.chmod(original)
        report(7,'admin-only/permission-denied lock, no bypass')
    else: raise AssertionError('permission test needs ordinary user')
    moved=db.with_suffix('.moved')
    db.rename(moved)
    try:
        assert probe('status').returncode!=0 and not db.exists()
    finally: moved.rename(db)
    report(8,'move database before startup, no empty recreation')
    with socket.socket() as sock:
        sock.bind(('127.0.0.1',port)); sock.listen()
        assert probe('shared-service',str(port)).returncode!=0
    p=start(); stop(p)
    report(9,'unrelated port owner survives; retry works after release')

    # Real installer mutex contention and crash recovery.
    cmd=[sys.executable,str(HERE/'install_lock.py'),str(state)]
    child=subprocess.Popen([*cmd,sys.executable,'-c','import time; print("ready",flush=True);time.sleep(60)'],stdout=subprocess.PIPE,text=True)
    try:
        assert child.stdout.readline().strip()=='ready'
        other=subprocess.run([*cmd,'true'],capture_output=True)
        assert other.returncode!=0 and b'already running' in other.stderr
        report(10,'second installer cannot modify same installation')
        import hashlib
        lockpath=Path(tempfile.gettempdir())/f'jitk-install-{os.getuid()}-{hashlib.sha256(os.fsencode(state.resolve())).hexdigest()}.lock'
        moved=lockpath.with_suffix('.moved')
        lockpath.rename(moved)
        try:
            assert subprocess.run([*cmd,'true'],capture_output=True).returncode!=0
        finally: moved.rename(lockpath)
        report('10b','renaming installer lock still cannot acquire stable guard')
    finally: child.kill(); child.wait()
    assert subprocess.run([*cmd,'true']).returncode==0
    report(11,'kill installer; kernel releases mutex, rerun succeeds')
    # Lock replacement is a separate live-owner adversarial case.
    p=start()
    try:
        moved_lock=lock.with_suffix('.moved')
        lock.rename(moved_lock)
        try:
            second=probe('shared-service',str(free_port()))
            assert second.returncode!=0, 'renamed lock permitted duplicate native owner'
        finally:
            if lock.exists(): lock.unlink()
            moved_lock.rename(lock)
        report(12,'rename live lock; native owner still exclusive')
    finally: stop(p)

# Journey C: interrupt destructive maintenance before publication.
from source_inventory import write_inventory, reset_database
with tempfile.TemporaryDirectory() as tmp:
    state=Path(tmp); root=state/'sources'; root.mkdir()
    db=state/'test.lbdb'
    env=dict(os.environ,JITK_HOME=tmp,JITK_DB=str(db),PYTHONPATH=str(HERE),JITK_LADYBUG_BUFFER_MB='128')
    os.environ.update(JITK_HOME=tmp,JITK_DB=str(db))
    k=Kit(db,root,'chaos')
    manifest=write_inventory(db,root,'chaos',k.list_sources()); k.close()
    original=(db.stat().st_dev,db.stat().st_ino)
    # Pause after the native replacement is actually constructed.
    child=subprocess.Popen([sys.executable,'-c',"""
import sys,time
import jitk_ladybug
from source_inventory import reset_database
Native=jitk_ladybug.Kit
def pause(*a,**kw):
    kit=Native(*a,**kw)
    if '.rebuild-' in str(a[0]):
        print('staged',flush=True)
        time.sleep(60)
    return kit
jitk_ladybug.Kit=pause
reset_database(sys.argv[1],sys.argv[2],sys.argv[3])
""",tmp,manifest,'overwrite'],env=env,stdout=subprocess.PIPE,text=True)
    try:
        assert child.stdout.readline().strip()=='staged'
        child.kill(); child.wait()
    finally:
        if child.poll() is None: child.kill(); child.wait()
    assert db.exists() and (db.stat().st_dev,db.stat().st_ino)==original
    k=Kit(db,None,None); k.close()
    report(13,'kill overwrite mid-build; original still opens')
    reset_database(state,manifest,'overwrite')
    assert not list(state.glob('.test.lbdb.rebuild-*'))
    k=Kit(db,None,None); assert k.list_sources()==[]; k.close()
    report(14,'rerun overwrite; abandoned staging removed, valid replacement')
    manifest=write_inventory(db,root,'chaos',[])
    reset_database(state,manifest,'refresh')
    k=Kit(db,None,None); assert k.list_sources()==[]; k.close()
    report(15,'refresh native replacement on empty source set')
    # A missing original no longer blocks the whole authorized rebuild.
    from rebuild_recovery import step, status
    k=Kit(db,None,None)
    k.q("CREATE (:JReceipt {sourceKey:'missing.txt',version:'sha256:test',count:1})")
    manifest=write_inventory(db,root,'chaos',k.list_sources())
    original=(db.stat().st_dev,db.stat().st_ino)
    k.close()
    os.environ['JITK_LADYBUG_EXTRACTOR']='/not-an-extractor'
    reset_database(state,manifest,'refresh')
    assert (db.stat().st_dev,db.stat().st_ino)!=original
    k=Kit(db,None,None)
    try:
        assert k.list_sources()[0]['state']=='registered_pending'
        assert step(k)['state']=='working'
        assert status(k)['blocked']['missing.txt']['code']=='source_inaccessible'
    finally: k.close()
    k=Kit(db,None,None)
    try: assert status(k)['pending']==1 and status(k)['state']=='blocked'
    finally: k.close()
    report(16,'missing registered source retained as pending in new database; blocked status survives restart')

# A renamed sidecar cannot bypass the still-held native inode during publication.
from unittest.mock import patch
with tempfile.TemporaryDirectory() as tmp:
    state=Path(tmp); root=state/'source'; root.mkdir(); db=state/'test.lbdb'
    os.environ.update(JITK_HOME=tmp,JITK_DB=str(db))
    k=Kit(db,root,'chaos'); manifest=write_inventory(db,root,'chaos',[]); k.close()
    original_replace=os.replace; side=Path(str(db)+'.lock'); moved=side.with_suffix('.moved')
    def publish(src,dst):
        if Path(dst)==db:
            side.rename(moved)
            try:
                other=subprocess.run([sys.executable,'-c','from jitk_ladybug import Kit; import sys; Kit(sys.argv[1],None,None)',str(db)],env=dict(os.environ,PYTHONPATH=str(HERE)),capture_output=True)
                assert other.returncode!=0 and b'native file already owned' in other.stderr,other
            finally:
                side.unlink(missing_ok=True); moved.rename(side)
        return original_replace(src,dst)
    with patch('source_inventory.os.replace',publish): reset_database(state,manifest,'overwrite')
    k=Kit(db,None,None); k.close()
    report(17,'renamed sidecar at final rebuild publication: second native owner rejected')
