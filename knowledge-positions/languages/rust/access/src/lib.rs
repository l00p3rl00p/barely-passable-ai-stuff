//! Provider-neutral access through OpenDAL. Host configuration is the only
//! source of service options, credential bindings, scope and limits; this crate
//! names no provider, scheme, host or option.
use opendal::{ErrorKind, Operator};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::time::Duration;

pub type Result<T> = std::result::Result<T, String>;

fn classify(e: opendal::Error, credentials_bound: bool) -> String {
    match e.kind() {
        ErrorKind::PermissionDenied => "login_required",
        ErrorKind::ConfigInvalid => "access_configuration_required",
        // Services commonly answer an unauthorized private source with "not found".
        ErrorKind::NotFound if !credentials_bound => "source_not_found_or_unauthorized",
        ErrorKind::NotFound => "source_not_found",
        ErrorKind::Unsupported => "unsupported_source_locator",
        ErrorKind::RateLimited => "source_rate_limited",
        _ => "source_access_failed",
    }
    .into()
}

/// Whether a failure is resolved by the human supplying or renewing authorization.
pub fn login_required(reason: &str) -> bool {
    matches!(
        reason,
        "login_required" | "access_configuration_required" | "source_not_found_or_unauthorized"
    )
}

/// No host configuration, or no route for the locator: the caller may still use a direct path.
pub fn unrouted(reason: &str) -> bool {
    matches!(reason, "access_not_configured" | "source_scope_not_authorized")
}

fn host_config() -> Result<Value> {
    let path = std::env::var_os("JITK_ACCESS_CONFIG").ok_or("access_not_configured")?;
    let raw = std::fs::read(path).map_err(|_| "access_configuration_unavailable")?;
    serde_json::from_slice(&raw).map_err(|_| "access_configuration_invalid".into())
}

/// A credential binding names an existing environment variable or OS keyring item
/// (service = account = name). The value goes to the native service only.
fn credential(name: &str) -> Result<String> {
    if let Ok(v) = std::env::var(name) {
        if !v.is_empty() {
            return Ok(v);
        }
    }
    #[cfg(target_os = "macos")]
    {
        let out = std::process::Command::new("/usr/bin/security")
            .args(["find-generic-password", "-s", name, "-a", name, "-w"])
            .output()
            .map_err(|_| "access_configuration_required")?;
        if out.status.success() {
            let v = String::from_utf8(out.stdout).map_err(|_| "access_configuration_invalid")?;
            let v = v.trim_end_matches(['\r', '\n']);
            if !v.is_empty() {
                return Ok(v.to_owned());
            }
        }
    }
    Err("login_required".into())
}

struct Opened {
    operator: Operator,
    path: String,
    root: String,
    bound: bool,
    limit: Option<usize>,
    timeout: Option<Duration>,
}

/// The longest configured prefix that contains the locator selects the route.
fn select<'a>(cfg: &'a Value, locator: &str) -> Result<&'a Value> {
    let routes = cfg["sources"].as_array().ok_or("access_configuration_invalid")?;
    routes
        .iter()
        .filter(|r| {
            r["prefix"].as_str().is_some_and(|p| {
                locator == p
                    || (locator.starts_with(p)
                        && (p.ends_with('/') || locator.as_bytes().get(p.len()) == Some(&b'/')))
            })
        })
        .max_by_key(|r| r["prefix"].as_str().unwrap_or("").len())
        .ok_or_else(|| "source_scope_not_authorized".into())
}

/// The route the host configured for a locator: its service, and whether it binds credentials.
pub struct Route {
    pub service: String,
    pub credentials: bool,
}

/// None when the host configured no access, or no route for this locator.
pub fn route(locator: &str) -> Result<Option<Route>> {
    let found = host_config().and_then(|cfg| {
        let r = select(&cfg, locator)?;
        Ok(Route {
            service: r["service"].as_str().ok_or("access_configuration_invalid")?.to_owned(),
            credentials: r["credentials"].as_object().is_some_and(|c| !c.is_empty()),
        })
    });
    match found {
        Err(reason) if unrouted(&reason) => Ok(None),
        other => other.map(Some),
    }
}

