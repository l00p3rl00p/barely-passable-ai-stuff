"""Routed (cross-domain) background search continuation on real native databases.

A routed request names a managed workspace domain in scope.project that is not
the anchor/bound database. Everything here is real: native Ladybug files in a
fresh temp directory, the real scan through the native extractor, the real
Workspace and Seam.invoke_sdk entry. No retrieval result, timing or job is
mocked; the fixture is simply large enough that a ranked-containing hybrid
search outlasts search_sdk's first 1.0 s wait.

Checks:
  (a) hybrid+ranked on a routed domain acknowledges `running`; identical polls
      with options.cursor reuse the one job (same entry, task, operation id)
      and the final envelope is the job's own output.
  (b) page 2 after the job is ready. Completed hybrid carries no pagination
      by design (recorded as a FINDING). The routed ranked page cursor is then
      followed to show which path serves page 2.
  (c) a different query with the same cursor returns
      retrieval_cursor_scope_mismatch (job cursor and ranked page cursor).
  (d) an evicted routed job handle: what the fallthrough returns.

Run: python tests/test_routed_hybrid_continuation.py
Needs JITK_LADYBUG_EXTRACTOR (defaults to the locally built adapter).
Exit status is nonzero if any check FAILs.
"""
import asyncio
import os
import sys
import tempfile
import time
from pathlib import Path
from unittest.mock import patch

HERE=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(HERE))

from jitk_ladybug import Kit
from mcp_seam import Seam
from workspace import Workspace

EXTRACTOR=os.environ.get('JITK_LADYBUG_EXTRACTOR') or str(Path.home()/'jitk/jit-ladybug/adapter/target/release/jitk-ladybug-native-adapter')
# Fixture size measured to keep a ranked-containing hybrid search well past
# the 1.0 s acknowledgement (about 6 s on the development machine).
FILES,PARAGRAPHS,REPEAT=200,20,120

failures=[]
def check(name,ok,detail=''):
    # Soft check: print and continue so one run reports every outcome.
    print(('PASS ' if ok else 'FAIL ')+name+(f' :: {detail}' if detail else ''),flush=True)
    if not ok: failures.append(name)
    return ok
def finding(name,detail):
    print('FINDING '+name+' :: '+detail,flush=True)


def native(state,name,files):
    path=state/'databases'/name/(name+'.lbdb'); path.parent.mkdir(parents=True)
    root=path.parent/'sources'; root.mkdir()
    for key,text in files.items(): (root/key).write_text(text)
    k=Kit(path,root,name,admin=True)
    try:
        result=k.scan()
        assert result['status']=='complete',result
    finally: k.close()
    return path


def corpus():
    return {f'doc{i:04d}.md':f'# Turbine {i}\n\n'+''.join(
        f'Turbine blade inspection note {i}-{j} with recorded torque value. '*REPEAT+'\n\n'
        for j in range(PARAGRAPHS)) for i in range(FILES)}


def with_cursor(request,cursor):
    return {**request,'options':{**request['options'],'cursor':cursor}}


