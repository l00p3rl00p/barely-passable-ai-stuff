"""Reproducible engine experiment; not an ingestion implementation."""
import json, os, tempfile, time
from pathlib import Path
import ladybug as lb
import pyarrow as pa
import pyarrow.parquet as pq

def run(n=10000):
    results=[]
    for mode in ('micro','transaction','copy'):
        with tempfile.TemporaryDirectory() as d:
            p=Path(d); dbpath=p/'probe.lbdb'
            db=lb.Database(str(dbpath),buffer_pool_size=128*1024*1024,max_num_threads=2)
            c=lb.Connection(db)
            def q(s, params=None):
                r=c.execute(s,params); out=r.get_all(); r.close(); return out
            q('CREATE NODE TABLE N(id INT64 PRIMARY KEY, value STRING)')
            q('CREATE REL TABLE E(FROM N TO N, ordinal INT64)')
            value='Unicode 🐞\n"quoted" '+('x'*128)
            t=time.monotonic()
            if mode=='copy':
                pq.write_table(pa.table({'id':list(range(n)), 'value':[value]*n}),p/'nodes.parquet')
                pq.write_table(pa.table({'src':list(range(n-1)), 'dst':list(range(1,n)), 'ordinal':list(range(n-1))}),p/'edges.parquet')
                q('BEGIN TRANSACTION')
                q(f"COPY N FROM '{p/'nodes.parquet'}'")
                q(f"COPY E FROM '{p/'edges.parquet'}'")
                q('COMMIT')
            else:
                if mode=='transaction': q('BEGIN TRANSACTION')
                for i in range(n): q('CREATE (:N {id:$id,value:$value})',{'id':i,'value':value})
                for i in range(n-1): q('MATCH (a:N {id:$a}),(b:N {id:$b}) CREATE (a)-[:E {ordinal:$a}]->(b)',{'a':i,'b':i+1})
                if mode=='transaction': q('COMMIT')
            q('CHECKPOINT')
            elapsed=time.monotonic()-t
            assert q('MATCH (n:N) RETURN count(n)')==[[n]]
            assert q('MATCH (a:N)-[e:E]->(b:N) RETURN a.id,b.id,e.ordinal ORDER BY a.id')==[[i,i+1,i] for i in range(n-1)]
            assert q('MATCH (n:N) RETURN DISTINCT n.value')==[[value]]
            before=dbpath.stat()
            disk_before=q("CALL disk_size_info() RETURN *")
            q('MATCH (n:N) WHERE n.id >= $threshold DETACH DELETE n',{'threshold':n//2})
            q('CHECKPOINT')
            after=dbpath.stat()
            disk_after=q("CALL disk_size_info() RETURN *")
            free_after=q("CALL fsm_info() RETURN *")
            c.close(); db.close()
            db=lb.Database(str(dbpath),buffer_pool_size=128*1024*1024,max_num_threads=2);c=lb.Connection(db)
            assert q('MATCH (n:N) RETURN count(n)')==[[n//2]]
            assert q('MATCH (a:N)-[e:E]->(b:N) RETURN count(e)')==[[n//2-1]]
            c.close(); db.close()
            results.append(dict(mode=mode,nodes=n,edges=n-1,seconds=elapsed,bytes=before.st_size,allocated_bytes=before.st_blocks*512,after_delete_bytes=after.st_size,after_delete_allocated=after.st_blocks*512,reopen_verified=True,disk_before=disk_before,disk_after=disk_after,free_after=free_after))
    return results
if __name__=='__main__':
    import sys
    print(json.dumps(run(int(sys.argv[1]) if len(sys.argv)>1 else 10000),indent=2))
