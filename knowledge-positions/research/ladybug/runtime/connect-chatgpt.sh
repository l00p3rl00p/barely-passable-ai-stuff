#!/usr/bin/env bash
# Install Rust as a persistent macOS LaunchAgent; reuse Tailscale ingress.
# Permanently disable the old Python MCP launcher and launchd owners; preserve databases and all unrelated routes.
set -euo pipefail
ROOT="$HOME/jitk/jit-rust-ladybug"
REPO="$1"
REF=origin/fix/rust-kp-read-mcp
RUNTIME=knowledge-positions/research/ladybug/runtime
BIN="$ROOT/bin/jitk-ladybug"
PORT=61210
HTTPS_PORT=443
MOUNT=/jitk-rust
BINDING=0dcf2cf52e738c93f93d74c30a13709ba8773855c23618d92ea790ffd2f83079
JITK_HOME="$HOME/jitk/jit-ladybug"
DB="$JITK_HOME/databases/jitk-knowledge/jitk-knowledge.lbdb"
SETUP="https://q-jitk.albert-mowatt.chatgpt.site/rust"
fail(){ printf '\nBLOCKED: %s\n' "$*" >&2; exit 1; }
[ "$(uname -s)" = Darwin ] && [ "$(uname -m)" = arm64 ] || fail "Expected Apple Silicon Mac."
TS="$(command -v tailscale || true)"
if [ -z "$TS" ] && [ -x /Applications/Tailscale.app/Contents/MacOS/Tailscale ]; then
    TS=/Applications/Tailscale.app/Contents/MacOS/Tailscale
fi
[ -n "$TS" ] || fail "Existing Tailscale CLI unavailable."
LABEL=org.jitk.rust-ladybug-read
GUI="gui/$(id -u)"
PLIST="$HOME/Library/LaunchAgents/$LABEL.plist"
ROUTE_STATE="$("$TS" serve status --json | python3 -c '
import json,sys
s=json.load(sys.stdin) or {}
p,mount,port=sys.argv[1:]
web=[v for k,v in (s.get("Web") or {}).items() if k.endswith(":"+p)]
if not web: raise SystemExit("Existing HTTPS ingress not found.")
matches=[]
for v in web:
    for key,handler in (v.get("Handlers") or {}).items():
        if key.rstrip("/")==mount: matches.append(handler.get("Proxy","").rstrip("/"))
        elif key.startswith(mount+"/"): raise SystemExit("Rust child route already exists.")
if matches and any(x!="http://127.0.0.1:"+port for x in matches):
    raise SystemExit("Rust mount points to another target; no existing route changed.")
print("reuse" if matches else "create")
' "$HTTPS_PORT" "$MOUNT" "$PORT")"
HOST="$("$TS" status --json | python3 -c 'import json,sys; print(json.load(sys.stdin)["Self"]["DNSName"].rstrip("."))')"
[ "$HOST" = alberts-macbook-air.tail68e23c.ts.net ] || fail "Unexpected Tailscale host $HOST."
# Stop only the managed Rust service or its exact previous process.
if launchctl print "$GUI/$LABEL" >/dev/null 2>&1; then launchctl bootout "$GUI/$LABEL"; fi
PIDS="$(lsof -nP -t -iTCP:"$PORT" -sTCP:LISTEN 2>/dev/null || true)"
for pid in $PIDS; do
    command_line="$(ps -p "$pid" -o command= || true)"
    case "$command_line" in
        "$BIN shared-read-service $PORT"|"$BIN shared-read-service $PORT "*) kill -TERM "$pid" ;;
        *) fail "Port $PORT belongs to an unrelated process; refusing to stop it." ;;
    esac
done
for i in {1..20}; do
    if ! lsof -nP -iTCP:"$PORT" -sTCP:LISTEN >/dev/null 2>&1; then break; fi
    sleep 1
