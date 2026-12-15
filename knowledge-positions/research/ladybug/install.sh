#!/usr/bin/env bash
set -euo pipefail
repo=https://github.com/l00p3rl00p/barely-passable-ai-stuff.git
# The stable entry point defaults to main; an explicit release ref uses the
# same installer and installation state. Fetch once and detach at that commit.
release_ref="${JITK_RELEASE_REF-refs/heads/main}"
if [ -z "$release_ref" ] || [[ "$release_ref" = [-+]* ]] || ! git check-ref-format --allow-onelevel "$release_ref"; then
  echo "Invalid JITK_RELEASE_REF; no installation changes made." >&2
  exit 1
fi
stage="$(mktemp -d)"
trap 'rm -rf "$stage"' EXIT
git init --quiet "$stage/release"
git -C "$stage/release" fetch --quiet --depth 1 --no-tags -- "$repo" "$release_ref"
revision="$(git -C "$stage/release" rev-parse --verify 'FETCH_HEAD^{commit}')"
if [[ "$release_ref" =~ ^[0-9a-f]{40}$ ]] && [ "$revision" != "$release_ref" ]; then
  echo "Fetched revision does not match the explicitly requested commit; no installation changes made." >&2
  exit 1
fi
git -C "$stage/release" checkout --quiet --detach "$revision"
if [ -n "${JITK_EXPECTED_RELEASE_REVISION:-}" ] && [ "$revision" != "$JITK_EXPECTED_RELEASE_REVISION" ]; then
  echo "Release revision does not match the explicitly expected revision; no installation changes made." >&2
  exit 1
fi
echo "Selected release: $revision ($release_ref)"
kp="$stage/release/knowledge-positions"
kit="$kp/research/ladybug"
# Menu and destructive confirmation precede any installation changes.
state="${JITK_HOME:-$HOME/jitk/jit-ladybug}"
action=keep
fresh_name=
choice="${JITK_DATABASE_ACTION:-}"
if [ -z "$choice" ]; then
  while true; do
    printf '%s\n' 'Ladybug JITK — Installation and Maintenance' \
      '1) Upgrade — preserve existing databases and configuration' \
      '2) Overwrite — empty the selected database' \
      '3) Refresh — rebuild the selected database from its sources' \
      '4) Complete Clean Build — permanently erase all Ladybug installation state' \
      '5) Exit'
    read -r -p 'Select [1-5]: ' choice </dev/tty || exit 1
    case "${choice:-1}" in
      1|2|3) break ;;
      4)
        printf '%s\n' 'WARNING: ALL Ladybug databases, configuration, defaults, source inventories, backups, tokens, logs, services, registrations, runtime, dependencies and installed skills will be deleted.' \
          'Nothing from the previous installation will be retained.' \
          'Original external sources and unrelated software will not be deleted.' \
          'Move any original documents inside the installation directory outside it before continuing.'
        while true; do
          read -r -p 'Are you absolutely sure? [y/N]: ' answer </dev/tty || exit 1
          case "$answer" in
            y|Y|yes|YES) break ;;
            n|N|no|NO|'') choice=; break ;;
            *) echo 'Enter y or n.' ;;
          esac
        done
        [ -n "$choice" ] || continue
        read -r -p 'Fresh database name [jitk-knowledge; enter - for software only]: ' fresh_name </dev/tty || exit 1
        fresh_name="${fresh_name:-jitk-knowledge}"
        if [ "$fresh_name" != - ] && [[ ! "$fresh_name" =~ ^[A-Za-z0-9_-]+$ ]]; then
          echo 'Invalid database name; returning to menu.'
          choice=
          continue
        fi
        break ;;
      5) exit 0 ;;
      *) echo 'Invalid selection.' ;;
    esac
  done
elif [ "$choice" = 4 ] || [ "$choice" = clean ]; then
  echo 'Complete Clean Build requires interactive selection and confirmation.' >&2
  exit 1
