"""Short-lived, read-only ranked-result continuation in the existing native owner.

No source/observation copy, new knowledge store, persistent index or extra parser.
A cursor enumerates one already verified result snapshot, not a new retrieval.
"""
from collections import OrderedDict
from datetime import datetime, timezone
import hashlib
import json
from threading import RLock
from time import monotonic
from uuid import uuid4

from retrieval import ranked, admitted_positions

DEFAULT_ROWS=50
PAGE_ROWS=200
PAGE_BYTES=2*1024*1024
SNAPSHOT_ROWS=4096
SNAPSHOT_BYTES=8*1024*1024
MAX_SNAPSHOTS=4
TTL_SECONDS=900

def size(row):
    return len(json.dumps(row,ensure_ascii=False,separators=(',',':')).encode('utf8'))

def fingerprint(query,options):
    # Only the page size may vary. Selection/ranking/options must stay exact.
    return (query,json.dumps({key:value for key,value in options.items() if key not in ('limit','cursor')},sort_keys=True))

def binding(k):
    from shared_service import database_binding
    k.verify_file_identity()
    return (database_binding(k.dbpath),k.file_identity,k.authority)

def registry(k,prefix):
    rows=k.q('MATCH (r:JReceipt) WHERE r.sourceKey STARTS WITH $p RETURN r.sourceKey,r.version,r.count ORDER BY r.sourceKey',p=prefix)
    return hashlib.sha256(json.dumps(rows,separators=(',',':')).encode()).hexdigest()

class RankedPages:
    def __init__(self):
        self.snapshots=OrderedDict()
        self.lock=RLock()
    def expire(self):
        for key in list(self.snapshots):
            if self.snapshots[key]['expires']<=monotonic():
                del self.snapshots[key]
    def start(self,k,query,options):
        selected=binding(k); prefix=options.get('source_prefix','')
        receipt=registry(k,prefix)
        result=ranked(k,query,options,collect_limit=SNAPSHOT_ROWS,collect_bytes=SNAPSHOT_BYTES)
        # Only bounded result rows, metadata and exact excerpts survive the
        # operation. The source/observation caches are cleared by Seam.invoke.
        rows=result.pop('results')
        rejected=result.pop('rejected_leads',[])
        snapshot={'binding':selected,'fingerprint':fingerprint(query,options),'registry':receipt,
                  'prefix':prefix,'rows':rows,'result':result,'rejected_count':len(rejected),
                  'at':datetime.now(timezone.utc).isoformat(),'expires':monotonic()+TTL_SECONDS,
                  'cursors':{}}
        key=uuid4().hex
        with self.lock:
            self.expire()
            self.snapshots[key]=snapshot
            while len(self.snapshots)>MAX_SNAPSHOTS: self.snapshots.popitem(last=False)
        return self.page(k,query,options,key,0,first=True)
    def advance(self,k,query,options):
        cursor=options['cursor']
        with self.lock:
            self.expire()
            key=next((key for key,s in self.snapshots.items() if cursor in s['cursors']),None)
            if key is None: raise ValueError('retrieval_cursor_expired')
            offset=self.snapshots[key]['cursors'][cursor]
        return self.page(k,query,options,key,offset,first=False)
    def page(self,k,query,options,key,offset,*,first):
        t=monotonic()
        with self.lock:
            self.expire()
            s=self.snapshots.get(key)
            if s is None: raise ValueError('retrieval_cursor_expired')
            if s['binding']!=binding(k) or s['fingerprint']!=fingerprint(query,options):
                raise ValueError('retrieval_cursor_scope_mismatch')
            if not first and registry(k,s['prefix'])!=s['registry']:
                del self.snapshots[key]
                raise ValueError('retrieval_snapshot_changed')
            requested=options.get('limit',DEFAULT_ROWS); limit=min(requested,PAGE_ROWS)
            rows=[]; nbytes=0
            for row in s['rows'][offset:offset+limit]:
                count=size(row)
                if count>PAGE_BYTES: raise ValueError('retrieval_page_item_too_large')
                if nbytes+count>PAGE_BYTES: break
                rows.append(row); nbytes+=count
            if not first:
                verified=admitted_positions(k,[r['id'] for r in rows if r['currency']=='exact'])
                for r in rows:
                    if r['currency']!='exact': continue
                    current=verified.get(r['id'])
                    if current is None or current[2:]!=[r['kind'],r['source']['key'],r['source']['version']]:
                        del self.snapshots[key]
                        raise ValueError('retrieval_snapshot_changed')
            end=offset+len(rows); more=end<len(s['rows']); cursor=None
            if more:
                cursor=next((token for token,index in s['cursors'].items() if index==end),None)
                if cursor is None:
                    cursor=uuid4().hex; s['cursors'][cursor]=end
            data={**s['result'],'results':rows,'coverage':dict(s['result']['coverage']),
                  'rejected_leads':[r for r in rows if r['currency']!='exact']}
            total=data['coverage'].get('matching_positions',0)
            data['coverage'].update(returned_results=len(rows),results_truncated=end<total,
                                    rejected_positions=s['rejected_count'])
            data['pagination']={'state':'ready','offset':offset,'requested_limit':requested,'page_limit':limit,
                'matching_positions':total,'available_positions':len(s['rows']),'page_result_bytes':nbytes,
                'remaining_positions':len(s['rows'])-end,'has_more':more,'next_cursor':cursor,
                'snapshot_truncated':bool(s['result']['coverage'].get('results_truncated')) or len(s['rows'])<total,
                'snapshot_verified_at':s['at'],'cursor_ttl_seconds':TTL_SECONDS,
                'currency_basis':'original verified at snapshot creation; continuation checks admitted source versions and identities, not renewed provider access'}
            if not first: data['timings']={'snapshot_search':s['result'].get('timings',{}),'continuation_seconds':round(monotonic()-t,6)}
            return data
