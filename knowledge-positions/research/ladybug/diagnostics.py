#!/usr/bin/env python3
"""Read-only installation diagnostics through actual authenticated native MCP owners.

Standalone intentionally: does not open a second database owner, require the
gateway, or import the installed runtime. No repair, reset, rescan or restart.
Also available as `jitk-ladybug diagnostics` (same module, same arguments).

Each emitted line is one JSON test; the final `readout` line condenses them
into one status per area (connection, owner readiness, native query,
workspace routing, integrity audit, blocked sources, enrichment, profile
coverage, KP discovery, original resolution).
"""
import argparse
import collections
import concurrent.futures
import hashlib
import json
import os
from pathlib import Path
import plistlib
import stat
import subprocess
import time
import urllib.request

def command(argv, timeout=10):
    try:
        p = subprocess.run(argv, capture_output=True, text=True, timeout=timeout)
        return {"exit": p.returncode, "output": p.stdout.strip()}
    except (OSError, subprocess.TimeoutExpired) as exc:
        return {"error": type(exc).__name__}

def owner_rpc(owner, tool, args, timeout=8, target=None):
    start = time.monotonic()
    try:
        db = Path(owner["database"]).resolve()
        fd = os.open(str(db)+".mcp-token", os.O_RDONLY|os.O_NOFOLLOW|os.O_NONBLOCK)
        with os.fdopen(fd) as f:
            s = os.fstat(f.fileno())
            if not stat.S_ISREG(s.st_mode) or s.st_uid != os.getuid() or s.st_mode & 0o077:
                raise ValueError("credential permissions")
            token = f.read(256).strip()
        if not 32 <= len(token) < 256 or not token.isascii() or not all(c.isalnum() or c in "-_" for c in token):
            raise ValueError("invalid credential")
        binding = hashlib.sha256(os.fsencode(db)).hexdigest()
        req = urllib.request.Request(
            "http://127.0.0.1:%d/mcp" % owner["port"],
            data=json.dumps({"jsonrpc":"2.0","id":1,"method":"tools/call",
                "params":{"name":tool+"_ladybug","arguments":args}}).encode(),
            headers={"Authorization":"Bearer "+token,
                "X-JITK-Database-Binding":binding,
                "Accept":"application/json, text/event-stream",
                "Content-Type":"application/json"})
        with urllib.request.build_opener(urllib.request.ProxyHandler({})).open(req, timeout=timeout) as response:
            body = json.load(response)
        result = body.get("result",{}).get("structuredContent")
        if not isinstance(result,dict) or result.get("operation") != tool or result.get("destination") != "ladybug":
            return {"seconds":round(time.monotonic()-start,3),"error":"invalid_native_response",
                    "rpc_code":body.get("error",{}).get("code")}
        d = result.get("data",{})
        expected = Path((target or owner)["database"]).resolve()
        expected_binding = hashlib.sha256(os.fsencode(expected)).hexdigest()
        if d.get("database") != expected.name or d.get("database_binding") != expected_binding:
            return {"seconds":round(time.monotonic()-start,3),"error":"unexpected_owner_binding"}
        return {"seconds":round(time.monotonic()-start,3),**result}
    except Exception as exc:
        return {"seconds":round(time.monotonic()-start,3),"error":type(exc).__name__}

def compact(r):
    out={k:r[k] for k in ("seconds","outcome","error","rpc_code","operation_id")
            if k in r} | {"error_codes":[x.get("code") for x in r.get("errors",[])],
                         "database":r.get("data",{}).get("database")}
    # Credential-safe native failure classification (phase/exception/category).
    if r.get("data",{}).get("failure"): out["failure"]=r["data"]["failure"]
    return out

