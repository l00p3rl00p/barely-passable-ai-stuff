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
            scoped=Seam(k,workspace=ws,workspace_local=True).invoke('list_projects',{})
            assert scoped['outcome']=='completed',scoped
            assert {'anchor','plain'} <= {p['project'] for p in scoped['data']['projects']},scoped
            assert 'busy' not in {p['project'] for p in scoped['data']['projects']},scoped
            assert not scoped['data']['coverage']['complete'],scoped
            bound=Seam(k).invoke('list_projects',{})
            assert bound['data']['projects']==[{'project':'anchor'}],bound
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
    original=doc.read_bytes()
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
        assert row=={'source_key':'facts.md','code':'source_changed','stage':'touch1','retry':'after_rescan_or_backoff','retry_in_seconds':row['retry_in_seconds']},row
        assert 50<=row['retry_in_seconds']<=60 and reads==['facts.md'],(row,reads)
        # Before expiry the known-changed original is never read again.
        for _ in range(3): assert worker.step(k)['state']=='blocked'
        assert reads==['facts.md'],reads
        # The current skip list is published at a stable status path, even
        # after the last batch changes.
        seam=Seam(k); seam.touch1_worker=worker
        status=seam.invoke('status',{'scope':{'project':'changed'},'mode':'summary'})
        del reads[1:]  # status itself is not the worker; count worker reads only
        assert status['data']['deterministic_enrichment']['blocked']['count']==1,status['data'].get('deterministic_enrichment')
        # Expiry re-verifies once (self-healing) and the next hold doubles.
        worker.blocked['facts.md']=0
        result=worker.step(k)
        assert reads==['facts.md']*2,reads
        assert 110<=result['blocked']['sources'][0]['retry_in_seconds']<=120,result
        # A reverted original heals without restart or rescan.
        doc.write_bytes(original)
        worker.blocked['facts.md']=0
        result=worker.step(k)
        assert result['state']=='working' and 'facts.md' not in worker.blocked,result
        # A changed original released by an explicit rescan is not held for
        # the remaining backoff: the new admitted version releases it at once.
        admitted=k.q('MATCH (r:JReceipt {sourceKey:$key}) RETURN r.version',key='facts.md')[0][0]
        worker.block('facts.md',admitted,'source_changed','touch1')
        worker.block('facts.md',admitted,'source_changed','touch1')  # second failure: longer hold
        assert worker.blocked['facts.md']>time.monotonic()+100
        worker.expire_blocks(k); assert 'facts.md' in worker.blocked  # unchanged receipt keeps the hold
        doc.write_text('# Facts\n\nChanged again after admission.\n')
        assert k.rescan()['status'] in ('complete','partial')
        worker.expire_blocks(k)
        assert 'facts.md' not in worker.blocked
    finally:
        k.close()


def idle_domain_holds(state):
    """Background Touch 1 on an idle managed domain keeps its source skips."""
    anchor=native(state,'idleanchor','idleanchor','# Anchor\n\nAnchor evidence.\n')
    path=state/'databases'/'idlechg'/'idlechg.lbdb'; path.parent.mkdir(parents=True)
    root=path.parent/'sources'; root.mkdir()
    (root/'a.md').write_text('# A\n\n'+'Alpha fact.\n\n'*30); (root/'b.md').write_text('# B\n\n'+'Beta fact.\n\n'*30)
    for n in range(3): (root/f'c{n}.md').write_text(f'# C{n}\n\n'+'Gamma fact.\n\n'*30)
    k=Kit(path,root,'idlechg',admin=True)
    try: assert k.scan()['status']=='complete'
    finally: k.close()
    (root/'a.md').write_text('# A\n\nChanged after admission.\n')
    for n in range(3): (root/f'c{n}.md').write_text(f'# C{n}\n\nAlso changed.\n')
    k=Kit(anchor,None,None,allow_create=False)
    try:
        ws=Workspace(k); seam=Seam(k,workspace=ws,workspace_local=True); results=[]
        for _ in range(40):
            r=ws.touch1_idle_step(seam)
            if r is not None: results.append(r)
            elif results and results[-1].get('state')!='working': break
        worker=seam.touch1_idle_workers['idlechg']
        # Without clearing the 60 s domain retry, every changed source is
        # classified and the healthy one assessed within one pass of steps.
        bad={'a.md','c0.md','c1.md','c2.md'}
        assert bad<=set(worker.blocked) and all(sum(n for (key,_,_),n in worker.attempts.items() if key==b)==1 for b in bad),(worker.blocked,worker.attempts)
        logged=[r for r in results if r.get('newly_blocked') and r.get('domain')=='idlechg']
        assert sorted(r['newly_blocked']['source_key'] for r in logged)==sorted(bad),logged
        # Routed status reads this domain's persistent worker, not an empty one.
        st=seam.invoke('status',{'scope':{'project':'idlechg'},'mode':'summary'})
        blocked=st['data']['deterministic_enrichment']['blocked']
        assert st['outcome']=='completed' and blocked['count']==4,st
        assert sorted(row['source_key'] for row in blocked['sources'])==sorted(bad),blocked
    finally:
        k.close()
    k=Kit(path,root,'idlechg',admin=True)
    try:
        pending=k.q("MATCH (n:JItem) WHERE n.active=true AND n.touch=0 AND n.deterministicAssessment IS NULL RETURN n.sourceKey,count(n)")
        assert all(key in ('a.md','c0.md','c1.md','c2.md') for key,_ in pending),pending  # the healthy source was fully assessed
    finally:
        k.close()


