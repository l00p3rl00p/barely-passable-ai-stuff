"""Explicit host-admin rebuild; no migration of disposable physical projections.

Only accepted findings, their identity/evidence anchors, learned-use observations
and authoritative remote locators cross the release boundary in memory. The old
installed Kit reads its own layout; the new Kit uses its existing maintenance
operations. No intermediate knowledge file or alternate runtime.
"""
import json
import subprocess
from pathlib import Path

def capture(kit):
    events=kit.events()
    anchors=kit.lifecycle_anchors()
    for _,retained in kit.retained_entries().values():
        for i,a in retained.items(): anchors.setdefault(i,a)
    for i,a in kit.retained_use_anchors().items(): anchors.setdefault(i,a)
    uses=kit.q('MATCH (u:JUse) RETURN u.id,u.item,u.cue,u.day')
    ids={i for _,i,_,_ in uses}
    for event in events:
        ids.add(event['id'])
        ids.update(ref['id'] for ref in kit.finding_refs(event['finding']))
    if any(i not in anchors for i in ids): raise ValueError('durable evidence anchor unavailable')
    remotes=[kit.remote_meta(key) for key, in kit.q("MATCH (r:JReceipt) WHERE r.sourceKey STARTS WITH 'remote/' RETURN r.sourceKey")]
    if any(r is None for r in remotes): raise ValueError('remote source metadata unavailable')
    return {'events':events,'anchors':{i:anchors[i] for i in ids},'uses':uses,'remotes':remotes,'sources':[key for key, in kit.q('MATCH (r:JReceipt) RETURN r.sourceKey')]}

def restore(kit,state,results):
    if kit.events() or kit.q('MATCH (u:JUse) RETURN count(u)')!=[[0]]:
        raise ValueError('rebuild destination already has durable contributions')
    old=state['anchors']; events=state['events']
    from native_values import encode
    with kit.tx():
        for event in events: kit.retain_finding(event,old,unresolved=True)
        # Preserve event IDs and dates. Never call acceptance/reinforcement anew.
        seen=set()
        for id,item,cue,day in state['uses']:
            anchor=encode(old[item]) if item not in seen else None
            seen.add(item)
            kit.q('CREATE (u:JUse {id:$id,item:$item,cue:$cue,day:$day,anchor:$anchor})',
                  id=id,item=item,cue=cue,day=day,anchor=anchor)
    result=kit.reconcile_lifecycle(old,events,['.'],results)
    if {e['finding']['operation_id'] for e in kit.events()}!={e['finding']['operation_id'] for e in events}:
        raise ValueError('durable finding preservation failed')
    if {tuple(row) for row in kit.q('MATCH (u:JUse) RETURN u.id,u.cue,u.day')}!={(i,c,d) for i,_,c,d in state['uses']}:
        raise ValueError('learned-use preservation failed')
    result['retained_findings']=len(events);result['retained_learned_use']=len(state['uses'])
    return result

def rebuild(kit,old_db,old_install,old_python,confirm=False):
    if confirm is not True or not kit.admin: raise PermissionError('explicit administrative confirmation required')
    old_db=Path(old_db).resolve(strict=True); old_install=Path(old_install).resolve(strict=True)
    if old_db==kit.dbpath: raise ValueError('fresh destination database required')
    if kit.q('MATCH (n:JItem) RETURN count(n)')!=[[0]] or kit.events() or kit.q('MATCH (u:JUse) RETURN count(u)')!=[[0]]:
        raise ValueError('fresh destination database required')
    # Old runtime uses its own installed code and dependencies. This in-memory
    # process boundary is not a legacy storage adapter in the new runtime.
    import inspect
    code=inspect.getsource(capture)+'''
import sys,json
from jitk_ladybug import Kit
kit=Kit(sys.argv[1],sys.argv[2],sys.argv[3],True)
try: print(json.dumps(capture(kit),ensure_ascii=False))
finally: kit.close()
'''
    p=subprocess.run([str(Path(old_python).absolute()),'-c',code,str(old_db),str(kit.root),kit.authority],cwd=old_install,check=True,capture_output=True,text=True)
    state=json.loads(p.stdout)
    scan=kit.scan()
    for meta in state['remotes']:
        scan['results'].append(kit.scan_remote(meta['url'],meta['mode'],parser_hint=meta.get('parser_hint')))
    if any(r['status']=='failed' for r in scan['results']) or not set(state['sources'])<={r['key'] for r in scan['results']}:
        raise ValueError('fresh rebuild admission incomplete; old knowledge unchanged')
    result=restore(kit,state,scan['results'])
    health=kit.verify()
    return {'status':'complete' if not health['issues'] and not result['unresolved_findings'] else 'partial',
            'scan':scan,'reconciliation':result,'health':health}
