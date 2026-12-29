//! The one list of storages, and the one way of calling their MCP servers. Read and Write both use this.
//! Nothing here knows a store, an engine or a version: an entry of the list says how to reach a server and
//! what to call to write to it; the answer comes back as the server gave it.
//!
//! The list is a JSON file in the `mcpServers` shape that MCP clients use (`storages.example.json`):
//! `$JITK_STORAGES`, or else `$JITK_HOME/storages.json`. Login is by reference only: `headersHelper` (a
//! command that prints a JSON object of headers, as in Claude Code) or `tokenFile` (an owner-only file).
//!
//! The functions are synchronous and may be called from anywhere, also from within an async runtime.
use std::collections::{BTreeMap, HashMap};
use std::fmt;
use std::future::Future;
use std::path::PathBuf;
use std::sync::OnceLock;
use std::time::Duration;

use anyhow::{anyhow, bail, ensure, Context, Result};
use rmcp::model::{CallToolRequestParams, CallToolResponse};
use rmcp::service::{ClientInitializeError, RunningService, ServiceError};
use rmcp::transport::streamable_http_client::{StreamableHttpClientTransport, StreamableHttpClientTransportConfig};
use rmcp::transport::TokioChildProcess;
use rmcp::{RoleClient, ServiceExt};
use serde::Deserialize;
use serde_json::{Map, Value};

/// The largest answer taken from a storage.
const REPLY_BYTES: usize = 32 << 20;
/// An entry's `timeout`, in milliseconds, replaces this.
const TIMEOUT_MS: u64 = 60_000;
/// As long as Claude Code gives a `headersHelper`.
const HELPER_TIMEOUT: Duration = Duration::from_secs(10);

/// One entry of the list.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Storage {
    /// Accepted as MCP clients write it; `url` or `command` decides.
    #[serde(rename = "type")]
    _transport: Option<String>,
    pub url: Option<String>,
    pub command: Option<String>,
    #[serde(default)]
    pub args: Vec<String>,
    #[serde(default)]
    pub env: BTreeMap<String, String>,
    pub cwd: Option<String>,
    #[serde(default)]
    pub headers: BTreeMap<String, String>,
    pub headers_helper: Option<String>,
    pub token_file: Option<String>,
    pub timeout: Option<u64>,
    /// Read tools the host allows although the server does not mark them read-only.
    #[serde(default)]
    pub read_tools: Vec<String>,
    pub write: Option<Write>,
    pub retire: Option<Retire>,
}

/// How to retire one position (logical retirement, never deletion; see core/lifecycle.md): a tool of the
/// store with its arguments, in the store's own language. `$id` as a whole string is the id as a value
/// (a query parameter); `${id}` inside a string is for a tool that takes query text only.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Retire {
    pub tool: String,
    #[serde(default)]
    pub arguments: Map<String, Value>,
    /// A read that names the id only when it is retired, for a tool whose own answer does not.
    pub confirm: Option<Confirm>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Confirm {
    pub tool: String,
    #[serde(default)]
    pub arguments: Map<String, Value>,
}

/// How the one shared Write implementation persists emitted records through the storage MCP.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Write {
    pub records: Option<String>,
    /// Added to every call.
    #[serde(default)]
    pub arguments: Map<String, Value>,
    /// What one request to the server may hold.
    pub request_bytes: Option<usize>,
    /// What the writer calls, with what, in the store's own language, and how to read answers.
    pub statements: Option<Value>,
}

/// `Refused`: nothing ran. `Unknown`: the request may have run, and it is never sent again.
#[derive(Debug)]
pub enum Error {
    Refused(String),
    Unknown(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self { Error::Refused(e) | Error::Unknown(e) => f.write_str(e) }
    }
}
impl std::error::Error for Error {}

pub fn list_path() -> PathBuf {
    let set = |name| std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from);
    set("JITK_STORAGES").unwrap_or_else(|| set("JITK_HOME").unwrap_or_else(|| home("~/jitk/jit-ladybug")).join("storages.json"))
}

fn home(path: &str) -> PathBuf {
    match (path.strip_prefix("~/"), std::env::var_os("HOME")) {
        (Some(rest), Some(home)) => PathBuf::from(home).join(rest),
        _ => PathBuf::from(path),
    }
}

