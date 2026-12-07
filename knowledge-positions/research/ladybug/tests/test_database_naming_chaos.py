"""Chaos Monkey: a human copies a managed database on disk.

Real native databases in a disposable installation; no mocks. Entry points are
the real MCP seam (create_database, maintain), the real registration function
and the real owner-start maintenance loop. Proves:
- duplicate names are blocked on create and registration;
- a manually copied authority is flagged and never routed;
- the maintainer gives an unmanageable copy filename the next free physical
  name only on Refresh/owner start, never on diagnosis, never while open;
- canonical KP identities are byte-identical before and after.
"""
import asyncio
import fcntl
import os
import shutil
import sys
import tempfile
from pathlib import Path

HERE=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(HERE))

from jitk_ladybug import Kit
from mcp_seam import Seam, owner_maintenance
from workspace import Workspace, WorkspaceError
import database_management as dm


def native(state,name,project,text):
    path=state/'databases'/name/(name+'.lbdb'); path.parent.mkdir(parents=True)
    root=path.parent/'sources'; root.mkdir()
    (root/'evidence.md').write_text(text)
    k=Kit(path,root,project,admin=True)
    try: assert k.scan()['status']=='complete'
    finally: k.close()
    return path


def kp_ids(path):
    k=Kit(path,None,None,allow_create=False)
    try: return [row[0] for row in k.q('MATCH (n:JItem) RETURN n.id ORDER BY n.id')]
    finally: k.close()


def reject(fn,code):
    try: fn()
    except WorkspaceError as e: assert e.code==code,(e.code,str(e))
    else: raise AssertionError('expected '+code)


class Stop(Exception): pass


async def stop_after_first_pass(_):
    raise Stop


def findings(result,code):
    return [f for f in result['data']['workspace_naming']['findings'] if f['code']==code]


