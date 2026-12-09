//! Single release identity: the Rust runtime has its own release (user decision), recorded once
//! in implementation.json beside this crate; MCP serverInfo, capabilities and --version report it.
fn main() {
    let path = "implementation.json";
    println!("cargo:rerun-if-changed={path}");
    let text = std::fs::read_to_string(path).expect("implementation.json");
    let key = "\"implementation_version\"";
    let at = text.find(key).expect("implementation_version") + key.len();
    let rest = &text[at..];
    let start = rest.find('"').unwrap() + 1;
    let end = start + rest[start..].find('"').unwrap();
    let release = &rest[start..end];
    // One release: the Cargo package version must equal the manifest, or the build fails.
    let cargo = std::env::var("CARGO_PKG_VERSION").unwrap();
    assert_eq!(release, cargo, "implementation.json implementation_version must equal Cargo.toml version");
    println!("cargo:rustc-env=JITK_RELEASE={release}");
}