fi
case "${choice:-1}" in
  1|keep) action=keep ;;
  2|overwrite) action=overwrite ;;
  3|refresh) action=refresh ;;
  4) action=keep ;;
  *) echo 'Cancelled: invalid selection' >&2; exit 1 ;;
esac
if ! command -v uv >/dev/null 2>&1; then
  curl -LsSf https://astral.sh/uv/install.sh | sh
  export PATH="$HOME/.local/bin:$PATH"
fi

perform_install() {
# A fresh installation must include the public native adapter. Validate the
# canonical source before stopping any existing owner or clearing state.
explicit_extractor="${JITK_LADYBUG_EXTRACTOR:-}"
if [ "$choice" = 4 ] && [ -n "$explicit_extractor" ]; then
  echo 'Clean build uses the bundled native adapter; unset JITK_LADYBUG_EXTRACTOR or select Upgrade.' >&2
  exit 1
fi
if [ -n "${JITK_EXTRACTOR_CHECKOUT:-}" ]; then
  echo 'JITK_EXTRACTOR_CHECKOUT is retired; the extractor is now bundled in this public release.' >&2
  exit 1
fi
if [ -n "$explicit_extractor" ]; then
  if [ ! -f "$explicit_extractor" ] || [ ! -x "$explicit_extractor" ]; then
    echo "Explicit JITK_LADYBUG_EXTRACTOR is not an executable file." >&2
    exit 1
  fi
  explicit_extractor="$(cd "$(dirname "$explicit_extractor")" && pwd -P)/$(basename "$explicit_extractor")"
else
  # Verify canonical inputs even when an existing executable can be reused.
  # Clean installation stages outside state because state will be erased.
  if [ "$choice" = 4 ]; then
    build_dir="$stage/adapter-build"
  else
    mkdir -p "$state"
    state="$(cd "$state" && pwd)"
    build_dir="$state/adapter-build-cache"
  fi
  adapter_dir="$state/adapter/target/release"
  installed_adapter="$adapter_dir/jitk-ladybug-native-adapter"
  adapter_receipt="$adapter_dir/native-build.receipt"
  native_fingerprint="$(bash "$kit/native-adapter/build.sh" "$build_dir" --fingerprint)"
  native_sha() { shasum -a 256 "$1" | cut -d " " -f 1; }
  reuse_adapter=0
  adopted_adapter=0
  if [ "$choice" != 4 ] && [ -x "$installed_adapter" ] && [ -f "$adapter_receipt" ]; then
    if [ "$(cat "$adapter_receipt")" = "$(printf '%s %s' "$native_fingerprint" "$(native_sha "$installed_adapter")")" ]; then
      reuse_adapter=1
      echo 'Native adapter unchanged and checksum verified; skipping Rust compilation.'
    fi
  fi
  # Existing releases did not write a native build receipt. Adopt only on
  # explicit operator attestation of the installed revision, after checking
  # that every native source input and the old build recipe match.
  if [ "$reuse_adapter" = 0 ] && [ "$choice" != 4 ] && [ -x "$installed_adapter" ] && [ ! -e "$adapter_receipt" ] && [ -n "${JITK_ADOPT_NATIVE_REVISION:-}" ]; then
    prior="$JITK_ADOPT_NATIVE_REVISION"
    [[ "$prior" =~ ^[0-9a-f]{40}$ ]] || { echo 'Expected exact previous installed revision.' >&2; exit 1; }
    git -C "$stage/release" fetch --quiet --depth 1 --no-tags -- "$repo" "$prior"
    test "$(git -C "$stage/release" rev-parse FETCH_HEAD)" = "$prior"
    old_recipe="$(git -C "$stage/release" rev-parse "$prior:knowledge-positions/research/ladybug/native-adapter/build.sh")"
    if [ "$old_recipe" = cb79862a9a0c9acc9ae43167cc8eea1cb8b10284 ] && git -C "$stage/release" diff --quiet "$prior" "$revision" -- knowledge-positions/languages/rust/extractor knowledge-positions/languages/rust/serialization knowledge-positions/research/ladybug/native-adapter ':!knowledge-positions/research/ladybug/native-adapter/build.sh'; then
      reuse_adapter=1
      adopted_adapter=1
      echo "Reusing existing adapter from operator-attested revision $prior; native inputs match."
    else
      echo 'Previous native build inputs differ; compiling instead.'
    fi
  fi
  if [ "$reuse_adapter" = 0 ]; then
    # Binary-first. Never unexpectedly invoke a compiler on the operator host.
    platform="$(uname -s)-$(uname -m)"
    asset="jitk-native-$platform"
    asset_url="https://github.com/l00p3rl00p/barely-passable-ai-stuff/releases/download/native-$revision"
    mkdir -p "$build_dir/target/release"
    candidate="$stage/$asset"
    if curl -fsSL --retry 2 "$asset_url/$asset.receipt" -o "$candidate.receipt" &&
       curl -fsSL --retry 2 "$asset_url/$asset" -o "$candidate"; then
      if [ "$(cat "$candidate.receipt")" != "$(printf '%s %s' "$native_fingerprint" "$(native_sha "$candidate")")" ]; then
        echo 'Native release asset checksum or source fingerprint mismatch; installed software unchanged.' >&2
        exit 1
      fi
      chmod 755 "$candidate"
      mv -f "$candidate" "$build_dir/target/release/jitk-ladybug-native-adapter"
      echo 'Downloaded and verified precompiled native adapter; no Rust compilation.'
    elif [ "${JITK_ALLOW_SOURCE_BUILD:-0}" = 1 ]; then
      command -v cargo >/dev/null 2>&1 || { echo 'Cargo unavailable.' >&2; exit 1; }
      echo 'Explicitly authorized source build with retained Cargo artifacts.'
      bash "$kit/native-adapter/build.sh" "$build_dir"
    else
      echo "Verified native binary unavailable for $revision ($platform). Existing installation unchanged. No compilation attempted." >&2
      exit 1
    fi
  fi
  if [ "$(uname -s)" = Darwin ]; then
    test_adapter="$installed_adapter"
    if [ "$reuse_adapter" = 0 ]; then test_adapter="$build_dir/target/release/jitk-ladybug-native-adapter"; fi
    uv run --no-project --python 3.12 python "$kit/tests/document_parser_smoke.py" "$test_adapter"
  fi
fi
if [ "$choice" = 4 ]; then
  uv run --no-project --python 3.12 python "$kit/clean_install.py" "$state"
  unset JITK_DB JITK_SHARED_PORT
  if [ "$fresh_name" != - ]; then
    export JITK_DB="$fresh_name"
  fi
fi
mkdir -p "$state"
state="$(cd "$state" && pwd)"
export JITK_HOME="$state"
# Initial ordinary installation creates only the default domain, never an
# implicitly selected missing domain or a replacement for existing knowledge.
initial_domain=0
if [ "$choice" != 4 ] && [ "$action" = keep ] && [ -z "${JITK_DB:-}" ] && [ ! -e "$state/default-database" ]; then
  existing_db="$(find "$state" -name '*.lbdb' -print -quit)"
  if [ -z "$existing_db" ]; then
    fresh_name=jitk-knowledge
    initial_domain=1
  fi
fi
JITK_DB="$(uv run --no-project --python 3.12 python "$kit/database_selection.py" "$state")"
export JITK_DB
selected=0
if [ -f "$JITK_DB" ]; then
  selected=1
else
  if { [ "$choice" = 4 ] && [ "$fresh_name" != - ]; } || [ "$initial_domain" = 1 ]; then
    echo "Creating fresh database: $JITK_DB"
  else
    echo "Selected database missing: $JITK_DB. Installing software only; no database or registration created."
  fi
fi
managed=0
port="${JITK_SHARED_PORT:-}"
service_python=(uv run --no-project --python 3.12 python "$kit/managed_service.py")
if [ "$selected" = 0 ]; then
  :
elif "${service_python[@]}" available "$state" "$JITK_DB"; then
  managed=1
  port="${port:-$("${service_python[@]}" port "$state" "$JITK_DB")}"
elif [ "$(uname -s)" = Darwin ]; then
  echo "No usable launchd GUI domain; run installer in your normal login session." >&2
  exit 1
else
  echo "No active systemd user manager; using existing standalone stdio mode." >&2
fi
echo "Selected database: $JITK_DB"
previous_bin="$(uv tool dir --bin)/jitk-ladybug"
export UV_TOOL_DIR="$state/tools" UV_TOOL_BIN_DIR="$state/bin"
bin="$state/bin/jitk-ladybug"
inventory=
others="$kit/other-services.json"
if [ "$selected" = 0 ] && [ "$action" != keep ]; then
  echo 'Selected database is missing; overwrite or refresh cannot proceed.' >&2
  exit 1
fi
# Prepare and verify the pinned model before stopping an existing owner.
# This conditional also preserves explicit installation of an older release.
semantic_expected_space=
if [ -f "$kit/model_artifact.py" ]; then
  JITK_LADYBUG_MODEL_PATH="$(uv run --no-project --python 3.12 python "$kit/model_artifact.py" "$state")"
  JITK_LADYBUG_MODEL_DIGEST="$(uv run --no-project --python 3.12 python -c 'import sys; sys.path.insert(0,sys.argv[1]); from model_artifact import MODEL_DIGEST; print(MODEL_DIGEST)' "$kit")"
  export JITK_LADYBUG_MODEL_PATH JITK_LADYBUG_MODEL_DIGEST
  echo "Static semantic model verified: $JITK_LADYBUG_MODEL_DIGEST"
fi
if "${service_python[@]}" available "$state" "$JITK_DB"; then
  "${service_python[@]}" stop-others "$state" "$JITK_DB" "$others"
fi
if [ "$managed" = 1 ]; then
  "${service_python[@]}" stop "$state" "$JITK_DB"
fi
# Publish the verified executable only after relevant managed owners stopped.
if [ -z "$explicit_extractor" ]; then
  adapter_dir="$state/adapter/target/release"
  if [ "$reuse_adapter" = 0 ]; then
    mkdir -p "$adapter_dir"
    cp "$build_dir/target/release/jitk-ladybug-native-adapter" "$adapter_dir/.jitk-ladybug-native-adapter.new"
    chmod 755 "$adapter_dir/.jitk-ladybug-native-adapter.new"
    mv -f "$adapter_dir/.jitk-ladybug-native-adapter.new" "$adapter_dir/jitk-ladybug-native-adapter"
  fi
  if [ "$reuse_adapter" = 0 ] || [ "$adopted_adapter" = 1 ]; then
    printf '%s %s\n' "$native_fingerprint" "$(native_sha "$adapter_dir/jitk-ladybug-native-adapter")" > "$adapter_dir/.native-build.receipt.new"
    mv -f "$adapter_dir/.native-build.receipt.new" "$adapter_dir/native-build.receipt"
  fi
fi
uv tool install --force --python 3.12 --from "$kit" jitk-ladybug
# Same installed interpreter and Model2Vec package; no separate environment.
if ! "$UV_TOOL_DIR/jitk-ladybug/bin/python" "$kit/semble_retrieval.py" provision "$state"; then
  echo "Semble model provisioning failed; existing retrieval remains available. Retry ordinary upgrade to enable Semble." >&2
fi
"$UV_TOOL_DIR/jitk-ladybug/bin/python" - "$kit/implementation.json" <<'PY_VERSION'
from importlib.metadata import version
import json, pathlib, sys
from jitk_ladybug_runtime.entrypoint import VERSION
expected = json.loads(pathlib.Path(sys.argv[1]).read_text())["implementation_version"]
if VERSION != expected or version("jitk-ladybug") != expected:
    raise SystemExit("Installed package identity does not match the selected release")
print("Installed Ladybug JITK version:", VERSION)
PY_VERSION
if [ -f "$kit/model_artifact.py" ]; then
  semantic_expected_space="$("$UV_TOOL_DIR/jitk-ladybug/bin/python" - <<'PY_MODEL'
import sys
from pathlib import Path
import jitk_ladybug_runtime
sys.path.insert(0, str(Path(jitk_ladybug_runtime.__file__).parent))
from model_artifact import model_space
MODEL_SPACE=model_space()
from proximity_candidates import configured_model
model=configured_model()
if model is None or model.space != MODEL_SPACE:
    raise SystemExit("Installed static semantic model unavailable or incompatible")
probe=model.encode(["network switch address"])[0]
if probe["status"] != "known" or probe["dimensions"] != 256 or probe["space"] != MODEL_SPACE:
    raise SystemExit("Installed static semantic encoder probe failed")
print(MODEL_SPACE)
PY_MODEL
)"
fi
# A fresh shell may already have the path even if this invoking shell predates it.
if ! "${SHELL:-/bin/bash}" -lc 'case ":$PATH:" in *":$UV_TOOL_BIN_DIR:"*) exit 0;; *) exit 1;; esac'; then
  uv tool update-shell
