import os, json, pathlib, shutil, sys, time
M = pathlib.Path(os.environ["M"])
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[2] / "ladybug/runtime/tests/ci"))
from owner import Owner
o = Owner(str(M / "bin/jitk-ladybug"))
names = ["lifecycle.md", "TOKEN-NOMICS-OF-AGENTIC-ORCHESTRATION.md"]
for n in names: shutil.copy(M / "docs" / n, o.root / n)
o.start()
try:
    r = o.call("scan_ladybug", {"scope": o.scope(), "sources": [str(o.root / n) for n in names]})
    print(json.dumps(r)[:1500])
    prev = None
    for _ in range(60):
        time.sleep(5)
        s = json.dumps(o.call("status_ladybug", {"scope": o.scope(), "mode": "summary"}).get("data"))
        if s == prev: break
        prev = s
    print(s[:2500])
finally:
    o.stop()
(M / "run/state.json").write_text(json.dumps({"db": o.database, "root": str(o.root), "home": str(o.home)}))
print("db", o.database, "exit", o.process.returncode)