/// The named entry of the list.
pub fn storage(name: &str) -> Result<Storage> {
    let path = list_path();
    let text = std::fs::read_to_string(&path).with_context(|| format!("no storage list at {}", path.display()))?;
    let mut list: Value = serde_json::from_str(&text).with_context(|| format!("storage list {} is not JSON", path.display()))?;
    let servers = list["mcpServers"].as_object_mut().with_context(|| format!("storage list {} has no mcpServers object", path.display()))?;
    let known = servers.keys().cloned().collect::<Vec<_>>().join(", ");
    let entry = servers.remove(name).with_context(|| format!("no storage named {name} in {} (it has: {known})", path.display()))?;
    serde_json::from_value(entry).with_context(|| format!("storage {name} in {}", path.display()))
}

/// `template` with every string that is exactly `$name` replaced by what `value` gives for `name`, and
/// `${name}` inside a longer string by its text. An unknown `$name` is an error; an unknown `${name}` stays.
/// What is put in is not looked at again. There is no other substitution.
pub fn fill(template: &Value, value: &mut dyn FnMut(&str) -> Result<Option<Value>>) -> Result<Value> {
    Ok(match template {
        Value::String(s) => match s.strip_prefix('$').filter(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')) {
            Some(name) => match value(name)? { Some(v) => v, None => bail!("unknown placeholder {s}") },
            None => {
                let (mut out, mut rest) = (String::new(), s.as_str());
                while let Some(at) = rest.find("${") {
                    out.push_str(&rest[..at]);
                    let tail = &rest[at + 2..];
                    match tail.find('}').map(|end| (end, value(&tail[..end]))) {
                        Some((end, found)) => match found? {
                            Some(v) => { match v { Value::String(t) => out.push_str(&t), other => out.push_str(&other.to_string()) } rest = &tail[end + 1..]; }
                            None => { out.push_str("${"); rest = tail; }
                        },
                        None => { out.push_str("${"); rest = tail; }
                    }
                }
                out.push_str(rest);
                Value::String(out)
            }
        },
        Value::Array(items) => Value::Array(items.iter().map(|v| fill(v, value)).collect::<Result<_>>()?),
        Value::Object(map) => Value::Object(map.iter().map(|(k, v)| Ok((k.clone(), fill(v, value)?))).collect::<Result<_>>()?),
        other => other.clone(),
    })
}

fn runtime() -> &'static tokio::runtime::Runtime {
    static RUNTIME: OnceLock<tokio::runtime::Runtime> = OnceLock::new();
    RUNTIME.get_or_init(|| tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build().expect("threads for MCP calls"))
}

/// Runs `future` on this module's own threads and waits for it, so that a caller may be async or not.
fn wait<T: Send + 'static>(future: impl Future<Output = T> + Send + 'static) -> T {
    let (send, receive) = std::sync::mpsc::sync_channel(1);
    runtime().spawn(async move { let _ = send.send(future.await); });
    receive.recv().expect("the MCP call stopped without an answer")
}

/// One initialized connection to a storage's MCP server. It may be shared between threads.
pub struct Session {
    pub name: String,
    pub storage: Storage,
    service: Option<RunningService<RoleClient, ()>>,
}

impl Session {
    pub fn open(name: &str) -> Result<Session, Error> {
        let refused = |e: anyhow::Error| Error::Refused(format!("storage {name}: {e:#}"));
        let storage = storage(name).map_err(|e| Error::Refused(format!("{e:#}")))?;
        let (label, entry) = (name.to_owned(), storage.clone());
        let limit = Duration::from_millis(storage.timeout.unwrap_or(TIMEOUT_MS));
        let service = wait(async move {
            tokio::time::timeout(limit, connect(&label, &entry)).await.map_err(|_| anyhow!("its MCP server did not answer within {limit:?}"))?
        }).map_err(refused)?;
        Ok(Session { name: name.to_owned(), storage, service: Some(service) })
    }

