//! The recorded key of a remote source. Part of every KP's identity, so there is one derivation: the
//! JITK runtime compiles this same file (`research/ladybug/runtime/src/text.rs`).
use sha2::{Digest, Sha256};

/// `remote/<sha256(url)>/<sanitized last path segment>` of an HTTPS locator, or None for a locator
/// that cannot be read back exactly (another scheme, or one with a query, fragment or backslash).
pub fn remote_key(url: &str) -> Option<String> {
    let rest = url.strip_prefix("https://")?;
    if url.contains(['?', '#', '\\']) || rest.is_empty() { return None }
    let path = rest.split_once('/').map(|x| x.1).unwrap_or("");
    let mut name: String = path.rsplit('/').next().unwrap_or("").chars().map(|c| if c.is_ascii_alphanumeric() || "._-".contains(c) { c } else { '_' }).collect();
    if name.is_empty() || name == "." || name == ".." { name = "index.html".into() }
    Some(format!("remote/{}/{}", hex::encode(Sha256::digest(url.as_bytes())), name))
}
