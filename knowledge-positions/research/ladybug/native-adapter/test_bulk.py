"""Actual native engine test for the bulk seam (not full SDF conformance)."""
from pathlib import Path
import sys
sys.path.insert(0,str(Path(__file__).resolve().parent.parent))
import tempfile
import ladybug as lb
from native_bulk import execute,copy_table,NATIVE_SCHEMA,NATIVE_DDL
from native_values import encode,decode
from compact_record import ITEM_SCHEMA,EDGE_SCHEMA,DDL,EDGE_DDL

def main():
    with tempfile.TemporaryDirectory() as d:
        path=Path(d)/'native.lbdb'
        db=lb.Database(str(path),buffer_pool_size=128*1024**2,max_num_threads=2)
        c=lb.Connection(db)
        q=lambda s:execute(c,s)
        q(NATIVE_DDL)
        q(DDL)
        q(EDGE_DDL)
        text='🐞 Unicode \n "quoted" '+('x'*1024*1024)
        native=[dict(id='obs',sourceKey='a',version='v',payload=encode(text))]
        items=[dict(id=i,sourceKey='a',version='v',active=True,record=encode({}),searchable=i) for i in ['a','b']]
        edges=[dict(source='a',target='b',edgeKey='e',data=encode({}))]
        q('BEGIN TRANSACTION')
        copy_table(c,'JNative',native,NATIVE_SCHEMA)
        q('COMMIT')
        # Writer transaction is separate from native emission.
        q('BEGIN TRANSACTION')
        copy_table(c,'JItem',items,ITEM_SCHEMA)
        copy_table(c,'JEdge',edges,EDGE_SCHEMA)
        q('COMMIT')
        q('CHECKPOINT')
        c.close();db.close()
        db=lb.Database(str(path),buffer_pool_size=128*1024**2,max_num_threads=2)
        c=lb.Connection(db)
        assert decode(q('MATCH (n:JNative) RETURN n.payload')[0][0])==text
        assert q('MATCH (a:JItem)-[e:JEdge]->(b:JItem) RETURN a.id,b.id,e.edgeKey,e.data')==[['a','b','e',encode({})]]
        assert q('MATCH (n:JItem) RETURN count(n)')==[[2]]
        c.close();db.close()
        print('PASS: exact 1 MiB payload; separate native/writer commits; native edge, reopen')
if __name__=='__main__': main()
