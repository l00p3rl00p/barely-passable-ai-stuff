exec(open("/tmp/claude-0/s/988682714510/scratchpad/verify/u1.py").read().split('print("A:')[0])
SC={
"last_fn_gone.rs":("// v1\nfn north() {\n    connect(80, 3);\n}\n\nfn south() {\n    connect(80, 3);\n}\n","// v2\nfn north() {\n    connect(80, 3);\n}\n","connect(80",1,"lost (south gone)"),
"fn_renamed.rs":("// v1\nfn enable() {\n    connect(80, 3);\n}\n","// v1\nfn disable() {\n    connect(80, 3);\n}\n","connect(80",0,"?"),
"first_fn_gone.rs":("// v1\nfn north() {\n    connect(80, 3);\n}\n\nfn south() {\n    connect(80, 3);\n}\n// e1\n","// v1\nfn south() {\n    connect(80, 3);\n}\n// e2\n","connect(80",0,"lost (north gone)"),
"swapped.rs":("// v1\nfn north() {\n    connect(80, 3);\n}\n\nfn south() {\n    connect(80, 3);\n}\n","// v1\nfn south() {\n    connect(80, 3);\n}\n\nfn north() {\n    connect(80, 3);\n}\n","connect(80",0,"north or lost"),
"new_above.rs":("// v1\nfn south() {\n    connect(80, 3);\n}\n","// v2\nfn north() {\n    connect(80, 3);\n}\n\nfn south() {\n    connect(80, 3);\n}\n","connect(80",0,"south or lost"),
"moved_fn.rs":("// v1\nfn north() {\n    connect(80, 3);\n}\n\nfn south() {\n    other(1);\n}\n","// v1\nfn north() {\n    other(1);\n}\n\nfn south() {\n    connect(80, 3);\n}\n","connect(80",0,"?"),
"value.rs":("fn north() {\n    connect(80, 3);\n}\n","fn north() {\n    connect(80, 30);\n}\n","connect(80",0,"lost"),
"body_changed.rs":("fn north() {\n    connect(80, 3);\n    a();\n}\n","fn north() {\n    connect(80, 3);\n    b();\n}\n","connect(80",0,"north"),
"rep_last_section_gone.md":("# Doc v1\n\n## Alpha\n\nDefault: off\n\n## Beta\n\nDefault: off\n","# Doc v2\n\n## Alpha\n\nDefault: off\n","Default: off",1,"lost (Beta gone)"),
"rep_new_above.md":("# Doc v1\n\n## Beta\n\nDefault: off\n","# Doc v2\n\n## Alpha\n\nDefault: off\n\n## Beta\n\nDefault: off\n","Default: off",0,"Beta or lost"),
"rep_swapped.md":("# Doc\n\n## Alpha\n\nDefault: off\n\n## Beta\n\nDefault: off\n","# Doc\n\n## Beta\n\nDefault: off\n\n## Alpha\n\nDefault: off\n","Default: off",0,"lost"),
"rep_same_elsewhere_changed.md":("# Doc\n\n## Alpha\n\nDefault: off\n\n## Beta\n\nDefault: off\n","# Doc\n\n## Alpha\n\nDefault: off\n\n## Beta\n\nDefault: off\n\nNew end.\n","Default: off",1,"Beta or lost"),
"list_gone.md":("# T1\n\n- one\n- same item\n- two\n- same item\n","# T2\n\n- one\n- same item\n","same item",1,"lost"),
"onechar.md":("# T1\n\nStatus of north:\n\nyes\n\nStatus of south:\n\nno\n","# T2\n\nStatus of north:\n\nno\n\nStatus of south:\n\nyes\n","yes",0,"lost"),
}
OLD=O1 if sys.argv[1]=="up" else B; H="w2"+sys.argv[1]
shutil.rmtree(S+"/"+H,ignore_errors=True); os.makedirs(S+"/"+H); c=Client(O1,S+"/anchor.lbdb",dict(E,JITK_HOME=S+"/"+H)); c.call("native_create_database",{"name":"kb","confirm":True}); c.close()
d=DB(H,"kb",b=OLD); os.makedirs(d.root,exist_ok=True)
for n,x in SC.items(): open(d.root+n,"w").write(x[0])
r=d("scan",sources=["."]); print(r["outcome"]); 
for n,(o,nw,q,k,ex) in SC.items():
    h=[x for x in d("search",query=q,method="lexical",options={"limit":50})["data"]["results"] if x["source"]["key"]==n and x["kind"] in("text","paragraph","list_item","call_expression","function","expression_statement")]
    h=[x for x in h if x["kind"]==("call_expression" if any(y["kind"]=="call_expression" for y in h) else h[0]["kind"])]; h.sort(key=lambda x:(x["location"].get("span") or [0],d("get",id=x["id"])["data"]["record"]["unit_key"]));
    if not h: print(n,"NO TARGET",[(x["kind"],x["location"]) for x in d("search",query=q,method="lexical",options={"limit":50})["data"]["results"] if x["source"]["key"]==n]); continue
    x=h[min(k,len(h)-1)]; f=d("enrich",target={"id":x["id"],"expected_source_version":x["source"]["version"]},delta={"category":"discovery","explanation":"mark"+n.replace("_","").replace(".",""),"relationships":[]},evidence=[{"id":x["id"],"quote":q,"qualification":"quoted"}]); 
    if f["outcome"]!="completed": print(n,f["errors"])
for n,x in SC.items(): open(d.root+n,"w").write(x[1])
d.close(); d=DB(H,"kb"); r=d("scan",sources=["."]); print(r["outcome"],r["errors"][:1])
for n,(o,nw,q,k,ex) in SC.items():
    h=d("search",query="mark"+n.replace("_","").replace(".",""),method="lexical")["data"].get("results",[])
    out=[]
    for x in h:
        s=x["location"].get("span"); 
        head=[l for l in nw.encode()[:s[0]].decode().split("\n") if l.startswith("#") or l.startswith("fn")][-1:] if s else None
        out.append((x["kind"],nw.encode()[s[0]:s[1]].decode()[:70] if s else None,"under",head,"WIDER" if x.get("accepted_for") else ""))
    print(f"{n:24} expect {ex:22} -> {out or 'lost'}")
s=json.dumps(r["data"]["receipt"]); i=s.find("superseded_f"); print(s[i:i+900]); m=d("maintain"); print(json.dumps(m["data"]["coverage"]["discoveries_on_earlier_versions"])[:900]); d.close()