def enrichment_readout(enrichment):
    """Pending counts, last batch, blocked source keys/codes and profile coverage."""
    if not isinstance(enrichment,dict): return None
    last=enrichment.get("last_batch") or {}
    profiles={m:{k:v for k,v in (c or {}).items() if k in ("available","assessed_no_vector","pending","deferred","stale_profiles","stale_input_version","unavailable")}
              for m,c in (enrichment.get("proximity_profiles") or {}).items()}
    return {"pending":enrichment.get("pending"),"touch_1":enrichment.get("touch_1"),"assessed_noop":enrichment.get("assessed_noop"),
            "last_state":last.get("state"),"last_error":last.get("error"),
            "blocked":enrichment.get("blocked") or last.get("blocked") or {"count":last.get("blocked_sources"),"sources":None,
                      "note":"owner predates blocked-source reasons"},
            "profiles":profiles}

def owners(root, home):
    rows, problems = [], []
    for path in sorted((home/"Library/LaunchAgents").glob("org.jitk.jitk-ladybug-*.plist")):
        try:
            cfg = plistlib.loads(path.read_bytes())
            env = cfg["EnvironmentVariables"]
            if Path(env["JITK_HOME"]).resolve()!=root: continue
            db = Path(env["JITK_DB"]).resolve()
            port = int(cfg["ProgramArguments"][-1])
            if not db.is_relative_to(root) or not 1<=port<=65535:
                raise ValueError("unexpected owner configuration")
            rows.append({"database":str(db),"project":db.stem,"port":port,
                         "label":cfg["Label"],"log":cfg.get("StandardErrorPath")})
        except (KeyError,ValueError,OSError,TypeError) as exc:
            problems.append({"file":path.name,"error":type(exc).__name__})
    return rows,problems

def inspect(owner, kp, query, timeout, source_filter=None):
    scope={"project":owner["project"]}
    def call(tool,args): return owner_rpc(owner,tool,args,timeout)
    out={"owner":{k:v for k,v in owner.items() if k!="log"}}
    c=call("capabilities",{})
    cd=c.get("data",{})
    out["capabilities"]=compact(c)|{"version":cd.get("identity",{}).get("implementation_version"),
        "methods":cd.get("methods"),"profiles":cd.get("profiles")}
    p=call("list_projects",{})
    out["projects"]=compact(p)|{"projects":p.get("data",{}).get("projects")}
    s=call("list_sources",{"scope":scope})
    sources=s.get("data",{}).get("sources")
    out["sources"]=compact(s)
    if isinstance(sources,list):
        out["sources"].update(count=len(sources),modes=dict(collections.Counter(x.get("mode") for x in sources)),
            pending=sum(x.get("state")!="admitted" for x in sources))
        terms=[t for t in (source_filter or "").lower().split(",") if t]
        if terms:
            # Locator filter is a visibility aid only: knowledge may exist
            # under other names, and other domains are inspected separately.
            out["sources"]["filter_matches"]=[{k:x.get(k) for k in ("locator","state","count","mode")}
                for x in sources if any(t in str(x.get("locator","")).lower() for t in terms)]
    h=call("status",{"scope":scope,"mode":"summary"})
    hd=h.get("data",{})
    out["summary"]=compact(h)|{"status":hd.get("status"),"enrichment":enrichment_readout(hd.get("deterministic_enrichment"))}
    if owner["project"]=="jitk-knowledge":
        if kp:
            g=call("native_working_set",{"scope":scope,"ids":[kp],"limit":1})
            out["known_kp_metadata"]=compact(g)|{"returned":len(g.get("data",{}).get("results",[]))}
        if query:
            a=call("answer",{"scope":scope,"question":{"kind":"count","method":"vector","query":query}})
            out["vector_count"]=compact(a)|{"answer":a.get("data",{}).get("answer"),
                "coverage":a.get("data",{}).get("coverage")}
    log=owner.get("log")
    if log:
        try:
            with open(log,"rb") as f:
                f.seek(max(0,os.fstat(f.fileno()).st_size-131072))
                raw=f.read().decode(errors="replace").lower()
            out["recent_log_indicators"]={k:raw.count(k) for k in ("dirty","corrupt","timeout","database_busy","checkpoint","traceback","source_changed","route_phase","buffer pool is full","native operation failed","source blocked")}
        except OSError as exc: out["log_error"]=type(exc).__name__
    return out

