exec(open("/tmp/claude-0/s/988682714510/scratchpad/verify/u1.py").read().split('print("A:')[0])
#d=DB("ub","kb"); m=d("maintain")["data"]; m.pop("health"); print("maintain rest:",json.dumps(m)[:1800]); d.close()
print("control: candidate 1 itself after the same edits"); W=mk("ue"); d=DB("ue","kb",b=O1); edit(d); r=d("scan",sources=["."]); print(r["outcome"],left(r)); look(d,W,"cand1 after edits")
r=d("scan",sources=["."]); d.close(); d=DB("ue","kb"); r=d("scan",sources=["."]); print("then cand5",r["outcome"],left(r)); look(d,W,"cand1 scan, then cand5"); d.close()