async def hybrid_continuation(seam):
    """(a) and (c) on the routed hybrid job."""
    request={'scope':{'project':'routed'},'query':'turbine torque','method':'hybrid',
             'options':{'methods':['ranked','structural'],'limit':10}}
    check('background_search selects hybrid+ranked',Seam.background_search(request))
    started=time.monotonic()
    first=await seam.invoke_sdk('search',request)
    elapsed=round(time.monotonic()-started,2)
    oid=first.get('operation_id')
    print(f'first response outcome={first["outcome"]} elapsed={elapsed}s operation_id={oid} database={first["data"].get("database")}',flush=True)
    if not check('(a) routed hybrid reaches running for real',first['outcome']=='running',
                 f'outcome={first["outcome"]} after {elapsed}s'+('' if first['outcome']=='running' else '; fixture too fast to exercise continuation')):
        return None
    cursor=first['data']['pagination']['next_cursor']
    check('(a) running cursor is the operation id',cursor==oid,f'cursor={cursor}')
    check('(a) running envelope names the routed database',first['data'].get('database')=='routed.lbdb',first['data'].get('database'))
    job=seam.search_jobs.get(oid); task=job and job['task']
    check('(a) exactly one search job after first call',len(seam.search_jobs)==1 and job is not None,list(seam.search_jobs))

    # (c) while running: a different query with the live job cursor.
    wrong=await seam.invoke_sdk('search',with_cursor({**request,'query':'different words'},cursor))
    code=(wrong.get('errors') or [{}])[0].get('code')
    check('(c) mismatched poll while running -> retrieval_cursor_scope_mismatch',code=='retrieval_cursor_scope_mismatch',f'outcome={wrong["outcome"]} code={code}')
    check('(c) mismatch while running did not start or replace a job',
          len(seam.search_jobs)==1 and seam.search_jobs.get(oid,{}).get('task') is task,list(seam.search_jobs))

    polls=0; result=first
    while result['outcome']=='running':
        await asyncio.sleep(.25)
        result=await seam.invoke_sdk('search',with_cursor(request,cursor)); polls+=1
        same=len(seam.search_jobs)==1 and seam.search_jobs.get(oid,{}).get('task') is task and result.get('operation_id')==oid
        if not same:
            check(f'(a) poll {polls} reuses the same job/task/operation id',False,
                  f'jobs={list(seam.search_jobs)} operation_id={result.get("operation_id")}')
            break
        if time.monotonic()-started>300:
            check('(a) job finishes within 300 s',False,f'still running after {polls} polls'); break
    total=round(time.monotonic()-started,2)
    print(f'final outcome={result["outcome"]} polls={polls} total={total}s operation_id={result.get("operation_id")} results={len(result["data"].get("results",[]))} errors={result["errors"]}',flush=True)
    check('(a) every poll reused one job, one task, one operation id',
          len(seam.search_jobs)==1 and seam.search_jobs[oid]['task'] is task and result.get('operation_id')==oid,f'polls={polls}')
    check('(a) final outcome completed/partial with results',result['outcome'] in ('completed','partial') and bool(result['data'].get('results')),result['outcome'])
    check('(a) task done and final envelope equals the job response',task.done() and result==seam.search_job_response(job))
    check("(a) final data is the job's own object (not recomputed)",result['data'] is task.result()['data'])
    check('(a) final envelope names the routed database',result['data'].get('database')=='routed.lbdb',result['data'].get('database'))

    # (b) hybrid page 2: is there a continuation cursor at all?
    pagination=result['data'].get('pagination')
    if pagination and pagination.get('next_cursor'):
        finding('(b) hybrid completed envelope has next_cursor',str(pagination))
    else:
        finding('(b) hybrid has no page 2',f'completed hybrid data.pagination={pagination!r}; '
                'retrieval.search(hybrid) calls ranked() directly (no RankedPages snapshot) and '
                "Seam._invoke rejects a cursor for non-ranked methods, so only the job id cursor exists")
    again=await seam.invoke_sdk('search',with_cursor(request,cursor))
    check('(b) re-poll of the finished job returns the same stored envelope',again==result and again['data'] is result['data'])

    # (c) after completion: the job is still matched by its request.
    wrong=await seam.invoke_sdk('search',with_cursor({**request,'query':'different words'},cursor))
    code=(wrong.get('errors') or [{}])[0].get('code')
    check('(c) mismatched poll after completion -> retrieval_cursor_scope_mismatch',code=='retrieval_cursor_scope_mismatch',f'outcome={wrong["outcome"]} code={code}')
    check('(c) job table unchanged after mismatches',len(seam.search_jobs)==1 and seam.search_jobs[oid]['task'] is task,list(seam.search_jobs))
    return request,oid


