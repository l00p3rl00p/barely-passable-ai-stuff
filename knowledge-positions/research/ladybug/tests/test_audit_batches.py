"""Real native DB and extractor: the audit result must not depend on group size.

AUDIT_BATCH_ROWS=1 puts every source in its own group, so cross-source links,
repairs and verdicts all cross a group boundary.
"""
import os
from pathlib import Path
import sys
import tempfile

sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
import jitk_ladybug
from jitk_ladybug import Kit, dump, sha

WHOLE=10**9

def audit(k,rows,**kw):
    jitk_ladybug.AUDIT_BATCH_ROWS=rows
    return k.maintain(**kw)

def issues(result): return sorted(dump(x) for x in result['issues'])

def main():
    with tempfile.TemporaryDirectory() as d:
        root=Path(d)/'source'; root.mkdir()
        (root/'a.md').write_text('# A\n\nSee [bee](b.md) and [sea](c.md).\n')
        (root/'b.md').write_text('# B\n\nBack to [ay](a.md).\n')
        (root/'c.md').write_text('# C\n\nPlain paragraph.\n')
        k=Kit(Path(d)/'audit.lbdb',root,'audit',admin=True)
        try:
            assert k.scan()['status']=='complete'
            assert len(list(k.audit_batches()))==1
            jitk_ladybug.AUDIT_BATCH_ROWS=1
            assert [b for b in k.audit_batches()]==[['a.md'],['b.md'],['c.md']]
            for rows in (WHOLE,1):
                clean=audit(k,rows)
                assert clean['health']=='ok' and clean['records']==len(k.records()),clean

            # A missing edge whose target lives in another group is found and repaired.
            link=next(e for r in k.records('a.md') for e in r['relations']
                      if e['predicate']=='links_to' and k.get(e['target'])['source']['key']=='b.md')
            def cut(): k.q('MATCH ()-[e:JEdge]->() WHERE e.edgeKey=$key DELETE e',key=sha(dump(link)))
            cut()
            whole,split=audit(k,WHOLE),audit(k,1)
            assert issues(whole)==issues(split) and any(x['issue']=='missing_edge' for x in split['issues']),split
            repaired=audit(k,1,apply=True)
            assert repaired['before'] and not repaired['after'],repaired

            # Nothing to write: one pass answers both before and after.
            passes=[]
            original=Kit.audit_batches
            def counted(self): passes.append(1); return original(self)
            Kit.audit_batches=counted
            try:
                quiet=audit(k,1,apply=True)
                assert len(passes)==1 and quiet['before']==quiet['after']==[],quiet
                (root/'c.md').write_text('# C\n\nChanged paragraph.\n')
                passes.clear()
                stale=audit(k,1,apply=True)
                assert len(passes)==1 and stale['before']==stale['after'] and stale['before'],stale
            finally:
                Kit.audit_batches=original

            # Verdicts agree with a changed source linked from another group,
            # and a scoped audit reports only that scope.
            whole,split=audit(k,WHOLE),audit(k,1)
            assert issues(whole)==issues(split) and whole['records']==split['records']
            assert all(x['issue']=='source_changed' for x in split['issues']),split
            scoped=audit(k,1,scope='b.md')
            assert not scoped['issues'] and scoped['records']==len(k.records('b.md')),scoped
        finally:
            k.close()
    print('PASS audit is independent of group size')

if __name__=='__main__': main()
