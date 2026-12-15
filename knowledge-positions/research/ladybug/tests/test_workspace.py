"""Independent native databases and real native owner forwarding.

The host service-manager discovery adapter is supplied an actual foreground
owner endpoint for portability (the test host has no live user manager). The
native DB, ownership guard, MCP SDK, HTTP bearer and binding are real.
"""
import os
import socket
import subprocess
import sys
import tempfile
import time
from pathlib import Path

HERE=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(HERE))

from jitk_ladybug import Kit
from mcp_seam import Seam
from managed_service import Service
from shared_service import check_shared
from workspace import Workspace, WorkspaceError


def reject(fn,code):
    try: fn()
    except WorkspaceError as e: assert e.code==code,(e.code,e)
    else: raise AssertionError(f'Expected rejection: {code}')


def path_for(state,name):
    return state/'databases'/name/(name+'.lbdb')


def native(state,name,project):
    path=path_for(state,name); path.parent.mkdir(parents=True)
    root=path.parent/'sources'; root.mkdir()
    (root/'evidence.txt').write_text(f'Authoritative evidence for {project}.')
    with_owner=Kit(path,root,project,admin=True)
    try:
        # Actual universal extractor is optional for metadata-only ownership tests.
        if os.environ.get('JITK_LADYBUG_EXTRACTOR'):
            result=with_owner.scan(); assert result['status']=='complete',result
    finally:
        with_owner.close()
    return path


def local(kit,op,args):
    return Seam(kit).invoke(op,args)


