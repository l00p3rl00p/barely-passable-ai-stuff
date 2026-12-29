# Rescan the two documents onto a fresh branch and count KPs and vectors.
import json, pathlib, subprocess
from m import *
from og import W
M = W.parent; S = M.parent / "r3-mac"; repo = S / "wt/knowledge-positions"
at = {"graph": "knowledge", "branch": "rescan"}
print(json.dumps(mcp("branches_create", {"graph": "knowledge", "name": "rescan"}))[:100])
lst = W / "storages-r.json"
lst.write_text(json.dumps({"mcpServers": {"omnigraph": {"url": json.loads((W/"state.json").read_text())["url"], "tokenFile": str(W/"token"), "timeout": 120000, "write": {"records": "KnowledgeItem", "arguments": at, "requestBytes": 65536}}}}))
e = {"HOME": str(M/"home"), "TMPDIR": str(M/"tmp"), "PATH": "/usr/bin:/bin", "LANG": "en_US.UTF-8", "JITK_STORAGE": "omnigraph", "JITK_STORAGES": str(lst),
     "JITK_AUTHORITY": "mac-check", "JITK_PARSER": "xberg-1.1.0", "JITK_PARSER_CONFIG": str(S/"bundle/xberg.toml"), "JITK_OKF_FRONTMATTER": "type: Document",
     "JITK_VECTOR_SPACE": "ladybug-model2vec-0.11.0-e894d7bca4ea79148bc7294370eae5b1fee1e0deff4dad689c3e9729b41802b4",
     "HF_HUB_CACHE": str(S/"models/huggingface"), "HF_HUB_OFFLINE": "1"}
for d in (repo/"core/lifecycle.md", repo/"SDF/TOKEN-NOMICS-OF-AGENTIC-ORCHESTRATION.md"):
    r = subprocess.run([str(S/"bundle/jitk-universal-extractor"), str(d)], env=e, capture_output=True, text=True, cwd=M)
    print(d.name, r.stdout.strip()[-120:], r.stderr[-300:])
for w in ("", "$k.vector_model2vec_256 is not null"):
    print(w or "all", mcp("query", {**at, "query": "query c() { match { $k: KnowledgeItem %s } return { count($k) as n } }" % w})["rows"])
