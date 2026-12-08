"""Native, explicitly authorized source reconstruction, independent of KP state."""
import time
from native_values import encode, decode
import remote_sources as remote

KEY = 'source-rebuild'
RETRY_SECONDS = 300


def intent(kit):
    rows = kit.q('MATCH (n:JConfig {id:$id}) RETURN n.value', id=KEY)
    return decode(rows[0][0]) if rows else None


def save(kit, plan):
    kit.q('MERGE (n:JConfig {id:$id}) SET n.value=$v', id=KEY, v=encode(plan))


def begin(kit, sources):
    """Only the explicit native administrative rebuild may authorize this work."""
    if not kit.admin:
        raise PermissionError('administrative execution context required')
    kit.verify_file_identity()
    entries = {}
    for source in sources:
        key, locator, mode, kind = (source[k] for k in ('key','locator','mode','kind'))
        if key in entries:
            raise ValueError('duplicate rebuild source')
        if kind in ('https','dropbox'):
            if remote.locator(locator) != key or remote.kind(locator) != kind or mode not in remote.MODES or (kind == 'dropbox' and mode != 'reference'):
                raise ValueError('invalid rebuild source identity')
        elif kind != 'file' or mode != 'ingest' or locator != key or key == '.' or kit.key(kit.path(key)) != key:
            raise ValueError('invalid local rebuild source identity')
        entries[key] = source
    current = kit.list_sources()
    if any(s['key'] not in entries or any(s[k] != entries[s['key']][k] for k in ('locator','mode','kind')) for s in current):
        raise ValueError('rebuild inventory does not cover the existing source bindings')
    previous = intent(kit)
    if previous and not previous.get('complete') and set(previous['keys']) != set(entries):
        raise ValueError('existing rebuild intent differs; explicit reset required')
    if previous and not previous.get('complete'):
        return status(kit)
    # Both the authorized scope and every remote locator are committed before
    # the first source read. No original bytes or KP projections are copied.
    with kit.tx():
        for key, source in entries.items():
            if source['kind'] in ('https','dropbox') and not kit.remote_meta(key):
                meta = {'url':source['locator'],'mode':source['mode']}
                if 'parser_hint' in source: meta['parser_hint'] = source['parser_hint']
                kit.q('MERGE (n:JConfig {id:$id}) SET n.value=$v',id='remote:'+key,v=encode(meta))
        save(kit, {'keys':sorted(entries), 'remote_keys':sorted(k for k,v in entries.items() if v['kind'] in ('https','dropbox')), 'blocked':{}})
    return status(kit)


def active(kit):
    plan = intent(kit)
    return plan is not None and not plan.get('complete')


def status(kit):
    plan = intent(kit)
    if plan is None: return None
    if plan.get('complete'):
        return {'state':'complete','requested':len(plan['keys']),'admitted':len(plan['keys']),'pending':0,'blocked':{}}
    admitted = {key for key, in kit.q('MATCH (r:JReceipt) RETURN r.sourceKey')}
    pending = [key for key in plan['keys'] if key not in admitted]
    blocked = {key:plan['blocked'][key] for key in pending if key in plan['blocked']}
    return {'state':'finalizing' if not pending else 'blocked' if len(blocked)==len(pending) else 'pending',
            'requested':len(plan['keys']), 'admitted':len(plan['keys'])-len(pending),
            'pending':len(pending), 'blocked':blocked}