def main():
    with tempfile.TemporaryDirectory() as d:
        state=Path(d); save=os.environ.get('JITK_HOME'); save_home=os.environ.get('HOME')
        os.environ['JITK_HOME']=d; os.environ['HOME']=d
        service_process=None
        anchor=native(state,'anchor','Anchor-Authority')
        second=native(state,'other','Other-Authority')
        k=Kit(anchor,None,None,allow_create=False)
        try:
            ws=Workspace(k)
            rows=ws.inventory()
            assert {r['project'] for r in rows}=={'Anchor-Authority','Other-Authority'}
            assert all(set(r)<= {'name','database','project','binding','owner','available','error'} for r in rows)
            assert ws.resolve('other')==second and ws.path_for_project('Other-Authority')==second
            assert ws.path_for_project('Anchor-Authority')==anchor
            reject(lambda:ws.path_for_project('other'),'invalid_scope')
            reject(lambda:ws.create('Other-Authority'),'name_in_use')
            reject(lambda:ws.resolve('../outside'),'invalid_input')
            reject(lambda:ws.resolve('/tmp/other.lbdb'),'invalid_input')
            reject(lambda:ws.resolve('missing'),'invalid_scope')
            assert not path_for(state,'missing').exists()
            created=ws.create('new-domain')
            assert created['created'] and created['project']=='new-domain' and created['database']=='new-domain.lbdb'
            # Same name blocked and reported, never re-created or reopened.
            reject(lambda:ws.create('new-domain'),'name_in_use')
            assert not Path(str(path_for(state,'new-domain'))+'.mcp-token').exists()
            scope={'project':'Other-Authority'}
            receipt=ws.invoke(second,'list_sources',{'scope':scope},local)
            assert receipt['data']['database']=='other.lbdb'
            if os.environ.get('JITK_LADYBUG_EXTRACTOR'):
                assert receipt['data']['sources']
                other=ws.invoke(second,'search',{'scope':scope,'query':'Other-Authority','method':'ranked'},local)
                assert other['outcome']=='completed' and other['data']['results']
                a=ws.invoke(anchor,'search',{'scope':{'project':'Anchor-Authority'},'query':'Anchor-Authority','method':'ranked'},local)
                assert a['data']['results']
                foreign=ws.invoke(second,'get',{'scope':scope,'id':a['data']['results'][0]['id']},local)
                assert foreign['outcome']=='failed'
            rejected=[]
            reject(lambda:ws.invoke(second,'list_sources',{'scope':{'project':'Anchor-Authority'}},local),'invalid_scope')
            busy=Kit(second,None,None,allow_create=False)
            try: reject(lambda:ws.invoke(second,'list_sources',{'scope':scope},local),'database_busy')
            finally: busy.close()
            seam=Seam(k,workspace=ws,workspace_local=True)
            if os.environ.get('JITK_LADYBUG_EXTRACTOR'):
                import asyncio
                selection=ws.path_for_project; selections=[]
                def counted(project):
                    selections.append(project)
                    return selection(project)
                ws.path_for_project=counted
                async def ranked_once():
                    request={'scope':scope,'query':'Other-Authority','method':'ranked','options':{'limit':5}}
                    result=await seam.invoke_sdk('search',request)
                    while result['outcome']=='running':
                        await asyncio.sleep(.05)
                        result=await seam.invoke_sdk('search',{**request,'options':{'limit':5,'cursor':result['data']['pagination']['next_cursor']}})
                    return result
                try:
                    routed=asyncio.run(ranked_once())
                    assert routed['outcome'] in ('completed','partial') and routed['data']['results'],routed
                    assert routed['data']['database']=='other.lbdb'
                    assert selections==['Other-Authority'],selections
                finally: ws.path_for_project=selection
                print('PASS cross-domain ranked search selects the real project once and dispatches to the verified owner')
            unknown=seam.invoke('list_sources',{'scope':{'project':'missing'}})
            assert unknown['outcome']=='failed' and unknown['data']['database_binding'] is None and unknown['data']['database'] is None
            # Reproduce an ownership race after valid resolution, before
            # dispatch. The selected binding remains exact on denial.
            from shared_service import database_binding
            selection=ws.path_for_project; acquired=[]
            def race(project):
                path=selection(project)
                acquired.append(Kit(path,None,None,allow_create=False))
                return path
            ws.path_for_project=race
            try:
                denied=seam.invoke('list_sources',{'scope':scope})
                assert denied['outcome']=='blocked' and denied['errors'][0]['code']=='database_busy',denied
                assert denied['data']['database']=='other.lbdb' and denied['data']['database_binding']==database_binding(second)
            finally:
                ws.path_for_project=selection
                for owner in acquired: owner.close()
            if os.environ.get('JITK_LADYBUG_EXTRACTOR'):
                # Scope-specific workspace operational receipts are not
                # discoverable to the legacy non-workspace consumer or token.
                from mcp_seam import _remote_source_authorized
                aargs={'scope':{'project':'Anchor-Authority'},'sources':['evidence.txt'],'request_id':'workspace-scan-test'}
                scanned=seam.invoke('scan',aargs)
                assert scanned['outcome'] in ('completed','no_op'),scanned
                status={'scope':aargs['scope'],'operation_id':aargs['request_id']}
                assert seam.invoke('status',status)['outcome']=='completed'
                legacy=Seam(k,remote_source_enabled=True)
                assert legacy.invoke('status',status)['outcome']=='failed'
                grant=_remote_source_authorized.set(True)
                try: assert legacy.invoke('status',status)['outcome']=='failed'
                finally: _remote_source_authorized.reset(grant)
            print('PASS native independent creation, exact authority, no per-domain client token creation, isolation, direct-owner lock and receipt scope',flush=True)

            # Real fixture: a second native HTTP owner in this test process
            # environment. Its configured port is obtained through existing
            # Service API; user-manager loaded() is unavailable in this host.
            with socket.socket() as sock:
                sock.bind(('127.0.0.1',0)); port=sock.getsockname()[1]
            env=dict(os.environ,JITK_DB=str(second),PYTHONPATH=str(HERE))
            # Test a genuine HTTP native owner reporting a different release,
            # while retaining its actual framework, record contract and binding.
            script=("from mcp_seam import Seam; original=Seam.identity; "
                    "Seam.identity=lambda self: {**original(self), 'implementation_version':'0.7.999'}; "
                    "from entrypoint import main; main()")
            service_process=subprocess.Popen([sys.executable,'-c',script,'shared-service',str(port)],env=env)
            try:
                for _ in range(100):
                    try: assert check_shared(second,port,require_exact_release=False)=="0.7.999"; break
                    except (ValueError,OSError):
                        assert service_process.poll() is None
                        time.sleep(.1)
                else: raise AssertionError('Secondary native owner unavailable')
                try: check_shared(second,port)
                except ValueError: pass
                else: raise AssertionError('install release readiness accepted a different release')
                service=Service(state,second)
                service.path.parent.mkdir(parents=True)
                if service.mac:
                    import plistlib
                    service.path.write_bytes(plistlib.dumps({'Label':service.label,'ProgramArguments':['jitk-ladybug','shared-service',str(port)],'EnvironmentVariables':{'JITK_HOME':d,'JITK_DB':str(second)}}))
                else:
                    service.path.write_text(f'[Service]\nExecStart=jitk-ladybug shared-service {port}\n')
                original=ws.active_service
                ws.active_service=lambda p: service if p==second else original(p)
                def no_second_owner(*_): raise AssertionError('Owner forwarding must not open another Kit')
                got=ws.invoke(second,'list_sources',{'scope':scope},no_second_owner)
                assert got['outcome']=='completed' and got['data']==receipt['data'],(got,receipt)
                # A shared-owned existing name is blocked like any other name.
                reject(lambda:ws.create('other'),'name_in_use')
                # Daily owner already refreshes shared target; this iteration
                # must touch only new idle domain, not anchor or child owner.
                outcomes=list(ws.refresh_idle(local))
                assert len(outcomes)==1 and outcomes[0]['data']['database']=='new-domain.lbdb'
                assert outcomes[0]['outcome']=='completed'
                # Existing service's wrong port/identity must never trigger
                # retry through a temporary owner.
                with socket.socket() as sock:
                    sock.bind(('127.0.0.1',0)); wrong=sock.getsockname()[1]
                    if service.mac:
                        dat=plistlib.loads(service.path.read_bytes()); dat['ProgramArguments'][-1]=str(wrong)
                        service.path.write_bytes(plistlib.dumps(dat))
                    else: service.path.write_text(f'[Service]\nExecStart=jitk-ladybug shared-service {wrong}\n')
                    reject(lambda:ws.invoke(second,'list_sources',{'scope':scope},no_second_owner),'database_unavailable')
                print('PASS real active HTTP owner forwarding exact binding, same-name active create blocked, wrong endpoint denial, idle-only Refresh',flush=True)
            finally:
                service_process.terminate(); service_process.wait(timeout=15); service_process=None
                service.path.unlink(missing_ok=True)
                ws.active_service=original

            third=native(state,'other-two','Other-Authority')
            reject(lambda:ws.path_for_project('Other-Authority'),'invalid_scope')
            duplicates=[r for r in ws.inventory() if r['project']=='Other-Authority']
            assert len(duplicates)==2 and all(not r['available'] and r['error']=='ambiguous_project' for r in duplicates)
            reject(lambda:ws.create('other-two'),'name_in_use')
            # The fail-closed fallback case: a locked intended named target
            # cannot redirect a request to an accessible duplicate alias.
            intended=native(state,'writing','writing')
            alias=native(state,'writing-alias','writing')
            unavailable=Kit(intended,None,None,allow_create=False)
            try:
                reject(lambda:ws.path_for_project('writing'),'invalid_scope')
                a=next(r for r in ws.inventory() if r['name']=='writing-alias')
                assert not a['available'] and a['error']=='unverified_project_resolution'
            finally: unavailable.close()
            native(state,'conflict','Different-Authority')
            native(state,'conflict-alias','conflict')
            reject(lambda:ws.path_for_project('conflict'),'invalid_scope')
            conflict=next(r for r in ws.inventory() if r['name']=='conflict-alias')
            assert not conflict['available'] and conflict['error']=='conflicting_project_name'
            (state/'other.lbdb').write_bytes(b'duplicate')
            reject(lambda:ws.resolve('other'),'invalid_scope')
            (state/'other.lbdb').unlink()
            (state/'escape.lbdb').symlink_to(second)
            reject(lambda:ws.resolve('escape'),'invalid_scope')
            link=state/'databases'/'alias'; link.symlink_to(third.parent,target_is_directory=True)
            reject(lambda:ws.resolve('alias'),'invalid_scope')
            print('PASS duplicate project/name and symlink escape rejected',flush=True)
        finally:
            if service_process is not None: service_process.terminate(); service_process.wait(timeout=15)
            k.close()
            if save is None: os.environ.pop('JITK_HOME',None)
            else: os.environ['JITK_HOME']=save
            if save_home is None: os.environ.pop('HOME',None)
            else: os.environ['HOME']=save_home