def fusion_and_positions(state):
    root=state/'fuse'; root.mkdir()
    body='# Turbine\n\n'+''.join(f'Turbine blade note {n}.\n\n' for n in range(8))
    (root/'a.md').write_text(body); (root/'b.md').write_text(body.replace('Turbine','Rotor',1))
    k=Kit(state/'fuse.lbdb',root,'fuse',True)
    try:
        assert k.scan()['status']=='complete'
        seam=Seam(k); scope={'project':'fuse'}
        # Structural matches are unranked (equal raw score): equal fusion weight.
        out=seam.invoke('search',{'scope':scope,'query':'a.md','method':'hybrid','options':{'methods':['structural'],'limit':50}})
        weights={round(r['signals']['structural']['fusion_contribution'],9) for r in out['data']['results']}
        assert len(out['data']['results'])>1 and len(weights)==1,(len(out['data']['results']),weights)
        # Each method's total reciprocal-rank weight is preserved exactly.
        n=out['data']['context']['method_hits']['structural']
        total=sum(r['signals']['structural']['fusion_contribution'] for r in out['data']['results'])
        if n==len(out['data']['results']):
            assert abs(total-sum(1/(r+1) for r in range(n)))<1e-9,(total,n)
        # Ranked source-root hits carry the finest containing canonical KPs.
        hits=seam.invoke('search',{'scope':scope,'query':'turbine blade note','method':'ranked','options':{'limit':5}})
        if hits['outcome']=='running':
            # Background ranked job: poll with the returned cursor.
            cursor=hits['data']['pagination']['next_cursor']
            for _ in range(100):
                hits=seam.invoke('search',{'scope':scope,'query':'turbine blade note','method':'ranked','options':{'limit':5,'cursor':cursor}})
                if hits['outcome']!='running': break
                time.sleep(.1)
        mapped=[h for h in hits['data']['results'] if h.get('positions')]
        assert mapped,hits['data']['results'][:1]
        for h in mapped:
            a,b=h['evidence']['byte_span']
            for p in h['positions']:
                lo,hi=p['byte_span']
                assert lo<b and hi>a and p['id']!=h['id'] and p['kind']!='source',p
                assert p['relation']==('contains_evidence' if lo<=a and hi>=b else 'overlaps_evidence'),p
                assert k.get(p['id'])['source']['key']==h['source']['key']
        # Hybrid must retain ranked's fine-grained canonical positions alongside
        # the evidence it already forwards, rather than returning root IDs only.
        hybrid=seam.invoke('search',{'scope':scope,'query':'turbine blade note','method':'hybrid',
                                      'options':{'methods':['ranked','structural'],'limit':5}})
        if hybrid['outcome']=='running':
            cursor=hybrid['data']['pagination']['next_cursor']
            for _ in range(100):
                hybrid=seam.invoke('search',{'scope':scope,'query':'turbine blade note','method':'hybrid',
                                            'options':{'methods':['ranked','structural'],'limit':5,'cursor':cursor}})
                if hybrid['outcome']!='running': break
                time.sleep(.1)
        assert hybrid['outcome'] in ('completed','partial'),hybrid
        assert any(h.get('positions') for h in hybrid['data']['results'] if 'ranked' in h['matched_methods']),hybrid
        # Stored snapshot rows include positions and stay within the byte bound.
        import json as _json
        from retrieval import ranked
        for bound in (1500,4000):
            snap=ranked(k,'turbine blade note',{'limit':50},collect_limit=50,collect_bytes=bound)
            size=sum(len(_json.dumps(h,ensure_ascii=False,separators=(',',':')).encode('utf8')) for h in snap['results'])
            assert size<=bound,(bound,size)
    finally:
        k.close()


