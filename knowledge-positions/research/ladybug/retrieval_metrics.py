"""Bounded owner-local operational counters, not knowledge or resonance."""
from collections import Counter, OrderedDict
from datetime import datetime, timezone
from threading import RLock
from uuid import uuid4

OPERATIONS=frozenset(('search','answer','resolve','get','neighbors','native_observation','resonance_activate','native_working_set'))
OUTCOMES=('jitk_sufficient','independent_verification','external_fallback')
MAX_RECEIPTS=4096

def returned_extent(op,data):
    """Measure evidence bytes delivered, not source reads, tokens or wire size."""
    if op=='answer':
        a=data.get('answer',{}); value=a.get('value'); kind=a.get('kind')
        if kind=='list': return returned_extent('search',{'results':value or []})
        if kind=='resolve' and isinstance(value,dict): return returned_extent('resolve',{'source':value})
        return {'extent':'knowledge_answer' if value is not None else 'none','positions':int(value is not None),'evidence_bytes':0}
    if op=='search':
        rows=data.get('results',[]); passages=[r['evidence'] for r in rows if isinstance(r.get('evidence'),dict) and isinstance(r['evidence'].get('text'),str)]
        extent='whole_original_in_passage' if any(e.get('extent')=='whole_original' for e in passages) else 'bounded_passages' if passages else 'kp_leads' if rows else 'none'
        return {'extent':extent,'positions':len(rows),'evidence_bytes':sum(len(e['text'].encode('utf8')) for e in passages)}
    if op=='resolve':
        source=data.get('source',{}); b=source.get('bytes_base64')
        if not isinstance(b,str): return {'extent':'none','positions':0,'evidence_bytes':0}
        return {'extent':'whole_original' if source.get('kind')=='source' else 'kp_span','positions':1,'evidence_bytes':len(b)*3//4-b[-2:].count('=')}
    if op=='native_observation': return {'extent':'native_observation' if data.get('observation') else 'none','positions':0,'evidence_bytes':0}
    if op=='get': return {'extent':'kp_record' if data.get('record') else 'none','positions':int(bool(data.get('record'))),'evidence_bytes':0}
    rows=data.get('edges',data.get('results',[]))
    return {'extent':'kp_leads' if rows else 'none','positions':len(rows),'evidence_bytes':0}

def now(): return datetime.now(timezone.utc).isoformat()

def classify(op,outcome,data):
    if outcome not in ('completed','partial','no_op'):
        return 'failed'
    if op=='answer':
        a=data.get('answer',{}); kind=a.get('kind'); value=a.get('value')
        if kind=='list': rows=value or []
        elif kind=='count': return 'verified_answer' if outcome=='completed' and value is not None else 'no_evidence'
        elif kind=='resolve': return 'verified_source' if isinstance(value,dict) and value.get('bytes_base64') is not None else 'no_evidence'
        else: return 'lead_only' if value else 'no_evidence'
    elif op=='search': rows=data.get('results',[])
    elif op=='resolve': return 'verified_source' if data.get('source',{}).get('bytes_base64') is not None else 'no_evidence'
    elif op=='native_observation': return 'native_observation' if data.get('observation') else 'no_evidence'
    else: return 'lead_only' if any(data.get(k) for k in ('record','edges','results')) else 'no_evidence'
    if any(r.get('currency')=='exact' and isinstance(r.get('evidence'),dict) and r['evidence'].get('text','').strip() for r in rows):
        return 'verified_passage'
    return 'lead_only' if rows else 'no_evidence'

class RetrievalMetrics:
    def __init__(self):
        self.epoch=uuid4().hex
        self.started_at=now()
        self.events=OrderedDict()
        self.observed=Counter()
        self.operations=Counter()
        self.feedback=Counter()
        self.guidance=Counter()
        self.skill_fetch=Counter()
        self.last={}
        self.partial=0
        self.extents=Counter(); self.returned_positions=0; self.evidence_bytes=0
        self.lock=RLock()
    def observe(self,op,outcome,data):
        with self.lock:
            timestamp=now()
            if data.get('skill_guidance'):
                self.guidance[data['skill_guidance']['name']]+=1
                self.last['skill_recommended']=timestamp
            if op=='native_skill' and outcome=='completed':
                for s in data.get('skills',[]):
                    self.skill_fetch[s['name']]+=1
                self.last['skill_fetched']=timestamp
            if op not in OPERATIONS: return None
            category=classify(op,outcome,data)
            extent=returned_extent(op,data)
            self.extents[extent['extent']]+=1
            self.returned_positions+=extent['positions']; self.evidence_bytes+=extent['evidence_bytes']
            event_id=uuid4().hex
            self.observed[category]+=1; self.operations[op]+=1
            self.partial+=outcome=='partial'
            self.last['retrieval']=timestamp
            self.events[event_id]={'classification':category,'feedback':None}
            if len(self.events)>MAX_RECEIPTS: self.events.popitem(last=False)
            return {'event_id':event_id,'classification':category,'observed_at':timestamp,**extent}
    def resource(self,uri):
        with self.lock:
            self.skill_fetch[uri.split('/')[3]]+=1
            self.last['skill_fetched']=now()
    def report(self,event_id,outcome):
        with self.lock:
            event=self.events.get(event_id)
            if event is None: raise ValueError('unknown_retrieval_receipt')
            prior=event['feedback']
            if prior is not None and prior!=outcome: raise ValueError('conflicting_retrieval_feedback')
            if prior is not None: return False
            # A caller may report a successful external recovery after any
            # retrieval, but cannot say failed/empty data alone was sufficient.
            if outcome=='jitk_sufficient' and event['classification'] in ('failed','no_evidence'):
                raise ValueError('no_returned_evidence')
            event['feedback']=outcome; self.feedback[outcome]+=1
            self.last[outcome]=now()
            return True
    def snapshot(self):
        with self.lock:
            total=sum(self.observed.values()); reported=sum(self.feedback.values())
            return {'owner_epoch':self.epoch,'started_at':self.started_at,
                    'basis':'operation counts since this native owner metrics window began; feedback is explicitly caller-reported, never inferred',
                    'retrieval_operations':total,'by_operation':dict(self.operations),
                    'returned':{k:self.observed[k] for k in ('verified_passage','verified_source','verified_answer','native_observation','lead_only','no_evidence','failed')},
                    'partial_operations':self.partial,'return_extent':dict(self.extents),'returned_positions':self.returned_positions,'returned_evidence_bytes':self.evidence_bytes,'caller_reported':{k:self.feedback[k] for k in OUTCOMES},
                    'reported':reported,'unreported':total-reported,
                    'skill_recommendations':dict(self.guidance),'skill_fetches':dict(self.skill_fetch),
                    'last_observed_at':dict(self.last),'feedback_window':len(self.events),'feedback_window_limit':MAX_RECEIPTS}
