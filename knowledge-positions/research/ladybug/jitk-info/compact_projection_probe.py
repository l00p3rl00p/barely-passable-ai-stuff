"""Measure typed projection size using actual stored documentation records.
Not a replacement schema or SDF certification. The intended logical record can
be reconstructed from these inputs and authoritative native observations; that
reconstruction is NOT implemented by this probe.
"""
import json,sys,tempfile,time
from pathlib import Path
import ladybug as lb
import pyarrow as pa

def query(c,q,p=None):
    r=c.execute(q,p)
    try:return r.get_all()
    finally:r.close()
def copy(c,name,rows,schema):
    if rows:query(c,f'COPY {name} FROM $batch',{'batch':pa.Table.from_pylist(rows,schema=pa.schema(schema))})
def run(source):
    source=Path(source);db=lb.Database(str(source),read_only=True,buffer_pool_size=1024*1024**2); c=lb.Connection(db)
    try:
        records=[json.loads(r[0]) for r in query(c,'MATCH (n:JItem) RETURN n.record')]
        edges=[json.loads(r[0]) for r in query(c,'MATCH ()-[e:JEdge]->() RETURN e.data')]
        observations=query(c,'MATCH (n:JNative) RETURN n.id,n.sourceKey,n.version,n.payload')
        chunks=query(c,'MATCH (n:JNativeChunk) RETURN n.id,n.observationId,n.ordinal,n.payload')
    finally:c.close();db.close()
    with tempfile.TemporaryDirectory() as d:
        p=Path(d)/'compact.lbdb';db=lb.Database(str(p),buffer_pool_size=1024*1024**2,max_num_threads=2);c=lb.Connection(db)
        q=lambda s:query(c,s)
        q('CREATE NODE TABLE JNative(id STRING PRIMARY KEY, sourceKey STRING, version STRING, payload STRING)')
        q('CREATE NODE TABLE JNativeChunk(id STRING PRIMARY KEY, observationId STRING, ordinal INT64, payload STRING)')
        q('CREATE NODE TABLE JItem(id STRING PRIMARY KEY, sourceKey STRING, version STRING, kind STRING, unitKey STRING, startByte INT64, endByte INT64, nativeId STRING, lexical STRING, name STRING, touch INT32, spanHash STRING, authorHash STRING, machineHash STRING, logicalHash STRING)')
        q('CREATE REL TABLE JEdge(FROM JItem TO JItem, predicate STRING, origin STRING, qualification STRING, ordinal INT64, childKey STRING, sourceVersion STRING)')
        start=time.monotonic()
        q('BEGIN TRANSACTION')
        ns=[('id',pa.string()),('sourceKey',pa.string()),('version',pa.string()),('payload',pa.string())]
        cs=[('id',pa.string()),('observationId',pa.string()),('ordinal',pa.int64()),('payload',pa.string())]
        copy(c,'JNative',[dict(zip([x[0] for x in ns],r)) for r in observations],ns)
        copy(c,'JNativeChunk',[dict(zip([x[0] for x in cs],r)) for r in chunks],cs)
        q('COMMIT')
        items=[]
        for r in records:
            span=r['location']['span'] or [None,None]; e=r['evolution']
            items.append(dict(id=r['id'],sourceKey=r['source']['key'],version=r['source']['version'],kind=r['kind'],unitKey=r['unit_key'],
              startByte=span[0],endByte=span[1],nativeId=r['native']['observation_id'],lexical=r['values']['lexical'],name=r['values']['name'],
              touch=r['lifecycle']['touch'],spanHash=r['evidence']['span_sha256'],authorHash=e['author_sha256'],machineHash=e['machine_sha256'],logicalHash=e['logical_sha256']))
        rels=[dict(source=e['subject'],target=e['target'],predicate=e['predicate'],origin=e['origin'],qualification=e['qualification'],ordinal=e.get('order'),childKey=e['evidence'].get('child_key'),sourceVersion=e['evidence']['source_version']) for e in edges]
        fields=[(k,pa.int64() if k in ('startByte','endByte') else pa.int32() if k=='touch' else pa.string()) for k in items[0]]
        es=[(k,pa.int64() if k=='ordinal' else pa.string()) for k in rels[0]]
        q('BEGIN TRANSACTION');copy(c,'JItem',items,fields);copy(c,'JEdge',rels,es);q('COMMIT')
        q('CHECKPOINT')
        assert q('MATCH (n:JItem) RETURN count(n)')==[[len(records)]]
        assert q('MATCH ()-[e:JEdge]->() RETURN count(e)')==[[len(edges)]]
        assert set(x[0] for x in q('MATCH (n:JItem) RETURN n.id'))==set(r['id'] for r in records)
        result={'records':len(records),'edges':len(edges),'native_observations':len(observations),'source_database_bytes':source.stat().st_size,
            'typed_probe_database_bytes':p.stat().st_size,'seconds':time.monotonic()-start,'disk':q('CALL disk_size_info() RETURN *'),
            'warning':'Storage probe only. Logical reconstruction, enrichment/maintenance parity and exact field comparison not tested.'}
        c.close();db.close()
        return result
if __name__=='__main__':print(json.dumps(run(sys.argv[1]),indent=2))
