#!/usr/bin/env bash
# One-time setup for OpenAI's Secure MCP Tunnel, using the existing Rust stdio MCP.
# No HTTP listener, public ingress, gateway, Python runtime, or lifecycle worker.
set -euo pipefail
ROOT="$HOME/jitk/jit-rust-ladybug"
LAUNCH="$ROOT/bin/jitk-rust-read"
REPO="$1"
REF="origin/fix/rust-kp-read-mcp"
RUNTIME="knowledge-positions/research/ladybug/runtime"
fail() { printf 'BLOCKED: %s\n' "$*" >&2; exit 1; }
[ "$(uname -s)" = Darwin ] && [ "$(uname -m)" = arm64 ] || fail "Expected Apple Silicon Mac."
[ -t 1 ] && [ -r /dev/tty ] || fail "Run from an interactive Mac terminal."
# Reuse the existing installer and Cargo target; it only rebuilds when Git has changed.
git -C "$REPO" show "$REF:$RUNTIME/install-read.sh" | bash -s -- "$REPO"
[ -x "$LAUNCH" ] || fail "Rust MCP launcher is missing."
# Install only the official OpenAI tunnel binary if it is not present.
CLI="$(command -v tunnel-client || true)"
if [ -z "$CLI" ]; then
    CLI="$ROOT/bin/tunnel-client"
    if [ ! -x "$CLI" ]; then
        python3 - "$CLI" <<'PY'
import hashlib, io, json, os, pathlib, shutil, sys, tempfile, urllib.request, zipfile
target=pathlib.Path(sys.argv[1])
api="https://api.github.com/repos/openai/tunnel-client/releases/latest"
def retrieve(url):
    request=urllib.request.Request(url,headers={"User-Agent":"jitk-tunnel-install","Accept":"application/vnd.github+json"})
    with urllib.request.urlopen(request,timeout=120) as response:
        return response.read()
release=json.loads(retrieve(api))
names=[a for a in release["assets"] if a["name"].startswith("tunnel-client-") and a["name"].endswith("-darwin-arm64.zip")]
if len(names)!=1:
    raise SystemExit("Cannot uniquely identify the official macOS arm64 release; install from platform.openai.com/settings/organization/tunnels.")
a=names[0]
url=a["browser_download_url"]
if not url.startswith("https://github.com/openai/tunnel-client/releases/download/"):
    raise SystemExit("Unexpected download origin.")
blob=retrieve(url)
digest=a.get("digest")
if not digest or digest!="sha256:"+hashlib.sha256(blob).hexdigest():
    raise SystemExit("Release SHA256 unavailable or mismatched. Use the official Platform download.")
with zipfile.ZipFile(io.BytesIO(blob)) as archive:
    candidates=[n for n in archive.namelist() if pathlib.PurePosixPath(n).name=="tunnel-client" and not n.endswith("/")]
    if len(candidates)!=1: raise SystemExit("Unexpected tunnel-client release layout.")
    fd,tmp=tempfile.mkstemp(dir=target.parent)
    try:
        with os.fdopen(fd,"wb") as out, archive.open(candidates[0]) as source: shutil.copyfileobj(source,out)
        os.chmod(tmp,0o755)
        os.replace(tmp,target)
    finally:
        if os.path.exists(tmp): os.unlink(tmp)
print("Installed official tunnel-client",release["tag_name"])
PY
    fi
fi
"$CLI" help quickstart >/dev/null
printf '\nCreate or select a private tunnel: https://platform.openai.com/settings/organization/tunnels\n'
printf 'Associate your ChatGPT account/workspace and use a runtime API key with Tunnels Read + Use.\n'
printf 'Runtime keys: https://platform.openai.com/settings/organization/api-keys\n'
TUNNEL_ID="${CONTROL_PLANE_TUNNEL_ID:-}"
if [ -z "$TUNNEL_ID" ]; then
    printf 'Tunnel ID: ' > /dev/tty
    IFS= read -r TUNNEL_ID < /dev/tty
fi
[[ "$TUNNEL_ID" =~ ^tunnel_([a-z0-9]{4}_)?[a-z0-9]{32}$ ]] || fail "Invalid tunnel ID."
if [ -z "${CONTROL_PLANE_API_KEY:-}" ]; then
    printf 'Runtime API key (hidden): ' > /dev/tty
    IFS= read -rs CONTROL_PLANE_API_KEY < /dev/tty
    printf '\n' > /dev/tty
fi
[ -n "$CONTROL_PLANE_API_KEY" ] || fail "A runtime API key is required."
export CONTROL_PLANE_API_KEY CONTROL_PLANE_TUNNEL_ID="$TUNNEL_ID"
unset MCP_SERVER_URL MCP_COMMAND
"$CLI" doctor --control-plane.tunnel-id "$TUNNEL_ID" --mcp.command "$LAUNCH" --health.listen-addr 127.0.0.1:0 --explain
printf '\nChatGPT Plugins → Add custom MCP server → Connection: Tunnel\n'
printf 'Name: JITK Rust Ladybug\nTunnel ID: %s\nAuthentication: No authentication (private tunnel access controls apply).\n' "$TUNNEL_ID"
printf 'Keep this terminal running while connecting and testing. No existing Python server is changed.\n'
# The supported OpenAI client launches the existing Rust executable over stdio.
exec "$CLI" run --control-plane.tunnel-id "$TUNNEL_ID" --mcp.command "$LAUNCH" --health.listen-addr 127.0.0.1:0
