from lib3 import *
O1=S+"/jitk-ladybug"; C3=S+"/c3/jitk-ladybug"; T=S+"/../jitk-team/snapshot/knowledge-positions/"
def mk(H):
    shutil.rmtree(S+"/"+H,ignore_errors=True); os.makedirs(S+"/"+H)
    c=Client(O1,S+"/anchor.lbdb",dict(E,JITK_HOME=S+"/"+H)); c.call("native_create_database",{"name":"kb","confirm":True}); c.close()
    d=DB(H,"kb",b=O1); os.makedirs(d.root,exist_ok=True)
    for a,b in ((T+"core/lifecycle.md","lifecycle.md"),(S+"/src/code/service.rs","service.rs"),(S+"/src/office/budget.xlsx","budget.xlsx")): shutil.copy(a,d.root+b)
    d("scan",sources=["."]); W={}
    def en(w,x,q):
        f=d("enrich",target={"id":x["id"],"expected_source_version":x["source"]["version"]},delta={"category":"discovery","explanation":f"A {w} insight.","relationships":[]},evidence=[{"id":x["id"],"quote":q,"qualification":"quoted"}]); print("  ",w,x["kind"],f["outcome"],[e["message"][:120] for e in f["errors"]]); W[w]=x["id"]
    def g(q,m="lexical",**k): return [x for x in d("search",query=q,method=m)["data"]["results"] if all(x[a]==b for a,b in k.items())]
    en("quokka",g("Customs load test","ranked")[0],"Customs load test")
    en("bilby",g("ONE phase",kind="text")[0] if g("ONE phase",kind="text") else g("Focus Scan",kind="text")[-1],"Focus Scan")
    en("numbat",g("Block grouping",kind="section_header")[0],"Block grouping"); en("potoroo",g("database_busy",kind="arguments")[0],"database_busy"); en("dibbler",g("consumes one intelligence" if g("consumes one intelligence") else "Reads, retrieval and reconstruction",kind="text")[0],"econstruction")
    d.close(); return W
def look(d,W,tag):
    print("==",tag)
    for w in W: 
        h=d("search",query=w,method="lexical")["data"].get("results",[]); print("  ",w,[(x["kind"],x["source"]["key"]) for x in h],[json.dumps(x["evidence"])[:200] if x.get("evidence") else x.get("evidence_status") for x in h][:1])
def edit(d):
    f=d.root+"lifecycle.md"; open(f,"a").write("\nA new last line.\n"); f=d.root+"service.rs"; open(f,"a").write("\n// a new comment\n")
    import openpyxl; w=openpyxl.load_workbook(d.root+"budget.xlsx"); w["Contacts"].append(["Ada Moss","Deputy"]); w.save(d.root+"budget.xlsx")
def left(r): return [(s["key"],[(z["id"][-6:],z.get("reason")) for z in s.get("superseded_findings",[])],[(z["now"] if "now" in z else "rebound") for z in s.get("carried_findings",[])+s.get("rebound_findings",[])]) for s in r["data"]["receipt"]["sources"]]
print("A: upgrade, scan, then unrelated edits"); W=mk("ua"); d=DB("ua","kb"); r=d("scan",sources=["."]); print(r["outcome"],left(r)); look(d,W,"after upgrade")
h=d("search",query="quokka",method="lexical")["data"]["results"][0]; print("GET",json.dumps(d("get",id=h["id"])["data"])[:1600]); print("HIT",json.dumps(h)[:700])
edit(d); r=d("scan",sources=["."]); print(r["outcome"],left(r)); look(d,W,"after unrelated edits"); m=d("maintain"); print("maintain",m["outcome"],[ (k,json.dumps(v)[:500]) for k,v in m["data"].items() if k in("findings","unresolved_findings","repairs")], [w for w in W if W[w] in json.dumps(m)]); d.close()
