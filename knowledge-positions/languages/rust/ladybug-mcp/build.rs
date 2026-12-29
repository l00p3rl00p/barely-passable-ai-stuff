/// Extensions are shared libraries that take the engine's symbols from this program. The `lbug`
/// crate asks for `-rdynamic` in its own build script, but a dependency's link argument does not
/// reach this binary, so it is asked for here. Without it an executable exports nothing on Linux,
/// and on macOS LOAD EXTENSION also fails with "symbol not found".
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    let os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if os == "linux" || os == "macos" {
        println!("cargo:rustc-link-arg-bins=-rdynamic");
    }
}