done
if lsof -nP -iTCP:"$PORT" -sTCP:LISTEN >/dev/null 2>&1; then fail "Old Rust listener did not release its port."; fi
# Install the current Git revision only if needed, using the existing Cargo cache.
git -C "$REPO" show "$REF:$RUNTIME/install-read.sh" | bash -s -- "$REPO"
[ -x "$BIN" ] || fail "Rust MCP executable missing."
# Dedicated transport secret. This never overwrites the Python owner or database token.
umask 077
mkdir -p "$ROOT/credentials"
TOKEN_BASE="$ROOT/credentials/chatgpt-rust-q-jitk"
[ ! -L "$TOKEN_BASE.mcp-token" ] || fail "Credential path is a symlink."
if [ ! -f "$TOKEN_BASE.mcp-token" ]; then
    printf '\nOpen the private setup page: %s\n' "$SETUP"
    printf 'Paste its Rust MCP connection key (hidden): ' > /dev/tty
    IFS= read -rs TOKEN < /dev/tty
    printf '\n' > /dev/tty
    [[ "$TOKEN" =~ ^[a-f0-9]{64}$ ]] || fail "Invalid connection key."
    (set -o noclobber; printf '%s\n' "$TOKEN" > "$TOKEN_BASE.mcp-token")
    unset TOKEN
fi
chmod 600 "$TOKEN_BASE.mcp-token"
# Disable the Python MCP only after the Rust build and read probe succeeded.
PY_LAUNCH="$JITK_HOME/bin/jitk-ladybug"
GUI="gui/$(id -u)"
if [ -x "$PY_LAUNCH" ]; then
    # Capture managed labels before the native stop command removes their plists.
    LABELS="$(python3 - "$HOME/Library/LaunchAgents" <<'PYLABELS'
import glob,os,plistlib,sys
for path in glob.glob(os.path.join(sys.argv[1],"org.jitk.jitk-ladybug*.plist")):
    with open(path,"rb") as f: p=plistlib.load(f)
    label=p.get("Label","")
    if label=="org.jitk.jitk-ladybug" or label.startswith("org.jitk.jitk-ladybug-"):
        print(label)
