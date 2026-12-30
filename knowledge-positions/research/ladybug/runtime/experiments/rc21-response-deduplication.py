# Offline research only, not a runtime dependency. Usage: python rc21-response-deduplication.py jitk-dragstart-rc2.1.txt
# Requires zstandard for the independent transport compression control.
import re,time,hashlib,collections,json,zstandard,gzip
from pathlib import Path
import sys
P=Path(sys.argv[1])
raw=P.read_bytes()
def sha(b):return hashlib.sha256(b).hexdigest()
def parse(b):
    end=b.index(b'    pagination:\n')
    starts=list(re.finditer(rb'(?m)^      (\d+):\n        id: ukc:v1:[a-f0-9]{64}\n', b[:end]))
    out=[]
    for i,m in enumerate(starts):
        a=m.start(); z=starts[i+1].start() if i+1<len(starts) else end; r=b[a:z]
        e=re.search(rb'(?m)^        evidence:\n          text:(?:\n(.*?)\n          \[end of text\]\n| ([^\n]*)\n)',r,re.S)
        if not e:continue
        g=1 if e[1] is not None else 2
        t=e[g]; pos=(a+e.start(g),a+e.end(g))
        tail=r[e.end():]
        sp=re.search(rb'(?m)^          native_span:\n(.*?)(?=^          [a-z_0-9]+:)',tail,re.S)
        def field(s,k): 
            v=re.search(rb'(?m)^\s+'+k+rb': ([^\n]+)',s);return v[1] if v else b''
        span=re.search(rb'(?m)^            span \(2 items\):\n              1: (\d+)\n              2: (\d+)\n',sp[1]) if sp else None
        coords=tuple(map(int,span.groups())) if span else None
        group=(field(r[:e.start()],b'authority'),field(r[:e.start()],b'key'),field(r[:e.start()],b'version'),field(sp[1],b'unit') if sp else b'',field(sp[1],b'ordinal') if sp else b'',field(sp[1],b'parser') if sp else b'')
        out.append(dict(n=int(m[1]),t=t,pos=pos,c=coords,g=group,hash=field(tail,b'span_sha256')))
    return out
def patch(b,repls):
    for a,z,t in sorted(repls,reverse=True):b=b[:a]+t+b[z:]
    return b
rows=parse(raw);print('BASE',len(raw),'EVIDENCE',len(rows),sum(len(x['t']) for x in rows),'span hashes equal',sum(sha(x['t']).encode()==x['hash'] for x in rows),flush=True)
assert len(rows)==102
def mark(n,a,z):return f'[[Same evidence as KP #{n}, bytes {a}:{z}]]'.encode()
def containment(b,mode,minimum):
    rows=parse(b); keep=[]; edits=[]; refs=0
    for x in sorted(rows,key=lambda x:(-len(x['t']),x['n'])):
        match=None
        for y in keep:
            if mode=='range':
                if x['g']!=y['g'] or not x['c'] or not y['c'] or len(x['t'])!=x['c'][1]-x['c'][0] or len(y['t'])!=y['c'][1]-y['c'][0]:continue
                d=x['c'][0]-y['c'][0]
                if d<0 or d+len(x['t'])>len(y['t']) or y['t'][d:d+len(x['t'])]!=x['t']:continue
            elif mode=='whole':
                if x['t']!=y['t']:continue
                d=0
            elif mode=='substring':
                d=y['t'].find(x['t'])
                if d<0:continue
            m=mark(y['n'],d,d+len(x['t']))
            if len(x['t'])-len(m)>=minimum:match=m;break
        if match:edits.append((*x['pos'],match));refs+=1
        else:keep.append(x)
    new=patch(b,edits)
    # Existing position metadata and original record ordering remain in the body.
    rec=parse(new);by={x['n']:x['t'] for x in rec};rev=[]
    for x in rec:
        m=re.fullmatch(rb'\[\[Same evidence as KP #(\d+), bytes (\d+):(\d+)\]\]',x['t'])
        if m:
            n,a,z=map(int,m.groups());rev.append((*x['pos'],by[n][a:z]))
    assert patch(new,rev)==b
    return new,refs