def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--kp")
    p.add_argument("--query")
    p.add_argument("--timeout",type=int,default=8,choices=range(1,31),metavar="1-30")
    p.add_argument("--resolve",action="store_true",help="Resolve only the specified known KP after metadata checks")
    p.add_argument("--audit",action="store_true",help="Start fresh read-only maintainer audits after quick probes; bounded polling")
    p.add_argument("--audit-wait",type=int,default=30,choices=range(1,601),metavar="1-600",help="Total seconds to poll each audit before reporting it still running")
    p.add_argument("--project",action="append",default=[],help="Explicit knowledge domain for the candidate probe (repeatable); default jitk-knowledge")
    p.add_argument("--source-filter",default="copilotkit,ag-ui",help="Comma-separated locator terms to list per domain (visibility aid only)")
    p.add_argument("--resolve-candidates",type=int,default=0,choices=range(0,6),metavar="0-5",help="Separately resolve the top N candidate KPs (reads originals)")
    a=p.parse_args()
    if a.resolve and not a.kp: p.error("--resolve requires --kp")
    home=Path.home()
    root=Path(os.environ.get("JITK_HOME",home/"jitk/jit-ladybug")).resolve()
    rows,problems=owners(root,home)
    def emit(label,data): print(json.dumps({"test":label,"result":data},default=str),flush=True)
    inventory=command(["jitk-ladybug","databases"])
    try:
        inventory["output"]=[{k:x.get(k) for k in ("name","exists","active","path")} for x in json.loads(inventory["output"])]
    except (KeyError,TypeError,ValueError): inventory.pop("output",None)
    emit("local_inventory",inventory)
    emit("configuration",{"owners":len(rows),"errors":problems,
        "duplicate_ports":[n for n,c in collections.Counter(x["port"] for x in rows).items() if c>1],
        "duplicate_databases":[n for n,c in collections.Counter(x["database"] for x in rows).items() if c>1]})
    if not rows:
        # The final readout line is always emitted, including with no owners.
        emit("readout",{"owners":{},"note":"no managed owner configured for this installation","kp_discovery":"not_run"})
        return 2
    with concurrent.futures.ThreadPoolExecutor(max_workers=2) as pool:
        direct=list(pool.map(lambda o:inspect(o,a.kp,a.query,a.timeout,a.source_filter),rows))
    for result in direct: emit("direct_owner",result)
    handar=next((x for x in rows if x["project"]=="jitk-handar"),None)
    knowledge=next((x for x in rows if x["project"]=="jitk-knowledge"),None)
    catalog_state=route_state="not_run"
    if handar:
        r=owner_rpc(handar,"list_databases",{},a.timeout)
        catalog_state=r.get("error") or r.get("outcome")
        emit("workspace_catalog",compact(r)|{"databases":r.get("data",{}).get("receipt",{}).get("databases") or r.get("data",{}).get("databases")})
        if knowledge:
            r=owner_rpc(handar,"list_sources",{"scope":{"project":"jitk-knowledge"}},a.timeout,target=knowledge)
            route_state=r.get("error") or r.get("outcome")
            emit("workspace_route",compact(r)|{"count":len(r.get("data",{}).get("sources",[])) if isinstance(r.get("data",{}).get("sources"),list) else None})
    candidates={}
    if a.query:
        # KP discovery without original acquisition, in each explicit domain,
        # then (optionally, separately timed) original resolution of the top N.
        managed=root/"databases"
        for project in (a.project or ["jitk-knowledge"]):
            via=next((x for x in rows if x["project"]==project),None) or knowledge or handar
            if via is None: continue
            target={"database":str((managed/project/(project+".lbdb")).resolve())} if via["project"]!=project else None
            scope={"project":project}
            r=owner_rpc(via,"search",{"scope":scope,"query":a.query,"method":"hybrid",
                "options":{"methods":["semantic_vector","ngram_vector","vector","exact"],"verification":"candidate","limit":20}},a.timeout,target=target)
            d=r.get("data",{})
            hits=d.get("results",[]) if isinstance(d.get("results"),list) else []
            # Readout distinguishes a failed probe from an empty result.
            candidates[project]={"returned":len(hits)} if not (r.get("error") or r.get("errors")) else \
                {"error":r.get("error") or [e.get("code") for e in r.get("errors",[])],"outcome":r.get("outcome")}
            emit("kp_candidate_discovery",compact(r)|{"project":project,"via":via["project"],"verification":d.get("verification"),
                "returned":len(hits),"limitations":d.get("coverage",{}).get("limitations"),
                "top":[{"id":h.get("id"),"score":round(h.get("score",0),4),"methods":h.get("matched_methods"),
                        "source_key":h.get("source",{}).get("key"),"locator":h.get("locator"),"kind":h.get("kind")} for h in hits[:5]]})
            for h in hits[:a.resolve_candidates]:
                rr=owner_rpc(via,"resolve",{"scope":scope,"id":h["id"]},a.timeout,target=target)
                emit("candidate_original_resolution",compact(rr)|{"project":project,"id":h["id"]})
    if knowledge and a.resolve:
        r=owner_rpc(knowledge,"resolve",{"scope":{"project":"jitk-knowledge"},"id":a.kp},a.timeout)
        emit("isolated_original_resolution",compact(r))
    emit("memory_pressure",command(["memory_pressure","-Q"]))
    emit("disk",command(["df","-h",str(root)]))
    ps=command(["ps","-axo","pid,ppid,%cpu,%mem,rss,comm"])
    emit("relevant_processes",[x for x in ps.get("output","").splitlines() if any(k in x.lower() for k in ("ladybug","python","agentgateway","caddy","tailscale","docker"))])
    audits={}
    if a.audit:
        for owner in rows:
            scope={"project":owner["project"]}
            started=time.monotonic(); polls=0
            r=owner_rpc(owner,"status",{"scope":scope},a.timeout)
            deadline=started+a.audit_wait
            while r.get("outcome")=="running" and r.get("operation_id") and time.monotonic()<deadline:
                time.sleep(2); polls+=1
                r=owner_rpc(owner,"status",{"scope":scope,"operation_id":r["operation_id"]},a.timeout)
            s=r.get("data",{}).get("status",{})
            # "seconds" is the last RPC only; total_seconds is the audit as observed.
            audits[owner["project"]]=r.get("outcome")
            emit("read_only_audit",{"project":owner["project"],**compact(r),"total_seconds":round(time.monotonic()-started,3),
                 "polls":polls,"still_running":r.get("outcome")=="running","health":s.get("health"),"freshness":s.get("freshness")})
    def state(r,ok=("completed",)):
        return "unknown" if r is None else ("ok" if r.get("outcome") in ok else (r.get("error") or r.get("outcome") or "failed"))
    readout=[]
    for d in direct:
        e=(d.get("summary") or {}).get("enrichment") or {}
        blocked=(e.get("blocked") or {})
        readout.append({"project":d["owner"]["project"],
            "connection":state(d.get("capabilities")),"owner_readiness":state(d.get("projects")),
            "native_query":state(d.get("summary")),"audit":audits.get(d["owner"]["project"],"not_requested"),
            "enrichment":e.get("last_state"),"pending":e.get("pending"),
            "blocked_sources":blocked.get("count"),"blocked_codes":sorted({x.get("code") for x in (blocked.get("sources") or [])}),
            "profiles_pending":{m:c.get("pending") for m,c in (e.get("profiles") or {}).items()}})
    emit("readout",{"owners":readout,"workspace_catalog":catalog_state,"workspace_route":route_state,
        "kp_discovery":candidates or "not_requested"})
    emit("finished",{"audit_requested":a.audit,"resolve_requested":a.resolve})
    return 0

if __name__=="__main__": raise SystemExit(main())
