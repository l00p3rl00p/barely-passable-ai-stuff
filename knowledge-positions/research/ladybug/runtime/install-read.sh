#!/usr/bin/env bash
# Install the Git-sourced Rust read-only MCP. Never run a GitHub Actions workflow.
set -euo pipefail
NAME=jitk-rust-ladybug
ROOT="$HOME/jitk/jit-rust-ladybug"
BIN="$ROOT/bin/jitk-ladybug"
LAUNCH="$ROOT/bin/jitk-rust-read"
JITK_HOME="$HOME/jitk/jit-ladybug"
DB="$JITK_HOME/databases/jitk-knowledge/jitk-knowledge.lbdb"
REF="origin/fix/rust-kp-read-mcp"
REPO="$1"
MODE="${2:-local}"
[[ "$MODE" == local || "$MODE" == --chatgpt ]] || { echo "Usage: install-read.sh REPO [--chatgpt]" >&2; exit 2; }
fail() { printf '\nBLOCKED: %s\n' "$*" >&2; exit 1; }
[ "$(uname -s)" = Darwin ] && [ "$(uname -m)" = arm64 ] || fail "Expected Mac ARM64."
[ -f "$DB" ] || fail "Authoritative database missing: $DB."
for c in git python3 codex claude; do command -v "$c" >/dev/null || fail "$c is not on PATH."; done
REV="$(git -C "$REPO" rev-parse "$REF")"
SOURCE="$ROOT/git-source"
MANIFEST="$BIN.git-revision"
mkdir -p "$ROOT/bin"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
RUNTIME_REL="knowledge-positions/research/ladybug/runtime"
if [ -x "$BIN" ] && [ -f "$MANIFEST" ] && [ "$(cat "$MANIFEST")" = "$REV" ]; then
    printf 'Reusing installed Git build %s\n' "$REV"
else
    command -v cargo >/dev/null || fail "Cargo is not on PATH."
    if [ ! -d "$SOURCE" ]; then
        git -C "$REPO" worktree add --detach "$SOURCE" "$REV"
    else
        git -C "$SOURCE" rev-parse --is-inside-work-tree >/dev/null
        [ -z "$(git -C "$SOURCE" status --porcelain)" ] || fail "Installer worktree has local modifications: $SOURCE"
        git -C "$SOURCE" checkout --detach "$REV"
    fi
    # Reuse the project's existing target cache (override if your established cache differs).
    export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$REPO/$RUNTIME_REL/target}"
    export CARGO_INCREMENTAL=1
    if command -v brew >/dev/null && prefix="$(brew --prefix openssl@3 2>/dev/null)"; then
        export OPENSSL_ROOT_DIR="$prefix" OPENSSL_DIR="$prefix" CMAKE_PREFIX_PATH="$prefix"
    fi
    (cd "$SOURCE/$RUNTIME_REL" && cargo build --locked --bin jitk-ladybug)
    install -m 755 "$CARGO_TARGET_DIR/debug/jitk-ladybug" "$BIN"
    printf '%s\n' "$REV" > "$MANIFEST"
fi
"$BIN" version
"$BIN" --help | grep -q 'mcp-read' || fail "Binary does not support the read-only entry point."
# All harnesses use this same launcher. No write grant and no shared-service.
cat > "$TMP/launcher" <<'LAUNCHER'
#!/usr/bin/env bash
set -euo pipefail
export JITK_HOME="$HOME/jitk/jit-ladybug"
export JITK_DB="$JITK_HOME/databases/jitk-knowledge/jitk-knowledge.lbdb"
unset JITK_MCP_WORKSPACE
exec "$HOME/jitk/jit-rust-ladybug/bin/jitk-ladybug" mcp-read
LAUNCHER
install -m 755 "$TMP/launcher" "$LAUNCH"
# Verify against the actual database, before changing any client registration.
python3 - "$LAUNCH" <<'PY'
import json, subprocess, select, sys, time, os
p = subprocess.Popen([sys.argv[1]], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                     stderr=None, bufsize=0)
buf = b''
def send(msg):
    p.stdin.write((json.dumps(msg)+'\n').encode())
    p.stdin.flush()
def call(i, method, params):
    global buf
    send({'jsonrpc':'2.0','id':i,'method':method,'params':params})
    end = time.monotonic()+90
    while time.monotonic() < end:
        if b'\n' not in buf:
            if not select.select([p.stdout],[],[],max(0,end-time.monotonic()))[0]:
                break
            b=os.read(p.stdout.fileno(),65536)
            if not b: raise RuntimeError('MCP exited; inspect its error above. Existing DB ownership may prevent a second connection.')
            buf+=b
            continue
        line,buf=buf.split(b'\n',1)
        if not line.strip(): continue
        msg=json.loads(line)
        if msg.get('id') != i: continue
        if 'error' in msg: raise RuntimeError(str(msg['error']))
        return msg['result']
    raise RuntimeError(f'MCP timeout: {method}')
