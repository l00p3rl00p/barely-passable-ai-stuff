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
verify_blob extractor/extract.rs 2a9364af970fba26f029c8f3c3027b6aef135c66
verify_blob extractor/chromium.rs 861980d4f7a79b0bc42dedf741a14d717359b344
verify_blob serialization/payload.rs 27ae9ff59179e502cb87f07c4c0b9f68bf10ae79
if [ "${2:-}" = --verify-only ]; then
  exit 0
fi
mkdir -p "$build_dir/src"
cp "$here/Cargo.lock" "$build_dir/Cargo.lock"
cp "$here/main.rs" "$build_dir/src/main.rs"
cp "$here/source_access.rs" "$build_dir/src/source_access.rs"
cp "$upstream/serialization/payload.rs" "$build_dir/src/shared_payload.rs"
cat > "$build_dir/Cargo.toml" <<EOF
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
cargo build --locked --release --manifest-path "$build_dir/Cargo.toml"