# Readable reference to a previously defined returned canonical KP ID. Leave the definition untouched.
def aliases(b,minimum=0):
    # IDs not in returned KP rows keep their first literal occurrence and get additional aliases in a legend.
    pat=re.compile(rb'ukc:v1:[a-f0-9]{64}')
    defs=dict((m[2],int(m[1])) for m in re.finditer(rb'(?m)^      (\d+):\n        id: (ukc:v1:[a-f0-9]{64})\n',b))
    count=collections.Counter(pat.findall(b));newids={};next_n=1
    for k,n in count.most_common():
        if k not in defs and n>=2:
            label=f'[[Other KP #{next_n}]]'.encode()
            if n*(len(k)-len(label))>len(k)+len(label)+7+minimum:newids[k]=label;next_n+=1
    refs={k:f'[[KP #{n}]]'.encode() for k,n in defs.items()}
    refs.update(newids)
    # Preserve the actual ID in its original KP definition. Everywhere else, replace with the reference.
    defined={(m.start(2),m.end(2)) for m in re.finditer(rb'(?m)^      (\d+):\n        id: (ukc:v1:[a-f0-9]{64})\n',b)}
    changes=0
    def f(m):
        nonlocal changes
        if (m.start(),m.end()) in defined:return m[0]
        if m[0] in refs:changes+=1;return refs[m[0]]
        return m[0]
    body=pat.sub(f,b);legend=b'\n[[Other KP identities]]\n'+b''.join(v+b' = '+k+b'\n' for k,v in newids.items()) if newids else b''
    inverse={v:k for k,v in refs.items()}
    dec=re.sub(rb'\[\[(?:Other )?KP #\d+\]\]',lambda m:inverse[m[0]],body)
    assert dec==b
    return body+legend,changes
# Exact repeated contiguous lines, never approximate: references point to original logical line range.
def blocks(b,k,minsave):
    lines=b.splitlines(keepends=True);n=len(lines);index={};out=[];decoded=[];i=0;refs=0;last=0
    while i<n:
        j=index.get(tuple(lines[i:i+k])) if i+k<=n else None
        length=0
        if j is not None and j<i:
            while i+length<n and j+length<i and lines[i+length]==lines[j+length]:length+=1
        marker=f'[[Same as lines {j+1}–{j+length} above]]\n'.encode() if j is not None else b''
        if length>=k and sum(map(len,lines[i:i+length]))-len(marker)>=minsave:
            out.append(marker);decoded.extend(decoded[j:j+length]);refs+=1
            for q in range(i,i+length):
                if q+k<=n:index.setdefault(tuple(lines[q:q+k]),q)
            i+=length
        else:
            out.append(lines[i]);decoded.append(lines[i])
            if i+k<=n:index.setdefault(tuple(lines[i:i+k]),i)
            i+=1
    assert b''.join(decoded)==b
    # Decode the actual rendered blocks independently, no dependence on original array.
    d=[]
    for l in b''.join(out).splitlines(keepends=True):
        m=re.fullmatch(rb'\[\[Same as lines (\d+)\xe2\x80\x93(\d+) above\]\]\n',l)
        if m:
            a,z=map(int,m.groups());d.extend(d[a-1:z])
        else:d.append(l)
    assert b''.join(d)==b
    return b''.join(out),refs
def trial(name,fn,input=raw):
    start=time.perf_counter();output,refs=fn(input);ms=(time.perf_counter()-start)*1000
    print(json.dumps(dict(name=name,bytes=len(output),reduction=round((1-len(output)/len(raw))*100,2),ms=round(ms,2),refs=refs,verified=True)),flush=True)
    return output
for mode in ('whole','range','substring'):
    for threshold in (0,64,256):
        trial(mode+' min savings '+str(threshold),lambda b,m=mode,t=threshold:containment(b,m,t))
e=trial('readable evidence refs',lambda b:containment(b,'substring',0))
a=trial('evidence + canonical KP aliases',aliases,e)
for k in (2,4,8,16):
    trial(f'evidence + aliases + exact blocks k={k}',lambda b,k=k:blocks(b,k,32),a)
# No exact duplicates discarded: transport compression is a separate control, not model context.
for level in (1,3,9,19):
    start=time.perf_counter();z=zstandard.ZstdCompressor(level=level).compress(raw);assert zstandard.ZstdDecompressor().decompress(z)==raw
    print(json.dumps(dict(name=f'zstd transport {level}',bytes=len(z),reduction=round((1-len(z)/len(raw))*100,2),ms=round((time.perf_counter()-start)*1000,2),verified=True)),flush=True)

