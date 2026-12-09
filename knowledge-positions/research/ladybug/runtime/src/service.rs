//! Transports and lifecycle.
//!
//! Lifecycle independence (user requirement, SDF lifecycle/maintenance): the owner never
//! depends on its clients. On SIGTERM/SIGINT it stops accepting requests, lets in-flight
//! requests finish for at most DRAIN_SECONDS, then closes the database and exits —
//! whether or not a gateway or proxy still holds a connection open.
//! The stdio proxy holds no session: each JSON-RPC message is an independent loopback
//! POST, so an owner restart is a temporary `unavailable` answer, not a dead client.
use serde_json::{json, Value as J};
use std::io::{BufRead, Read, Write};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::mcp::Server;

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

/// MCP over stdio (newline-delimited JSON-RPC).
pub fn serve_stdio(server: &Server) -> std::io::Result<()> {
    let stdin = std::io::stdin();
    let mut out = std::io::stdout().lock();
    for line in stdin.lock().lines() {
        let line = line?;
        if line.trim().is_empty() { continue }
        let reply = match serde_json::from_str::<J>(&line) {
            Ok(J::Array(batch)) => { let r: Vec<J> = batch.iter().filter_map(|m| server.handle(m)).collect(); if r.is_empty() { None } else { Some(J::Array(r)) } }
            Ok(m) => server.handle(&m),
            Err(_) => Some(json!({"jsonrpc": "2.0", "id": null, "error": {"code": -32700, "message": "Parse error"}})),
        };
        if let Some(r) = reply { serde_json::to_writer(&mut out, &r)?; out.write_all(b"\n")?; out.flush()?; }
    }
    Ok(())
}

/// Loopback HTTP owner (stateless JSON responses at /mcp) with bounded drain.
pub fn serve_http(server: Server, port: u16, token: String) -> Result<(), String> {
    let http = Arc::new(tiny_http::Server::http(("127.0.0.1", port)).map_err(|e| e.to_string())?);
    let stop = Arc::new(AtomicBool::new(false));
    for sig in [signal_hook::consts::SIGTERM, signal_hook::consts::SIGINT] {
        signal_hook::flag::register(sig, stop.clone()).map_err(|e| e.to_string())?;
    }
    let server = Arc::new(server);
    let inflight = Arc::new(AtomicUsize::new(0));
    eprintln!("JITK owner ready: {} on 127.0.0.1:{port}", server.db.name());
    while !stop.load(Ordering::SeqCst) {
        let Ok(Some(mut req)) = http.recv_timeout(Duration::from_millis(200)) else { continue };
        let (server, token, inflight) = (server.clone(), token.clone(), inflight.clone());
        inflight.fetch_add(1, Ordering::SeqCst);
        std::thread::spawn(move || {
            let reply = respond(&server, &token, &mut req);
            let _ = req.respond(reply);
            inflight.fetch_sub(1, Ordering::SeqCst);
        });
    }
    // Stop accepting (listener drops below), then bounded drain; never wait on clients.
    eprintln!("JITK shutdown: draining {} in-flight request(s), at most {DRAIN_SECONDS}s", inflight.load(Ordering::SeqCst));
    let deadline = Instant::now() + Duration::from_secs(DRAIN_SECONDS);
    while inflight.load(Ordering::SeqCst) > 0 && Instant::now() < deadline {
        // Stopped accepting work: any new request during the drain is refused at once (503),
        // which the stdio proxy reports as "temporarily unavailable"; it never waits for exit.
        if let Ok(Some(req)) = http.recv_timeout(Duration::from_millis(50)) {
            let _ = req.respond(tiny_http::Response::from_string("{\"error\":\"JITK owner shutting down; retry shortly\"}").with_status_code(503));
        }
    }
    let left = inflight.load(Ordering::SeqCst);
    drop(http);
    if left > 0 { eprintln!("JITK shutdown: {left} request(s) did not finish within the drain window; exiting (read-only work is safe to abandon)") }
    eprintln!("JITK shutdown: listener closed; process exit releases the database and its lock");
    // Exit explicitly: worker threads still blocked on client sockets must not hold the process.
    std::process::exit(0);
}