async def ranked_page_two(seam,ws,dispatches):
    """(b) the real page-2 path on the routed domain: a ranked page cursor."""
    request={'scope':{'project':'routed'},'query':'turbine torque','method':'ranked','options':{'limit':5}}
    started=time.monotonic()
    page=await seam.invoke_sdk('search',request)
    oid=page.get('operation_id')
    while page['outcome']=='running':
        await asyncio.sleep(.25)
        page=await seam.invoke_sdk('search',with_cursor(request,page['data']['pagination']['next_cursor']))
    print(f'ranked page 1 outcome={page["outcome"]} total={round(time.monotonic()-started,2)}s operation_id={oid} '
          f'rows={len(page["data"].get("results",[]))} pagination={ {k:page["data"].get("pagination",{}).get(k) for k in ("state","offset","has_more","next_cursor","available_positions")} }',flush=True)
    if not check('(b) routed ranked page 1 completed with a next_cursor',page['outcome'] in ('completed','partial') and bool(page['data'].get('pagination',{}).get('next_cursor')),
                 f'outcome={page["outcome"]} errors={page["errors"]}'):
        return
    p1=page['data']; cursor=p1['pagination']['next_cursor']
    in_jobs=cursor in seam.search_jobs
    check('(b) page cursor is a RankedPages cursor, not a search job id',not in_jobs,f'cursor={cursor}')
    snapshots=set(seam.ranked_pages.snapshots); jobs=dict(seam.search_jobs); before=len(dispatches)
    page2=await seam.invoke_sdk('search',with_cursor(request,cursor))
    p2=page2['data']; pg=p2.get('pagination') or {}
    print(f'ranked page 2 outcome={page2["outcome"]} errors={page2["errors"]} operation_id={page2.get("operation_id")} '
          f'database={p2.get("database")} workspace.invoke dispatches={len(dispatches)-before} '
          f'pagination={ {k:pg.get(k) for k in ("state","offset","has_more","snapshot_verified_at")} } '
          f'continuation_seconds={(p2.get("timings") or {}).get("continuation_seconds")}',flush=True)
    check('(b) page 2 completed',page2['outcome'] in ('completed','partial'),f'outcome={page2["outcome"]} errors={page2["errors"]}')
    check('(b) page 2 did not create a search job',dict(seam.search_jobs)==jobs,list(seam.search_jobs))
    check('(b) page 2 dispatched once to the routed owner via workspace.invoke (fresh idle Kit)',len(dispatches)-before==1,dispatches[before:])
    check('(b) page 2 served from the original snapshot (no new snapshot)',set(seam.ranked_pages.snapshots)==snapshots,
          f'before={sorted(snapshots)} after={sorted(seam.ranked_pages.snapshots)}')
    check('(b) page 2 offset continues page 1',pg.get('offset')==len(p1['results']),f'offset={pg.get("offset")} page1_rows={len(p1["results"])}')
    check('(b) page 2 snapshot time equals page 1',pg.get('snapshot_verified_at')==p1['pagination']['snapshot_verified_at'])
    check('(b) page 2 is a continuation (timings.continuation_seconds)','continuation_seconds' in (p2.get('timings') or {}))
    ids1={r['id'] for r in p1['results']}; ids2=[r['id'] for r in p2.get('results',[])]
    check('(b) page 2 rows are new rows',bool(ids2) and not ids1.intersection(ids2),f'page2_rows={len(ids2)}')
    check('(b) page 2 envelope names the routed database',p2.get('database')=='routed.lbdb',p2.get('database'))
    # (c) through the routed fallthrough: a ranked page cursor misses the job
    # table, so the routed owner's RankedPages must reject it.
    wrong=await seam.invoke_sdk('search',with_cursor({**request,'query':'different words'},cursor))
    code=(wrong.get('errors') or [{}])[0].get('code')
    check('(c) mismatched query with routed ranked page cursor -> retrieval_cursor_scope_mismatch',code=='retrieval_cursor_scope_mismatch',f'outcome={wrong["outcome"]} code={code}')


