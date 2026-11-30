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
uv tool install --force --python 3.12 --from "git+$repo@$revision#subdirectory=knowledge-positions/research/ladybug" jitk-ladybug
bin="$(uv tool dir --bin)/jitk-ladybug"
state="${JITK_HOME:-$HOME/.local/share/jitk-ladybug}"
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
export JITK_HOME="$state"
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
name=just-in-time-knowledge-ladybug
for dir in "$HOME/.agents/skills" "$HOME/.claude/skills" "$HOME/.gemini/config/skills"; do
  mkdir -p "$dir"
  cp -R "$kp/skills/knowledge-positions" "$kit/skills/knowledge-positions-ladybug" "$dir/"
done
if command -v codex >/dev/null 2>&1; then
  opts=(--env "JITK_HOME=$state")
  if [ -n "$extractor" ]; then opts+=(--env "JITK_LADYBUG_EXTRACTOR=$extractor"); fi
  if codex mcp get "$name" >/dev/null 2>&1; then
    echo "Existing Codex registration retained: $name"
  else
    codex mcp add "$name" "${opts[@]}" -- "$bin"
  fi
fi
if command -v claude >/dev/null 2>&1; then
  opts=(-e "JITK_HOME=$state")
  if [ -n "$extractor" ]; then opts+=(-e "JITK_LADYBUG_EXTRACTOR=$extractor"); fi
  if claude mcp get "$name" >/dev/null 2>&1; then
    echo "Existing Claude registration retained: $name"
  else
    claude mcp add --scope user --transport stdio "${opts[@]}" "$name" -- "$bin"
  fi
fi
echo "Installed: $bin"
echo "Database: $state/knowledge.lbdb"
if [ -z "$extractor" ]; then
  echo "MCP installed and verified; source admission requires the existing universal extractor (JITK_LADYBUG_EXTRACTOR)." >&2
fi
