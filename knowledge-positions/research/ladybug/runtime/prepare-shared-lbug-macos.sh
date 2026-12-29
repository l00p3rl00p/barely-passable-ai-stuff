#!/usr/bin/env bash
# Prepare the newest official dynamic Ladybug engine for a macOS Cargo build.
# Output shell assignments only; all status goes to stderr.
set -euo pipefail
ARCH="$(uname -m)"
# Newest release and the digest it publishes for this archive.
read -r VERSION SHA < <(curl --fail --silent --show-error https://api.github.com/repos/LadybugDB/ladybug/releases/latest |
  jq -r --arg name "liblbug-osx-$ARCH.tar.gz" '.tag_name[1:] + " " + (.assets[] | select(.name == $name) | .digest | ltrimstr("sha256:"))') || true
[[ -n "${SHA:-}" ]] || { echo "No published Ladybug engine digest for $ARCH; nothing downloaded." >&2; exit 1; }
ROOT="${JITK_NATIVE_ROOT:-$HOME/Library/Application Support/JITK/native}"
DEST="$ROOT/lbug-$VERSION-$ARCH"
mkdir -p "$ROOT"
if [[ ! -d "$DEST" ]]; then
  # The verified download is unpacked and removed: only the engine folder stays.
  TMP="$(mktemp -d "$ROOT/.lbug-extract.XXXXXXXX")"
  trap 'rm -rf "$TMP"' EXIT
  curl --fail --location --retry 2 --silent --show-error "https://github.com/LadybugDB/ladybug/releases/download/v$VERSION/liblbug-osx-$ARCH.tar.gz" -o "$TMP/engine.tar.gz"
  printf '%s  %s\n' "$SHA" "$TMP/engine.tar.gz" | shasum -a 256 -c - >&2
  tar -xzf "$TMP/engine.tar.gz" -C "$TMP"
  rm "$TMP/engine.tar.gz"
  [[ -n "$(find "$TMP" -name liblbug.dylib -print -quit)" ]]
  [[ -n "$(find "$TMP" -name lbug.hpp -print -quit)" ]]
  mv "$TMP" "$DEST"
  trap - EXIT
fi
LIB="$(find "$DEST" -name liblbug.dylib -print -quit)"
HEADER="$(find "$DEST" -name lbug.hpp -print -quit)"
[[ -f "$LIB" && -f "$HEADER" ]]
printf 'export LBUG_SHARED=1\n'
printf 'export LBUG_VERSION=%q\n' "$VERSION"
printf 'export LBUG_LIBRARY_DIR=%q\n' "$(dirname "$LIB")"
printf 'export LBUG_INCLUDE_DIR=%q\n' "$(dirname "$HEADER")"