def logical(b,threshold=0,fields=('source','locator','matched_methods','evidence_status')):
    end=b.index(b'    pagination:\n')
    starts=list(re.finditer(rb'(?m)^      (\d+):\n        id: ukc:v1:[a-f0-9]{64}\n', b[:end]))
    seen={}; changes=[]; by={}; refs=0; counts=collections.Counter()
    for i,m in enumerate(starts):
        a=m.start(); z=starts[i+1].start() if i+1<len(starts) else end; n=int(m[1]); r=b[a:z]
        # Only metadata outside exact evidence text. The fields chosen precede evidence or are not present inside it.
        ev=re.search(rb'(?m)^        evidence:\n',r)
        base=r[:ev.start()] if ev else r
        for field in fields:
            f=field.encode()
            pat=rb'(?m)^        '+f+rb'(?: \(\d+ items\))?:[^\n]*\n(?:^          .*\n)*'
            match=re.search(pat,base)
            if not match:continue
            t=match[0]; key=(f,t)
            if key not in seen:seen[key]=n;by[(n,f)]=t;continue
            prior=seen[key];marker=f'        {field}: [[Same as KP #{prior} {field}]]\n'.encode()
            if len(t)-len(marker)<threshold:continue
            changes.append((a+match.start(),a+match.end(),marker));refs+=1;counts[field]+=1
    new=patch(b,changes)
    rev=re.sub(rb'(?m)^        ([a-z_]+): \[\[Same as KP #(\d+) \1\]\]\n',lambda m:by[(int(m[2]),m[1])],new)
    assert rev==b
    print('field refs',dict(counts),flush=True)
    return new,refs
def groups(b,threshold=0):
    a=b.index(b'    pagination:\n');z=b.index(b'    searcher_note:',a)
    region=b[a:z];seen={};by={};changes=[];counts=0
    fields=list(re.finditer(rb'(?m)^        ([a-z_]+):\n(          ids \(\d+ items\):\n(?:^            \d+: [^\n]+\n)*)',region))
    for m in fields:
        name,t=m[1],m[2]
        if t not in seen:seen[t]=name;by[name]=t;continue
        prior=seen[t];marker=b'          ids: [[Same ordered KP list as '+prior+b']]\n'
        if len(t)-len(marker)<threshold:continue
        changes.append((a+m.start(2),a+m.end(2),marker));counts+=1
    new=patch(b,changes)
    rev=re.sub(rb'(?m)^          ids: \[\[Same ordered KP list as ([a-z_]+)\]\]\n',lambda m:by[m[1]],new)
    assert rev==b
    return new,counts
# Range union, compute total exact bytes of source evidence segments.
by=collections.defaultdict(list);outside=[]
for r in rows:
    if r['c'] and len(r['t'])==r['c'][1]-r['c'][0]:by[r['g']].append(r)
    else:outside.append(r)
union=0;overlap=0;segments=0
for g,rs in by.items():
    cur=None
    for x in sorted(rs,key=lambda r:(r['c'][0],-r['c'][1])):
        a,z=x['c']
        if cur is None or a>cur[1]:
            if cur: union+=len(cur[2]);segments+=1
            cur=[a,z,x['t']];continue
        if a<cur[1]:
            n=min(cur[1]-a,z-a)
            if cur[2][a-cur[0]:a-cur[0]+n]!=x['t'][:n]:
                print('range conflict',x['n'],g,flush=True);break
            overlap+=n
        if z>cur[1]:cur[2]+=x['t'][cur[1]-a:];cur[1]=z
    if cur:union+=len(cur[2]);segments+=1
print('union evidence',union+sum(len(r['t']) for r in outside),'segments',segments,'excluded',len(outside),'overlap bytes verified',overlap)
e=trial('ranges evidence only',lambda b:containment(b,'range',64))
for t in (0,32,64):
    l=trial(f'evidence + named metadata refs, min {t}',lambda b,t=t:logical(b,t),e)
    g=trial(f'evidence + named metadata + identical algo lists, min {t}',lambda b,t=t:groups(b,t),l)
    if t==32:
        trial('same + canonical KP references',aliases,g)