async def evicted_handle(seam,hybrid_request,hybrid_oid,dispatches):
    """(d) capacity-evict the finished routed hybrid job, then poll its id."""
    anchor=seam.project()
    for n in range(4):
        r=await seam.invoke_sdk('search',{'scope':anchor,'query':f'anchor evidence {n}','method':'ranked','options':{'limit':5}})
        while r['outcome']=='running':
            await asyncio.sleep(.1)
            r=await seam.invoke_sdk('search',{'scope':anchor,'query':f'anchor evidence {n}','method':'ranked','options':{'limit':5,'cursor':r['data']['pagination']['next_cursor']}})
    if not check('(d) routed hybrid job evicted at capacity',hybrid_oid not in seam.search_jobs,list(seam.search_jobs)):
        return
    before=len(dispatches); jobs=set(seam.search_jobs)
    late=await seam.invoke_sdk('search',with_cursor(hybrid_request,hybrid_oid))
    print(f'evicted handle poll outcome={late["outcome"]} errors={late["errors"]} database={late["data"].get("database")} '
          f'workspace.invoke dispatches={len(dispatches)-before} new_jobs={sorted(set(seam.search_jobs)-jobs)}',flush=True)
    check('(d) evicted handle did not start another search job',set(seam.search_jobs)==jobs)
    check('(d) evicted handle did not return completed results',late['outcome'] not in ('completed','partial'),late['outcome'])
    code=(late.get('errors') or [{}])[0].get('code')
    # An expired/evicted job handle is reported as expired, never re-run.
    check('(d) evicted handle reports retrieval_cursor_expired',code=='retrieval_cursor_expired',f'outcome={late["outcome"]} code={code} dispatched_to_routed_owner={len(dispatches)-before}')


async def run(state):
    native(state,'anchor',{'a.md':'# Anchor\n\nAnchor evidence for the bound database.\n'})
    t=time.monotonic(); native(state,'routed',corpus())
    print(f'fixture: {FILES} files x {PARAGRAPHS} paragraphs scanned in {round(time.monotonic()-t,1)}s',flush=True)
    k=Kit(state/'databases/anchor/anchor.lbdb',None,None,allow_create=False)
    seam=None
    try:
        ws=Workspace(k)
        # Pass-through counter only: the real Workspace.invoke runs and its
        # result is returned unchanged; this records routed dispatches.
        dispatches=[]; real_invoke=ws.invoke
        def counted(path,op,args,local):
            dispatches.append((Path(path).name,op,(args.get('options') or {}).get('cursor')))
            return real_invoke(path,op,args,local)
        ws.invoke=counted
        seam=Seam(k,workspace=ws,workspace_local=True)
        check('routed scope selects the managed domain',seam.routed_scope('search',{'scope':{'project':'routed'},'query':'x','method':'hybrid'})=={'project':'routed'})
        hybrid=await hybrid_continuation(seam)
        await ranked_page_two(seam,ws,dispatches)
        if hybrid: await evicted_handle(seam,*hybrid,dispatches)
    finally:
        if seam is not None: await seam.wait_status_jobs()
        k.close()


def main():
    with tempfile.TemporaryDirectory() as d:
        state=Path(os.path.realpath(d))
        with patch.dict(os.environ,{'JITK_HOME':str(state),'HOME':str(state),'JITK_LADYBUG_EXTRACTOR':EXTRACTOR}):
            if not check('native extractor available',Path(EXTRACTOR).is_file(),EXTRACTOR):
                sys.exit(1)
            asyncio.run(run(state))
    print(f'routed hybrid continuation: {"FAILED "+", ".join(failures) if failures else "ok"}',flush=True)
    sys.exit(1 if failures else 0)


if __name__=='__main__':
    main()