fi
export PATH="$UV_TOOL_BIN_DIR:$PATH"
# PDFium is a native runtime dependency, not another parser.
JITK_PDFIUM_LIB="$(bash "$kit/native-adapter/install-pdfium.sh" "$state" "$UV_TOOL_DIR/jitk-ladybug/bin/python")"
export JITK_PDFIUM_LIB
echo "PDFium 8125: $JITK_PDFIUM_LIB"
if [ -n "$explicit_extractor" ]; then
  extractor="$explicit_extractor"
else
  extractor="$state/adapter/target/release/jitk-ladybug-native-adapter"
  echo "Native extractor ready: $extractor"
fi
test -x "$extractor"
export JITK_LADYBUG_EXTRACTOR="$extractor"
if [ "$action" != keep ]; then
  inventory="$("$UV_TOOL_DIR/jitk-ladybug/bin/python" "$kit/source_inventory.py" export "$bin" "$state")"
  "$UV_TOOL_DIR/jitk-ladybug/bin/python" "$kit/source_inventory.py" "$action" "$state" "$inventory"
fi
if { [ "$choice" = 4 ] && [ "$fresh_name" != - ]; } || [ "$initial_domain" = 1 ]; then
  "$bin" create-database "$fresh_name"
  "$bin" set-default "$fresh_name"
  selected=1
  if "${service_python[@]}" available "$state" "$JITK_DB"; then
    managed=1
    port="$("${service_python[@]}" port "$state" "$JITK_DB")"
  elif [ "$(uname -s)" = Darwin ]; then
    echo 'No usable launchd GUI domain.' >&2
    exit 1
  fi
