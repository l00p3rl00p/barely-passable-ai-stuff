"""Independent Ladybug native kit. No consumer Cypher interface."""
import argparse, ast, base64, csv, hashlib, io, json, math, os, re, sys, time
from pathlib import Path
from contextlib import contextmanager
from collections import Counter
from datetime import date, datetime, timezone
import real_ladybug as lb
from markdown_it import MarkdownIt
import yaml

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
    if ext not in {'.py','.md','.txt','.csv','.json'}:
        return {'parser':'opaque','payload':None,'units':[]}
    s=raw.decode('utf-8')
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
    def __init__(self,db,root,authority,admin=False):
        self.retrieved=set(); self.root=Path(root).resolve(strict=True); self.authority=authority; self.admin=admin
        self.dbpath=Path(db).resolve()
        if self.dbpath.is_relative_to(self.root): raise ValueError('database must be outside source scope')
        self.dbpath.parent.mkdir(parents=True,exist_ok=True)
        self.journal=self.dbpath.with_suffix('.discoveries.jsonl')
        self.db=lb.Database(str(self.dbpath),buffer_pool_size=128*1024*1024); self.c=lb.Connection(self.db)
        for q in [
            'CREATE NODE TABLE IF NOT EXISTS JNative(id STRING PRIMARY KEY, sourceKey STRING, version STRING, payload STRING)',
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
    def close(self): self.c.close(); self.db.close()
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
    def scan_one(self,p):
        key=self.key(p); raw=p.read_bytes(); version='sha256:'+sha(raw)
        receipt=self.q('MATCH (r:JReceipt {sourceKey:$k}) RETURN r.version,r.count',k=key)
        count=self.q('MATCH (n:JItem) WHERE n.sourceKey=$k AND n.version=$v AND n.active=true RETURN count(n)',k=key,v=version)[0][0]
        if receipt==[[version,count]] and count>0: return {'key':key,'status':'unchanged','count':count}
        obs=parse(raw,key); native_id=identity(self.authority,key,version,'native','source')
        # Independent native emission transaction; writer reads stored observation afterwards.
        self.q('MERGE (n:JNative {id:$id}) SET n.sourceKey=$k,n.version=$v,n.payload=$p',id=native_id,k=key,v=version,p=dump(obs))
        obs=json.loads(self.q('MATCH (n:JNative {id:$id}) RETURN n.payload',id=native_id)[0][0])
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
    def link_sources(self,scope):
        records=self.records(scope)
        allroots={r['source']['key']:r['id'] for r in self.records() if r['unit_key']=='source' and self.resolve(r['id'])['status']=='exact'}
        for r in records:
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
    def scan(self,scope: str='.'):
        start=time.monotonic(); results=[]
        for p in self.files(scope):
            try: results.append(self.scan_one(p))
            except Exception as e: results.append({'key':self.key(p),'status':'failed','error':str(e)})
        self.link_sources('.')
        return {'status':'partial' if any(r['status']=='failed' for r in results) else 'complete','results':results,'seconds':time.monotonic()-start,'llm_calls':0}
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
            return [{'id':r['id'],'method':method,'currency':self.resolve(r['id'])['status']} for r in self.records() if query in (r['id'],r['source']['key'],r['values'].get('name'))][:limit]
        rows=self.q('MATCH (n:JItem) WHERE n.active=true AND '+('n.sourceKey=$q' if method=='location' else '(n.sourceKey=$q OR n.searchable=$q)' if method=='exact' else 'lower(n.searchable) CONTAINS lower($q)')+' RETURN n.id LIMIT $l',q=query,l=limit)
        return [{'id':i,'method':method,'currency':self.resolve(i)['status']} for i, in rows]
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
    def vector_ok(self,r):
        expected=r['proximity'].get('vector')
        actual=self.q('MATCH (n:JItem {id:$id}) RETURN n.vec',id=r['id'])[0][0]
        return (actual is None if expected is None else actual is not None and len(actual)==len(expected) and all(abs(a-b)<1e-6 for a,b in zip(actual,expected)))
    def maintain(self,scope: str='.',apply: bool=False):
        if apply and not self.admin: raise PermissionError('admin required')
        issues=[]; records=self.records(scope)
        try: self.events()
        except ValueError as e: issues.append({'issue':'journal_pending','detail':str(e)})
        for r in records:
            state=self.resolve(r['id'])['status']
            if state not in ('exact','unresolved_location'): issues.append({'id':r['id'],'issue':state})
            if not self.vector_ok(r):
                issues.append({'id':r['id'],'issue':'missing_or_invalid_vector'})
                if apply and state=='exact':
                    self.q('MATCH (n:JItem {id:$id}) SET n.vec=CAST($v AS FLOAT[512])',id=r['id'],v=r['proximity'].get('vector'))
            actual=self.neighbors(r['id'])
            for edge in r['relations']:
                if edge not in actual:
                    if edge['origin']=='accepted-discovery' and (any(f['operation_id']==edge['evidence'].get('operation_id') and any(not self.current(ref['id']) for ref in self.finding_refs(f)) for f in r['findings']) or not self.current(edge['target']) or edge['evidence'].get('reference_version')!=self.get(edge['target'])['source']['version']):
                        issues.append({'id':r['id'],'issue':'unresolved_discovery_evidence','edge':edge})
                        continue
                    issues.append({'id':r['id'],'issue':'missing_edge','edge':edge})
                    if apply and state=='exact': self.edge(edge)
        for r in records:
            for issue in self.verify_record(r['id']):
                if not any(x.get('id')==r['id'] and x.get('issue')==issue for x in issues): issues.append({'id':r['id'],'issue':issue})
        if apply: return {'before':issues,'after':self.maintain(scope)['issues']}
        return {'target':'ladybug','scope':scope,'checked_at':datetime.now(timezone.utc).isoformat(),'records':len(records),'issues':issues,'health':'issues' if issues else 'ok'}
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
                if selected(k): self.q('MATCH (n:JNative {id:$i}) DELETE n',i=id)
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
        rows=self.q('MATCH (n:JNative {id:$id}) RETURN n.payload',id=r['native']['observation_id'])
        if not rows: raise ValueError('incomplete_native_payload')
        return json.loads(rows[0][0])
    def verify(self,scope: str='.'):
        return self.maintain(scope)
    def capabilities(self):
        return {'target':'ladybug','runtime':'real-ladybug 0.15.3','local_readers':['python AST','CommonMark tokens','CSV','JSON','UTF8 text','opaque bytes'],'vector_space':SPACE,'unsupported':['universal Rust scanner integration','schema reset','cross-version finding relocation','OKF import','native HNSW extension','complete resonance conformance']}
    def verify_record(self,id):
        r=self.get(id); issues=[]
        status=self.resolve(id)['status']
        rows=self.q('MATCH (n:JItem {id:$id}) RETURN n.active',id=id)
        if not rows or not rows[0][0]: issues.append('inactive_record')
        if status not in ('exact','unresolved_location'): return issues+[status]
        raw=self.path(r['source']['key']).read_bytes()
        obs=parse(raw,r['source']['key'])
        try: stored=self.native_observation(id)
        except ValueError: stored=None
        if obs!=stored: issues.append('native_payload_mismatch')
        expected=next((x for x in self.make_records(r['source']['key'],raw,obs) if x['id']==id),None)
        if expected is None: return issues+['invalid_identity']
        for field in ('schema','id','source','kind','unit_key','normalization','location','values','native','evidence'):
            if r.get(field)!=expected.get(field): issues.append('record_field_mismatch:'+field)
        for edge in expected['relations']:
            if edge not in r['relations'] or edge not in self.neighbors(id): issues.append('missing_observed_edge')
        for f in r['findings']:
            if f.get('status')=='unresolved':
                issues.append('unresolved_discovery_evidence'); continue
            try:
                self.validate_finding(id,r['source']['version'],f)
                if any(e not in r['relations'] or e not in self.neighbors(id) for e in self.finding_edges(id,r['source']['version'],f)): issues.append('missing_discovery_edge')
            except (ValueError,KeyError): issues.append('unresolved_discovery_evidence')
        for edge in r['relations']:
            if edge['subject']!=id: issues.append('relation_subject_mismatch')
            try:
                other=self.get(edge['target'])
                if edge.get('evidence',{}).get('reference_version') not in (None,other['source']['version']): issues.append('relation_version_mismatch')
                if edge not in self.neighbors(id): issues.append('missing_edge')
            except ValueError: issues.append('unresolved_relation')
        if r['proximity'].get('status')=='known':
            text=self.search_text(r)
            if r['proximity'].get('space')!=SPACE or r['proximity'].get('input_sha256')!=sha(text) or r['proximity'].get('vector')!=vector(text): issues.append('vector_profile_mismatch')
        if not self.vector_ok(r): issues.append('missing_or_invalid_vector')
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
def main():
    p=argparse.ArgumentParser(); p.add_argument('--db',required=True); p.add_argument('--root',required=True); p.add_argument('--authority',required=True); p.add_argument('--admin',action='store_true'); p.add_argument('operation'); p.add_argument('args',nargs='?',default='{}'); a=p.parse_args()
    kit=Kit(a.db,a.root,a.authority,a.admin)
    try:
        if a.operation=='mcp':
            from mcp_seam import serve
            serve(kit)
        else:
            op=a.operation.removesuffix('_ladybug')
            if op not in OPERATIONS: raise ValueError('unsupported operation')
            print(json.dumps(getattr(kit,op)(**json.loads(a.args)),ensure_ascii=False))
    finally: kit.close()
if __name__=='__main__': main()
