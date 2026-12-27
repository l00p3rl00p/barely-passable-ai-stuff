import sys,json,os,time,subprocess,glob
sys.dont_write_bytecode=True
S="/tmp/claude-0/s/988682714510/scratchpad/verify"
sys.path.insert(0,S+"/../integrator")
os.environ.setdefault("MCP_ERR",S+"/mcp.err")
from mcp_call import Client
M="/root/jitk/jit-ladybug/models/potion-base-8M/bf8b056651a2c21b8d2565580b8569da283cab23"; DG="e894d7bca4ea79148bc7294370eae5b1fee1e0deff4dad689c3e9729b41802b4"
ENV={"JITK_LADYBUG_BUFFER_MB":os.environ.get("JITK_LADYBUG_BUFFER_MB","1500"),"JITK_HOME":S+"/home","JITK_LADYBUG_MODEL_PATH":M,"JITK_LADYBUG_MODEL_DIGEST":DG}
U="/home/user/jitk-work/knowledge-positions/languages/rust/universal-extractor/"
def cl(anchor=S+"/anchor.lbdb",**e): return Client(os.environ.get("JB",S+"/jitk-ladybug"),anchor,dict(ENV,**e))
def db(n): return glob.glob(S+f"/home/**/{n}.lbdb",recursive=True)[0]
def t(c,name,a,scope="kb"):
    t0=time.time(); r=c.call(name,a,scope); r["_s"]=round(time.time()-t0,2); return r
def bundle(f,n="kb",**x):
    e=dict(os.environ,JITK_AUTHORITY=n,JITK_PARSER="xberg-1.1.0",JITK_PARSER_CONFIG=U+"xberg.toml",JITK_OKF_FRONTMATTER="type: Document",JITK_STORAGE="ladybug",JITK_LADYBUG_DATABASE=db(n),JITK_VECTOR_SPACE="ladybug-model2vec-0.11.0-"+DG,HF_HUB_OFFLINE="1",HF_HUB_CACHE="/tmp/claude-0/s/988682714510/scratchpad/omnigraph/hf/hub",**x)
    t0=time.time(); p=subprocess.run([S+"/jitk-universal-extractor",f],env=e,capture_output=True,text=True); print("BUNDLE",f,p.returncode,p.stdout.strip()[:300],p.stderr[-600:],round(time.time()-t0,2),"s"); return p
def j(x,n=1500): print(json.dumps(x)[:n])
