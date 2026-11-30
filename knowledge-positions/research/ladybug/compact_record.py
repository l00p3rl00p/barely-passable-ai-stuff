"""Physical column crosswalk, not a change to canonical Knowledge Positions.
Native source payload is stored once by the emitter. Touch-0 observed containment
is reconstructible from its exact ordered native units. Native JEdge still owns
the independently checkable graph projection. Only non-reconstructible deltas
are stored in the record extension column.
"""
import hashlib
from native_values import VALUE_TYPE, VALUE_DDL, encode, decode
import pyarrow as pa
FIELDS = [('id',pa.string()),('sourceKey',pa.string()),('version',pa.string()),('active',pa.bool_()),
          ('kind',pa.string()),('unitKey',pa.string()),('startByte',pa.int64()),('endByte',pa.int64()),
          ('startChar',pa.int64()),('endChar',pa.int64()),('nameFromSpan',pa.bool_()),
          ('locationUnit',pa.string()),('name',pa.string()),('lexical',pa.string()),('nativeId',pa.string()),
          ('spanHash',pa.string()),('authorHash',pa.string()),('machineHash',pa.string()),('logicalHash',pa.string()),
          ('touch',pa.int32()),('hasLink',pa.bool_()),('record',VALUE_TYPE),('searchable',pa.string())]
ITEM_SCHEMA=pa.schema(FIELDS)
NAMES=[name for name,_ in FIELDS]
COLUMNS=','.join(NAMES)
SELECT=','.join('n.'+name for name in NAMES)
DDL='CREATE NODE TABLE IF NOT EXISTS JItem('+','.join(
    name+' '+(VALUE_DDL if typ==VALUE_TYPE else 'STRING' if typ==pa.string() else 'BOOL' if typ==pa.bool_() else 'INT32' if typ==pa.int32() else 'INT64')+(' PRIMARY KEY' if name=='id' else '')
    for name,typ in FIELDS)+', vec FLOAT[512])'
# Native typed fields: search the actual accepted finding values, never a text copy.
# Finding status is checked on the same object (parent ordinal).
_MACHINE=("ANY(x IN n.record WHERE struct_extract(x,'owner')>=0 "
          "AND (lower(struct_extract(x,'text')) CONTAINS qj OR lower(struct_extract(x,'field')) CONTAINS qj) "
          "AND NOT list_contains(excluded,struct_extract(x,'owner')))")
LEXICAL_WITH=(" WITH n,s,lower($q) AS qj,"
              "list_transform(list_filter(n.record,x -> struct_extract(x,'field')='status' "
              "AND struct_extract(x,'text')='unresolved'),x -> struct_extract(x,'parent')) AS excluded ")
LEXICAL=f"(lower(n.sourceKey) CONTAINS lower($q) OR lower(coalesce(n.name,'')) CONTAINS lower($q) OR lower(coalesce(n.lexical,substring(s.sourceText,n.startChar+1,n.endChar-n.startChar),'')) CONTAINS lower($q) OR {_MACHINE})"

def pack_finding(f):
    # Multi-evidence retains the first reference exactly once physically.
    out=dict(f); refs=out.get('evidence_refs')
    if refs:
        expected={'evidence_id':refs[0]['id'],'evidence_quote':refs[0]['quote'],'qualification':refs[0]['qualification']}
        if any(out.get(k)!=v for k,v in expected.items()): raise ValueError('inconsistent primary evidence')
        for key in expected: out.pop(key)
    return out

def unpack_finding(f):
    out=dict(f); refs=out.get('evidence_refs')
    if refs:
        for key,value in [('evidence_id',refs[0]['id']),('evidence_quote',refs[0]['quote']),('qualification',refs[0]['qualification'])]:
            if key in out and out[key]!=value: raise ValueError('inconsistent primary evidence')
            out[key]=value
    return out

def pack(r, dump, char_span=None):
    expected={'schema','id','source','kind','unit_key','normalization','location','relations','proximity','values','native','evidence','lifecycle','findings','evolution'}
    if set(r)!=expected: raise ValueError('unmapped logical record fields')
    s=r['source']; l=r['location']; n=r['native']; e=r['evolution']
    for value,fields in [(s,{'authority','key','version'}),(l,{'status','unit','span'}),(n,{'parser','observation_id','value'}),
                         (e,{'profile','author_sha256','machine_sha256','logical_sha256'}),(r['values'],{'name','lexical'}),
                         (r['evidence'],{'source_sha256','span_sha256'}),(r['lifecycle'],{'touch'})]:
        if set(value)!=fields: raise ValueError('unmapped logical record fields')

    span=l['span'] or [None,None]
    chars=char_span or [None,None]
    name_ref=char_span is not None and r['values']['name'] is not None and r['values']['name']==r['values']['lexical']
    event=n['value'].get('event') if isinstance(n['value'],dict) else None
    start=event.get('Start') if isinstance(event,dict) else None
    extra={'proximity':{k:v for k,v in r['proximity'].items() if k!='vector'},'findings':[pack_finding(f) for f in r['findings']],
           'relation_keys':[hashlib.sha256(dump(x).encode()).hexdigest() for x in r['relations'] if not (x['origin']=='native-parser' and x['predicate']=='contains')]}
    # Empty touch-zero extension maps to NULL; all information is reconstructible.
    extension=None if extra=={'proximity':{'status':'unknown'},'findings':[],'relation_keys':[]} else encode(extra)
    return dict(id=r['id'],sourceKey=s['key'],version=s['version'],active=True,kind=r['kind'],unitKey=r['unit_key'],
                startByte=span[0],endByte=span[1],startChar=chars[0],endChar=chars[1],nameFromSpan=name_ref,locationUnit=l['unit'],name=None if name_ref else r['values']['name'],lexical=None if char_span is not None else r['values']['lexical'],
                nativeId=n['observation_id'],spanHash=r['evidence']['span_sha256'],authorHash=e['author_sha256'],
                machineHash=e['machine_sha256'],logicalHash=e['logical_sha256'],touch=r['lifecycle']['touch'],
                hasLink=isinstance(start,dict) and 'Link' in start,record=extension,searchable=None)

