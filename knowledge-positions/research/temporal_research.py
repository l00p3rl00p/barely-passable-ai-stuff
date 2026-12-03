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

def run_v1_controls(root):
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
    return report

# Paper II research-only composition; not a native schema or runtime feature.
import ast, argparse, base64, hashlib, resource, subprocess, tempfile, time, tracemalloc
from urllib.parse import quote

def original(s):
    if not s.get("full_fetch") or git_blob_hash(s["content"])!=s["sha"]:
        raise ValueError("source bytes not verified")
    return s

def provenance(s,line,end=None):
    return dict(ref=s["ref"],path=s["path"],blob=s["sha"],lines=[line,end or line])

def lifecycle_graph(s):
    original(s); lines=s["content"].splitlines()
    start=next(i for i,t in enumerate(lines) if t=="### Authoritative touch lifecycle")
    ns=[dict(id="table",match="table",attrs={"kind":"lifecycle table"},evidence=provenance(s,start+1))]
    es=[]; prior=None
    for i,t in enumerate(lines[start+1:],start+2):
        if not t.startswith("| ") or t.startswith("| Stage"):continue
        parts=[v.strip() for v in t.strip("|").split("|")]
        if len(parts)!=3:continue
        stage,touch,behavior=parts
        # Stable comparison is explicit table-role correspondence, not identity merge.
        key={"0":"writer","1":"deterministic","None":stage}.get(touch)
        if touch.startswith("2, 3"):key="intelligence-phase"
        if key is None:raise ValueError("unmapped table role")
        node=dict(id=f"row:{i}",match=key,attrs=dict(stage=stage,touch=touch,behavior=behavior),evidence=provenance(s,i))
        ns.append(node);es.append(dict(id=f"contains:{i}",src="table",dst=node["id"],kind="contains",attrs={}))
        if prior:es.append(dict(id=f"next:{i}",src=prior,dst=node["id"],kind="next",attrs={}))
        prior=node["id"]
        if len(ns)==6:break
    if len(ns)!=6:raise ValueError("incomplete lifecycle table")
    return dict(nodes=ns,edges=es,complete=True,scope="five lifecycle table rows")

def func(s,name):
    original(s); candidates=[n for n in ast.walk(ast.parse(s["content"])) if isinstance(n,ast.FunctionDef) and n.name==name]
    if len(candidates)!=1:raise ValueError("ambiguous function")
    return candidates[0]

def call_graph(s,name):
    f=func(s,name); calls=sorted((n for n in ast.walk(f) if isinstance(n,ast.Call)),key=lambda n:(n.lineno,n.col_offset))
    counts=Counter(ast.dump(c,include_attributes=False) for c in calls)
    ns=[dict(id="function",match=name,attrs=dict(kind="function",name=name),evidence=provenance(s,f.lineno,f.end_lineno))]
    es=[]
    for n,c in enumerate(calls):
        k=ast.dump(c,include_attributes=False); i=f"call:{n}"
        # Repeated identical calls retain positional evidence but have no unique cross-version match.
        ns.append(dict(id=i,match=k if counts[k]==1 else None,candidate_match=k,attrs=dict(call=ast.unparse(c)),evidence=provenance(s,c.lineno,c.end_lineno)))
        es.append(dict(id=f"contains:{n}",src="function",dst=i,kind="contains",attrs={}))
    return dict(nodes=ns,edges=es,complete=True,scope=f"AST calls in {name}")