def step(kit, now=None):
    """One source at a time on the existing owner's write/maintenance gate."""
    plan = intent(kit)
    if plan is None or plan.get('complete'): return {'state':'idle'}
    now = time.time() if now is None else now
    admitted = {key for key, in kit.q('MATCH (r:JReceipt) RETURN r.sourceKey')}
    pending = [key for key in plan['keys'] if key not in admitted]
    if not pending:
        # A receipt commits before scan finalization, so an interrupted source
        # can lack its cross-source links. Finalization is idempotent: finish it
        # before declaring the rebuild complete.
        if plan.get('finalize_retry_at',0) > now: return {'state':'idle'}
        try:
            if any(k not in plan['remote_keys'] for k in plan['keys']): kit.finalize_scan([])
        except Exception:
            plan['finalize_retry_at'] = now+RETRY_SECONDS
        else:
            plan['complete'] = True
            plan['blocked'] = {}
            plan.pop('finalize_retry_at',None)
        with kit.tx(): save(kit,plan)
        return {'state':'idle'}
    key = next((key for key in pending if plan['blocked'].get(key,{}).get('retry_at',0) <= now), None)
    if key is None: return {'state':'idle'}
    # Admission keeps originals in the request cache; release them per source.
    kit.remote_cache.clear(); kit.remote_observation_cache.clear()
    try:
        if key in plan['remote_keys']:
            meta = kit.remote_meta(key)
            if not meta or remote.locator(meta['url']) != key:
                raise ValueError('invalid rebuild source identity')
            # The durable explicit admin intent is authority for only this
            # registered locator; never elevate the owner or other requests.
            result = kit.scan_remote(meta['url'], meta['mode'], remote_admission=True,
                                     owner_readers=True, parser_hint=meta.get('parser_hint',remote.AUTO_FORMAT))
        else:
            if not kit.path(key).is_file(): raise ValueError('source_inaccessible')
            # Publish this one source; finish cross-source links once, after all receipts.
            result = kit.scan_batch([kit.path(key)])[0]
        if result['status'] not in ('admitted','complete','unchanged') or not kit.q('MATCH (r:JReceipt {sourceKey:$key}) RETURN r.sourceKey',key=key):
            raise ValueError('source_admission_incomplete')
    except Exception as error:
        # Any failure backs this source off. An escaping error would retry the
        # same source forever and starve Touch 1, which runs after this step.
        # Never leak provider payloads, secrets or arbitrary exception text.
        details = remote.failure_details(error).get('access',{})
        code = str(error) if str(error) in ('source_inaccessible','source_admission_incomplete','source_changed','version_conflict','invalid rebuild source identity') else 'source_retry_required'
        plan['blocked'][key] = {'code':code, 'retry_at':now+RETRY_SECONDS, **({'access':details} if details else {})}
    else:
        plan['blocked'].pop(key,None)
    kit.remote_cache.clear(); kit.remote_observation_cache.clear()
    with kit.tx(): save(kit,plan)
    return {'state':'working','source_key':key}


def remove_scope(kit, scope):
    """An explicit destructive reset must not resurrect deleted registrations."""
    plan = intent(kit)
    if plan is None: return
    if scope == '.':
        kit.q('MATCH (n:JConfig {id:$id}) DELETE n',id=KEY)
    else:
        remove = {k for k in plan['keys'] if k==scope or k.startswith(scope+'/')}
        plan['keys'] = [k for k in plan['keys'] if k not in remove]
        plan['remote_keys'] = [k for k in plan['remote_keys'] if k not in remove]
        plan['blocked'] = {k:v for k,v in plan['blocked'].items() if k not in remove}
        save(kit,plan)


def cli(state, argv):
    """Local administrative entry point; never re-installs or touches other owners."""
    import argparse, json, os
    from pathlib import Path
    from database_selection import selected_database
    from managed_service import Service, configured_environment
    from source_inventory import export_existing, reset_database
    from jitk_ladybug import Kit
    p = argparse.ArgumentParser(prog='jitk-ladybug rebuild-database')
    p.add_argument('--confirm', action='store_true', required=True, help='authorize this exact selected database rebuild')
    p.add_argument('--resume-inventory', type=Path, help='explicit source-only inventory for a previously interrupted rebuild; no reset')
    a = p.parse_args(argv)
    if not os.environ.get('JITK_DB'):
        raise SystemExit('Select the exact JITK_DB before rebuild-database')
    db = selected_database(state)
    if not db.is_file(): raise SystemExit('Selected database does not exist')
    state = Path(state).resolve()
    os.environ['JITK_DB'] = str(db)
    service = Service(state, db)
    managed = service.available() and service.path.is_file()
    port = service.configured_port() if managed else None
    if managed:
        env = configured_environment(service.path,service.mac)
        if Path(env.get('JITK_DB','')).resolve() != db: raise SystemExit('Managed owner binding mismatch')
        os.environ.update(env)
    try:
        if managed: service.stop()
        if a.resume_inventory:
            manifest = json.loads(a.resume_inventory.read_text())
            if manifest.get('database') != str(db): raise ValueError('Inventory scope does not match selected database')
            kit = Kit(db,None,None,True,allow_create=False)
            try:
                if str(kit.root) != manifest.get('root') or kit.authority != manifest.get('authority'):
                    raise ValueError('Inventory authority or source root mismatch')
                result = begin(kit,manifest['sources'])
            finally: kit.close()
        else:
            inventory = export_existing(str(state/'bin/jitk-ladybug'),state)
            reset_database(state,inventory,'refresh')
            kit = Kit(db,None,None,True,allow_create=False)
            try: result = status(kit)
            finally: kit.close()
        print(json.dumps({'database':db.name,'source_rebuild':result}),flush=True)
        if not managed:
            # Existing unmanaged local lifecycle: process until complete or
            # only backed-off sources remain. Next native owner resumes intent.
            kit = Kit(db,None,None,True,allow_create=False)
            try:
                while step(kit)['state']=='working': pass
                print(json.dumps({'database':db.name,'source_rebuild':status(kit)}),flush=True)
            finally: kit.close()
    finally:
        if managed and not service.loaded(): service.start(port,inherit_policy=False)
