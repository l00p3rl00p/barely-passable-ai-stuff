"""Where the three rc4 changes meet. Real databases, extractor, model and owner seam.

1. Searches complete while the owner's Refresh is auditing and repairing.
2. A rebuild source that fails with any error backs off; the next one admits.
3. Profile re-derivation progresses while Touch 1 still has a queue.
"""
import asyncio, os, sys, tempfile, time
from pathlib import Path
sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from jitk_ladybug import Kit
from mcp_seam import Seam
import deterministic_enrichment
from deterministic_enrichment import Worker
PROFILE_TURN=getattr(deterministic_enrichment,"PROFILE_TURN",4)
from rebuild_recovery import begin, step, status
from proximity_candidates import profile_coverage


def document(name,sections):
    return ''.join(f'## {name} section {i}\n\nThe {name} service keeps ledger {i} for harbor traffic.\n\n' for i in range(sections))


def fresh(directory,authority,files):
    home=Path(directory).resolve(); root=home/'sources'; root.mkdir()
    for name,sections in files.items(): (root/name).write_text(document(name[:-3],sections))
    os.environ.update(JITK_HOME=str(home),JITK_DB=str(home/'t.lbdb'))
    return root, Kit(home/'t.lbdb',root,authority,True)


def drain(k,worker=None):
    worker=worker or Worker()
    while worker.step(k)['state']=='working': pass


def reads_continue_during_refresh():
    with tempfile.TemporaryDirectory() as d:
        _,k=fresh(d,'refresh',{f'doc{n}.md':150 for n in range(6)})
        try:
            assert k.scan()['status']=='complete'; drain(k)
            # A real repairable fault, so Refresh also takes its write phase.
            lost=k.q('MATCH (n:JItem) WHERE n.active=true AND n.vec IS NOT NULL RETURN n.id LIMIT 1')[0][0]
            k.q('MATCH (n:JItem {id:$id}) SET n.vec=NULL',id=lost)
            seam=Seam(k)
            search={'scope':seam.project(),'query':'harbor ledger','method':'lexical','options':{'limit':5}}
            async def run():
                refresh=asyncio.create_task(seam.local_sdk('maintain',{'scope':seam.project(),'apply':True}))
                await asyncio.sleep(.3)
                waits=[]
                while not refresh.done():
                    start=time.monotonic()
                    result=await seam.local_sdk('search',search)
                    assert result['outcome'] in ('completed','partial'),result
                    if not refresh.done(): waits.append(time.monotonic()-start)
                    await asyncio.sleep(.05)
                return await refresh,waits
            started=time.monotonic(); result,waits=asyncio.run(run()); took=time.monotonic()-started
            assert result['data']['verification']['valid'],result
            assert result['data']['repairs'],'the injected fault must be repaired'
            assert len(waits)>=3,('searches must complete while Refresh runs',len(waits),took)
            assert max(waits)<took/2,(max(waits),took)
            print(f'PASS {len(waits)} searches completed during a {took:.1f}s Refresh (slowest {max(waits):.2f}s)')
        finally: k.close()


def failing_source_does_not_stall_rebuild():
    # A real native failure that is not a source-access error: this document
    # cannot be admitted within a 64 MB buffer pool, the small ones can.
    previous=os.environ.get('JITK_LADYBUG_BUFFER_MB')
    os.environ['JITK_LADYBUG_BUFFER_MB']='64'
    try:
        with tempfile.TemporaryDirectory() as d:
            _,k=fresh(d,'stall',{'a.md':3,'big.md':4000,'good.md':4})
            try:
                begin(k,[{'key':key,'locator':key,'mode':'ingest','kind':'file'} for key in ('a.md','big.md','good.md')])
                assert step(k)['source_key']=='a.md'
                assert step(k)['source_key']=='big.md'
                assert step(k)['source_key']=='good.md','the failed source must back off'
                state=status(k)
                assert set(state['blocked'])=={'big.md'} and state['admitted']==2,state
                print('PASS a native failure backs its source off ('+state['blocked']['big.md']['code']+'); the next one is admitted')
            finally: k.close()
    finally:
        if previous is None: del os.environ['JITK_LADYBUG_BUFFER_MB']
        else: os.environ['JITK_LADYBUG_BUFFER_MB']=previous


def interrupted_rebuild_still_gets_links():
    with tempfile.TemporaryDirectory() as d:
        root,k=fresh(d,'links',{'target.md':2})
        try:
            (root/'from.md').write_text('# From\n\nSee [the target](target.md).\n')
            begin(k,[{'key':key,'locator':key,'mode':'ingest','kind':'file'} for key in ('from.md','target.md')])
            # The owner died after admission committed and before finalization.
            k.scan_batch([root/'from.md',root/'target.md'])
            links="MATCH (a:JItem)-[e:JEdge]->(b:JItem) WHERE e.predicate='links_to' RETURN count(e)"
            assert k.q(links)==[[0]] and status(k)['state']=='finalizing',(k.q(links),status(k))
            step(k)
            assert k.q(links)==[[1]] and status(k)['state']=='complete',(k.q(links),status(k))
            print('PASS an interrupted source gets its cross-source link before the rebuild completes')
        finally: k.close()


def profiles_progress_beside_touch1():
    with tempfile.TemporaryDirectory() as d:
        root,k=fresh(d,'profiles',{'old.md':40})
        try:
            assert k.scan()['status']=='complete'; drain(k)
            # Exactly the previous release's binding.
            k.q('MATCH (n:JItem) WHERE n.candidateInput IS NOT NULL SET n.candidateInput=n.logicalHash')
            previous=profile_coverage(k,'ngram_vector')['stale_input_version']
            assert previous>0
            (root/'new.md').write_text(document('new',1500))
            assert k.scan('new.md')['status'] in ('complete','admitted')
            queued="MATCH (n:JItem) WHERE n.active=true AND n.sourceKey='new.md' AND n.touch=0 AND n.deterministicAssessment IS NULL RETURN count(n)"
            before=k.q(queued)[0][0]
            worker=Worker()
            for _ in range(PROFILE_TURN): worker.step(k)
            assert k.q(queued)[0][0]>0,'fixture must still have a Touch 1 queue'
            assert k.q(queued)[0][0]<before,'Touch 1 must keep progressing'
            left=profile_coverage(k,'ngram_vector')['stale_input_version']
            assert left<previous,('profiles must progress beside Touch 1',left,previous)
            print(f'PASS profile re-derivation ({previous} -> {left}) ran while Touch 1 still had work')
        finally: k.close()


if __name__=='__main__':
    # Optional argument runs one check by function name.
    for check in (reads_continue_during_refresh,failing_source_does_not_stall_rebuild,
                  interrupted_rebuild_still_gets_links,profiles_progress_beside_touch1):
        if sys.argv[1:] in ([],[check.__name__]): check()