def structured_diff(a,b):
    if a["scope"]!=b["scope"]:raise ValueError("noncomparable scope")
    def project(g):
        nodes=unique(g["nodes"]); edges=unique(g["edges"])
        cnt=Counter(n["match"] for n in nodes.values() if n["match"] is not None)
        keyed={n["match"]:n for n in nodes.values() if n["match"] is not None and cnt[n["match"]]==1}
        ambiguous=[n for n in nodes.values() if n["match"] is None or cnt[n["match"]]!=1]
        ids={n["id"]:k for k,n in keyed.items()}; pairs=defaultdict(list); unresolved=[]
        for e in edges.values():
            if e["src"] not in nodes or e["dst"] not in nodes:raise ValueError("missing edge endpoint")
            if e["src"] in ids and e["dst"] in ids:
                pairs[(ids[e["src"]], e["kind"], ids[e["dst"]])].append(e)
            else:unresolved.append(e)
        unresolved.extend(e for group in pairs.values() if len(group)!=1 for e in group)
        return keyed,{k:v[0] for k,v in pairs.items() if len(v)==1},ambiguous,unresolved
    A,AE,ambA,ueA=project(a); B,BE,ambB,ueB=project(b)
    def diff(left,right,left_complete,right_complete,left_blocked=(),right_blocked=()):
        common=left.keys()&right.keys()
        return dict(added=[right[k] for k in sorted(right.keys()-left.keys())] if left_complete and not left_blocked else [right[k] for k in sorted(right.keys()-left.keys()) if left_complete and k not in left_blocked],
          removed=[left[k] for k in sorted(left.keys()-right.keys()) if right_complete and k not in right_blocked],
          unknown_left=[right[k] for k in sorted(right.keys()-left.keys()) if not left_complete or k in left_blocked],
          unknown_right=[left[k] for k in sorted(left.keys()-right.keys()) if not right_complete or k in right_blocked],
          retained=[k for k in sorted(common) if left[k]["attrs"]==right[k]["attrs"]],
          changed=[dict(key=k,before=left[k],after=right[k]) for k in sorted(common) if left[k]["attrs"]!=right[k]["attrs"]])
    blockedA={n.get("candidate_match") or n.get("match") for n in ambA}
    blockedB={n.get("candidate_match") or n.get("match") for n in ambB}
    edgeBlockedA={k for k in BE if k[0] in blockedA or k[2] in blockedA}
    edgeBlockedB={k for k in AE if k[0] in blockedB or k[2] in blockedB}
    return dict(nodes=diff(A,B,a["complete"],b["complete"],blockedA,blockedB),edges=diff(AE,BE,a["complete"],b["complete"],edgeBlockedA,edgeBlockedB),
        ambiguous_nodes=[ambA,ambB],unresolved_edges=[ueA,ueB],coverage=[a["complete"],b["complete"]],
        correspondence="explicit match key, never merges occurrence identity")

def main_path_counts(nodes,edges,complete,relation):
    # Input edges must be eligible observed lineage of the declared relation.
    # Report unsupported rather than manufacture conceptual links.
    ids=set(nodes)
    if len(ids)!=len(nodes):raise ValueError("duplicate graph node")
    eligible=[(e["from"],e["to"]) for e in edges if e.get("status")=="observed" and e.get("kind")==relation and e.get("evidence")]
    if len(set(eligible))!=len(eligible):raise ValueError("duplicate lineage edge")
    if not complete or not eligible:return dict(status="insufficient lineage coverage",eligible=len(eligible))
    try: adj=dag(eligible,sorted(ids))
    except ValueError as e:return dict(status="invalid lineage",reason=str(e))
    in_deg=dict.fromkeys(ids,0)
    for a,b in eligible:in_deg[b]+=1
    incoming=in_deg.copy(); q=deque(sorted(i for i in ids if incoming[i]==0)); order=[]
    f=dict.fromkeys(ids,0); sources=sorted(q)
    for i in sources:f[i]=1
    while q:
        a=q.popleft(); order.append(a)
        for b in adj[a]:
            f[b]+=f[a]; incoming[b]-=1
            if not incoming[b]:q.append(b)
    sinks=[i for i in ids if not adj[i]]; back=dict.fromkeys(ids,0)
    for i in sinks:back[i]=1
    for a in reversed(order):
        for b in adj[a]:back[a]+=back[b]
    weights=[dict(src=a,dst=b,paths=f[a]*back[b]) for a,b in eligible]
    return dict(status="computed",relation=relation,total_paths=sum(f[i] for i in sinks),source_paths=f,sink_paths=back,
        edges=weights,alternate_paths=any(in_deg[i]>1 or len(adj[i])>1 for i in ids),
        caveat="counts of paths in scoped relation graph, not conceptual influence")

def verify_native_evidence(k,s):
    original(s); bs=s["content"].encode(); lo,hi=k["evidence"]["byte_span"]
    if hashlib.sha256(bs).hexdigest()!=k["source"]["version"].split(":")[1] or hashlib.sha256(bs[lo:hi]).hexdigest()!=k["evidence"]["span_sha256"]:
        raise ValueError("native evidence digest mismatch")
    if "text" in k["evidence"] and bs[lo:hi].decode()!=k["evidence"]["text"]:raise ValueError("native text mismatch")
    return dict(domain=k["source"]["authority"],id=k["id"],source=k["source"]["key"],version=k["source"]["version"],
        span=[lo,hi],digest=k["evidence"]["span_sha256"],ref=s["ref"],blob=s["sha"])

