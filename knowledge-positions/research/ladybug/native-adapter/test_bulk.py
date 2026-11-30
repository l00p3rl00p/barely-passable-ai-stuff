"""Actual native engine test for the bulk seam (not full SDF conformance)."""
from pathlib import Path
import sys
sys.path.insert(0,str(Path(__file__).resolve().parent.parent))
import tempfile
import ladybug as lb
from native_bulk import execute,copy_table,NATIVE_SCHEMA,ITEM_SCHEMA,EDGE_SCHEMA

def main():
    with tempfile.TemporaryDirectory() as d:
        path=Path(d)/'native.lbdb'
        db=lb.Database(str(path),buffer_pool_size=128*1024**2,max_num_threads=2)
        c=lb.Connection(db)
        q=lambda s:execute(c,s)
        q('CREATE NODE TABLE JNative(id STRING PRIMARY KEY, sourceKey STRING, version STRING, payload STRING)')
        q('CREATE NODE TABLE JItem(id STRING PRIMARY KEY, sourceKey STRING, version STRING, active BOOL, record STRING, searchable STRING, vec FLOAT[512])')
        q('CREATE REL TABLE JEdge(FROM JItem TO JItem, edgeKey STRING, data STRING)')
        text='🐞 Unicode \n "quoted" '+('x'*1024*1024)
        native=[dict(id='obs',sourceKey='a',version='v',payload=text)]
        items=[dict(id=i,sourceKey='a',version='v',active=True,record='{}',searchable=i) for i in ['a','b']]
        edges=[dict(source='a',target='b',edgeKey='e',data='{}')]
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
        assert q('MATCH (n:JNative) RETURN n.payload')==[[text]]
        assert q('MATCH (a:JItem)-[e:JEdge]->(b:JItem) RETURN a.id,b.id,e.edgeKey,e.data')==[['a','b','e','{}']]
        assert q('MATCH (n:JItem) RETURN count(n)')==[[2]]
        c.close();db.close()
        print('PASS: exact 1 MiB payload; separate native/writer commits; native edge, reopen')
if __name__=='__main__': main()