def reciprocal_owners():
    """Two actual simultaneous SDK/HTTP owners must answer each other."""
    import concurrent.futures
    import threading
    import plistlib
    import httpx2 as httpx
    from shared_service import database_binding, token_for

    with tempfile.TemporaryDirectory() as d:
        state=Path(d); processes=[]; ports={}; paths={}
        setup_env=dict(os.environ,JITK_HOME=d,HOME=d,JITK_MCP_WORKSPACE='1',PYTHONPATH=str(HERE))
        # Real native files and scope, real managed definitions and foreground
        # HTTP servers. Only host user-manager loaded() lacks a portable daemon.
        try:
            for project in ('alpha','beta'):
                paths[project]=native(state,project,project)
                with socket.socket() as sock:
                    sock.bind(('127.0.0.1',0)); ports[project]=sock.getsockname()[1]
            for project,path in paths.items():
                env=dict(setup_env,JITK_DB=str(path))
                # Keep launchd/systemd definition generation aligned with
                # Service's existing database-bound filename.
                home=Path(d)
                label='jitk-ladybug-'+database_binding(path)[:24]
                port=ports[project]
                if sys.platform=='darwin':
                    conf=home/'Library/LaunchAgents'/('org.jitk.'+label+'.plist')
                    conf.parent.mkdir(parents=True,exist_ok=True)
                    conf.write_bytes(plistlib.dumps({'Label':'org.jitk.'+label,
                        'EnvironmentVariables':{'JITK_HOME':d,'JITK_DB':str(path)},
                        'ProgramArguments':['jitk-ladybug','shared-service',str(port)]}))
                else:
                    conf=home/'.config/systemd/user'/(label+'.service')
                    conf.parent.mkdir(parents=True,exist_ok=True)
                    conf.write_text(f'[Service]\nExecStart=jitk-ladybug shared-service {port}\n')
                script=('from managed_service import Service; '
                        'Service.loaded=lambda self:self.path.is_file(); '
                        'from entrypoint import main; main()')
                proc=subprocess.Popen([sys.executable,'-c',script,'shared-service',str(port)],env=env)
                processes.append(proc)
                for _ in range(100):
                    try: check_shared(path,port); break
                    except (ValueError,OSError):
                        assert proc.poll() is None
                        time.sleep(.1)
                else: raise AssertionError('Native owner unavailable: '+project)
            def request(project,op,args,gate):
                path=paths[project]
                headers={'Authorization':'Bearer '+token_for(path),
                    'X-JITK-Database-Binding':database_binding(path),
                    'Accept':'application/json, text/event-stream'}
                with httpx.Client(trust_env=False,timeout=15) as h:
                    gate.wait(timeout=5)
                    r=h.post(f'http://127.0.0.1:{ports[project]}/mcp',headers=headers,
                        json={'jsonrpc':'2.0','id':1,'method':'tools/call',
                              'params':{'name':op+'_ladybug','arguments':args}})
                    r.raise_for_status(); data=r.json()['result']['structuredContent']
                    if op=='status':
                        deadline=time.monotonic()+12
                        while data['outcome'] in ('accepted','running') and time.monotonic()<deadline:
                            time.sleep(.1)
                            poll=h.post(f'http://127.0.0.1:{ports[project]}/mcp',headers=headers,
                                json={'jsonrpc':'2.0','id':2,'method':'tools/call','params':{'name':'status_ladybug','arguments':{'scope':args['scope'],'operation_id':data['operation_id']}}})
                            poll.raise_for_status(); data=poll.json()['result']['structuredContent']
                    assert data['outcome']=='completed',data
                    return data['data']
            def pair(first,second):
                gate=threading.Barrier(2)
                with concurrent.futures.ThreadPoolExecutor(max_workers=2) as pool:
                    results=[pool.submit(request,*args,gate) for args in (first,second)]
                    return [f.result(timeout=20) for f in results]
            one,two=pair(('alpha','capabilities',{}),('beta','capabilities',{}))
            assert one['owner_project']=='alpha' and two['owner_project']=='beta'
            one,two=pair(('alpha','list_projects',{}),('beta','list_projects',{}))
            for result in (one,two):
                assert {row['project'] for row in result['projects']}=={'alpha','beta'},result
            one,two=pair(('alpha','list_sources',{'scope':{'project':'beta'}}),
                         ('beta','list_sources',{'scope':{'project':'alpha'}}))
            assert one['database_binding']==database_binding(paths['beta'])
            assert two['database_binding']==database_binding(paths['alpha'])
            if os.environ.get('JITK_LADYBUG_EXTRACTOR'): assert one['sources'] and two['sources']
            one,two=pair(('alpha','status',{'scope':{'project':'beta'}}),
                         ('beta','status',{'scope':{'project':'alpha'}}))
            assert one['database_binding']==database_binding(paths['beta']) and one['status']['state']=='ready'
            assert two['database_binding']==database_binding(paths['alpha']) and two['status']['state']=='ready'
            one,two=pair(('alpha','list_databases',{}),('beta','list_databases',{}))
            for result in (one,two):
                rows=result['receipt']['databases']
                assert {row['project'] for row in rows if row['available']}=={'alpha','beta'},rows
            one,two=pair(('alpha','create_database',{'name':'new-alpha','confirm':True}),
                         ('beta','create_database',{'name':'new-beta','confirm':True}))
            assert one['receipt']['project']=='new-alpha' and two['receipt']['project']=='new-beta'
            assert path_for(state,'new-alpha').is_file() and path_for(state,'new-beta').is_file()
            print('PASS reciprocal simultaneous real MCP owners: cross-domain sources, catalog and creation without owner deadlock',flush=True)
        finally:
            for proc in processes:
                proc.terminate()
            for proc in processes:
                proc.wait(timeout=15)


