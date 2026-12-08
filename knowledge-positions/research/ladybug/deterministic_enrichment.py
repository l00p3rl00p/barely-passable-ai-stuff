"""One native owner, one deterministic post-admission assessment.

No source copy, extra index, LLM, or second writer. The operational assessment
column records no-ops as well as completed deltas. Source preparation is reused
for bounded native transactions; every accepted delta stays on its existing KP.
"""
import os
from uuid import uuid4
from collections import defaultdict
from datetime import datetime, timezone
from time import monotonic
from native_observations import markdown_group, stable_unit
from native_retrieval import _WORD, _DRAWING, _SHEET
from native_values import encode, decode, VALUE_DDL
from compact_record import pack_edge, EDGE_NAMES

RULE='native-touch1-v1'
DEFERRED='explicit-reset'
BATCH=256
# Existing per-source retry interval for a failed source preparation.
RETRY_SECONDS=60
# One step in this many goes to profile backfill while Touch 1 has work.
PROFILE_TURN=4
# source_changed re-verification backs off exponentially (60 s doubling) up
# to this ceiling: a reverted original still self-heals, without re-reading a
# known-changed original every minute.
MAX_RETRY_SECONDS=3600
# Bounded, credential-safe blocked-source readout (source keys and codes only).
BLOCKED_REPORT_LIMIT=20
KNOWN_FAILURES=('invalid_identity','source_changed','source_inaccessible','corrupt_record','incomplete_admission','unresolved_group_target','incomplete_native_payload')

def failure_code(error):
    """Stable public code; never the exception text (may carry provider detail)."""
    return str(error) if str(error) in KNOWN_FAILURES else 'deterministic_assessment_failed'
# The original lexical-hash profile is retained. Bound the automatically
# selected lexical entry points; no vector for a filename-only or markup-only KP.
MAX_VECTOR_BYTES=8192
PENDING="n.active=true AND n.touch=0 AND (n.deterministicAssessment IS NULL OR (n.deterministicAssessment<>$rule AND n.deterministicAssessment<>$deferred))"

def targets(obs, units):
    """Native structural grouping, not semantic inference or parser replacement."""
    result={f'{member}/event':(f'{parent}/event','markdown_event')
            for member,parent in markdown_group(obs).items()}
    nearest={}
    for index,u in enumerate(units):
        if u['kind']!='office_xml_node': continue
        n=u['native']; p=u['parent']; ancestor=nearest.get(p)
        tag=n.get('tag'); ns=n.get('namespace')
        is_group=(ns in _WORD and tag in ('p','tbl','tr','tc','body','sdt')) or (
            ns in _DRAWING and tag=='p') or (ns in _SHEET and tag in ('si','is','c','row','worksheet'))
        # Native hierarchy is already available. A shortcut to an actual
        # enclosing text container improves access from nested text/containers.
        if ancestor is not None and p!=ancestor and (n.get('node_type')=='Text' or is_group):
            result[u['key']]=(units[ancestor]['key'],'office_xml_node')
        nearest[index]=index if is_group else ancestor
    return result

def group_edge(authority, source, member, kind, group):
    from jitk_ladybug import identity
    if not group: return None
    parent, parent_kind=group
    subject=identity(authority,source['key'],source['version'],kind,member)
    target=identity(authority,source['key'],source['version'],parent_kind,parent)
    if subject==target: return None
    if kind=='markdown_event':
        # Preserve established edge identity/provenance for already touched MD.
        evidence={'source_version':source['version'],'start_event':int(parent.split('/')[0]),'member_event':int(member.split('/')[0])}
    else:
        evidence={'source_version':source['version'],'rule':'office-native-group-v1','member_unit':member,'group_unit':parent}
    return {'subject':subject,'target':target,'predicate':'part_of','origin':'deterministic-enrichment','qualification':'derived','evidence':evidence}

