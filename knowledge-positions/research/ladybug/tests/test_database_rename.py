"""Disposable native database rename experiment; never touch operator databases."""
import os, sys, tempfile
from pathlib import Path
from unittest.mock import patch
HERE=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(HERE))
from jitk_ladybug import Kit, identity
from shared_service import database_binding, token_file, token_for
from database_management import create_database, named_database
from database_selection import selected_database, set_default
from managed_service import Service
from workspace import Workspace, WorkspaceError

with tempfile.TemporaryDirectory() as d, patch.dict(os.environ,{'JITK_HOME':d,'HOME':d,'JITK_DB':'','JITK_LADYBUG_BUFFER_MB':'128'}):
    state=Path(d)
    create_database('anchor'); create_database('misspelled-domain')
    _,old=named_database('misspelled-domain'); _,anchor=named_database('anchor')
    set_default(state,old); token_for(old,create=True)
    old_binding=database_binding(old); old_service=Service(state,old).name
    k=Kit(old,None,None); root=k.root; assert k.authority=='misspelled-domain'; k.close()
    # Rename only the file to a valid managed flat location. Native scope and
    # source root survive, but the path binding and service identity do not.
    new=state/'corrected-domain.lbdb'; old.rename(new)
    assert selected_database(state)==old and not old.exists()
    assert database_binding(new)!=old_binding and Service(state,new).name!=old_service
    assert token_file(old).exists() and not token_file(new).exists()
    k=Kit(new,None,None); assert k.authority=='misspelled-domain' and k.root==root; k.close()
    a=Kit(anchor,None,None)
    try:
        w=Workspace(a); assert w.path_for_project('misspelled-domain')==new
        try: w.path_for_project('corrected-domain')
        except WorkspaceError as e: assert e.code=='invalid_scope'
        else: raise AssertionError('renamed filename silently became native authority')
    finally:a.close()
    # Moving the source directory too breaks the absolute native scope root.
    new.rename(old); newdir=old.parent.with_name('corrected-domain'); old.parent.rename(newdir)
    moved=newdir/'corrected-domain.lbdb'; (newdir/old.name).rename(moved)
    try: Kit(moved,None,None)
    except (OSError,ValueError): pass
    else: raise AssertionError('missing recorded source root accepted')
    # Re-create an empty domain correctly (in a separate disposable installation).
    with tempfile.TemporaryDirectory() as fresh, patch.dict(os.environ,{'JITK_HOME':fresh}):
        assert create_database('corrected-domain')['created']
        _,correct=named_database('corrected-domain'); k=Kit(correct,None,None)
        assert k.authority=='corrected-domain' and k.list_sources()==[]; k.close()
    assert identity('misspelled-domain','source.md','v','source','source')!=identity('corrected-domain','source.md','v','source','source')
    print('PASS actual native rename: default, binding, owner label, credential filename and project authority; moved source root fails closed; correctly created domain and changed canonical IDs')