def compare_mission(s0,s1,c0,c1,mode):
    # This is an explicit source-backed case-specific rule, not a universal semantics engine.
    r0=next(t for t in s0["content"].splitlines() if "If deterministic assessment yields no useful change" in t)
    r1=next(t for t in s1["content"].splitlines() if "If deterministic assessment yields no useful change" in t)
    a,b=func(c0,"_enrich_deterministic"),func(c1,"_enrich_deterministic")
    aa,bb=ast.unparse(a),ast.unparse(b)
    refresh=ast.unparse(func(c0,"refresh"))
    if mode in ("diff","combined"):
        gd=structured_diff(call_graph(c0,"_enrich_deterministic"),call_graph(c1,"_enrich_deterministic"))
        removed_refresh=any("self.refresh(r)"==n["attrs"]["call"] for n in gd["nodes"]["removed"])
    else: removed_refresh="self.refresh(r)" in aa and "self.refresh(r)" not in bb
    unchanged=r0==r1
    new_guard="no_useful_delta" in bb and "record_vector_candidate(r)" in bb
    old_advance="r['lifecycle']['touch'] = 1" in refresh
    return dict(unchanged_requirement=unchanged,old_refresh_removed=removed_refresh,old_refresh_advances_touch=old_advance,
        no_delta_guard_added=new_guard,classification="static defect-correction candidate, unchanged requirement" if all((unchanged,removed_refresh,old_advance,new_guard)) else "insufficient",
        acceptance="runtime not executed in this research")

HF_SOURCE="https://openai.com/index/hugging-face-incident-and-the-road-ahead/"
PRED="populated shared board at reported event/instant"
HF_N=[dict(id=i,state=s,event_min=lo,event_max=hi,known_at="2026-08-26",predicate=PRED,status="observed",evidence=HF_SOURCE) for i,s,lo,hi in [("first","present","2026-05-12","2026-05-12"),("outage","unknown","2026-07-04","2026-07-04"),("clear","absent","2026-07-05","2026-07-08"),("rebuilt","present","2026-07-08","2026-07-08")]]
HF_E=[dict(**{"from":a,"to":b},kind="reported_sequence",status="observed",known_at="2026-08-26",evidence=HF_SOURCE,order_basis="official narrative" if a=="clear" else "") for a,b in [("first","outage"),("outage","clear"),("clear","rebuilt")]]

def table_recurrence(nodes,edges,cutoff):
    # Equivalent table join baseline, using same evidence/relations and cutoff.
    N={n["id"]:n for n in nodes if n["known_at"]<=cutoff}
    if not {"first","rebuilt"}<=N.keys():return "not ascertainable at cutoff"
    if N["first"]["state"]!="present" or N["rebuilt"]["state"]!="present":return "present endpoints not established"
    E=[e for e in edges if e["known_at"]<=cutoff and e["status"]=="observed" and e["kind"]=="reported_sequence" and e["from"] in N and e["to"] in N]
    rows={("first",False)}
    for _ in range(len(N)):
        rows|={(e["to"],gap or N[e["to"]]["state"]=="absent") for a,gap in rows for e in E if a==e["from"]}
    return "reported recurrence" if ("rebuilt",True) in rows else "interruption not evidenced" if ("rebuilt",False) in rows else "no admissible witness in sampled graph"