def tool(i,name,args):
    r=call(i,'tools/call',{'name':name,'arguments':args})
    if r.get('isError'): raise RuntimeError(str(r))
    e=r.get('structuredContent')
    if not isinstance(e,dict) or 'outcome' not in e:
        e=next((json.loads(c['text']) for c in r.get('content',[]) if c.get('type')=='text'),{})
    if e.get('outcome') not in ('completed','partial'): raise RuntimeError(str(e))
    return e['data']
try:
    init=call(1,'initialize',{'protocolVersion':'2025-03-26','capabilities':{},'clientInfo':{'name':'jitk-read-probe','version':'1'}})
    send({'jsonrpc':'2.0','method':'notifications/initialized'})
    caps=tool(2,'capabilities_ladybug',{})
    assert caps['identity']['implementation_language']=='Rust', caps
    projects=tool(3,'list_projects_ladybug',{})['projects']
    print('Discovered domains:',[item['project'] for item in projects])
    assert any(item['project']=='jitk-knowledge' for item in projects), projects
    scope={'project':'jitk-knowledge'}
    print('Rust identity:',caps['identity'])
    print('DB binding:',caps['database'],caps['database_binding'])
    print('Project:',scope['project'])
    print('Methods:',caps.get('methods'))
    expected='ukc:v1:01350aff07f4822f10593fb1f2cbe888b422a886e89dd6f54063d802e138192e'
    assert scope['project']=='jitk-knowledge', scope
    result=tool(4,'get_ladybug',{'id':expected,'scope':scope})
    record=result.get('record')
    if not isinstance(record,dict) or not record:
        raise RuntimeError('MCP did not return a KP record.')
    if result.get('source_access',{}).get('read') is not False:
        raise RuntimeError('Unexpected original-source access.')
    if record.get('id') != expected:
        raise RuntimeError(f'Unexpected KP identity: {record.get("id")}')
    print('Rust read PASS: existing KP returned verbatim as a record:')
    print(json.dumps(record,ensure_ascii=False,indent=2))
finally:
    p.terminate()
    try: p.wait(timeout=5)
    except subprocess.TimeoutExpired: p.kill(); p.wait()
PY
# Independent name: preserve every existing JITK server.
# Do not silently replace registrations that point elsewhere.
if existing="$(codex mcp get "$NAME" 2>/dev/null)"; then
  [[ "$existing" == *"$LAUNCH"* ]] || fail "Codex already uses this name with a different launcher."
else
  codex mcp add "$NAME" -- "$LAUNCH"
fi
if existing="$(claude mcp get "$NAME" 2>/dev/null)"; then
  [[ "$existing" == *"$LAUNCH"* ]] || fail "Claude already uses this name with a different launcher."
else
  claude mcp add --scope user --transport stdio "$NAME" -- "$LAUNCH"
fi
# Existing Antigravity user configuration; retain unrelated entries.
python3 - "$NAME" "$LAUNCH" <<'PY'
import json, os, pathlib, shutil, sys, tempfile, time
name,launch=sys.argv[1:]
path=pathlib.Path.home()/'.gemini/config/mcp_config.json'
path.parent.mkdir(parents=True,exist_ok=True)
config=json.loads(path.read_text()) if path.exists() else {}
servers=config.setdefault('mcpServers',{})
entry={'command':launch,'args':[]}
if name in servers and servers[name]!=entry:
    raise SystemExit('BLOCKED: Antigravity already uses this name with a different configuration.')
if servers.get(name)!=entry:
    servers[name]=entry
    if path.exists(): shutil.copy2(path,path.with_name(path.name+'.backup-'+str(time.time_ns())))
    fd,tmp=tempfile.mkstemp(dir=path.parent)
    try:
        with os.fdopen(fd,'w') as f: json.dump(config,f,indent=2); f.write('\n')
        os.replace(tmp,path)
    finally:
        if os.path.exists(tmp): os.unlink(tmp)
print('Antigravity registration:',path)
PY
codex mcp get "$NAME"
claude mcp get "$NAME"
printf '\nDONE: Rust stdio returned the existing KP; Codex, Claude and Antigravity registered. Reopen clients to discover it.\n'
if [ "$MODE" != --chatgpt ]; then
    printf 'ChatGPT remote endpoint not started. Existing gateways unchanged.\n'
    exit 0
fi
# Native Rust MCP, independent HTTPS connection for an interactive read test.
# The random URL is itself a temporary bearer credential; never paste it into a chat.
TS="$(command -v tailscale || true)"
if [ -z "$TS" ] && [ -x /Applications/Tailscale.app/Contents/MacOS/Tailscale ]; then
    TS=/Applications/Tailscale.app/Contents/MacOS/Tailscale
fi
[ -n "$TS" ] || fail "Tailscale CLI not found."
PORT=61210
if lsof -nP -iTCP:"$PORT" -sTCP:LISTEN >/dev/null 2>&1; then
    fail "Native MCP port $PORT is occupied; no existing process changed."
fi
HTTPS_PORT="$("$TS" serve status --json | python3 -c '
import json,sys
s=json.load(sys.stdin) or {}
tcp=s.get("TCP") or {}
web=s.get("Web") or {}
for p in (8443,10000):
    if str(p) not in tcp and not any(k.endswith(":"+str(p)) for k in web):
        print(p); break