    /// One request, sent once, within the entry's time limit.
    fn request<T, F>(&self, what: &str, send: impl FnOnce(rmcp::service::Peer<RoleClient>) -> F) -> Result<T, Error>
    where T: Send + 'static, F: Future<Output = Result<T, ServiceError>> + Send + 'static {
        let limit = Duration::from_millis(self.storage.timeout.unwrap_or(TIMEOUT_MS));
        let future = send(self.service.as_ref().expect("open until dropped").peer().clone());
        let context = format!("storage {}: {what}", self.name);
        match wait(async move { tokio::time::timeout(limit, future).await }) {
            Ok(Ok(value)) => Ok(value),
            Err(_) => Err(Error::Unknown(format!("{context}: no answer within {limit:?}"))),
            Ok(Err(e)) => {
                // Refused before any tool ran only when the server says so in the protocol; anything
                // else may have run. A refused login already fails at `open`.
                let refused = match &e {
                    ServiceError::McpError(m) => matches!(m.code.0, -32700 | -32602..=-32600),
                    _ => false,
                };
                let text = format!("{context}: {e}");
                Err(if refused { Error::Refused(text) } else { Error::Unknown(text) })
            }
        }
    }

    /// The server's tools, as it lists them.
    pub fn tools(&self) -> Result<Vec<Value>, Error> {
        let tools = self.request("tools/list", |peer| async move { peer.list_all_tools().await })?;
        tools.iter().map(|t| serde_json::to_value(t).map_err(|e| Error::Refused(e.to_string()))).collect()
    }

    /// One `tools/call`; the server's result, also when it says `isError`.
    pub fn call(&self, tool: &str, arguments: Value) -> Result<Value, Error> {
        let Value::Object(arguments) = arguments else { return Err(Error::Refused(format!("{tool}: arguments must be an object"))) };
        let params = CallToolRequestParams::new(tool.to_owned()).with_arguments(arguments);
        // `call_tool_once`: no follow-up round sends the call again.
        let reply = self.request(tool, |peer| async move { peer.call_tool_once(params).await })?;
        let CallToolResponse::Complete(result) = reply else { return Err(Error::Unknown(format!("storage {}: {tool}: the server asked for more input or started a task; neither is supported", self.name))) };
        serde_json::to_value(result).map_err(|e| Error::Unknown(e.to_string()))
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        if let Some(service) = self.service.take() {
            let _ = wait(async move { tokio::time::timeout(Duration::from_secs(5), service.cancel()).await.map(|_| ()) });
        }
    }
}

async fn connect(name: &str, storage: &Storage) -> Result<RunningService<RoleClient, ()>> {
    match (&storage.url, &storage.command) {
        (Some(url), None) => {
            let parsed = reqwest::Url::parse(url).map_err(|_| anyhow!("url is not an address"))?;
            ensure!(matches!(parsed.scheme(), "http" | "https") && parsed.username().is_empty() && parsed.password().is_none() && parsed.query().is_none() && parsed.fragment().is_none(),
                "url must be an HTTP(S) MCP endpoint without credentials, query or fragment");
            let mut config = StreamableHttpClientTransportConfig::with_uri(url.as_str())
                .custom_headers(headers(name, url, storage).await?)
                // A lost session would otherwise be opened again and the request sent a second time.
                .reinit_on_expired_session(false)
                .max_json_response_size(REPLY_BYTES);
            config.max_sse_event_size = REPLY_BYTES;
            // No redirect is followed: credentials and writes go to the listed address only.
            let client = reqwest::Client::builder().redirect(reqwest::redirect::Policy::none()).build()?;
            ().serve(StreamableHttpClientTransport::with_client(client, config)).await.map_err(|e| anyhow!("cannot connect to its MCP server at {url}: {}", cause(e)))
        }
        (None, Some(command)) => {
            let mut process = tokio::process::Command::new(home(command));
            process.args(storage.args.iter().map(|a| home(a))).envs(&storage.env).kill_on_drop(true);
            if let Some(cwd) = &storage.cwd { process.current_dir(home(cwd)); }
            let (transport, _) = TokioChildProcess::builder(process).max_line_length(REPLY_BYTES).spawn().with_context(|| format!("cannot start {command}"))?;
            ().serve(transport).await.map_err(|e| anyhow!("cannot connect to the MCP server {command}: {}", cause(e)))
        }
        _ => bail!("the entry needs url or command, not both"),
    }
}

