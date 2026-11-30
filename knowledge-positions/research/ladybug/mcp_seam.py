"""SDF 1.3.0 wire adapter for the existing Ladybug kit.

Single bound project; no partition support. Native storage and algorithms stay
in Kit. Incomplete backend capabilities are reported rather than invented.
"""
import asyncio, json, uuid
from pathlib import Path
from urllib.parse import urlparse, unquote
import jsonschema
from mcp.server.lowlevel import Server
from mcp.server.stdio import stdio_server
from mcp.types import Tool
from jitk_ladybug import dump, sha, SPACE

DEST='ladybug'
REV='1e9a3a88dd721d3dad9e617f1cbaf831260ec034'
TEXT={'type':'string','minLength':1,'pattern':r'\S'}
ID={'type':'string','pattern':'^ukc:v1:[a-f0-9]{64}$'}
BOOL={'type':'boolean'}
OBJ={'type':'object'}
LIMIT={'type':'integer','minimum':1,'maximum':100}
def arr(item): return {'type':'array','items':item,'minItems':1,'uniqueItems':True}
def obj(props,required=()): return {'type':'object','properties':props,'required':list(required),'additionalProperties':False}
SCOPE=obj({'project':TEXT,'partition':TEXT},['project'])
SOURCES=arr(TEXT); IDS=arr(ID)
# required keys and optional properties are explicitly specified for every operation.
FIELDS={
 'capabilities':({},[]),'list_projects':({},[]),'status':({'operation_id':TEXT},[]),
 'scan':({'sources':SOURCES},[]),'rescan':({'sources':SOURCES},[]),
 'admit':({'source':OBJ,'observations':{'type':'array','items':OBJ}},['source','observations']),
 'enrich_deterministic':({'ids':IDS,'sources':SOURCES},[]),
 'enrich':({'target':obj({'id':ID,'expected_source_version':TEXT},['id','expected_source_version']),
            'delta':obj({'category':{'enum':['discovery','critical_insight','investigation']},'explanation':TEXT,'facts':{'type':'array','items':OBJ},'relationships':{'type':'array','items':obj({'subject':ID,'target':ID,'predicate':TEXT,'qualification':TEXT},['subject','target','predicate','qualification'])},'investigation':OBJ},['category','explanation']),
            'evidence':arr(obj({'id':ID,'qualification':TEXT,'quote':TEXT},['id','qualification','quote']))},['target','delta','evidence']),
 'put_vector':({'id':ID,'descriptor':OBJ,'values':{'type':'array','items':{'type':'number'}}},['id','descriptor','values']),
 'upsert_relation':({'edge':OBJ,'evidence':{'type':'array','items':OBJ}},['edge','evidence']),
 'maintain':({'apply':BOOL},[]),'verify':({'ids':IDS},['ids']),
 'get':({'id':ID},['id']),'resolve':({'id':ID},['id']),
 'neighbors':({'id':ID,'filters':obj({'relation_types':arr(TEXT),'direction':{'enum':['incoming','outgoing','both']},'limit':LIMIT})},['id']),
 'answer':({'question':{'oneOf':[
     obj({'kind':{'const':'count'},'query':TEXT,'method':{'enum':['exact','lexical','structural','vector']},'options':obj({})},['kind','query','method']),
     obj({'kind':{'const':'list'},'query':TEXT,'method':{'enum':['exact','lexical','structural','vector']},'options':obj({'limit':LIMIT})},['kind','query','method']),
     *[obj({'kind':{'const':kind},'id':ID},['kind','id']) for kind in ('get','resolve')],
     obj({'kind':{'const':'neighbors'},'id':ID,'filters':obj({'relation_types':arr(TEXT),'direction':{'enum':['incoming','outgoing','both']},'limit':LIMIT})},['kind','id'])
 ]}},['question']),
 'search':({'query':TEXT,'method':{'enum':['exact','lexical','structural','vector']},'options':obj({'limit':LIMIT})},['query','method']),
 'reset_knowledge':({'confirm':BOOL,'sources':SOURCES},['confirm']),
 'reset_enrichment':({'confirm':BOOL,'ids':IDS},['confirm']),
 'reset_all':({'confirm':BOOL},['confirm']),'reset_schema':({'confirm':BOOL},['confirm']),
 'rebuild':({'sources':SOURCES,'accepted_findings':{'type':'array','items':OBJ},'confirm':BOOL},['sources','accepted_findings','confirm']),
 'export_okf':({'ids':IDS},['ids']),'import_okf':({'assets':arr(OBJ)},['assets']),
 'resonance_activate':({'cue':TEXT,'date':{'type':'string','format':'date'},'limit':LIMIT},['cue']),
 'resonance_reinforce':({'id':ID,'cue':TEXT,'retrieval_id':TEXT},['id','cue','retrieval_id']),
 'resonance_reset':({'confirm':BOOL,'ids':IDS},['confirm'])}
