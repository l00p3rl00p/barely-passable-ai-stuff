"""Explicit access to independent native databases in one managed installation.

The authenticated HTTP seam owns authorization. This router owns exact named
database resolution, authoritative project discovery, and the existing native
owner lock. It neither creates a new MCP service nor federates searches.
"""
import json
import logging
import os
import re
from contextlib import contextmanager
from pathlib import Path
from threading import Lock, RLock
from time import monotonic

from shared_service import database_binding, token_for, check_shared
from native_query import profile_enabled

NAME = re.compile(r'[A-Za-z0-9_-]+(?:\.lbdb)?')


def _route_log(stage,started,outcome,database=None):
    data={'stage':stage,'elapsed_ms':round((monotonic()-started)*1000),
          'outcome':outcome}
    if database is not None: data['database']=database
    # Opt-in diagnostic logging must never change native routing/lock outcomes.
    try: logging.getLogger(__name__).warning('JITK workspace profile: %s',data)
    except Exception: pass


@contextmanager
def route_phase(stage, database=None):
    """Existing opt-in owner diagnostics; no arguments, source bytes or receipt changes."""
    if not profile_enabled():
        yield
        return
    started=monotonic()
    outcome='completed'
    try:
        yield
    except BaseException:
        outcome='failed'
        raise
    finally:
        _route_log(stage,started,outcome,database)


class WorkspaceError(ValueError):
    def __init__(self, code, message, outcome='failed', operation_id=None):
        super().__init__(message)
        self.code, self.message, self.outcome, self.operation_id = code, message, outcome, operation_id