def run(root):
    ids=["R0","R1","R2","L0","L1","L2","MR2","NL","NR","M0","M1","C0","C1"]
    S={i:original(json.loads((root/f"{i}.json").read_text())) for i in ids}
    kp=[verify_native_evidence(k,S[k["snapshot"]]) for k in json.loads((root/"kps.json").read_text())]
    v1=run_v1_controls(root)
    lifeA,lifeB=lifecycle_graph(S["L1"]),lifecycle_graph(S["NL"])
    assert S["NL"]["sha"]==S["MR2"]["sha"] and S["NR"]["sha"]==S["R0"]["sha"]
    assert [n["attrs"] for n in lifeB["nodes"]]==[n["attrs"] for n in lifecycle_graph(S["L2"])["nodes"]]
    native_line_nodes=[]
    for n in lifeB["nodes"]:
        start,end=n["evidence"]["lines"]
        lines=S["NL"]["content"].splitlines(keepends=True)
        lo=len("".join(lines[:start-1]).encode()); hi=len("".join(lines[:end]).encode())
        if lo>=kp[0]["span"][0] and hi<=kp[0]["span"][1]:
            n["evidence"]["native_kp"]=kp[0]; native_line_nodes.append(n["match"])
    assert "intelligence-phase" in native_line_nodes
    assert b"admission + two later semantic passes" in S["NR"]["content"].encode()[kp[1]["span"][0]:kp[1]["span"][1]]
    # Same-revision check, not a comparison of mismatched source dates.
    roadmap_discrepancy="admission + two later semantic passes" in S["R2"]["content"] and S["NL"]["sha"]==S["MR2"]["sha"]
    ld=structured_diff(lifeA,lifeB); cd=structured_diff(call_graph(S["C0"],"_enrich_deterministic"),call_graph(S["C1"],"_enrich_deterministic"))
    assert [n["key"] for n in ld["nodes"]["changed"]]==["intelligence-phase"]
    assert not ld["nodes"]["added"] and not ld["nodes"]["removed"] and not ld["edges"]["added"] and not ld["edges"]["removed"]
    # Explicitly synthetic branch and incomplete-coverage controls.
    incomplete=copy.deepcopy(lifeB); incomplete["complete"]=False; incomplete["nodes"]=incomplete["nodes"][:-1]
    keep={n["id"] for n in incomplete["nodes"]};incomplete["edges"]=[e for e in incomplete["edges"] if e["src"] in keep and e["dst"] in keep]
    unknown=structured_diff(lifeA,incomplete)
    assert not unknown["nodes"]["removed"] and len(unknown["nodes"]["unknown_right"])==1
    amb=copy.deepcopy(lifeB)
    a=amb["nodes"][-1];a["candidate_match"]=a["match"];a["match"]=None
    amb_result=structured_diff(lifeA,amb)
    assert not amb_result["nodes"]["removed"] and len(amb_result["nodes"]["unknown_right"])==1
    two=main_path_counts(["a","b","c","d"],[dict(**{"from":a,"to":b},kind="ancestry",status="observed",evidence="synthetic test only") for a,b in [("a","b"),("a","c"),("b","d"),("c","d")]],True,"ancestry")
    assert two["total_paths"]==2 and two["alternate_paths"] and all(e["paths"]==1 for e in two["edges"])
    cs=json.loads((root/"compares.json").read_text()); ancestry=[dict(**{"from":e["from"],"to":e["to"]},kind="snapshot_ancestry",status="observed",evidence=e["receipt"]["merge_base_commit"]["sha"]) for e in cs]
    # v1 already validates original bytes and these receipts before paths.
    paths=main_path_counts(["R0","R1","R2","L0","L1","L2"],ancestry,True,"snapshot_ancestry")
    conceptual=main_path_counts(["R0","R1","R2","L0","L1","L2"],ancestry,False,"intellectual_derivation")
    assert conceptual["status"]=="insufficient lineage coverage"
    # Four matched modes. Reuse same immutable evidence pool, same three factual tasks and cutoffs.
    # No LLM scoring or additional query; expected facts were fixed before replay.
    def evaluate(mode):
        change=(lifeA["nodes"][-1]["attrs"]!=lifeB["nodes"][-1]["attrs"]) if mode not in ("diff","combined") else bool(structured_diff(lifeA,lifeB)["nodes"]["changed"])
        mission=compare_mission(S["M0"],S["M1"],S["C0"],S["C1"],mode)
        hf=[(table_recurrence(HF_N,HF_E,c) if mode not in ("lineage","combined") else recurrence(HF_N,HF_E,"first","rebuilt",c,PRED)["result"]) for c in ["2026-07-27","2026-08-26"]]
        return [change, mission["unchanged_requirement"],mission["old_refresh_removed"],mission["old_refresh_advances_touch"],mission["no_delta_guard_added"],hf[0]=="not ascertainable at cutoff",hf[1]=="reported recurrence"]
    timings={}; expected=[True]*7
    for mode in ["baseline","diff","lineage","combined"]:
        samples=[]; cpu_samples=[]; peaks=[]
        for _ in range(3):
            t=time.perf_counter(); cpu=time.process_time(); tracemalloc.start()
            outcome=evaluate(mode)
            _,peak=tracemalloc.get_traced_memory();tracemalloc.stop()
            samples.append(round((time.perf_counter()-t)*1000,3));cpu_samples.append(round((time.process_time()-cpu)*1000,3));peaks.append(peak)
            assert outcome==expected
        timings[mode]=dict(correct=sum(a==b for a,b in zip(outcome,expected)),total=len(expected),elapsed_ms=sorted(samples)[1],cpu_ms=sorted(cpu_samples)[1],peak_traced_bytes=max(peaks),samples_ms=samples,output=outcome)
    report=dict(v1_controls=v1,verified_originals=len(S),native_evidence=kp,native_selected_induced_edges=0,native_graph_rows=native_line_nodes,roadmap_wording_discrepancy=roadmap_discrepancy,
      graph_diff=dict(lifecycle_changed=[dict(key=n["key"],before=n["before"]["attrs"],after=n["after"]["attrs"]) for n in ld["nodes"]["changed"]],lifecycle_edges_changed=len(ld["edges"]["changed"]),ast_added=len(cd["nodes"]["added"]),ast_removed=len(cd["nodes"]["removed"]),ast_ambiguous=[len(v) for v in cd["ambiguous_nodes"]],ast_edge_added=len(cd["edges"]["added"]),ast_edge_removed=len(cd["edges"]["removed"])),
      paths=paths,conceptual_paths=conceptual,synthetic_branch_paths=two["total_paths"],synthetic_incomplete_unknown=len(unknown["nodes"]["unknown_right"]),
      mission=compare_mission(S["M0"],S["M1"],S["C0"],S["C1"],"combined"),benchmark=timings,
      evidence_bytes=sum(len(s["content"].encode()) for s in S.values()),process_peak_rss_platform_units=resource.getrusage(resource.RUSAGE_SELF).ru_maxrss,
      persistent_db_bytes_written=0,scope="matched bounded source-backed deterministic facts, same investigator, not native retrieval latency or independent evaluation")
    return report