fi
# Verify the installed native database and actual stdio MCP before registering.
if [ "$selected" = 1 ]; then
"$(uv tool dir)/jitk-ladybug/bin/python" - "$bin" "$semantic_expected_space" <<'PY'
import asyncio, os, sys
from mcp import ClientSession, StdioServerParameters
from mcp.client.stdio import stdio_client
async def probe():
    async with stdio_client(StdioServerParameters(command=sys.argv[1], args=[], env=dict(os.environ))) as (r,w):
        async with ClientSession(r,w) as session:
            await session.initialize()
            tools = await session.list_tools()
            result = await session.call_tool("capabilities_ladybug", {})
            if result.is_error or not result.structured_content:
                raise RuntimeError("MCP capabilities failed")
            from importlib.metadata import version
            actual = result.structured_content["data"]["identity"]["implementation_version"]
            if actual != version("jitk-ladybug"):
                raise RuntimeError("Native MCP version does not match the installed package")
            if sys.argv[2]:
                profiles = result.structured_content["data"]["profiles"]
                if not any(p.get("method")=="semantic_vector" and p.get("space")==sys.argv[2] and p.get("dimensions")==256 and p.get("available") is True for p in profiles):
                    raise RuntimeError("Native MCP does not advertise the verified semantic profile")
            print("Ladybug MCP", actual, "—", len(tools.tools), "tools")