fn respond(server: &Server, token: &str, req: &mut tiny_http::Request) -> tiny_http::Response<std::io::Cursor<Vec<u8>>> {
    let header = |name: &str| req.headers().iter().find(|h| h.field.as_str().as_str().eq_ignore_ascii_case(name)).map(|h| h.value.as_str().to_string());
    let json_ct = tiny_http::Header::from_bytes("Content-Type", "application/json").unwrap();
    let reply = |code: u16, body: J| tiny_http::Response::from_data(serde_json::to_vec(&body).unwrap()).with_status_code(code).with_header(json_ct.clone());
    if req.url() != "/mcp" { return reply(404, json!({"error": "not found"})) }
    if header("Authorization").as_deref() != Some(&format!("Bearer {token}")) { return reply(401, json!({"error": "unauthorized"})) }
    if let Some(b) = header("X-JITK-Database-Binding") { if b != server.db.binding { return reply(409, json!({"error": "database binding mismatch"})) } }
    if req.method() != &tiny_http::Method::Post { return reply(405, json!({"error": "POST JSON-RPC only (stateless)"})) }
    let mut body = String::new();
    if req.as_reader().take(8 * 1024 * 1024).read_to_string(&mut body).is_err() { return reply(400, json!({"error": "bad body"})) }
    match serde_json::from_str::<J>(&body) {
        Ok(J::Array(b)) => reply(200, J::Array(b.iter().filter_map(|m| server.handle(m)).collect())),
        Ok(m) => match server.handle(&m) { Some(r) => reply(200, r), None => tiny_http::Response::from_data(vec![]).with_status_code(202) },
        Err(_) => reply(400, json!({"jsonrpc": "2.0", "id": null, "error": {"code": -32700, "message": "Parse error"}})),
    }
}

/// stdio -> loopback owner, one independent POST per message; never opens the database.
/// While the owner is down (upgrade/restart) requests get a JSON-RPC "temporarily
/// unavailable" error and the proxy keeps serving; it reconnects implicitly.
/// The owner's token is read per request, not at start: the proxy (the gateway's view of Ladybug)
/// must start, survive and recover regardless of whether the owner exists yet or has restarted.
pub fn proxy(port: u16, db: &std::path::Path, binding: String) -> std::io::Result<()> {
    let agent = ureq::AgentBuilder::new().timeout_connect(Duration::from_secs(2)).timeout(Duration::from_secs(300)).build();
    let url = format!("http://127.0.0.1:{port}/mcp");
    let mut out = std::io::stdout().lock();
    for line in std::io::stdin().lock().lines() {
        let line = line?;
        if line.trim().is_empty() { continue }
        let msg: J = serde_json::from_str(&line).unwrap_or(J::Null);
        let id = msg.get("id").cloned();
        // Any failure to reach the owner (no token yet, not listening, refused) is "temporarily unavailable".
        let sent: Result<ureq::Response, String> = token(db, false).and_then(|token| agent.post(&url)
            .set("Authorization", &format!("Bearer {token}")).set("X-JITK-Database-Binding", &binding)
            .set("Content-Type", "application/json").set("Accept", "application/json").send_string(&line)
            .map_err(|e| match e { ureq::Error::Status(c, _) => format!("HTTP {c}"), ureq::Error::Transport(_) => "not listening".into() }));
        let reply = match sent {
            Ok(r) if r.status() == 202 => None,
            Ok(r) => r.into_string().ok(),
            Err(why) => id.map(|id| json!({"jsonrpc": "2.0", "id": id, "error": {"code": -32000,
                "message": format!("JITK owner temporarily unavailable on 127.0.0.1:{port} ({why}); retry shortly")}}).to_string()),
        };
        if let Some(r) = reply { out.write_all(r.trim_end().as_bytes())?; out.write_all(b"\n")?; out.flush()?; }
    }
    Ok(())
}
