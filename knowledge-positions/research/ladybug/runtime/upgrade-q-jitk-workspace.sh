#!/usr/bin/env bash
# Update the existing Q JITK Rust LaunchAgent from an exact revision (prebuilt by default).
# Local mode compiles only; development tests run outside installation. No credential rotation.
# Usage: upgrade-q-jitk-workspace.sh <repo-clone> [branch] [commit]
# The branch defaults to the clone's, the commit to the branch's latest. Name the accepted commit when
# later ones (documents, for example) have been pushed on top of it.
# Replace only the existing application; restore its previous executable and settings on failure.
set -euo pipefail
REPO="$1"
BRANCH="${2:-$(git -C "$REPO" rev-parse --abbrev-ref HEAD)}"
LABEL="${LABEL:-org.jitk.rust-ladybug-read}"
PLIST="${PLIST:-$HOME/Library/LaunchAgents/$LABEL.plist}"
WORKFLOW="${WORKFLOW:-ladybug-rust-read-build.yml}"
ARTIFACT="${ARTIFACT:-jitk-ladybug-macos-$(uname -m)-install}"
RUN_SCAN_LIMIT="${RUN_SCAN_LIMIT:-30}"
GUI="gui/$(id -u)"
git -C "$REPO" fetch --quiet origin "$BRANCH"
REV="$(git -C "$REPO" rev-parse --verify --quiet "${3:-origin/$BRANCH}^{commit}")" || { echo "No such commit: ${3:-origin/$BRANCH}; existing installation unchanged." >&2; exit 1; }
git -C "$REPO" merge-base --is-ancestor "$REV" "origin/$BRANCH" || { echo "Commit $REV is not on $BRANCH; existing installation unchanged." >&2; exit 1; }
REPOSITORY="$(git -C "$REPO" remote get-url origin | sed -E 's#^.*[:/]([^/:]+/[^/]+)$#\1#; s#\.git$##')"
[[ -f "$PLIST" ]]
plutil -lint "$PLIST"
launchctl print "$GUI" >/dev/null || { echo "LaunchAgent domain $GUI is unavailable; run in the logged-in Mac user session." >&2; exit 1; }
if [[ "${JITK_INSTALL_MODE:-prebuilt}" != local ]]; then
  command -v gh >/dev/null
  gh auth status --hostname github.com >/dev/null 2>&1 || { echo "Existing GitHub CLI authorization required: gh auth login" >&2; exit 1; }
fi
# Existing installation facts come from its own LaunchAgent, not from this script.
eval "$(python3 - "$PLIST" <<'PY'
import hashlib, os, pathlib, plistlib, shlex, sys
p = pathlib.Path(sys.argv[1]); assert not p.is_symlink()
d = plistlib.loads(p.read_bytes()); e = d["EnvironmentVariables"]
a = d["ProgramArguments"]
assert a[1] in ("shared-read-service", "shared-service")
assert pathlib.Path(e["JITK_DB"]).is_file()
assert pathlib.Path(e["JITK_READ_MCP_TOKEN_BASE"] + ".mcp-token").is_file()
binding = hashlib.sha256(os.path.realpath(e["JITK_DB"]).encode()).hexdigest()
print(f"BIN={shlex.quote(a[0])} PORT={shlex.quote(a[2])} BINDING={binding}")
PY
)"
[[ -x "$BIN" ]]
STAGE="$(mktemp -d)"
trap 'rm -rf "$STAGE"' EXIT
if [[ "${JITK_INSTALL_MODE:-prebuilt}" == local ]]; then
  SOURCE="$(mktemp -d)"
  trap 'git -C "$REPO" worktree remove --force "$SOURCE" >/dev/null 2>&1 || true; rm -rf "$STAGE"' EXIT
  git -C "$REPO" worktree add --detach "$SOURCE" "$REV"
  RUNTIME=knowledge-positions/research/ladybug/runtime
  export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$REPO/$RUNTIME/target}"
  export CARGO_INCREMENTAL=1
  if prefix="$(brew --prefix openssl@3 2>/dev/null)"; then
    export OPENSSL_ROOT_DIR="$prefix" OPENSSL_DIR="$prefix" CMAKE_PREFIX_PATH="$prefix"
  fi
  (cd "$SOURCE/$RUNTIME" && cargo build --locked --bin jitk-ladybug)
  cp "$CARGO_TARGET_DIR/debug/jitk-ladybug" "$STAGE/jitk-ladybug"
  NEW="$STAGE/jitk-ladybug"
  chmod 755 "$NEW"
  "$NEW" --version
