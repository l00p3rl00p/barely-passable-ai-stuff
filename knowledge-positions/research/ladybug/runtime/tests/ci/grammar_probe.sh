#!/usr/bin/env bash
# CI: time the grammar library's own prefetch, with and without optimised dependencies, next to curl of the
# same bundle. The library version is the one this crate's Cargo.lock resolves. Usage: grammar_probe.sh LOCKFILE
set -uo pipefail
VERSION="$(awk '$0 == "name = \"tree-sitter-language-pack\"" {getline; gsub(/"/, "", $3); print $3}' "$1")"
[[ -n "$VERSION" ]] || { echo "no tree-sitter-language-pack in $1" >&2; exit 1; }
work="$(mktemp -d)"
cd "$work" || exit 1
cargo new --quiet --bin probe
cd probe || exit 1
cargo add --quiet "tree-sitter-language-pack@=$VERSION"
cat > src/main.rs <<'RS'
fn main() {
    let start = std::time::Instant::now();
    let result = tree_sitter_language_pack::prefetch(&["rust"]);
    println!("prefetch ok={} seconds={:.1} {:?}", result.is_ok(), start.elapsed().as_secs_f64(), result.err());
}
RS
export CARGO_TARGET_DIR="$work/target"
measure() {
  local label="$1"
  shift
  cargo build --quiet "$@" || { echo "$label: build failed"; return; }
  local profile=debug
  [[ " $* " == *" --release "* ]] && profile=release
  echo "$label (library $VERSION): $(TREE_SITTER_LANGUAGE_PACK_CACHE_DIR="$work/cache-$label" "$CARGO_TARGET_DIR/$profile/probe")"
}
measure debug
measure debug-optimised-dependencies --config 'profile.dev.package."*".opt-level=3'
measure release --release
curl --fail --location --silent --output /dev/null --write-out "curl of the macos-arm64 bundle: %{time_total} s, %{size_download} bytes\n" \
  "https://github.com/xberg-io/tree-sitter-language-pack/releases/download/v$VERSION/parsers-macos-arm64.tar.zst"
