#!/usr/bin/env bash
set -euo pipefail
repo=https://github.com/l00p3rl00p/barely-passable-ai-stuff.git
if ! command -v uv >/dev/null 2>&1; then
  curl -LsSf https://astral.sh/uv/install.sh | sh
  export PATH="$HOME/.local/bin:$PATH"
fi
# Resolve main once so the package and skills are from the same release.
stage="$(mktemp -d)"
trap 'rm -rf "$stage"' EXIT
git clone --quiet --depth 1 --branch main "$repo" "$stage/release"
revision="$(git -C "$stage/release" rev-parse HEAD)"
kp="$stage/release/knowledge-positions"
kit="$kp/research/ladybug"
# One installation directory; uv owns its isolated package environment.
state="${JITK_HOME:-$HOME/jitk/jit-ladybug}"
mkdir -p "$state"
state="$(cd "$state" && pwd)"
export JITK_HOME="$state"
JITK_DB="$(uv run --no-project --python 3.12 python "$kit/database_selection.py" "$state")"
export JITK_DB
if [ ! -f "$JITK_DB" ] && { [ -e "$state/default-database" ] || [ -x "$state/bin/jitk-ladybug" ]; }; then
  echo "Selected database is missing: $JITK_DB. Select an existing JITK_DB or create one explicitly; no database created." >&2
  exit 1
fi
managed=0
port="${JITK_SHARED_PORT:-}"
service_python=(uv run --no-project --python 3.12 python "$kit/managed_service.py")
if "${service_python[@]}" available "$state" "$JITK_DB"; then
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
action=keep
inventory=
if [ -e "$JITK_DB" ]; then
  echo "Existing Ladybug database: $JITK_DB"
  echo "1) Upgrade — keep current database"
  echo "2) Overwrite — create an empty database"
  echo "3) Refresh — recreate and re-ingest registered sources"
  choice="${JITK_DATABASE_ACTION:-}"
  if [ -z "$choice" ]; then
    read -r -p "Choose [1/2/3, default 1]: " choice </dev/tty
  fi
  case "${choice:-1}" in
    1|keep) action=keep ;;
    2|overwrite) action=overwrite ;;
    3|refresh) action=refresh ;;
    *) echo "Cancelled: invalid selection" >&2; exit 1 ;;
  esac

fi
if [ "$managed" = 1 ]; then
  "${service_python[@]}" stop "$state" "$JITK_DB"
fi
uv tool install --force --python 3.12 --from "git+$repo@$revision#subdirectory=knowledge-positions/research/ladybug" jitk-ladybug
# A fresh shell may already have the path even if this invoking shell predates it.
if ! "${SHELL:-/bin/bash}" -lc 'case ":$PATH:" in *":$UV_TOOL_BIN_DIR:"*) exit 0;; *) exit 1;; esac'; then
  uv tool update-shell
fi
export PATH="$UV_TOOL_BIN_DIR:$PATH"
# PDFium is a native runtime dependency, not another parser.
JITK_PDFIUM_LIB="$(bash "$kit/native-adapter/install-pdfium.sh" "$state" "$UV_TOOL_DIR/jitk-ladybug/bin/python")"
export JITK_PDFIUM_LIB
echo "PDFium 8125: $JITK_PDFIUM_LIB"
# Reuse the explicitly supplied or installed extractor. Build only from the
# established, verified shared source checkout if it is already available.
extractor="${JITK_LADYBUG_EXTRACTOR:-$(command -v jitk-ladybug-native-adapter || true)}"
if [ -z "$extractor" ] && [ -x "$state/adapter/target/release/jitk-ladybug-native-adapter" ]; then
  extractor="$state/adapter/target/release/jitk-ladybug-native-adapter"
fi
upstream="${JITK_EXTRACTOR_CHECKOUT:-}"
if [ -z "$extractor" ] && [ -n "$upstream" ] && [ -d "$upstream/extractor-review" ] && command -v cargo >/dev/null 2>&1; then
  bash "$kit/native-adapter/build.sh" "$upstream" "$state/adapter"
  extractor="$state/adapter/target/release/jitk-ladybug-native-adapter"
fi
if [ -n "$extractor" ]; then
  test -x "$extractor"
  export JITK_LADYBUG_EXTRACTOR="$extractor"
fi
if [ ! -f "$JITK_DB" ]; then
  "$UV_TOOL_DIR/jitk-ladybug/bin/python" - "$JITK_DB" "$state" <<'PY_CREATE'
import sys
from pathlib import Path
from jitk_ladybug_runtime import entrypoint
sys.path.insert(0, str(entrypoint.HERE))
from jitk_ladybug import Kit
root = Path(sys.argv[2])/'sources'
root.mkdir(parents=True, exist_ok=True)
kit = Kit(sys.argv[1], root, 'jitk')
kit.close()
PY_CREATE
fi
if [ ! -e "$state/default-database" ]; then
  printf '%s\n' "$JITK_DB" > "$state/default-database"
fi
if [ "$action" != keep ]; then
  inventory="$("$UV_TOOL_DIR/jitk-ladybug/bin/python" "$kit/source_inventory.py" export "$bin" "$state")"
  "$UV_TOOL_DIR/jitk-ladybug/bin/python" "$kit/source_inventory.py" "$action" "$state" "$inventory"
fi
# Verify the installed native database and actual stdio MCP before registering.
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
for client in codex claude antigravity; do
  if [ "$client" = antigravity ]; then
    [ -d "$HOME/.gemini" ] || continue
  else
    command -v "$client" >/dev/null 2>&1 || continue
  fi
  "$UV_TOOL_DIR/jitk-ladybug/bin/python" "$kit/database_management.py" install-register "$JITK_DB" "$client" "$([ "$managed" = 1 ] && echo "$port" || echo stdio)"
done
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
echo "Database: $JITK_DB"
if [ -z "$extractor" ]; then
  echo "MCP installed and verified; source admission requires the existing universal extractor (JITK_LADYBUG_EXTRACTOR)." >&2
fi