def vector_candidate(unit, values, text_output):
    # A file/key/name can supply useful context to a real text vector, but may
    # not be its only token source. Use the actual encoder's token vocabulary.
    from jitk_ladybug import words
    span=unit['span']
    if not text_output or not span or not 0<span[1]-span[0]<=MAX_VECTOR_BYTES:
        return False
    if unit['kind']=='source':
        eligible=True
    elif unit['kind']=='markdown_event':
        event=unit['native'].get('event')
        eligible=isinstance(event,dict) and 'Start' in event
    # Tree-sitter name comes only from the exact observed field-name relationship.
    else:
        eligible=bool(isinstance(unit['native'],dict) and 'native_id' in unit['native'] and unit['native'].get('named') and values['name'])
    return eligible and any(token.strip('_') for token in words(values['lexical']))

def record_vector_candidate(record):
    unit={'kind':record['kind'],'span':record['location']['span'],'native':record['native']['value']}
    return vector_candidate(unit,record['values'],bool(record['values']['lexical']) and record['native']['parser']!='opaque')

# A cooperative standalone scan intentionally releases the native owner between
# documents. Persist only its operational boundary in the same native database.
# Foreground readers continue to see committed Touch 0 evidence.
INTAKE_KEY='cooperative-intake'

def cooperative_pending(k):
    rows=k.q('MATCH (n:JConfig {id:$id}) RETURN n.value',id=INTAKE_KEY)
    return decode(rows[0][0]) if rows else None

def begin_cooperative(k, scope):
    k.verify_file_identity()
    scope=k.key(k.path(scope))
    previous=cooperative_pending(k)
    if previous is not None:
        pid=previous['pid']
        try: os.kill(pid,0)
        except ProcessLookupError: pass
        except PermissionError: raise ValueError('cooperative intake already owned')
        else: raise ValueError('cooperative intake already owned')
        if previous['scope']!=scope:
            raise ValueError('interrupted cooperative intake: resume its original scope')
    run=uuid4().hex
    k.q('MERGE (n:JConfig {id:$id}) SET n.value=$v',id=INTAKE_KEY,
        v=encode({'scope':scope,'pid':os.getpid(),'run':run}))
    return run

def finish_cooperative(k, run):
    k.verify_file_identity()
    pending=cooperative_pending(k)
    if not pending or pending['run']!=run:
        raise ValueError('cooperative intake owner changed')
    k.q('MATCH (n:JConfig {id:$id}) DELETE n',id=INTAKE_KEY)

def stats(k):
    """Native counts; no source resolution or full status audit required here."""
    rows=k.q("MATCH (n:JItem) WHERE n.active=true RETURN n.touch,n.deterministicAssessment,count(n)")
    out={'rule':RULE,'pending':0,'assessed_noop':0,'deferred':0,'touch_1':0,'touch_2_3':0,'active':0,'by_touch':{'0':0,'1':0,'2':0,'3':0,'unknown':0,'other':0}}
    for touch,marker,count in rows:
        out['active']+=count
        bucket=str(touch) if touch in (0,1,2,3) else 'unknown' if touch is None else 'other'
        out['by_touch'][bucket]+=count
        if touch is None: continue
        if touch>=2: out['touch_2_3']+=count
        elif touch==1: out['touch_1']+=count
        elif marker==DEFERRED: out['deferred']+=count
        elif marker==RULE: out['assessed_noop']+=count
        else: out['pending']+=count
    out['cooperative_intake_pending']=cooperative_pending(k) is not None
    from rebuild_recovery import status as rebuild_status
    out['source_rebuild']=rebuild_status(k)
    from proximity_candidates import profile_coverage
    out['proximity_profiles']={m:profile_coverage(k,m) for m in ('ngram_vector','semantic_vector')}
    return out

