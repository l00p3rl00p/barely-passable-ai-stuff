"""Existing universal extractor transport; no local parser and no fallback."""
import hashlib, json, os, subprocess, threading
from contextlib import contextmanager
from pathlib import Path

PARSER = 'jitk-extractor-0.1.0@619967b9df02cf71a56c8697f4e3fab1eccbfaf0'

def read_rows(child):
    rows=[]; interrupted_output=False
    for line in child.stdout:
        if interrupted_output: continue
        try:
            if not line.endswith(b'\n'): raise ValueError('incomplete native row')
            row=json.loads(line)
            if not isinstance(row,dict) or row.get('ordinal')!=len(rows): raise ValueError('native row order mismatch')
        except (ValueError,UnicodeError):
            interrupted_output=True
            continue
        rows.append(row)
    child.wait()
    if interrupted_output and not child.returncode: raise ValueError('universal extractor transport invalid')
    return rows,interrupted_output

def extract(raw, key):
    executable=os.environ.get('JITK_LADYBUG_EXTRACTOR','jitk-ladybug-native-adapter')
    try: child=subprocess.Popen([executable,key],stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.PIPE)
    except FileNotFoundError:
        # Name the actual cause; MCP stdio does not inherit the parent environment.
        raise ValueError('universal_extractor_unavailable: set JITK_LADYBUG_EXTRACTOR (MCP: server env) to the built jitk-ladybug-native-adapter') from None
    stderr=[]
    # The existing adapter consumes its source stdin before emitting native rows.
    # Read output one row at a time rather than retaining an additional full
    # transport bytes copy (the Office XML observation can be very large).
    with child:
        diagnostic=threading.Thread(target=lambda:stderr.append(child.stderr.read()))
        diagnostic.start()
        try:
            try: child.stdin.write(raw)
            except BrokenPipeError: pass
            finally:
                try: child.stdin.close()
                except BrokenPipeError: pass
            rows,interrupted_output=read_rows(child)
        except BaseException:
            if child.poll() is None: child.kill()
            child.wait()
            raise
        finally:
            diagnostic.join()
    # Preserve only the complete ordered prefix on interruption; never mark it
    # an admitted or successfully completed extraction.
    return {'parser':PARSER,'payload':rows,'completion':'complete' if not child.returncode else 'partial_or_failed',
            'diagnostic':('extractor exit '+str(child.returncode)+(' (incomplete transport row)' if interrupted_output else '')+' '+stderr[0].decode('utf-8',errors='replace')).rstrip() if child.returncode else None}

class AcquiredSource:
    def __init__(self,child,raw,media_type):
        self.child,self.raw,self.media_type=child,raw,media_type
        self.finished=False
    def command(self,key):
        self.child.stdin.write((json.dumps(key)+'\n').encode())
        self.child.stdin.close()
    def parse(self,key):
        if self.finished: raise ValueError('source reader already consumed')
        self.command(key)
        rows,interrupted=read_rows(self.child)
        self.finished=True
        # Do not expose CLI output or provider error bodies in diagnostics.
        return {'parser':PARSER,'payload':rows,'completion':'complete' if not self.child.returncode else 'partial_or_failed',
                'diagnostic':('extractor exit '+str(self.child.returncode)+(' (incomplete transport row)' if interrupted else '')) if self.child.returncode else None}

@contextmanager
def acquire_source(url,cap,configured):
    """One adapter process: authorised original bytes, then parse or stop.

    No credential or provider stderr crosses the transport. A legacy adapter
    cannot deadlock a caller waiting for the access header: it is bounded.
    """
    from remote_sources import AccessFailure
    executable=os.environ.get('JITK_LADYBUG_EXTRACTOR','jitk-ladybug-native-adapter')
    try: child=subprocess.Popen([executable,'--source-access',url,str(cap)],stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.DEVNULL)
    except OSError: raise AccessFailure('source_reader_protocol_unavailable') from None
    result=[]; access=None
    def initial_read():
        try:
            line=child.stdout.readline(4097)
            if not line.endswith(b'\n') or len(line)>4096: raise ValueError
            header=json.loads(line)
            if not isinstance(header,dict) or header.get('source_access')!=1: raise ValueError
            if header.get('status')=='failed':
                result.append((header,None)); return
            size=header.get('size')
            if header.get('status')!='ok' or type(size) is not int or not 0<=size<=cap: raise ValueError
            raw=child.stdout.read(size)
            if len(raw)!=size: raise ValueError
            media_type=header.get('media_type')
            if media_type is not None and not isinstance(media_type,str): raise ValueError
            result.append((header,raw))
        except (ValueError,OSError,UnicodeError): pass
    with child:
        reader=threading.Thread(target=initial_read,daemon=True)
        try:
            child.stdin.write((json.dumps(configured)+'\n').encode()); child.stdin.flush()
            reader.start(); reader.join(45)
            if reader.is_alive() or not result: raise AccessFailure('source_reader_protocol_unavailable')
            header,raw=result[0]
            if header['status']=='failed': raise AccessFailure(header.get('reason','source_reader_failed'))
            access=AcquiredSource(child,raw,header.get('media_type'))
            yield access
            if not access.finished:
                access.command(None); child.wait(timeout=5); access.finished=True
                if child.returncode: raise AccessFailure('source_reader_protocol_unavailable')
        except (BrokenPipeError,subprocess.TimeoutExpired):
            raise AccessFailure('source_reader_protocol_unavailable') from None
        finally:
            if child.poll() is None: child.kill()
            child.wait()
            if reader.is_alive(): reader.join(1)

def decode_payload(row):
    """Decode the existing transport exactly, sharing equal immutable XML values.

    The serializer repeats the in-scope namespace dictionary array for every
    XML node. Reusing equal values in this temporary Python object graph changes
    neither JSON, node identity nor persisted data; all callers treat native
    Office observations as immutable.
    """
    if row['kind']!='office_xml': return json.loads(row['payload'])
    ns_entries={}; ns_lists={}; names={}
    def hook(value):
        if value.keys()=={'name','uri'} and all(x is None or isinstance(x,str) for x in value.values()):
            # Canonical native namespace definition.
            pair=(value['name'],value['uri'])
            return ns_entries.setdefault(pair,value)
        if isinstance(value.get('namespaces'),list):
            array=value['namespaces']
            key=tuple(id(x) for x in array)
            value['namespaces']=ns_lists.setdefault(key,array)
        for field in ('tag','namespace','node_type'):
            item=value.get(field)
            if isinstance(item,str): value[field]=names.setdefault(item,item)
        return value
    return json.loads(row['payload'],object_hook=hook)


def writer_units(obs):
    """Touch-0 crosswalk; derive positions from stored native fields only."""
    units=[]
    for row in obs['payload']:
        kind=row['kind']; seq=row['ordinal']; value=decode_payload(row)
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
        value=decode_payload(row)
        if row['kind']=='tree_sitter':
            for node in value['nodes']:
                node.pop('native_id',None)
        rows.append(dict(ordinal=row['ordinal'],kind=row['kind'],payload=value))
    out['payload']=rows
    return out

def stable_observation_digest(obs):
    """Same SHA256 as the canonical dump of stable_observation, bounded encoding."""
    digest=hashlib.sha256()
    encoder=json.JSONEncoder(ensure_ascii=False,sort_keys=True,separators=(',',':'))
    parts=[]; size=0
    for part in encoder.iterencode(stable_observation(obs)):
        parts.append(part); size+=len(part)
        if size>=1024*1024:
            digest.update(''.join(parts).encode()); parts=[]; size=0
    if parts: digest.update(''.join(parts).encode())
    return digest.hexdigest()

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
