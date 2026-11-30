#!/usr/bin/env bash
set -euo pipefail
# Existing upstream checkout, never a second parser implementation.
upstream="$(cd "${1:?path to quatrus-scratchpad checkout required}" && pwd)"
here="$(cd "$(dirname "$0")" && pwd)"
build_dir="${2:?absolute external build directory required}"
mkdir -p "$build_dir/src"
cp "$here/main.rs" "$build_dir/src/main.rs"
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
cargo build --release --manifest-path "$build_dir/Cargo.toml"
