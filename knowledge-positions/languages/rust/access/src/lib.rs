//! Shared provider access, independent of MCP, parser, emitter and storage.
//! Native OpenDAL operators are exposed directly. GitHub snapshot access uses
//! the existing owner-authenticated gh capability, since the OpenDAL GitHub
//! backend does not select an immutable commit.
mod cli_reader;
use cli_reader::read_command;
use opendal::{
    services::{Dropbox, Fs, Gdrive, Github, Http},
    Operator,
};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::{fs::OpenOptions, io::Read, path::{Path, PathBuf}, time::Duration};

pub type Result<T> = std::result::Result<T, String>;
const CAP: usize = 64 * 1024 * 1024;
const TIME: Duration = Duration::from_secs(30);
fn op_error(e: opendal::Error) -> String {
    format!("native_provider_{:?}", e.kind())
}
fn sha(s: &Value) -> Result<&str> {
    s.as_str()
        .filter(|s| s.len() == 40 && s.bytes().all(|b| b.is_ascii_hexdigit()))
        .ok_or_else(|| "invalid_git_object_identity".into())
}
fn safe_name(s: &str) -> bool {
    !s.is_empty()
        && s != "."
        && s != ".."
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
}
pub fn segment(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}
pub fn github_repository(url: &str) -> Option<(&str, &str)> {
    let rest = url
        .strip_prefix("https://github.com/")?
        .trim_end_matches('/');
    let (owner, repo) = rest.split_once('/')?;
    let repo = repo.strip_suffix(".git").unwrap_or(repo);
    (safe_name(owner) && safe_name(repo)).then_some((owner, repo))
}
/// Public access to the same GitHub API, only when gh is not installed or logged in.
/// No alternate source, redirects, credential copying, or permission-error fallback.
fn public_github(endpoint: &str, raw: bool, cap: usize) -> Result<Vec<u8>> {
    let tls = ureq::tls::TlsConfig::builder()
        .root_certs(ureq::tls::RootCerts::PlatformVerifier)
        .build();
    let mut builder = ureq::Agent::config_builder()
        .tls_config(tls)
        .timeout_global(Some(TIME))
        .max_redirects(0)
        .http_status_as_error(false);
    if let Ok(proxy) = std::env::var("HTTPS_PROXY").or_else(|_| std::env::var("https_proxy")) {
        builder = builder.proxy(Some(
            ureq::Proxy::new(&proxy).map_err(|_| "invalid_https_proxy")?,
        ));
    }
    let config = builder.build();
    let agent: ureq::Agent = config.into();
    let mut resp = agent
        .get(format!("https://api.github.com/{endpoint}"))
        .header("User-Agent", "JITK-Universal-Access")
        .header(
            "Accept",
            if raw {
                "application/vnd.github.raw+json"
            } else {
                "application/vnd.github+json"
            },
        )
        .call()
        .map_err(|_| "github_public_network_error")?;
    let status = resp.status().as_u16();
    tracing::debug!(
        provider = "github",
        transport = "public_api",
        http_status = status
    );
    if status != 200 {
        return Err(format!("github_public_http_{status}"));
    }
    let mut bytes = Vec::new();
    resp.body_mut()
        .as_reader()
        .take(cap as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| "source_response_incomplete")?;
    if bytes.len() > cap {
        return Err("source_too_large".into());
    }
    Ok(bytes)
}
fn gh(endpoint: &str, raw: bool, cap: usize) -> Result<Vec<u8>> {
    let argv = [
        "gh",
        "api",
        "--method",
        "GET",
        "--hostname",
        "github.com",
        "-H",
        if raw {
            "Accept: application/vnd.github.raw+json"
        } else {
            "Accept: application/vnd.github+json"
        },
        endpoint,
    ]
    .map(str::to_owned);
    let result = read_command(&argv, cap, TIME);
    tracing::debug!(provider="github", transport="owner_cli", outcome=if result.is_ok(){"completed"}else{"failed"}, reason=?result.as_ref().err());
    match result {
        Ok(bytes) => Ok(bytes),
        Err(
            cli_reader::AccessError::LoginRequired | cli_reader::AccessError::MissingExecutable,
        ) => public_github(endpoint, raw, cap),
        Err(e) => Err(e.reason().to_owned()),
    }
}
fn api(endpoint: &str) -> Result<Value> {
    serde_json::from_slice(&gh(endpoint, false, CAP)?).map_err(|_| "invalid_github_response".into())
}
fn metadata(owner: &str, repo: &str, allow_private: bool) -> Result<Value> {
    if !safe_name(owner) || !safe_name(repo) {
        return Err("invalid_github_repository".into());
    }
    let meta = api(&format!("repos/{owner}/{repo}"))?;
    // Public metadata is safe to use with the existing CLI login. A private
    // repository requires the caller's explicit owner-controlled authorization.
    if meta["private"].as_bool() != Some(false) && !allow_private {
        return Err("private_github_access_not_authorized".into());
    }
    Ok(meta)
}
/// Immutable default-branch snapshot. One recursive tree request, not one API
/// call per directory. An incomplete tree fails explicitly.
pub fn github_snapshot(
    owner: &str,
    repo: &str,
    allow_private: bool,
) -> Result<(Vec<String>, Vec<Value>, String)> {
    let meta = metadata(owner, repo, allow_private)?;
    let branch = meta["default_branch"]
        .as_str()
        .filter(|s| !s.is_empty())
        .ok_or("missing_default_branch")?;
    let base = format!("repos/{owner}/{repo}");
    let commit = api(&format!("{base}/commits/{}", segment(branch)))?;
    let revision = sha(&commit["sha"])?.to_string();
    let root = sha(&commit["commit"]["tree"]["sha"])?;
    let tree = api(&format!("{base}/git/trees/{root}?recursive=1"))?;
    if tree["truncated"].as_bool() != Some(false) {
        return Err("incomplete_github_tree".into());
    }
    let mut files = Vec::new();
    let mut omitted = Vec::new();
    for entry in tree["tree"].as_array().ok_or("missing_tree")? {
        let path = entry["path"]
            .as_str()
            .filter(|p| {
                p.split('/')
                    .all(|s| !s.is_empty() && s != "." && s != ".." && !s.contains('\\'))
            })
            .ok_or("invalid_tree_path")?;
        let encoded = path.split('/').map(segment).collect::<Vec<_>>().join("/");
        match (entry["type"].as_str(),entry["mode"].as_str()){
            (Some("tree"),Some("040000"))=>{},
            (Some("blob"),Some("100644"|"100755"))=>{sha(&entry["sha"])?;files.push(format!("https://raw.githubusercontent.com/{owner}/{repo}/{revision}/{encoded}"));},
            _=>omitted.push(json!({"path":path,"type":entry["type"],"mode":entry["mode"],"reason":"not a regular repository file"})),
        }
    }
    files.sort();
    files.dedup();
    tracing::info!(
        provider = "github",
        phase = "snapshot_discovered",
        files = files.len(),
        omitted = omitted.len()
    );
    Ok((files, omitted, revision))
}
fn valid_segment(s: &str) -> bool {
    // Require the canonical encoding produced by segment; do not accept encoded
    // slash, dot traversal, invalid UTF-8, query, or alternate locator syntax.
    let mut bytes = Vec::new();
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' {
            if i + 2 >= b.len() {
                return false;
            }
            let Ok(h) = std::str::from_utf8(&b[i + 1..i + 3]) else {
                return false;
            };
            let Ok(v) = u8::from_str_radix(h, 16) else {
                return false;
            };
            bytes.push(v);
            i += 3;
        } else {
            bytes.push(b[i]);
            i += 1;
        }
    }
    let Ok(decoded) = std::str::from_utf8(&bytes) else {
        return false;
    };
    !decoded.is_empty()
        && decoded != "."
        && decoded != ".."
        && !decoded.contains('/')
        && !decoded.contains('\\')
        && !decoded.chars().any(char::is_control)
        && segment(decoded) == s
}
pub fn pinned_github(url: &str) -> bool {
    let Some(rest) = url.strip_prefix("https://raw.githubusercontent.com/") else {
        return false;
    };
    let mut p = rest.splitn(4, '/');
    let (Some(owner), Some(repo), Some(rev), Some(file)) = (p.next(), p.next(), p.next(), p.next())
    else {
        return false;
    };
    safe_name(owner)
        && safe_name(repo)
        && rev.len() == 40
        && rev.bytes().all(|b| b.is_ascii_hexdigit())
        && file.split('/').all(valid_segment)
}
/// Exact original bytes via GitHub Contents API at the pinned commit, with
/// identity/size verification. No branch fallback, no local replica.
pub fn read_pinned_github(url: &str, cap: usize, allow_private: bool) -> Result<Vec<u8>> {
    if !pinned_github(url) || cap == 0 || cap > CAP {
        return Err("invalid_source_locator_or_limit".into());
    }
    let p = url
        .strip_prefix("https://raw.githubusercontent.com/")
        .unwrap()
        .splitn(4, '/')
        .collect::<Vec<_>>();
    metadata(p[0], p[1], allow_private)?;
    let endpoint = format!("repos/{}/{}/contents/{}?ref={}", p[0], p[1], p[3], p[2]);
    let meta = api(&endpoint)?;
    if meta["type"].as_str() != Some("file")
        || meta["path"]
            .as_str()
            .map(|s| s.split('/').map(segment).collect::<Vec<_>>().join("/"))
            .as_deref()
            != Some(p[3])
    {
        return Err("github_original_identity_mismatch".into());
    }
    let size = meta["size"].as_u64().ok_or("github_size_missing")?;
    if size > cap as u64 {
        return Err("source_too_large".into());
    }
    let blob = sha(&meta["sha"])?;
    let raw = gh(
        &format!("repos/{}/{}/git/blobs/{blob}", p[0], p[1]),
        true,
        cap,
    )?;
    if raw.len() as u64 != size {
        return Err("source_response_incomplete".into());
    }
    let mut h = sha1::Sha1::new();
    h.update(format!("blob {}\0", raw.len()).as_bytes());
    h.update(&raw);
    if hex::encode(h.finalize()) != blob {
        return Err("github_blob_integrity_mismatch".into());
    }
    Ok(raw)
}
/// The underlying operator is returned, not restricted to a custom wrapper.
pub fn local(root: &str) -> Result<Operator> {
    Operator::new(Fs::default().root(root)).map_err(op_error)
}
pub fn http(endpoint: &str) -> Result<Operator> {
    Operator::new(Http::default().endpoint(endpoint)).map_err(op_error)
}
pub fn github_operator(owner: &str, repo: &str, token: &str) -> Result<Operator> {
    Operator::new(Github::default().owner(owner).repo(repo).token(token)).map_err(op_error)
}
/// Existing QDev keyring uses service=name and account=name. The native macOS
/// client reads that exact item; no new store, Python runtime or secret logging.
fn credential(name: &str) -> Option<String> {
    if let Ok(v) = std::env::var(name) {
        if !v.trim().is_empty() { return Some(v); }
    }
    #[cfg(target_os = "macos")]
    {
        let argv = ["/usr/bin/security", "find-generic-password", "-s", name, "-a", name, "-w"].map(str::to_owned);
        if let Ok(raw) = read_command(&argv, 16384, Duration::from_secs(5)) {
            if let Ok(v) = String::from_utf8(raw) {
                let v = v.trim_end_matches(['\r','\n']);
                if !v.is_empty() { return Some(v.to_owned()); }
            }
        }
    }
    None
}
pub fn gdrive(root: &str) -> Result<Operator> {
    // OpenDAL's Google credential provider handles existing ADC, tokens and refresh.
    // The default requested scope is explicitly read-only.
    let mut b = Gdrive::default()
        .root(root)
        .scope("https://www.googleapis.com/auth/drive.readonly");
    if let Some(t) = credential("JITK_GDRIVE_ACCESS_TOKEN") {
        b = b.access_token(&t);
    } else if let Some(refresh) = credential("JITK_GDRIVE_REFRESH_TOKEN") {
        let client =
            credential("JITK_GDRIVE_CLIENT_ID").ok_or("gdrive_client_id_missing")?;
        let secret = credential("JITK_GDRIVE_CLIENT_SECRET").ok_or("gdrive_client_secret_missing")?;
        b = b
            .refresh_token(&refresh)
            .client_id(&client)
            .client_secret(&secret);
    }
    Operator::new(b).map_err(op_error)
}
pub fn dropbox(root: &str, credentials: &Path) -> Result<Operator> {
    if let Some(token) = credential("JITK_DROPBOX_ACCESS_TOKEN") {
        return Operator::new(Dropbox::default().root(root).access_token(&token)).map_err(op_error);
    }
    if let Some(refresh) = credential("JITK_DROPBOX_REFRESH_TOKEN") {
        let id = credential("JITK_DROPBOX_CLIENT_ID").ok_or("dropbox_client_id_missing")?;
        let secret = credential("JITK_DROPBOX_CLIENT_SECRET").ok_or("dropbox_client_secret_missing")?;
        return Operator::new(Dropbox::default().root(root).refresh_token(&refresh).client_id(&id).client_secret(&secret)).map_err(op_error);
    }
    // Existing account-wide owner grant. Do not expand legacy per-file grants.
    let f = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(credentials)
        .map_err(|_| "dropbox_read_access_unconfigured")?;
    let m = f
        .metadata()
        .map_err(|_| "dropbox_read_access_unconfigured")?;
    if !m.is_file()
        || m.uid() != unsafe { libc::geteuid() }
        || m.mode() & 0o077 != 0
        || m.len() > 16384
    {
        return Err("dropbox_read_access_unconfigured".into());
    }
    let cfg: Value =
        serde_json::from_reader(f.take(16385)).map_err(|_| "dropbox_read_access_unconfigured")?;
    if cfg["access_scope"].as_str() != Some("account") {
        return Err("dropbox_account_access_not_authorized".into());
    }
    let mut b = Dropbox::default().root(root);
    if let Some(t) = cfg["access_token"].as_str() {
        b = b.access_token(t);
    } else {
        b = b
            .refresh_token(
                cfg["refresh_token"]
                    .as_str()
                    .ok_or("dropbox_refresh_token_missing")?,
            )
            .client_id(cfg["app_key"].as_str().ok_or("dropbox_client_id_missing")?)
            .client_secret(
                cfg["app_secret"]
                    .as_str()
                    .ok_or("dropbox_client_secret_missing")?,
            );
    }
    Operator::new(b).map_err(op_error)
}
pub async fn list(op: &Operator, path: &str) -> Result<Vec<Value>> {
    let entries = tokio::time::timeout(TIME, async { op.list_with(path).recursive(true).await })
        .await
        .map_err(|_| "source_request_timeout")?
        .map_err(op_error)?;
    Ok(entries.into_iter().map(|e|json!({"path":e.path(),"kind":if e.metadata().is_dir(){"directory"}else{"file"},"size":e.metadata().content_length(),"etag":e.metadata().etag()})).collect())
}
pub async fn read(op: &Operator, path: &str, cap: usize) -> Result<Vec<u8>> {
    if cap == 0 || cap > CAP {
        return Err("invalid_source_limit".into());
    }
    let v = tokio::time::timeout(TIME, async {
        let m = op.stat(path).await.map_err(op_error)?;
        let size = m.content_length();
        if size > cap as u64 {
            return Err("source_too_large".into());
        }
        if size == 0 {
            return Ok(Vec::new());
        }
        let v = op.read_with(path).range(0..size).await.map_err(op_error)?;
        if v.len() as u64 != size {
            return Err("source_response_incomplete".into());
        }
        Ok::<Vec<u8>, String>(v.to_vec())
    })
    .await
    .map_err(|_| "source_request_timeout")??;
    if v.len() > cap {
        return Err("source_too_large".into());
    }
    Ok(v)
}
pub fn report_bytes(bytes: &[u8]) -> Value {
    json!({"bytes":bytes.len(),"sha256":hex::encode(Sha256::digest(bytes))})
}

