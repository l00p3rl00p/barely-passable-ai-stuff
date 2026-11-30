"""Independent Ladybug native kit. No consumer Cypher interface."""
import fcntl, zlib
import argparse, ast, base64, csv, hashlib, io, json, math, os, re, sys, time
from pathlib import Path
from contextlib import contextmanager
from collections import Counter, defaultdict
from datetime import date, datetime, timezone
import real_ladybug as lb
from markdown_it import MarkdownIt
import yaml
from tree_sitter import Language, Parser
import tree_sitter_javascript as tsjs
import tree_sitter_typescript as tsts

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
def token_native(t):
    return {k: ([token_native(c) for c in v] if k=='children' and v is not None else v) for k,v in ((k,getattr(t,k)) for k in t.__slots__)}
def parse(raw,key):
    """Limited local native reader, not the universal Rust scanner."""
    ext=Path(key).suffix.lower()
    if ext in {'.js','.mjs','.cjs','.jsx','.ts','.tsx'}:
        language=Language(tsts.language_tsx() if ext=='.tsx' else tsts.language_typescript() if ext=='.ts' else tsjs.language())
        parser=Parser(language)
        tree=parser.parse(raw)
        def encode(n):
            return {'type':n.type,'grammar_name':n.grammar_name,'start_byte':n.start_byte,'end_byte':n.end_byte,'start_point':list(n.start_point),'end_point':list(n.end_point),'named':n.is_named,'extra':n.is_extra,'error':n.is_error,'missing':n.is_missing,'has_error':n.has_error,'children':[{'field':n.field_name_for_child(i),'node':encode(c)} for i,c in enumerate(n.children)]}
        payload=encode(tree.root_node)
        def walk(n,path,parent):
            selected=n.is_named and n.type in ('function_declaration','generator_function_declaration','class_declaration','method_definition','interface_declaration','type_alias_declaration','enum_declaration','variable_declarator','import_statement','export_statement')
            if selected:
                name=n.child_by_field_name('name')
                index=len(units)
                units.append({'key':path,'kind':n.type,'name':raw[name.start_byte:name.end_byte].decode('utf-8','replace') if name else None,'span':[n.start_byte,n.end_byte],'parent':parent,'native':{'type':n.type,'start_byte':n.start_byte,'end_byte':n.end_byte,'has_error':n.has_error,'tree_path':path}})
                parent=index
            for i,c in enumerate(n.children): walk(c,path+'/'+str(i),parent)
        units=[]
        walk(tree.root_node,'tree',None)
        return {'parser':'tree-sitter/'+('typescript-0.23.2' if ext in ('.ts','.tsx') else 'javascript-0.25.0'),'payload':payload,'units':units}
    try: s=raw.decode('utf-8')
    except UnicodeDecodeError:
        return {'parser':'opaque','payload':None,'units':[]}
    lines=s.splitlines(keepends=True); offsets=[0]
    for line in lines: offsets.append(offsets[-1]+len(line.encode()))
    units=[]
    if ext=='.py':
        tree=ast.parse(s)
        def walk(n,parent,path):
            index=len(units); name=getattr(n,'name',None)
            span=None
            if hasattr(n,'lineno') and hasattr(n,'end_lineno'):
                span=[offsets[n.lineno-1]+n.col_offset,offsets[n.end_lineno-1]+n.end_col_offset]
            units.append({'key':path,'kind':type(n).__name__,'name':name,'span':span,'parent':parent,'native':ast.dump(n,include_attributes=True)})
            for i,c in enumerate(ast.iter_child_nodes(n)): walk(c,index,path+'/'+str(i))
        walk(tree,None,'ast')
        return {'parser':'python-ast/'+sys.version.split()[0],'payload':ast.dump(tree,include_attributes=True),'units':units}
    if ext=='.md':
        tokens=MarkdownIt('commonmark').parse(s)
        stack=[]
        for i,t in enumerate(tokens):
            if t.nesting==-1 and stack: stack.pop()
            units.append({'key':f'token/{i}','kind':t.type,'name':None,'span':[offsets[t.map[0]],offsets[t.map[1]]] if t.map else None,'parent':stack[-1] if stack else None,'native':token_native(t)})
            if t.type=='heading_open' and i+1<len(tokens) and tokens[i+1].type=='inline':
                units[-1]['name']=tokens[i+1].content
            if t.nesting==1: stack.append(i)
        return {'parser':'markdown-it-py/4.3.0 commonmark','payload':[token_native(t) for t in tokens],'units':units}
    if ext=='.csv': payload=list(csv.reader(io.StringIO(s,newline=''))); parser='python-csv/'+sys.version.split()[0]
    elif ext=='.json': payload=json.loads(s); parser='python-json/'+sys.version.split()[0]
    else: payload=s; parser='utf8-text'
    return {'parser':parser,'payload':payload,'units':[]}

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
            'CREATE NODE TABLE IF NOT EXISTS JItem(id STRING PRIMARY KEY, sourceKey STRING, version STRING, active BOOL, record STRING, searchable STRING, vec FLOAT[512])',
            'CREATE REL TABLE IF NOT EXISTS JEdge(FROM JItem TO JItem, edgeKey STRING, data STRING)',
            'CREATE NODE TABLE IF NOT EXISTS JReceipt(sourceKey STRING PRIMARY KEY, version STRING, count INT64)',
            'CREATE NODE TABLE IF NOT EXISTS JUse(id STRING PRIMARY KEY, item STRING, cue STRING, day STRING)',
            'CREATE NODE TABLE IF NOT EXISTS JConfig(id STRING PRIMARY KEY, value STRING)',
        ]: self.q(q)
        binding=dump({'authority':authority,'root':str(self.root)})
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
        # The 0.15.x binding crashes on long string parameters; serialize
        # only typed values into fixed internal Cypher templates.
        def literal(v):
            if v is None: return 'NULL'
            return json.dumps(v,ensure_ascii=False,allow_nan=False)
        query=re.sub(r'\$([A-Za-z][A-Za-z0-9_]*)',lambda m:literal(p[m.group(1)]),query)
        return self.c.execute(query).get_all()
    @contextmanager
    def tx(self):
        self.q('BEGIN TRANSACTION')
        try: yield; self.q('COMMIT')
        except BaseException:
            try: self.q('ROLLBACK')
            except Exception: pass
            raise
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
    def get(self,id: str):
        rows=self.q('MATCH (n:JItem {id:$id}) RETURN n.record',id=id)
        if not rows: raise ValueError('unknown_id')
        r=json.loads(rows[0][0]); self.path(r['source']['key']); return r
    def records(self,scope='.',active=True):
        scope=self.key(self.path(scope))
        rows=self.q('MATCH (n:JItem) WHERE n.active=$active RETURN n.sourceKey,n.record',active=active)
        return [json.loads(r) for k,r in rows if scope=='.' or k==scope or k.startswith(scope+'/')]
    def save(self,r,searchable=None):
        author=sha(dump({'kind':r['kind'],'values':r['values'],'native':r['native']['value']}))
        machine=sha(dump(r.get('findings',[])))
        r['evolution']={'profile':'ladybug-logical-v1','author_sha256':author,'machine_sha256':machine,'logical_sha256':sha(dump([author,machine]))}
        if searchable is None: searchable=self.search_text(r)
        self.q('MERGE (n:JItem {id:$id}) SET n.sourceKey=$key,n.version=$version,n.active=true,n.record=$record,n.searchable=$text',
            id=r['id'],key=r['source']['key'],version=r['source']['version'],record=dump(r),text=searchable)
    def search_text(self,r):
        return ' '.join([r['source']['key'],str(r['values'].get('name') or ''),r['values'].get('lexical',''),*(f['explanation']+' '+dump(f.get('structured_delta',{})) if 'structured_delta' in f else f['explanation'] for f in r.get('findings',[]) if f.get('status')!='unresolved')])
    def edge(self,e):
        k=sha(dump(e))
        self.q('MATCH (a:JItem {id:$a}),(b:JItem {id:$b}) MERGE (a)-[e:JEdge {edgeKey:$k}]->(b) SET e.data=$data',a=e['subject'],b=e['target'],k=k,data=dump(e))
    def make_records(self,key,raw,obs):
        version='sha256:'+sha(raw); source={'authority':self.authority,'key':key,'version':version}
        units=[{'key':'source','kind':'source','name':None,'span':[0,len(raw)],'native':{'parser':obs['parser']},'parent':None}]+obs['units']
        out=[]
        for u in units:
            id=identity(self.authority,key,version,u['kind'],u['key'])
            span=u['span']; body=raw[span[0]:span[1]] if span else None
            lex=body.decode('utf-8',errors='replace') if body is not None and obs['parser']!='opaque' else ''
            r={'schema':'ukc/1','id':id,'source':source,'kind':u['kind'],'unit_key':u['key'],'normalization':'ladybug-local-v1',
            'location':{'status':'known' if span else 'unknown','unit':'utf8-byte' if obs['parser']!='opaque' else 'byte','span':span},
            'relations':[],'proximity':{'status':'unknown'},'values':{'name':u['name'],'lexical':lex},'native':{'parser':obs['parser'],'value':u['native'],'observation_id':identity(self.authority,key,version,'native','source')},
            'evidence':{'source_sha256':sha(raw),'span_sha256':sha(body) if body is not None else None},'lifecycle':{'touch':0},'findings':[]}
            out.append(r)
        for i,u in enumerate(units[1:],1):
            p=0 if u['parent'] is None else u['parent']+1
            out[p]['relations'].append({'subject':out[p]['id'],'target':out[i]['id'],'predicate':'contains','origin':'native-parser','qualification':'observed','evidence':{'source_version':version,'child_key':u['key']},'order':i})
        return out
    def store_observation(self,id,key,version,obs):
        payload=dump(obs)
        with self.tx():
            self.q('MATCH (c:JNativeChunk) WHERE c.observationId=$id DELETE c',id=id)
            if len(payload.encode())>128*1024:
                encoded=base64.b64encode(zlib.compress(payload.encode(),level=6)).decode()
                parts=[encoded[i:i+65536] for i in range(0,len(encoded),65536)]
                for i,part in enumerate(parts):
                    self.q('CREATE (c:JNativeChunk {id:$key,observationId:$id,ordinal:$i,payload:$p})',key=id+':'+str(i),id=id,i=i,p=part)
                payload=dump({'storage':'zlib-base64-chunks-v1','sha256':sha(payload),'count':len(parts)})
            self.q('MERGE (n:JNative {id:$id}) SET n.sourceKey=$k,n.version=$v,n.payload=$p',id=id,k=key,v=version,p=payload)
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
        key=self.key(p); raw=p.read_bytes(); version='sha256:'+sha(raw)
        receipt=self.q('MATCH (r:JReceipt {sourceKey:$k}) RETURN r.version,r.count',k=key)
        count=self.q('MATCH (n:JItem) WHERE n.sourceKey=$k AND n.version=$v AND n.active=true RETURN count(n)',k=key,v=version)[0][0]
        if receipt==[[version,count]] and count>0: return {'key':key,'status':'unchanged','count':count}
        obs=parse(raw,key); native_id=identity(self.authority,key,version,'native','source')
        # Independent native emission transaction; writer reads stored observation afterwards.
        self.store_observation(native_id,key,version,obs)
        obs=self.read_observation(native_id)
        records=self.make_records(key,raw,obs)
        with self.tx():
            self.q('MATCH (n:JItem) WHERE n.sourceKey=$k AND n.version<>$v SET n.active=false',k=key,v=version)
            for r in records:
                if not self.q('MATCH (n:JItem {id:$id}) RETURN n.id',id=r['id']): self.save(r)
                else: self.q('MATCH (n:JItem {id:$id}) SET n.active=true',id=r['id'])
            for r in records:
                for e in r['relations']: self.edge(e)
            self.q('MERGE (r:JReceipt {sourceKey:$k}) SET r.version=$v,r.count=$n',k=key,v=version,n=len(records))
        return {'key':key,'status':'admitted','count':len(records)}
    def observed_edge_gaps(self,scope='.',contains_only=False):
        # Compare actual native endpoints and canonical payload, not node receipts.
        # Source observations in records are authoritative for deterministic topology.
        key=self.key(self.path(scope))
        rows=self.q('MATCH (n:JItem) WHERE n.active=true RETURN n.sourceKey,n.record') if key=='.' else self.q('MATCH (n:JItem) WHERE n.active=true AND (n.sourceKey=$k OR n.sourceKey STARTS WITH $prefix) RETURN n.sourceKey,n.record',k=key,prefix=key+'/')
        edge_query='MATCH (a:JItem)-[e:JEdge]->(b:JItem) WHERE a.active=true AND b.active=true'
        edge_rows=self.q(edge_query+' RETURN a.id,b.id,e.edgeKey,e.data') if key=='.' else self.q(edge_query+' AND (a.sourceKey=$k OR a.sourceKey STARTS WITH $prefix) RETURN a.id,b.id,e.edgeKey,e.data',k=key,prefix=key+'/')
        actual={(a,b,k,d) for a,b,k,d in edge_rows}
        gaps=[]
        for source,record in rows:
            for edge in json.loads(record)['relations']:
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
        self.link_sources('.')
        self.checkpoint_if_needed(force=True)
        repaired,gaps=self.reconcile_observed_edges(scope)
        missing=defaultdict(int)
        for key,_ in gaps: missing[key]+=1
        for r in results:
            if r['key'] in missing:
                r.update(status='failed',error='native_observed_edge_incomplete',missing_observed_edges=missing.pop(r['key']))
        for key,count in missing.items():
            results.append({'key':key,'status':'failed','error':'native_observed_edge_incomplete','missing_observed_edges':count})
        return repaired+sum(r.get('reconciled_observed_edges',0) for r in results)
    def checkpoint_if_needed(self,force=False):
        wal=self.dbpath.with_suffix(self.dbpath.suffix+'.wal')
        if wal.exists() and (force or wal.stat().st_size>2*1024*1024): self.q('CHECKPOINT')
    def link_sources(self,scope):
        scopekey=self.key(self.path(scope))
        allroots={}
        for key,version in self.q('MATCH (r:JReceipt) RETURN r.sourceKey,r.version'):
            try:
                if 'sha256:'+sha(self.path(key).read_bytes())==version:
                    allroots[key]=identity(self.authority,key,version,'source','source')
            except OSError: continue
        rows=self.q('MATCH (n:JItem) WHERE n.active=true AND n.record CONTAINS $needle RETURN n.sourceKey,n.record',needle='"kind":"inline"')
        for key,record in rows:
            if scopekey!='.' and key!=scopekey and not key.startswith(scopekey+'/'): continue
            r=json.loads(record)
            if r['kind']!='inline': continue
            if r['source']['key'] not in allroots: continue
            obsolete=[e for e in r['relations'] if e['predicate']=='links_to' and e['origin']=='native-parser' and e['target'] not in allroots.values()]
            if obsolete:
                with self.tx():
                    for e in obsolete:
                        self.q('MATCH (a:JItem)-[e:JEdge]->(b:JItem) WHERE e.edgeKey=$k DELETE e',k=sha(dump(e)))
                        r['relations'].remove(e)
                    self.save(r)
            val=r['native']['value']
            if not isinstance(val,dict) or val.get('type')!='inline': continue
            for token in val.get('children') or []:
                if token.get('type')!='link_open': continue
                attrs=token.get('attrs') or {}; href=attrs.get('href') if isinstance(attrs,dict) else dict(attrs).get('href')
                if not href or '://' in href or href.startswith('#'): continue
                try: key=self.key(self.path(str(Path(r['source']['key']).parent/href.split('#')[0])))
                except ValueError: continue
                if key not in allroots: continue
                edge={'subject':r['id'],'target':allroots[key],'predicate':'links_to','origin':'native-parser','qualification':'observed','evidence':{'href':href,'source_version':r['source']['version']}}
                if edge not in r['relations']:
                    with self.tx():
                        r['relations'].append(edge); self.save(r); self.edge(edge)
                    self.checkpoint_if_needed()
    def scan(self,scope: str='.'):
        start=time.monotonic(); results=[]
        for p in self.files(scope):
            try: result=self.scan_one(p)
            except Exception as e: result={'key':self.key(p),'status':'failed','error':str(e)}
            # Native checkpoint failure is not an ordinary per-source rejection.
            # Stop rather than continue writing into an uncertain projection.
            self.checkpoint_if_needed()
            if result['status']!='failed':
                gaps=self.observed_edge_gaps(result['key'],contains_only=True)
                if gaps:
                    self.repair_observed_edges(gaps)
                    after=self.observed_edge_gaps(result['key'],contains_only=True)
                    result['reconciled_observed_edges']=max(0,len(gaps)-len(after))
                    if after: result.update(status='failed',error='native_observed_edge_incomplete')
            results.append(result)
            if os.environ.get('JITK_SCAN_PROGRESS'): print(dump(result),file=sys.stderr,flush=True)
        repaired=self.finalize_scan(results,scope)
        return {'status':'partial' if any(r['status']=='failed' for r in results) else 'complete','results':results,'seconds':time.monotonic()-start,'llm_calls':0,'reconciled_observed_edges':repaired}
    def rescan(self,scope: str='.'):
        # Explicit deleted source locator can be reconciled without scanning an absent file.
        result=self.scan(scope) if self.path(scope).exists() else {'status':'complete','results':[],'seconds':0,'llm_calls':0}
        present={r['key'] for r in result['results']}
        for r in self.records(scope):
            k=r['source']['key']
            if k not in present and not self.path(k).exists():
                self.q('MATCH (n:JItem) WHERE n.sourceKey=$k SET n.active=false',k=k)
                self.q('MATCH (r:JReceipt {sourceKey:$k}) DELETE r',k=k)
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
        return [json.loads(x[0]) for x in self.q('MATCH (a:JItem)-[e:JEdge]->(b:JItem) WHERE (a.id=$id OR b.id=$id) AND a.active=true AND b.active=true RETURN e.data',id=id)]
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
        rows=self.q('MATCH (n:JItem) WHERE n.active=true AND '+('n.sourceKey=$q' if method=='location' else '(n.sourceKey=$q OR n.searchable=$q)' if method=='exact' else 'lower(n.searchable) CONTAINS lower($q)')+' RETURN n.id LIMIT $l',q=query,l=limit)
        return [{'id':i,'method':method,'currency':self.resolve(i)['status']} for i, in rows]
    def exact_matches(self,query):
        rows=self.q('MATCH (n:JItem) WHERE n.active=true AND (n.id=$q OR n.sourceKey=$q OR n.record CONTAINS $needle) RETURN n.record',q=query,needle='"name":'+dump(query))
        return [r for r in (json.loads(row[0]) for row in rows) if query in (r['id'],r['source']['key'],r['values'].get('name'))]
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
        condition='n.sourceKey=$q' if method=='location' else 'lower(n.searchable) CONTAINS lower($q)'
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
        if r['proximity'].get('input_sha256')==sha(self.search_text(r)) and self.vector_ok(r): return {'status':'unchanged'}
        with self.tx(): self.refresh(r)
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
        rows=self.q('MATCH (n:JItem) WHERE n.active=true RETURN n.id,n.sourceKey,n.record,n.vec')
        records={}; vectors={}; problems=[]; source_keys={}
        for id,key,record,vec in rows:
            source_keys[id]=key
            try:
                r=json.loads(record)
                if not isinstance(r,dict) or r.get('id')!=id or not {'source','location','relations','proximity','evidence','native','findings'}<=r.keys():
                    raise ValueError('invalid record shape')
                records[id]=r; vectors[id]=vec
            except (ValueError,TypeError):
                problems.append({'id':id,'source_key':key,'issue':'corrupt_record_payload'})
        links=defaultdict(set)
        for a,b,edge in self.q('MATCH (a:JItem)-[e:JEdge]->(b:JItem) WHERE a.active=true AND b.active=true RETURN a.id,b.id,e.data'):
            try:
                parsed=json.loads(edge)
                if not isinstance(parsed,dict) or parsed.get('subject')!=a or parsed.get('target')!=b:
                    raise ValueError('invalid edge endpoints')
                canonical=dump(parsed);links[a].add(canonical);links[b].add(canonical)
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
        verification_cache={}; already=set()
        for r in records:
            id=r['id']; state=self.snapshot_state(r,snapshot)
            if state not in ('exact','unresolved_location'): issues.append({'id':id,'issue':state})
            if not self.vector_matches(r,snapshot['vectors'][id]):
                issues.append({'id':id,'issue':'missing_or_invalid_vector'})
                if apply and state=='exact':
                    self.q('MATCH (n:JItem {id:$id}) SET n.vec=CAST($v AS FLOAT[512])',id=id,v=r['proximity'].get('vector'))
            actual=snapshot['links'][id]
            for edge in r['relations']:
                if dump(edge) not in actual:
                    if edge['origin']=='accepted-discovery' and (any(f['operation_id']==edge['evidence'].get('operation_id') and any(not self.current(ref['id']) for ref in self.finding_refs(f)) for f in r['findings']) or not self.current(edge['target']) or edge['evidence'].get('reference_version')!=self.get(edge['target'])['source']['version']):
                        issues.append({'id':id,'issue':'unresolved_discovery_evidence','edge':edge})
                        continue
                    issues.append({'id':id,'issue':'missing_edge','edge':edge})
                    if apply and state=='exact' and not snapshot['problems']:
                        self.edge(edge); self.checkpoint_if_needed()
        already={(x.get('id'),x['issue']) for x in issues}
        for r in records:
            for issue in self.verify_record(r['id'],verification_cache,snapshot):
                if (r['id'],issue) not in already: issues.append({'id':r['id'],'issue':issue});already.add((r['id'],issue))
        if apply:
            self.checkpoint_if_needed(force=True)
            return {'before':issues,'after':self.maintain(scope)['issues']}
        return {'target':'ladybug','scope':scope,'checked_at':datetime.now(timezone.utc).isoformat(),'records':record_count,'issues':issues,'health':'issues' if issues else 'ok'}
    def status(self,scope: str='.'): return self.maintain(scope)
    def list_projects(self): return {'authority':self.authority,'root':str(self.root),'target':'ladybug'}
    def require_reset(self,confirm,operation):
        if not self.admin or confirm!=operation: raise PermissionError('explicit admin and matching confirmation required')
    def reset_enrichment(self,scope: str,confirm: str,ids=None):
        self.require_reset(confirm,'reset_enrichment_ladybug')
        with self.tx():
            for r in self.records(scope):
                if ids is not None and r['id'] not in ids: continue
                for edge in r['relations']:
                    if edge['origin']=='accepted-discovery':
                        self.q('MATCH (a:JItem)-[e:JEdge]->(b:JItem) WHERE e.edgeKey=$key DELETE e',key=sha(dump(edge)))
                r['relations']=[e for e in r['relations'] if e['origin']!='accepted-discovery']
                r['findings']=[]; r['proximity']={'status':'unknown'}; r['lifecycle']={'touch':0}; self.save(r)
                self.q('MATCH (n:JItem {id:$id}) SET n.vec=NULL',id=r['id'])
        return {'status':'complete','durable_findings_retained':True}
    def reset_all(self,scope: str,confirm: str):
        return self._reset_all(scope,confirm,False)
    def _reset_all(self,scope,confirm,_preserve_use):
        self.require_reset(confirm,'reset_all_ladybug'); self.events()
        scopekey=self.key(self.path(scope))
        selected=lambda k: scopekey=='.' or k==scopekey or k.startswith(scopekey+'/')
        with self.tx():
            for id,k in self.q('MATCH (n:JItem) RETURN n.id,n.sourceKey'):
                if selected(k):
                    if not _preserve_use: self.q('MATCH (n:JUse) WHERE n.item=$i DELETE n',i=id)
                    self.retrieved={pair for pair in self.retrieved if pair[0]!=id}
                    self.q('MATCH (n:JItem {id:$i}) DETACH DELETE n',i=id)
            for id,k in self.q('MATCH (n:JNative) RETURN n.id,n.sourceKey'):
                if selected(k):
                    self.q('MATCH (c:JNativeChunk) WHERE c.observationId=$i DELETE c',i=id)
                    self.q('MATCH (n:JNative {id:$i}) DELETE n',i=id)
            for k, in self.q('MATCH (n:JReceipt) RETURN n.sourceKey'):
                if selected(k): self.q('MATCH (n:JReceipt {sourceKey:$k}) DELETE n',k=k)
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
        return {'target':'ladybug','runtime':'real-ladybug 0.15.3','local_readers':['python AST','CommonMark tokens','Tree-sitter JavaScript/TypeScript','CSV','JSON','UTF8 text','opaque bytes'],'vector_space':SPACE,'unsupported':['universal Rust scanner integration','schema reset','cross-version finding relocation','OKF import','native HNSW extension','complete resonance conformance']}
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
            try: stored=self.read_observation(r['native']['observation_id'])
            except ValueError: stored=None
            cache[key]=(obs==stored,{x['id']:x for x in self.make_records(r['source']['key'],raw,obs)})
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
            k.checkpoint_if_needed(force=True)
            if result['status']!='failed':
                gaps=k.observed_edge_gaps(key,contains_only=True)
                if gaps:
                    k.repair_observed_edges(gaps)
                    after=k.observed_edge_gaps(key,contains_only=True)
                    result['reconciled_observed_edges']=max(0,len(gaps)-len(after))
                    if after: result.update(status='failed',error='native_observed_edge_incomplete')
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
