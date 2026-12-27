from lib3 import *
print("### source-KP discovery, unchanged file, upgrade from cand1 and cand2")
for tag,OLD in (("c1",S+"/jitk-ladybug"),("c2",S+"/../integrator/cand2/jitk-ladybug")):
    H="old5"; shutil.rmtree(S+"/"+H,ignore_errors=True); os.makedirs(S+"/"+H)
    c=Client(OLD,S+"/anchor.lbdb",dict(E,JITK_HOME=S+"/"+H)); c.call("native_create_database",{"name":"kb","confirm":True}); c.close()
    d=DB(H,"kb",b=OLD); os.makedirs(d.root,exist_ok=True); open(d.root+"notes.md","w").write("# Harbour notes\n\nThe cutover needs a rehearsal in February.\n\n## Vendor choice\n\nMeridian tests the customs interface.\n"); d("scan",sources=["."])
    for w,kd,q in (("bandicoot","source","rehearsal"),("wombat","text","rehearsal"),("quoll","section_header","Vendor choice")):
        x=[y for y in d("search",query=q,method="lexical")["data"]["results"] if y["kind"]==kd]
        if not x: print(tag,"no kind",kd,[y["kind"] for y in d("search",query=q,method="lexical")["data"]["results"]]); x=[y for y in d("search",query=q,method="lexical")["data"]["results"] if y["kind"]!="source"]
        x=x[0]; f=d("enrich",target={"id":x["id"],"expected_source_version":x["source"]["version"]},delta={"category":"discovery","explanation":f"A {w} insight.","relationships":[]},evidence=[{"id":x["id"],"quote":q,"qualification":"quoted"}]); 
        if f["outcome"]!="completed": print(w,f["errors"])
    d.close(); d=DB(H,"kb"); r=d("scan",sources=["."]); print(tag,r["outcome"],json.dumps(r["data"]["receipt"]["sources"])[:300],r["errors"])
    for w in ("bandicoot","wombat","quoll"): print("  ",tag,w,[(y["kind"],y["currency"]) for y in d("search",query=w,method="lexical")["data"]["results"]])
    d.close()
print("### 3 change + tamper on the project documents")
d=DB("t1","kb"); f=d.root+"core/identity.md"; t=open(f).read()
open(f,"w").write(t+"\n\nThe platypus rule: identity never uses a machine path.\n"); d.ask("platypus rule","ranked",2,120)
g=d.root+"SDF/EXECUTING-WITH-JITK.md"; t2=open(g).read(); w=[l for l in t2.splitlines() if len(l)>80][0]; print("line to replace:",w[:120])
key=w[:40]; print("before",[ (x["kind"],x["source"]["key"]) for x in d("search",query=key,method="lexical")["data"]["results"]]); open(g,"w").write(t2.replace(w,"A replaced sentence about echidnas and nothing else."))
print("after edit, no scan:"); d.ask(key,"lexical",3,100); i=[x for x in d("search",query=key,method="lexical")["data"]["results"]]
for x in i[:2]: 
    v=d("verify",ids=[x["id"]]); print("  verify",v["outcome"],v["data"].get("valid"),json.dumps(v["data"].get("findings"))[:330]); r=d("resolve",id=x["id"]); print("  resolve",r["outcome"],[e["code"]+": "+e["message"][:150] for e in r["errors"]])
r=d("scan",sources=["."]); print("scan",r["outcome"],r["_s"],[x for x in r["data"]["receipt"]["sources"] if x["status"]!="unchanged"]); d.ask("platypus rule","ranked",1,120); d.ask(key,"lexical",3); d.ask("echidnas","lexical",3); d.ask("echidnas","ranked",1)
os.remove(d.root+"skills/jitk/append-to-skill.sh"); x=d.ask("append-to-skill","ranked",2,80); r=d("scan",sources=["."]); print("after delete",r["outcome"],json.dumps({k:v for k,v in r["data"]["receipt"].items() if k!="sources"})[:500],[z for z in r["data"]["receipt"]["sources"] if z["status"]!="unchanged"]); d.ask("append-to-skill","exact",3)
r=d("rescan",sources=["skills","SDF/none.md"]); print("focus with missing",r["outcome"],json.dumps(r["data"]["receipt"].get("failures"))[:400],[z for z in r["data"]["receipt"]["sources"] if z["status"]!="unchanged"][:3],r["errors"])
d.close()
