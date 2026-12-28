#!/usr/bin/env bash
# Update the existing Q JITK Rust LaunchAgent in place from the CI-built artifact of the exact
# branch revision. No local build, Python reinstall, route change or credential rotation.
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
command -v gh >/dev/null
[[ "${JITK_INSTALL_MODE:-prebuilt}" == local ]] || gh auth status --hostname github.com >/dev/null 2>&1 || { echo "Existing GitHub CLI authorization required: gh auth login" >&2; exit 1; }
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
# Resolve the installed model once, before build acceptance or service replacement.
MODEL_ENV="$(python3 - "$PLIST" "$REPO" "$REV" <<'PY'
import pathlib, plistlib, shlex, sys, subprocess
authority = subprocess.check_output(["git", "-C", sys.argv[2], "show", sys.argv[3] + ":knowledge-positions/research/ladybug/model_artifact.py"], text=True)
model_api = {"__name__": "installed_model"}
exec(compile(authority, "model_artifact.py", "exec"), model_api)
env = plistlib.loads(pathlib.Path(sys.argv[1]).read_bytes())["EnvironmentVariables"]
# -- local model --
# Scan's parser fetches its embedding model (potion-base-8M) from Hugging Face at its first use. The copy this
# installation already has is the same model, so it is shown to the parser as a Hugging Face cache folder: links,
# no second copy. The long number is the version the parser asks for; it checks the files against its own checksums.
model = pathlib.Path(env.get("JITK_LADYBUG_MODEL_PATH", "/nonexistent"))
if not (model / "model.safetensors").is_file():
    home = pathlib.Path(env.get("JITK_HOME") or pathlib.Path.home() / "jitk/jit-ladybug")
    candidates = sorted((home / "models" / "potion-base-8M").glob("*/model.safetensors"))
    if len(candidates) == 1:
        model = candidates[0].parent
        env["JITK_LADYBUG_MODEL_PATH"] = str(model)
try:
    model = model_api["verify"](model)
except (OSError, ValueError) as exc:
    raise SystemExit(f"Installed model verification failed at {model}: {exc}; no service changed.")
env["JITK_LADYBUG_MODEL_PATH"] = str(model)
env["JITK_LADYBUG_MODEL_DIGEST"] = model_api["MODEL_DIGEST"]
if "HF_HUB_CACHE" in env: pass  # the host's own choice stays
elif (model / "model.safetensors").is_file():
    hub = model.parents[1] / "huggingface"; repo = hub / "models--xberg-io--embedding-models"; version = "4b127809f88a5aa1569d1238032b5ff40e5879bc"
    folder = repo / "snapshots" / version / "potion-base-8m"; folder.mkdir(parents=True, exist_ok=True); (repo / "refs").mkdir(exist_ok=True)
    for name in ("model.safetensors", "tokenizer.json", "config.json"):
        (folder / name).unlink(missing_ok=True); (folder / name).symlink_to(model / name)
    (repo / "refs/main").write_text(version)
    env["HF_HUB_CACHE"] = str(hub)   # where the parser looks for its model
    env["HF_HUB_OFFLINE"] = "1"      # use that folder only: no download, and no waiting for one without a network
else: raise SystemExit("Local embedding model unavailable; no service changed.")

for key in ("JITK_LADYBUG_MODEL_PATH", "JITK_LADYBUG_MODEL_DIGEST", "HF_HUB_CACHE", "HF_HUB_OFFLINE"):
    if key in env: print("export " + key + "=" + shlex.quote(env[key]))
if not env.get("JITK_LADYBUG_MODEL_DIGEST"):
    raise SystemExit("Installed model digest missing; no service changed.")
PY
)" || exit 1
eval "$MODEL_ENV"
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
  python3 "$SOURCE/$RUNTIME/check-scan-and-answer.py" "$NEW" "$SOURCE/knowledge-positions/core/lifecycle.md"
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
def call(i, method, params):
    body = json.dumps({"jsonrpc": "2.0", "id": i, "method": method, "params": params}).encode()
    req = urllib.request.Request(f"http://127.0.0.1:{port}/mcp", data=body, headers={"Content-Type": "application/json", "Accept": "application/json, text/event-stream", "Authorization": "Bearer " + token, "X-JITK-Database-Binding": binding, "MCP-Protocol-Version": "2025-06-18"})
    try:
        with urllib.request.urlopen(req, timeout=15) as response: obj = json.load(response)
    except urllib.error.HTTPError as exc:
        raise RuntimeError(f"native HTTP {exc.code}: {exc.read(500).decode(errors='replace')}") from None
    if obj.get("id") != i or "result" not in obj: raise RuntimeError(f"native RPC rejected {method}: {obj.get('error', {})}")
    return obj["result"]
def capabilities(attempts=30):
    last = None
    for _ in range(attempts):
        try: return call(1, "tools/call", {"name": "capabilities_ladybug", "arguments": {}})
        except Exception as exc:
            last = exc; time.sleep(1)
    raise RuntimeError(f"Native owner did not answer capabilities: {last}; inspect {cfg.get('StandardErrorPath')}")
# Reuse the same model configuration used by acceptance.
for key in ("JITK_LADYBUG_MODEL_PATH", "JITK_LADYBUG_MODEL_DIGEST", "HF_HUB_CACHE", "HF_HUB_OFFLINE"):
    if key in os.environ: env[key] = os.environ[key]
# -- end local model --
# Upgrade only this application. Never enumerate, copy, checkpoint or stop databases.
revision = pathlib.Path(str(binary) + ".git-revision")
skills = [d / n.name for d in (pathlib.Path.home() / x for x in (".agents/skills", ".claude/skills", ".gemini/config/skills")) if d.is_dir()
          for n in (sorted(pathlib.Path(staged).iterdir()) if os.path.isdir(staged) else [])]
previous = binary.read_bytes()
previous_revision = revision.read_bytes() if revision.exists() else None
def service_state():
    return subprocess.run(["launchctl", "print", service], capture_output=True, text=True)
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
loaded = service_state().returncode == 0
stopped = False
replaced = False
try:
    stopped = True
    stop_mcp()
    cfg["ProgramArguments"][1] = "shared-service"
    env["JITK_MCP_WORKSPACE"] = "1"
    replaced = True
    atomic(binary, new.read_bytes(), 0o755)
    atomic(plist, plistlib.dumps(cfg), 0o600)
    run("launchctl", "bootstrap", gui, str(plist))
    capabilities()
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
        run("launchctl", "bootstrap", gui, str(plist), check=False)
    raise
PY
printf "\nInstalled existing Q JITK native workspace at %s. Refresh the existing gateway tool catalog; no route or credential changed.\nNext (AGENTS.md): use the actual Q JITK MCP to retrieve and resolve original evidence from the intended database; this script does not.\n" "$REV"