async def main(state):
    anchor=native(state,'anchor','anchor','# Anchor\n\nAnchor evidence.\n')
    research=native(state,'research','research','# Research\n\nResearch evidence about copies.\n')
    before=kp_ids(research); assert before
    # Chaos Monkey: the human copies the closed database file twice, once the
    # way Finder names a copy and once renamed to a valid managed name.
    finder=state/'research copy.lbdb'; renamed=state/'research-mine.lbdb'
    shutil.copy2(research,finder); shutil.copy2(research,renamed)
    k=Kit(anchor,None,None,allow_create=False)
    try:
        ws=Workspace(k)
        seam=Seam(k,local_management=True,workspace=ws,workspace_local=True)
        scope={'project':'anchor'}
        # Routing is unchanged and never lands in a copy.
        assert ws.path_for_project('research')==research
        reject(lambda:ws.path_for_project('research-mine'),'invalid_scope')
        # Creation: same name blocked and reported (existing file, and a name
        # equal to an authority already in use).
        for name in ('research','research-mine','anchor'):
            r=await seam.invoke_sdk('create_database',{'name':name,'confirm':True})
            assert r['outcome']=='blocked' and r['errors'][0]['code']=='name_in_use',r
            assert 'Same name blocked' in r['errors'][0]['message'],r
        # Registration: the copied authority is blocked before any client change.
        try: dm.register_database('research-mine','antigravity')
        except ValueError as e: assert 'Same authority blocked' in str(e),e
        else: raise AssertionError('copied authority registered')
        assert not (state/'.gemini').exists()
        # Diagnosis reports and changes nothing.
        r=await seam.invoke_sdk('maintain',{'scope':scope,'apply':False})
        assert r['outcome']=='completed',r
        unmanaged=findings(r,'unmanaged_copy_name')
        assert unmanaged==[{'code':'unmanaged_copy_name','database':'research copy.lbdb','proposed':'research-2.lbdb',
                            'action':'Refresh (maintain apply:true) renames it to research-2.lbdb'}],unmanaged
        dup=findings(r,'duplicate_authority')
        assert len(dup)==1 and dup[0]['project']=='research' and dup[0]['canonical']=='research',dup
        assert dup[0]['databases']==['research-mine.lbdb','research.lbdb'],dup
        assert finder.exists() and not (state/'research-2.lbdb').exists()
        # Owner start auto-runs the rule (real loop; stopped after pass one).
        try: await owner_maintenance(k,seam,sleep=stop_after_first_pass)
        except Stop: pass
        copy2=state/'research-2.lbdb'
        assert copy2.is_file() and not finder.exists(),sorted(p.name for p in state.iterdir())
        # The renamed copy is now flagged with the other copy; still not routed.
        r=await seam.invoke_sdk('maintain',{'scope':scope,'apply':False})
        dup=findings(r,'duplicate_authority')
        assert dup[0]['databases']==['research-2.lbdb','research-mine.lbdb','research.lbdb'],dup
        assert not findings(r,'unmanaged_copy_name'),r
        rows={row['name']:row for row in ws.inventory()}
        assert rows['research']['available'] and rows['research']['project']=='research'
        assert not rows['research-2']['available'] and rows['research-2']['error']=='ambiguous_project'
        assert ws.path_for_project('research')==research
        reject(lambda:ws.path_for_project('research-2'),'invalid_scope')
        # Canonical KP identities are untouched in the original and the copy.
        assert kp_ids(research)==before and kp_ids(copy2)==before
        # A copy that is open (native file lock held) is never renamed.
        held=state/'research copy 3.lbdb'; shutil.copy2(research,held)
        fd=os.open(held,os.O_RDONLY); fcntl.flock(fd,fcntl.LOCK_EX)
        try:
            r=await seam.invoke_sdk('maintain',{'scope':scope,'apply':True})
            assert r['outcome']=='completed',r
            open_copy=findings(r,'unmanaged_copy_name')
            assert len(open_copy)==1 and open_copy[0]['database']=='research copy 3.lbdb',open_copy
            assert open_copy[0]['proposed']=='research-3.lbdb' and 'renamed' not in open_copy[0],open_copy
            assert 'not renamed' in open_copy[0]['action'] and held.exists()
        finally: os.close(fd)
        # An opener can hold the application lock before the native database
        # is open (no WAL yet). Maintenance must not move a file in this gap.
        lock=Path(str(held)+'.lock')
        fd=os.open(lock,os.O_WRONLY|os.O_CREAT,0o600); fcntl.flock(fd,fcntl.LOCK_EX)
        try:
            r=await seam.invoke_sdk('maintain',{'scope':scope,'apply':True})
            assert 'renamed' not in findings(r,'unmanaged_copy_name')[0] and held.exists(),r
        finally: os.close(fd)
        # A database-scoped provider registration also binds the path.
        credential=Path(str(held)+'.dropbox-read.json')
        credential.touch(mode=0o600)
        try:
            r=await seam.invoke_sdk('maintain',{'scope':scope,'apply':True})
            assert 'renamed' not in findings(r,'unmanaged_copy_name')[0] and held.exists(),r
        finally: credential.unlink()
        # Other active owners can have JITK_DB set independently of the
        # operator's default. The default's path must still be protected.
        default=state/'default-database'; default.write_text(str(held))
        previous=os.environ.get('JITK_DB'); os.environ['JITK_DB']='anchor'
        try:
            r=await seam.invoke_sdk('maintain',{'scope':scope,'apply':True})
            assert 'renamed' not in findings(r,'unmanaged_copy_name')[0] and held.exists(),r
        finally:
            default.unlink()
            if previous is None: os.environ.pop('JITK_DB',None)
            else: os.environ['JITK_DB']=previous
        # Released: the next Refresh renames it to the next free name.
        r=await seam.invoke_sdk('maintain',{'scope':scope,'apply':True})
        assert findings(r,'unmanaged_copy_name')[0].get('renamed') is True,r
        assert (state/'research-3.lbdb').is_file() and not held.exists()
        assert kp_ids(state/'research-3.lbdb')==before
    finally: k.close()
    print('PASS Chaos Monkey manual copy: same name blocked on create and register; copy flagged, never routed; '
          'unmanaged copy name made unique only on Refresh/owner start and never while open; KP identities unchanged')


if __name__=='__main__':
    with tempfile.TemporaryDirectory() as d:
        saved={key:os.environ.get(key) for key in ('JITK_HOME','HOME')}
        os.environ['JITK_HOME']=d; os.environ['HOME']=d
        try: asyncio.run(main(Path(d).resolve()))
        finally:
            for key,value in saved.items():
                if value is None: os.environ.pop(key,None)
                else: os.environ[key]=value
