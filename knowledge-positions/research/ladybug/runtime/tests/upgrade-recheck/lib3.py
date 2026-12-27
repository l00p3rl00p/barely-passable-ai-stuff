import sys,json,os,time,subprocess,glob,threading,shutil
sys.dont_write_bytecode=True
S="/tmp/claude-0/s/988682714510/scratchpad/verify"; sys.path.insert(0,S+"/../integrator")
os.environ.setdefault("MCP_ERR",S+"/mcp3.err")
from mcp_call import Client
B=os.environ.get("JB",S+"/c3/jitk-ladybug"); DG="e894d7bca4ea79148bc7294370eae5b1fee1e0deff4dad689c3e9729b41802b4"
E={"JITK_LADYBUG_BUFFER_MB":"1500","JITK_LADYBUG_MODEL_PATH":"/root/jitk/jit-ladybug/models/potion-base-8M/bf8b056651a2c21b8d2565580b8569da283cab23","JITK_LADYBUG_MODEL_DIGEST":DG,"HF_HUB_OFFLINE":"1","HF_HUB_CACHE":"/tmp/claude-0/s/988682714510/scratchpad/omnigraph/hf/hub","JITK_LADYBUG_REMOTE_HOSTS":"raw.githubusercontent.com,raw.githubusercontent.com:443"}
class DB:
    "home H, database n; opens one server"
    def __init__(s,H,n,b=B,new=False,**x):
        s.H=S+"/"+H; s.n=n; s.env=dict(E,JITK_HOME=s.H,**x); s.db=f"{s.H}/databases/{n}/{n}.lbdb"; s.root=f"{s.H}/databases/{n}/sources/"
        if new:
            shutil.rmtree(s.H,ignore_errors=True); os.makedirs(s.H); p=subprocess.run([B,"create-database",n],env=dict(os.environ,**s.env),capture_output=True,text=True); assert p.returncode==0,p.stderr
        s.b=b; s.open()
    def open(s): t0=time.time(); s.c=Client(s.b,s.db,s.env); s.t0=round(time.time()-t0,2)
    def __call__(s,op,**a):
        t0=time.time(); r=s.c.call(op,a,s.n); r["_s"]=round(time.time()-t0,2); return r
    def close(s): s.c.close()
    def peak(s): return int([l for l in open(f"/proc/{s.c.p.pid}/status") if l.startswith("VmHWM")][0].split()[1])//1024
    def ask(s,q,m="ranked",n=3,w=260,**o):
        r=s("search",query=q,method=m,options=o) if o else s("search",query=q,method=m); d=r.get("data") or {}
        print(f"? [{m}] {q} {o or ''} -> {r.get('outcome')} {r['_s']}s hits={len(d.get('results',[]))}",(d.get("coverage")or{}).get("limitations"),[e.get("message","")[:250] for e in r.get("errors") or []] or "")
        for x in d.get("results",[])[:n]: print("    ",round(x.get("score") or 0,3),x.get("kind"),(x.get("source") or {}).get("key"),x.get("currency"),repr(str((x.get("evidence") or {}).get("text"))[:w]))
        return d.get("results",[])
def rc(r,n=12):
    d=(r.get("data")or{}).get("receipt") or {}
    print("  =>",r.get("outcome"),r.get("_s"),"s",{k:d.get(k) for k in ("emitted","admitted","changed","unchanged","removed")},"failures",json.dumps(d.get("failures"))[:600],[e.get("message","")[:400] for e in r.get("errors") or []])
    for x in d.get("sources",[])[:n]: print("    ",{k:x[k] for k in x if x[k] not in (None,[],"")})
