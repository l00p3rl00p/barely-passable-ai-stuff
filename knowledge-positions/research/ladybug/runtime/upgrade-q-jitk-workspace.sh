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
LABEL="${LABEL:-}"
PLIST="${PLIST:-}"
WORKFLOW="${WORKFLOW:-ladybug-rust-read-build.yml}"
ARTIFACT="${ARTIFACT:-jitk-ladybug-macos-$(uname -m)-install}"
RUN_SCAN_LIMIT="${RUN_SCAN_LIMIT:-30}"
GUI="gui/$(id -u)"
git -C "$REPO" fetch --quiet origin "$BRANCH"
REV="$(git -C "$REPO" rev-parse --verify --quiet "${3:-origin/$BRANCH}^{commit}")" || { echo "No such commit: ${3:-origin/$BRANCH}; existing installation unchanged." >&2; exit 1; }
git -C "$REPO" merge-base --is-ancestor "$REV" "origin/$BRANCH" || { echo "Commit $REV is not on $BRANCH; existing installation unchanged." >&2; exit 1; }
REPOSITORY="$(git -C "$REPO" remote get-url origin | sed -E 's#^.*[:/]([^/:]+/[^/]+)$#\1#; s#\.git$##')"
launchctl print "$GUI" >/dev/null || { echo "LaunchAgent domain $GUI is unavailable; run in the logged-in Mac user session." >&2; exit 1; }
if [[ "${JITK_INSTALL_MODE:-prebuilt}" != local ]]; then
  command -v gh >/dev/null
  gh auth status --hostname github.com >/dev/null 2>&1 || { echo "Existing GitHub CLI authorization required: gh auth login" >&2; exit 1; }