def candidate_verification(state):
    root=state/'cand'; root.mkdir()
    doc=root/'notes.md'; doc.write_text('# Gearbox\n\nThe gearbox ratio is recorded here.\n')
    k=Kit(state/'cand.lbdb',root,'cand',True)
    try:
        assert k.scan()['status']=='complete'
        ids=k.q("MATCH (n:JItem) WHERE n.active=true AND n.sourceKey='notes.md' RETURN n.id")
        root_id=k.q("MATCH (n:JItem) WHERE n.active=true AND n.sourceKey='notes.md' AND n.kind='source' RETURN n.id")[0][0]
        assert k.count_matches('notes.md','exact')==len(ids)
        assert k.search('notes.md','exact',limit=1)[0]['id']==root_id
        doc.unlink()  # The original is now unreadable.
        seam=Seam(k); scope={'project':'cand'}
        # Advertised to consuming agents through live capabilities.
        caps=seam.invoke('capabilities',{})['data']
        assert set(caps['methods'])>={'ranked','hybrid','semantic_vector','ngram_vector','exact','structural','graph'},caps['methods']
        assert caps['candidate_verification']['values']==['original','candidate'],caps['candidate_verification']
        assert 'hybrid' in caps['ranked_continuation']['background'],caps['ranked_continuation']
        out=seam.invoke('search',{'scope':scope,'query':'gearbox','method':'hybrid',
                                  'options':{'methods':['lexical','exact'],'verification':'candidate','limit':10}})
        assert out['outcome']=='completed',out
        # A missing original does not prevent native recorded neighbor lookup.
        neighbors=seam.invoke('neighbors',{'scope':scope,'id':root_id})
        assert neighbors['outcome'] in ('completed','partial') and neighbors['data']['edges'],neighbors
        assert k.count_matches('notes.md','exact')==len(ids)
        # Ordinary count queries report the admitted inventory, not source
        # currency. An unregistered/absent source is still visible in coverage.
        original_reads=[]
        read=k.source_bytes
        def counted(key): original_reads.append(key); return read(key)
        k.source_bytes=counted
        count=seam.invoke('answer',{'scope':scope,'question':{'kind':'count','method':'exact','query':'notes.md'}})
        assert not original_reads,original_reads
        assert count['data']['coverage']['original_freshness']=='not_checked',count
        assert count['data']['coverage']['absent_sources']==1,count
        data=out['data']
        assert data['verification']['mode']=='candidate' and data['verification']['originals_read'] is False,data['verification']
        results=data['results']; assert results,data
        assert all(r['currency']=='unverified' and r['verification']=='candidate' for r in results),results
        rejected=seam.invoke('search',{'scope':scope,'query':'gearbox','method':'ranked','options':{'verification':'candidate'}})
        assert rejected['outcome']!='completed',rejected
    finally:
        k.close()


def background_publication_gate(state):
    """A background hybrid search with graph hops waits for scan finalization,
    the same publication gate local_sdk applies to synchronous searches."""
    import asyncio
    root=state/'gate'; root.mkdir()
    (root/'a.md').write_text('# Gate\n\nGate evidence.\n')
    k=Kit(state/'gate.lbdb',root,'gate',True)
    try:
        assert k.scan()['status']=='complete'
        seam=Seam(k); scope={'project':'gate'}
        args={'scope':scope,'query':'gate','method':'hybrid','options':{'methods':['ranked','structural'],'hops':1,'limit':10}}
        assert seam.background_search(args) and seam.requires_finalized_intake('search',args)
        async def run():
            async with seam.sdk_publication_gate:
                # An unfinished scan holds the gate: the job must not finish.
                first=await seam.invoke_sdk('search',args)
                assert first['outcome']=='running',first
                cursor=first['data']['pagination']['next_cursor']
                await asyncio.sleep(0.5)
                held=await seam.invoke_sdk('search',{**args,'options':{**args['options'],'cursor':cursor}})
                assert held['outcome']=='running',held
            for _ in range(200):
                done=await seam.invoke_sdk('search',{**args,'options':{**args['options'],'cursor':cursor}})
                if done['outcome']!='running': return done
                await asyncio.sleep(0.05)
            raise AssertionError('background search never finished after the gate opened')
        done=asyncio.run(run())
        assert done['outcome'] in ('completed','partial') and done['data']['results'],done
    finally:
        k.close()


