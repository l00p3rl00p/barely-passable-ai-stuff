from collections import Counter, defaultdict, deque
from datetime import date
from hashlib import sha1, sha256
import json, pathlib, copy, base64, sys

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

def source_deltas(snapshots, comparisons, watches, repository="l00p3rl00p/barely-passable-ai-stuff"):
    by=unique(snapshots); rows={}; source_ids=set()
    for s in snapshots:
        # Caller obtains trusted full-source fetch receipt at the provider boundary.
        # Recompute the full blob hash here; do not trust a verified flag.
        if not s.get("full_fetch") or len(s["ref"])!=40 or any(c not in "0123456789abcdef" for c in s["ref"]) or git_blob_hash(s["content"])!=s["sha"] or s.get("repository",repository)!=repository:
            raise ValueError("unverified full snapshot")
        source_id=(repository,s["ref"],s["path"])
        if source_id in source_ids:raise ValueError("duplicate canonical source identity")
        source_ids.add(source_id)
        rows[s["id"]]=[(i,line) for i,line in enumerate(s["content"].splitlines(),1) if line.strip()]
    edges=[]
    for e in comparisons:
        a,b=by[e["from"]],by[e["to"]]; r=e.get("receipt",{})
        if (a["path"]!=b["path"] or r.get("repository_full_name")!=repository or r.get("base")!=a["ref"] or r.get("status")!="ahead" or r.get("behind_by")!=0 or
            r.get("ahead_by",0)<=0 or r.get("base_commit",{}).get("sha")!=a["ref"] or
            r.get("merge_base_commit",{}).get("sha")!=a["ref"] or
            r.get("head")!=b["ref"]):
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
    # Event state, publication and relationship qualifier are different evidence.
    c=date.fromisoformat(cutoff)
    visible=[]
    for n in nodes:
        if n.get("predicate")!=predicate or n.get("status")!="observed" or not n.get("evidence"):continue
        known=date.fromisoformat(n["known_at"])
        if known>c:continue
        # Future observations cannot be observed facts; don't inspect out-of-cutoff data.
        lo,hi=date.fromisoformat(n["event_min"]),date.fromisoformat(n["event_max"])
        if lo>hi:raise ValueError("reversed event interval")
        if n["state"] not in {"present","absent","unknown"}:raise ValueError("bad state")
        if lo>known:raise ValueError("observed event occurs after evidence publication")
        visible.append(dict(n,lo=lo,hi=min(hi,known)))
    by=unique(visible); allowed=set(by)
    if root not in allowed or target not in allowed:return {"result":"not ascertainable at cutoff"}
    if by[root]["state"]!="present" or by[target]["state"]!="present":return {"result":"present endpoints not established"}
    relation=[]; edge_records={}; all_ids={n.get("id") for n in nodes}
    for e in edges:
        if e.get("kind")!="reported_sequence" or e.get("status")!="observed" or not e.get("evidence") or not e.get("known_at") or date.fromisoformat(e["known_at"])>c:continue
        a,b=e["from"],e["to"]
        if a not in allowed or b not in allowed:
            if (a in allowed and b not in all_ids) or (b in allowed and a not in all_ids):raise ValueError("unknown visible endpoint")
            continue
        if by[a]["lo"]>by[b]["hi"]:raise ValueError("time-reversed sequence")
        if by[a]["hi"]>=by[b]["lo"] and not e.get("order_basis"):continue
        if (a,b) in edge_records:raise ValueError("ambiguous duplicate sequence edge")
        relation.append((a,b))
        edge_records[a,b]=dict(id=e.get("id") or "temporary:"+sha1(json.dumps(e,sort_keys=True).encode()).hexdigest(),from_id=a,to_id=b,evidence=e["evidence"],known_at=e["known_at"],order_basis=e.get("order_basis"))
    adj=dag(relation,sorted(allowed))
    def reach(start):
        q=deque([start]); seen=set()
        while q:
            a=q.popleft()
            if a in seen:continue
            seen.add(a);q.extend(adj[a])
        return seen
    relevant={a for a in reach(root) if target in reach(a)}
    # Opposite exact-date state claims on unordered branches are unresolved.
    for a in relevant:
        for b in relevant:
            if a>=b:continue
            A,B=by[a],by[b]
            if A["lo"]==A["hi"]==B["lo"]==B["hi"] and {A["state"],B["state"]}=={"present","absent"} and b not in reach(a) and a not in reach(b):
                return {"result":"conflicting state evidence","conflict":[a,b]}
    # Earliest feasible time propagates along the ENTIRE path, not pairwise alone.
    # A later feasible arrival cannot dominate an earlier one for the same (node,gap) state.
    q=deque([(root,False,by[root]["lo"],[root],[])]); best={}; reached=False
    while q:
        a,gap,t,path,witness_edges=q.popleft()
        k=(a,gap)
        if k in best and best[k]<=t:continue
        best[k]=t
        if a==target:
            reached=True
            if gap:return {"result":"reported recurrence","witness":path,"witness_edges":witness_edges}
        for b in adj[a]:
            arrival=max(t,by[b]["lo"])
            if arrival<=by[b]["hi"]:q.append((b,gap or by[b]["state"]=="absent",arrival,path+[b],witness_edges+[edge_records[a,b]]))
    return {"result":"interruption not evidenced" if reached else "no admissible witness in sampled graph"}


