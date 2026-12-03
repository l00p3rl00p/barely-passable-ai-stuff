from collections import Counter, defaultdict, deque
from datetime import date
from hashlib import sha1
import json, pathlib, copy

def git_blob_hash(text):
    b=text.encode("utf-8")
    return sha1(f"blob {len(b)}\0".encode()+b).hexdigest()

def unique(items):
    by={}
    for x in items:
        if not x.get("id") or x["id"] in by:
            raise ValueError("missing or duplicate ID")
        by[x["id"]]=x
    return by

def dag(edges, ids):
    indegree=dict.fromkeys(ids,0); adj=defaultdict(list)
    for a,b in edges:
        if a not in indegree or b not in indegree: raise ValueError("unknown endpoint")
        indegree[b]+=1; adj[a].append(b)
    q=deque(i for i in ids if indegree[i]==0); n=0
    while q:
        a=q.popleft(); n+=1
        for b in adj[a]:
            indegree[b]-=1
            if indegree[b]==0:q.append(b)
    if n!=len(indegree): raise ValueError("cyclic chronology/ancestry")
    return adj

def source_deltas(snapshots, comparisons, watches):
    by=unique(snapshots); rows={}
    for s in snapshots:
        # Caller obtains trusted full-source fetch receipt at the provider boundary.
        # Recompute the full blob hash here; do not trust a verified flag.
        if not s.get("full_fetch") or len(s["ref"])!=40 or git_blob_hash(s["content"])!=s["sha"]:
            raise ValueError("unverified full snapshot")
        rows[s["id"]]=[(i,line) for i,line in enumerate(s["content"].splitlines(),1) if line.strip()]
    edges=[]
    for e in comparisons:
        a,b=by[e["from"]],by[e["to"]]; r=e.get("receipt",{})
        if (a["path"]!=b["path"] or r.get("status")!="ahead" or r.get("behind_by")!=0 or
            r.get("ahead_by",0)<=0 or r.get("base_commit",{}).get("sha")!=a["ref"] or
            r.get("merge_base_commit",{}).get("sha")!=a["ref"] or
            len(r.get("head",""))<7 or not b["ref"].startswith(r["head"])):
            raise ValueError("unverified ancestry receipt")
        edges.append((a["id"],b["id"]))
    adj=dag(edges,list(by)); out={"deltas":[],"traces":[]}
    for a,b in edges:
        A=Counter(t for _,t in rows[a]); B=Counter(t for _,t in rows[b])
        out["deltas"].append({"from":a,"to":b,"added":sum((B-A).values()),"removed":sum((A-B).values())})
    for path,needle in watches:
        states={i:[n for n,t in rows[i] if needle.casefold() in t.casefold()] for i in by if by[i]["path"]==path}
        changes=[(a,b,("retained" if states[b] else "removed") if states[a] else ("added" if states[b] else "absent")) for a,b in edges if a in states and b in states]
        returns=set()
        for start in (i for i in states if states[i]):
            q=deque([(start,False)]); seen=set()
            while q:
                a,gap=q.popleft()
                if (a,gap) in seen:continue
                seen.add((a,gap))
                for b in adj[a]:
                    if b not in states:continue
                    if gap and states[b]:returns.add((start,b))
                    q.append((b,gap or not states[b]))
        out["traces"].append({"needle":needle,"lines":states,"changes":changes,"sampled_recurrence":sorted(returns)})
    return out

def recurrence(nodes,edges,root,target,cutoff,predicate):
    by=unique(nodes); c=date.fromisoformat(cutoff)
    if root not in by or target not in by:raise ValueError("unknown endpoint")
    for n in nodes:
        if n["state"] not in {"present","absent","unknown"}:raise ValueError("bad state")
        if date.fromisoformat(n["event_min"])>date.fromisoformat(n["event_max"]):raise ValueError("reversed event interval")
    allowed={i for i,n in by.items() if n["predicate"]==predicate and n["status"]=="observed" and n.get("evidence") and date.fromisoformat(n["known_at"])<=c}
    if root not in allowed or target not in allowed:return {"result":"not ascertainable at cutoff"}
    if by[root]["state"]!="present" or by[target]["state"]!="present":return {"result":"present endpoints not established"}
    relation=[]
    for e in edges:
        if e["from"] not in by or e["to"] not in by:raise ValueError("unknown edge endpoint")
        if e["from"] not in allowed or e["to"] not in allowed:continue
        if e.get("kind")!="reported_sequence" or e.get("status")!="observed" or not e.get("evidence") or not e.get("known_at") or date.fromisoformat(e["known_at"])>c:continue
        a,b=e["from"],e["to"]
        if date.fromisoformat(by[a]["event_min"])>date.fromisoformat(by[b]["event_max"]):raise ValueError("time-reversed sequence")
        if date.fromisoformat(by[a]["event_max"])>=date.fromisoformat(by[b]["event_min"]) and not e.get("order_basis"):
            continue # overlapping date bounds need an explicit narrative ordering basis
        relation.append((a,b))
    adj=dag(relation,sorted(allowed))
    q=deque([(root,False,[root])]); seen=set(); reached=False
    while q:
        a,gap,path=q.popleft()
        if (a,gap) in seen:continue
        seen.add((a,gap))
        if a==target:
            reached=True
            if gap:return {"result":"reported recurrence","witness":path}
        for b in adj[a]:q.append((b,gap or by[b]["state"]=="absent",path+[b]))
    return {"result":"interruption not evidenced" if reached else "no admissible witness in sampled graph"}

