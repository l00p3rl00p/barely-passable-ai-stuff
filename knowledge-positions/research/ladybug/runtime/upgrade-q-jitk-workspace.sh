#!/usr/bin/env bash
# Upgrade existing Q JITK Rust LaunchAgent in place; no Python reinstall, route change or credential rotation.
set -euo pipefail
REPO="$1"
ROOT="$HOME/jitk/jit-rust-ladybug"
REL=knowledge-positions/research/ladybug/runtime
REF=origin/fix/rust-kp-read-mcp
BIN="$ROOT/bin/jitk-ladybug"
PLIST="$HOME/Library/LaunchAgents/org.jitk.rust-ladybug-read.plist"
LABEL=org.jitk.rust-ladybug-read
GUI="gui/$(id -u)"
PORT=61210
REV="$(git -C "$REPO" rev-parse "$REF")"
SOURCE="$ROOT/git-source"
# Preserve the existing target location across upgrades; relocating it discards Cargo's usable cache.
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$REPO/$REL/target}" CARGO_INCREMENTAL=1
case "$CARGO_TARGET_DIR" in /*) ;; *) CARGO_TARGET_DIR="$PWD/$CARGO_TARGET_DIR";; esac
printf 'Cargo target cache: %s\n' "$CARGO_TARGET_DIR"
if [[ -d "$CARGO_TARGET_DIR/debug/deps" ]]; then
    printf 'Existing dependency build cache found. Cargo will reuse valid fingerprints.\n'
else
    printf 'No existing dependency build cache found at this location. Initial compilation may be required.\n'
fi
rustc --version
cargo --version
[[ "$(uname -s)" = Darwin && "$(uname -m)" = arm64 ]]
[[ -f "$PLIST" && -x "$BIN" && -d "$SOURCE" ]]
[[ -z "$(git -C "$SOURCE" status --porcelain)" ]]
python3 - "$PLIST" "$BIN" "$PORT" <<'PY'
import plistlib, pathlib, sys
p=pathlib.Path(sys.argv[1]); assert not p.is_symlink()
d=plistlib.loads(p.read_bytes()); e=d["EnvironmentVariables"]
assert d["Label"]=="org.jitk.rust-ladybug-read"
assert d["ProgramArguments"] in ([sys.argv[2],"shared-read-service",sys.argv[3]],[sys.argv[2],"shared-service",sys.argv[3]])
assert pathlib.Path(e["JITK_DB"]).is_file()
assert pathlib.Path(e["JITK_READ_MCP_TOKEN_BASE"]+".mcp-token").is_file()
PY
git -C "$SOURCE" checkout --detach "$REV"
if command -v brew >/dev/null && prefix="$(brew --prefix openssl@3 2>/dev/null)"; then export OPENSSL_ROOT_DIR="$prefix" OPENSSL_DIR="$prefix" CMAKE_PREFIX_PATH="$prefix"; fi
# Build only the selected binary; Cargo builds required shared crates in the same graph.
# Preserve exact fingerprint invalidation reasons in the log rather than deleting caches or guessing.
mkdir -p "$CARGO_TARGET_DIR"
(cd "$SOURCE/$REL" && CARGO_LOG="${CARGO_LOG:-cargo::core::compiler::fingerprint=info}" cargo build --locked --bin jitk-ladybug --timings 2>&1 | tee "$CARGO_TARGET_DIR/jitk-upgrade-build.log")
NEW="$CARGO_TARGET_DIR/debug/jitk-ladybug"
"$NEW" version
python3 - "$PLIST" "$BIN" "$NEW" "$GUI" "$LABEL" "$REV" <<'PY'
import json, os, pathlib, plistlib, shutil, subprocess, sys, tempfile, time, urllib.request, urllib.error
plist, binary, new=map(pathlib.Path,sys.argv[1:4]); gui,label,rev=sys.argv[4:]
service=gui+"/"+label; original=plist.read_bytes(); cfg=plistlib.loads(original); env=cfg["EnvironmentVariables"]
token=pathlib.Path(env["JITK_READ_MCP_TOKEN_BASE"]+".mcp-token").read_text().strip()
assert token and cfg["ProgramArguments"][2]=="61210"
binding="0dcf2cf52e738c93f93d74c30a13709ba8773855c23618d92ea790ffd2f83079"
def run(*args,check=True): return subprocess.run(args,check=check,stdout=subprocess.DEVNULL)
def atomic(path,data,mode):
    fd,tmp=tempfile.mkstemp(dir=path.parent)
    try:
        with os.fdopen(fd,"wb") as f: f.write(data)
        os.chmod(tmp,mode); os.replace(tmp,path)
    finally:
        if os.path.exists(tmp): os.unlink(tmp)
def call(i,method,params):
    body=json.dumps({"jsonrpc":"2.0","id":i,"method":method,"params":params}).encode()
    req=urllib.request.Request("http://127.0.0.1:61210/mcp",data=body,headers={"Content-Type":"application/json","Accept":"application/json, text/event-stream","Authorization":"Bearer "+token,"X-JITK-Database-Binding":binding,"MCP-Protocol-Version":"2025-06-18"})
    try:
        with urllib.request.urlopen(req,timeout=15) as response: obj=json.load(response)
    except urllib.error.HTTPError as exc:
        raise RuntimeError(f"native HTTP {exc.code}: {exc.read(500).decode(errors='replace')}") from None
    if obj.get("id")!=i or "result" not in obj: raise RuntimeError(f"native RPC rejected {method}: {obj.get('error', {})}")
    return obj["result"]
with tempfile.TemporaryDirectory(dir=binary.parent) as tmp:
    backup=pathlib.Path(tmp)/"previous"; shutil.copy2(binary,backup)
    run("launchctl","bootout",service,check=False)
    try:
        for _ in range(30):
            if subprocess.run(["lsof","-nP","-iTCP:61210","-sTCP:LISTEN"],stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL).returncode != 0: break
            time.sleep(1)
        else: raise RuntimeError("Existing listener did not release port")
        cfg["ProgramArguments"][1]="shared-service"; env["JITK_MCP_WORKSPACE"]="1"
        atomic(binary,new.read_bytes(),0o755); atomic(plist,plistlib.dumps(cfg),0o600)
        run("launchctl","bootstrap",gui,str(plist))
        last=None
        for _ in range(30):
            try:
                caps=call(1,"tools/call",{"name":"capabilities_ladybug","arguments":{}})["structuredContent"]["data"]; break
            except Exception as exc:
                last=exc
                time.sleep(1)
        else: raise RuntimeError(f"Native owner did not answer capabilities: {last}; inspect {cfg.get('StandardErrorPath')}")
        assert caps["identity"]["implementation_language"]=="Rust" and caps["identity"]["read_only"] is False
        assert caps["identity"]["database_binding"]==binding and caps["workspace"]["enabled"] is True
        tools={t["name"] for t in call(2,"tools/list",{})["tools"]}
        assert {"scan_ladybug","import_okf_ladybug","enrich_ladybug","maintain_ladybug","search_ladybug"} <= tools, "Required tools not exposed"
        print("PASS: existing native owner, writable workspace, verified binding;",len(tools),"tools")
    except BaseException:
        run("launchctl","bootout",service,check=False)
        atomic(binary,backup.read_bytes(),0o755); atomic(plist,original,0o600)
        run("launchctl","bootstrap",gui,str(plist))
        print("Previous LaunchAgent and binary restored.",file=sys.stderr)
        raise
    atomic(pathlib.Path(str(binary)+".git-revision"),(rev+"\n").encode(),0o600)
PY
printf "\nInstalled existing Q JITK native workspace at %s. Refresh the existing gateway tool catalog; no route or credential changed.\n" "$REV"