def hybrid_continuation(state):
    root=state/'pages'; root.mkdir()
    for n in range(12):
        (root/f'page-{n:02d}.md').write_text(f'# Page {n}\n\nTurbine evidence number {n}.\n')
    k=Kit(state/'pages.lbdb',root,'pages',True)
    try:
        assert k.scan()['status']=='complete'
        seam=Seam(k); scope={'project':'pages'}
        # Real native candidates; instrument invocation counts, not retrieval.
        import retrieval
        from ranked_pages import RankedPages
        discovery=[]; resolved=[]
        original_search=k.search; original_resolve=k.resolve
        def counted_search(*args,**kwargs):
            discovery.append(args[1]); return original_search(*args,**kwargs)
        def counted_resolve(id):
            resolved.append(id); return original_resolve(id)
        k.search=counted_search; k.resolve=counted_resolve
        args={'scope':scope,'query':'page-00.md','method':'hybrid',
              'options':{'methods':['structural'],'candidate_limit':100,'limit':3}}
        first=seam.invoke('search',args)
        assert first['outcome'] in ('completed','partial'),first
        data=first['data']; assert data['pagination']['has_more'],data
        assert len(data['results'])==3 and len(resolved)==3,resolved
        assert discovery==['location'],discovery
        assert 'ranked' not in data['context']['method_hits']
        seen=[r['id'] for r in data['results']]
        total=data['pagination']['available_positions']
        cursor=data['pagination']['next_cursor']
        wrong=seam.invoke('search',{**args,'query':'other','options':{**args['options'],'cursor':cursor}})
        assert wrong['errors'][0]['code']=='retrieval_cursor_scope_mismatch',wrong
        wrong=seam.invoke('search',{**args,'method':'ranked','options':{**args['options'],'cursor':cursor}})
        assert wrong['errors'][0]['code']=='retrieval_cursor_scope_mismatch',wrong
        while cursor:
            nxt=seam.invoke('search',{**args,'options':{**args['options'],'limit':5,'cursor':cursor}})
            assert nxt['outcome'] in ('completed','partial'),nxt
            d=nxt['data']; assert d['pagination']['offset']==len(seen),d
            assert set(seen).isdisjoint(r['id'] for r in d['results']),d
            seen.extend(r['id'] for r in d['results'])
            assert set(i for g in d['context']['source_groups'] for i in g['ids'])=={r['id'] for r in d['results']},d
            cursor=d['pagination']['next_cursor']
        assert len(seen)==total==len(resolved) and len(discovery)==1,(seen,resolved,discovery)
        # Candidate-only continuation must never acquire originals.
        resolved.clear()
        cand={**args,'options':{**args['options'],'verification':'candidate'}}
        a=seam.invoke('search',cand); assert a['data']['pagination']['has_more'],a
        c=a['data']['pagination']['next_cursor']
        b=seam.invoke('search',{**cand,'options':{**cand['options'],'cursor':c}})
        assert b['data']['results'] and not resolved,b
        assert all(r['currency']=='unverified' for r in b['data']['results']),b
        # Invalidated admission snapshot cannot silently restart or serve old candidates.
        (root/'page-00.md').write_text('# Changed\n\nChanged source.\n')
        assert k.scan()['status']=='complete'
        changed=seam.invoke('search',{**cand,'options':{**cand['options'],'cursor':c}})
        assert changed['errors'][0]['code']=='retrieval_snapshot_changed',changed
    finally:
        k.close()


def background_routing():
    bg=Seam.background_search
    assert bg({'method':'ranked'})
    assert bg({'method':'hybrid'})  # use existing bounded job/poll path, without compulsory ranked
    assert bg({'method':'hybrid','options':{'methods':['ranked','exact']}})
    assert bg({'method':'hybrid','options':{'methods':['exact','ngram_vector']}})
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
            hybrid_continuation(state)
            candidate_verification(state)
            background_publication_gate(state)
            blocked_source(state)
            fusion_and_positions(state)
            idle_domain_holds(state)
            routing(state)
        finally:
            for k,v in save.items():
                if v is None: os.environ.pop(k,None)
                else: os.environ[k]=v
    print('operational recovery: ok')


if __name__=='__main__':
    main()