if __name__=="__main__":
    root=pathlib.Path(__file__).parent
    snaps=[json.loads((root/f"{i}.json").read_text()) for i in ["R0","R1","R2","L0","L1","L2","MR2"]]
    cs=json.loads((root/"compares.json").read_text())
    watches=[("ROADMAP.md","Temporal position, not temporal priority"),("ROADMAP.md","admission + two later semantic passes"),("core/lifecycle.md","| Intelligence enrichment | 2, 3 |"),("core/lifecycle.md","| Opportunistic intelligence enrichment | 2, 3 (one phase) |"),("core/lifecycle.md","after 3 freeze payload and grow outward"),("core/lifecycle.md","| Writer | 0 |"),("core/lifecycle.md","| Deterministic enricher | 1 |")]
    results=source_deltas(snaps,cs,watches)
    assert results["deltas"]==[{"from":"R0","to":"R1","added":8,"removed":0},{"from":"R1","to":"R2","added":2,"removed":3},{"from":"L0","to":"L1","added":23,"removed":5},{"from":"L1","to":"L2","added":2,"removed":2}]
    source="https://openai.com/index/hugging-face-incident-and-the-road-ahead/"
    predicate="populated shared board at reported event/instant"
    N=[dict(id=i,state=s,event_min=lo,event_max=hi,known_at="2026-08-26",predicate=predicate,status="observed",evidence=source) for i,s,lo,hi in [("first","present","2026-05-12","2026-05-12"),("outage","unknown","2026-07-04","2026-07-04"),("clear","absent","2026-07-05","2026-07-08"),("rebuilt","present","2026-07-08","2026-07-08")]]
    E=[dict(**{"from":a,"to":b},kind="reported_sequence",status="observed",known_at="2026-08-26",evidence=source,order_basis="official narrative, clearing before re-establishment" if a=="clear" else "") for a,b in [("first","outage"),("outage","clear"),("clear","rebuilt")]]
    test={}
    def rec(n=N,e=E,cutoff="2026-08-26",r="first",t="rebuilt"):return recurrence(n,e,r,t,cutoff,predicate)["result"]
    def eq(label,actual,expected):
        assert actual==expected,(label,actual,expected)
        test[label]=actual
    def reject(label,fn):
        try:fn()
        except ValueError as ex:test[label]="rejected: "+str(ex)
        else:raise AssertionError(label+" not rejected")
    def modified(seq,index,**updates):
        out=copy.deepcopy(seq);out[index].update(updates);return out
    eq("post-publication recurrence",rec(),"reported recurrence")
    eq("pre-publication cutoff",rec(cutoff="2026-07-27"),"not ascertainable at cutoff")
    eq("unknown interruption",rec(n=modified(N,2,state="unknown")),"interruption not evidenced")
    eq("missing relation",rec(e=E[:-1]),"no admissible witness in sampled graph")
    eq("unobserved root",rec(n=modified(N,0,state="unknown")),"present endpoints not established")
    eq("absent target",rec(n=modified(N,3,state="absent")),"present endpoints not established")
    eq("hypothesis relation",rec(e=modified(E,2,status="hypothesis")),"no admissible witness in sampled graph")
    eq("future relationship",rec(e=modified(E,2,known_at="2026-08-27")),"no admissible witness in sampled graph")
    eq("missing relationship evidence",rec(e=modified(E,2,evidence="")),"no admissible witness in sampled graph")
    eq("same-day order unknown",rec(e=modified(E,2,order_basis="")),"no admissible witness in sampled graph")
    reject("reverse chronology",lambda:rec(e=E+[dict(E[0],**{"from":"rebuilt","to":"first"})]))
    reject("cyclic chronology",lambda:rec(e=E+[dict(E[2],**{"from":"rebuilt","to":"clear"})]))
    reject("duplicate node ID",lambda:rec(n=N+[N[0]]))
    reject("partial content",lambda:source_deltas(modified(snaps,0,content=snaps[0]["content"][:-100]),cs,watches))
    reject("partial fetch",lambda:source_deltas(modified(snaps,0,full_fetch=False),cs,watches))
    reject("duplicate snapshot ID",lambda:source_deltas(snaps+[snaps[0]],cs,watches))
    reject("bare verified flag",lambda:source_deltas(snaps,[{"from":"R0","to":"R1","verified":True}],watches))
    # Synthetic, explicitly test-only branch/merge controls: one branch carries
    # clearing, the other never does; merging is witness-specific.
    B=N+[dict(N[1],id="alternate",event_min="2026-07-06",event_max="2026-07-06",state="present")]
    F=E+[dict(E[0],**{"from":"first","to":"alternate"}),dict(E[0],**{"from":"alternate","to":"rebuilt"})]
    eq("synthetic branch/rejoin with absence witness",rec(n=B,e=F),"reported recurrence")
    eq("synthetic alternate path without clearing witness",rec(n=B,e=F[3:]),"interruption not evidenced")
    report={"hashes_verified":len(snaps),"deltas":results["deltas"],"tests_passed":len(test),"tests":test,"real_witness":recurrence(N,E,"first","rebuilt","2026-08-26",predicate),"scope":"actual snapshots and report-derived graph; synthetic controls indicated in labels"}
    print(json.dumps(report,indent=2))

