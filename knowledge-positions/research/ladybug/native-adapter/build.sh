#!/usr/bin/env bash
set -euo pipefail
# Existing upstream checkout, never a second parser implementation.
upstream="$(cd "${1:?path to quatrus-scratchpad checkout required}" && pwd)"
here="$(cd "$(dirname "$0")" && pwd)"
build_dir="${2:?absolute external build directory required}"
# Fail rather than silently compile a different shared parser/serializer.
verify_blob() {
  test "$(git hash-object "$upstream/$1")" = "$2" ||
    { echo "Upstream shared source mismatch: $1" >&2; exit 1; }
}
verify_blob extractor-review/Cargo.toml 331f85f554f098128cf388038c625646fee33e95
verify_blob extractor-review/extract.rs 7925639856be51dd543283cb78f59767d2b4d15b
verify_blob extractor-review/chromium.rs 861980d4f7a79b0bc42dedf741a14d717359b344
verify_blob jitk/rust-scanner/omnigraph-writer/src/payload.rs 27ae9ff59179e502cb87f07c4c0b9f68bf10ae79
if [ "${3:-}" = --verify-only ]; then
  exit 0
fi
mkdir -p "$build_dir/src"
cp "$here/Cargo.lock" "$build_dir/Cargo.lock"
cp "$here/main.rs" "$build_dir/src/main.rs"
cp "$here/source_access.rs" "$build_dir/src/source_access.rs"
cp "$upstream/jitk/rust-scanner/omnigraph-writer/src/payload.rs" "$build_dir/src/shared_payload.rs"
cat > "$build_dir/Cargo.toml" <<EOF
[package]
name = "jitk-ladybug-native-adapter"
version = "0.1.0"
edition = "2021"
[dependencies]
jitk-extractor = { path = "$upstream/extractor-review" }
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
