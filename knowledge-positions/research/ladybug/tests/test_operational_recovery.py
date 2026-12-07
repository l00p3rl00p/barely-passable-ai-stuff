"""Operational recovery regressions on real native databases and originals.

Covers: exact-name routing that does not wait behind unrelated busy domains,
non-blocking catalog rows, source_changed blocks held until rescan without
re-reading the original, candidate verification that reads no originals,
background continuation for hybrid searches containing ranked, and phase /
category tagging of unclassified native failures.
"""
import os
import sys
import tempfile
import threading
import time
from pathlib import Path

HERE=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(HERE))

from jitk_ladybug import Kit,failure_phase,failure_category
from deterministic_enrichment import Worker
from mcp_seam import Seam
from workspace import Workspace,WorkspaceError


def native(state,name,project,text):
    path=state/'databases'/name/(name+'.lbdb'); path.parent.mkdir(parents=True)
    root=path.parent/'sources'; root.mkdir()
    (root/'evidence.md').write_text(text)
    k=Kit(path,root,project,admin=True)
    try: assert k.scan()['status']=='complete'
    finally: k.close()
    return path


def routing(state):
    anchor=native(state,'anchor','anchor','# Anchor\n\nAnchor evidence.\n')
    plain=native(state,'plain','plain','# Plain\n\nPlain evidence.\n')
    busy=native(state,'busy','busy','# Busy\n\nBusy evidence.\n')
    k=Kit(anchor,None,None,allow_create=False)
    try:
        ws=Workspace(k)
        held=threading.Event(); release=threading.Event()
        def hold():
            # Real in-process ownership of an unrelated domain, as background
            # Touch 1 / Refresh work holds it.
            with ws.idle_kit(busy):
                held.set(); release.wait(60)
        t=threading.Thread(target=hold); t.start()
        try:
            assert held.wait(30)
            started=time.monotonic()
            assert ws.path_for_project('plain')==plain
            assert time.monotonic()-started<5,'exact-name route waited behind an unrelated busy domain'
            rows={r['name']:r for r in ws.inventory()}
            assert rows['busy']['available'] is False and rows['busy']['error']=='database_busy',rows['busy']
            assert rows['plain']['available'] and rows['plain']['project']=='plain'
            # The busy domain itself is never substituted.
            try: ws.idle_kit(busy,blocking=False).__enter__()
            except WorkspaceError as e: assert e.code=='database_busy'
            else: raise AssertionError('busy domain must report database_busy')
        finally:
            release.set(); t.join(30)
        assert ws.path_for_project('busy')==busy
    finally:
        k.close()


def blocked_source(state):
    root=state/'changed'; root.mkdir()
    doc=root/'facts.md'; doc.write_text('# Facts\n\n'+'A recorded fact.\n\n'*20)
    k=Kit(state/'changed.lbdb',root,'changed',True)
    try:
        assert k.scan()['status']=='complete'
        # A real original change after admission.
        doc.write_text('# Facts\n\nThe original changed after admission.\n')
        reads=[]; read=k.source_bytes
        def counted(key): reads.append(key); return read(key)
        k.source_bytes=counted
        worker=Worker(); result=worker.step(k)
        assert result.get('newly_blocked',{}).get('code')=='source_changed',result
        row=result['blocked']['sources'][0]
        assert row=={'source_key':'facts.md','code':'source_changed','stage':'touch1','retry':'after_rescan','retry_in_seconds':row['retry_in_seconds']},row
        assert reads==['facts.md']
        # Interval expiry with an unchanged admitted receipt keeps the block
        # without downloading or parsing the original again.
        worker.blocked['facts.md']=0
        result=worker.step(k)
        assert reads==['facts.md'],reads
        assert result['state']=='blocked' and result['blocked']['count']==1 and not result.get('newly_blocked'),result
        # An explicit rescan publishes a new admitted version; the next expiry
        # releases the block and the source is verified again from its original.
        assert k.rescan()['status'] in ('complete','partial')
        worker.blocked['facts.md']=0
        worker.expire_blocks(k)
        assert 'facts.md' not in worker.blocked
    finally:
        k.close()


def candidate_verification(state):
    root=state/'cand'; root.mkdir()
    doc=root/'notes.md'; doc.write_text('# Gearbox\n\nThe gearbox ratio is recorded here.\n')
    k=Kit(state/'cand.lbdb',root,'cand',True)
    try:
        assert k.scan()['status']=='complete'
        doc.unlink()  # The original is now unreadable.
        seam=Seam(k); scope={'project':'cand'}
        out=seam.invoke('search',{'scope':scope,'query':'gearbox','method':'hybrid',
                                  'options':{'methods':['lexical','exact'],'verification':'candidate','limit':10}})
        assert out['outcome']=='completed',out
        data=out['data']
        assert data['verification']['mode']=='candidate' and data['verification']['originals_read'] is False,data['verification']
        results=data['results']; assert results,data
        assert all(r['currency']=='unverified' and r['verification']=='candidate' for r in results),results
        rejected=seam.invoke('search',{'scope':scope,'query':'gearbox','method':'ranked','options':{'verification':'candidate'}})
        assert rejected['outcome']!='completed',rejected
    finally:
        k.close()


def background_routing():
    bg=Seam.background_search
    assert bg({'method':'ranked'})
    assert bg({'method':'hybrid'})  # default methods include ranked
    assert bg({'method':'hybrid','options':{'methods':['ranked','exact']}})
    assert not bg({'method':'hybrid','options':{'methods':['exact','ngram_vector']}})
    assert not bg({'method':'hybrid','options':{'verification':'candidate'}})
    assert not bg({'method':'exact'})


def failure_tagging():
    try:
        with failure_phase('outer'):
            with failure_phase('audit_snapshot'):
                raise RuntimeError('Buffer manager exception: unable to allocate')
    except RuntimeError as error:
        assert error.jitk_phase=='audit_snapshot'
        assert failure_category(error)=='native_buffer_pool_exhausted'
    assert failure_category(MemoryError())=='process_memory_exhausted'
    assert failure_category(OSError('disk'))=='local_io_error'


def main():
    with tempfile.TemporaryDirectory() as d:
        state=Path(os.path.realpath(d))
        save={k:os.environ.get(k) for k in ('JITK_HOME','HOME')}
        os.environ['JITK_HOME']=str(state); os.environ['HOME']=str(state)
        try:
            background_routing(); failure_tagging()
            candidate_verification(state)
            blocked_source(state)
            routing(state)
        finally:
            for k,v in save.items():
                if v is None: os.environ.pop(k,None)
                else: os.environ[k]=v
    print('operational recovery: ok')


if __name__=='__main__':
    main()
