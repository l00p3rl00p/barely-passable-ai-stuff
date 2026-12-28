//! Transports and lifecycle, on the official Rust MCP SDK (rmcp) transports.
//!
//! Lifecycle independence (user requirement, SDF lifecycle/maintenance): the owner never
//! depends on its clients. On SIGTERM/SIGINT it stops accepting requests, lets in-flight
//! requests finish for at most DRAIN_SECONDS, then closes the database and exits —
//! whether or not a gateway or proxy still holds a connection open.
//! The owner serves rmcp's Streamable HTTP in stateless JSON mode; the bearer/binding check and
//! the drain refusal are an axum middleware in front of it.
//! The stdio proxy holds no session: each JSON-RPC message is an independent loopback
//! POST, so an owner restart is a temporary `unavailable` answer, not a dead client.
use axum::extract::State;
use axum::response::IntoResponse;
use serde_json::{json, Value as J};
use std::io::{BufRead, Read, Write};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::mcp::{IdleMcp, Server};

pub const DRAIN_SECONDS: u64 = 10;

/// Owner-only bearer token file (shared_service.token_for), created once atomically.
pub fn token(db: &std::path::Path, create: bool) -> Result<String, String> {
    use std::os::unix::fs::{MetadataExt, OpenOptionsExt, PermissionsExt};
    let path = std::path::PathBuf::from(format!("{}.mcp-token", db.display()));
    if create && !path.exists() {
        let mut raw = [0u8; 48];
        std::fs::File::open("/dev/urandom").and_then(|mut f| f.read_exact(&mut raw)).map_err(|e| e.to_string())?;
        let t: String = raw.iter().map(|b| b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_"[(*b & 63) as usize] as char).collect();
        let staging = path.with_extension(format!("token-{}", std::process::id()));
        let mut f = std::fs::OpenOptions::new().write(true).create_new(true).mode(0o600).open(&staging).map_err(|e| e.to_string())?;
        f.write_all(format!("{t}\n").as_bytes()).and_then(|_| f.sync_all()).map_err(|e| e.to_string())?;
        let _ = std::fs::hard_link(&staging, &path);
        let _ = std::fs::remove_file(&staging);
    }
    let m = std::fs::symlink_metadata(&path).map_err(|_| "Shared MCP token missing".to_string())?;
    if !m.is_file() || m.uid() != unsafe { libc::getuid() } || m.permissions().mode() & 0o077 != 0 { return Err("Shared MCP token must be an owner-only regular file".into()) }
    let t = std::fs::read_to_string(&path).map_err(|e| e.to_string())?.trim().to_string();
    if t.len() < 32 || t.len() >= 256 || !t.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_') { return Err("Invalid shared MCP token".into()) }
    Ok(t)
}

/// One tokio runtime per process: rmcp is async; lbug work goes to the blocking pool.
fn runtime() -> std::io::Result<tokio::runtime::Runtime> {
    tokio::runtime::Builder::new_multi_thread().enable_all().build()
}

/// MCP over stdio via rmcp's stdio transport (newline-delimited JSON-RPC).
pub fn serve_stdio(server: Server) -> Result<(), String> {
    use rmcp::ServiceExt;
    runtime().map_err(|e| e.to_string())?.block_on(async move {
        let handler = IdleMcp { path: server.ws.anchor().path.clone(), workspace: server.workspace, stdio: true, gate: Arc::new(tokio::sync::Mutex::new(())) };
        drop(server);
        let running = handler.serve(rmcp::transport::stdio()).await.map_err(|e| e.to_string())?;
        running.waiting().await.map(|_| ()).map_err(|e| e.to_string())
    })
}

/// Admission gate in front of rmcp's Streamable HTTP service: drain refusal, bearer token,
/// database binding, and the in-flight count the bounded drain waits on.
struct Gate { token: String, gateway: Option<String>, binding: String, draining: AtomicBool, inflight: AtomicUsize }

/// Decrements the in-flight count even if the request future is dropped (client went away).
struct Inflight(Arc<Gate>);
impl Drop for Inflight { fn drop(&mut self) { self.0.inflight.fetch_sub(1, Ordering::SeqCst); } }

async fn gate(State(g): State<Arc<Gate>>, req: axum::extract::Request, next: axum::middleware::Next) -> axum::response::Response {
    let reply = |code: u16, body: J| (axum::http::StatusCode::from_u16(code).unwrap(), axum::Json(body)).into_response();
    // Stopped accepting work: refuse at once (503), which the stdio proxy reports as
    // "temporarily unavailable"; a request never waits for the owner's exit.
    if g.draining.load(Ordering::SeqCst) { return reply(503, json!({"error": "JITK owner shutting down; retry shortly"})) }
    // Header checks in their own scope: no borrow of the request may live across the await.
    let refused = {
        let header = |n: &str| req.headers().get(n).and_then(|v| v.to_str().ok()).map(str::to_string);
        let auth = header("authorization");
        let allowed = |t: &String| auth.as_deref() == Some(&format!("Bearer {t}"));
        if !allowed(&g.token) && !g.gateway.as_ref().is_some_and(allowed) { Some((401, "unauthorized")) }
        // The binding is mandatory: a token alone never selects the database (spec :15 and :112 keep the
        // database-identity safeguard). A missing header is refused like a wrong one.
        else if header("x-jitk-database-binding").is_none() { Some((409, "database binding required: send X-JITK-Database-Binding for this owner's database")) }
        else if header("x-jitk-database-binding").as_deref() != Some(g.binding.as_str()) { Some((409, "database binding mismatch")) }
        else { None }
    };
    if let Some((code, why)) = refused { return reply(code, json!({"error": why})) }
    g.inflight.fetch_add(1, Ordering::SeqCst);
    let _guard = Inflight(g.clone());
    next.run(req).await
}

/// Loopback HTTP owner: rmcp Streamable HTTP at /mcp, stateless, JSON responses, with bounded drain.
pub fn serve_http(server: Server, port: u16, token: String, gateway: Option<String>) -> Result<(), String> {
    use rmcp::transport::streamable_http_server::{session::never::NeverSessionManager, StreamableHttpServerConfig, StreamableHttpService};
    let name = server.ws.anchor().name();
    let db_path = server.ws.anchor().path.clone();
    let anchor = server.ws.anchor().clone();
    let g = Arc::new(Gate { token, gateway, binding: server.ws.anchor().binding.clone(), draining: AtomicBool::new(false), inflight: AtomicUsize::new(0) });
    let handler = IdleMcp { path: db_path.clone(), workspace: server.workspace, stdio: false, gate: Arc::new(tokio::sync::Mutex::new(())) };
    // Hosted owner: automatic touch 1 after intake runs on its single background worker (lifecycle.md:70).
    crate::touch1::start();
    // Resume after a restart (review F5): positions a stopped or interrupted touch 1 left pending
    // are selected again; with nothing pending this run is a no-op.
    let resume = crate::touch1::schedule(&anchor, "owner_start", None);
    eprintln!("JITK touch 1 at start: {}", resume["state"]);
    // Automatic Refresh (lifecycle.md:110): at start, then daily.
    crate::refresh::start(db_path.clone(), server.workspace);
    drop(anchor);
    drop(server);
    let mut cfg = StreamableHttpServerConfig::default();
    cfg.legacy_session_mode = false; // stateless: every POST is independent, no session survives an owner restart to go stale
    cfg.json_response = true;        // plain application/json for request/response tools
    cfg.sse_keep_alive = None;
    cfg.max_request_body_bytes = 8 * 1024 * 1024;
    // Public reverse proxy (Tailscale Funnel): accept its exact Host name.
    if let Ok(host) = std::env::var("JITK_MCP_PUBLIC_HOST") {
        if host.is_empty() || !host.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-') {
            return Err("JITK_MCP_PUBLIC_HOST requires an exact DNS hostname".into());
        }
        cfg.allowed_hosts.push(host);
    }
    let mcp = StreamableHttpService::new(move || Ok(handler.clone()), Arc::new(NeverSessionManager::default()), cfg);
    let app = axum::Router::new().route_service("/mcp", mcp).route_layer(axum::middleware::from_fn_with_state(g.clone(), gate));
    runtime().map_err(|e| e.to_string())?.block_on(async move {
        use tokio::signal::unix::{signal, SignalKind};
        let (mut term, mut int) = (signal(SignalKind::terminate()).map_err(|e| e.to_string())?, signal(SignalKind::interrupt()).map_err(|e| e.to_string())?);
        let listener = tokio::net::TcpListener::bind(("127.0.0.1", port)).await.map_err(|e| e.to_string())?;
        // The listener keeps running through the drain so new requests get an immediate 503.
        tokio::spawn(async move { let _ = axum::serve(listener, app).await; });
        // Announce the endpoint so another workspace owner can route calls for this database here.
        let announced = announce(&db_path, port)?;
        eprintln!("JITK owner ready: {name} on 127.0.0.1:{port}");
        tokio::select! { _ = term.recv() => {}, _ = int.recv() => {} }
        g.draining.store(true, Ordering::SeqCst);
        eprintln!("JITK shutdown: draining {} in-flight request(s), at most {DRAIN_SECONDS}s", g.inflight.load(Ordering::SeqCst));
        let deadline = Instant::now() + Duration::from_secs(DRAIN_SECONDS);
        while g.inflight.load(Ordering::SeqCst) > 0 && Instant::now() < deadline { tokio::time::sleep(Duration::from_millis(50)).await }
        // Background touch 1 stops at its next transaction boundary inside the same window; the
        // writer lock is then held until exit, so no write transaction starts after the drain.
        let stopped = tokio::task::spawn_blocking(move || crate::touch1::stop(deadline)).await.unwrap_or(false);
        eprintln!("JITK shutdown: touch 1 {}", if stopped { "stopped at a transaction boundary" } else { "still writing at the deadline; its uncommitted transaction is not applied" });
        let left = g.inflight.load(Ordering::SeqCst);
        if left > 0 { eprintln!("JITK shutdown: {left} request(s) did not finish within the drain window; exiting; work still in flight is abandoned and an uncommitted native transaction is not applied") }
        let _ = std::fs::remove_file(&announced);
        eprintln!("JITK shutdown: listener closed; process exit releases the database and its lock");
        // Exit explicitly: open client connections and blocking-pool threads must not hold the process.
        std::process::exit(0)
    })
}

