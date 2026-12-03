"""Fetch exact originals from the local Git repository; no substitute fixture."""
import hashlib,json,subprocess
from pathlib import Path
p=Path(__file__).parent
for s in json.loads((p/"snapshot_manifest.json").read_text()):
    spec=s["ref"]+":knowledge-positions/"+s["path"]
    actual=subprocess.check_output(["git","show",spec],cwd=p)
    digest=hashlib.sha1(f"blob {len(actual)}\0".encode()+actual).hexdigest()
    if digest!=s["sha"]: raise ValueError("Git original changed: "+spec)
    (p/(s["id"]+".json")).write_text(json.dumps(dict(s,content=actual.decode("utf-8"),full_fetch=True)))
print("Verified seven original Git blobs")
