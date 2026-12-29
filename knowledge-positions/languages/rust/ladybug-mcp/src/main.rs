//! One process owns one LadybugDB file and answers any number of clients over stateless MCP
//! (specification 2026-07-28). Three tools: `read` (refuses what is not read-only), `write` (one
//! statement, or several as one transaction) and `maintain` (the engine's upkeep). The engine is
//! LadybugDB's own Rust library; nothing here knows what the database holds.
//!
//!   ladybug-mcp --db-path FILE [--port 8000 | --stdio] [--max-rows 1024] [--max-chars 50000]
//!               [--timeout-ms 120000] [--trace]
//!
//! HTTP is loopback only and has no authentication (as LadybugDB's own Python server): any local
//! program may use it. `--trace` writes one JSON line per call to stderr.
mod engine;
mod server;
mod values;

use std::sync::Arc;

use lbug::{Connection, Database, SystemConfig};
use rmcp::transport::streamable_http_server::{session::never::NeverSessionManager, StreamableHttpServerConfig, StreamableHttpService};
use rmcp::ServiceExt;

const USAGE: &str = "usage: ladybug-mcp --db-path FILE [--port N | --stdio] [--max-rows N] [--max-chars N] [--timeout-ms N] [--trace]";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (mut path, mut port, mut stdio, mut trace) = (None, 8000u16, false, false);
    let (mut max_rows, mut max_chars, mut timeout_ms) = (1024u64, 50_000usize, 120_000u64);
    let mut args = std::env::args().skip(1);
    while let Some(flag) = args.next() {
        let mut value = || args.next().ok_or(format!("{flag} needs a value"));
        match flag.as_str() {
            "--db-path" => path = Some(value()?),
            "--port" => port = value()?.parse()?,
            "--stdio" => stdio = true,
            "--max-rows" => max_rows = value()?.parse()?,
            "--max-chars" => max_chars = value()?.parse()?,
            "--timeout-ms" => timeout_ms = value()?.parse()?,
            "--trace" => trace = true,
            _ => return Err(format!("unknown option {flag}\n{USAGE}").into()),
        }
    }
    let path = path.ok_or(USAGE)?;
    if trace {
        // Only this program's own lines, on this machine: library logs could carry request headers.
        tracing_subscriber::fmt().json().with_env_filter("ladybug_mcp=info").with_writer(std::io::stderr).init();
    }
    let db = Arc::new(Database::new(&path, SystemConfig::default())?);
    {
        // As the Python server does for json and duckdb. fts and vector too: without them a database that
        // has such an index can neither search it nor write to its table after a restart.
        let connection = Connection::new(&db)?;
        for name in ["json", "duckdb", "fts", "vector"] {
            if let Err(e) = connection.query(&format!("INSTALL {name}")).and_then(|_| connection.query(&format!("LOAD {name}"))) {
                eprintln!("optional extension {name} not loaded: {e}");
            }
        }
    }
    let server = server::Server { db, writer: Arc::default(), max_rows, max_chars, timeout_ms };
    let stop = async {
        let mut term = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()).expect("signal");
        tokio::select! { _ = term.recv() => {}, _ = tokio::signal::ctrl_c() => {} }
    };
    if stdio {
        let service = server.serve(rmcp::transport::stdio()).await?;
        tokio::select! { ended = service.waiting() => { ended?; }, _ = stop => {} }
        return Ok(());
    }
    let mut config = StreamableHttpServerConfig::default();
    config.legacy_session_mode = false; // every POST stands alone: nothing goes stale over a restart
    config.json_response = true;
    config.sse_keep_alive = None;
    config.max_request_body_bytes = 32 * 1024 * 1024;
    let service = StreamableHttpService::new(move || Ok(server.clone()), Arc::new(NeverSessionManager::default()), config);
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", port)).await?;
    eprintln!("ladybug-mcp: {path} on http://127.0.0.1:{port}/mcp");
    axum::serve(listener, axum::Router::new().route_service("/mcp", service)).with_graceful_shutdown(stop).await?;
    Ok(())
}
