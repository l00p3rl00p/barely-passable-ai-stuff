"""Native Ladybug bulk-write seam, used by the isolated acceptance harness.

No parsing, KP classification, receipts, verification queries, or retries.
Caller supplies a completed bounded transport batch and owns transaction policy.
"""
from pathlib import Path
from tempfile import TemporaryDirectory
import pyarrow as pa
import pyarrow.parquet as pq

def execute(connection, query, parameters=None):
    result = connection.execute(query, parameters)
    try:
        return result.get_all()
    finally:
        result.close()

def copy_table(connection, table, rows, schema):
    """One native COPY per nonempty typed batch; no per-row query."""
    if not rows:
        return
    if table not in {'JNative','JNativeChunk','JItem','JEdge'}:
        raise ValueError('unsupported native table')
    with TemporaryDirectory(prefix='jitk-ladybug-') as temp:
        path=Path(temp)/'batch.parquet'
        pq.write_table(pa.Table.from_pylist(rows,schema=schema),path)
        # tempfile-generated path, no untrusted Cypher fragment.
        columns = "(id, sourceKey, version, active, record, searchable)" if table == "JItem" else ""
        execute(connection, f"COPY {table}{columns} FROM '{path}'")

NATIVE_SCHEMA = pa.schema([
    ('id',pa.string()),('sourceKey',pa.string()),('version',pa.string()),
    ('payload',pa.string())
])
ITEM_SCHEMA = pa.schema([
    ('id',pa.string()),('sourceKey',pa.string()),('version',pa.string()),
    ('active',pa.bool_()),('record',pa.string()),('searchable',pa.string())
])
EDGE_SCHEMA = pa.schema([
    ('source',pa.string()),('target',pa.string()),
    ('edgeKey',pa.string()),('data',pa.string())
])