/// Why an owner POST produced no usable answer, and whether the owner may have run it.
/// `dispatched == false` only when the request provably never reached the owner's handler: the
/// connection was never established (refused, unresolvable, connect timeout), the local token
/// could not be read, or the owner's admission gate refused it (401/409/503, answered before any
/// tool runs). Every other failure (a reset or timeout after the request was sent, a lost or
/// unreadable answer, any other HTTP status) leaves the outcome unknown (native-ingestion.md:48,
/// docs/operational-mcp-template.md:78 "A lost reply is unknown, not a failure known to have no effect").
pub struct PostError { pub reason: String, pub dispatched: bool }

fn not_sent(e: &ureq::Error) -> bool {
    use ureq::Error as E;
    use ureq::Timeout as T;
    matches!(e, E::ConnectionFailed | E::HostNotFound | E::Timeout(T::Connect) | E::Timeout(T::Resolve))
        || matches!(e, E::Io(io) if matches!(io.kind(), std::io::ErrorKind::ConnectionRefused | std::io::ErrorKind::AddrNotAvailable))
}

/// One JSON-RPC message POSTed to a loopback owner with its token, the database binding and the
/// protocol headers (shared by the stdio proxy and cross-database routing). Any failure to reach
/// the owner or a non-success HTTP status is Err, classified by whether the owner may have run it.
pub fn owner_post(agent: &ureq::Agent, url: &str, db: &std::path::Path, binding: &str, msg: &J, line: &str, version: Option<&str>) -> Result<ureq::http::Response<ureq::Body>, PostError> {
    token(db, false).map_err(|reason| PostError { reason, dispatched: false }).and_then(|token| {
        let mut req = agent.post(url)
            .header("Authorization", &format!("Bearer {token}")).header("X-JITK-Database-Binding", binding)
            .header("Content-Type", "application/json").header("Accept", "application/json, text/event-stream");
        // 2026-07-28 clients send no initialize: the version is in each request's _meta, and
        // the owner requires the SEP-2243 standard headers (Mcp-Method, Mcp-Name), as rmcp's
        // own HTTP client sends them (rmcp transport/common/mcp_headers.rs; its builder is
        // crate-private, so the same rule is written here).
        let per_request = msg["params"]["_meta"]["io.modelcontextprotocol/protocolVersion"].as_str().map(str::to_string);
        if let Some(v) = per_request.as_deref().or(version) { req = req.header("MCP-Protocol-Version", v) }
        if per_request.as_deref().is_some_and(|v| v >= "2026-07-28") {
            if let Some(m) = msg["method"].as_str() {
                req = req.header("Mcp-Method", m);
                let key = match m { "tools/call" | "prompts/get" => "name", "resources/read" | "resources/subscribe" | "resources/unsubscribe" => "uri",
                    "tasks/get" | "tasks/update" | "tasks/cancel" => "taskId", _ => "" };
                if let Some(n) = msg["params"].get(key).and_then(J::as_str) {
                    // Plain when it is printable ASCII without edge whitespace, else the SEP-2243 base64 sentinel.
                    let plain = !n.is_empty() && n.bytes().all(|b| (0x21..0x7f).contains(&b) || b == b' ') && !n.starts_with(' ') && !n.ends_with(' ');
                    let value = if plain || n.is_empty() { n.to_string() } else { use base64::Engine; format!("=?base64?{}?=", base64::engine::general_purpose::STANDARD.encode(n)) };
                    req = req.header("Mcp-Name", &value);
                }
            }
        }
        match req.send(line) {
            Ok(r) if r.status().is_success() => Ok(r),
            // The admission gate's own refusals happen before any handler runs.
            Ok(r) if matches!(r.status().as_u16(), 401 | 409 | 503) => Err(PostError { reason: format!("HTTP {}", r.status().as_u16()), dispatched: false }),
            Ok(r) => Err(PostError { reason: format!("HTTP {}", r.status().as_u16()), dispatched: true }),
            Err(e) if not_sent(&e) => Err(PostError { reason: format!("not listening ({e})"), dispatched: false }),
            Err(e) => Err(PostError { reason: format!("connection lost after the request was sent ({e})"), dispatched: true }),
        }
    })
}

