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
  # Extract once from the old installed runtime before upgrading it.
  oldbin="$bin"
  if [ ! -x "$oldbin" ]; then oldbin="$previous_bin"; fi
  if [ -x "$oldbin" ]; then
    inventory="$(uv run --no-project --python 3.12 python "$kit/source_inventory.py" export "$oldbin" "$state")"
    echo "Source inventory: $inventory"
  fi
fi
uv tool install --force --python 3.12 --from "git+$repo@$revision#subdirectory=knowledge-positions/research/ladybug" jitk-ladybug
# A fresh shell may already have the path even if this invoking shell predates it.
if ! "${SHELL:-/bin/bash}" -lc 'case ":$PATH:" in *":$UV_TOOL_BIN_DIR:"*) exit 0;; *) exit 1;; esac'; then
  uv tool update-shell
fi
export PATH="$UV_TOOL_BIN_DIR:$PATH"
if [ -e "$JITK_DB" ] && [ -z "$inventory" ]; then
  inventory="$("$UV_TOOL_DIR/jitk-ladybug/bin/python" "$kit/source_inventory.py" export "$bin" "$state")"
  echo "Source inventory: $inventory"
fi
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
upstream="${JITK_EXTRACTOR_CHECKOUT:-$HOME/Developer/Github/quatrus-scratchpad}"
if [ -z "$extractor" ] && [ -d "$upstream/extractor-review" ] && command -v cargo >/dev/null 2>&1; then
  bash "$kit/native-adapter/build.sh" "$upstream" "$state/adapter"
  extractor="$state/adapter/target/release/jitk-ladybug-native-adapter"
fi
if [ -n "$extractor" ]; then
  test -x "$extractor"
  export JITK_LADYBUG_EXTRACTOR="$extractor"
fi
if [ "$action" != keep ]; then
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
name="${JITK_MCP_NAME:-just-in-time-knowledge-ladybug}"
for dir in "$HOME/.agents/skills" "$HOME/.claude/skills" "$HOME/.gemini/config/skills"; do
  mkdir -p "$dir"
  cp -R "$kp/skills/knowledge-positions" "$kit/skills/knowledge-positions-ladybug" "$dir/"
done
if command -v codex >/dev/null 2>&1; then
  opts=(--env "JITK_DB=$JITK_DB" --env "JITK_HOME=$state" --env "JITK_PDFIUM_LIB=$JITK_PDFIUM_LIB")
  if [ -n "$extractor" ]; then opts+=(--env "JITK_LADYBUG_EXTRACTOR=$extractor"); fi
  codex mcp add "$name" "${opts[@]}" -- "$bin"
fi
if command -v claude >/dev/null 2>&1; then
  opts=(-e "JITK_DB=$JITK_DB" -e "JITK_HOME=$state" -e "JITK_PDFIUM_LIB=$JITK_PDFIUM_LIB")
  if [ -n "$extractor" ]; then opts+=(-e "JITK_LADYBUG_EXTRACTOR=$extractor"); fi
  if claude mcp get "$name" >/dev/null 2>&1; then
    claude mcp remove "$name" --scope user
  fi
  claude mcp add --scope user --transport stdio "$name" "${opts[@]}" -- "$bin"
fi
# Edit only the named server in the official Antigravity global configuration.
if [ -d "$HOME/.gemini" ]; then
  "$UV_TOOL_DIR/jitk-ladybug/bin/python" - "$HOME/.gemini/config/mcp_config.json" "$name" "$bin" "$state" "$extractor" <<'PYCFG'
import json, pathlib, sys
p = pathlib.Path(sys.argv[1])
p.parent.mkdir(parents=True, exist_ok=True)
config = json.loads(p.read_text()) if p.exists() else {}
import os
env = {"JITK_DB": os.environ["JITK_DB"], "JITK_HOME": sys.argv[4], "JITK_PDFIUM_LIB": os.environ["JITK_PDFIUM_LIB"]}
if sys.argv[5]:
    env["JITK_LADYBUG_EXTRACTOR"] = sys.argv[5]
config.setdefault("mcpServers", {})[sys.argv[2]] = {"command": sys.argv[3], "args": [], "env": env}
p.write_text(json.dumps(config, indent=2) + "\n")
PYCFG
fi
echo "Installed: $bin"
echo "Database: $JITK_DB"
if [ -z "$extractor" ]; then
  echo "MCP installed and verified; source admission requires the existing universal extractor (JITK_LADYBUG_EXTRACTOR)." >&2
fi