def scheduled_responsiveness():
    """Use real owner work, a controlled clock and barriers to prove responsiveness."""
    import asyncio
    import threading
    from unittest.mock import patch
    from mcp_seam import owner_maintenance
    from source_inventory import snapshot_registry

    with tempfile.TemporaryDirectory() as d:
        state=Path(d)
        anchor=native(state,'anchor','anchor')
        idle=native(state,'idle','idle')
        kit=Kit(anchor,None,None,allow_create=False)
        ws=Workspace(kit,state=state)
        seam=Seam(kit,workspace=ws,workspace_local=True)
        stages=[(name,threading.Event(),threading.Event()) for name in ('snapshot1','retain','idle','snapshot2')]
        passed=[]
        def gate(name):
            _,entered,released=next(stage for stage in stages if stage[0]==name)
            entered.set()
            if released.wait(4):
                passed.append(name)
            # The real native operation always executes; failed gate indicates
            # the owner event loop was blocked and could not respond in time.
        real_invoke=seam.invoke
        def invoke(op,args):
            if op=='maintain': gate('retain')
            return real_invoke(op,args)
        seam.invoke=invoke
        real_idle=ws.refresh_idle
        def sweep(local):
            gate('idle')
            yield from real_idle(local)
        ws.refresh_idle=sweep
        count=0
        def snapshot(*args):
            nonlocal count
            if args[0]==anchor:
                count+=1; gate(f'snapshot{count}')
            return snapshot_registry(*args)
        class EndCycle(Exception): pass
        cycles=0
        async def next_cycle(_):
            nonlocal cycles
            cycles+=1
            if cycles==2: raise EndCycle()
        async def monitor():
            for name,entered,released in stages:
                for _ in range(250):
                    if entered.is_set(): break
                    await asyncio.sleep(.02)
                else: raise AssertionError(f'Scheduled {name} did not execute')
                reply=await seam.invoke_sdk('capabilities',{})
                assert reply['outcome']=='completed',reply
                released.set()
        async def exercise():
            running=asyncio.create_task(owner_maintenance(kit,seam,sleep=next_cycle))
            try:
                await monitor()
                try: await running
                except EndCycle: pass
                assert passed==[stage[0] for stage in stages],passed
            finally:
                if not running.done():
                    running.cancel()
                    await asyncio.gather(running,return_exceptions=True)
        try:
            with patch('source_inventory.snapshot_registry',snapshot):
                asyncio.run(exercise())
            assert cycles==2 and count==2
            with ws.idle_kit(idle) as other:
                assert not other.maintain()['issues']
            print('PASS scheduled anchor Refresh/snapshot and idle Refresh leave capabilities responsive during real native work',flush=True)
        finally: kit.close()


if __name__=='__main__':
    main()
    reciprocal_owners()
    scheduled_responsiveness()
