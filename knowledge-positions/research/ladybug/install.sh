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
JITK_DB="$(uv run --no-project --python 3.12 python "$kit/database_selection.py" "$state" --migrate)"
export JITK_DB
managed=0
port="${JITK_SHARED_PORT:-}"
service_python=(uv run --no-project --python 3.12 python "$kit/managed_service.py")
if "${service_python[@]}" available "$state" "$JITK_DB"; then
  managed=1
  port="${port:-$("${service_python[@]}" port "$state" "$JITK_DB")}"
  "${service_python[@]}" stop "$state" "$JITK_DB"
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
upstream="${JITK_EXTRACTOR_CHECKOUT:-}"
if [ -z "$extractor" ] && [ -n "$upstream" ] && [ -d "$upstream/extractor-review" ] && command -v cargo >/dev/null 2>&1; then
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
packaged_skills="$("$UV_TOOL_DIR/jitk-ladybug/bin/python" -c 'from pathlib import Path; import jitk_ladybug_runtime as m; print(Path(m.__file__).parent / "skills")')"
# Retire only byte-identical release-owned 0.6.7 legacy skills; never erase edited skills.
retire_legacy_skills() {
"$UV_TOOL_DIR/jitk-ladybug/bin/python" - "$1" <<'PY_SKILLS'
from pathlib import Path
from hashlib import sha256
import shutil
import sys
known = {'knowledge-positions': {'README.md': 'b84421c26a4e4417ed23390a97d81e909704ca2b8bd9ee94e839a6c535651b06', 'SKILL.md': 'db312b1b9d03324300126cd6efab85d791caf0c77dffdbe4e6047c6a3f64ba81', 'append-to-skill.sh': '2e7369d8fe997ad91e6b5f40ea47c2637a3195a09ccf979d425f55bb88459d01', 'jitk.md': '33c8ce3c719eec306a00c08193952c217eb3fa9be65b385ea88446b4cde9d0f0'}, 'knowledge-positions-ladybug': {'SKILL.md': 'ae261c73a716d8fac2aabe7cbcd32dde6fe58894a43a769dab7146e24a51f0c5', 'references/capture.md': '10d3a9e991b71324f9ecc94623f0bc995dd2ed7f310e44409b6525a793778bf9', 'references/operations.md': 'd61889523e8661d374ea669d8496f16a40f337bc80090b96049b866491fad94b'}}
obsolete = []
for root in (Path.home()/'.agents/skills', Path.home()/'.claude/skills', Path.home()/'.gemini/config/skills'):
    for name, expected in known.items():
        path = root/name
        if not path.exists() and not path.is_symlink():
            continue
        if path.is_symlink() or not path.is_dir() or any(p.is_symlink() for p in path.rglob('*')):
            sys.exit(f'Conflicting legacy skill: {path}. Resolve it explicitly before installing renamed skills.')
        actual = {str(p.relative_to(path)): sha256(p.read_bytes()).hexdigest() for p in path.rglob('*') if p.is_file()}
        if actual != expected:
            sys.exit(f'Locally changed legacy skill: {path}. Resolve it explicitly before installing renamed skills.')
        obsolete.append(path)
if sys.argv[1] == "remove":
    for path in obsolete:
        shutil.rmtree(path)
        print(f'Retired obsolete release skill: {path}')
PY_SKILLS
}
retire_legacy_skills check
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
retire_legacy_skills remove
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
