#!/usr/bin/env bash
set -euo pipefail
# Canonical public source, never a second parser implementation.
here="$(cd "$(dirname "$0")" && pwd)"
upstream="$(cd "$here/../../../languages/rust" && pwd)"
build_dir="${1:?absolute external build directory required}"
# Fail rather than silently compile a different shared parser/serializer.
verify_blob() {
  test "$(git hash-object "$upstream/$1")" = "$2" ||
    { echo "Upstream shared source mismatch: $1" >&2; exit 1; }
}
verify_blob extractor/Cargo.toml 331f85f554f098128cf388038c625646fee33e95
verify_blob extractor/extract.rs ff49750a6ff4065168457cf966a15950108028b7
verify_blob extractor/chromium.rs 861980d4f7a79b0bc42dedf741a14d717359b344
verify_blob serialization/payload.rs a4b4681cf15367c57dc766ae4e1b429332ed5b48
if [ "${2:-}" = --verify-only ]; then
  exit 0
fi
# Fingerprint the actual tracked native build inputs, independent of Python.
# Git tree identities include all extractor and serialization source files.
if [ "${2:-}" = --fingerprint ]; then
  {
    git -C "$here" rev-parse HEAD:knowledge-positions/research/ladybug/native-adapter
    git -C "$here" rev-parse HEAD:knowledge-positions/languages/rust/extractor
    git -C "$here" rev-parse HEAD:knowledge-positions/languages/rust/serialization
    uname -s
    uname -m
  } | git hash-object --stdin
  exit 0
fi
# Use a stable local source path for Cargo dependency fingerprints across
# staged release checkouts. Copy only changed source bytes.
mkdir -p "$build_dir/upstream/extractor" "$build_dir/src"
sync_file() {
  if ! cmp -s "$1" "$2"; then cp "$1" "$2"; fi
}
# The native extractor crate is self-contained in this tracked directory.
# rsync removes obsolete source files, while its unchanged files retain mtimes.
rsync -r --checksum --delete --exclude target/ --exclude .git/ "$upstream/extractor/" "$build_dir/upstream/extractor/"
upstream_source="$upstream"
upstream="$build_dir/upstream"
mkdir -p "$build_dir/src"
sync_file "$here/Cargo.lock" "$build_dir/Cargo.lock"
sync_file "$here/main.rs" "$build_dir/src/main.rs"
sync_file "$here/source_access.rs" "$build_dir/src/source_access.rs"
sync_file "$upstream_source/serialization/payload.rs" "$build_dir/src/shared_payload.rs"
cat > "$build_dir/Cargo.toml.new" <<EOF
[package]
name = "jitk-ladybug-native-adapter"
version = "0.1.0"
edition = "2021"
[dependencies]
jitk-extractor = { path = "$upstream/extractor" }
anyhow = "1"
base64 = "0.22"
image = { version = "=0.25.10", features = ["serde"] }
pulldown-cmark = { version = "0.13", features = ["serde"] }
roxmltree = "0.21"
serde_json = "1"
tree-sitter = "0.27"
zip = "=9.8.2"
EOF
sync_file "$build_dir/Cargo.toml.new" "$build_dir/Cargo.toml"
rm -f "$build_dir/Cargo.toml.new"
CARGO_TARGET_DIR="$build_dir/target" cargo build --locked --release --manifest-path "$build_dir/Cargo.toml"
