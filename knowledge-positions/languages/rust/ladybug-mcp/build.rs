/// Extensions are shared libraries that take the engine's symbols from this program. Linux exports
/// none from an executable unless asked (macOS does), and LOAD EXTENSION then fails.
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("linux") {
        println!("cargo:rustc-link-arg-bins=-Wl,--export-dynamic");
    }
}