asyncio.run(probe())
PY
fi
packaged_skills="$("$UV_TOOL_DIR/jitk-ladybug/bin/python" -c 'from pathlib import Path; import jitk_ladybug_runtime as m; print(Path(m.__file__).parent / "skills")')"
for dir in "$HOME/.agents/skills" "$HOME/.claude/skills" "$HOME/.gemini/config/skills"; do
  mkdir -p "$dir"
  for source in "$packaged_skills/jitk" "$packaged_skills/jitk-ladybug"; do
    destination="$dir/$(basename "$source")"
    mkdir -p "$destination"
    cp -R "$source/." "$destination/"
    cmp "$source/SKILL.md" "$destination/SKILL.md"
    echo "Installed skill: $destination"
  done
done
restart_failed=0
selected_ready=1
if [ "$managed" = 1 ]; then
  "$UV_TOOL_DIR/jitk-ladybug/bin/python" "$kit/managed_service.py" start "$state" "$JITK_DB" "$port" || { restart_failed=1; selected_ready=0; }
fi
if [ -f "$others" ]; then
  # Other owners keep their existing workspace and source-access policy.
  "$UV_TOOL_DIR/jitk-ladybug/bin/python" "$kit/managed_service.py" start-others "$state" "$JITK_DB" "$others" || restart_failed=1
