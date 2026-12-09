//! Single release identity: the runtime reports the implementation_version recorded in
//! ../implementation.json (what installer readiness checks), so the two can never drift.
fn main() {
    let path = "../implementation.json";
    println!("cargo:rerun-if-changed={path}");
    let text = std::fs::read_to_string(path).expect("implementation.json");
    let key = "\"implementation_version\"";
    let at = text.find(key).expect("implementation_version") + key.len();
    let rest = &text[at..];
    let start = rest.find('"').unwrap() + 1;
    let end = start + rest[start..].find('"').unwrap();
    println!("cargo:rustc-env=JITK_RELEASE={}", &rest[start..end]);
}
