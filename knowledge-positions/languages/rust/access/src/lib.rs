//! Provider-neutral access through OpenDAL. Host configuration is the only
//! source of service options and grants; no provider dispatch in this crate.
use opendal::{Operator, ErrorKind};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::time::Duration;

pub type Result<T> = std::result::Result<T, String>;
fn classify(e: opendal::Error) -> String {
    match e.kind() {
        ErrorKind::PermissionDenied => "login_required",
        ErrorKind::ConfigInvalid => "access_configuration_required",
        ErrorKind::NotFound => "source_not_found",
        ErrorKind::Unsupported => "unsupported_source_locator",
        ErrorKind::RateLimited => "source_rate_limited",
        _ => "source_access_failed",
    }.into()
}
pub fn login_required(reason: &str) -> bool {
    matches!(reason, "login_required" | "access_configuration_required")
}
fn host_config() -> Result<Value> {
    match std::env::var_os("JITK_ACCESS_CONFIG") {
        Some(path) => serde_json::from_slice(&std::fs::read(path).map_err(|_| "access_configuration_unavailable")?)
            .map_err(|_| "access_configuration_invalid".into()),
        None => Err("access_configuration_required".into()),
    }
}
fn credential(name: &str) -> Result<String> {
    if let Ok(v) = std::env::var(name) {
        if !v.is_empty() { return Ok(v); }
    }
    #[cfg(target_os = "macos")]
    {
        let out = std::process::Command::new("/usr/bin/security")
            .args(["find-generic-password", "-s", name, "-a", name, "-w"])
            .output().map_err(|_| "access_configuration_required")?;
        if out.status.success() {
            let v = String::from_utf8(out.stdout).map_err(|_| "access_configuration_invalid")?;
            let v = v.trim_end_matches(['\r', '\n']);
            if !v.is_empty() { return Ok(v.to_owned()); }
        }
    }
    Err("login_required".into())
}
struct Opened { operator: Operator, path: String, root: String, limit: Option<usize>, timeout: Option<Duration> }
fn open(locator: &str) -> Result<Opened> {
    let cfg = host_config()?;
    let routes = cfg["sources"].as_array().ok_or("access_configuration_invalid")?;
    let route = routes.iter().filter(|r| r["prefix"].as_str().is_some_and(|p| locator == p || (locator.starts_with(p) && (p.ends_with('/') || locator.as_bytes().get(p.len()) == Some(&b'/')))))
        .max_by_key(|r| r["prefix"].as_str().unwrap_or("").len()).ok_or("source_scope_not_authorized")?;
    let root = route["prefix"].as_str().ok_or("access_configuration_invalid")?.to_owned();
    let scheme = route["service"].as_str().ok_or("access_configuration_invalid")?;
    let mut options = HashMap::<String,String>::new();
    if let Some(values) = route["options"].as_object() {
        for (k,v) in values { options.insert(k.clone(),v.as_str().ok_or("access_configuration_invalid")?.to_owned()); }
    }
    if let Some(bindings) = route["credentials"].as_object() {
        for (k,v) in bindings { options.insert(k.clone(), credential(v.as_str().ok_or("access_configuration_invalid")?)?); }
    }
    let operator = Operator::via_iter(scheme.parse().map_err(|_| "unsupported_source_locator")?, options).map_err(classify)?;
    let path = locator[root.len()..].trim_start_matches('/').to_owned();
    if path.split('/').any(|p| p == ".." || p == ".") { return Err("source_scope_not_authorized".into()); }
    Ok(Opened {operator,path,root,limit:route["max_bytes"].as_u64().and_then(|n|usize::try_from(n).ok()),timeout:route["timeout_seconds"].as_u64().map(Duration::from_secs)})
}
async fn timed<T>(timeout: Option<Duration>, future: impl std::future::Future<Output=Result<T>>) -> Result<T> {
    match timeout { Some(t) => tokio::time::timeout(t,future).await.map_err(|_| "source_request_timeout")?, None => future.await }
}
pub async fn list_source(locator: &str, _allow_private: bool) -> Result<Value> {
    let o = open(locator)?;
    timed(o.timeout, async {
        let path = if o.path.is_empty() { "/".to_owned() } else { format!("{}/",o.path.trim_end_matches('/')) };
        let entries = o.operator.list_with(&path).recursive(true).await.map_err(classify)?;
        let files: Vec<Value> = entries.into_iter().filter(|e| e.metadata().is_file()).map(|e| {
            json!({"locator":format!("{}/{}",o.root.trim_end_matches('/'),e.path()),"etag":e.metadata().etag(),"size":e.metadata().content_length()})
        }).collect();
        Ok(json!({"entries":files}))
    }).await
}
pub async fn discover(locator: &str) -> Result<Vec<String>> {
    let o = open(locator)?;
    let meta = timed(o.timeout,async {o.operator.stat(if o.path.is_empty(){"/"}else{&o.path}).await.map_err(classify)}).await?;
    if meta.is_file() { return Ok(vec![locator.to_owned()]); }
    let result=list_source(locator,false).await?;
    Ok(result["entries"].as_array().ok_or("source_response_invalid")?.iter().filter_map(|v|v["locator"].as_str().map(str::to_owned)).collect())
}
pub async fn read_source(locator: &str, cap: usize, _allow_private: bool) -> Result<Vec<u8>> {
    let o=open(locator)?;
    let cap=o.limit.map_or(cap,|n|n.min(cap));
    timed(o.timeout, async {
        let m=o.operator.stat(&o.path).await.map_err(classify)?;
        if m.content_length()>cap as u64{return Err("source_too_large".into());}
        let bytes=o.operator.read(&o.path).await.map_err(classify)?.to_vec();
        if bytes.len()>cap{return Err("source_too_large".into());}
        if bytes.len() as u64 != m.content_length(){return Err("source_response_incomplete".into());}
        Ok(bytes)
    }).await
}
fn runtime() -> Result<tokio::runtime::Runtime> {
    tokio::runtime::Builder::new_current_thread().enable_all().build().map_err(|_|"access_runtime_unavailable".into())
}
pub fn discover_blocking(locator:&str)->Result<Vec<String>>{runtime()?.block_on(discover(locator))}
pub fn list_blocking(locator:&str,allow_private:bool)->Result<Value>{runtime()?.block_on(list_source(locator,allow_private))}
pub fn read_blocking(locator:&str,cap:usize,allow_private:bool)->Result<Vec<u8>>{runtime()?.block_on(read_source(locator,cap,allow_private))}
pub fn report_bytes(bytes:&[u8])->Value{json!({"bytes":bytes.len(),"sha256":hex::encode(Sha256::digest(bytes))})}
