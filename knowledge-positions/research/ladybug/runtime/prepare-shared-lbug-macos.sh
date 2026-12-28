#!/usr/bin/env bash
# Prepare the pinned official dynamic Ladybug engine for a macOS Cargo build.
# Output shell assignments only; all status goes to stderr.
set -euo pipefail
VERSION=0.23.1
case "$(uname -m)" in
  arm64) ARCH=arm64; SHA=0eef4929922e83f5f2f547254c5f8edeb8a9ff63619a7c5bffe3177ce8c7d10b ;;
  x86_64) ARCH=x86_64; SHA=20d8cf4de16ddf97fb765d460e348c36f72053d064a35c32a15faade2da031c8 ;;
  *) echo "Unsupported macOS architecture" >&2; exit 1 ;;
esac
ROOT="${JITK_NATIVE_ROOT:-$HOME/Library/Application Support/JITK/native}"
DEST="$ROOT/lbug-$VERSION-$ARCH"
ARCHIVE="$ROOT/liblbug-osx-$ARCH-$VERSION.tar.gz"
mkdir -p "$ROOT"
if [[ ! -f "$ARCHIVE" ]] || ! printf '%s  %s\n' "$SHA" "$ARCHIVE" | shasum -a 256 -c - >/dev/null 2>&1; then
  TMP="$(mktemp "$ROOT/.lbug-download.XXXXXXXX")"
  trap 'rm -f "$TMP"' EXIT
  curl --fail --location --retry 2 --silent --show-error "https://github.com/LadybugDB/ladybug/releases/download/v$VERSION/liblbug-osx-$ARCH.tar.gz" -o "$TMP"
  printf '%s  %s\n' "$SHA" "$TMP" | shasum -a 256 -c - >&2
  mv "$TMP" "$ARCHIVE"
  trap - EXIT
fi
if [[ ! -d "$DEST" ]]; then
  TMP="$(mktemp -d "$ROOT/.lbug-extract.XXXXXXXX")"
  trap 'rm -rf "$TMP"' EXIT
  tar -xzf "$ARCHIVE" -C "$TMP"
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