PYLABELS
)"
    for dir in "$JITK_HOME"/databases/*; do
        [ -d "$dir" ] || continue
        domain="$(basename "$dir")"
        [ -f "$dir/$domain.lbdb" ] || continue
        JITK_DB="$domain" "$PY_LAUNCH" service-stop || printf 'Stop reported nonzero for %s; verifying launchd below.\n' "$domain" >&2
    done
    ACTIVE="$(launchctl list | awk '$3=="org.jitk.jitk-ladybug" || $3 ~ /^org\.jitk\.jitk-ladybug-/ {print $3}')"
    while IFS= read -r label; do
        [ -n "$label" ] || continue
        launchctl disable "$GUI/$label"
        if launchctl print "$GUI/$label" >/dev/null 2>&1; then
            launchctl bootout "$GUI/$label"
        fi
    done < <(printf '%s\n%s\n' "$LABELS" "$ACTIVE" | sort -u)
    # Prevent existing local clients from starting the old Python launcher again.
    # Keep the original launcher as a recoverable file; never delete database files.
    DISABLED="$PY_LAUNCH.disabled-$(date +%Y%m%d%H%M%S)"
    mv "$PY_LAUNCH" "$DISABLED"
    printf 'Disabled Python MCP launcher; preserved at %s\n' "$DISABLED"
fi
if launchctl list | awk '$3=="org.jitk.jitk-ladybug" || $3 ~ /^org\.jitk\.jitk-ladybug-/ {found=1} END {exit !found}'; then
    fail "A Python Ladybug managed service remains loaded."
fi
export JITK_HOME JITK_DB="$DB" JITK_READ_MCP_TOKEN_BASE="$TOKEN_BASE"
unset JITK_MCP_WORKSPACE
# launchd owns Rust independently of the current shell.
export JITK_MCP_PUBLIC_HOST="$HOST"
mkdir -p "$HOME/Library/LaunchAgents"
python3 - "$PLIST" "$LABEL" "$BIN" "$PORT" "$ROOT" <<'PYPLIST'
import os, pathlib, plistlib, sys, tempfile
path,label,binary,port,root=sys.argv[1:]
p=pathlib.Path(path)
if p.is_symlink(): raise SystemExit("Refusing symlink LaunchAgent")
if p.exists():
    old=plistlib.loads(p.read_bytes())
    if old.get("Label")!=label or old.get("ProgramArguments",[])[:1]!=[binary]:
        raise SystemExit("Refusing to replace another application's LaunchAgent")
spec={
    "Label":label,
    "ProgramArguments":[binary,"shared-read-service",port],
    "EnvironmentVariables":{k:os.environ[k] for k in ("JITK_HOME","JITK_DB","JITK_READ_MCP_TOKEN_BASE","JITK_MCP_PUBLIC_HOST")},
    "RunAtLoad":True,"KeepAlive":True,"ThrottleInterval":10,
    "StandardOutPath":root+"/mcp.log","StandardErrorPath":root+"/mcp.log"
}
fd,tmp=tempfile.mkstemp(dir=p.parent)
try:
    with os.fdopen(fd,"wb") as f: plistlib.dump(spec,f)
    os.chmod(tmp,0o600)
    os.replace(tmp,p)
finally:
    if os.path.exists(tmp): os.unlink(tmp)
PYPLIST
launchctl enable "$GUI/$LABEL"
launchctl bootstrap "$GUI" "$PLIST"
printf 'Rust LaunchAgent installed: %s (not attached to terminal)\n' "$LABEL"
probe(){
    python3 - "$1" "$TOKEN_BASE.mcp-token" "$BINDING" <<'PY'
import sys,json,time,urllib.request,urllib.error
url,token_file,binding=sys.argv[1:]
token=open(token_file).read().strip()
headers={"Authorization":"Bearer "+token,"X-JITK-Database-Binding":binding,"MCP-Protocol-Version":"2025-06-18","Accept":"application/json, text/event-stream","Content-Type":"application/json"}
def call(name):
    payload=json.dumps({"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":name,"arguments":{}}}).encode()
    with urllib.request.build_opener(urllib.request.ProxyHandler({})).open(urllib.request.Request(url,data=payload,headers=headers),timeout=7) as r:
        reply=json.load(r)
    if 'error' in reply: raise RuntimeError(str(reply['error']))
    result=reply['result']
    if result.get("isError"): raise RuntimeError(str(result))
    envelope=result.get("structuredContent") or next(json.loads(c["text"]) for c in result["content"] if c.get("type")=="text")
    if envelope.get("outcome") not in ("completed","partial"): raise RuntimeError(str(envelope))
    return envelope["data"]
for i in range(15):
    try:
        d=call("capabilities_ladybug")
        assert d["identity"]["implementation_language"]=="Rust" and d["identity"]["read_only"] is True
        assert d["database_binding"]==binding
        projects=call("list_projects_ladybug")["projects"]
        print("Rust MCP verified at",url)
        print("Discovered domains:",[p["project"] for p in projects])
        break
    except urllib.error.HTTPError as e:
        raise SystemExit("MCP HTTP "+str(e.code)+": "+e.read(512).decode("utf-8","replace"))
    except (urllib.error.URLError,OSError) as e:
        if i==14: raise SystemExit("MCP transport: "+str(e))
        time.sleep(1)
else:
    raise SystemExit("Native MCP endpoint unavailable: "+url)
PY
}
probe "http://127.0.0.1:$PORT/mcp"
if [ "$ROUTE_STATE" = create ]; then
    "$TS" funnel --bg --https="$HTTPS_PORT" --set-path="$MOUNT" "http://127.0.0.1:$PORT"
fi
probe "https://$HOST$MOUNT/mcp"
printf '\nREADY: Rust MCP is managed by launchd. ChatGPT connection: %s/mcp\n' "$SETUP"
printf 'Log: %s/mcp.log\n' "$ROOT"
launchctl print "$GUI/$LABEL" | grep -E 'state =|pid =' || true
