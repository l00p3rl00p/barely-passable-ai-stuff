#!/usr/bin/env bash
set -euo pipefail
umask 077
stage="$(mktemp -d)"
trap 'rm -rf "$stage"' EXIT
curl -fsSL 'https://raw.githubusercontent.com/l00p3rl00p/barely-passable-ai-stuff/main/knowledge-positions/research/ladybug/diagnostics.py' -o "$stage/diagnostics.py"
python3 -u "$stage/diagnostics.py" "$@"