class Worker:
    """Owned by the existing MCP process; no independent DB connection."""
    def __init__(self):
        self.context=None
        # Profile backfill keeps its own prepared original, so alternating with
        # Touch 1 does not re-read and re-parse a source on every turn.
        self.profile_context=None
        self.turn=0
        self.profile_idle_until=0
        # key -> monotonic retry time; also the skip list for both queries.
        self.blocked={}
        # key -> {'code','stage','version'}: why each source is skipped.
        self.block_reasons={}
        # Set by profile backfill on a new failure; reported once in last.
        self.newly_blocked=None
        # (key,version,code) -> consecutive failures; drives backoff.
        self.attempts={}
        self.last={'state':'idle','assessed':0,'changed':0,'no_op':0,'llm_calls':0}
    def block(self,key,version,code,stage):
        """Skip one failed source and remember why.

        Transient failures retry after RETRY_SECONDS. source_changed means the
        original no longer matches the admitted version: re-verify it with
        exponential backoff (a revert or upstream fix self-heals) instead of a
        full download and parse every minute. An explicit rescan that
        publishes a new admitted version releases the skip immediately.
        """
        self.context=None; self.profile_context=None
        n=self.attempts.get((key,version,code),0)
        self.attempts[(key,version,code)]=n+1
        delay=min(RETRY_SECONDS*2**n,MAX_RETRY_SECONDS) if code=='source_changed' else RETRY_SECONDS
        self.blocked[key]=monotonic()+delay
        self.block_reasons[key]={'code':code,'stage':stage,'version':version}
    def expire_blocks(self,k):
        """Release expired skips; release source_changed early on a new admitted version."""
        now=monotonic()
        for key,until in list(self.blocked.items()):
            reason=self.block_reasons.get(key,{})
            if reason.get('code')=='source_changed':
                rows=k.q('MATCH (r:JReceipt {sourceKey:$key}) RETURN r.version',key=key)
                if not rows or rows[0][0]!=reason.get('version'):
                    # Rescanned (or removed): the old failure no longer applies.
                    self.attempts={a:n for a,n in self.attempts.items() if a[0]!=key}
                    del self.blocked[key]; self.block_reasons.pop(key,None); continue
            if until<=now:
                del self.blocked[key]; self.block_reasons.pop(key,None)
    def blocked_summary(self):
        now=monotonic(); rows=[]
        active=sorted(k for k,until in self.blocked.items() if until>now)
        for key in active[:BLOCKED_REPORT_LIMIT]:
            reason=self.block_reasons.get(key,{})
            rows.append({'source_key':key,'code':reason.get('code','unknown'),'stage':reason.get('stage','unknown'),
                         'retry':'after_rescan_or_backoff' if reason.get('code')=='source_changed' else 'after_seconds',
                         'retry_in_seconds':max(0,round(self.blocked[key]-now))})
        return {'count':len(active),'sources':rows,'truncated':len(active)>BLOCKED_REPORT_LIMIT}
    def prepare(self,k,key,version,ref):
        from jitk_ladybug import identity, sha
        if ref!=identity(k.authority,key,version,'native','source'):
            raise ValueError('invalid_identity')
        # Read and verify original once for all pending positions of this epoch.
        raw=k.source_bytes(key)
        if 'sha256:'+sha(raw)!=version: raise ValueError('source_changed')
        obs=k.read_observation(ref)
        if obs['completion']!='complete': raise ValueError('incomplete_native_payload')
        units,text_output=k.admission_units(key,raw,obs)
        receipt=k.q('MATCH (r:JReceipt {sourceKey:$key}) RETURN r.version,r.count',key=key)
        if receipt!=[[version,len(units)]]: raise ValueError('incomplete_admission')
        if k.q('MATCH (n:JItem) WHERE n.active=true AND n.nativeId=$ref RETURN count(n)',ref=ref)!=[[len(units)]]:
            raise ValueError('incomplete_admission')
        return {'key':key,'version':version,'ref':ref,'file_identity':k.file_identity,'raw':raw,'units':{u['key']:u for u in units},
                'groups':targets(obs,units[1:]),'parser':obs['parser'],'text_output':text_output and obs['parser']!='opaque'}
    def profile_step(self,k):
        """One backfill batch; None when no profile work is available."""
        from proximity_candidates import backfill
        added=backfill(k,self)
        if not added:
            # Looking costs a table scan: do not repeat it on every turn.
            self.profile_context=None
            self.profile_idle_until=monotonic()+RETRY_SECONDS
            return None
        # Migration is derived-access work, not another canonical Touch 1
        # assessment. A blocked source is excluded on the next step so healthy
        # sources still get their turn.
        self.last={'state':'working','assessed':0,'changed':0,'no_op':0,'llm_calls':0,
                   'candidate_profiles':max(0,added),'candidate_blocked':int(added<0),
                   'blocked_sources':len(self.blocked),'groups':0,'vectors':0,
                   'blocked':self.blocked_summary()}
        if added<0 and self.newly_blocked:
            self.last.update(error=self.newly_blocked['code'],newly_blocked=self.newly_blocked)
        self.newly_blocked=None
        return self.last
    def step(self,k):
        from jitk_ladybug import identity, sha, dump, deterministic_proximity
        k.verify_file_identity()
        if cooperative_pending(k) is not None:
            # Discard any prepared source context across the intake boundary.
            self.context=None; self.profile_context=None
            self.last={'state':'intake_pending','assessed':0,'changed':0,'no_op':0,'llm_calls':0}
            return self.last
        self.expire_blocks(k)
        # Every PROFILE_TURN-th step serves profile backfill first, so
        # re-derivation progresses while a long Touch 1 queue drains.
        self.turn+=1
        if self.turn%PROFILE_TURN==0 and monotonic()>=self.profile_idle_until:
            done=self.profile_step(k)
            if done: return done
        params={'rule':RULE,'deferred':DEFERRED,'skip':list(self.blocked)}
        row=[]
        if self.context is not None and self.context['file_identity']==k.file_identity:
            row=k.q('MATCH (n:JItem) WHERE '+PENDING+' AND n.sourceKey=$key AND n.version=$v AND n.nativeId=$ref RETURN n.sourceKey,n.version,n.nativeId LIMIT 1',rule=RULE,deferred=DEFERRED,key=self.context['key'],v=self.context['version'],ref=self.context['ref'])
        if not row:
            row=k.q('MATCH (n:JItem) WHERE '+PENDING+' AND NOT n.sourceKey IN $skip RETURN n.sourceKey,n.version,n.nativeId LIMIT 1',**params)
        if not row:
            done=self.profile_step(k)
            if done: return done
            self.context=None; self.profile_context=None
            self.last={'state':'blocked' if self.blocked else 'idle','assessed':0,'changed':0,'no_op':0,'llm_calls':0,'blocked_sources':len(self.blocked),'blocked':self.blocked_summary()}
            return self.last
        key,version,ref=row[0]
        try:
            if self.context is None or self.context['file_identity']!=k.file_identity or (self.context['key'],self.context['version'],self.context['ref'])!=(key,version,ref):
                self.context=None
                k.remote_cache.clear(); k.remote_observation_cache.clear(); k.remote_fetch_budget=None
                try:
                    self.context=self.prepare(k,key,version,ref)
                    # Verified again from its original: forget its backoff history.
                    self.attempts={a:n for a,n in self.attempts.items() if a[0]!=key}
                finally: k.remote_cache.clear(); k.remote_observation_cache.clear()
            ctx=self.context
            batch=k.q('MATCH (n:JItem) WHERE '+PENDING+' AND n.sourceKey=$key AND n.version=$v AND n.nativeId=$ref RETURN n.id,n.kind,n.unitKey,n.startByte,n.endByte,n.spanHash,n.authorHash,n.machineHash,n.logicalHash,n.record,n.vec IS NOT NULL LIMIT '+str(BATCH),rule=RULE,deferred=DEFERRED,key=key,v=version,ref=ref)
            from proximity_candidates import expected_profiles, publish_rows, configured_model
            model=configured_model()
            changes=[]; vectors=[]; edges=[]; noops=[]; profiles=[]
            source={'authority':k.authority,'key':key,'version':version}
            for id,kind,unit_key,a,b,span_hash,author_hash,machine_hash,logical_hash,extension,has_vector in batch:
                u=ctx['units'].get(unit_key)
                if u is None or kind!=u['kind'] or id!=identity(k.authority,key,version,kind,unit_key):
                    raise ValueError('invalid_identity')
                span=u['span']; body=ctx['raw'][span[0]:span[1]] if span else None
                if (None if a is None else [a,b])!=span or span_hash!=(sha(body) if body is not None else None):
                    raise ValueError('corrupt_record')
                values={'name':u['name'],'lexical':body.decode('utf-8',errors='replace') if body is not None and ctx['text_output'] else ''}
                # Validate the existing writer's exact author evidence before
                # changing any derived field, including no-op assessment.
                if author_hash!=sha(dump({'kind':kind,'values':values,'native':stable_unit(u['native'])})):
                    raise ValueError('corrupt_record')
                e=group_edge(k.authority,source,unit_key,kind,ctx['groups'].get(unit_key))
                p=deterministic_proximity({'source':source,'values':values,'findings':[]}) if vector_candidate(u,values,ctx['text_output']) else None
                if p and p['status']!='known': p=None
                extra=decode(extension) if extension is not None else {'proximity':{'status':'unknown'},'findings':[],'relation_keys':[]}
                if extra.get('findings') or extra.get('proximity',{}).get('status')!='unknown' or has_vector or machine_hash!=sha(dump([])) or logical_hash!=sha(dump([author_hash,machine_hash])):
                    raise ValueError('corrupt_record')
                profile_record={'id':id,'kind':kind,'source':source,'values':values,'findings':[],
                                'location':{'span':span},'native':{'value':u['native'],'parser':ctx['parser']}}
                profiles.append((id,logical_hash,*expected_profiles(profile_record,model)))
                if not e and not p:
                    noops.append(id); continue
                extra.setdefault('relation_keys',[])
                if e:
                    packed=pack_edge(e,dump,sha)
                    if packed['edgeKey'] not in extra['relation_keys']:
                        extra['relation_keys'].append(packed['edgeKey']); edges.append(packed)
                    else: e=None
                if p:
                    vectors.append({'id':id,'vector':p['vector']})
                    extra['proximity']={k:v for k,v in p.items() if k!='vector'}
                if not e and not p: noops.append(id); continue
                changes.append({'id':id,'record':encode(extra)})
            if edges:
                targets_set={e['target'] for e in edges}
                native_targets={x[0] for x in k.q('MATCH (n:JItem) WHERE n.active=true AND n.sourceKey=$key AND n.version=$v AND n.id IN $ids RETURN n.id',key=key,v=version,ids=sorted(targets_set))}
                if targets_set!=native_targets: raise ValueError('unresolved_group_target')
            # Atomic bounded native transaction. Touch advances only on a
            # substantive supported delta; no-op markers aren't knowledge.
            with k.tx():
                if edges:
                    # Existing native edge identity and MERGE; one parameterized
                    # batch avoids repeated COPY allocations on large backlogs.
                    setters=','.join('e.'+name+'=CAST(row.'+name+' AS '+(VALUE_DDL if name=='data' else 'INT64' if name=='ordinal' else 'STRING')+')' for name in EDGE_NAMES[3:])
                    k.q('UNWIND $rows AS row MATCH (a:JItem {id:row.source}),(b:JItem {id:row.target}) MERGE (a)-[e:JEdge {edgeKey:row.edgeKey}]->(b) SET '+setters,rows=edges)
                if changes:
                    k.q('UNWIND $rows AS row MATCH (n:JItem {id:row.id}) SET n.record=CAST(row.record AS '+VALUE_DDL+'),n.touch=1,n.deterministicAssessment=$rule',rows=changes,rule=RULE)
                if vectors:
                    k.q('UNWIND $rows AS row MATCH (n:JItem {id:row.id}) SET n.vec=CAST(row.vector AS FLOAT[512])',rows=vectors)
                if noops:
                    k.q('MATCH (n:JItem) WHERE n.id IN $ids SET n.deterministicAssessment=$rule',ids=noops,rule=RULE)
                publish_rows(k,profiles)
            self.last={'state':'working','assessed':len(batch),'changed':len(changes),'no_op':len(noops),'groups':len(edges),'vectors':len(vectors),'candidate_profiles':sum(1 for p in profiles if p[2] is not None or p[3] is not None),'llm_calls':0,'checked_at':datetime.now(timezone.utc).isoformat()}
            return self.last
        except (ValueError,OSError,KeyError,TypeError,RuntimeError) as error:
            # Never expose provider credentials or raw content. Retry the
            # pending native epoch later; no completed marker for failures.
            code=failure_code(error)
            self.block(key,version,code,'touch1')
            self.last={'state':'blocked','error':code,'assessed':0,'changed':0,'no_op':0,'llm_calls':0,'blocked_sources':len(self.blocked),
                       'newly_blocked':{'source_key':key,'code':code,'stage':'touch1'},'blocked':self.blocked_summary()}
            return self.last