EXTENSIONS={
 'native_observation':({'id':ID},['id'],'Read stored parser observation'),
 'native_reconcile_journal':({},[],'Admin: reconcile durable discovery intents against native state')}
UNSCOPED={'capabilities','list_projects'}
MUTATIONS={'scan','rescan','admit','enrich_deterministic','enrich','put_vector','upsert_relation','maintain','reset_knowledge','reset_enrichment','reset_all','reset_schema','rebuild','import_okf','resonance_reinforce','resonance_reset','native_reconcile_journal'}
ADMIN={'scan','rescan','admit','enrich_deterministic','put_vector','upsert_relation','reset_knowledge','reset_enrichment','reset_all','reset_schema','rebuild','import_okf','resonance_reset','native_reconcile_journal'}
UNSUPPORTED={'admit':'External scanner observation admission not wired', 'put_vector':'External profile validation not implemented','upsert_relation':'External edge admission not implemented','import_okf':'Portable import not implemented','reset_schema':'Existing schema preserved; no administrative schema reset'}
OUTCOMES=['completed','no_op','accepted','running','partial','failed','blocked','unsupported','unknown']
ENVELOPE=obj({'operation':TEXT,'destination':{'const':DEST},'scope':{'anyOf':[SCOPE,{'type':'null'}]},'outcome':{'enum':OUTCOMES},'data':OBJ,'errors':{'type':'array','items':obj({'code':TEXT,'message':TEXT},['code','message'])},'operation_id':{'type':['string','null']}},['operation','destination','scope','outcome','data','errors','operation_id'])
# Operation-specific successful data requirements.
DATA_FIELDS={'capabilities':['identity','operations','extensions','methods','profiles'],'list_projects':['projects'],'status':['identity','status'],'maintain':['health','findings','repairs','verification'],'verify':['findings','valid'],'get':['record'],'resolve':['source'],'neighbors':['edges'],'search':['results'],'answer':['answer','evidence','leads','coverage'],'export_okf':['assets'],'resonance_activate':['results'],'native_observation':['observation']}
def schema(op):
    fields,required=(FIELDS.get(op) or EXTENSIONS[op][:2]); fields=dict(fields); required=list(required)
    if op not in UNSCOPED: fields['scope']=SCOPE; required.append('scope')
    if op in MUTATIONS: fields['request_id']=TEXT
    return obj(fields,required)
def output_schema(op):
    result=json.loads(json.dumps(ENVELOPE)); result['properties']['operation']={'const':op}
    fields=DATA_FIELDS.get(op,['receipt'])
    data_types={'evidence':'array','leads':'array','extensions':'array','methods':'array','profiles':'array','projects':'array','findings':'array','repairs':'array','valid':'boolean','edges':'array','results':'array','assets':'array'}
    result['allOf']=[{'if':{'properties':{'outcome':{'enum':['completed','no_op']}}},'then':{'properties':{'data':{'required':fields,'properties':{k:{'type':data_types.get(k,'object')} for k in fields}}}}}]
    return result
class Fault(Exception):
    def __init__(self,code,message,outcome='failed'):
        self.code=code; self.message=message; self.outcome=outcome