def native_temporal_diff(working_set, resolutions, snapshots, comparisons, watches,
                         neighborhood_coverage=None,
                         repository="l00p3rl00p/barely-passable-ai-stuff"):
    """Read-only application adapter: native active selection -> verified source
    spans -> bounded Git source ancestry -> existing deterministic diff.
    A native contains edge is STRUCTURAL, never an intellectual lineage edge.
    This pilot supports one pinned GitHub source per call; no historic KP IDs,
    mutation, source discovery, or completeness claim about unsampled history.
    Input envelopes must come directly from authorized providers.
    """
    if (working_set.get("operation") != "native_working_set"
            or working_set.get("outcome") not in {"completed", "partial"}):
        raise ValueError("unavailable native working set")
    scope=working_set["scope"]
    work=working_set["data"]
    selected=unique(work["results"])
    if not selected: raise ValueError("empty native selection")
    receipt=work["retrieval_receipt"]["event_id"]
    sources={(v["source"]["authority"], v["source"]["key"], v["source"]["version"])
             for v in selected.values()}
    if len(sources)!=1: raise ValueError("one version-qualified source per call")
    authority,key,version=next(iter(sources))
    if authority!=scope["project"]: raise ValueError("scope/authority mismatch")
    proof={}
    for r in resolutions:
        if (r.get("operation")!="resolve" or r.get("outcome")!="completed" or
            r.get("scope")!=scope or r["data"]["database_binding"]!=work["database_binding"]):
            raise ValueError("unverified or cross-scope resolution")
        d=r["data"]; source=d["source"]; ident=source["id"]; locator=source["locator"]
        if ident not in selected or ident in proof: raise ValueError("unexpected or duplicate resolution")
        if (locator["authority"],locator["key"],locator["version"])!=(authority,key,version):
            raise ValueError("source identity mismatch")
        if source["version"]!=version or d["retrieval_receipt"]["classification"]!="verified_source":
            raise ValueError("unverified source version")
        proof[ident]=(source,d["retrieval_receipt"])
    if set(proof)!=set(selected): raise ValueError("unresolved selected position")
    # The provider supplies full immutable originals and compare receipts;
    # source_deltas verifies their blob identities, ordering and uniqueness.
    result=source_deltas(snapshots,comparisons,watches,repository)
    by=unique(snapshots)
    locators={s["locator"]["url"] for s,_ in proof.values()}
    if len(locators)!=1: raise ValueError("ambiguous source locator")
    url=next(iter(locators))
    prefix=f"https://raw.githubusercontent.com/{repository}/"
    if not url.startswith(prefix): raise ValueError("unsupported source provider")
    ref,_,path=url[len(prefix):].partition("/")
    # Existing research fixtures use paths relative to knowledge-positions.
    if not path.startswith("knowledge-positions/"):
        raise ValueError("unsupported source path")
    full_path=path
    path=path.removeprefix("knowledge-positions/")
    if any(s.get("url")!=f"https://github.com/{repository}/blob/{s['ref']}/{full_path}" for s in snapshots):
        raise ValueError("historical source locator mismatch")
    anchors_found=[s for s in snapshots if s["ref"]==ref and s["path"]==path]
    if len(anchors_found)!=1 or any(s["path"]!=path for s in snapshots):
        raise ValueError("history not anchored to resolved source")
    anchor=anchors_found[0]; full=anchor["content"].encode("utf-8")
    digest=sha256(full).hexdigest()
    if version!="sha256:"+digest: raise ValueError("original/source digest mismatch")
    anchors=[]
    for ident,(s,r) in proof.items():
        lo,hi=s["span"]["span"]
        if s["span"]["unit"]!="utf8-byte" or s["span"]["status"]!="known" or not 0<=lo<=hi<=len(full):
            raise ValueError("invalid resolved span")
        b=base64.b64decode(s["bytes_base64"],validate=True)
        if (b!=full[lo:hi] or sha256(b).hexdigest()!=s["integrity"]["span_sha256"]
                or s["integrity"]["source_sha256"]!=digest):
            raise ValueError("resolved span mismatch")
        anchors.append(dict(id=ident,kind=s["kind"],version=version,span=[lo,hi],
                            span_sha256=s["integrity"]["span_sha256"],resolution_receipt=r["event_id"]))
    # The admitted version can be older, newer or between sampled versions.
    # A later source does not invalidate older evidence, and is not automatically
    # admitted. Require a directed ancestry route to or from the anchor.
    reverse=defaultdict(list); forward=defaultdict(list)
    for e in comparisons:
        reverse[e["to"]].append(e["from"])
        forward[e["from"]].append(e["to"])
    def walk(adj):
        reached=set(); q=deque([anchor["id"]])
        while q:
            a=q.popleft()
            if a in reached:continue
            reached.add(a);q.extend(adj[a])
        return reached
    earlier,later=walk(reverse),walk(forward)
    if earlier|later!=set(by):raise ValueError("disconnected historical snapshot")
    relative={i:"anchor" if i==anchor["id"] else "ancestor" if i in earlier else "descendant" for i in by}
    native_edges=work["graph"]["edges"]
    for e in native_edges:
        if e["subject"] not in selected or e["target"] not in selected:
            raise ValueError("out-of-selection native edge")
        if e.get("qualification")=="observed" and e.get("predicate")=="contains":
            if e.get("evidence",{}).get("source_version")!=version:
                raise ValueError("structural edge version mismatch")
    return {
        "outcome":"completed_bounded",
        "scope":scope,"native_receipt":receipt,
        "selected_kps":anchors,
        "native_recorded_edges":native_edges,
        "source_history":{"anchor":anchor["id"],"relative_to_admitted_anchor":relative,"source_url":url,
            "snapshots":[{k:s[k] for k in ("id","ref","path","sha","url")} for s in snapshots],
            "ancestry_receipts":comparisons},
        "diff":result,
        "coverage":{"native_selection":work["coverage"],"native_graph_complete":work["graph"]["complete"],
            "upstream_neighborhood":neighborhood_coverage,
            "history":"verified sampled snapshots only; unsampled states and conceptual lineage unknown"},
        "execution":"deterministic caller composition, not a native temporal MCP operation",
        "persistent_kps_created":0
    }

