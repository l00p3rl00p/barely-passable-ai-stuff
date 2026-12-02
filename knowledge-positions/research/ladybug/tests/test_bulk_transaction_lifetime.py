"""Real pinned-engine regression for bounded Arrow prepared-plan lifetime.

This exercises the native transaction/bulk seam, not extractor fidelity.
No consumer access to native Cypher or driver-private cache is introduced.
"""
import hashlib
import os
import sys
import tempfile
import time
from pathlib import Path

sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from jitk_ladybug import Kit
from native_bulk import copy_table, NATIVE_SCHEMA
from native_values import encode


def main():
    os.environ['JITK_LADYBUG_BUFFER_MB']='256'
    with tempfile.TemporaryDirectory() as folder:
        root=Path(folder)/'originals'; root.mkdir()
        source=root/'original.txt'; source.write_bytes('Original evidence Ω 😀\n'.encode())
        original=source.read_bytes()
        db=Path(folder)/'bulk.lbdb'
        k=Kit(db,root,'bulk-lifetime')
        owner=k.c
        def batch(i, count=500):
            return [dict(id=f'{i}:{j}',sourceKey='original.txt',
                         version='sha256:'+hashlib.sha256(original).hexdigest(),
                         payload=encode({'ordinal':j,'batch':i,'exact':'Ω 😀'}),
                         sourceText=None) for j in range(count)]
        def count():
            return k.q('MATCH (n:JNative) RETURN count(n)')[0][0]
        start=time.monotonic()
        try:
            # Keep the actual read connection warm; no duplicate DB owner.
            assert count()==0
            lock=Path(str(db)+'.lock').stat()
            for i in range(150):
                with k.tx(bulk=True):
                    scoped=k.c
                    assert scoped is not owner and scoped.database is k.db
                    copy_table(scoped,'JNative',batch(i),NATIVE_SCHEMA)
                    if i==0:
                        # This would be an independent transaction without the guard.
                        for bulk in (False,True):
                            try:
                                with k.tx(bulk=bulk): raise AssertionError('nested transaction entered')
                            except RuntimeError as exc: assert 'nested transaction' in str(exc)
                assert scoped.is_closed and k.c is owner and not owner.is_closed
                # Driver-private field is diagnostic only; production never modifies it.
                assert not scoped._pybind_implicit_prepared_cache
                assert count()==(i+1)*500
            assert count()==75000
            try:
                with k.tx(bulk=True):
                    doomed=k.c
                    k.q("MATCH (n:JNative {id:'0:0'}) DELETE n")
                    copy_table(k.c,'JNative',batch(151),NATIVE_SCHEMA)
                    raise KeyboardInterrupt
            except KeyboardInterrupt: pass
            assert doomed.is_closed and k.c is owner and count()==75000
            assert k.q("MATCH (n:JNative {id:'0:0'}) RETURN count(n)")==[[1]]
            assert k.q("MATCH (n:JNative {id:'151:0'}) RETURN count(n)")==[[0]]
            assert (Path(str(db)+'.lock').stat().st_ino)==lock.st_ino
            assert source.read_bytes()==original
            k.q('CHECKPOINT')
        finally:
            k.close()
        reopened=Kit(db,None,None,allow_create=False)
        try:
            assert reopened.q('MATCH (n:JNative) RETURN count(n)')==[[75000]]
            assert reopened.q("MATCH (n:JNative {id:'149:499'}) RETURN n.sourceKey")==[['original.txt']]
            assert reopened.authority=='bulk-lifetime' and source.read_bytes()==original
        finally: reopened.close()
        print('PASS: 150 typed COPY transactions, 75,000 committed rows, bounded plan lifetime, nesting/rollback guard, exact reopen, seconds:',round(time.monotonic()-start,3))

if __name__=='__main__': main()
