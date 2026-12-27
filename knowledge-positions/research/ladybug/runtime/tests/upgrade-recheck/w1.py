exec(open("/tmp/claude-0/s/988682714510/scratchpad/verify/u1.py").read().split('print("A:')[0])
SC={ # name: (old, new, needle, which occurrence, expect)
"changed_value":("# D\n\nThe limit is 5 per day.\n\nEnd.\n","# D\n\nThe limit is 50 per day.\n\nEnd.\n","limit is 5",0,"lost"),
"negated_after":("# D\n\nBackups are deleted daily.\n\nEnd.\n","# D\n\nBackups are deleted daily. This rule is withdrawn.\n\nEnd.\n","Backups are",0,"lost"),
"moved_heading":("# D\n\n## Allowed\n\nDelete the old backups.\n\nMore a.\n\n## Forbidden\n\nMore b.\n","# D\n\n## Allowed\n\nMore a.\n\n## Forbidden\n\nDelete the old backups.\n\nMore b.\n","Delete the old",0,"?"),
"heading_renamed":("# D\n\n## Allowed\n\nDelete the old backups.\n","# D\n\n## Forbidden\n\nDelete the old backups.\n","Delete the old",0,"?"),
"rep_last_section_gone":("# Doc v1\n\nIntro.\n\n## Alpha\n\nDefault: off\n\n## Beta\n\nDefault: off\n","# Doc v2\n\nIntro.\n\n## Alpha\n\nDefault: off\n","Default: off",1,"lost (Beta is gone)"),
"rep_first_section_gone":("# Doc v1\n\n## Alpha\n\nDefault: off\n\n## Beta\n\nDefault: off\n\nEnd one.\n","# Doc v1\n\n## Beta\n\nDefault: off\n\nEnd two.\n","Default: off",0,"lost (Alpha is gone)"),
"rep_new_above":("# Doc v1\n\n## Beta\n\nDefault: off\n","# Doc v2\n\n## Alpha\n\nDefault: off\n\n## Beta\n\nDefault: off\n","Default: off",0,"Beta"),
"rep_new_below":("# Doc v1\n\n## Beta\n\nDefault: off\n","# Doc v2\n\n## Beta\n\nDefault: off\n\n## Gamma\n\nDefault: off\n","Default: off",0,"Beta or lost"),
"rep_swapped":("# Doc\n\n## Alpha\n\nDefault: off\n\n## Beta\n\nDefault: off\n","# Doc\n\n## Beta\n\nDefault: off\n\n## Alpha\n\nDefault: off\n","Default: off",0,"Alpha or lost"),
"rep_list":("# T\n\n- one\n- same item\n- two\n- same item\n","# T9\n\n- one\n- same item\n","same item",1,"lost"),
"rep_table_like":("# T\n\nServer north:\n\nPort 80\n\nServer south:\n\nPort 80\n","# T\n\nServer north (retired):\n\nPort 80\n","Port 80",1,"lost (south is gone)"),
}
OLD=O1 if sys.argv[1]=="up" else B; H="w1"+sys.argv[1]
shutil.rmtree(S+"/"+H,ignore_errors=True); os.makedirs(S+"/"+H); c=Client(O1,S+"/anchor.lbdb",dict(E,JITK_HOME=S+"/"+H)); c.call("native_create_database",{"name":"kb","confirm":True}); c.close()
d=DB(H,"kb",b=OLD); os.makedirs(d.root,exist_ok=True)
for n,x in SC.items(): open(d.root+n+".md","w").write(x[0])
r=d("scan",sources=["."]); print(r["outcome"]); 
for n,(o,nw,q,k,ex) in SC.items():
    h=[x for x in d("search",query=q,method="lexical",options={"limit":50})["data"]["results"] if x["source"]["key"]==n+".md" and x["kind"] in("text","paragraph","list_item") and x["location"].get("span")]
    h.sort(key=lambda x:x["location"]["span"]); 
    if not h: print(n,"NO TARGET",[(x["kind"],x["location"]) for x in d("search",query=q,method="lexical",options={"limit":50})["data"]["results"] if x["source"]["key"]==n+".md"]); continue
    x=h[min(k,len(h)-1)]; f=d("enrich",target={"id":x["id"],"expected_source_version":x["source"]["version"]},delta={"category":"discovery","explanation":f"mark{n.replace('_','')}","relationships":[]},evidence=[{"id":x["id"],"quote":q,"qualification":"quoted"}]); 
    if f["outcome"]!="completed": print(n,f["errors"])
for n,x in SC.items(): open(d.root+n+".md","w").write(x[1])
d.close(); d=DB(H,"kb"); r=d("scan",sources=["."]); print(r["outcome"],r["errors"][:1])
for n,(o,nw,q,k,ex) in SC.items():
    h=d("search",query="mark"+n.replace("_",""),method="lexical")["data"].get("results",[])
    out=[]
    for x in h:
        s=x["location"].get("span"); 
        head=[l for l in nw.encode()[:s[0]].decode().split("\n") if l.startswith("#") or l.startswith("Server")][-1:] if s else None
        out.append((x["kind"],nw.encode()[s[0]:s[1]].decode()[:45] if s else None,"under",head,"WIDER" if x.get("accepted_for") else ""))
    print(f"{n:24} expect {ex:22} -> {out or 'lost'}")
s=json.dumps(r["data"]["receipt"]); i=s.find("superseded_f"); print(s[i:i+900]); m=d("maintain"); print(json.dumps(m["data"]["coverage"]["discoveries_on_earlier_versions"])[:900]); d.close()