fi
if [ "$selected" = 1 ] && [ "$selected_ready" = 1 ]; then
for client in codex claude antigravity; do
  if [ "$client" = antigravity ]; then
    [ -d "$HOME/.gemini" ] || continue
  else
    command -v "$client" >/dev/null 2>&1 || continue
  fi
  "$UV_TOOL_DIR/jitk-ladybug/bin/python" "$kit/database_management.py" install-register "$JITK_DB" "$client" "$([ "$managed" = 1 ] && echo "$port" || echo stdio)" || restart_failed=1
done
fi
if [ "$managed" = 1 ] && [ "$selected_ready" = 1 ]; then
  "$UV_TOOL_DIR/jitk-ladybug/bin/python" "$kit/install_probe.py" "$bin" "$port" "$semantic_expected_space" || restart_failed=1
fi
# Let native owners settle, then use the same authenticated service-status
# check for every configured domain, including ones inactive before upgrade.
# Always perform this check even if another owner or the retrieval probe failed.
if [ "$managed" = 1 ] || [ -f "$others" ]; then
  sleep 5
  echo 'Final managed Ladybug service readiness:'
  "$UV_TOOL_DIR/jitk-ladybug/bin/python" "$kit/managed_service.py" verify-all "$state" "$JITK_DB" || restart_failed=1
fi
if [ "$restart_failed" != 0 ]; then
  echo 'Runtime installed, but owner recovery/registration/retrieval verification failed. See per-owner status above.' >&2
  exit 1
fi

echo "Installed: $bin"
if [ "$selected" = 0 ]; then
  echo 'Software installed only; no database, service, or MCP retrieval verified.'
  echo 'Create a named database explicitly: jitk-ladybug create-database NAME'
  echo 'Then select it: jitk-ladybug set-default NAME'
  echo 'Rerun this installer and select Upgrade to start and register the existing database.'
else
  echo "Database: $JITK_DB"
fi

}
export -f perform_install
export state kit revision repo choice action fresh_name stage
uv run --no-project --python 3.12 python "$kit/install_lock.py" "$state" bash -euo pipefail -c perform_install