def native_bundle_controls(bundle):
    """Controls derived from the actual received bundle; mutations test failure
    semantics, never interpreted as historical evidence."""
    positive=native_temporal_diff(**bundle)
    tests={"verified live input":positive["outcome"]}
    def reject(label,mutate):
        b=copy.deepcopy(bundle);mutate(b)
        try:native_temporal_diff(**b)
        except ValueError as ex:tests[label]="rejected: "+str(ex)
        else:raise AssertionError(label+" not rejected")
    reject("missing selected resolution",lambda b:b["resolutions"].pop())
    reject("cross-domain resolution",lambda b:b["resolutions"][0]["scope"].update(project="another"))
    reject("wrong database binding",lambda b:b["resolutions"][0]["data"].update(database_binding="wrong"))
    reject("tampered resolved original bytes",lambda b:b["resolutions"][0]["data"]["source"].update(bytes_base64="Lg=="))
    edges=bundle["working_set"]["data"]["graph"]["edges"]
    if edges:
        reject("out-of-selection edge",lambda b:b["working_set"]["data"]["graph"]["edges"][0].update(target="missing"))
    reject("wrong history path receipt",lambda b:b["snapshots"][0].update(url="https://github.com/wrong/repo"))
    reject("unanchored history",lambda b:b["comparisons"].pop(0))
    if edges and edges[0].get("predicate")=="contains" and edges[0].get("qualification")=="observed":
        reject("misidentified native edge version",lambda b:b["working_set"]["data"]["graph"]["edges"][0]["evidence"].update(source_version="wrong"))
    if bundle.get("neighborhood_coverage") is not None:
        b=copy.deepcopy(bundle)
        b["neighborhood_coverage"]["complete"]=False
        assert native_temporal_diff(**b)["coverage"]["upstream_neighborhood"]["complete"] is False
        tests["partial neighborhood remains partial"]="preserved"
    assert positive["source_history"]["relative_to_admitted_anchor"][positive["source_history"]["anchor"]]=="anchor"
    tests["admitted anchor is not presumed latest"]="preserved"
    return tests

