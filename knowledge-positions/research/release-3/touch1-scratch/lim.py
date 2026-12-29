from og import *
import time
for n in (60000, 200000, 2000000):
    try:
        t=time.time(); r = mcp("query", {"graph":"knowledge","branch":"main","query":'query x($a: String) { match { $k: KnowledgeItem { id: "none" } $k.kind != $a } return { $k.id } limit 1 }',"params":{"a":"x"*n}}); print(n, str(r)[:200], time.time()-t)
    except Exception as e: print(n, type(e).__name__, str(e)[:200], getattr(e,'read',lambda:b'')()[:300])
for cols in ["$k.id as id, $k.kind as kind, $k.values_json as v, $k.start_byte as s, $k.end_byte as e, $k.source_version_sha256 as ver, $k.source_id as sid, $k.enrichment_touches as t, $k.terms as terms, $k.span_sha256 as h, $k.x_ukc_record_json as x"]:
    for lim in (20, 40):
        t=time.time()
        try:
            r=q('query x($a: String, $l: String) { match { $k: KnowledgeItem { owner_namespace: $a, status: "stable" } $k.vector_model2vec_256 is null $k.id > $l } return { %s } order { $k.id } limit %d }'%(cols,lim),{"a":"export:jitk-omnigraph-source","l":"ukc:v1:7"}); print(lim,len(r),time.time()-t)
        except AssertionError as e: print(lim,str(e)[:120], time.time()-t)