else
RUN="$(gh run list --repo "$REPOSITORY" --workflow "$WORKFLOW" --branch "$BRANCH" --commit "$REV" --status success --limit "$RUN_SCAN_LIMIT" --json databaseId --jq '.[].databaseId' | while read -r id; do
  if grep -q . < <(gh api "repos/$REPOSITORY/actions/runs/$id/artifacts" --jq ".artifacts[] | select(.name==\"$ARTIFACT\" and .expired==false) | .id"); then echo "$id"; break; fi
done)"
[[ -n "$RUN" ]] || { echo "No verified prebuilt artifact for $REV; existing installation unchanged." >&2; exit 1; }
gh run download "$RUN" --repo "$REPOSITORY" --name "$ARTIFACT" --dir "$STAGE"
tar -xzf "$STAGE"/*.tar.gz -C "$STAGE"
[[ "$(cat "$STAGE/revision")" = "$REV" ]]
(cd "$STAGE" && shasum -a 256 -c SHA256SUMS)
NEW="$STAGE/jitk-ladybug"
chmod 755 "$NEW"
[[ "$(file "$NEW")" == *"$(uname -m)"* ]]
# Every non-system library the new binary links must exist on this Mac before anything is stopped.
if [[ -f "$STAGE/libraries" ]]; then
  while read -r lib; do
    case "$lib" in /usr/lib/*|/System/*|@*) ;; *) [[ -e "$lib" ]] || { echo "Linked library missing on this Mac: $lib; existing installation unchanged." >&2; exit 1; } ;; esac
  done < <(awk 'NR>1 {print $1}' "$STAGE/libraries")
fi
fi
# The skills of this revision; they replace the existing copies once the backup is made.
for name in jitk jitk-ladybug; do
  path="$(git -C "$REPO" ls-tree -r --name-only "$REV" | grep -E "(^|/)skills/$name/SKILL\.md$" | head -1 || true)"
  [[ -n "$path" ]] || continue
  mkdir -p "$STAGE/tree" "$STAGE/skills/$name"
  git -C "$REPO" archive "$REV" "$(dirname "$path")" | tar -x -C "$STAGE/tree"
  cp -R "$STAGE/tree/$(dirname "$path")/." "$STAGE/skills/$name/"
done
python3 - "$PLIST" "$BIN" "$NEW" "$GUI" "$LABEL" "$REV" "$PORT" "$BINDING" "$STAGE/skills" <<'PY'
import json, os, pathlib, plistlib, re, signal, shutil, subprocess, sys, tempfile, time, urllib.request, urllib.error
plist, binary, new = map(pathlib.Path, sys.argv[1:4]); gui, label, rev, port, binding, staged = sys.argv[4:]
service = gui + "/" + label; original = plist.read_bytes(); cfg = plistlib.loads(original); env = cfg["EnvironmentVariables"]
token = pathlib.Path(env["JITK_READ_MCP_TOKEN_BASE"] + ".mcp-token").read_text().strip()
assert token and cfg["ProgramArguments"][2] == port
def run(*args, check=True): return subprocess.run(args, check=check, stdout=subprocess.DEVNULL)
def atomic(path, data, mode):
    fd, tmp = tempfile.mkstemp(dir=path.parent)
    try:
        with os.fdopen(fd, "wb") as f: f.write(data)
        os.chmod(tmp, mode); os.replace(tmp, path)
    finally:
        if os.path.exists(tmp): os.unlink(tmp)
def call(i, method, params, timeout=15):
    body = json.dumps({"jsonrpc": "2.0", "id": i, "method": method, "params": params}).encode()
    req = urllib.request.Request(f"http://127.0.0.1:{port}/mcp", data=body, headers={"Content-Type": "application/json", "Accept": "application/json, text/event-stream", "Authorization": "Bearer " + token, "X-JITK-Database-Binding": binding, "MCP-Protocol-Version": "2025-06-18"})
    try:
        with urllib.request.urlopen(req, timeout=timeout) as response: obj = json.load(response)
    except urllib.error.HTTPError as exc:
        raise RuntimeError(f"native HTTP {exc.code}: {exc.read(500).decode(errors='replace')}") from None
    if obj.get("id") != i or "result" not in obj: raise RuntimeError(f"native RPC rejected {method}: {obj.get('error', {})}")
    return obj["result"]
def capabilities(seconds=30):
    # Registration is not readiness. Bound elapsed time, including HTTP requests.
    deadline = time.monotonic() + seconds
    last = None
    while time.monotonic() < deadline:
        try:
            result = call(1, "tools/call", {"name": "capabilities_ladybug", "arguments": {}}, timeout=min(2, max(0.1, deadline - time.monotonic())))
            if result.get("isError") or result.get("structuredContent", {}).get("outcome") != "completed":
                raise RuntimeError("Native MCP did not return a completed capabilities receipt")
            return result
        except Exception as exc:
            last = exc
            time.sleep(min(1, max(0, deadline - time.monotonic())))
    raise RuntimeError(f"Native owner did not answer capabilities within {seconds}s: {last}; inspect {cfg.get('StandardErrorPath')}")
# Upgrade only this application. Never enumerate, copy, checkpoint or stop databases.
revision = pathlib.Path(str(binary) + ".git-revision")
skills = [d / n.name for d in (pathlib.Path.home() / x for x in (".agents/skills", ".claude/skills", ".gemini/config/skills")) if d.is_dir()
          for n in (sorted(pathlib.Path(staged).iterdir()) if os.path.isdir(staged) else [])]
previous = binary.read_bytes()
previous_revision = revision.read_bytes() if revision.exists() else None
def service_state():
    return subprocess.run(["launchctl", "print", service], capture_output=True, text=True)
def disabled_state():
    result = subprocess.run(["launchctl", "print-disabled", gui], capture_output=True, text=True)
    matched = re.search(r'^\s*"?'+re.escape(label)+r'"?\s*=>\s*(disabled|enabled|true|false)\b', result.stdout, re.M)
    return matched.group(1) if matched else "not explicitly disabled"
def agent_state():
    state = service_state()
    if state.returncode != 0:
        return "not registered", None
    phase = re.search(r"(?m)^\s*state = ([^\n]+)$", state.stdout)
    pid = re.search(r"(?m)^\s*pid = (\d+)\s*$", state.stdout)
    return phase.group(1).strip() if phase else "registered", int(pid.group(1)) if pid else None
def start_mcp():
    # Never bootstrap a registered service again. A failed bootstrap can still
    # have registered the job; consult launchd instead of trusting the exit code.
    disabled = disabled_state()
    if disabled in ("disabled", "true"):
        raise RuntimeError(f"LaunchAgent {service} is explicitly disabled; enable it before installation")
    last = ""
    for attempt in range(1, 4):
        if service_state().returncode == 0:
            break
        result = subprocess.run(["launchctl", "bootstrap", gui, str(plist)], capture_output=True, text=True)
        last = (result.stderr or result.stdout).strip()
        if service_state().returncode == 0:
            break
        print(f"LaunchAgent registration attempt {attempt}/3 failed (exit {result.returncode}): {last}", file=sys.stderr)
        if attempt < 3:
            time.sleep(2)
    else:
        raise RuntimeError(f"LaunchAgent {service} not registered after 3 attempts; launchctl: {last}; disabled state: {disabled_state()}; inspect {cfg.get('StandardErrorPath')}")
    phase, pid = agent_state()
    print(f"LaunchAgent registered: state={phase}; pid={pid}")
    if pid is None:
        # Start an already registered job, without killing a live process.
        result = subprocess.run(["launchctl", "kickstart", service], capture_output=True, text=True)
        if result.returncode != 0 and agent_state()[1] is None:
            print(f"LaunchAgent kickstart: {result.stderr.strip()}", file=sys.stderr)
def listener_pids():
    result = subprocess.run(["lsof", "-nP", "-t", f"-iTCP:{port}", "-sTCP:LISTEN"], capture_output=True, text=True)
    return {int(x) for x in result.stdout.split() if x.isdigit()}
def is_existing_mcp(pid):
    result = subprocess.run(["ps", "-p", str(pid), "-o", "comm="], capture_output=True, text=True)
    return result.returncode == 0 and result.stdout.strip() == str(binary)
def stop_mcp():
    state = service_state()
    match = re.search(r"(?m)^\s*pid = (\d+)\s*$", state.stdout)
    targets = {int(match.group(1))} if match else set()
    targets.update(pid for pid in listener_pids() if is_existing_mcp(pid))
    if state.returncode == 0:
        run("launchctl", "bootout", service, check=False)
    for sig in (signal.SIGTERM, signal.SIGKILL):
        for _ in range(10):
            if not any(is_existing_mcp(pid) for pid in targets) and service_state().returncode != 0 and not listener_pids(): return
            time.sleep(1)
        for pid in targets:
            if is_existing_mcp(pid):
                try: os.kill(pid, sig)
                except ProcessLookupError: pass
    for _ in range(10):
        if not any(is_existing_mcp(pid) for pid in targets) and service_state().returncode != 0 and not listener_pids(): return
        time.sleep(1)
    raise RuntimeError("MCP service or listener still blocks installation; unrelated processes left untouched")
if cfg.get("Label") != label:
    raise RuntimeError(f"LaunchAgent label mismatch: expected {label}, got {cfg.get('Label')}")
if disabled_state() in ("disabled", "true"):
    raise RuntimeError(f"LaunchAgent {service} is explicitly disabled; existing installation unchanged")
loaded = service_state().returncode == 0
stopped = False
replaced = False
try:
    stopped = True
    stop_mcp()
    cfg["ProgramArguments"][1] = "shared-service"
    env["JITK_MCP_WORKSPACE"] = "1"
    # Bind universal Read to the already authorized native MCP, not a database handle.
    # Leave explicitly installed alternate provider settings untouched; reuse the
    # existing owner credential file rather than copying its secret into the plist.
    local_mcp = f"http://127.0.0.1:{port}/mcp"
    env.setdefault("LADYBUG_MCP_URL", local_mcp)
    if env["LADYBUG_MCP_URL"] == local_mcp:
        env.setdefault("LADYBUG_MCP_TOKEN_FILE", env["JITK_READ_MCP_TOKEN_BASE"] + ".mcp-token")
        env.setdefault("LADYBUG_MCP_HEADERS_JSON", json.dumps({"X-JITK-Database-Binding": binding}))
    replaced = True
    atomic(binary, new.read_bytes(), 0o755)
    atomic(plist, plistlib.dumps(cfg), 0o600)
    run("plutil", "-lint", str(plist))
    start_mcp()
    capabilities()
    print("MCP is ready: native capabilities returned a completed receipt.")
    # Verify the universal command is installed and its actual selected native MCP
    # answers a read. This requires no database mutation or retrieval fixture data.
    discovered = call(2, "tools/call", {"name": "read_capabilities", "arguments": {"storage": "ladybug"}})
    assert not discovered.get("isError"), "Universal Read capability discovery failed"
    native_tools = discovered.get("structuredContent", {}).get("tools", [])
    assert any(t.get("name") == "search_ladybug" for t in native_tools), "Native search is not discoverable"
    routed = call(3, "tools/call", {"name": "read", "arguments": {"storage": "ladybug", "tool": "capabilities_ladybug", "arguments": {}}})
    assert not routed.get("isError"), "Universal Read could not invoke the native MCP"
    assert routed.get("structuredContent", {}).get("outcome") == "completed", "Native MCP capability receipt missing"
    atomic(revision, (rev + "\n").encode(), 0o600)
    for x in skills: shutil.copytree(pathlib.Path(staged) / x.name, x, dirs_exist_ok=True)
    print("Installed existing MCP; database files and independent processes untouched.")
except BaseException:
    if replaced:
        stop_mcp()
        atomic(binary, previous, 0o755)
        atomic(plist, original, 0o600)
        if previous_revision is None: revision.unlink(missing_ok=True)
        else: atomic(revision, previous_revision, 0o600)
    if stopped and loaded:
        try:
            start_mcp()
            capabilities()
            print("Previous MCP restored and responsive.", file=sys.stderr)
        except Exception as rollback_error:
            print(f"Previous executable and settings restored, but service restart was not verified: {rollback_error}", file=sys.stderr)
    raise
PY
printf "\nInstalled existing Q JITK native workspace at %s. Refresh the existing gateway tool catalog; no route or credential changed.\nNext (AGENTS.md): use the actual Q JITK MCP to retrieve and resolve original evidence from the intended database; this script does not.\n" "$REV"