/// The route's `root` option must equal the prefix's path so that paths line up.
fn open(locator: &str) -> Result<Opened> {
    let cfg = host_config()?;
    let route = select(&cfg, locator)?;
    let root = route["prefix"].as_str().ok_or("access_configuration_invalid")?.to_owned();
    let scheme = route["service"].as_str().ok_or("access_configuration_invalid")?;
    let mut options = HashMap::<String, String>::new();
    if let Some(values) = route["options"].as_object() {
        for (k, v) in values {
            options.insert(k.clone(), v.as_str().ok_or("access_configuration_invalid")?.to_owned());
        }
    }
    let mut bound = false;
    if let Some(bindings) = route["credentials"].as_object() {
        for (k, v) in bindings {
            bound = true;
            options.insert(k.clone(), credential(v.as_str().ok_or("access_configuration_invalid")?)?);
        }
    }
    let operator = Operator::via_iter(scheme, options).map_err(|e| classify(e, bound))?;
    let path = locator[root.len()..].trim_start_matches('/').to_owned();
    if path.split('/').any(|p| p == ".." || p == ".") {
        return Err("source_path_invalid".into());
    }
    Ok(Opened {
        operator,
        path,
        root,
        bound,
        limit: route["max_bytes"].as_u64().and_then(|n| usize::try_from(n).ok()),
        timeout: route["timeout_seconds"].as_u64().map(Duration::from_secs),
    })
}

async fn timed<T>(timeout: Option<Duration>, future: impl std::future::Future<Output = Result<T>>) -> Result<T> {
    match timeout {
        Some(t) => tokio::time::timeout(t, future).await.map_err(|_| "source_request_timeout")?,
        None => future.await,
    }
}

pub async fn list_source(locator: &str) -> Result<Value> {
    let o = open(locator)?;
    timed(o.timeout, async {
        let path = if o.path.is_empty() { "/".to_owned() } else { format!("{}/", o.path.trim_end_matches('/')) };
        let entries = o.operator.list_with(&path).recursive(true).await.map_err(|e| classify(e, o.bound))?;
        let files: Vec<Value> = entries
            .into_iter()
            .filter(|e| e.metadata().is_file())
            .map(|e| {
                json!({"locator": format!("{}/{}", o.root.trim_end_matches('/'), e.path()),
                       "etag": e.metadata().etag(), "size": e.metadata().content_length()})
            })
            .collect();
        Ok(json!({"entries": files}))
    })
    .await
}

/// Every readable file the locator names: the file itself, or all files beneath it.
pub async fn discover(locator: &str) -> Result<Vec<String>> {
    let o = open(locator)?;
    let probe = if o.path.is_empty() { "/" } else { &o.path };
    let meta = timed(o.timeout, async { o.operator.stat(probe).await.map_err(|e| classify(e, o.bound)) }).await?;
    if meta.is_file() {
        return Ok(vec![locator.to_owned()]);
    }
    let result = list_source(locator).await?;
    Ok(result["entries"]
        .as_array()
        .ok_or("source_response_invalid")?
        .iter()
        .filter_map(|v| v["locator"].as_str().map(str::to_owned))
        .collect())
}

pub async fn read_source(locator: &str, cap: usize) -> Result<Vec<u8>> {
    read_typed(locator, cap).await.map(|r| r.0)
}

/// `read_source`, with the media type where the service states one.
async fn read_typed(locator: &str, cap: usize) -> Result<(Vec<u8>, Option<String>)> {
    let o = open(locator)?;
    let cap = o.limit.map_or(cap, |n| n.min(cap));
    timed(o.timeout, async {
        let m = o.operator.stat(&o.path).await.map_err(|e| classify(e, o.bound))?;
        if m.content_length() > cap as u64 {
            return Err("source_too_large".into());
        }
        let bytes = o.operator.read(&o.path).await.map_err(|e| classify(e, o.bound))?.to_vec();
        if bytes.len() > cap {
            return Err("source_too_large".into());
        }
        if bytes.len() as u64 != m.content_length() {
            return Err("source_response_incomplete".into());
        }
        Ok((bytes, m.content_type().map(str::to_owned)))
    })
    .await
}

