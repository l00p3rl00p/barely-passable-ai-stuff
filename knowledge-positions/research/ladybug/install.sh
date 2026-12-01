#!/usr/bin/env bash
set -euo pipefail
repo=https://github.com/l00p3rl00p/barely-passable-ai-stuff.git
# Resolve main once so the package and skills are from the same release.
stage="$(mktemp -d)"
trap 'rm -rf "$stage"' EXIT
git clone --quiet --depth 1 --branch main "$repo" "$stage/release"
revision="$(git -C "$stage/release" rev-parse HEAD)"
if [ -n "${JITK_EXPECTED_RELEASE_REVISION:-}" ] && [ "$revision" != "$JITK_EXPECTED_RELEASE_REVISION" ]; then
  echo "Release revision does not match the explicitly expected revision; no installation changes made." >&2
  exit 1
fi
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
# Honor an explicit binary first, then an explicitly requested shared checkout.
# Reject a malformed explicit request before stopping or removing any owner.
explicit_extractor="${JITK_LADYBUG_EXTRACTOR:-}"
upstream="${JITK_EXTRACTOR_CHECKOUT:-}"
if [ -n "$explicit_extractor" ]; then
  if [ ! -f "$explicit_extractor" ] || [ ! -x "$explicit_extractor" ]; then
    echo "Explicit JITK_LADYBUG_EXTRACTOR is not an executable file." >&2
    exit 1
  fi
  explicit_extractor="$(cd "$(dirname "$explicit_extractor")" && pwd -P)/$(basename "$explicit_extractor")"
elif [ -n "$upstream" ]; then
  if [ ! -d "$upstream/extractor-review" ] || ! command -v cargo >/dev/null 2>&1; then
    echo 'Explicit JITK_EXTRACTOR_CHECKOUT requires the shared extractor checkout and cargo.' >&2
    exit 1
  fi
  upstream="$(cd "$upstream" && pwd -P)"
  bash "$kit/native-adapter/build.sh" "$upstream" "$state/adapter" --verify-only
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
JITK_DB="$(uv run --no-project --python 3.12 python "$kit/database_selection.py" "$state")"
export JITK_DB
selected=0
if [ -f "$JITK_DB" ]; then
  selected=1
else
  if [ "$choice" = 4 ] && [ "$fresh_name" != - ]; then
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
if "${service_python[@]}" available "$state" "$JITK_DB"; then
  "${service_python[@]}" stop-others "$state" "$JITK_DB" "$others"
fi
if [ "$managed" = 1 ]; then
  "${service_python[@]}" stop "$state" "$JITK_DB"
fi
uv tool install --force --python 3.12 --from "$kit" jitk-ladybug
# A fresh shell may already have the path even if this invoking shell predates it.
if ! "${SHELL:-/bin/bash}" -lc 'case ":$PATH:" in *":$UV_TOOL_BIN_DIR:"*) exit 0;; *) exit 1;; esac'; then
  uv tool update-shell
fi
export PATH="$UV_TOOL_BIN_DIR:$PATH"
# PDFium is a native runtime dependency, not another parser.
JITK_PDFIUM_LIB="$(bash "$kit/native-adapter/install-pdfium.sh" "$state" "$UV_TOOL_DIR/jitk-ladybug/bin/python")"
export JITK_PDFIUM_LIB
echo "PDFium 8125: $JITK_PDFIUM_LIB"
# A deliberately requested verified checkout rebuilds the adapter even when
# an older binary is present. Otherwise preserve existing executable discovery.
extractor="$explicit_extractor"
if [ -z "$extractor" ] && [ -n "$upstream" ]; then
  bash "$kit/native-adapter/build.sh" "$upstream" "$state/adapter"
  extractor="$state/adapter/target/release/jitk-ladybug-native-adapter"
elif [ -z "$extractor" ]; then
  extractor="$(command -v jitk-ladybug-native-adapter || true)"
  if [ -z "$extractor" ] && [ -x "$state/adapter/target/release/jitk-ladybug-native-adapter" ]; then
    extractor="$state/adapter/target/release/jitk-ladybug-native-adapter"
  fi
fi
if [ -n "$extractor" ]; then
  test -x "$extractor"
  export JITK_LADYBUG_EXTRACTOR="$extractor"
fi
if [ "$action" != keep ]; then
  inventory="$("$UV_TOOL_DIR/jitk-ladybug/bin/python" "$kit/source_inventory.py" export "$bin" "$state")"
  "$UV_TOOL_DIR/jitk-ladybug/bin/python" "$kit/source_inventory.py" "$action" "$state" "$inventory"
fi
if [ "$choice" = 4 ] && [ "$fresh_name" != - ]; then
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
"$(uv tool dir)/jitk-ladybug/bin/python" - "$bin" <<'PY'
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
            print("Ladybug MCP", result.structured_content["data"]["identity"]["implementation_version"], "—", len(tools.tools), "tools")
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
if [ "$managed" = 1 ]; then
  "$UV_TOOL_DIR/jitk-ladybug/bin/python" "$kit/managed_service.py" start "$state" "$JITK_DB" "$port"

fi
if [ -f "$others" ]; then
  # Other owners keep their existing workspace and source-access policy.
  "$UV_TOOL_DIR/jitk-ladybug/bin/python" "$kit/managed_service.py" start-others "$state" "$JITK_DB" "$others"
fi
if [ "$selected" = 1 ]; then
for client in codex claude antigravity; do
  if [ "$client" = antigravity ]; then
    [ -d "$HOME/.gemini" ] || continue
  else
    command -v "$client" >/dev/null 2>&1 || continue
  fi
  "$UV_TOOL_DIR/jitk-ladybug/bin/python" "$kit/database_management.py" install-register "$JITK_DB" "$client" "$([ "$managed" = 1 ] && echo "$port" || echo stdio)"
done
fi
if [ "$managed" = 1 ]; then
  "$UV_TOOL_DIR/jitk-ladybug/bin/python" - "$bin" "$port" <<'PY_MCP'
import asyncio, os, sys
from mcp import ClientSession, StdioServerParameters
from mcp.client.stdio import stdio_client
async def probe():
    async with stdio_client(StdioServerParameters(command=sys.argv[1], args=['shared-proxy', sys.argv[2]], env=dict(os.environ))) as (r,w):
        async with ClientSession(r,w) as session:
            await session.initialize()
            projects = await session.call_tool('list_projects_ladybug', {})
            project = projects.structured_content['data']['projects'][0]['project']
            result = await session.call_tool('search_ladybug', {'scope': {'project': project}, 'query': 'installation verification', 'method': 'ranked'})
            if result.is_error or result.structured_content['outcome'] != 'completed':
                raise RuntimeError('Shared MCP retrieval failed')
            print('Shared MCP retrieval verified (search execution, not populated-corpus acceptance)')
asyncio.run(probe())
PY_MCP
fi

echo "Installed: $bin"
if [ "$selected" = 0 ]; then
  echo 'Software installed only; no database, service, or MCP retrieval verified.'
  echo 'Create a named database explicitly: jitk-ladybug create-database NAME'
  echo 'Then select it: jitk-ladybug set-default NAME'
  echo 'Rerun this installer and select Upgrade to start and register the existing database.'
else
  echo "Database: $JITK_DB"
  if [ -z "$extractor" ]; then
    echo "MCP connection verified; source admission requires the existing universal extractor (JITK_LADYBUG_EXTRACTOR)." >&2
  fi
fi

}
export -f perform_install
export state kit revision repo choice action fresh_name
uv run --no-project --python 3.12 python "$kit/install_lock.py" "$state" bash -euo pipefail -c perform_install