/// Shared locator routing; credentials stay inside native provider operators.
fn dropbox_credentials() -> Result<PathBuf> {
    if let Some(home) = std::env::var_os("JITK_HOME") {
        return Ok(PathBuf::from(home).join("dropbox-read.json"));
    }
    Ok(
        PathBuf::from(std::env::var_os("HOME").ok_or("owner_home_unavailable")?)
            .join("jitk/jit-ladybug/dropbox-read.json"),
    )
}
pub fn provider_path(locator: &str) -> Result<(opendal::Operator, String)> {
    for (prefix, provider) in [("dropbox:///", "dropbox"), ("gdrive:///", "gdrive")] {
        if let Some(path) = locator.strip_prefix(prefix) {
            if path
                .split('/')
                .any(|part| part == ".." || part == "." || part.contains('\\'))
            {
                return Err("invalid_source_path".into());
            }
            let op = if provider == "dropbox" {
                dropbox("/", &dropbox_credentials()?)?
            } else {
                gdrive("/")?
            };
            return Ok((
                op,
                if path.is_empty() {
                    "/".into()
                } else {
                    path.into()
                },
            ));
        }
    }
    if let Some(path) = locator.strip_prefix("file://") {
        let p = Path::new(path);
        if !p.is_absolute() {
            return Err("absolute_file_path_required".into());
        }
        if p.is_dir() {
            return Ok((local(path)?, "/".into()));
        }
        let parent = p
            .parent()
            .and_then(Path::to_str)
            .ok_or("invalid_file_path")?;
        let name = p
            .file_name()
            .and_then(|s| s.to_str())
            .ok_or("invalid_file_path")?;
        return Ok((local(parent)?, name.into()));
    }
    Err("unsupported_source_locator".into())
}

