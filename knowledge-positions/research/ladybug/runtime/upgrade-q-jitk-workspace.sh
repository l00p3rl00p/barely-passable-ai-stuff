#!/usr/bin/env bash
# Update the existing Q JITK Rust LaunchAgent in place from the CI-built artifact of the exact
# branch revision. No local build, Python reinstall, route change or credential rotation.
# Usage: upgrade-q-jitk-workspace.sh <repo-clone> [branch] [commit]
# The branch defaults to the clone's, the commit to the branch's latest. Name the accepted commit when
# later ones (documents, for example) have been pushed on top of it.
# Before anything is replaced it copies the databases, program, settings and skills to a dated folder beside the
# program, and prints the one command that puts them back. If the new program does not answer, it runs that itself.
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
import fcntl, json, os, pathlib, plistlib, shlex, shutil, subprocess, sys, tempfile, time, urllib.request, urllib.error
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
# -- end local model --
# -- backup --
# One dated folder beside the program: the databases this service serves, the program, the service's settings and
# the skills, with a restore.sh that puts all of it back. This script never deletes the folder.
def served():
    """The databases named by the service's own settings: JITK_DB, and those managed under its JITK_HOME."""
    home = pathlib.Path(env.get("JITK_HOME") or pathlib.Path(env.get("HOME") or pathlib.Path.home()) / "jitk/jit-ladybug")
    managed = [d / f"{d.name}.lbdb" for d in sorted((home / "databases").glob("*"))]
    return list(dict.fromkeys(p.resolve() for p in [pathlib.Path(env["JITK_DB"]), *managed] if p.is_file()))
def parts(db): return [db, *sorted(x for x in db.parent.iterdir() if x.name.startswith(db.name + ".") and x.is_file())]  # with .wal, .lock and the like
def size(p): return sum(x.stat().st_size for x in p.rglob("*") if x.is_file()) if p.is_dir() else p.stat().st_size
databases = served(); revision = pathlib.Path(str(binary) + ".git-revision")
skills = [d / n.name for d in (pathlib.Path.home() / x for x in (".agents/skills", ".claude/skills", ".gemini/config/skills")) if d.is_dir()
          for n in (sorted(pathlib.Path(staged).iterdir()) if os.path.isdir(staged) else [])]
single = [binary, plist, revision, *skills]
def room():
    need = sum(size(x) for x in single if x.exists()) + size(new) + 200_000_000
    free = shutil.disk_usage(binary.parent).free
    if free < need: raise SystemExit(f"Not enough free disk space for the backup: {need / 1e9:.1f} GB needed at {binary.parent}, {free / 1e9:.1f} GB free; existing installation unchanged.")
def locked(db):
    """The lock every JITK process takes on a database: held while it is copied, so no other one is writing."""
    f = open(f"{db}.lock", "a")
    for _ in range(30):
        try: fcntl.flock(f, fcntl.LOCK_EX | fcntl.LOCK_NB); return f
        except OSError: time.sleep(1)
    raise RuntimeError(f"Another program has {db} open; close it (an agent's own JITK, for example) and run this again")
def back_up(folder):
    q = lambda x: shlex.quote(str(x)); put = []
    for i, db in enumerate([]):
        keep = folder / "databases" / f"{i}-{db.stem}"; keep.mkdir(parents=True)
        with locked(db):
            for x in parts(db): shutil.copy2(x, keep)
        for x in keep.iterdir():
            if x.stat().st_size != (db.parent / x.name).stat().st_size: raise RuntimeError(f"The copy of {db.parent / x.name} is not complete")
        put.append(f'rm -f {q(db)} {q(db)}.*; cp -p "$here"/{q(keep.relative_to(folder))}/* {q(db.parent)}/')
    for i, x in enumerate(single):
        put.append(f"rm -rf {q(x)}")
        if x.exists():
            keep = folder / "program-settings-skills" / f"{i}-{x.name}"; keep.parent.mkdir(exist_ok=True)
            shutil.copytree(x, keep) if x.is_dir() else shutil.copy2(x, keep)
            put.append(f'cp -pR "$here"/{q(keep.relative_to(folder))} {q(x)}')
    lines = "\n".join(put)
    (folder / "restore.sh").write_text(f"""#!/usr/bin/env bash
# Puts JITK back as it was when this folder was made: program, service settings, skills and databases.
# Databases are preserved in place. This folder stays, so it can be run again.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
launchctl bootout {q(service)} >/dev/null 2>&1 || true
n=0; while lsof -nP -iTCP:{port} -sTCP:LISTEN >/dev/null 2>&1; do n=$((n+1)); [ $n -lt 30 ] || {{ echo "JITK does not stop; nothing was put back." >&2; exit 1; }}; sleep 1; done
{lines}
n=0; until launchctl bootstrap {q(gui)} {q(plist)}; do n=$((n+1)); [ $n -lt 10 ] || {{ echo "Everything is put back, but the service did not start." >&2; exit 1; }}; sleep 1; done
echo "JITK is put back as it was: program, service settings and skills; databases preserved."
""")
# -- end backup --
# Check for independent database owners before stopping the managed service.
def owners(db):
    p = subprocess.run(["lsof", "-t", str(db), str(db)+".lock", str(db)+".wal"], capture_output=True, text=True)
    return {int(x) for x in p.stdout.split() if x.isdigit()}
