"""Independent Ladybug native kit. No consumer Cypher interface."""
import fcntl, zlib
import argparse, ast, base64, csv, hashlib, io, json, math, os, re, sys, time
from pathlib import Path
from contextlib import contextmanager
from collections import Counter, defaultdict
from datetime import date, datetime, timezone
import ladybug as lb
import yaml
from native_observations import extract as parse, writer_units, PARSER, stable_observation, stable_unit, markdown_group
from native_bulk import execute, copy_table, NATIVE_SCHEMA
from compact_record import ITEM_SCHEMA, NAMES, SELECT, DDL, LEXICAL, pack, unpack, EDGE_SCHEMA, EDGE_NAMES, EDGE_SELECT, EDGE_DDL, pack_edge, unpack_edge
import pyarrow as pa

def dump(x): return json.dumps(x, ensure_ascii=False, sort_keys=True, separators=(',', ':'))
def sha(x): return hashlib.sha256(x if isinstance(x,bytes) else x.encode()).hexdigest()
def identity(authority,key,version,kind,unit):
    raw=json.dumps(["ukc/1",authority,key,version,kind,unit],ensure_ascii=False,separators=(',',':'))
    return "ukc:v1:"+sha(raw)
def words(x): return re.findall(r'\w+',x.casefold())
SPACE="ladybug-lexical-sha256-512-v1"
def vector(text):
    v=[0.0]*512
    for t in words(text):
        h=hashlib.sha256(t.encode()).digest(); v[int.from_bytes(h[:4],'big')%512]+=1 if h[4]&1 else -1
    norm=math.sqrt(sum(x*x for x in v))
    return [x/norm for x in v] if norm else None

