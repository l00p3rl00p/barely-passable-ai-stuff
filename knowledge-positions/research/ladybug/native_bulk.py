"""Native Ladybug bulk-write seam, used by the implementation and acceptance harness.

No parsing, KP classification, receipts, verification queries, or retries.
Caller supplies a completed bounded transport batch and owns transaction policy.
"""
from time import monotonic
from hashlib import sha256
import pyarrow as pa
from native_query import active_session
from native_values import VALUE_TYPE, VALUE_DDL

def execute(connection, query, parameters=None):
    # Stable fingerprint of the failing internal statement, without source
    # content, parameters or provider credentials in the error report.
    try:
        return _execute(connection, query, parameters)
    except RuntimeError as error:
        if 'Buffer manager exception' in str(error):
            error.jitk_query_sha256=sha256(query.encode()).hexdigest()
        raise

def _execute(connection, query, parameters=None):
    session = active_session()
    if session is None:
        result = connection.execute(query, parameters)
        try:
            return result.get_all()
        finally:
            result.close()
    ticket = session.begin(connection, query)
    started = monotonic()
    compile_ms = execute_ms = None
    materialize_ms = 0.
    error = None
    try:
        result = connection.execute(query, parameters)
        try:
            if session.profiling:
                # Native summary is available only while this QueryResult lives.
                # Instrumentation must not change the query outcome.
                try:
                    compile_ms = result.get_compiling_time()
                    execute_ms = result.get_execution_time()
                except (RuntimeError, TypeError, AttributeError):
                    compile_ms = execute_ms = None
            materialize_start = monotonic()
            try:
                return result.get_all()
            finally:
                materialize_ms = (monotonic() - materialize_start) * 1000
        finally:
            result.close()
    except BaseException as exc:
        error = exc
        raise
    finally:
        session.finish(ticket, error, (monotonic() - started) * 1000,
                       compile_ms, execute_ms, materialize_ms)

def copy_table(connection, table, rows, schema):
    """One native COPY per nonempty typed batch; no per-row query."""
    if not rows:
        return
    if table not in {'JNative','JNativeChunk','JItem','JEdge'}:
        raise ValueError('unsupported native table')
    batch=pa.Table.from_pylist(rows,schema=schema)
    columns = "("+",".join(schema.names)+")" if table == "JItem" else ""
    ack = execute(connection, f"COPY {table}{columns} FROM $batch", {"batch":batch})
    if ack and len(ack[0])>1 and isinstance(ack[0][1],int) and ack[0][1]:
        raise RuntimeError(f"native COPY returned {ack[0][1]} warnings; refusing partial batch")

NATIVE_SCHEMA = pa.schema([
    ('id',pa.string()),('sourceKey',pa.string()),('version',pa.string()),
    ('payload',VALUE_TYPE),('sourceText',pa.string())
])

NATIVE_DDL='CREATE NODE TABLE IF NOT EXISTS JNative(id STRING PRIMARY KEY, sourceKey STRING, version STRING, payload '+VALUE_DDL+', sourceText STRING)'
# Exact field names and types from the pinned shared payload.rs tree_nodes.
# Unknown supplied shapes go through the lossless heterogeneous value mapping.
TREE_FIELDS=[
    *((name,pa.string()) for name in ('kind','grammar_name','field')),
    *((name,pa.uint64()) for name in ('kind_id','grammar_id','native_id','parse_state','next_parse_state','start_byte','end_byte','parent','ordinal','child_count','named_child_count','descendant_count')),
    *((name,pa.bool_()) for name in ('named','extra','missing','error','has_error','has_changes')),
    ('start_point',pa.list_(pa.uint64())),('end_point',pa.list_(pa.uint64()))]
TREE_TYPE=pa.list_(pa.struct(TREE_FIELDS))
TREE_DDL='STRUCT('+','.join(name+' '+('STRING' if typ==pa.string() else 'BOOL' if typ==pa.bool_() else 'UINT64[]' if pa.types.is_list(typ) else 'UINT64') for name,typ in TREE_FIELDS)+')[]'
TREE_KEYS={name for name,_ in TREE_FIELDS}
CHUNK_SCHEMA=pa.schema([('id',pa.string()),('observationId',pa.string()),('ordinal',pa.int64()),('payload',VALUE_TYPE),('treeOrdinal',pa.int64()),('treeNodes',TREE_TYPE)])
CHUNK_DDL='CREATE NODE TABLE IF NOT EXISTS JNativeChunk(id STRING PRIMARY KEY, observationId STRING, ordinal INT64, payload '+VALUE_DDL+', treeOrdinal INT64, treeNodes '+TREE_DDL+')'
