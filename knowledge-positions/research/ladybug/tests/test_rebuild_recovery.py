"""Actual native persistence and owner restart; no original source bytes copied."""
import os, sys, tempfile, time
from pathlib import Path
sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from jitk_ladybug import Kit
from rebuild_recovery import begin, step, status, intent
from source_inventory import write_inventory, reset_database
from remote_sources import locator

real_extractor = os.environ.get('JITK_LADYBUG_EXTRACTOR')

with tempfile.TemporaryDirectory() as td:
    home=Path(td); root=home/'sources'; root.mkdir(); db=home/'test.lbdb'
    os.environ.update(JITK_HOME=str(home),JITK_DB=str(db),JITK_LADYBUG_BUFFER_MB='128',JITK_LADYBUG_EXTRACTOR='/not-required-for-missing-source')
    k=Kit(db,root,'recovery',True)
    # Two real missing local originals, plus a blocked remote locator. The
    # inventory contains only source identities, never mock KP payloads.
    url='https://example.invalid/no-original.md'
    sources=[{'key':key,'locator':key,'mode':'ingest','kind':'file'} for key in ('a.md','b.md')]
    sources.append({'key':locator(url),'locator':url,'mode':'reference','kind':'https','parser_hint':'md'})
    try:
        assert begin(k,sources)['pending']==3
        assert all(s['state']=='registered_pending' for s in k.list_sources())
        manifest=write_inventory(db,root,'recovery',k.list_sources())
        original=db.stat().st_ino
    finally: k.close()
    reset_database(home,manifest,'refresh')
    assert db.stat().st_ino==original # repeated refresh resumes, never erases progress
    k=Kit(db,None,None)
    try:
        assert status(k)['pending']==3
        assert k.q('MATCH (n:JItem) RETURN count(n)')==[[0]]
        assert step(k,now=1000)['source_key']=='a.md'
        assert status(k)['blocked']['a.md']['code']=='source_inaccessible'
    finally: k.close()
    k=Kit(db,None,None)
    try:
        assert status(k)['pending']==3 and len(k.list_sources())==3
        assert step(k,now=1001)['source_key']=='b.md' # skip previously blocked
        assert set(status(k)['blocked'])=={'a.md','b.md'}
        try: begin(k,sources)
        except PermissionError: pass
        else: raise AssertionError('consumer authorized rebuild')
    finally: k.close()
    # Explicit admin resume must not lose existing bindings or reset records.
    k=Kit(db,None,None,True)
    try:
        assert begin(k,sources)['pending']==3
        assert len(status(k)['blocked'])==2
        try: begin(k,sources[1:])
        except ValueError: pass
        else: raise AssertionError('truncated inventory accepted')
        # Explicit delete cancels the authorization, so maintenance cannot
        # silently resurrect the deleted corpus.
        k.reset_all('.','reset_all_ladybug')
        assert intent(k) is None and not k.list_sources()
        assert step(k)['state']=='idle'
    finally: k.close()
print('PASS: native source registry survives repeated refresh/reopen; independent failure backoff, authorized resume, no consumer escalation, and explicit reset cancels resurrection')

# Real hosted owner (no test intervention once it starts) resumes the next
# source after reopen, while a durable per-source failure remains backed off.
import socket, subprocess
from shared_service import check_shared
with tempfile.TemporaryDirectory() as td:
    home=Path(td); root=home/'sources'; root.mkdir(); db=home/'test.lbdb'
    env=dict(os.environ,JITK_HOME=td,JITK_DB=str(db),PYTHONPATH=str(Path(__file__).resolve().parents[1]))
    k=Kit(db,root,'recovery',True)
    try:
        begin(k,[{'key':key,'locator':key,'mode':'ingest','kind':'file'} for key in ('first.md','second.md')])
        step(k)
        first=status(k)['blocked']['first.md']['retry_at']
    finally: k.close()
    with socket.socket() as sock:
        sock.bind(('127.0.0.1',0));port=sock.getsockname()[1]
    p=subprocess.Popen([sys.executable,'-c','from entrypoint import main; main()','shared-service',str(port)],env=env,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
    try:
        for i in range(100):
            if p.poll() is not None: raise AssertionError('hosted owner exited')
            try: check_shared(db,port);break
            except (ValueError,OSError): time.sleep(.1)
        else: raise AssertionError('owner did not start')
        time.sleep(1.5) # no caller scan/rescan; existing owner worker resumes
    finally:
        p.terminate();p.wait(timeout=20)
    k=Kit(db,None,None)
    try:
        s=status(k)
        assert set(s['blocked'])=={'first.md','second.md'},s
        assert s['blocked']['first.md']['retry_at']==first
        assert len(k.list_sources())==2 and s['pending']==2
    finally:k.close()
print('PASS: actual hosted MCP owner independently resumed pending source and retained prior retry state')

# Optional positive intake test against the actual installed native extractor.
# No fake extraction or fabricated receipts: run this in the release environment.
if real_extractor and Path(real_extractor).is_file():
    with tempfile.TemporaryDirectory() as td:
        home=Path(td); root=home/'sources'; root.mkdir(); db=home/'test.lbdb'
        (root/'a.md').write_text('# Native first source\n\nFirst actual rebuild fixture.\n')
        (root/'remote').mkdir()
        (root/'remote'/'b.md').write_text('# Native second source\n\nSecond actual rebuild fixture.\n')
        os.environ.update(JITK_HOME=td,JITK_DB=str(db),JITK_LADYBUG_EXTRACTOR=real_extractor)
        k=Kit(db,root,'recovery',True)
        try:
            assert begin(k,[{'key':key,'locator':key,'mode':'ingest','kind':'file'} for key in ('a.md','missing.md','remote/b.md')])['pending']==3
            step(k)
            assert status(k)['admitted']==1
            before=k.q('MATCH (r:JReceipt {sourceKey:"a.md"}) RETURN r.version,r.count')
            assert before and before[0][1]>0
        finally: k.close()
        k=Kit(db,None,None)
        try:
            step(k);step(k)
            assert status(k)['admitted']==2 and status(k)['pending']==1
            assert status(k)['blocked']['missing.md']['code']=='source_inaccessible'
            assert k.q('MATCH (r:JReceipt {sourceKey:"a.md"}) RETURN r.version,r.count')==before
            assert k.q('MATCH (r:JReceipt {sourceKey:"remote/b.md"}) RETURN r.count')[0][0]>0
        finally: k.close()
    print('PASS: real extractor admission resumes without reprocessing admitted sources; missing original stays pending')
else:
    print('SKIP: positive native extraction requires JITK_LADYBUG_EXTRACTOR pointing at the installed adapter')
