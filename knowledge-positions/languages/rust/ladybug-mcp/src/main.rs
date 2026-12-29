//! One process owns one LadybugDB file and answers any number of clients over stateless MCP HTTP.
//! Three tools, `read`, `write` and `maintain`, run the same code: the name says what the caller
//! means to do, and nothing is checked or enforced (`maintain` only answers more briefly).
//! No knowledge of what the database holds.
//!
//!   ladybug-mcp --db-path FILE [--port 8000] [--max-rows 1024] [--max-chars 50000] [--trace]
//!
//! Loopback only, no authentication (as LadybugDB's own Python server): any local program may use it.
//! `--trace` writes one JSON line per call to stderr: caller, tool, query, time, result or error.
use std::sync::Arc;

use lbug::{Connection, Database, SystemConfig};
use rmcp::model::{CallToolRequestParams, CallToolResponse, CallToolResult, Implementation, ListToolsResult, PaginatedRequestParams, ServerCapabilities, ServerConfig};
use rmcp::service::RequestContext;
use rmcp::transport::streamable_http_server::{session::never::NeverSessionManager, StreamableHttpServerConfig, StreamableHttpService};
use rmcp::{ErrorData, RoleServer, ServerHandler};
use serde_json::{json, Value};

const TOOLS: [(&str, &str); 3] = [
    ("read", "Use this to read: run a Cypher query on the LadybugDB database."),
    ("write", "Use this to write: run a Cypher query on the LadybugDB database."),
    ("maintain", "Use this to maintain (rescan, indexes, checkpoints, extensions): run a Cypher query on the LadybugDB database. Answers a short status, not rows."),
];

#[derive(Clone)]
struct Server {
    db: Arc<Database>,
    max_rows: usize,
    max_chars: usize,
}

/// Runs one query on its own connection and prints the result as the engine prints values; for
/// `maintain` only the status, so that upkeep does not fill the caller's context.
fn run(db: &Database, query: &str, status_only: bool, max_rows: usize, max_chars: usize) -> Result<String, Box<dyn std::error::Error>> {
    let connection = Connection::new(db)?;
    let mut result = connection.query(query)?;
    if status_only {
        return Ok(format!("done: {} rows", result.by_ref().count()));
    }
    let mut text = result.get_column_names().join("|");
    for (n, row) in result.by_ref().enumerate() {
        if n == max_rows {
            text.push_str(&format!("\n\nOutput truncated at {max_rows} rows."));
            break;
        }
        let row = row?;
        text.push('\n');
        text.push_str(&row.iter().map(|v| v.to_string()).collect::<Vec<_>>().join("|"));
    }
    if let Some((end, _)) = text.char_indices().nth(max_chars) {
        text.truncate(end);
        text.push_str(&format!("\n\nOutput truncated at {max_chars} characters."));
    }
    Ok(text)
}

impl ServerHandler for Server {
    fn get_info(&self) -> ServerConfig {
        let capabilities: ServerCapabilities = serde_json::from_value(json!({"tools": {"listChanged": false}})).expect("capabilities");
        ServerConfig::new(capabilities).with_server_info(Implementation::new("ladybug-mcp", env!("CARGO_PKG_VERSION")))
    }

    async fn list_tools(&self, _request: Option<PaginatedRequestParams>, _context: RequestContext<RoleServer>) -> Result<ListToolsResult, ErrorData> {
        let tools: Vec<Value> = TOOLS.iter().map(|(name, description)| json!({"name": name, "description": description,
            "inputSchema": {"type": "object", "properties": {"query": {"type": "string", "description": "Cypher query"}}, "required": ["query"]}})).collect();
        serde_json::from_value(json!({"tools": tools})).map_err(|e| ErrorData::internal_error(e.to_string(), None))
    }