# Reproduction manifest uses exact originals, never copies source content into the repository.
REPO="l00p3rl00p/barely-passable-ai-stuff"
MANIFEST={'R0': {'ref': '351565c8907f3ab078b363dfa805c934c3ff9280', 'path': 'ROADMAP.md', 'sha': 'aeec8b50cb2de4c6b973ca48585b853d5166be4b'}, 'R1': {'ref': 'd58e272f31b3e021da9daa27b901ad911ef7a335', 'path': 'ROADMAP.md', 'sha': 'bda8d005b1c5a783987935464c090eef8b5ca019'}, 'R2': {'ref': 'd56798c808608c7f06517ca283ee09f6ee12aaa4', 'path': 'ROADMAP.md', 'sha': '7c5a1aa07367fd4a29a041b464986cf1aa745006'}, 'L0': {'ref': 'e3a7548ae43dc8a9a0b2b35a03a3e11f4c7bb3d8', 'path': 'core/lifecycle.md', 'sha': '6baed476d063417b8e8c1930c6fe0c57c692af65'}, 'L1': {'ref': 'b0de0f3421453992b2acfe2aac8fa312ff06249c', 'path': 'core/lifecycle.md', 'sha': '7478fd74e607c4595b9559e2d75220a9987a9b3a'}, 'L2': {'ref': '9836de38363ff2f8a869ecc22ecdf472a0cf1c78', 'path': 'core/lifecycle.md', 'sha': '8051bfb2b0af633c8631cb4f92ffbaec446537b0'}, 'MR2': {'ref': 'd56798c808608c7f06517ca283ee09f6ee12aaa4', 'path': 'core/lifecycle.md', 'sha': '65a50dc7ced93aafc9272c88a439019068bd1c00'}, 'NL': {'ref': 'bbe87492758149619a28c49c930d8d2856d18cce', 'path': 'core/lifecycle.md', 'sha': '65a50dc7ced93aafc9272c88a439019068bd1c00'}, 'NR': {'ref': '288e56bb92ae59e9e3eadbdada614831d04c475e', 'path': 'ROADMAP.md', 'sha': 'aeec8b50cb2de4c6b973ca48585b853d5166be4b'}, 'M0': {'ref': 'e7a4bba22b18fde74b99877d8e5b672509016523', 'path': 'core/lifecycle.md', 'sha': '71abc3432c090679029c99c5ba427d807ac06997'}, 'M1': {'ref': 'b0de0f3421453992b2acfe2aac8fa312ff06249c', 'path': 'core/lifecycle.md', 'sha': '7478fd74e607c4595b9559e2d75220a9987a9b3a'}, 'C0': {'ref': 'e7a4bba22b18fde74b99877d8e5b672509016523', 'path': 'research/ladybug/jitk_ladybug.py', 'sha': '6cd91d155d1813be41230bc60fdc149aa278bdd6'}, 'C1': {'ref': 'b0de0f3421453992b2acfe2aac8fa312ff06249c', 'path': 'research/ladybug/jitk_ladybug.py', 'sha': '7fc9389ebc65a9a33e8d27a054d89ad87561eb7c'}}
NATIVE_KPS=[{'snapshot': 'NL', 'id': 'ukc:v1:ddac0a4f277f7209d92674c81bbdb26a1ba1623b09c8bc19c4b4327f99c0b00e', 'source': {'authority': 'jitk-knowledge', 'key': 'remote/827a91a3f7108078345cdebdff3e1785c30c98e97c7c162468c4b888fba88c0e/lifecycle.md', 'version': 'sha256:cb2af1d8576c77f1dfd52759cb07a89d9282fd18d17dd13e802ca8e27bb6e334', 'url': 'https://raw.githubusercontent.com/l00p3rl00p/barely-passable-ai-stuff/bbe87492758149619a28c49c930d8d2856d18cce/knowledge-positions/core/lifecycle.md', 'mode': 'reference'}, 'evidence': {'byte_span': [1455, 2171], 'extent': 'source_span', 'span_sha256': '00a718869ffd7ad6b4c76ab3e95a3b36c6e13fe62fd2bebde8f5c64d38d63c07'}}, {'snapshot': 'NR', 'id': 'ukc:v1:b6310d45c65a991fa1ca649fdc46e0a452982441880ad6403f8876ee2644799d', 'source': {'authority': 'jitk-knowledge', 'key': 'remote/9ac4ffaba6c5e68431164d2dc43175259992a6c5980a9a7526e0a0c3fc3d4041/ROADMAP.md', 'version': 'sha256:612e1625a1f3380b8bc0562db7c1598ae188a99a7f42b4a48bbd64bc2117aae6', 'url': 'https://raw.githubusercontent.com/l00p3rl00p/barely-passable-ai-stuff/288e56bb92ae59e9e3eadbdada614831d04c475e/knowledge-positions/ROADMAP.md', 'mode': 'reference'}, 'evidence': {'byte_span': [29116, 30120], 'extent': 'source_span', 'span_sha256': '2411ddb14bb1124ead2b81ee8baf99941a39a3790aee82a47625b3f812510069'}}]
ANCESTRY_PAIRS=[("R0","R1"),("R1","R2"),("L0","L1"),("L1","L2")]
def fetch_inputs(root):
    """Fetch exact authoritative originals through the caller's authorized GitHub CLI."""
    def gh(endpoint):
        return json.loads(subprocess.check_output(["gh","api",endpoint],text=True))
    for i,v in MANIFEST.items():
        endpoint=f"repos/{REPO}/contents/knowledge-positions/{quote(v['path'],safe='/')}?ref={v['ref']}"
        doc=gh(endpoint)
        if doc.get("sha")!=v["sha"] or doc.get("encoding")!="base64":raise ValueError("provider blob mismatch")
        content=base64.b64decode(doc["content"]).decode("utf-8")
        snapshot=dict(id=i,content=content,full_fetch=True,**v)
        original(snapshot)
        (root/f"{i}.json").write_text(json.dumps(snapshot))
    receipts=[]
    for a,b in ANCESTRY_PAIRS:
        ar,br=MANIFEST[a]["ref"],MANIFEST[b]["ref"]
        r=gh(f"repos/{REPO}/compare/{ar}...{br}")
        # The request uses exact head, not an arbitrary client-supplied verified flag.
        if not r.get("commits") or r["commits"][-1]["sha"]!=br:raise ValueError("compare head mismatch")
        r["head"]=br
        receipts.append(dict(**{"from":a,"to":b},receipt=r))
    (root/"compares.json").write_text(json.dumps(receipts))
    (root/"kps.json").write_text(json.dumps(NATIVE_KPS))

def main():
    p=argparse.ArgumentParser();group=p.add_mutually_exclusive_group(required=True);group.add_argument("--inputs",type=pathlib.Path);group.add_argument("--fetch",action="store_true");p.add_argument("--output",type=pathlib.Path);args=p.parse_args()
    if args.fetch:
        with tempfile.TemporaryDirectory() as tmp:
            root=pathlib.Path(tmp);fetch_inputs(root);result=json.dumps(run(root),indent=2,sort_keys=True)+"\n"
    else:result=json.dumps(run(args.inputs),indent=2,sort_keys=True)+"\n"
    if args.output:args.output.write_text(result)
    print(result,end="")

if __name__=="__main__":main()