class Kit:
    def __init__(self,db,root,authority,admin=False,wait_lock=False):
        self.retrieved=set(); self.root=Path(root).resolve(strict=True); self.authority=authority; self.admin=admin
        self.dbpath=Path(db).resolve()
        if self.dbpath.is_relative_to(self.root): raise ValueError('database must be outside source scope')
        self.dbpath.parent.mkdir(parents=True,exist_ok=True)
        self.lock=self.dbpath.with_suffix(self.dbpath.suffix+'.lock').open('a')
        try: fcntl.flock(self.lock,fcntl.LOCK_EX | (0 if wait_lock else fcntl.LOCK_NB))
        except BlockingIOError:
            self.lock.close()
            raise ValueError('database_busy: one Ladybug database owner at a time')
        self.journal=self.dbpath.with_suffix('.discoveries.jsonl')
        try:
            self.db=lb.Database(str(self.dbpath),buffer_pool_size=int(os.environ.get("JITK_LADYBUG_BUFFER_MB","1024"))*1024*1024,max_num_threads=2,checkpoint_threshold=128*1024*1024); self.c=lb.Connection(self.db)
        except BaseException:
            self.lock.close()
            raise
        for q in [
            'CREATE NODE TABLE IF NOT EXISTS JNative(id STRING PRIMARY KEY, sourceKey STRING, version STRING, payload STRING)',
            'CREATE NODE TABLE IF NOT EXISTS JNativeChunk(id STRING PRIMARY KEY, observationId STRING, ordinal INT64, payload STRING)',
            DDL,
            EDGE_DDL,
            'CREATE NODE TABLE IF NOT EXISTS JReceipt(sourceKey STRING PRIMARY KEY, version STRING, count INT64)',
            'CREATE NODE TABLE IF NOT EXISTS JUse(id STRING PRIMARY KEY, item STRING, cue STRING, day STRING)',
            'CREATE NODE TABLE IF NOT EXISTS JConfig(id STRING PRIMARY KEY, value STRING)',
        ]: self.q(q)
        binding=dump({'authority':authority,'root':str(self.root),'native_layout':'universal-0.23.1-typed-v2'})
        existing=self.q("MATCH (n:JConfig {id:'scope'}) RETURN n.value")
        if existing and existing!=[[binding]]:
            self.close(); raise ValueError('target scope mismatch')
        if not existing:
            if self.q('MATCH (n:JItem) RETURN count(n)')[0][0]:
                self.close(); raise ValueError('unbound existing kit requires explicit migration')
            self.q("CREATE (n:JConfig {id:'scope',value:$v})",v=binding)
    def close(self):
        try: self.c.close(); self.db.close()
        finally: self.lock.close()
    def q(self,query,**p):
        return execute(self.c, query, p or None)
    @contextmanager
    def tx(self):
        self.q('BEGIN TRANSACTION')
        try: yield
        except BaseException:
            try: self.q('ROLLBACK')
            except Exception: pass
            raise
        # A failed commit may already be durable. Never rollback/replay an
        # unknown outcome. Follow the native explicit checkpoint-only remedy.
        try: self.q('COMMIT')
        except RuntimeError as error:
            if 'Transaction committed successfully, but the checkpoint it requires failed' not in str(error):
                raise
            self.q('CHECKPOINT')
    def path(self,key):
        p=(self.root/key).resolve()
        if not p.is_relative_to(self.root): raise ValueError('source_inaccessible')
        return p
    def files(self,scope):
        p=self.path(scope)
        if p.is_file(): return [p]
        if not p.is_dir(): raise ValueError('source_inaccessible')
        return sorted(x for x in p.rglob('*') if x.is_file() and not x.is_symlink() and '.git' not in x.relative_to(self.root).parts)
    def key(self,p): return p.relative_to(self.root).as_posix()
    def unpack_row(self,row,cache):
        v=dict(zip(NAMES,row)); ref=v['nativeId']
        if ref not in cache:
            obs=self.read_observation(ref)
            units=[{'key':'source','kind':'source','native':{'parser':obs['parser']},'parent':None}]+writer_units(obs)
            ids=[identity(self.authority,v['sourceKey'],v['version'],u['kind'],u['key']) for u in units]
            native={u['key']:{'parser':obs['parser'],'value':u['native']} for u in units}
            observed=defaultdict(list)
            for i,u in enumerate(units[1:],1):
                parent=0 if u['parent'] is None else u['parent']+1
                observed[ids[parent]].append({'subject':ids[parent],'target':ids[i],'predicate':'contains','origin':'native-parser',
                    'qualification':'observed','evidence':{'source_version':v['version'],'child_key':u['key']},'order':i})
            cache[ref]=(native,observed)
        native,observed=cache[ref]
        return unpack(row,self.authority,native[v['unitKey']],observed.get(v['id'],[]))
    def get(self,id: str):
        rows=self.q('MATCH (n:JItem {id:$id}) RETURN '+SELECT,id=id)
        if not rows: raise ValueError('unknown_id')
        r=self.unpack_row(rows[0],{}); self.path(r['source']['key']); return r
    def records(self,scope='.',active=True):
        scope=self.key(self.path(scope))
        predicate='n.active=$active'
        params={'active':active}
        if scope!='.':
            predicate+=' AND (n.sourceKey=$key OR n.sourceKey STARTS WITH $prefix)'
            params.update(key=scope,prefix=scope+'/')
        rows=self.q('MATCH (n:JItem) WHERE '+predicate+' RETURN '+SELECT+' ORDER BY n.sourceKey',**params)
        cache={}; return [self.unpack_row(row,cache) for row in rows]
    def save(self,r,searchable=None):
        author=sha(dump({'kind':r['kind'],'values':r['values'],'native':stable_unit(r['native']['value'])}))
        machine=sha(dump(r.get('findings',[])))
        r['evolution']={'profile':'ladybug-logical-v1','author_sha256':author,'machine_sha256':machine,'logical_sha256':sha(dump([author,machine]))}
        row=pack(r,dump)
        setters=','.join('n.'+k+'=$'+k for k in NAMES if k!='id')
        self.q('MERGE (n:JItem {id:$id}) SET '+setters,**row)
    def search_text(self,r):
        return ' '.join([r['source']['key'],str(r['values'].get('name') or ''),r['values'].get('lexical',''),*(f['explanation']+' '+dump(f.get('structured_delta',{})) if 'structured_delta' in f else f['explanation'] for f in r.get('findings',[]) if f.get('status')!='unresolved')])
    def edge(self,e):
        row=pack_edge(e,dump,sha)
        setters=','.join('e.'+k+'=$'+k for k in EDGE_NAMES[3:])
        self.q('MATCH (a:JItem {id:$source}),(b:JItem {id:$target}) MERGE (a)-[e:JEdge {edgeKey:$edgeKey}]->(b) SET '+setters,**row)
    def make_records(self,key,raw,obs):
        version='sha256:'+sha(raw); source={'authority':self.authority,'key':key,'version':version}
        units=[{'key':'source','kind':'source','name':None,'span':[0,len(raw)],'native':{'parser':obs['parser']},'parent':None}]+writer_units(obs)
        # Native Tree-sitter field-name relationships identify the name node.
        # Read the source coordinates, not a second parser or heuristic.
        for u in units[1:]:
            native=u['native']
            if isinstance(native,dict) and native.get('field')=='name' and u['parent'] is not None and u['span']:
                a,b=u['span']
                units[u['parent']+1]['name']=raw[a:b].decode('utf-8',errors='replace')
        out=[]
        for u in units:
            id=identity(self.authority,key,version,u['kind'],u['key'])
            span=u['span']; body=raw[span[0]:span[1]] if span else None
            lex=body.decode('utf-8',errors='replace') if body is not None and obs['parser']!='opaque' else ''
            r={'schema':'ukc/1','id':id,'source':source,'kind':u['kind'],'unit_key':u['key'],'normalization':'ladybug-universal-v1',
            'location':{'status':'known' if span else 'unknown','unit':'utf8-byte' if obs['parser']!='opaque' else 'byte','span':span},
            'relations':[],'proximity':{'status':'unknown'},'values':{'name':u['name'],'lexical':lex},'native':{'parser':obs['parser'],'value':u['native'],'observation_id':identity(self.authority,key,version,'native','source')},
            'evidence':{'source_sha256':sha(raw),'span_sha256':sha(body) if body is not None else None},'lifecycle':{'touch':0},'findings':[]}
            out.append(r)
        for i,u in enumerate(units[1:],1):
            p=0 if u['parent'] is None else u['parent']+1
            out[p]['relations'].append({'subject':out[p]['id'],'target':out[i]['id'],'predicate':'contains','origin':'native-parser','qualification':'observed','evidence':{'source_version':version,'child_key':u['key']},'order':i})
        return out
    def store_observation(self,id,key,version,obs):
        self.store_observations([(id,key,version,obs)])
    def store_observations(self,observations):
        if not observations: return
        native=[]; chunks=[]; ids=[]
        for id,key,version,obs in observations:
            ids.append(id); payload=dump(obs)
            if len(payload.encode())>128*1024:
                encoded=base64.b64encode(zlib.compress(payload.encode(),level=6)).decode()
                parts=[encoded[i:i+65536] for i in range(0,len(encoded),65536)]
                chunks.extend(dict(id=id+':'+str(i),observationId=id,ordinal=i,payload=part) for i,part in enumerate(parts))
                payload=dump({'storage':'zlib-base64-chunks-v1','sha256':sha(payload),'count':len(parts)})
            native.append(dict(id=id,sourceKey=key,version=version,payload=payload))
        with self.tx():
            self.q('MATCH (c:JNativeChunk) WHERE c.observationId IN $ids DELETE c',ids=ids)
            self.q('MATCH (n:JNative) WHERE n.id IN $ids DELETE n',ids=ids)
            copy_table(self.c,'JNativeChunk',chunks,pa.schema([('id',pa.string()),('observationId',pa.string()),('ordinal',pa.int64()),('payload',pa.string())]))
            copy_table(self.c,'JNative',native,NATIVE_SCHEMA)
    def read_observation(self,id):
        rows=self.q('MATCH (n:JNative {id:$id}) RETURN n.payload',id=id)
        if not rows: raise ValueError('incomplete_native_payload')
        meta=json.loads(rows[0][0])
        if meta.get('storage')!='zlib-base64-chunks-v1': return meta
        parts=self.q('MATCH (c:JNativeChunk) WHERE c.observationId=$id RETURN c.ordinal,c.payload ORDER BY c.ordinal',id=id)
        if [x[0] for x in parts]!=list(range(meta['count'])): raise ValueError('incomplete_native_payload')
        try:
            raw=zlib.decompress(base64.b64decode(''.join(x[1] for x in parts),validate=True))
            if sha(raw)!=meta['sha256']: raise ValueError('corrupt_record')
            return json.loads(raw)
        except (ValueError,zlib.error,KeyError): raise ValueError('corrupt_record') from None
    def scan_one(self,p):
        return self.scan_batch([p])[0]
    def scan_batch(self,paths):
        """One bounded native emission and separate KP transaction.
        Source observations are unchanged; batch boundaries do not group knowledge.
        """
        results=[]; pending=[]
        for p in paths:
            key=self.key(p)
            try:
                raw=p.read_bytes(); version='sha256:'+sha(raw)
                receipt=self.q('MATCH (r:JReceipt {sourceKey:$k}) RETURN r.version,r.count',k=key)
                count=self.q('MATCH (n:JItem) WHERE n.sourceKey=$k AND n.version=$v AND n.active=true RETURN count(n)',k=key,v=version)[0][0]
                if receipt==[[version,count]] and count>0:
                    results.append({'key':key,'status':'unchanged','count':count}); continue
                obs=parse(raw,key); native_id=identity(self.authority,key,version,'native','source')
                pending.append((native_id,key,version,obs,raw))
            except Exception as e:
                results.append({'key':key,'status':'failed','error':str(e)})
        if not pending: return results
        # Only native admission belongs in this call. Any uncertain outcome
        # propagates; do not retry a native transaction blindly.
        self.store_observations([(id,key,version,obs) for id,key,version,obs,raw in pending])
        ready=[]
        for id,key,version,_,raw in pending:
            obs=self.read_observation(id)
            if obs['completion']!='complete':
                results.append({'key':key,'status':'failed','error':'universal extraction incomplete: '+str(obs['diagnostic'])})
                continue
            ready.append((key,version,self.make_records(key,raw,obs)))
        if not ready: return results
        keys=[k for k,v,r in ready]
        with self.tx():
            existing={row[0] for row in self.q('MATCH (n:JItem) WHERE n.sourceKey IN $keys RETURN n.id',keys=keys)}
            fresh=[]; edges=[]; all_ids=[]
            for key,version,records in ready:
                for r in records:
                    all_ids.append(r['id'])
                    if r['id'] in existing: continue
                    author=sha(dump({'kind':r['kind'],'values':r['values'],'native':stable_unit(r['native']['value'])}))
                    machine=sha(dump(r.get('findings',[])))
                    r['evolution']={'profile':'ladybug-logical-v1','author_sha256':author,'machine_sha256':machine,'logical_sha256':sha(dump([author,machine]))}
                    fresh.append(pack(r,dump))
                    for e in r['relations']:
                        edges.append(pack_edge(e,dump,sha))
            self.q('MATCH (n:JItem) WHERE n.sourceKey IN $keys SET n.active=false',keys=keys)
            copy_table(self.c,'JItem',fresh,ITEM_SCHEMA)
            copy_table(self.c,'JEdge',edges,EDGE_SCHEMA)
            # Native vectorized membership update; one explicit transaction.
            self.q('MATCH (n:JItem) WHERE n.id IN $ids SET n.active=true',ids=all_ids)
            for key,version,records in ready:
                self.q('MERGE (r:JReceipt {sourceKey:$k}) SET r.version=$v,r.count=$n',k=key,v=version,n=len(records))
        results.extend({'key':key,'status':'admitted','count':len(records)} for key,version,records in ready)
        return results
    def observed_edge_gaps(self,scope='.',contains_only=False):
        # Compare actual native endpoints and canonical payload, not node receipts.
        # Source observations in records are authoritative for deterministic topology.
        key=self.key(self.path(scope))
        rows=[(r['source']['key'],r) for r in self.records(scope)]
        edge_query='MATCH (a:JItem)-[e:JEdge]->(b:JItem) WHERE a.active=true AND b.active=true'
        edge_rows=self.q(edge_query+' RETURN '+EDGE_SELECT) if key=='.' else self.q(edge_query+' AND (a.sourceKey=$k OR a.sourceKey STARTS WITH $prefix) RETURN '+EDGE_SELECT,k=key,prefix=key+'/')
        actual=set()
        for row in edge_rows:
            try: actual.add((row[0],row[1],row[2],dump(unpack_edge(row,dump,sha))))
            except (ValueError,KeyError,TypeError): pass
        gaps=[]
        for source,record in rows:
            for edge in record['relations']:
                if edge['origin']!='native-parser' or contains_only and edge['predicate']!='contains': continue
                payload=dump(edge)
                if (edge['subject'],edge['target'],sha(payload),payload) not in actual:
                    gaps.append((source,edge))
        return gaps
    def repair_observed_edges(self,gaps):
        # Only repair current version-bound observations; never infer stale edges.
        current_versions={}
        records={i:(k,v) for i,k,v in self.q('MATCH (n:JItem) WHERE n.active=true RETURN n.id,n.sourceKey,n.version')}
        def current(i):
            if i not in records: return False
            key,version=records[i]
            if key not in current_versions:
                try: current_versions[key]='sha256:'+sha(self.path(key).read_bytes())
                except (OSError,ValueError): current_versions[key]=None
            return current_versions[key]==version
        for _,edge in gaps:
            if current(edge['subject']) and current(edge['target']):
                self.edge(edge)
                self.checkpoint_if_needed()
        self.checkpoint_if_needed(force=True)
    def reconcile_observed_edges(self,scope='.'):
        # A corpus admission returned missing persisted relationships; root cause unconfirmed.
        # Verify after checkpoint, repair only known current relations, then verify.
        gaps=self.observed_edge_gaps(scope)
        if gaps: self.repair_observed_edges(gaps)
        after=self.observed_edge_gaps(scope) if gaps else []
        return max(0,len(gaps)-len(after)),after
    def finalize_scan(self,results,scope='.'):
        # Complete the writer's observed cross-source links; no emitter readback.
        self.link_sources('.')
        return 0
    def checkpoint_if_needed(self,force=False):
        wal=self.dbpath.with_suffix(self.dbpath.suffix+'.wal')
        if force and wal.exists(): self.q('CHECKPOINT')
    def link_sources(self,scope):
        scopekey=self.key(self.path(scope)); roots={}
        for key,version in self.q('MATCH (r:JReceipt) RETURN r.sourceKey,r.version'):
            try:
                if 'sha256:'+sha(self.path(key).read_bytes())==version:
                    roots[key]=identity(self.authority,key,version,'source','source')
            except OSError: continue
        rows=self.q('MATCH (n:JItem) WHERE n.active=true AND n.hasLink=true RETURN '+SELECT+' ORDER BY n.sourceKey')
        cache={}
        updates=[]; obsolete=[]; edges=[]
        for row in rows:
            r=self.unpack_row(row,cache); key=r['source']['key']
            if scopekey!='.' and key!=scopekey and not key.startswith(scopekey+'/'): continue
            if key not in roots: continue
            event=r['native']['value'].get('event')
            start=event.get('Start') if isinstance(event,dict) else None
            link=start.get('Link') if isinstance(start,dict) else None
            href=link.get('dest_url') if isinstance(link,dict) else None
            if not href or '://' in href or href.startswith('#'): continue
            try: target_key=self.key(self.path(str(Path(key).parent/href.split('#')[0])))
            except ValueError: continue
            desired=None
            if target_key in roots:
                desired={'subject':r['id'],'target':roots[target_key],'predicate':'links_to','origin':'native-parser',
                    'qualification':'observed','evidence':{'href':href,'source_version':r['source']['version']}}
            previous=[e for e in r['relations'] if e['predicate']=='links_to' and e['origin']=='native-parser']
            removed=[e for e in previous if e!=desired]
            added=desired is not None and desired not in previous
            if removed or added:
                obsolete.extend(sha(dump(e)) for e in removed)
                r['relations']=[e for e in r['relations'] if e not in removed]
                if added:
                    r['relations'].append(desired)
                    edges.append(pack_edge(desired,dump,sha))
                updates.append(dict(id=r['id'],record=pack(r,dump)['record']))
        if not updates: return
        with self.tx():
            if obsolete: self.q('MATCH ()-[e:JEdge]->() WHERE e.edgeKey IN $keys DELETE e',keys=obsolete)
            self.q('UNWIND $rows AS row MATCH (n:JItem {id:row.id}) SET n.record=row.record',rows=updates)
            copy_table(self.c,'JEdge',edges,EDGE_SCHEMA)
    def scan(self,scope: str='.'):
        start=time.monotonic(); results=[]; batch=[]; source_bytes=0
        max_sources=16; max_source_bytes=2*1024*1024
        def flush():
            nonlocal batch,source_bytes
            if not batch: return
            rows=self.scan_batch(batch)
            results.extend(rows)
            if os.environ.get('JITK_SCAN_PROGRESS'):
                for r in rows: print(dump(r),file=sys.stderr,flush=True)
            batch=[];source_bytes=0
        for p in self.files(scope):
            size=p.stat().st_size
            if batch and (len(batch)>=max_sources or source_bytes+size>max_source_bytes): flush()
            batch.append(p);source_bytes+=size
        flush()
        repaired=self.finalize_scan(results,scope)
        return {'status':'partial' if any(r['status']=='failed' for r in results) else 'complete','results':results,'seconds':time.monotonic()-start,'llm_calls':0,'reconciled_observed_edges':repaired}
    def rescan(self,scope: str='.'):
        # Explicit deleted source locator can be reconciled without scanning an absent file.
        result=self.scan(scope) if self.path(scope).exists() else {'status':'complete','results':[],'seconds':0,'llm_calls':0}
        present={r['key'] for r in result['results']}
        missing={r['source']['key'] for r in self.records(scope) if r['source']['key'] not in present and not self.path(r['source']['key']).exists()}
        if missing:
            with self.tx():
                keys=sorted(missing)
                self.q('MATCH (n:JItem) WHERE n.sourceKey IN $keys SET n.active=false',keys=keys)
                self.q('MATCH (r:JReceipt) WHERE r.sourceKey IN $keys DELETE r',keys=keys)
        self.link_sources('.')
        active={r['id'] for r in self.records()}
        result['unresolved_findings']=[e['finding']['operation_id'] for e in self.events() if e['id'] not in active or any(ref['id'] not in active for ref in self.finding_refs(e['finding']))]
        for r in self.records():
            changed=False
            for f in r['findings']:
                if any(not self.current(ref['id']) for ref in self.finding_refs(f)) and f.get('status')!='unresolved':
                    f['status']='unresolved'; changed=True
            if changed:
                with self.tx():
                    # Historical accepted material is retained, not searchable as current.
                    for edge in r['relations']:
                        if edge['origin']=='accepted-discovery' and any(f.get('status')=='unresolved' and f['operation_id']==edge['evidence'].get('operation_id') for f in r['findings']):
                            self.q('MATCH (a:JItem)-[e:JEdge]->(b:JItem) WHERE e.edgeKey=$key DELETE e',key=sha(dump(edge)))
                    if r['proximity'].get('status')=='known': self.refresh(r)
                    else: self.save(r)
        return result
    def resolve(self,id: str):
        r=self.get(id); p=self.path(r['source']['key'])
        try: raw=p.read_bytes()
        except OSError: return {'status':'source_inaccessible'}
        if 'sha256:'+sha(raw)!=r['source']['version']: return {'status':'source_changed'}
        span=r['location']['span']
        if span is None: return {'status':'unresolved_location'}
        if not 0<=span[0]<=span[1]<=len(raw): return {'status':'corrupt_record'}
        b=raw[span[0]:span[1]]
        if sha(b)!=r['evidence']['span_sha256']: return {'status':'corrupt_record'}
        return {'status':'exact','bytes_base64':base64.b64encode(b).decode(),'text':b.decode('utf8',errors='replace'),'id':id}
    def retrieve(self,id: str,receipt: str):
        result=self.resolve(id)
        if result['status']=='exact' and receipt:
            self.retrieved.add((id,receipt))
        return result
    def reinforce(self,id: str,cue: str,receipt: str):
        if not cue.strip() or not receipt: raise ValueError('invalid observation')
        key=sha(dump([id,receipt]))
        existing=self.q('MATCH (n:JUse {id:$k}) RETURN n.cue',k=key)
        if existing:
            if existing!=[[cue]]: raise ValueError('duplicate_conflict')
            return {'status':'unchanged'}
        if (id,receipt) not in self.retrieved: raise ValueError('independent retrieval receipt required in this session')
        day=datetime.now(timezone.utc).date().isoformat()
        self.q('CREATE (n:JUse {id:$k,item:$i,cue:$c,day:$d})',k=key,i=id,c=cue,d=day)
        return {'status':'complete','day':day}
    def activation(self,cue: str,scoring_day: str|None=None,limit: int=20):
        if not cue.strip() or not 1<=limit<=100: raise ValueError('invalid activation')
        day=date.fromisoformat(scoring_day) if scoring_day else datetime.now(timezone.utc).date()
        q=Counter(words(cue)); scores={}
        for id,c,d,n in self.q('MATCH (u:JUse),(i:JItem) WHERE u.item=i.id AND i.active=true RETURN u.item,u.cue,u.day,count(u)'):
            elapsed=(day-date.fromisoformat(d)).days
            if elapsed<0: raise ValueError('future observation')
            scores.setdefault(id,{}).setdefault(c,[]).append((elapsed,n))
        out=[]
        for id,cues in scores.items():
            candidates=[]
            for c,observations in cues.items():
                cv=Counter(words(c)); dot=sum(q[t]*cv[t] for t in q)
                if dot:
                    sim=dot/math.sqrt(sum(n*n for n in q.values())*sum(n*n for n in cv.values()))
                    mass=sum(n/math.sqrt(1+d) for d,n in observations)
                    candidates.append((math.log(mass)+math.log(sim),c,sum(n for d,n in observations)))
            if candidates:
                score,c,count=max(candidates); out.append({'id':id,'score':score,'cue':c,'count':count,'location':self.get(id)['location']})
        return sorted(out,key=lambda r:(-r['score'],r['id']))[:limit]
    def reset_resonance(self,scope: str,confirm: str,ids=None):
        self.require_reset(confirm,'reset_resonance_ladybug')
        with self.tx():
            for r in self.records(scope):
                if ids is not None and r['id'] not in ids: continue
                self.q('MATCH (n:JUse) WHERE n.item=$i DELETE n',i=r['id'])
        selected={r['id'] for r in self.records(scope) if ids is None or r['id'] in ids}
        self.retrieved={pair for pair in self.retrieved if pair[0] not in selected}
        return {'status':'complete'}
    def neighbors(self,id: str):
        return [unpack_edge(row,dump,sha) for row in self.q('MATCH (a:JItem)-[e:JEdge]->(b:JItem) WHERE (a.id=$id OR b.id=$id) AND a.active=true AND b.active=true RETURN '+EDGE_SELECT,id=id)]
    def expected_observed_neighbors(self,id):
        target=self.get(id); key=target['source']['key']; cache={}
        rows=self.q('MATCH (n:JItem) WHERE n.active=true AND (n.sourceKey=$key OR n.record CONTAINS $id) RETURN '+SELECT,key=key,id=id)
        return [e for row in rows for e in self.unpack_row(row,cache)['relations'] if e['origin']=='native-parser' and id in (e['subject'],e['target'])]
    def search(self,query: str,method: str='lexical',limit: int=20):
        if not 1<=limit<=100: raise ValueError('invalid limit')
        if method=='vector':
            v=vector(query)
            if v is None: return []
            rows=self.q('MATCH (n:JItem) WHERE n.active=true AND n.vec IS NOT NULL RETURN n.id,array_cosine_similarity(n.vec,CAST($v AS FLOAT[512])) AS score ORDER BY score DESC LIMIT $limit',v=v,limit=limit)
            return [{'id':i,'score':s,'method':method,'currency':self.resolve(i)['status']} for i,s in rows if s>0]
        if method not in ('lexical','exact','location'): raise ValueError('unsupported_method')
        if method=='exact':
            return [{'id':r['id'],'method':method,'currency':self.resolve(r['id'])['status']} for r in self.exact_matches(query)[:limit]]
        rows=self.q('MATCH (n:JItem) WHERE n.active=true AND '+('n.sourceKey=$q' if method=='location' else LEXICAL)+' RETURN n.id LIMIT $l',q=query,l=limit)
        return [{'id':i,'method':method,'currency':self.resolve(i)['status']} for i, in rows]
    def exact_matches(self,query):
        rows=self.q('MATCH (n:JItem) WHERE n.active=true AND (n.id=$q OR n.sourceKey=$q OR n.name=$q) RETURN '+SELECT+' ORDER BY n.sourceKey',q=query)
        cache={}; return [self.unpack_row(row,cache) for row in rows]
    def admission_coverage(self):
        expected={self.key(p):p for p in self.files('.')}
        admitted={k:(v,n) for k,v,n in self.q('MATCH (r:JReceipt) RETURN r.sourceKey,r.version,r.count')}
        active_counts=dict(self.q('MATCH (n:JItem) WHERE n.active=true RETURN n.sourceKey,count(n)'))
        common=expected.keys() & admitted.keys()
        stale=unavailable=0
        for key in common:
            try: stale+=('sha256:'+sha(expected[key].read_bytes())!=admitted[key][0])
            except OSError: unavailable+=1
        return {'expected_sources':len(expected),'admitted_sources':len(common),'missing_sources':len(expected.keys()-admitted.keys()),'absent_sources':len(admitted.keys()-expected.keys()),'stale_sources':stale,'unavailable_sources':unavailable,'count_mismatch_sources':sum(active_counts.get(k,0)!=admitted[k][1] for k in common)}
    def count_matches(self,query,method):
        if method=='exact':
            return len(self.exact_matches(query))
        if method=='vector':
            v=vector(query)
            if v is None: return 0
            return self.q('MATCH (n:JItem) WHERE n.active=true AND n.vec IS NOT NULL AND array_cosine_similarity(n.vec,CAST($v AS FLOAT[512]))>0 RETURN count(DISTINCT n.id)',v=v)[0][0]
        if method not in ('lexical','location'): raise ValueError('unsupported_method')
        condition='n.sourceKey=$q' if method=='location' else LEXICAL
        return self.q('MATCH (n:JItem) WHERE n.active=true AND '+condition+' RETURN count(DISTINCT n.id)',q=query)[0][0]
    def refresh(self,r):
        text=self.search_text(r); v=vector(text)
        r['proximity']={'status':'known' if v else 'unknown','space':SPACE,'dimensions':512,'encoder':'sha256 signed counts; Unicode casefold word runs; L2; float32 storage','input_sha256':sha(text),'vector':v}
        if r['lifecycle']['touch']==0: r['lifecycle']['touch']=1
        self.save(r)
        self.q('MATCH (n:JItem {id:$id}) SET n.vec=CAST($v AS FLOAT[512])',id=r['id'],v=v)
    def enrich_deterministic(self,id: str):
        r=self.get(id)
        if self.resolve(id)['status']!='exact': return {'status':'unresolved_location'}
        if r['lifecycle']['touch']>=3: return {'status':'unchanged','reason':'frozen'}
        edge=None
        if r['kind']=='markdown_event':
            ordinal=int(r['unit_key'].split('/')[0])
            parent=markdown_group(self.read_observation(r['native']['observation_id']),ordinal)
            if parent is not None:
                source=r['source']
                target=identity(self.authority,source['key'],source['version'],'markdown_event',f'{parent}/event')
                if target!=id:
                    candidate={'subject':id,'target':target,'predicate':'part_of','origin':'deterministic-enrichment',
                        'qualification':'derived','evidence':{'source_version':source['version'],'start_event':parent,'member_event':ordinal}}
                    if candidate not in r['relations']: edge=candidate
        if not edge and r['proximity'].get('input_sha256')==sha(self.search_text(r)) and self.vector_ok(r):
            return {'status':'unchanged'}
        with self.tx():
            if edge:
                r['relations'].append(edge); self.edge(edge)
            self.refresh(r)
        return {'status':'complete','id':id,'touch':r['lifecycle']['touch'],'llm_calls':0}
    def journal_state(self):
        if not self.journal.exists(): return {},{}
        pending={}; committed={}
        for line in self.journal.read_text().splitlines():
            if not line: continue
            e=json.loads(line)
            if 'finding' in e:
                op=e['finding']['operation_id']
                if op in pending or op in committed: raise ValueError('duplicate journal intent')
                pending[op]=e
            elif 'commit' in e:
                op=e['commit']
                if op not in pending: raise ValueError('orphan journal commit')
                committed[op]=pending.pop(op)
            elif 'abort' in e:
                op=e['abort']
                if op not in pending: raise ValueError('orphan journal abort')
                pending.pop(op)
            else: raise ValueError('unknown journal entry')
        return pending,committed
    def events(self):
        pending,committed=self.journal_state()
        if pending: raise ValueError('unresolved journal transaction; inspect native state before reset or retry')
        return list(committed.values())
    def reconcile_journal(self):
        if not self.admin: raise PermissionError('admin required')
        pending,_=self.journal_state()
        result=[]
        for op,e in pending.items():
            try: r=self.get(e['id'])
            except ValueError: raise ValueError('unknown native outcome; original record unavailable')
            accepted=e['finding'] in r['findings']
            marker={'commit' if accepted else 'abort':op}
            self.append_event(marker); result.append(marker)
        return {'status':'complete','reconciled':result}
    def append_event(self,event):
        with self.journal.open('a') as stream:
            stream.write(dump(event)+'\n'); stream.flush(); os.fsync(stream.fileno())
    @staticmethod
    def finding_refs(f):
        return f.get('evidence_refs') or [{'id':f['evidence_id'],'qualification':f['qualification'],'quote':f['evidence_quote']}]
    def current(self,id):
        rows=self.q('MATCH (n:JItem {id:$i}) RETURN n.active',i=id)
        return bool(rows and rows[0][0]) and self.resolve(id)['status']=='exact'
    def validate_finding(self,id,expected_version,f):
        if not f['explanation'].strip() or f['explanation'].rstrip().endswith('?') or f['category'] not in ('discovery','critical_insight','investigation') or not f['operation_id']: raise ValueError('unqualified_relation')
        r=self.get(id)
        if r['source']['version']!=expected_version or not self.current(id): raise ValueError('version_conflict')
        refs=self.finding_refs(f)
        if not refs: raise ValueError('unqualified_relation')
        for e in refs:
            if not e['quote'].strip() or not e['qualification'].strip(): raise ValueError('unqualified_relation')
            if not self.current(e['id']): raise ValueError('version_conflict')
            if e['quote'] not in self.resolve(e['id'])['text']: raise ValueError('unqualified_relation')
        structured=f.get('structured_delta',{})
        for relation in structured.get('relationships',[]):
            if relation['subject']!=id or not self.current(relation['target']): raise ValueError('unqualified_relation')
            if relation['target'] not in {e['id'] for e in refs}: raise ValueError('unqualified_relation')
        return r
    def finding_edges(self,id,version,f):
        refs=self.finding_refs(f); result=[]
        for e in refs:
            other=self.get(e['id'])
            result.append({'subject':id,'target':e['id'],'predicate':'derived_from','origin':'accepted-discovery','qualification':e['qualification'],'evidence':{'source_version':version,'reference_version':other['source']['version'],'operation_id':f['operation_id']}})
        for relation in f.get('structured_delta',{}).get('relationships',[]):
            target=relation['target']
            result.append({'subject':id,'target':target,'predicate':relation['predicate'],'origin':'accepted-discovery','qualification':relation['qualification'],'evidence':{'source_version':version,'reference_version':self.get(target)['source']['version'],'operation_id':f['operation_id'],'references':refs}})
        return result
    def enrich(self,id: str,expected_version: str,category: str,explanation: str,evidence_id: str,operation_id: str,qualification: str='',evidence_quote: str=''):
        f={'evidence_quote':evidence_quote,'category':category,'explanation':explanation,'evidence_id':evidence_id,'operation_id':operation_id,'qualification':qualification,'actor':os.environ.get('JITK_ACTOR','local-process')}
        return self.accept_finding(id,expected_version,f)
    def enrich_delta(self,id,expected_version,delta,evidence,operation_id):
        e=evidence[0]
        f={'evidence_quote':e['quote'],'category':delta['category'],'explanation':delta['explanation'],'evidence_id':e['id'],'operation_id':operation_id,'qualification':e['qualification'],'actor':os.environ.get('JITK_ACTOR','local-process')}
        if len(evidence)>1: f['evidence_refs']=evidence
        if any(k in delta for k in ('facts','relationships','investigation')):
            f['structured_delta']={k:delta[k] for k in ('facts','relationships','investigation') if k in delta}
        return self.accept_finding(id,expected_version,f)
    def accept_finding(self,id,expected_version,f):
        events=self.events()
        r=self.validate_finding(id,expected_version,f)
        op=f['operation_id']
        for x in r['findings']:
            if x['operation_id']==op:
                if {k:v for k,v in x.items() if k!='status'}!=f: raise ValueError('duplicate_conflict')
                return {'status':'unchanged','finding':x}
            if x['explanation']==f['explanation'] and x['evidence_id']==f['evidence_id']:
                comparable=lambda v:{k:item for k,item in v.items() if k not in ('operation_id','status','actor')}
                if comparable(x)!=comparable(f): raise ValueError('duplicate_conflict')
                return {'status':'unchanged','finding':x}
        if r['lifecycle']['touch']>=3: raise ValueError('frozen')
        event={'id':id,'version':expected_version,'finding':f}
        existing=[e for e in events if e['finding']['operation_id']==op]
        if existing and existing!=[event]: raise ValueError('duplicate_conflict')
        durable=[e['finding'] for e in events if e['id']==id and e['version']==expected_version]
        if not existing and any(x['operation_id'] not in {y['operation_id'] for y in r['findings']} for x in durable):
            raise ValueError('version_conflict')
        if not existing: self.append_event(event)
        with self.tx():
            r['findings'].append(f)
            for edge in self.finding_edges(id,expected_version,f):
                if edge not in r['relations']: r['relations'].append(edge); self.edge(edge)
            r['lifecycle']['touch']=max(2,r['lifecycle']['touch']+1); self.refresh(r)
        if not existing: self.append_event({'commit':op})
        return {'status':'complete','touch':r['lifecycle']['touch'],'id':id,'finding':f}
    @staticmethod
    def vector_matches(r,actual):
        expected=r['proximity'].get('vector')
        return (actual is None if expected is None else actual is not None and len(actual)==len(expected) and all(abs(a-b)<1e-6 for a,b in zip(actual,expected)))
    def vector_ok(self,r):
        actual=self.q('MATCH (n:JItem {id:$id}) RETURN n.vec',id=r['id'])[0][0]
        return self.vector_matches(r,actual)
    def audit_snapshot(self):
        rows=self.q('MATCH (n:JItem) WHERE n.active=true RETURN '+SELECT+',n.vec ORDER BY n.sourceKey')
        records={}; vectors={}; problems=[]; source_keys={}
        cache={}
        for row in rows:
            id,key=row[:2]; vec=row[-1]
            source_keys[id]=key
            try:
                r=self.unpack_row(row[:-1],cache)
                if not isinstance(r,dict) or r.get('id')!=id or not {'source','location','relations','proximity','evidence','native','findings'}<=r.keys():
                    raise ValueError('invalid record shape')
                records[id]=r; vectors[id]=vec
            except (ValueError,TypeError,KeyError):
                problems.append({'id':id,'source_key':key,'issue':'native_payload_mismatch'})
        links=defaultdict(set)
        declared={i:{dump(e) for e in r['relations']} for i,r in records.items()}
        for row in self.q('MATCH (a:JItem)-[e:JEdge]->(b:JItem) WHERE a.active=true AND b.active=true RETURN '+EDGE_SELECT):
            a,b=row[:2]
            try:
                parsed=unpack_edge(row,dump,sha)
                if not isinstance(parsed,dict) or parsed.get('subject')!=a or parsed.get('target')!=b:
                    raise ValueError('invalid edge endpoints')
                canonical=dump(parsed)
                if canonical in links[a]:
                    problems.append({'id':a,'target':b,'source_key':source_keys.get(a),'issue':'duplicate_edge'})
                if a in records and canonical not in declared[a]:
                    problems.append({'id':a,'target':b,'source_key':source_keys.get(a),'issue':'unexpected_edge'})
                links[a].add(canonical);links[b].add(canonical)
            except (ValueError,TypeError):
                problems.append({'id':a,'target':b,'source_key':source_keys.get(a),'issue':'corrupt_edge_payload'})
        return {'records':records,'vectors':vectors,'links':links,'raw':{},'problems':problems,'source_keys':source_keys}
    def snapshot_state(self,r,snapshot):
        key=r['source']['key']; rawcache=snapshot['raw']
        if key not in rawcache:
            try:
                raw=self.path(key).read_bytes();rawcache[key]=(raw,'sha256:'+sha(raw))
            except (OSError,ValueError):rawcache[key]=(None,None)
        raw,version=rawcache[key]
        if raw is None:return 'source_inaccessible'
        if version!=r['source']['version']:return 'source_changed'
        span=r['location']['span']
        if span is None:return 'unresolved_location'
        start,end=span
        if not 0<=start<=end<=len(raw) or sha(raw[start:end])!=r['evidence']['span_sha256']:return 'corrupt_record'
        return 'exact'
    def maintain(self,scope: str='.',apply: bool=False):
        if apply and not self.admin: raise PermissionError('admin required')
        issues=[]; snapshot=self.audit_snapshot(); key=self.key(self.path(scope))
        selected=lambda source: key=='.' or source==key or isinstance(source,str) and source.startswith(key+'/')
        records=[r for r in snapshot['records'].values() if selected(r['source']['key'])]
        issues.extend(p for p in snapshot['problems'] if selected(p.get('source_key')))
        record_count=sum(selected(source) for source in snapshot['source_keys'].values())
        try: self.events()
        except ValueError as e: issues.append({'issue':'journal_pending','detail':str(e)})
        verification_cache={}; already=set(); edge_repairs=[]; vector_repairs=[]
        for r in records:
            id=r['id']; state=self.snapshot_state(r,snapshot)
            if state not in ('exact','unresolved_location'): issues.append({'id':id,'issue':state})
            if not self.vector_matches(r,snapshot['vectors'][id]):
                issues.append({'id':id,'issue':'missing_or_invalid_vector'})
                if apply and state=='exact':
                    vector_repairs.append((id,r['proximity'].get('vector')))
            actual=snapshot['links'][id]
            for edge in r['relations']:
                if dump(edge) not in actual:
                    if edge['origin']=='accepted-discovery' and (any(f['operation_id']==edge['evidence'].get('operation_id') and any(not self.current(ref['id']) for ref in self.finding_refs(f)) for f in r['findings']) or not self.current(edge['target']) or edge['evidence'].get('reference_version')!=self.get(edge['target'])['source']['version']):
                        issues.append({'id':id,'issue':'unresolved_discovery_evidence','edge':edge})
                        continue
                    issues.append({'id':id,'issue':'missing_edge','edge':edge})
                    if apply and state=='exact' and not snapshot['problems']:
                        edge_repairs.append(pack_edge(edge,dump,sha))
        already={(x.get('id'),x['issue']) for x in issues}
        for r in records:
            for issue in self.verify_record(r['id'],verification_cache,snapshot):
                if (r['id'],issue) not in already: issues.append({'id':r['id'],'issue':issue});already.add((r['id'],issue))
        if apply:
            if edge_repairs or vector_repairs:
                with self.tx():
                    copy_table(self.c,'JEdge',edge_repairs,EDGE_SCHEMA)
                    # Use native vector-array updates in one transaction.
                    for id,v in vector_repairs:
                        self.q('MATCH (n:JItem {id:$id}) SET n.vec=CAST($v AS FLOAT[512])',id=id,v=v)
            self.checkpoint_if_needed(force=True)
            return {'before':issues,'after':self.maintain(scope)['issues']}
        return {'target':'ladybug','scope':scope,'checked_at':datetime.now(timezone.utc).isoformat(),'records':record_count,'issues':issues,'health':'issues' if issues else 'ok'}
    def status(self,scope: str='.'):
        result=self.maintain(scope)
        result['native_storage']={'disk':self.q('CALL disk_size_info() RETURN *'),'free_space':self.q('CALL fsm_info() RETURN *')}
        return result
    def list_projects(self): return {'authority':self.authority,'root':str(self.root),'target':'ladybug'}
    def require_reset(self,confirm,operation):
        if not self.admin or confirm!=operation: raise PermissionError('explicit admin and matching confirmation required')
    def reset_enrichment(self,scope: str,confirm: str,ids=None):
        self.require_reset(confirm,'reset_enrichment_ladybug')
        rows=[]; edges=[]
        for r in self.records(scope):
            if ids is not None and r['id'] not in ids: continue
            removed=[e for e in r['relations'] if e['origin'] in ('accepted-discovery','deterministic-enrichment')]
            if not removed and r['lifecycle']['touch']==0 and not r['findings'] and r['proximity']=={'status':'unknown'}: continue
            edges.extend(sha(dump(e)) for e in removed)
            r['relations']=[e for e in r['relations'] if e not in removed]
            r['findings']=[]; r['proximity']={'status':'unknown'}; r['lifecycle']={'touch':0}
            author=r['evolution']['author_sha256']; machine=sha(dump([])); logical=sha(dump([author,machine]))
            r['evolution'].update(machine_sha256=machine,logical_sha256=logical)
            p=pack(r,dump)
            rows.append(dict(id=p['id'],record=p['record'],machineHash=machine,logicalHash=logical))
        if rows:
            with self.tx():
                if edges: self.q('MATCH ()-[e:JEdge]->() WHERE e.edgeKey IN $keys DELETE e',keys=edges)
                self.q("UNWIND $rows AS row MATCH (n:JItem {id:row.id}) SET n.record=row.record,n.machineHash=row.machineHash,n.logicalHash=row.logicalHash,n.touch=0,n.vec=NULL,n.searchable=''",rows=rows)
        return {'status':'complete','durable_findings_retained':True}
    def reset_all(self,scope: str,confirm: str):
        return self._reset_all(scope,confirm,False)
    def _reset_all(self,scope,confirm,_preserve_use):
        self.require_reset(confirm,'reset_all_ladybug'); self.events()
        scopekey=self.key(self.path(scope))
        where='' if scopekey=='.' else ' WHERE n.sourceKey=$key OR n.sourceKey STARTS WITH $prefix'
        params={} if not where else {'key':scopekey,'prefix':scopekey+'/'}
        with self.tx():
            ids=[i for i, in self.q('MATCH (n:JItem)'+where+' RETURN n.id',**params)]
            observations=[i for i, in self.q('MATCH (n:JNative)'+where+' RETURN n.id',**params)]
            if ids and not _preserve_use:
                self.q('MATCH (n:JUse) WHERE n.item IN $ids DELETE n',ids=ids)
            selected=set(ids); self.retrieved={pair for pair in self.retrieved if pair[0] not in selected}
            self.q('MATCH (n:JItem)'+where+' DETACH DELETE n',**params)
            if observations: self.q('MATCH (n:JNativeChunk) WHERE n.observationId IN $ids DELETE n',ids=observations)
            self.q('MATCH (n:JNative)'+where+' DELETE n',**params)
            self.q('MATCH (n:JReceipt)'+where+' DELETE n',**params)
        return {'status':'complete','durable_findings_retained':True}
    def reset_knowledge(self,scope: str,confirm: str):
        return self.reset_knowledge_many([scope],confirm)
    def reset_knowledge_many(self,scopes,confirm):
        self.require_reset(confirm,'reset_knowledge_ladybug')
        events=self.events()
        old_ids={r['id'] for scope in scopes for r in self.records(scope)}
        # Clear all selected sources before rebuilding any, so cross-source
        # discovery edges are not deleted by a later source reset.
        for scope in scopes: self._reset_all(scope,'reset_all_ladybug',True)
        results=[]; seconds=0
        for scope in scopes:
            receipt=self.scan(scope); results.extend(receipt['results']); seconds+=receipt['seconds']
        result={'status':'partial' if any(r['status']=='failed' for r in results) else 'complete','results':results,'seconds':seconds,'llm_calls':0}
        unresolved=[]
        ids={r['id'] for scope in scopes for r in self.records(scope)}
        for event in events:
            if event['id'] not in ids:
                if event['id'] in old_ids: unresolved.append(event['id'])
                continue
            f=event['finding']
            try: self.accept_finding(event['id'],event['version'],f)
            except Exception as e: unresolved.append(str(e))
        # Existing records outside the selection retain their accepted edges.
        # Re-materialize only recorded, current evidence links to rebuilt IDs.
        active={r['id'] for r in self.records()}
        for r in self.records():
            if r['id'] in ids: continue
            for edge in r['relations']:
                if edge['target'] in old_ids and edge['target'] not in ids:
                    unresolved.append(edge['target'])
                if edge['target'] in ids and edge['target'] in active and self.resolve(r['id'])['status']=='exact' and self.resolve(edge['target'])['status']=='exact':
                    if edge not in self.neighbors(r['id']): self.edge(edge)
        return {'scan':result,'unresolved_findings':sorted(set(unresolved))}
    def native_observation(self,id: str):
        r=self.get(id)
        return self.read_observation(r['native']['observation_id'])
    def verify(self,scope: str='.'):
        return self.maintain(scope)
    def capabilities(self):
        return {'target':'ladybug','runtime':'ladybug 0.23.1','extractor':PARSER,'vector_space':SPACE,'unsupported':['full universal Rust scanner fidelity verification','markdown observed links and touch-1 grouping verification','schema reset','cross-version finding relocation','OKF import','native HNSW extension','complete resonance conformance']}
    def verify_record(self,id,cache=None,snapshot=None):
        r=snapshot['records'][id] if snapshot is not None else self.get(id); issues=[]
        status=self.snapshot_state(r,snapshot) if snapshot is not None else self.resolve(id)['status']
        if snapshot is None:
            rows=self.q('MATCH (n:JItem {id:$id}) RETURN n.active',id=id)
            if not rows or not rows[0][0]: issues.append('inactive_record')
        if status not in ('exact','unresolved_location'): return issues+[status]
        if cache is None: cache={}
        key=(r['source']['key'],r['source']['version'])
        if key not in cache:
            raw=snapshot['raw'][key[0]][0] if snapshot is not None else self.path(r['source']['key']).read_bytes()
            obs=parse(raw,r['source']['key'])
            try:
                stored=self.read_observation(r['native']['observation_id'])
                native_matches=stable_observation(obs)==stable_observation(stored)
                expected=self.make_records(r['source']['key'],raw,stored) if native_matches else self.make_records(r['source']['key'],raw,obs)
            except (ValueError,KeyError,TypeError,AttributeError):
                native_matches=False; expected=self.make_records(r['source']['key'],raw,obs)
            cache[key]=(native_matches,{x['id']:x for x in expected})
        native_matches,expected_records=cache[key]
        if not native_matches: issues.append('native_payload_mismatch')
        expected=expected_records.get(id)
        if expected is None: return issues+['invalid_identity']
        for field in ('schema','id','source','kind','unit_key','normalization','location','values','native','evidence'):
            if r.get(field)!=expected.get(field): issues.append('record_field_mismatch:'+field)
        actual_edges=snapshot['links'][id] if snapshot is not None else {dump(e) for e in self.neighbors(id)}
        stored_edges={dump(e) for e in r['relations']}
        for edge in expected['relations']:
            if dump(edge) not in stored_edges or dump(edge) not in actual_edges: issues.append('missing_observed_edge')
        for f in r['findings']:
            if f.get('status')=='unresolved':
                issues.append('unresolved_discovery_evidence'); continue
            try:
                self.validate_finding(id,r['source']['version'],f)
                if any(dump(e) not in stored_edges or dump(e) not in actual_edges for e in self.finding_edges(id,r['source']['version'],f)): issues.append('missing_discovery_edge')
            except (ValueError,KeyError): issues.append('unresolved_discovery_evidence')
        for edge in r['relations']:
            if edge['subject']!=id: issues.append('relation_subject_mismatch')
            try:
                other=snapshot['records'].get(edge['target']) if snapshot is not None else self.get(edge['target'])
                if other is None: raise ValueError('unknown_id')
                if edge.get('evidence',{}).get('reference_version') not in (None,other['source']['version']): issues.append('relation_version_mismatch')
                if dump(edge) not in actual_edges: issues.append('missing_edge')
            except ValueError: issues.append('unresolved_relation')
        if r['proximity'].get('status')=='known':
            text=self.search_text(r)
            if r['proximity'].get('space')!=SPACE or r['proximity'].get('input_sha256')!=sha(text) or r['proximity'].get('vector')!=vector(text): issues.append('vector_profile_mismatch')
        if not (self.vector_matches(r,snapshot['vectors'][id]) if snapshot is not None else self.vector_ok(r)): issues.append('missing_or_invalid_vector')
        return sorted(set(issues))
    def export_okf(self,id: str):
        r=self.get(id)
        # JSON is a YAML 1.2 core-schema mapping. Deterministic unique keys,
        # no YAML aliases, coercions or custom tags.
        return '---\n'+dump({'type':'SourceUnit','x-ukc':r})+'\n---\n'
    def export_asset(self,id):
        r=self.get(id)
        issues=self.verify_record(id)
        if issues: raise ValueError('corrupt_record' if any(x not in ('source_changed','source_inaccessible','inactive_record','unresolved_discovery_evidence') for x in issues) else issues[0])
        raw=self.path(r['source']['key']).read_bytes()
        obs=self.native_observation(id)
        obj_hash=id.split(':')[-1]
        concept='concepts/'+obj_hash+'.md'
        source='assets/'+sha(raw)+'.bin'
        native='assets/'+sha(dump(obs))+'.json'
        md='---\n'+dump({'type':'SourceUnit','x-ukc':r,'sources':[{'resource':'/'+source}],'x-ladybug-native':'/'+native})+'\n---\n'
        bundle={'index.md':'---\n'+dump({'okf_version':'0.3'})+'\n---\n\n# Knowledge\n\n* [Source unit]('+concept+') - Source-backed knowledge position\n',concept:md,source:base64.b64encode(raw).decode(),native:dump(obs)}
        original=self.resolve(id)
        asset={'id':id,'format':'OKF 0.3','content':md,'native_payload':obs,'source':r['source'],'original_span_base64':original.get('bytes_base64'),'integrity':r['evidence'],'bundle':{'root':'index.md','concept':concept,'source_asset':source,'native_asset':native,'files':bundle,'binary_encoding':'base64'}}
        self.validate_okf_asset(asset)
        return asset
    @staticmethod
    def validate_okf_asset(asset):
        b=asset['bundle']; files=b['files']
        def frontmatter(s):
            lines=s.splitlines()
            if not lines or lines[0]!='---' or '---' not in lines[1:]: raise ValueError('corrupt_record')
            value=yaml.safe_load('\n'.join(lines[1:lines.index('---',1)]))
            if not isinstance(value,dict): raise ValueError('corrupt_record')
            return value
        meta=frontmatter(files[b['root']]); concept=frontmatter(files[b['concept']])
        if meta.get('okf_version')!='0.3' or not isinstance(concept.get('type'),str) or not concept['type']: raise ValueError('corrupt_record')
        r=concept['x-ukc']; raw=base64.b64decode(files[b['source_asset']],validate=True); obs=json.loads(files[b['native_asset']])
        if concept['sources']!=[{'resource':'/'+b['source_asset']}] or concept['x-ladybug-native']!='/'+b['native_asset']: raise ValueError('corrupt_record')
        if r['id']!=asset['id'] or r['id']!=identity(r['source']['authority'],r['source']['key'],r['source']['version'],r['kind'],r['unit_key']) or r['evidence']!=asset['integrity'] or r['source']!=asset['source'] or r['evidence']['source_sha256']!=sha(raw) or files[b['concept']]!=asset['content'] or b['concept'] not in files[b['root']] or r['schema']!='ukc/1' or r['source']['version']!='sha256:'+sha(raw) or obs!=asset['native_payload']: raise ValueError('corrupt_record')
        if r['location']['span'] is not None:
            start,end=r['location']['span']
            if not 0<=start<=end<=len(raw) or sha(raw[start:end])!=r['evidence']['span_sha256'] or base64.b64decode(asset['original_span_base64'],validate=True)!=raw[start:end]: raise ValueError('corrupt_record')
        return r
    def reset_schema(self): return {'status':'unsupported','reason':'preserve existing schema; administrative deployment not implemented'}