fn runtime() -> Result<tokio::runtime::Runtime> {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|_| "access_runtime_unavailable".into())
}
pub fn discover_blocking(locator: &str) -> Result<Vec<String>> {
    runtime()?.block_on(discover(locator))
}
pub fn read_blocking(locator: &str, cap: usize) -> Result<Vec<u8>> {
    runtime()?.block_on(read_source(locator, cap))
}
pub fn read_typed_blocking(locator: &str, cap: usize) -> Result<(Vec<u8>, Option<String>)> {
    runtime()?.block_on(read_typed(locator, cap))
}
pub fn report_bytes(bytes: &[u8]) -> Value {
    json!({"bytes": bytes.len(), "sha256": hex::encode(Sha256::digest(bytes))})
}

#[cfg(test)]
mod tests {
    use super::*;

    // One test owns the process environment: configuration is read from JITK_ACCESS_CONFIG.
    #[test]
    fn configured_route_lists_and_reads_exactly() {
        let dir = std::env::temp_dir().join(format!("jitk-access-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("a/b")).unwrap();
        std::fs::write(dir.join("a/b/file"), b"abc").unwrap();
        std::fs::write(dir.join("empty"), b"").unwrap();
        let prefix = format!("file://{}", dir.display());
        let cfg = dir.join("access.json");
        std::fs::write(&cfg, json!({"sources":[{"prefix":prefix,"service":"fs",
            "options":{"root":dir.to_str().unwrap()}}]}).to_string()).unwrap();
        std::env::set_var("JITK_ACCESS_CONFIG", &cfg);

        let found = discover_blocking(&prefix).unwrap();
        assert!(found.contains(&format!("{prefix}/a/b/file")));
        assert_eq!(read_blocking(&format!("{prefix}/a/b/file"), 3).unwrap(), b"abc");
        assert_eq!(read_blocking(&format!("{prefix}/empty"), 3).unwrap(), b"");
        assert_eq!(read_blocking(&format!("{prefix}/a/b/file"), 2).unwrap_err(), "source_too_large");
        assert!(read_blocking(&format!("{prefix}/missing"), 3).is_err());
        assert_eq!(read_blocking(&format!("{prefix}/../x"), 3).unwrap_err(), "source_path_invalid");
        assert_eq!(read_blocking("elsewhere://x/y", 3).unwrap_err(), "source_scope_not_authorized");
        assert_eq!(discover_blocking(&format!("{prefix}/a/b/file")).unwrap().len(), 1);
        let found = route(&format!("{prefix}/empty")).unwrap().unwrap();
        assert_eq!((found.service.as_str(), found.credentials), ("fs", false));
        assert!(route("elsewhere://x/y").unwrap().is_none());
        std::fs::write(&cfg, "{").unwrap();
        assert!(route(&prefix).is_err(), "a broken configuration is reported, not taken for none");
        std::fs::remove_dir_all(dir).unwrap();
    }

    // Structural guard: no locator or scheme literal outside tests, so no provider can be named.
    #[test]
    fn source_has_no_locator_literals() {
        let re = |s: &str| {
            s.split('"').skip(1).step_by(2).any(|lit| {
                let head: String = lit.chars().take_while(|c| c.is_ascii_alphanumeric() || "+.-".contains(*c)).collect();
                !head.is_empty() && lit[head.len()..].starts_with("://")
            })
        };
        for file in [include_str!("lib.rs"), include_str!("main.rs")] {
            let production = file.split("#[cfg(test)]").next().unwrap();
            assert!(!re(production), "locator literal in production code");
        }
    }
}