if __name__=="__main__" and len(sys.argv)>1:
    if len(sys.argv)!=3 or sys.argv[1] not in {"--native-bundle","--verify-native-bundle"}:
        raise SystemExit("usage: temporal.py [--native-bundle JSON | --verify-native-bundle JSON]")
    bundle=json.loads(pathlib.Path(sys.argv[2]).read_text())
    result=native_temporal_diff(**bundle)
    if sys.argv[1]=="--verify-native-bundle":
        result["adapter_controls"]=native_bundle_controls(bundle)
    print(json.dumps(result,indent=2))
    raise SystemExit(0)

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
    # Added independent-audit adversarial controls (synthetic inputs only).
    reject("future observed event",lambda:rec(n=modified(N,2,event_min="2026-09-01",event_max="2026-09-01")))
    impossible=modified(N,0,event_min="2026-05-10",event_max="2026-05-10")
    impossible=modified(impossible,1,event_min="2026-05-01",event_max="2026-05-20")
    impossible=modified(impossible,2,event_min="2026-05-05",event_max="2026-05-05")
    EE=modified(E,0,order_basis="synthetic overlap")
    EE=modified(EE,1,order_basis="synthetic overlap")
    eq("globally impossible interval path",rec(n=impossible,e=EE),"no admissible witness in sampled graph")
    future=copy.deepcopy(N[0]);future.update(id="future",known_at="2027-01-01",event_min="2027-02-01",event_max="2027-01-01")
    eq("unrelated future malformed interval ignored",rec(n=N+[future]),"reported recurrence")
    eq("unrelated future dangling edge ignored",rec(e=E+[dict(E[0],**{"from":"ghost","to":"missing"},known_at="2027-01-01")]),"reported recurrence")
    two=modified(N,2,event_min="2026-07-06",event_max="2026-07-06")
    other=dict(two[2],id="contradictory",state="present")
    branches=E+[dict(E[0],**{"from":"first","to":"contradictory"}),dict(E[0],**{"from":"contradictory","to":"rebuilt"})]
    eq("unordered contradictory exact-date branches",rec(n=two+[other],e=branches),"conflicting state evidence")
    bad=copy.deepcopy(cs);bad[0]["receipt"]["repository_full_name"]="other/repository"
    reject("wrong repository receipt",lambda:source_deltas(snaps,bad,watches))
    bad=copy.deepcopy(cs);bad[0]["receipt"]["head"]=bad[0]["receipt"]["head"][:8]
    reject("abbreviated head receipt",lambda:source_deltas(snaps,bad,watches))
    bad=copy.deepcopy(cs);bad[0]["receipt"]["base"]=snaps[1]["ref"]
    reject("wrong compare base",lambda:source_deltas(snaps,bad,watches))
    reject("aliased duplicate source",lambda:source_deltas(snaps+[dict(snaps[0],id="alias")],cs,watches))
    assert len(recurrence(N,E,"first","rebuilt","2026-08-26",predicate)["witness_edges"])==3
    report={"hashes_verified":len(snaps),"deltas":results["deltas"],"tests_passed":len(test),"tests":test,"real_witness":recurrence(N,E,"first","rebuilt","2026-08-26",predicate),"scope":"actual snapshots and report-derived graph; synthetic controls indicated in labels"}
    print(json.dumps(report,indent=2))