OPERATIONS=['scan','rescan','get','resolve','neighbors','search','enrich_deterministic','enrich','maintain','status','list_projects','reset_enrichment','reset_all','reset_knowledge','reset_schema','capabilities','export_okf','retrieve','reinforce','activation','reset_resonance','native_observation','verify','reconcile_journal']
def cooperative_scan(db,root,authority,admin,scope='.'):
    """One native owner at a time; publish each source before the next opens.
    No secondary server/store. A pending consumer can read between sources.
    """
    start=time.monotonic(); results=[]
    k=Kit(db,root,authority,admin,wait_lock=True)
    try: sources=[k.key(p) for p in k.files(scope)]
    finally: k.close()
    for key in sources:
        k=Kit(db,root,authority,admin,wait_lock=True)
        try:
            try: result=k.scan_one(k.path(key))
            except Exception as e: result={'key':key,'status':'failed','error':str(e)}
            results.append(result)
        finally: k.close()
        # A receipt is visible after the owning database closes, before the
        # next source opens. Waiting CLI readers can acquire the same lock.
        if os.environ.get('JITK_SCAN_PROGRESS'): print(dump(result),file=sys.stderr,flush=True)
    k=Kit(db,root,authority,admin,wait_lock=True)
    try:
        repaired=k.finalize_scan(results,scope)
    finally: k.close()
    return {'status':'partial' if any(r['status']=='failed' for r in results) else 'complete','results':results,'seconds':time.monotonic()-start,'llm_calls':0,'reconciled_observed_edges':repaired}
