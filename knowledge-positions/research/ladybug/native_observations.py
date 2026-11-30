"""Existing universal extractor transport; no local parser and no fallback."""
import json, os, subprocess
from pathlib import Path

PARSER = 'jitk-extractor-0.1.0@619967b9df02cf71a56c8697f4e3fab1eccbfaf0'

def extract(raw, key):
    executable=os.environ.get('JITK_LADYBUG_EXTRACTOR','jitk-ladybug-native-adapter')
    try: p=subprocess.run([executable,key],input=raw,stdout=subprocess.PIPE,stderr=subprocess.PIPE)
    except FileNotFoundError:
        # Name the actual cause; MCP stdio does not inherit the parent environment.
        raise ValueError('universal_extractor_unavailable: set JITK_LADYBUG_EXTRACTOR (MCP: server env) to the built jitk-ladybug-native-adapter') from None
    rows=[json.loads(line) for line in p.stdout.splitlines()]
    if [r['ordinal'] for r in rows]!=list(range(len(rows))):
        raise ValueError('universal extractor transport order mismatch')
    # Store all supplied outputs, including failure-prefix output. Failure must
    # remain visible and must not be represented as successfully admitted.
    return {'parser':PARSER,'payload':rows,'completion':'complete' if not p.returncode else 'partial_or_failed',
            'diagnostic':p.stderr.decode('utf-8',errors='replace') if p.returncode else None}

def writer_units(obs):
    """Touch-0 crosswalk; derive positions from stored native fields only."""
    units=[]
    for row in obs['payload']:
        kind=row['kind']; seq=row['ordinal']; value=json.loads(row['payload'])
        if kind=='tree_sitter':
            base=len(units)
            for i,node in enumerate(value['nodes']):
                parent=node['parent']
                units.append(dict(key=f'{seq}/node/{i}',kind=node['kind'],name=None,
                    span=[node['start_byte'],node['end_byte']],
                    parent=None if parent is None else base+parent,native=node))
        elif kind=='office_xml':
            base=len(units); indices={n['id']:base+i for i,n in enumerate(value['nodes'])}
            for node in value['nodes']:
                units.append(dict(key=f"{seq}/xml/{node['id']}",kind='office_xml_node',
                    name=node.get('tag') or None,span=None,parent=indices.get(node['parent']),native=node))
        elif kind=='markdown':
            # Native Markdown events are sequential; Start/End grouping belongs to touch 1.
            # UTF-16 input may have been transcoded, so the writer cannot claim original byte coordinates.
            span=value['range'] if not any(r['kind']=='text' for r in obs['payload'][:seq]) else None
            event=value['event']
            literal=event.get('Text') if isinstance(event,dict) else None
            units.append(dict(key=f'{seq}/event',kind='markdown_event',name=literal,span=span,parent=None,native=value))
        else:
            units.append(dict(key=f'{seq}/output',kind=kind,name=None,span=None,parent=None,native=value))
    return units

def stable_observation(obs):
    """Only for independent reparse comparisons; native IDs are process-local.
    Original serialized payload is never modified in storage.
    """
    out=dict(obs)
    rows=[]
    for row in obs['payload']:
        value=json.loads(row['payload'])
        if row['kind']=='tree_sitter':
            for node in value['nodes']:
                node.pop('native_id',None)
        rows.append(dict(ordinal=row['ordinal'],kind=row['kind'],payload=value))
    out['payload']=rows
    return out

def stable_unit(value):
    if isinstance(value,dict) and 'native_id' in value:
        return {k:v for k,v in value.items() if k!='native_id'}
    return value

def markdown_group(obs, ordinal=None):
    """Return nearest source-observed Start event enclosing this event.
    Only matching native Start/End tags establish a group; unmatched stays unknown.
    """
    def tag(v):
        return next(iter(v)) if isinstance(v,dict) else v
    stack=[]; groups={}; matched=set()
    for row in obs['payload']:
        if row['kind']!='markdown': continue
        i=row['ordinal']; event=json.loads(row['payload'])['event']
        if isinstance(event,dict) and 'Start' in event:
            if stack: groups[i]=stack[-1][0]
            stack.append((i,tag(event['Start'])))
        elif isinstance(event,dict) and 'End' in event:
            if stack and stack[-1][1]==tag(event['End']):
                groups[i]=stack[-1][0]; matched.add(stack.pop()[0])
            else:
                stack.clear()
        elif stack:
            groups[i]=stack[-1][0]
    if ordinal is None:
        return {member:parent for member,parent in groups.items() if parent in matched}
    parent=groups.get(ordinal)
    return parent if parent in matched else None