class Seam:
    def __init__(self,kit):
        if not kit.authority.strip(): raise ValueError('project authority must be nonempty')
        self.k=kit
    def identity(self):
        return json.loads(Path(__file__).with_name('implementation.json').read_text())
    def availability(self,op):
        if op in ADMIN and not self.k.admin: return {'availability':'blocked','reason':'administrative execution context required'}
        if op in UNSUPPORTED: return {'availability':'unsupported','reason':UNSUPPORTED[op]}
        if op=='export_okf': return {'availability':'supported','reason':'source-backed assets; stale evidence reported partial'}
        return {'availability':'supported'}
    def allowed(self,op): return not (op in ADMIN and not self.k.admin)
    def tools(self):
        return [Tool(name=op+'_ladybug',description=('Ladybug canonical '+op if op in FIELDS else EXTENSIONS[op][2]),inputSchema=schema(op),outputSchema=output_schema(op)) for op in [*FIELDS,*EXTENSIONS] if self.allowed(op)]
    def envelope(self,op,scope, outcome='completed',data=None,errors=None,operation_id=None):
        return {'operation':op,'destination':DEST,'scope':scope,'outcome':outcome,'data':data or {},'errors':errors or [],'operation_id':operation_id}
    def project(self): return {'project':self.k.authority}
    def check_scope(self,scope):
        if scope['project']!=self.k.authority or 'partition' in scope: raise Fault('invalid_scope','Unknown project or unsupported partition')
    def get(self,id): return self.k.get(id)
    def active(self,id):
        rows=self.k.q('MATCH (n:JItem {id:$i}) RETURN n.active',i=id)
        return bool(rows and rows[0][0])
    def require_active(self,id):
        rec=self.get(id)
        if not self.active(id): raise Fault('version_conflict','Historical record is inactive; authoritative rescan required')
        return rec
    def sources(self,selection):
        if selection is None: return None
        out=[]
        for source in selection:
            if source.startswith('file:'):
                u=urlparse(source)
                if u.netloc not in ('','localhost') or u.query or u.fragment: raise Fault('invalid_scope','Invalid local source URI')
                source=unquote(u.path)
            elif '://' in source: raise Fault('unsupported_adapter','Only local file sources are supported','unsupported')
            try: p=self.k.path(source)
            except ValueError: raise Fault('invalid_scope','Source escapes bound project')
            if p==self.k.root: raise Fault('invalid_input','An explicit source cannot select the entire project')
            if p.is_dir(): raise Fault('invalid_input','Explicit sources must identify individual files')
            key=self.k.key(p)
            if key in out: raise Fault('invalid_input','Duplicate source locator')
            out.append(key)
        return out
    def selected(self,ids=None,sources=None):
        keys=self.sources(sources)
        if ids is not None:
            records=[self.require_active(i) for i in ids]
            if keys is not None: records=[r for r in records if r['source']['key'] in keys]
            return records
        return [r for r in self.k.records() if keys is None or r['source']['key'] in keys]
    def request(self,key):
        rows=self.k.q('MATCH (n:JConfig {id:$k}) RETURN n.value',k='mcp:'+key)
        return json.loads(rows[0][0]) if rows else None
    def put_request(self,key,value):
        self.k.q('MERGE (n:JConfig {id:$k}) SET n.value=$v',k='mcp:'+key,v=dump(value))
    def invoke(self,op,args):
        scope=args.get('scope') if isinstance(args,dict) else None
        scope=scope if isinstance(scope,dict) and not list(jsonschema.Draft202012Validator(SCOPE).iter_errors(scope)) else None
        opid=None; intent=False
        try:
            if op not in FIELDS and op not in EXTENSIONS: raise Fault('unsupported_operation','Unknown operation','unsupported')
            try: jsonschema.validate(args,schema(op),format_checker=jsonschema.Draft202012Validator.FORMAT_CHECKER)
            except jsonschema.ValidationError as e: raise Fault('invalid_input',e.message)
            if op not in UNSCOPED: self.check_scope(scope)
            if not self.allowed(op) or op=='maintain' and args.get('apply') and not self.k.admin: raise Fault('unauthorized','Administrative execution context required','blocked')
            if op in UNSUPPORTED: raise Fault('unsupported_operation',UNSUPPORTED[op],'unsupported')
            if 'confirm' in args and args['confirm'] is not True: raise Fault('confirmation_required','Explicit true confirmation required')
            mutation=op in MUTATIONS and (op!='maintain' or args.get('apply',False))
            if mutation:
                opid=args.get('request_id') or uuid.uuid4().hex
                digest=sha(dump([op,args,self.k.admin]))
                previous=self.request(opid)
                if previous:
                    if previous['digest']!=digest: raise Fault('operation_conflict','Request ID was used with different request')
                    if previous.get('result'): return previous['result']
                    raise Fault('unknown_outcome','Prior request has no confirmed result; reconcile before retry','unknown')
                self.put_request(opid,{'digest':digest,'operation':op,'state':'pending','admin':self.k.admin})
                intent=True
            outcome,data=self.execute(op,args,opid)
            errors=[]
            if outcome=='partial':
                errors=[{'code':'incomplete_native_payload','message':'Operation completed partially; inspect receipt or failure details'}]
            result=self.envelope(op,scope,outcome,data,errors,operation_id=opid)
            if intent: self.put_request(opid,{'digest':digest,'operation':op,'state':outcome,'result':result,'admin':self.k.admin})
            return result
        except Fault as e:
            result=self.envelope(op,scope,e.outcome,errors=[{'code':e.code,'message':e.message}],operation_id=opid)
            if intent: self.put_request(opid,{'digest':digest,'operation':op,'state':e.outcome,'result':result,'admin':self.k.admin})
            return result
        except (ValueError,PermissionError) as e:
            code=str(e)
            known={'unknown_id','source_inaccessible','source_changed','unresolved_location','corrupt_record','unqualified_relation','version_conflict','duplicate_conflict','frozen','unsupported_method','incomplete_native_payload'}
            code='invalid_identity' if code=='unknown_id' else 'operation_conflict' if code=='duplicate_conflict' else code if code in known else ('unauthorized' if isinstance(e,PermissionError) else 'invalid_input')
            if intent and str(e) not in known and not isinstance(e,PermissionError):
                return self.envelope(op,scope,'unknown',errors=[{'code':'unknown_outcome','message':'Native operation did not return a confirmed outcome; inspect status before retry'}],operation_id=opid)
            result=self.envelope(op,scope,'failed',errors=[{'code':code,'message':str(e)}],operation_id=opid)
            if intent: self.put_request(opid,{'digest':digest,'operation':op,'state':'failed','result':result,'admin':self.k.admin})
            return result
        except Exception:
            # A native exception after intent may have committed effects. No automatic retry.
            return self.envelope(op,scope,'unknown' if intent else 'failed',errors=[{'code':'unknown_outcome' if intent else 'native_failure','message':'Native operation failed; inspect status and reconcile before retry'}],operation_id=opid)
    def validate_external(self,events,existing):
        refs=arr(obj({'id':ID,'qualification':TEXT,'quote':TEXT},['id','qualification','quote']))
        delta_props={key:FIELDS['enrich'][0]['delta']['properties'][key] for key in ('facts','relationships','investigation')}
        finding=obj({'evidence_quote':TEXT,'category':{'enum':['discovery','critical_insight','investigation']},'explanation':TEXT,'evidence_id':ID,'operation_id':TEXT,'qualification':TEXT,'actor':TEXT,'evidence_refs':refs,'structured_delta':obj(delta_props)},['evidence_quote','category','explanation','evidence_id','operation_id','qualification','actor'])
        spec=obj({'id':ID,'version':{'type':'string','pattern':'^sha256:[a-f0-9]{64}$'},'finding':finding},['id','version','finding'])
        known={e['finding']['operation_id']:e for e in existing}; out=[]
        for event in events:
            try: jsonschema.validate(event,spec)
            except jsonschema.ValidationError as e: raise Fault('invalid_input','Invalid durable discovery: '+e.message)
            f=event['finding']; op=f['operation_id']; refs=self.k.finding_refs(f)
            if refs[0]!={'id':f['evidence_id'],'qualification':f['qualification'],'quote':f['evidence_quote']}:
                raise Fault('invalid_input','Primary evidence and reference list disagree')
            if any(rel['subject']!=event['id'] or rel['target'] not in {e['id'] for e in refs} for rel in f.get('structured_delta',{}).get('relationships',[])):
                raise Fault('unqualified_relation','Durable relationship lacks qualified target evidence')
            if op in known and known[op]!=event: raise Fault('operation_conflict','Conflicting durable discovery operation ID')
            if op not in known: known[op]=event; out.append(event)
            elif event not in out: out.append(event)
        return out
    def execute(self,op,a,oid):
        k=self.k; done='completed'; no='no_op'
        if op=='capabilities':
            return done,{'identity':self.identity(),'operations':{n:self.availability(n) for n in FIELDS},'extensions':[{'name':n+'_ladybug','inputSchema':schema(n),'outputSchema':output_schema(n),'purpose':v[2],'effects':'read-only' if n=='native_observation' else 'admin journal reconciliation','availability':self.availability(n)['availability']} for n,v in EXTENSIONS.items()],'methods':['exact','lexical','structural','vector'],'profiles':[{'space':SPACE,'dimensions':512}],'limitations':k.capabilities()['unsupported']}
        if op=='list_projects': return done,{'projects':[self.project()]}
        if op=='status':
            if a.get('operation_id'):
                job=self.request(a['operation_id'])
                if not job or job.get('admin') and not self.k.admin: raise Fault('invalid_input','Unknown operation ID')
                return done,{'identity':self.identity(),'status':{'operation_id':a['operation_id'],'state':'unknown' if job['state']=='pending' else job['state'],'outcome':job.get('result',{}).get('outcome','unknown')}}
            h=k.status(); return done,{'identity':self.identity(),'status':{'state':'ready','health':h['health'],'freshness':{'issues':h['issues']},'coverage':{'records':h['records']},'checked_at':h['checked_at'],'maintenance':h}}
        if op in ('scan','rescan'):
            keys=self.sources(a.get('sources')); selections=keys if keys is not None else ['.']
            before={r['id'] for r in k.records()}
            # Preflight explicit selection before any native writes.
            for key in selections:
                if key!='.' and not k.path(key).is_file() and op=='scan': raise Fault('source_inaccessible','Selected source is absent')
                if key!='.' and op=='rescan' and not k.path(key).exists() and not any(r['source']['key']==key for r in k.records()): raise Fault('source_inaccessible','Selected source was never admitted')
            rows=[]; unresolved=[]
            for key in selections:
                r=getattr(k,op)(key); rows.extend(r['results']); unresolved.extend(r.get('unresolved_findings',[]))
            failures=[r for r in rows if r['status']=='failed']; admitted=sum(r['count'] for r in rows if r['status']=='admitted')
            receipt={'emitted':sum(r['status']=='admitted' for r in rows),'admitted':admitted,'sources_completed':len(rows)-len(failures),'failures':failures,'sources':rows,'changed':sum(r['status']=='admitted' for r in rows),'unchanged':sum(r['status']=='unchanged' for r in rows),'removed':len(before-{r['id'] for r in k.records()}),'completion':not failures,'unresolved_findings':sorted(set(unresolved))}
            return ('partial' if failures else no if not admitted and not receipt['removed'] else done),{'receipt':receipt}
        if op=='get': return done,{'record':self.get(a['id']),'source_status':k.resolve(a['id'])['status'],'active':self.active(a['id'])}
        if op=='resolve':
            rec=self.get(a['id']); out=k.resolve(a['id'])
            if out['status']!='exact': raise Fault(out['status'],'Original span could not be resolved')
            retrieval_id=uuid.uuid4().hex if self.active(a['id']) else None
            if retrieval_id: k.retrieved.add((a['id'],retrieval_id))
            return done,{'source':{'id':a['id'],'locator':rec['source'],'version':rec['source']['version'],'integrity':rec['evidence'],'span':rec['location'],'bytes_base64':out['bytes_base64'],'text':out['text'],'retrieval_id':retrieval_id}}
        if op=='neighbors':
            self.get(a['id']); f=a.get('filters',{}); edges=k.neighbors(a['id'])
            edges=[e for e in edges if (not f.get('relation_types') or e['predicate'] in f['relation_types']) and (f.get('direction','both')=='both' or (e['subject'] if f['direction']=='outgoing' else e['target'])==a['id'])]
            return done,{'edges':edges[:f.get('limit',20)]}
        if op=='answer':
            question=a['question']; kind=question['kind']; leads=[]; limitations=[]
            coverage=k.admission_coverage() if kind in ('count','list') else {}
            if any(coverage.get(key) for key in ('missing_sources','absent_sources','stale_sources','unavailable_sources','count_mismatch_sources')): limitations.append('Project admission incomplete or reconciliation required')
            if kind=='count':
                method=question['method']; query=question['query']
                value=k.count_matches(query,'location' if method=='structural' else method)
                if limitations:
                    return 'partial',{'answer':{'kind':kind,'value':None},'evidence':[{'method':method,'query':query,'admitted_matches':value}],'leads':[],'coverage':{'complete':False,'limitations':limitations,**coverage}}
                if method=='vector' and k.q('MATCH (n:JItem) WHERE n.active=true AND n.vec IS NULL RETURN count(n)')[0][0]:
                    return 'partial',{'answer':{'kind':kind,'value':None},'evidence':[{'method':method,'query':query,'indexed_matches':value}],'leads':[],'coverage':{'complete':False,'limitations':['Unenriched positions lack vectors; full population count unknown']}}
            elif kind=='list':
                method=question['method']; query=question['query']; limit=question.get('options',{}).get('limit',20); coverage['limit']=limit
                _,data=self.execute('search',{'query':query,'method':method,'options':{'limit':limit}},oid)
                value=data['results']; leads=value
                if k.count_matches(query,'location' if method=='structural' else method)>limit: limitations.append('Bounded list limit='+str(limit))
                if method=='vector' and k.q('MATCH (n:JItem) WHERE n.active=true AND n.vec IS NULL RETURN count(n)')[0][0]: limitations.append('Unenriched positions lack vectors')
            else:
                if kind=='resolve':
                    rec=self.get(question['id']); resolved=k.resolve(question['id'])
                    if resolved['status']!='exact': raise Fault(resolved['status'],'Original span could not be resolved')
                    value={'id':question['id'],'locator':rec['source'],'version':rec['source']['version'],'integrity':rec['evidence'],'span':rec['location'],'bytes_base64':resolved['bytes_base64'],'text':resolved['text']}
                else:
                    _,data=self.execute(kind,{key:v for key,v in question.items() if key!='kind'},oid)
                    value=data[{'get':'record','neighbors':'edges'}[kind]]
                if kind=='neighbors':
                    f=question.get('filters',{}); limit=f.get('limit',20); coverage['limit']=limit
                    all_edges=[e for e in k.neighbors(question['id']) if (not f.get('relation_types') or e['predicate'] in f['relation_types']) and (f.get('direction','both')=='both' or (e['subject'] if f['direction']=='outgoing' else e['target'])==question['id'])]
                    if len(all_edges)>limit: limitations.append('Bounded neighbors limit='+str(limit))
                    expected=[]
                    for edge in k.expected_observed_neighbors(question['id']):
                        if f.get('relation_types') and edge['predicate'] not in f['relation_types']: continue
                        if f.get('direction','both')!='both' and (edge['subject'] if f['direction']=='outgoing' else edge['target'])!=question['id']: continue
                        expected.append(edge)
                    if any(edge not in all_edges for edge in expected):
                        limitations.append('Expected observed native relationships missing or stale; graph maintenance required')
                leads=[{'id':question['id'],'source':k.get(question['id'])['source']}]
            return ('partial' if limitations else done),{'answer':{'kind':kind,'value':value},'evidence':[{'operation':kind,'question':question,'scope':self.project()}],'leads':leads,'coverage':{'complete':not limitations,'limitations':limitations,**coverage}}
        if op=='search':
            method=a['method']; out=k.search(a['query'],'location' if method=='structural' else method,a.get('options',{}).get('limit',20))
            for row in out: row['method']=method; row['source']=self.get(row['id'])['source']
            return done,{'results':out}
        if op=='enrich_deterministic':
            records=self.selected(a.get('ids'),a.get('sources')); results=[]
            for r in records: results.append({'id':r['id'],**k.enrich_deterministic(r['id'])})
            failures=[r for r in results if r['status'] not in ('complete','unchanged')]
            return ('partial' if failures else done if any(r['status']=='complete' for r in results) else no),{'receipt':{'affected':sum(r['status']=='complete' for r in results),'access_coverage':len(results)-len(failures),'no_op':sum(r['status']=='unchanged' for r in results),'failures':failures,'results':results}}
        if op=='enrich':
            t=a['target']; d=a['delta']; evidence=a['evidence']
            self.require_active(t['id'])
            for e in evidence: self.require_active(e['id'])
            # No synthetic evidence: all endpoints are checked before the native atomic write.
            for relation in d.get('relationships',[]):
                self.require_active(relation['target'])
                if relation['subject']!=t['id'] or relation['target'] not in {e['id'] for e in evidence}:
                    raise Fault('unqualified_relation','Relationship must be from the target to a qualified evidence identity')
            out=k.enrich_delta(t['id'],t['expected_source_version'],d,evidence,oid)
            finding=out['finding']
            return (no if out['status']=='unchanged' else done),{'receipt':{'status':'no_op' if out['status']=='unchanged' else 'accepted','id':t['id'],'touch':k.get(t['id'])['lifecycle']['touch'],'evidence':k.finding_refs(finding),'finding':finding,'visibility':'native record and evidence edges' if out['status']!='unchanged' else 'existing accepted record'}}
        if op=='maintain':
            before=k.maintain(); apply=a.get('apply',False); after=k.maintain(apply=True) if apply else None
            health=k.maintain() if apply else before
            remaining=after['after'] if after else before['issues']
            repairs=[x for x in before['issues'] if x not in remaining] if apply else []
            return done,{'health':health,'findings':before['issues'],'repairs':repairs,'verification':{'applied':apply,'remaining':remaining,'valid':not remaining}}
        if op=='verify':
            ids=set(a['ids']); records=[]; findings=[]
            for i in ids:
                if not k.q('MATCH (n:JItem {id:$id}) RETURN n.id',id=i): raise Fault('invalid_input','Unknown record ID')
                try: records.append(self.get(i))
                except (ValueError,KeyError,TypeError,AttributeError): findings.append({'id':i,'issue':'native_payload_mismatch'})
            try: k.events()
            except ValueError as e: findings.append({'issue':'journal_pending','detail':str(e)})
            for r in records:
                id=r['id']
                for issue in k.verify_record(id):
                    if not any(x.get('id')==id and x.get('issue')==issue for x in findings): findings.append({'id':id,'issue':issue})
                if not any(x.get('id')==id for x in findings):
                    try:
                        if k.validate_okf_asset(k.export_asset(id))!=r: findings.append({'id':id,'issue':'okf_roundtrip_mismatch'})
                    except (ValueError,KeyError): findings.append({'id':id,'issue':'okf_roundtrip_failed'})
            return done,{'findings':findings,'valid':not findings}
        if op in ('reset_enrichment','resonance_reset'):
            ids=a.get('ids'); active=k.records(); active_ids={r['id'] for r in active}
            if ids is not None and not set(ids)<=active_ids: raise Fault('invalid_input','Reset selection must contain active IDs in the bound project')
            selected=active if ids is None else [r for r in active if r['id'] in ids]
            learned_before=k.q('MATCH (u:JUse) RETURN count(u)')[0][0]
            before_digest=sha(dump(active))
            derived_before=sum(r['lifecycle']['touch']>0 or r['proximity'].get('status')=='known' or bool(r['findings']) for r in selected)
            if op=='reset_enrichment': k.reset_enrichment('.','reset_enrichment_ladybug',ids)
            else: k.reset_resonance('.','reset_resonance_ladybug',ids)
            learned_cleared=learned_before-k.q('MATCH (u:JUse) RETURN count(u)')[0][0]
            knowledge_same=before_digest==sha(dump(k.records()))
            return (no if (op=='resonance_reset' and not learned_cleared or op=='reset_enrichment' and not derived_before) else done),{'receipt':{'scope':self.project(),'removed_derived_state':derived_before if op=='reset_enrichment' else 0,'cleared_learned_use':learned_cleared,'retained_knowledge':len(k.records()),'retained_discoveries':len(k.events()),'resonance_effect':'unchanged' if op=='reset_enrichment' else 'cleared','unchanged_knowledge':knowledge_same}}
        if op in ('reset_all','reset_knowledge','rebuild'):
            keys=self.sources(a.get('sources'))
            selections=keys if keys is not None else ['.']
            for key in selections:
                if key!='.' and not k.path(key).is_file(): raise Fault('source_inaccessible','Selected source is missing')
            before={r['id'] for r in k.records() if keys is None or r['source']['key'] in keys}; findings=k.events()
            supplied=[]
            if op=='rebuild':
                supplied=self.validate_external(a['accepted_findings'],findings)
                existing={e['finding']['operation_id'] for e in findings}
                for event in supplied:
                    if event['finding']['operation_id'] not in existing:
                        k.append_event(event); k.append_event({'commit':event['finding']['operation_id']}); existing.add(event['finding']['operation_id'])
                findings=k.events()
            if op=='reset_all':
                counts={table:k.q(f'MATCH (n:{table}) RETURN count(n)')[0][0] for table in ('JItem','JNative','JNativeChunk','JReceipt','JUse')}
                k.reset_all('.','reset_all_ladybug')
                after_counts={table:k.q(f'MATCH (n:{table}) RETURN count(n)')[0][0] for table in counts}
                cleared={table:counts[table]-after_counts[table] for table in counts}
                return done,{'receipt':{'scope':self.project(),'cleared':cleared,'active_records_cleared':len(before),'retained_sources':True,'retained_findings':len(findings)}}
            r=k.reset_knowledge_many(selections,'reset_knowledge_ladybug')
            unresolved=r['unresolved_findings']; failed=[x for x in r['scan']['results'] if x['status']=='failed']
            after={r['id'] for r in k.records() if keys is None or r['source']['key'] in keys}
            relinked=0
            for e in findings:
                if e['id'] not in after:
                    if e in supplied: unresolved.append(e['finding']['operation_id'])
                    continue
                f=e['finding']; edges=k.neighbors(e['id'])
                visible=all(any(edge.get('evidence',{}).get('operation_id')==f['operation_id'] and edge['target']==ref['id'] for edge in edges) for ref in k.finding_refs(f))
                if visible: relinked+=1
                else: unresolved.append(f['operation_id'])
            return ('partial' if unresolved or failed else done),{'receipt':{'scope':self.project(),'removed':len(before),'rebuilt':len(after),'retained_findings':len(findings),'relinked':relinked,'unresolved_findings':unresolved,'failures':failed,'retained_sources':True}}
        if op=='export_okf':
            assets=[]; failures=[]
            for id in a['ids']:
                try: assets.append(k.export_asset(id))
                except (ValueError,KeyError) as e: failures.append({'id':id,'code':str(e)})
            return ('partial' if failures else done),{'assets':assets,'failures':failures}
        if op=='resonance_activate':
            return done,{'results':k.activation(a['cue'],a.get('date'),a.get('limit',20))}
        if op=='resonance_reinforce':
            self.require_active(a['id'])
            key=sha(dump([a['id'],a['retrieval_id']]))
            existing=k.q('MATCH (n:JUse {id:$k}) RETURN n.cue',k=key)
            if not existing and (a['id'],a['retrieval_id']) not in k.retrieved: raise Fault('invalid_input','Independent successful retrieval receipt required')
            res=k.reinforce(a['id'],a['cue'],a['retrieval_id'])
            key=sha(dump([a['id'],a['retrieval_id']]))
            day=k.q('MATCH (n:JUse {id:$k}) RETURN n.day',k=key)[0][0]
            count=k.q('MATCH (n:JUse) WHERE n.item=$i AND n.cue=$c AND n.day=$d RETURN count(n)',i=a['id'],c=a['cue'],d=day)[0][0]
            return (no if res['status']=='unchanged' else done),{'receipt':{'id':a['id'],'date':day,'cue':a['cue'],'count':count}}
        if op=='native_observation': return done,{'observation':k.native_observation(a['id'])}
        if op=='native_reconcile_journal': return done,{'receipt':k.reconcile_journal()}
        raise Fault('unsupported_operation','Operation not implemented','unsupported')

def serve(kit):
    seam=Seam(kit); server=Server('just-in-time-knowledge-ladybug',version='0.3.0')
    @server.list_tools()
    async def tools(): return seam.tools()
    @server.call_tool(validate_input=False)
    async def call(name,arguments):
        op=name.removesuffix('_ladybug')
        if name!=op+'_ladybug': return seam.envelope(op,None,'unsupported',errors=[{'code':'unsupported_operation','message':'Unknown target tool'}])
        return seam.invoke(op,arguments)
    async def run():
        async with stdio_server() as (r,w): await server.run(r,w,server.create_initialization_options())
    asyncio.run(run())