def main():
    p=argparse.ArgumentParser(); p.add_argument('--db',required=True); p.add_argument('--root',required=True); p.add_argument('--authority',required=True); p.add_argument('--admin',action='store_true'); p.add_argument('--cooperative',action='store_true',help='release native owner after each scanned source'); p.add_argument('--wait-lock',action='store_true',help='wait for current native owner'); p.add_argument('operation'); p.add_argument('args',nargs='?',default='{}'); a=p.parse_args()
    legacy_op=a.operation.removesuffix('_ladybug')
    legacy_admin={'scan','rescan','enrich_deterministic','reset_enrichment','reset_all','reset_knowledge','reset_schema','reset_resonance','reconcile_journal'}
    if legacy_op in legacy_admin and not a.admin:
        print(json.dumps({'status':'blocked','code':'unauthorized','message':'Administrative execution context required'})); return
    if a.cooperative:
        if legacy_op!='scan': p.error('--cooperative applies to the standalone scan operation')
        print(json.dumps(cooperative_scan(a.db,a.root,a.authority,a.admin,**json.loads(a.args)),ensure_ascii=False)); return
    try: kit=Kit(a.db,a.root,a.authority,a.admin,wait_lock=a.wait_lock)
    except ValueError as e:
        if str(e).startswith('database_busy:'):
            if a.operation=='mcp':
                print(str(e),file=sys.stderr); raise SystemExit(1)
            print(json.dumps({'status':'blocked','code':'database_busy','message':str(e)})); return
        raise
    except RuntimeError as e:
        if a.operation=='mcp':
            print('native database unavailable: '+str(e),file=sys.stderr); raise SystemExit(1)
        print(json.dumps({'status':'failed','code':'native_failure','message':'Native database open failed; preserve source and discovery journal, reconstruct derived projection','detail':str(e)})); return
    try:
        if a.operation in ('request','session'):
            from mcp_seam import Seam
            seam=Seam(kit)
            lines=sys.stdin if a.operation=='session' else [a.args]
            for line in lines:
                try:
                    request=json.loads(line)
                    result=seam.invoke(request['operation'].removesuffix('_ladybug'),request['args'])
                except (ValueError,KeyError,TypeError,AttributeError):
                    result={'status':'failed','code':'invalid_input','message':'Expected JSON operation and args'}
                print(json.dumps(result,ensure_ascii=False),flush=True)
        elif a.operation=='mcp':
            from mcp_seam import serve
            serve(kit)
        else:
            op=a.operation.removesuffix('_ladybug')
            if op not in OPERATIONS: raise ValueError('unsupported operation')
            print(json.dumps(getattr(kit,op)(**json.loads(a.args)),ensure_ascii=False))
    finally: kit.close()
if __name__=='__main__': main()
