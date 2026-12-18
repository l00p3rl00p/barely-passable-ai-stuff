#!/usr/bin/env bash
# Install the independent Rust MCP and run its native HTTP transport; reuse the proven Tailscale ingress.
# Existing Python owner, credentials, clients, and routes are not modified.
set -euo pipefail
ROOT="$HOME/jitk/jit-rust-ladybug"
REPO="$1"
REF=origin/fix/rust-kp-read-mcp
RUNTIME=knowledge-positions/research/ladybug/runtime
BIN="$ROOT/bin/jitk-ladybug"
PORT=61210
HTTPS_PORT=10000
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
if lsof -nP -iTCP:"$PORT" -sTCP:LISTEN >/dev/null 2>&1; then
    fail "Local port $PORT occupied; no existing process changed."
fi
"$TS" serve status --json | python3 -c '
import json,sys
s=json.load(sys.stdin) or {}
p=sys.argv[1]
if p in (s.get("TCP") or {}) or any(k.endswith(":"+p) for k in (s.get("Web") or {})):
    raise SystemExit("Requested Tailscale port already in use; no existing route changed.")
' "$HTTPS_PORT"
HOST="$("$TS" status --json | python3 -c 'import json,sys; print(json.load(sys.stdin)["Self"]["DNSName"].rstrip("."))')"
[ "$HOST" = alberts-macbook-air.tail68e23c.ts.net ] || fail "Unexpected Tailscale host $HOST."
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
export JITK_HOME JITK_DB="$DB" JITK_READ_MCP_TOKEN_BASE="$TOKEN_BASE"
unset JITK_MCP_WORKSPACE
MCP_PID=''
FUNNEL=0
cleanup(){
    if [ "$FUNNEL" = 1 ]; then "$TS" funnel --https="$HTTPS_PORT" off >/dev/null 2>&1 || :; fi
    if [ -n "$MCP_PID" ]; then kill "$MCP_PID" 2>/dev/null || :; wait "$MCP_PID" 2>/dev/null || :; fi
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM HUP
"$BIN" shared-read-service "$PORT" &
MCP_PID=$!
probe(){
    python3 - "$1" "$TOKEN_BASE.mcp-token" "$BINDING" <<'PY'
import sys,json,time,urllib.request,urllib.error
url,token_file,binding=sys.argv[1:]
token=open(token_file).read().strip()
headers={"Authorization":"Bearer "+token,"X-JITK-Database-Binding":binding,"MCP-Protocol-Version":"2025-06-18","Accept":"application/json, text/event-stream","Content-Type":"application/json"}
def call(name):
    payload=json.dumps({"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":name,"arguments":{}}}).encode()
    with urllib.request.urlopen(urllib.request.Request(url,data=payload,headers=headers),timeout=7) as r:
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
    except (urllib.error.URLError,OSError) as e:
        if isinstance(e,urllib.error.HTTPError) and e.code in (401,403,409): raise
        time.sleep(1)
else:
    raise SystemExit("Native MCP endpoint unavailable: "+url)
PY
}
probe "http://127.0.0.1:$PORT/mcp"
kill -0 "$MCP_PID" || fail "Rust MCP exited."
"$TS" funnel --bg --https="$HTTPS_PORT" "http://127.0.0.1:$PORT"
FUNNEL=1
probe "https://$HOST:$HTTPS_PORT/mcp"
printf '\nREADY: independent Rust MCP. ChatGPT connection: %s/mcp\n' "$SETUP"
printf 'Leave this terminal running for the read test. Ctrl-C stops only this Rust MCP and its new route.\n'
wait "$MCP_PID"