class Workspace:
    def __init__(self, anchor_kit, state=None):
        from database_management import home
        self.anchor = anchor_kit
        self.state = Path(state if state is not None else home()).resolve()
        # Serializes *background* idle work (Touch 1 idle steps and scheduled
        # idle Refresh) so at most one background idle native owner is open.
        # Foreground routing never waits on it: an unrelated domain's
        # maintenance must not delay an explicit request for another domain.
        self.idle_lock=RLock()
        # One in-process opener per idle database file; a different database
        # is never serialized behind it.
        self._path_locks={}
        self._path_locks_guard=Lock()

    @staticmethod
    def stem(name):
        if not isinstance(name, str) or not NAME.fullmatch(name):
            raise WorkspaceError('invalid_input','Choose an exact database name, not a filesystem path')
        return name.removesuffix('.lbdb')

    def candidates(self, name):
        stem = self.stem(name)
        nested = self.state/'databases'/stem
        for directory in (self.state/'databases', nested):
            if directory.is_symlink():
                raise WorkspaceError('invalid_scope','Database directory symlinks are not managed')
        paths = (self.state/(stem+'.lbdb'), nested/(stem+'.lbdb'))
        for path in paths:
            if path.is_symlink() or not path.resolve().is_relative_to(self.state):
                raise WorkspaceError('invalid_scope','Database symlinks and paths outside the installation are not managed')
        return paths

    def resolve(self, name):
        paths = self.candidates(name)
        existing = [p for p in paths if p.exists()]
        if len(existing) > 1:
            raise WorkspaceError('invalid_scope','Database name is ambiguous; choose an unambiguous managed database')
        if not existing or not existing[0].is_file():
            raise WorkspaceError('invalid_scope','Managed database does not exist; create it explicitly')
        path = existing[0]
        try:
            # The file and its native scope are authoritative. Recovery
            # inventory/configuration exports are not routing dependencies.
            with path.open('rb') as file:
                if file.read(4)!=b'LBUG':
                    raise ValueError('Not a native Ladybug file')
        except (OSError,ValueError):
            raise WorkspaceError('database_unavailable','Managed database is not a recognized native database') from None
        return path

    def names(self):
        names = {p.stem for p in self.state.glob('*.lbdb') if NAME.fullmatch(p.name)}
        root = self.state/'databases'
        if not root.is_symlink():
            names |= {p.stem for p in root.glob('*/*.lbdb') if p.parent.name==p.stem and NAME.fullmatch(p.name)}
        return sorted(names)

    def active_service(self, path):
        from managed_service import Service
        try:
            service = Service(self.state, path)
            if service.loaded():
                if not service.path.is_file():
                    raise WorkspaceError('database_unavailable','Native owner has no verified configured endpoint')
                return service
        except FileNotFoundError:
            # No native service manager on this platform: rely on the native
            # lock below. Do not infer that an unregistered owner is absent.
            return None
        except (ValueError,OSError,RuntimeError) as error:
            if isinstance(error, WorkspaceError):
                raise
            raise WorkspaceError('database_unavailable','Native owner configuration is unavailable or ambiguous') from None
        return None

    def _path_lock(self,path):
        with self._path_locks_guard:
            return self._path_locks.setdefault(Path(path),RLock())

    @contextmanager
    def idle_kit(self,path,blocking=True):
        """Temporarily own one idle database.

        blocking=False reports a busy file instead of waiting; used by catalog
        rows. Background work waits for its own file (a skip would starve it
        while a client polls that domain); it never holds another file.
        """
        lock_started=monotonic() if profile_enabled() else None
        lock=self._path_lock(path)
        if not lock.acquire(blocking=blocking):
            if lock_started is not None: _route_log('idle_lock_wait',lock_started,'busy',path.stem)
            raise WorkspaceError('database_busy','Managed database is busy with another in-process operation; retry or poll','blocked')
        try:
            if lock_started is not None: _route_log('idle_lock_wait',lock_started,'completed',path.stem)
            from jitk_ladybug import Kit
            try:
                with route_phase('idle_native_open',path.stem):
                    kit=Kit(path,None,None,allow_create=False)
            except ValueError as error:
                if str(error).startswith('database_busy:'):
                    raise WorkspaceError('database_busy','Database has an existing native owner; connect through its verified endpoint','blocked') from None
                raise WorkspaceError('database_unavailable','Managed database could not be opened using its native scope') from None
            except (OSError,RuntimeError):
                raise WorkspaceError('database_unavailable','Managed native database is unavailable') from None
            try:
                yield kit
            finally:
                with route_phase('idle_native_close',path.stem):
                    kit.close()
        finally:
            lock.release()

    @staticmethod
    def _call(client, endpoint, headers, op, args, *, dispatched=False):
        import httpx2 as httpx
        request_id=args.get('request_id') if isinstance(args,dict) else None
        try:
            response=client.post(endpoint,headers=headers,json={'jsonrpc':'2.0','id':1,'method':'tools/call',
                'params':{'name':op+'_ladybug','arguments':args}},timeout=300 if dispatched else 20)
            response.raise_for_status()
            body=response.json()
            if body.get('id')!=1 or 'error' in body: raise ValueError('Native MCP rejected result')
            result=body['result']['structuredContent']
            if not isinstance(result,dict) or result.get('destination')!='ladybug' or result.get('operation')!=op:
                raise ValueError('Unexpected native MCP result')
            return result
        except (httpx.HTTPError,ValueError,KeyError,TypeError):
            # If a call reached another native owner, do not retry a mutation
            # or silently switch to a temporary owner on an ambiguous outcome.
            raise WorkspaceError('unknown_outcome' if dispatched else 'database_unavailable',
                'Native owner did not confirm the requested operation' if dispatched else 'Native owner verification failed',
                'unknown' if dispatched else 'failed', request_id if dispatched else None) from None

    @contextmanager
    def owner_connection(self,path,service):
        import httpx2 as httpx
        try:
            port=service.configured_port()
            # Existing authenticated native binding probe. Never substitute
            # another owner's port or credentials when it fails.
            with route_phase('owner_initialize',path.stem):
                owner_version=check_shared(path,port,require_exact_release=False)
            binding=database_binding(path)
            headers={'Authorization':'Bearer '+token_for(path),
                     'X-JITK-Database-Binding':binding,
                     'Accept':'application/json, text/event-stream'}
        except (ValueError,OSError,RuntimeError):
            raise WorkspaceError('database_unavailable','Configured native owner could not verify its exact database binding') from None
        endpoint=f'http://127.0.0.1:{port}/mcp'
        with httpx.Client(trust_env=False,timeout=20) as client:
            def call(op,args,*,dispatched=False):
                stage='owner_dispatch' if dispatched else ('owner_capabilities' if op=='capabilities' else 'owner_projects')
                with route_phase(stage,path.stem):
                    result=self._call(client,endpoint,headers,op,args,dispatched=dispatched)
                data=result.get('data',{})
                if data.get('database')!=path.name or data.get('database_binding')!=binding:
                    raise WorkspaceError('database_unavailable','Native owner returned a different database identity',
                                         'unknown' if dispatched else 'failed',args.get('request_id') if dispatched else None)
                return result
            caps=call('capabilities',{})
            contract=json.loads(Path(__file__).with_name('implementation.json').read_text())
            identity=caps.get('data',{}).get('identity',{})
            if (caps.get('outcome')!='completed' or identity.get('database')!=path.name or
                    identity.get('database_binding')!=binding or
                    any(identity.get(key)!=contract[key] for key in ('framework_id','record_contract','destination')) or
                    identity.get('implementation_version')!=owner_version or
                    not isinstance(caps.get('data',{}).get('operations'),dict)):
                raise WorkspaceError('database_unavailable','Native owner capabilities did not verify the expected database and contract')
            # The bound owner advertises its actual native authority in the
            # immutable capability handshake. Workspace-wide list_projects
            # can call this owner back recursively and is not an identity probe.
            project=caps.get('data',{}).get('owner_project')
            if project is None and caps.get('data',{}).get('workspace',{}).get('enabled') is False:
                # Legacy non-workspace owners have only a local project list.
                projects=call('list_projects',{})
                rows=projects.get('data',{}).get('projects',[])
                if projects.get('outcome')=='completed' and len(rows)==1:
                    project=rows[0].get('project')
            if not isinstance(project,str) or not project.strip():
                raise WorkspaceError('database_unavailable','Native owner did not verify one exact project authority')
            yield project,call

    def describe(self,path,blocking=True):
        descriptor={'name':path.stem,'database':path.name,'binding':database_binding(path)}
        if path==self.anchor.dbpath:
            self.anchor.verify_file_identity()
            return {**descriptor,'project':self.anchor.authority,'owner':'anchor','available':True}
        owner=self.active_service(path)
        if owner:
            with self.owner_connection(path,owner) as (project,_):
                return {**descriptor,'project':project,'owner':'shared','available':True}
        with self.idle_kit(path,blocking=blocking) as kit:
            return {**descriptor,'project':kit.authority,'owner':'idle','available':True}

    @route_phase('catalog_inventory')
    def inventory(self):
        rows=[]
        for name in self.names():
            try:
                with route_phase('catalog_describe',name):
                    path=self.resolve(name)
                    # A catalog row never waits behind in-process background
                    # work on that file; it reports database_busy (unverified),
                    # which the rules below already treat fail-closed.
                    rows.append(self.describe(path,blocking=False))
            except (WorkspaceError,ValueError,OSError) as error:
                rows.append({'name':name,'database':name+'.lbdb','project':None,'available':False,
                             'owner':'unverified','error':getattr(error,'code','database_unavailable')})
        # Selection is by actual native authority. Do not advertise an
        # available selection that would silently land in a different file
        # when historical databases happen to share the same authority.
        groups={}
        for row in rows:
            if row.get('available') and row.get('project'):
                groups.setdefault(row['project'],[]).append(row)
        for group in groups.values():
            anchored=group[0]['project']==self.anchor.authority
            if len(group)>1 or anchored and group[0]['owner']!='anchor':
                for row in group:
                    # The canonical file (named exactly as its authority, and
                    # not shadowing the anchor) stays selectable, matching the
                    # exact-name route; manual copies are flagged.
                    if row['owner']!='anchor' and (anchored or row['name']!=row['project']):
                        row.update(available=False,error='ambiguous_project')
        unverified=any(row['project'] is None for row in rows)
        names={row['name']:row for row in rows}
        if unverified:
            for row in rows:
                # An alias authority cannot be uniquely established if an
                # unavailable database might own that authority. Exact
                # verified name+authority retains the normal named route.
                if row['available'] and row['owner']!='anchor' and row['name']!=row['project']:
                    row.update(available=False,error='unverified_project_resolution')
        for row in rows:
            named=names.get(row.get('project'))
            if row['available'] and row['owner']!='anchor' and named is not None and named is not row and named['project']!=row['project']:
                row.update(available=False,error='conflicting_project_name')
        return rows

    def path_for_project(self,project):
        """Existing exact native authority; never guess it from a filename."""
        if not isinstance(project,str) or not project.strip():
            raise WorkspaceError('invalid_scope','Select an exact native project authority')
        if project==self.anchor.authority:
            self.anchor.verify_file_identity()
            # The preexisting binding is authoritative even when the operator
            # registered it outside the managed workspace directory.
            return self.anchor.dbpath
        # Exact named route: a managed file named exactly as the requested
        # authority is verified directly (its own native scope or active owner
        # handshake) without opening or handshaking unrelated domains. The
        # name must still verify as that authority; root/nested name ambiguity
        # is still rejected by resolve(). Alias authorities (no file of that
        # name) keep the exhaustive inventory below and its ambiguity rules.
        try:
            named_exists=any(p.exists() for p in self.candidates(project))
        except WorkspaceError:
            named_exists=False
        if named_exists:
            path=self.resolve(project)
            try:
                with route_phase('named_describe',path.stem):
                    row=self.describe(path)
            except WorkspaceError as error:
                raise WorkspaceError('invalid_scope','The explicitly named managed database is unavailable ('+error.code+') or has a different authority; no substitute selected') from None
            if row.get('project')!=project:
                raise WorkspaceError('invalid_scope','The explicitly named managed database is unavailable or has a different authority; no substitute selected')
            return path
        rows=self.inventory()
        named=next((row for row in rows if row['name']==project),None)
        if named and (not named.get('available') or named.get('project')!=project):
            raise WorkspaceError('invalid_scope','The explicitly named managed database is unavailable or has a different authority; no substitute selected')
        matches=[row for row in rows if row.get('available') and row.get('project')==project]
        if len(matches)!=1:
            raise WorkspaceError('invalid_scope','Project is absent, unavailable or ambiguous; select an exact managed database')
        return self.resolve(matches[0]['name'])

    def create(self,name,root=None):
        from database_management import home, create_database
        paths=self.candidates(name)
        if any(p.exists() for p in paths):
            # No two managed databases share a name: an existing name is
            # blocked and reported, never reopened as if it were created.
            raise WorkspaceError('name_in_use','Same name blocked: a managed database named '+self.stem(name)+' already exists; choose a distinct name','blocked')
        if home()!=self.state:
            raise WorkspaceError('invalid_scope','Database creation requires the active managed installation')
        stem=self.stem(name)
        if stem==self.anchor.authority or any(row.get('project')==stem for row in self.inventory()):
            raise WorkspaceError('name_in_use','Same name blocked: native project authority '+stem+' is already in use; choose a distinct name','blocked')
        try:
            receipt=create_database(stem,root=root)
        except (FileNotFoundError,NotADirectoryError,ValueError) as error:
            if root is not None:
                raise WorkspaceError('invalid_input',str(error)) from None
            raise WorkspaceError('database_unavailable','Native database creation failed; inspect the managed installation') from None
        except (RuntimeError,OSError):
            raise WorkspaceError('database_unavailable','Native database creation failed; inspect the managed installation') from None
        path=self.resolve(name)
        return {**self.describe(path),'created':bool(receipt['created'])}

    # Human copy suffixes: "name copy", "name copy 2", "name (1)".
    COPY_SUFFIX=re.compile(r'(?:[ _-]*(?:copy|\(\d+\))(?:[ _-]*\d+)?)+$',re.IGNORECASE)

    @contextmanager
    def _copy_guard(self,path,apply):
        """Hold the existing owner locks through the physical rename, not
        just a point-in-time idle check. Diagnosis never creates a lock.
        """
        import fcntl
        from contextlib import ExitStack
        from database_management import live_registrations
        from database_selection import DEFAULT_DATABASE, selected_database
        from shared_service import token_file
        if (path==self.anchor.dbpath or Path(str(path)+'.wal').exists()
                or Path(str(path)+'.dropbox-read.json').exists()
                or token_file(path).exists() or token_file(path,admission=True).exists()):
            yield False; return
        try:
            default_file=self.state/'default-database'
            default_name=default_file.read_text().strip() if default_file.is_file() else DEFAULT_DATABASE
            bound=path in (selected_database(self.state),selected_database(self.state,name=default_name or DEFAULT_DATABASE))
        except (ValueError,OSError):
            yield False; return
        if bound:
            yield False; return
        if str(path) in live_registrations():
            yield False; return
        try: active=self.active_service(path)
        except WorkspaceError:
            yield False; return
        if active:
            yield False; return
        with ExitStack() as held:
            try:
                # Match Kit's lock order. Lock the application sidecar even
                # if the opener has not yet created its native WAL or flock.
                lock=Path(str(path)+'.lock')
                if apply or lock.exists() or lock.is_symlink():
                    flags=os.O_WRONLY|os.O_NOFOLLOW|(os.O_CREAT if apply else 0)
                    fd=os.open(lock,flags,0o600)
                    held.callback(os.close,fd)
                    fcntl.flock(fd,fcntl.LOCK_EX|fcntl.LOCK_NB)
                    info=os.fstat(fd); named=lock.stat()
                    if (info.st_dev,info.st_ino)!=(named.st_dev,named.st_ino): raise OSError('lock replaced')
                fd=os.open(path,os.O_RDONLY|os.O_NOFOLLOW)
                held.callback(os.close,fd)
                fcntl.flock(fd,fcntl.LOCK_EX|fcntl.LOCK_NB)
                info=os.fstat(fd); named=path.stat()
                if ((info.st_dev,info.st_ino)!=(named.st_dev,named.st_ino)
                        or info.st_nlink!=1 or Path(str(path)+'.wal').exists()):
                    raise OSError('database no longer idle')
            except OSError:
                yield False; return
            yield True

    @staticmethod
    def _rename_copy(path,target):
        """Publish the target lock before the target file, with no overwrite.
        The source locks remain held by the caller across both links.
        """
        lock=Path(str(path)+'.lock'); new_lock=Path(str(target)+'.lock')
        os.link(lock,new_lock)
        linked=False
        try:
            os.link(path,target); linked=True
            os.unlink(path)
        except OSError:
            if linked: os.unlink(target)
            os.unlink(new_lock)
            raise
        # The data rename committed. A leftover old lock is safe and must not
        # be misreported as an unchanged database if its unlink fails.
        try: os.unlink(lock)
        except OSError: return False
        return True

    def reconcile_names(self,apply=False):
        """Deterministic maintainer rule for manually copied databases.

        1. A native copy saved under an unmanageable filename (for example
           Finder's "name copy.lbdb") gets the next free physical name
           (name-2, name-3...) when it is provably idle and apply is true.
           Only the .lbdb file (and its .lock) moves; its recorded source root
           is unchanged.
        2. Databases sharing one native authority are flagged. The canonical
           file (the anchor, or the file named as its authority) keeps routing;
           copies are never routed (inventory marks them ambiguous). KP
           identities hash the authority, so nothing here rewrites them.
        Runs only from maintenance, never from retrieval or routing.
        """
        findings=[]
        renamed=[]
        taken={p.stem for p in self.state.glob('*.lbdb')}|set(self.names())
        rows=None
        for path in sorted(self.state.glob('*.lbdb')):
            if NAME.fullmatch(path.name) or path.is_symlink() or not path.is_file(): continue
            try:
                with path.open('rb') as file:
                    if file.read(4)!=b'LBUG': continue
            except OSError: continue
            base=re.sub(r'[^A-Za-z0-9_-]+','-',self.COPY_SUFFIX.sub('',path.stem)).strip('-_') or 'database'
            if rows is None:
                rows=self.inventory()
                taken|={row['project'] for row in rows if row.get('project')}|{self.anchor.authority}
            n=2
            while f'{base}-{n}' in taken or any(p.exists() for p in self.candidates(f'{base}-{n}')): n+=1
            target=self.state/f'{base}-{n}.lbdb'
            finding={'code':'unmanaged_copy_name','database':path.name,'proposed':target.name}
            with self._copy_guard(path,apply) as idle:
                if not idle:
                    finding['action']='Copy may be open or bound; not renamed. Close it and run Refresh.'
                elif apply:
                    try:
                        clean=self._rename_copy(path,target)
                        finding['renamed']=True; renamed.append(target.name); taken.add(target.stem)
                        if not clean: finding['action']='Renamed; old lock sidecar could not be removed.'
                    except OSError:
                        finding['action']='Rename failed; inspect source and target; no overwrite attempted.'
                else:
                    finding['action']='Refresh (maintain apply:true) renames it to '+target.name
            findings.append(finding)
        # Authority conflicts, after any physical renames.
        groups={}
        for row in self.inventory():
            if row.get('project'): groups.setdefault(row['project'],[]).append(row)
        for project,group in sorted(groups.items()):
            anchored=project==self.anchor.authority
            if len(group)<2 and not (anchored and group[0]['owner']!='anchor'): continue
            canonical=(self.anchor.dbpath.stem if anchored else
                       next((row['name'] for row in group if row['name']==project),None))
            findings.append({'code':'duplicate_authority','project':project,
                             'databases':sorted(row['database'] for row in group),
                             'canonical':canonical,
                             'action':'Copies keep the canonical KP identities and are never routed. '
                                      'To make a copy an independent domain, create a distinct domain and admit '
                                      'its sources there; this maintainer never rewrites KP identities.'})
        return {'applied':bool(apply),'renamed':renamed,'findings':findings}

    @route_phase('selected_dispatch')
    def invoke(self,path,op,args,invoke_local):
        """Execute exactly one database operation on its existing/temporary owner.

        The caller has already authorized the explicit named target and
        operation. Native Seam still validates scope, schemas and authorization.
        """
        path=Path(path)
        if path==self.anchor.dbpath:
            self.anchor.verify_file_identity()
            return invoke_local(self.anchor,op,args)
        if self.resolve(path.name)!=path:
            raise WorkspaceError('invalid_scope','Selected database no longer matches the managed target')
        owner=self.active_service(path)
        if owner:
            with self.owner_connection(path,owner) as (project,call):
                scope=args.get('scope')
                if scope is not None and (not isinstance(scope,dict) or scope.get('project')!=project):
                    raise WorkspaceError('invalid_scope','Operation scope differs from the selected native project')
                return call(op,args,dispatched=True)
        with self.idle_kit(path) as kit:
            scope=args.get('scope')
            if scope is not None and (not isinstance(scope,dict) or scope.get('project')!=kit.authority):
                raise WorkspaceError('invalid_scope','Operation scope differs from the selected native project')
            with route_phase('idle_dispatch',path.stem):
                return invoke_local(kit,op,args)

    def touch1_idle_step(self,seam):
        """One bounded batch in an exact idle domain using the existing router."""
        from deterministic_enrichment import Worker
        from time import monotonic
        names=self.names()
        seam.touch1_idle_retry={name:until for name,until in seam.touch1_idle_retry.items() if name in names and until>monotonic()}
        workers=seam.__dict__.setdefault('touch1_idle_workers',{})
        for gone in [n for n in workers if n not in names]: del workers[gone]
        prior=seam.touch1_idle_path
        if prior in names:
            i=names.index(prior)
            names=names[i:]+names[:i]
        for name in names:
            if name in seam.touch1_idle_retry: continue
            try:
                path=self.resolve(name)
                if path==self.anchor.dbpath or self.active_service(path):
                    continue
                # Background: serialize with other background idle work, and
                # take only this file's lock; requests for other files never
                # wait behind it.
                with self.idle_lock, self.idle_kit(path) as kit:
                    if kit.authority!=path.stem or kit.authority==self.anchor.authority:
                        continue
                    # One Worker per idle domain for the owner's lifetime, so its
                    # source skips and backoff survive between batches (a fresh
                    # Worker re-read every known-changed original each cycle).
                    workers=seam.__dict__.setdefault('touch1_idle_workers',{})
                    worker=workers.setdefault(name,Worker())
                    seam.touch1_idle_worker=worker; seam.touch1_idle_path=name
                    from rebuild_recovery import step as rebuild_step
                    result=rebuild_step(kit)
                    if result['state']!='working': result=worker.step(kit)
                    if result['state']=='working': return {**result,'domain':name}
                    # Free the prepared original while the domain is idle.
                    worker.context=None; worker.profile_context=None
                    # A NEW failure leaves other pending sources to try at once
                    # (the failed one is now skipped by this domain's Worker);
                    # only a domain with nothing outside its skips waits 60 s.
                    if result['state']=='blocked' and not result.get('newly_blocked'):
                        seam.touch1_idle_retry[name]=monotonic()+60
                    seam.touch1_idle_path=None
                    if result.get('newly_blocked') or result.get('error'):
                        # Returned so owner_touch1 logs the newly blocked source once.
                        return {**result,'domain':name}
            except (WorkspaceError,ValueError,OSError,RuntimeError):
                continue
        return None

    def refresh_idle(self,invoke_local):
        """Refresh only idle managed domains; active services schedule their own."""
        from source_inventory import snapshot_registry
        for name in self.names():
            try:
                path=self.resolve(name)
                if path==self.anchor.dbpath or self.active_service(path):
                    continue
                with self.idle_lock, self.idle_kit(path) as kit:
                    result=invoke_local(kit,'maintain',{'scope':{'project':kit.authority},'apply':True})
                    try:
                        snapshot_registry(kit.dbpath,kit.root,kit.authority,kit.list_sources())
                    except (ValueError,OSError):
                        # Report metadata export separately from the native
                        # Refresh: neither is evidence of the other's success.
                        result={**result,'data':{**result.get('data',{}),'inventory_export':'failed'}}
                yield result
            except (WorkspaceError,ValueError,OSError) as error:
                yield {'operation':'maintain','destination':'ladybug','scope':None,
                       'outcome':getattr(error,'outcome','failed'),'data':{'database':name+'.lbdb'},
                       'errors':[{'code':getattr(error,'code','database_unavailable'),
                                  'message':'Idle managed database Refresh could not run'}],'operation_id':None}
