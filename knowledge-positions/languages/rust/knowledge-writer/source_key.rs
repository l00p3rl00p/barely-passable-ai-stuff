//! The recorded key of a remote source. Part of every KP's identity, so there is one derivation: the
//! JITK runtime compiles this same file (`research/ladybug/runtime/src/text.rs`).
use sha2::{Digest, Sha256};

/// `remote/<sha256(locator)>/<sanitized last path segment>` of a remote locator. None for a local file,
/// and for an HTTPS address with a query, fragment or backslash: that is not read back exactly.
pub fn remote_key(url: &str) -> Option<String> {
    let (scheme, rest) = url.split_once("://")?;
    if scheme.is_empty() || scheme.eq_ignore_ascii_case("file") || rest.is_empty() { return None }
    if scheme == "https" && url.contains(['?', '#', '\\']) { return None }
    let path = rest.split_once('/').map(|x| x.1).unwrap_or("");
    let mut name: String = path.rsplit('/').next().unwrap_or("").chars().map(|c| if c.is_ascii_alphanumeric() || "._-".contains(c) { c } else { '_' }).collect();
    if name.is_empty() || name == "." || name == ".." { name = "index.html".into() }
    Some(format!("remote/{}/{}", hex::encode(Sha256::digest(url.as_bytes())), name))
}