/// Why a connection failed, without the SDK's type names.
fn cause(e: ClientInitializeError) -> String {
    let ClientInitializeError::TransportError { error, .. } = e else { return e.to_string() };
    let mut inner: &dyn std::error::Error = error.error.as_ref();
    let mut text = inner.to_string();
    while let Some(next) = inner.source() {
        inner = next;
        // Not every error repeats its cause in its own words.
        if !text.contains(&next.to_string()) { text = format!("{text}: {next}") }
    }
    text
}

/// The entry's headers and its login. Secrets are never part of an error.
async fn headers<H, V>(name: &str, url: &str, storage: &Storage) -> Result<HashMap<H, V>>
where H: std::str::FromStr + std::hash::Hash + Eq, V: std::str::FromStr {
    const RESERVED: [&str; 6] = ["host", "content-length", "content-type", "accept", "mcp-protocol-version", "mcp-session-id"];
    let mut all = storage.headers.clone();
    ensure!(!all.keys().any(|k| k.eq_ignore_ascii_case("authorization")), "the list holds no secrets: use headersHelper or tokenFile for Authorization");
    ensure!(storage.headers_helper.is_none() || storage.token_file.is_none(), "give headersHelper or tokenFile, not both");
    if let Some(path) = &storage.token_file {
        all.insert("Authorization".into(), format!("Bearer {}", token(path)?));
    }
    if let Some(command) = &storage.headers_helper {
        let output = tokio::process::Command::new("/bin/sh").arg("-c").arg(command)
            .env("CLAUDE_CODE_MCP_SERVER_NAME", name).env("CLAUDE_CODE_MCP_SERVER_URL", url)
            .stdin(std::process::Stdio::null()).kill_on_drop(true).output();
        let output = tokio::time::timeout(HELPER_TIMEOUT, output).await.map_err(|_| anyhow!("headersHelper did not finish within {HELPER_TIMEOUT:?}"))??;
        ensure!(output.status.success(), "headersHelper failed: {}", output.status);
        let printed: BTreeMap<String, String> = serde_json::from_slice(&output.stdout).map_err(|_| anyhow!("headersHelper must print a JSON object of string headers"))?;
        all.extend(printed);
    }
    all.into_iter().map(|(k, v)| {
        ensure!(!RESERVED.contains(&k.to_ascii_lowercase().as_str()), "header {k} is set by the MCP client");
        let value = v.parse().map_err(|_| anyhow!("header {k} has an invalid value"))?;
        Ok((k.to_ascii_lowercase().parse().map_err(|_| anyhow!("invalid header name {k}"))?, value))
    }).collect()
}

/// An existing owner-managed credential; it is never copied into the list.
fn token(path: &str) -> Result<String> {
    use std::io::Read;
    use std::os::unix::fs::{MetadataExt, OpenOptionsExt, PermissionsExt};
    let file = std::fs::OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW).open(home(path)).context("cannot open tokenFile")?;
    let metadata = file.metadata().context("cannot examine tokenFile")?;
    // SAFETY: getuid has no preconditions and cannot fail.
    ensure!(metadata.is_file() && metadata.uid() == unsafe { libc::getuid() } && metadata.permissions().mode() & 0o077 == 0 && metadata.len() <= 4096,
        "tokenFile must be an owner-only regular file");
    let mut token = String::new();
    file.take(4096).read_to_string(&mut token).context("cannot read tokenFile")?;
    let token = token.trim();
    ensure!(!token.is_empty() && !token.contains(['\r', '\n']), "tokenFile does not hold one token");
    Ok(token.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn write_accepts_records_not_a_source_location_tool() {
        let legacy = json!({"tool": "scan_ladybug", "arguments": {"sources": ["$location"]}});
        assert!(serde_json::from_value::<Write>(legacy).is_err());
        let records = json!({"records": "KnowledgeItem", "statements": {}});
        assert!(serde_json::from_value::<Write>(records).is_ok());
    }

    #[test]
    fn only_a_whole_string_is_replaced() {
        let template = json!({"sources": ["$location"], "note": "at $location", "n": 1});
        let filled = fill(&template, &mut |name| Ok((name == "location").then(|| "/a".into()))).unwrap();
        assert_eq!(filled, json!({"sources": ["/a"], "note": "at $location", "n": 1}));
        assert!(fill(&json!("$other"), &mut |_| Ok(None)).is_err());
    }
}
