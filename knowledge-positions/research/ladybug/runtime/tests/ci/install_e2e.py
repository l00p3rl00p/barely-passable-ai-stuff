#!/usr/bin/env python3
"""The installer end to end on a CI Mac: a real LaunchAgent owner, upgraded by upgrade-q-jitk-workspace.sh,
then a .rs file scanned with the grammars the installer fetched.
Usage: install_e2e.py JITK_LADYBUG REPO BRANCH REVISION"""
import json
import os
import pathlib
import plistlib
import shutil
import subprocess
import sys
import time

from owner import Owner

built, repo, branch, revision = sys.argv[1], pathlib.Path(sys.argv[2]), sys.argv[3], sys.argv[4]
owner = Owner(built)
cache = owner.home / "grammars"
binary = owner.home / "jitk-ladybug"
shutil.copy2(built, binary)
label, gui = "com.jitk.ci.owner", f"gui/{os.getuid()}"
plist = pathlib.Path.home() / "Library/LaunchAgents" / f"{label}.plist"
plist.parent.mkdir(parents=True, exist_ok=True)
settings = {key: owner.env[key] for key in ("JITK_HOME", "JITK_DB", "JITK_READ_MCP_TOKEN_BASE", "JITK_MCP_WORKSPACE")}
settings["TREE_SITTER_LANGUAGE_PACK_CACHE_DIR"] = str(cache)
plist.write_bytes(plistlib.dumps({"Label": label, "ProgramArguments": [str(binary), "shared-service", str(owner.port)],
                                  "EnvironmentVariables": settings, "RunAtLoad": True, "StandardErrorPath": str(owner.log_path)}))
try:
    subprocess.run(["launchctl", "bootstrap", gui, str(plist)], check=True)
    deadline = time.time() + 60
    while True:
        try:
            owner.rpc("tools/list", {}, 10)
            break
        except OSError:
            assert time.time() < deadline, owner.log()
            time.sleep(1)
    assert not cache.exists(), "the grammar cache was not empty before the installer"
    subprocess.run(["bash", str(repo / "knowledge-positions/research/ladybug/runtime/upgrade-q-jitk-workspace.sh"), str(repo), branch, revision],
                   env=dict(os.environ, JITK_INSTALL_MODE="local", LABEL=label), check=True)
    kept = list(cache.rglob("*.tar.zst"))
    print("grammar bundle kept by the installer:", [(p.name, p.stat().st_size) for p in kept])
    assert kept
    (owner.root / "db.rs").write_text((repo / "knowledge-positions/research/ladybug/runtime/src/db.rs").read_text())
    start = time.time()
    scan = owner.call("scan_ladybug", {"scope": owner.scope(), "sources": ["db.rs"]})
    print(f"first .rs scan after install: {time.time() - start:.1f} s", json.dumps(scan)[:600])
    assert scan["outcome"] == "completed"
    hits = owner.call("search_ladybug", {"scope": owner.scope(), "query": "db.rs", "method": "structural"})["data"]["results"]
    print(f"{len(hits)} positions; kinds {sorted({h.get('kind') for h in hits})}")
    assert len(hits) > 5
    print("OK")
finally:
    subprocess.run(["launchctl", "bootout", f"{gui}/{label}"], check=False)
    plist.unlink(missing_ok=True)
    print(owner.log()[-3000:])
