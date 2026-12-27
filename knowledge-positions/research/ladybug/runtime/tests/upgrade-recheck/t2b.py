from lib3 import *
OLD=sys.argv[1]; H=sys.argv[2]; shutil.rmtree(S+"/"+H,ignore_errors=True); os.makedirs(S+"/"+H)
c=Client(OLD,S+"/anchor.lbdb",dict(E,JITK_HOME=S+"/"+H)); r=c.call("native_create_database",{"name":"kb","confirm":True}); c.close()
d=DB(H,"kb",b=OLD); R=d.root; os.makedirs(R,exist_ok=True); T=S+"/../jitk-team/snapshot/knowledge-positions/"
for a,b in ((T+"core/lifecycle.md","lifecycle.md"),(S+"/src/code/service.rs","service.rs"),(S+"/src/office/budget.xlsx","budget.xlsx"),(S+"/src/office/migration-handout.pdf","handout.pdf")): shutil.copy(a,R+b)
N="# Harbour notes\n\nThe cutover needs a rehearsal in February.\n\nOlaf Brandt can stop the rollback.\n\n## Vendor\n\nMeridian tests the customs interface.\n"
open(R+"notes.md","w").write(N); rc(d("scan",sources=["."]),0)
def hits(d,q,key,m="lexical"): return [x for x in d("search",query=q,method=m)["data"].get("results",[]) if x["source"]["key"]==key]
W={}
def enrich(word,q,key,quote,m="lexical",kinds=None):
    h=[x for x in hits(d,q,key,m) if (x["kind"]!="source" if not kinds else x["kind"] in kinds)]
    if not h: print("no KP for",word); return
    x=h[-1]; f=d("enrich",target={"id":x["id"],"expected_source_version":x["source"]["version"]},delta={"category":"discovery","explanation":f"A {word} insight about {q}.","relationships":[]},evidence=[{"id":x["id"],"quote":quote,"qualification":"quoted"}]); print(word,x["kind"],f["outcome"],[e["message"][:300] for e in f["errors"]]); W[word]=x["id"]
enrich("wombat","rehearsal","notes.md","rehearsal in February")
enrich("quokka","Customs load test","budget.xlsx","Customs load test","ranked")
enrich("numbat","cutover window opens","handout.pdf","The cutover window opens on 14 March 2027","ranked")
enrich("bilby","Focus Scan","lifecycle.md","Focus Scan",kinds=["text"])
x=d("search",query="database_busy",method="structural",options={"kind":"string_literal"}); print("str",x["outcome"],x["errors"])
x=[y for y in d("search",query="database_busy",method="lexical")["data"].get("results",[]) if y["kind"]!="source"]; print("rs kinds",[y["kind"] for y in x])
if x:
    y=x[0]; f=d("enrich",target={"id":y["id"],"expected_source_version":y["source"]["version"]},delta={"category":"discovery","explanation":"A potoroo insight.","relationships":[]},evidence=[{"id":y["id"],"quote":"database_busy","qualification":"quoted"}]); print("potoroo",y["kind"],f["outcome"],f["errors"]); W["potoroo"]=y["id"]
r=d("resolve",id=W["wombat"]); rid=r["data"]["source"]["retrieval_id"]; f=d("resonance_reinforce",id=W["wombat"],cue="harbour rehearsal",retrieval_id=rid); print("reinforce",f["outcome"],f["errors"])
def look(tag,d):
    print("\n==",tag)
    for w in list(W):
        h=d("search",query=w,method="lexical")["data"].get("results",[]); 
        print("  ",w,[(x["kind"],x["source"]["key"],x["currency"]) for x in h], [d("verify",ids=[x["id"]])["data"].get("valid") for x in h[:1]],[ [ (z["predicate"],z.get("target")==W[w]) for z in d("neighbors",id=x["id"])["data"].get("edges",[])] for x in h[:1]])
    a=d("resonance_activate",cue="harbour rehearsal"); print("   resonance",a["outcome"],json.dumps(a["data"].get("results"))[:300])
    a=d("maintain"); print("   maintain",a["outcome"],json.dumps(a["data"].get("findings"))[:900])
    s=d("status",mode="summary")["data"]["status"]; print("  ",s["records"],s["relations"])
look("old",d); d.close()
d=DB(H,"kb"); look("new, before scan",d); r=d("scan",sources=["."]); rc(r); print(json.dumps(r["data"]["receipt"])[:200]); look("new, after scan",d); rc(d("rescan",sources=["."])); look("after focus",d)
open(R+"notes.md","w").write(N+"\nA pelican arrives on Friday.\n"); rc(d("scan",sources=["notes.md"])); look("changed elsewhere",d)
open(R+"notes.md","w").write(N.replace("in February","in April")); rc(d("scan",sources=["notes.md"])); look("quoted text changed",d)
open(R+"notes.md","w").write(N); rc(d("scan",sources=["notes.md"])); look("reverted",d)
d.close()