p = subprocess.run(["launchctl", "print", service], capture_output=True, text=True)
import re
m = re.search(r"^\s*pid = (\d+)", p.stdout, re.M)
managed_pid = int(m.group(1)) if m else None
foreign = set().union(*(owners(db) for db in databases)) - {managed_pid}
# Only stop identified JITK owners; never terminate an unrelated database application.
for pid in sorted(foreign):
    command = subprocess.check_output(["ps", "-p", str(pid), "-o", "comm="], text=True).strip()
    if pathlib.Path(command).name not in ("jitk-ladybug", "jitk-rust-read"):
        raise SystemExit(f"Unrecognized database owner {pid}: {command}; no service changed.")
if "checkpoint DATABASE" not in subprocess.check_output([str(new), "--help"], text=True):
    raise SystemExit("Candidate lacks native checkpoint capability; existing service unchanged.")
room()
backup = binary.parent / f"jitk-backup-{time.strftime('%Y-%m-%d-%H%M%S')}"
try:
    # Stop legacy direct owners gracefully, then the registered HTTP owner.
    import signal
    for pid in sorted(foreign):
        try: os.kill(pid, signal.SIGTERM)
        except ProcessLookupError: pass
    if managed_pid is not None:
        run("launchctl", "bootout", service)
    elif p.returncode == 0:
        run("launchctl", "bootout", service)
    for _ in range(60):
        if not set().union(*(owners(db) for db in databases)): break
        time.sleep(1)
    else: raise RuntimeError("Database owners did not close; no binary replaced")
    for _ in range(30):
        if subprocess.run(["lsof", "-nP", f"-iTCP:{port}", "-sTCP:LISTEN"], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL).returncode != 0: break
        time.sleep(1)
    else: raise RuntimeError("Existing listener did not release port")
    for db in databases:
        subprocess.run([str(new), "checkpoint", str(db)], check=True, env={**os.environ, **env})
    backup.mkdir(mode=0o700); back_up(backup)
    print(f"Rollback package made: {backup} (program, service settings, skills; databases preserved in place).")
    cfg["ProgramArguments"][1] = "shared-service"; env["JITK_MCP_WORKSPACE"] = "1"
    for x in skills: shutil.copytree(pathlib.Path(staged) / x.name, x, dirs_exist_ok=True)
    atomic(binary, new.read_bytes(), 0o755); atomic(plist, plistlib.dumps(cfg), 0o600)
    run("launchctl", "bootstrap", gui, str(plist))
    capabilities()  # liveness only: the new owner answers; otherwise roll back
    atomic(revision, (rev + "\n").encode(), 0o600)
    print(f"Installed and answering. To put everything back as it was before this update:\n  bash {shlex.quote(str(backup / 'restore.sh'))}")
except BaseException:
    if (backup / "restore.sh").is_file(): subprocess.run(["bash", str(backup / "restore.sh")], stdout=sys.stderr)
    else:  # nothing was replaced yet
        print(f"The backup was not completed; nothing was changed.{f' {backup} is incomplete.' if backup.exists() else ''}", file=sys.stderr)
        run("launchctl", "bootstrap", gui, str(plist), check=False)
    try:
        capabilities()
        print("Previous installation restored and answering.", file=sys.stderr)
    except Exception as exc:
        print(f"ROLLBACK NOT CONFIRMED: previous owner restored but not answering: {exc}", file=sys.stderr)
    raise
PY
printf "\nInstalled existing Q JITK native workspace at %s. Refresh the existing gateway tool catalog; no route or credential changed.\nNext (AGENTS.md): use the actual Q JITK MCP to retrieve and resolve original evidence from the intended database; this script does not.\n" "$REV"