else:
    raise SystemExit("No unused Tailscale HTTPS port; no existing route changed.")
')"
[ -n "$HTTPS_PORT" ] || fail "No unused HTTPS port."
HOST="$("$TS" status --json | python3 -c 'import json,sys; print(json.load(sys.stdin)["Self"]["DNSName"].rstrip("."))')"
[ -n "$HOST" ] || fail "Tailscale hostname unavailable."
URL_KEY="$(python3 -c 'import secrets; print(secrets.token_hex(32))')"
export JITK_HOME JITK_DB="$DB"
unset JITK_MCP_WORKSPACE
MCP_PID=
FUNNEL_STARTED=0
cleanup() {
    if [ "$FUNNEL_STARTED" = 1 ]; then
        "$TS" funnel --https="$HTTPS_PORT" off >/dev/null 2>&1 || :
    fi
    if [ -n "$MCP_PID" ]; then kill "$MCP_PID" 2>/dev/null || :; wait "$MCP_PID" 2>/dev/null || :; fi
    rm -rf "$TMP"
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM HUP
JITK_MCP_URL_KEY="$URL_KEY" "$BIN" shared-read-service "$PORT" &
MCP_PID=$!
# Validate the actual native endpoint before publishing the HTTPS route.
JITK_TEST_URL_KEY="$URL_KEY" python3 - "$PORT" <<'PYREMOTE'
import json,os,sys,time,urllib.request,urllib.error
root=f"http://127.0.0.1:{sys.argv[1]}/mcp"
url=root+"/"+os.environ["JITK_TEST_URL_KEY"]
headers={"Content-Type":"application/json","Accept":"application/json, text/event-stream","MCP-Protocol-Version":"2025-06-18"}
def rpc(target,method,params=None):
    body={"jsonrpc":"2.0","id":1,"method":method}
    if params is not None: body["params"]=params
    with urllib.request.urlopen(urllib.request.Request(target,data=json.dumps(body).encode(),headers=headers),timeout=10) as response:
        result=json.load(response)
        if "error" in result: raise RuntimeError(str(result["error"]))
        return result["result"]
for i in range(40):
    try:
        result=rpc(url,"initialize",{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"rust-read-test","version":"1"}})
        break
    except (OSError,urllib.error.URLError):
        time.sleep(.25)
else:
    raise SystemExit("Rust HTTP MCP initialization failed.")
headers["MCP-Protocol-Version"]=result["protocolVersion"]
assert result["serverInfo"]["name"]=="just-in-time-knowledge-ladybug",result
tools=rpc(url,"tools/list",{})["tools"]
names={t["name"] for t in tools}
assert {"get_ladybug","list_projects_ladybug","capabilities_ladybug"} <= names,names
try:
    rpc(root,"tools/list",{})
except urllib.error.HTTPError as e:
    assert e.code in (401,403,404),e.code
else:
    raise SystemExit("Refusing exposure: unauthenticated canonical path was accessible.")
print("Native HTTP MCP verified; bare /mcp refused.")
PYREMOTE
kill -0 "$MCP_PID" || fail "Rust process exited."
"$TS" funnel --bg --https="$HTTPS_PORT" "http://127.0.0.1:$PORT"
FUNNEL_STARTED=1
# Verify public HTTPS transport against the actual Rust implementation; never log the key.
JITK_TEST_URL_KEY="$URL_KEY" python3 - "$HOST" "$HTTPS_PORT" <<'PYHTTPS'
import json,os,sys,time,urllib.request,urllib.error
url=f"https://{sys.argv[1]}:{sys.argv[2]}/mcp/"+os.environ["JITK_TEST_URL_KEY"]
body=json.dumps({"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"capabilities_ladybug","arguments":{}}}).encode()
headers={"Content-Type":"application/json","Accept":"application/json, text/event-stream","MCP-Protocol-Version":"2025-06-18"}
for attempt in range(15):
    try:
        request=urllib.request.Request(url,data=body,headers=headers)
        with urllib.request.urlopen(request,timeout=6) as response:
            result=json.load(response)["result"]
        envelope=result.get("structuredContent") or next(json.loads(c["text"]) for c in result["content"] if c.get("type")=="text")
        assert envelope["data"]["identity"]["implementation_language"]=="Rust"
        assert envelope["data"]["identity"]["read_only"] is True
        print("Public HTTPS MCP verified: native Rust read-only implementation.")
        break
    except (OSError,urllib.error.URLError):
        time.sleep(1)
else:
    raise SystemExit("Public HTTPS MCP did not respond; temporary route will be removed.")
PYHTTPS
printf '\nChatGPT MCP name: JITK Rust Ladybug\n'
printf 'MCP URL (private credential; only paste into MCP settings): https://%s:%s/mcp/%s\n' "$HOST" "$HTTPS_PORT" "$URL_KEY"
printf 'Authentication in ChatGPT: No authentication (native capability URL authenticates the request).\n'
printf 'Leave this terminal running during the test. Ctrl-C revokes the URL and removes only this new Funnel.\n'
wait "$MCP_PID"