/// The loopback port a running owner of `db` announced (`<db>.mcp-endpoint`, owner-only, written
/// after the listener is bound, removed on exit). A file left by a dead owner is harmless: the
/// caller only uses it when the database lock is held, and verifies the binding in every answer.
pub fn endpoint(db: &std::path::Path) -> Option<u16> {
    use std::os::unix::fs::{MetadataExt, PermissionsExt};
    let path = std::path::PathBuf::from(format!("{}.mcp-endpoint", db.display()));
    let m = std::fs::symlink_metadata(&path).ok()?;
    if !m.is_file() || m.uid() != unsafe { libc::getuid() } || m.permissions().mode() & 0o077 != 0 { return None }
    std::fs::read_to_string(&path).ok()?.trim().parse().ok().filter(|p: &u16| *p > 0)
}

fn announce(db: &std::path::Path, port: u16) -> Result<std::path::PathBuf, String> {
    use std::os::unix::fs::OpenOptionsExt;
    let path = std::path::PathBuf::from(format!("{}.mcp-endpoint", db.display()));
    let staging = std::path::PathBuf::from(format!("{}.mcp-endpoint-{}", db.display(), std::process::id()));
    let mut f = std::fs::OpenOptions::new().write(true).create(true).truncate(true).mode(0o600).open(&staging).map_err(|e| e.to_string())?;
    f.write_all(format!("{port}\n").as_bytes()).and_then(|_| f.sync_all()).map_err(|e| e.to_string())?;
    std::fs::rename(&staging, &path).map_err(|e| e.to_string())?;
    Ok(path)
}