pub async fn list_source(locator: &str, allow_private: bool) -> Result<Value> {
    if let Some((owner, repo)) = github_repository(locator) {
        let (files, omitted, revision) = github_snapshot(owner, repo, allow_private)?;
        return Ok(json!({"revision":revision,"files":files,"omitted":omitted}));
    }
    let (op, path) = provider_path(locator)?;
    let path = if path.ends_with('/') { path } else { format!("{path}/") };
    Ok(json!({"entries":list(&op,&path).await?}))
}
pub async fn read_source(locator: &str, cap: usize, allow_private: bool) -> Result<Vec<u8>> {
    if pinned_github(locator) {
        return read_pinned_github(locator, cap, allow_private);
    }
    let (op, path) = provider_path(locator)?;
    read(&op, &path, cap).await
}

pub fn handles_cloud(locator: &str) -> bool {
    locator.starts_with("dropbox:///") || locator.starts_with("gdrive:///")
}
pub fn collection(locator: &str) -> bool {
    github_repository(locator).is_some() || (handles_cloud(locator) && locator.ends_with('/'))
}
pub fn list_blocking(locator: &str, allow_private: bool) -> Result<Value> {
    tokio::runtime::Builder::new_current_thread().enable_all().build()
        .map_err(|_| "access_runtime_unavailable")?.block_on(list_source(locator, allow_private))
}
pub fn read_blocking(locator: &str, cap: usize, allow_private: bool) -> Result<Vec<u8>> {
    tokio::runtime::Builder::new_current_thread().enable_all().build()
        .map_err(|_| "access_runtime_unavailable")?.block_on(read_source(locator, cap, allow_private))
}
pub fn login_required(reason: &str) -> bool {
    matches!(reason, "native_provider_PermissionDenied" | "native_provider_ConfigInvalid" |
        "dropbox_read_access_unconfigured" | "dropbox_account_access_not_authorized" |
        "github_cli_login_required" | "github_public_http_401" | "github_access_denied" |
        "github_public_http_403" | "http_access_denied" | "login_required")
        || reason.ends_with("_token_missing") || reason.ends_with("_client_id_missing") || reason.ends_with("_client_secret_missing")
}