fi
# Select the existing live Q MCP owner, not an old disabled service name.
# The authenticated capability receipt and listener establish ownership before any build or stop.
OWNER="$(python3 - "$PLIST" "$LABEL" "$GUI" <<'PYCODE'
import hashlib, json, os, pathlib, plistlib, re, shlex, subprocess, sys, urllib.request
requested, label_filter, gui = sys.argv[1:]
directory = pathlib.Path.home() / "Library/LaunchAgents"
paths = [pathlib.Path(requested)] if requested else sorted(directory.glob("*.plist"))
matches, observations = [], []
for p in paths:
    if p.is_symlink() or not p.is_file(): continue
    try:
        d = plistlib.loads(p.read_bytes()); e = d.get("EnvironmentVariables", {})
        a = d.get("ProgramArguments", []); label = d.get("Label", "")
        if label_filter and label != label_filter: continue
        if len(a) < 3 or a[1] not in ("shared-read-service", "shared-service") or not e.get("JITK_READ_MCP_TOKEN_BASE") or not e.get("JITK_DB"): continue
        if not pathlib.Path(a[0]).is_file() or not pathlib.Path(e["JITK_DB"]).is_file(): continue
        port = int(a[2]); assert 0 < port < 65536
        status = subprocess.run(["launchctl", "print", f"{gui}/{label}"], capture_output=True, text=True)
        pid = re.search(r"(?m)^\s*pid = (\d+)\s*$", status.stdout)
        if status.returncode or not pid:
            observations.append(f"{label}: not running"); continue
        listen = subprocess.run(["lsof", "-nP", "-a", "-p", pid.group(1), f"-iTCP:{port}", "-sTCP:LISTEN"], capture_output=True, text=True)
        if listen.returncode:
            observations.append(f"{label}: registered but not listening"); continue
        binding = hashlib.sha256(os.path.realpath(e["JITK_DB"]).encode()).hexdigest()
        token = pathlib.Path(e["JITK_READ_MCP_TOKEN_BASE"] + ".mcp-token").read_text().strip()
        msg = json.dumps({"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"capabilities_ladybug","arguments":{}}}).encode()
        request = urllib.request.Request(f"http://127.0.0.1:{port}/mcp", data=msg, headers={"Content-Type":"application/json","Accept":"application/json, text/event-stream","Authorization":"Bearer "+token,"X-JITK-Database-Binding":binding,"MCP-Protocol-Version":"2025-06-18"})
        with urllib.request.urlopen(request, timeout=30) as response: reply = json.load(response)
        result = reply.get("result", {}); receipt = result.get("structuredContent", {})
        if reply.get("id") != 1 or result.get("isError") or receipt.get("outcome") != "completed":
            observations.append(f"{label}: no completed authenticated capability receipt"); continue
        identity = receipt.get("data", {}).get("identity", {})
        if identity.get("database_binding") != binding:
            observations.append(f"{label}: native binding did not match"); continue
        matches.append((p, label, a[0], port, binding, identity.get("implementation_version", "unknown")))
    except Exception as exc:
        observations.append(f"{p.name}: {type(exc).__name__}")
if len(matches) != 1:
    print(f"Expected one responsive Q gateway owner; found {len(matches)}. No service started or changed.", file=sys.stderr)
    for item in observations: print(item, file=sys.stderr)
    for _, label, _, _, _, version in matches: print(f"Live candidate: {label} ({version})", file=sys.stderr)
    if len(matches) > 1: print("Select the intended existing gateway owner with LABEL=<verified label>.", file=sys.stderr)
    sys.exit(1)
p, label, binary, port, binding, version = matches[0]
print(f"Existing live Q MCP: {label}, version {version}", file=sys.stderr)
for k,v in {"PLIST":str(p),"LABEL":label,"BIN":binary,"PORT":str(port),"BINDING":binding}.items():
    print(f"{k}={shlex.quote(v)}")
PYCODE
)"
eval "$OWNER"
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
  # Link the official shared engine on macOS. The static archive contains ZSTD
  # already and whole-archive linkage collides with Tantivy's zstd-sys.
  # Keep the versioned engine in application support, not the temporary worktree.
  NATIVE_CONFIG="$(bash "$SOURCE/$RUNTIME/prepare-shared-lbug-macos.sh")"
  eval "$NATIVE_CONFIG"
  (cd "$SOURCE/$RUNTIME" && cargo build --locked --bin jitk-ladybug)
  cp "$CARGO_TARGET_DIR/debug/jitk-ladybug" "$STAGE/jitk-ladybug"
  NEW="$STAGE/jitk-ladybug"
  chmod 755 "$NEW"
  # CMake sets VERSION/SOVERSION; macOS records liblbug.0.dylib as its install name.
  linked="$(otool -L "$NEW")"
  printf '%s\n' "$linked" | grep -E '(^|/|[[:space:]])liblbug(\.[0-9]+)*\.dylib([[:space:]]|$)' || { printf '%s\n' "$linked" >&2; echo "No shared Ladybug engine linked; existing MCP unchanged." >&2; exit 1; }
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
# The write statements of a graph store are configuration: the storage list example of the installed revision.
STORAGE_EXAMPLE="$(git -C "$REPO" show "$REV:knowledge-positions/languages/rust/storages/storages.example.json")"
python3 - "$PLIST" "$BIN" "$NEW" "$GUI" "$LABEL" "$REV" "$PORT" "$BINDING" "$STORAGE_EXAMPLE" <<'PY'
import ctypes, json, os, pathlib, plistlib, re, subprocess, sys, tempfile, time, urllib.request, urllib.error
plist, binary, new = map(pathlib.Path, sys.argv[1:4]); gui, label, rev, port, binding, example = sys.argv[4:]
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
def capabilities(seconds=90):
    # Registration is not readiness. Bound elapsed time, including HTTP requests.
    deadline = time.monotonic() + seconds
    last = None
    while time.monotonic() < deadline:
        try:
            result = call(1, "tools/call", {"name": "capabilities_ladybug", "arguments": {}}, timeout=min(30, max(0.1, deadline - time.monotonic())))
            if result.get("isError") or result.get("structuredContent", {}).get("outcome") != "completed":
                raise RuntimeError(f"Native MCP did not return a completed capabilities receipt: {json.dumps(result)[:500]}")
            return result
        except Exception as exc:
            last = exc
            time.sleep(min(1, max(0, deadline - time.monotonic())))
    raise RuntimeError(f"Native owner did not answer capabilities within {seconds}s: {last}; inspect {cfg.get('StandardErrorPath')}")
# Upgrade only this application. Never enumerate, copy, checkpoint or stop databases.
revision = pathlib.Path(str(binary) + ".git-revision")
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
        raise RuntimeError(f"Previously active LaunchAgent {service} became disabled; refusing to start another service")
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
def stop_mcp():
    # launchd owns the selected live MCP. Stop only that job and allow its native
    # SIGTERM drain to finish. Never terminate unrelated services or delete locks.
    if service_state().returncode == 0:
        run("launchctl", "bootout", service)
    deadline = time.monotonic() + 30
    while time.monotonic() < deadline:
        listener = subprocess.run(["lsof", "-nP", "-t", f"-iTCP:{port}", "-sTCP:LISTEN"], capture_output=True, text=True)
        if service_state().returncode != 0 and not listener.stdout.strip():
            return
        time.sleep(1)
    raise RuntimeError("Selected MCP did not stop within 30 seconds; existing executable unchanged")
if cfg.get("Label") != label:
    raise RuntimeError(f"LaunchAgent label mismatch: expected {label}, got {cfg.get('Label')}")
loaded = service_state().returncode == 0
if not loaded:
    raise RuntimeError("Selected live MCP stopped during preparation; no installation attempted")
# An engine older than the database's storage version cannot open it: refuse while the current MCP still runs.
if os.environ.get("LBUG_LIBRARY_DIR"):
    reads = ctypes.CDLL(os.environ["LBUG_LIBRARY_DIR"] + "/liblbug.dylib").lbug_get_storage_version()
    with open(env["JITK_DB"], "rb") as f: stored = int.from_bytes(f.read(12)[4:], "little")
    if reads < stored:
        raise RuntimeError(f"New engine reads storage up to version {reads}; the database is version {stored}. Existing MCP left running")
# The storage list, where the new program looks for it. Created when absent, never overwritten. It takes over
# the storage settings (<NAME>_MCP_*) the service had, so that Read keeps reaching them. Made before the
# service is stopped: a setting that cannot be carried over stops the upgrade with nothing changed.
def storage_list():
    home = pathlib.Path(env.get("JITK_HOME") or pathlib.Path.home() / "jitk/jit-ladybug")
    path = pathlib.Path(env.get("JITK_STORAGES") or home / "storages.json")
    if path.exists() or path.is_symlink():
        print(f"Storage list kept as it is: {path}")
        return None
    database = pathlib.Path(env["JITK_DB"]).stem
    servers = {"ladybug": {"url": f"http://127.0.0.1:{port}/mcp", "tokenFile": env["JITK_READ_MCP_TOKEN_BASE"] + ".mcp-token",
        "headers": {"X-JITK-Database-Binding": binding},
        "write": {"tool": "scan_ladybug", "arguments": {"scope": {"project": database}, "sources": ["$location"]}}}}
    for key, url in env.items():
        if not key.endswith("_MCP_URL") or not url.strip(): continue
        prefix = key[:-len("_MCP_URL")]; name = prefix.lower()
        get = lambda suffix: env.get(f"{prefix}_{suffix}", "").strip()
        if name == "ladybug" and url == servers[name]["url"]: entry = servers[name]
        else:
            entry = {"url": url}
            if get("MCP_TOKEN") or get("TOKEN"):
                raise RuntimeError(f"{prefix} has its token in the LaunchAgent settings; the storage list takes no secrets. Write {path} with a tokenFile or headersHelper, then run this again. Nothing changed")
        if get("MCP_TOKEN_FILE"): entry["tokenFile"] = get("MCP_TOKEN_FILE")
        if get("MCP_HEADERS_JSON"): entry["headers"] = json.loads(get("MCP_HEADERS_JSON"))
        if get("MCP_READ_TOOLS"): entry["readTools"] = [t.strip() for t in get("MCP_READ_TOOLS").split(",") if t.strip()]
        if get("GRAPH"):
            entry["write"] = dict(json.loads(example)["mcpServers"]["omnigraph"]["write"], arguments={"graph": get("GRAPH"), "branch": get("BRANCH") or "main"})
            if get("MCP_REQUEST_BYTES"): entry["write"]["requestBytes"] = int(get("MCP_REQUEST_BYTES"))
        servers[name] = entry
    path.parent.mkdir(parents=True, exist_ok=True)
    atomic(path, (json.dumps({"mcpServers": servers}, indent=2) + "\n").encode(), 0o600)
    print(f"Storage list created: {path} ({', '.join(servers)})")
    return path
stopped = False
replaced = False
created_list = storage_list()
try:
    # The parser's grammars are fetched and checked by the parser library itself, with the service's own
    # settings, while the current MCP still runs: a first scan has no time limit to fit them into.
    subprocess.run([str(new), "prefetch-grammars"], env={**os.environ, **env}, check=True)
    stopped = True
    stop_mcp()
    cfg["ProgramArguments"][1] = "shared-service"
    replaced = True
    atomic(binary, new.read_bytes(), 0o755)
    atomic(plist, plistlib.dumps(cfg), 0o600)
    start_mcp()
    receipt = capabilities()
    expected = subprocess.check_output([str(binary), "--version"], text=True).strip().split()[-1]
    actual = receipt.get("structuredContent", {}).get("data", {}).get("identity", {}).get("implementation_version")
    if actual != expected:
        raise RuntimeError(f"Running MCP is {actual}, expected {expected}; refusing to accept a different owner")
    print(f"MCP is ready: native capabilities report {actual}.")
    atomic(revision, (rev + "\n").encode(), 0o600)
    print("Installed existing MCP; database files and independent processes untouched.")
except BaseException:
    if created_list: created_list.unlink(missing_ok=True)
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
printf "\nUpdated existing Q MCP at %s. Refresh the client tool catalog.\n" "$REV"