    async fn call_tool(&self, request: CallToolRequestParams, context: RequestContext<RoleServer>) -> Result<CallToolResponse, ErrorData> {
        let tool = request.name.to_string();
        if !TOOLS.iter().any(|(name, _)| *name == tool) {
            return Err(ErrorData::invalid_params(format!("unknown tool {tool}"), None));
        }
        let Some(query) = request.arguments.as_ref().and_then(|a| a.get("query")).and_then(Value::as_str).map(str::to_owned) else {
            return Err(ErrorData::invalid_params("query (a string) is required", None));
        };
        // What MCP and HTTP say about the caller. Other headers are never recorded: they carry tokens.
        let agent = context.extensions.get::<axum::http::request::Parts>()
            .and_then(|p| p.headers.get("user-agent")).and_then(|v| v.to_str().ok()).unwrap_or("").to_owned();
        let client = context.meta.get("io.modelcontextprotocol/clientInfo").map(Value::to_string)
            .or_else(|| context.peer.peer_info().and_then(|i| serde_json::to_value(&*i).ok()).map(|i| i["clientInfo"].to_string()))
            .unwrap_or_default();
        let started = std::time::Instant::now();
        let (db, max_rows, max_chars, sent) = (self.db.clone(), self.max_rows, self.max_chars, query.clone());
        let status_only = tool == "maintain";
        let outcome = tokio::task::spawn_blocking(move || run(&db, &sent, status_only, max_rows, max_chars).map_err(|e| e.to_string()))
            .await.map_err(|e| ErrorData::internal_error(e.to_string(), None))?;
        let (text, failed) = match outcome { Ok(text) => (text, false), Err(text) => (text, true) };
        tracing::info!(%client, %agent, %tool, %query, elapsed_ms = started.elapsed().as_millis() as u64, failed, result = %text);
        let result: CallToolResult = serde_json::from_value(json!({"content": [{"type": "text", "text": text}], "isError": failed}))
            .map_err(|e| ErrorData::internal_error(e.to_string(), None))?;
        Ok(result.into())
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (mut path, mut port, mut max_rows, mut max_chars, mut trace) = (None, 8000u16, 1024usize, 50_000usize, false);
    let mut args = std::env::args().skip(1);
    while let Some(flag) = args.next() {
        let mut value = || args.next().ok_or(format!("{flag} needs a value"));
        match flag.as_str() {
            "--db-path" => path = Some(value()?),
            "--port" => port = value()?.parse()?,
            "--max-rows" => max_rows = value()?.parse()?,
            "--max-chars" => max_chars = value()?.parse()?,
            "--trace" => trace = true,
            _ => return Err(format!("unknown option {flag}").into()),
        }
    }
    let path = path.ok_or("usage: ladybug-mcp --db-path FILE [--port N] [--max-rows N] [--max-chars N] [--trace]")?;
    if trace {
        // Only this program's own lines, on this machine: library logs could carry request headers.
        tracing_subscriber::fmt().json().with_env_filter("ladybug_mcp=info").with_writer(std::io::stderr).init();
    }
    let db = Arc::new(Database::new(&path, SystemConfig::default())?);
    {
        // As the Python server does: these two extensions are loaded when they can be.
        let connection = Connection::new(&db)?;
        for name in ["json", "duckdb"] {
            if let Err(e) = connection.query(&format!("INSTALL {name}")).and_then(|_| connection.query(&format!("LOAD {name}"))) {
                eprintln!("optional extension {name} not loaded: {e}");
            }
        }
    }
    let server = Server { db, max_rows, max_chars };
    let mut config = StreamableHttpServerConfig::default();
    config.legacy_session_mode = false; // every POST stands alone: nothing goes stale over a restart
    config.json_response = true;
    config.sse_keep_alive = None;
    config.max_request_body_bytes = 8 * 1024 * 1024;
    let service = StreamableHttpService::new(move || Ok(server.clone()), Arc::new(NeverSessionManager::default()), config);
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", port)).await?;
    eprintln!("ladybug-mcp: {path} on http://127.0.0.1:{port}/mcp");
    let stop = async {
        let mut term = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()).expect("signal");
        tokio::select! { _ = term.recv() => {}, _ = tokio::signal::ctrl_c() => {} }
    };
    axum::serve(listener, axum::Router::new().route_service("/mcp", service)).with_graceful_shutdown(stop).await?;
    Ok(())
}
