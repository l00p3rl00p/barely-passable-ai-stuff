#!/usr/bin/env bash
# Update the existing Q JITK Rust LaunchAgent in place from the CI-built artifact of the exact
# branch revision. No local build, Python reinstall, route change or credential rotation.
# Usage: upgrade-q-jitk-workspace.sh <repo-clone> [branch]   (branch defaults to the clone's)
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
REV="$(git -C "$REPO" rev-parse "origin/$BRANCH")"
REPOSITORY="$(git -C "$REPO" remote get-url origin | sed -E 's#^.*[:/]([^/:]+/[^/]+)$#\1#; s#\.git$##')"
[[ -f "$PLIST" ]]
command -v gh >/dev/null
gh auth status --hostname github.com >/dev/null 2>&1 || { echo "Existing GitHub CLI authorization required: gh auth login" >&2; exit 1; }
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
RUN="$(gh run list --repo "$REPOSITORY" --workflow "$WORKFLOW" --branch "$BRANCH" --commit "$REV" --status success --event workflow_dispatch --limit "$RUN_SCAN_LIMIT" --json databaseId --jq '.[].databaseId' | while read -r id; do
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
# Skills: refresh the existing copies wherever agents already look for them.
for dir in "$HOME/.agents/skills" "$HOME/.claude/skills" "$HOME/.gemini/config/skills"; do
  [[ -d "$dir" ]] || continue
  for name in jitk jitk-ladybug; do
    path="$(git -C "$REPO" ls-tree -r --name-only "$REV" | grep -E "(^|/)skills/$name/SKILL\.md$" | head -1)"
    [[ -n "$path" ]] || continue
    mkdir -p "$dir/$name" "$STAGE/skills"
    git -C "$REPO" archive "$REV" "$(dirname "$path")" | tar -x -C "$STAGE/skills"
    cp -R "$STAGE/skills/$(dirname "$path")/." "$dir/$name/"
    echo "Refreshed skill: $dir/$name"
  done
done
python3 - "$PLIST" <<'PY'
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
RUN="$(gh run list --repo "$REPOSITORY" --workflow "$WORKFLOW" --branch "$BRANCH" --commit "$REV" --status success --event workflow_dispatch --limit "$RUN_SCAN_LIMIT" --json databaseId --jq '.[].databaseId' | while read -r id; do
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
# Skills: refresh the existing packaged copies wherever agents already look for them.
for dir in "$HOME/.agents/skills" "$HOME/.claude/skills" "$HOME/.gemini/config/skills"; do
  [[ -d "$dir" ]] || continue
  for source in "$REPO"/knowledge-positions/research/ladybug/skills/jitk "$REPO"/knowledge-positions/research/ladybug/skills/jitk-ladybug; do
    destination="$dir/$(basename "$source")"
    git -C "$REPO" cat-file -e "$REV:knowledge-positions/research/ladybug/skills/$(basename "$source")/SKILL.md"
    mkdir -p "$destination"
    git -C "$REPO" archive "$REV" "knowledge-positions/research/ladybug/skills/$(basename "$source")" | tar -x -C "$STAGE"
    cp -R "$STAGE/knowledge-positions/research/ladybug/skills/$(basename "$source")/." "$destination/"
    echo "Refreshed skill: $destination"
  done
done
python3 - "$PLIST" "$BIN" "$NEW" "$GUI" "$LABEL" "$REV" "$PORT" "$BINDING" <<'PY'
import json, os, pathlib, plistlib, shutil, subprocess, sys, tempfile, time, urllib.request, urllib.error
plist, binary, new = map(pathlib.Path, sys.argv[1:4]); gui, label, rev, port, binding = sys.argv[4:]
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
with tempfile.TemporaryDirectory(dir=binary.parent) as tmp:
    backup = pathlib.Path(tmp) / "previous"; shutil.copy2(binary, backup)
    run("launchctl", "bootout", service, check=False)
    try:
        for _ in range(30):
            if subprocess.run(["lsof", "-nP", f"-iTCP:{port}", "-sTCP:LISTEN"], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL).returncode != 0: break
            time.sleep(1)
        else: raise RuntimeError("Existing listener did not release port")
        cfg["ProgramArguments"][1] = "shared-service"; env["JITK_MCP_WORKSPACE"] = "1"
        atomic(binary, new.read_bytes(), 0o755); atomic(plist, plistlib.dumps(cfg), 0o600)
        run("launchctl", "bootstrap", gui, str(plist))
        capabilities()  # liveness only: the new owner answers; otherwise roll back
        print("Installed and answering.")
    except BaseException:
        run("launchctl", "bootout", service, check=False)
        atomic(binary, backup.read_bytes(), 0o755); atomic(plist, original, 0o600)
        run("launchctl", "bootstrap", gui, str(plist))
        try:
            capabilities()
            print("Previous LaunchAgent and binary restored and answering.", file=sys.stderr)
        except Exception as exc:
            print(f"ROLLBACK NOT CONFIRMED: previous owner restored but not answering: {exc}", file=sys.stderr)
        raise
    atomic(pathlib.Path(str(binary) + ".git-revision"), (rev + "\n").encode(), 0o600)
PY
printf "\nInstalled existing Q JITK native workspace at %s. Refresh the existing gateway tool catalog; no route or credential changed.\nNext (AGENTS.md): use the actual Q JITK MCP to retrieve and resolve original evidence from the intended database; this script does not.\n" "$REV"