/// How a proxy waits for the owner's answer. JITK_OWNER_TIMEOUT_SECONDS bounds one call; the default is
/// an hour, because a Focus Scan of a large selection answers only when it has finished, and giving up
/// earlier reports `unknown_outcome` for work that is still running. A dead owner is noticed at once.
fn owner_agent() -> ureq::Agent {
    let seconds = std::env::var("JITK_OWNER_TIMEOUT_SECONDS").ok().and_then(|v| v.parse().ok()).filter(|s| *s > 0).unwrap_or(3600);
    ureq::Agent::config_builder().timeout_connect(Some(Duration::from_secs(2))).timeout_global(Some(Duration::from_secs(seconds)))
        .http_status_as_error(false).build().into()
}

/// Cross-database routing (workspace mode): forward one tools/call to the owner that holds the
/// target database, over the same authenticated loopback channel as the proxy. Called from a
/// blocking-pool thread holding no database or registry lock, so two owners that route to each
/// other cannot deadlock. Ok(envelope) only when the owner answered for exactly `db` (its
/// reported database_binding equals ours for that file); Err((code, message, dispatched)).
pub fn forward(db: &std::path::Path, port: u16, name: &str, args: &J) -> Result<J, (&'static str, String, bool)> {
    let binding = crate::db::database_binding(db);
    let agent = owner_agent();
    // The owner is stateless: one tools/call with the negotiated-version header needs no initialize.
    let msg = json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": name, "arguments": args}});
    let line = msg.to_string();
    let r = owner_post(&agent, &format!("http://127.0.0.1:{port}/mcp"), db, &binding, &msg, &line, Some(rmcp::model::ProtocolVersion::V_2025_06_18.as_str()))
        // Refused before dispatch (not listening, 401/409/503): nothing ran on the owner. Anything
        // after the request was sent is an unknown outcome: never reported as "nothing ran".
        .map_err(|e| if e.dispatched {
            ("unknown_outcome", format!("the routed call reached the owner but no answer came back ({}); the call may have run there; inspect status before retry", e.reason), true)
        } else { ("database_busy", format!("the owner holding this database did not accept the routed call ({}); retry shortly", e.reason), false) })?;
    let body = r.into_body().into_with_config().limit(u64::MAX).read_to_string()
        .map_err(|e| ("unknown_outcome", format!("the owner's answer was lost ({e}); the call may have run there; inspect status before retry"), true))?;
    let reply: J = serde_json::from_str(&body).map_err(|_| ("unknown_outcome", "the owner's answer was unreadable; inspect status before retry".to_string(), true))?;
    let env = reply["result"]["structuredContent"].clone();
    if env["data"]["database_binding"].as_str() != Some(binding.as_str()) {
        return Err(("database_unavailable", "the routed owner did not verify the requested database binding; its answer is not used".into(), true));
    }
    Ok(env)
}

