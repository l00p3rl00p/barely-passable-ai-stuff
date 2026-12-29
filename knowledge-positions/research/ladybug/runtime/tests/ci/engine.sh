#!/usr/bin/env bash
# CI: fetch the newest released Ladybug static engine, check it against the digest its release publishes and
# put it where the lbug crate's build script looks, so that the checked archive is the one linked.
# Prints shell assignments for $GITHUB_ENV.
set -euo pipefail
NAME=liblbug-static-osx-arm64.tar.gz
read -r VERSION SHA < <(gh api repos/LadybugDB/ladybug/releases/latest --jq ".tag_name[1:] + \" \" + (.assets[] | select(.name == \"$NAME\") | .digest | ltrimstr(\"sha256:\"))")
[[ -n "${SHA:-}" ]] || { echo "No published digest for $NAME" >&2; exit 1; }
CACHE="${LBUG_PREBUILT_CACHE_DIR:?}"
LIB="$CACHE/version-$VERSION-macos-aarch64/lib"
mkdir -p "$LIB"
curl --fail --location --retry 2 --silent --show-error "https://github.com/LadybugDB/ladybug/releases/download/v$VERSION/$NAME" -o "$CACHE/$NAME"
printf '%s  %s\n' "$SHA" "$CACHE/$NAME" | shasum -a 256 -c - >&2
tar -xzf "$CACHE/$NAME" -C "$LIB"
[[ -f "$LIB/liblbug.a" ]] || { echo "The archive holds no liblbug.a" >&2; exit 1; }
printf 'LBUG_VERSION=%s\n' "$VERSION"