def unpack(row, authority, native, observed):
    v=dict(zip(NAMES,row)); span=None if v['startByte'] is None else [v['startByte'],v['endByte']]
    extra=decode(v['record']) if v['record'] is not None else {'proximity':{'status':'unknown'},'findings':[],'relations':[]}
    return {'schema':'ukc/1','id':v['id'],'source':{'authority':authority,'key':v['sourceKey'],'version':v['version']},
      'kind':v['kind'],'unit_key':v['unitKey'],'normalization':'ladybug-universal-v1',
      'location':{'status':'known' if span else 'unknown','unit':v['locationUnit'],'span':span},
      'relations':observed+extra.get('relations',[]),'proximity':extra['proximity'],'values':{'name':v['name'],'lexical':v['lexical']},
      'native':{'parser':native['parser'],'observation_id':v['nativeId'],'value':native['value']},
      'evidence':{'source_sha256':v['version'].removeprefix('sha256:'),'span_sha256':v['spanHash']},
      'lifecycle':{'touch':v['touch']},'findings':[unpack_finding(f) for f in extra['findings']],
      'evolution':{'profile':'ladybug-logical-v1','author_sha256':v['authorHash'],'machine_sha256':v['machineHash'],'logical_sha256':v['logicalHash']}}

EDGE_FIELDS=[('source',pa.string()),('target',pa.string()),('edgeKey',pa.string()),('predicate',pa.string()),
             ('origin',pa.string()),('qualification',pa.string()),('ordinal',pa.int64()),
             ('childKey',pa.string()),('sourceVersion',pa.string()),('data',VALUE_TYPE)]
EDGE_SCHEMA=pa.schema(EDGE_FIELDS)
EDGE_NAMES=[name for name,_ in EDGE_FIELDS]
EDGE_SELECT='a.id,b.id,'+','.join('e.'+name for name in EDGE_NAMES[2:])
EDGE_DDL='CREATE REL TABLE IF NOT EXISTS JEdge(FROM JItem TO JItem,'+','.join(name+' '+(VALUE_DDL if typ==VALUE_TYPE else 'INT64' if typ==pa.int64() else 'STRING') for name,typ in EDGE_FIELDS[2:])+')'

def pack_edge(e,dump,sha):
    evidence=e['evidence']; contains=e['origin']=='native-parser' and e['predicate']=='contains'
    details={'evidence':{k:v for k,v in evidence.items() if k not in ('child_key','source_version','references')}}
    if 'references' in evidence:
        if e['origin']!='accepted-discovery' or not evidence.get('operation_id'): raise ValueError('unowned evidence references')
        details['references_from_finding']=True
    more={k:v for k,v in e.items() if k not in ('subject','target','predicate','origin','qualification','order','evidence')}
    if more: details['extra']=more
    return dict(source=e['subject'],target=e['target'],edgeKey=sha(dump(e)),predicate=e['predicate'],
                origin=e['origin'],qualification=e['qualification'],ordinal=e.get('order'),
                childKey=evidence.get('child_key'),sourceVersion=evidence.get('source_version'),
                data=None if contains else encode(details))

def unpack_edge(row,dump,sha,reference_lookup=None):
    v=dict(zip(EDGE_NAMES,row))
    if v['data'] is None:
        if v['predicate']!='contains' or v['origin']!='native-parser':
            raise ValueError('missing edge data')
        e={'subject':v['source'],'target':v['target'],'predicate':v['predicate'],'origin':v['origin'],
           'qualification':v['qualification'],'order':v['ordinal'],
           'evidence':{'child_key':v['childKey'],'source_version':v['sourceVersion']}}
    else:
        details=decode(v['data'])
        if 'subject' in details: # existing native row, validate without rewriting
            e=details
        else:
            if not isinstance(details.get('evidence'),dict): raise ValueError('invalid edge evidence')
            evidence=dict(details['evidence'])
            if details.get('references_from_finding'):
                if reference_lookup is None: raise ValueError('finding evidence resolver required')
                evidence['references']=reference_lookup(v['source'],evidence['operation_id'])
            if v['sourceVersion'] is not None: evidence['source_version']=v['sourceVersion']
            if v['childKey'] is not None: evidence['child_key']=v['childKey']
            e={'subject':v['source'],'target':v['target'],'predicate':v['predicate'],'origin':v['origin'],
               'qualification':v['qualification'],'evidence':evidence,**details.get('extra',{})}
            if v['ordinal'] is not None: e['order']=v['ordinal']
    expected=pack_edge(e,dump,sha)
    if any(expected[k]!=v[k] for k in EDGE_NAMES if k!='data'):
        raise ValueError('native edge mismatch')
    return e