/// stdio -> loopback owner, one independent POST per message; never opens the database.
/// While the owner is down (upgrade/restart) requests get a JSON-RPC "temporarily
/// unavailable" error and the proxy keeps serving; it reconnects implicitly.
/// The owner's token is read per request, not at start: the proxy (the gateway's view of Ladybug)
/// must start, survive and recover regardless of whether the owner exists yet or has restarted.
pub fn proxy(port: u16, db: &std::path::Path, binding: String) -> std::io::Result<()> {
    // ureq 3: HTTP statuses come back as responses (http_status_as_error false) so the error arm
    // below only sees transport failures, as before.
    let agent = owner_agent();
    let url = format!("http://127.0.0.1:{port}/mcp");
    let mut out = std::io::stdout().lock();
    // Streamable HTTP clients send the negotiated version on every request after initialize.
    let mut version: Option<String> = None;
    for line in std::io::stdin().lock().lines() {
        let line = line?;
        if line.trim().is_empty() { continue }
        let msg: J = serde_json::from_str(&line).unwrap_or(J::Null);
        let id = msg.get("id").cloned();
        // Any failure to reach the owner (no token yet, not listening, refused) is "temporarily unavailable".
        let sent = owner_post(&agent, &url, db, &binding, &msg, &line, version.as_deref());
        // A request the owner may have run but whose answer was lost is never reported as
        // "unavailable, retry": that would invite a blind replay of a write (native-ingestion.md:48).
        let lost = |id: Option<J>, why: &str| id.map(|id| json!({"jsonrpc": "2.0", "id": id, "error": {"code": -32000,
            "message": format!("unknown_outcome: the request reached the JITK owner on 127.0.0.1:{port} but its answer was lost ({why}); it may have run. Do not replay it blindly: inspect status (status_ladybug) first, then repeat it; a repeat of an applied write is a no-op"),
            "data": {"code": "unknown_outcome", "dispatched": true, "automatic_retry": false}}}).to_string());
        let reply = match sent {
            Ok(r) if r.status() == 202 => None,
            Ok(r) => {
                let sse = r.body().mime_type() == Some("text/event-stream");
                match r.into_body().into_with_config().limit(u64::MAX).read_to_string() {
                    Ok(b) => Some(if sse {
                        // rmcp falls back to SSE only if a handler emits mid-call messages; forward each event's data.
                        b.lines().filter_map(|l| l.strip_prefix("data:")).map(str::trim).filter(|d| !d.is_empty()).collect::<Vec<_>>().join("\n")
                    } else { b }),
                    Err(e) => lost(id.clone(), &e.to_string()),
                }
            }
            Err(e) if e.dispatched => lost(id.clone(), &e.reason),
            Err(e) => id.map(|id| json!({"jsonrpc": "2.0", "id": id, "error": {"code": -32000,
                "message": format!("JITK owner temporarily unavailable on 127.0.0.1:{port} ({}); nothing was sent to it; retry shortly", e.reason)}}).to_string()),
        };
        if msg["method"] == "initialize" {
            if let Some(v) = reply.as_deref().and_then(|r| serde_json::from_str::<J>(r).ok()).and_then(|r| r["result"]["protocolVersion"].as_str().map(str::to_string)) { version = Some(v) }
        }
        if let Some(r) = reply { out.write_all(r.trim_end().as_bytes())?; out.write_all(b"\n")?; out.flush()?; }
    }
    Ok(())
}
