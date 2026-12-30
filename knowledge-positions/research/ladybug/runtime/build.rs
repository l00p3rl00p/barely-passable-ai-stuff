//! Configure the native shared engine linkage.
fn main() {
    // The shared engine must remain discoverable after Cargo and the installer exit.
    println!("cargo:rerun-if-env-changed=LBUG_SHARED");
    println!("cargo:rerun-if-env-changed=LBUG_LIBRARY_DIR");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") && std::env::var_os("LBUG_SHARED").is_some() {
        let dir = std::env::var("LBUG_LIBRARY_DIR").expect("LBUG_SHARED requires a persistent LBUG_LIBRARY_DIR");
        println!("cargo:rustc-link-arg-bin=jitk-ladybug=-Wl,-rpath,{dir}");
    }
}
