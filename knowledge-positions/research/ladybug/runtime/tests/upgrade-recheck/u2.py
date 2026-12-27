exec(open("/tmp/claude-0/s/988682714510/scratchpad/verify/u1.py").read().split('print("A:')[0])
print("B: edits made before the first scan of the new version"); W=mk("ub"); d=DB("ub","kb"); edit(d); r=d("scan",sources=["."]); print(r["outcome"],left(r)); look(d,W,"after"); d.close()
print("C: candidate 3 scanned first"); W=mk("uc"); d=DB("uc","kb",b=C3); r=d("scan",sources=["."]); print(r["outcome"],left(r)); d.close(); d=DB("uc","kb"); r=d("scan",sources=["."]); print(r["outcome"],left(r)); look(d,W,"after"); d.close()
print("D: can the previous version read it afterwards?"); d=DB("uc","kb",b=O1); d.ask("Focus Scan","lexical",2,60); d.ask("What must Focus Scan complete?","ranked",1,80); r=d("scan",sources=["."]); rc(r,3); look(d,W,"old binary after its own scan"); d.close()
