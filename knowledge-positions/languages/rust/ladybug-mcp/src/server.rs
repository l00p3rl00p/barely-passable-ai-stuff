//! The three tools as an MCP client sees and calls them.
use std::sync::Arc;
use std::time::{Duration, Instant};

use lbug::Database;
use rmcp::model::{
    CallToolRequestParams, CallToolResponse, CallToolResult, Implementation, ListToolsResult, PaginatedRequestParams, ServerCapabilities, ServerConfig,
};
use rmcp::service::RequestContext;
use rmcp::{ErrorData, RoleServer, ServerHandler};
use serde_json::{json, Map, Value};

use crate::engine::{self, Limits, Statement, Tool};
use crate::values;

const TOOLS: [(&str, Tool); 3] = [("read", Tool::Read), ("write", Tool::Write), ("maintain", Tool::Maintain)];

const PARAMS: &str = "Values for $name in the query, bound by the engine (never paste values into the text). \
Types come from the JSON: integer INT64 (UINT64 above its range), decimal DOUBLE, string STRING, array LIST, object STRUCT with fields in the order sent. \
A list takes one type over all its elements; a field missing from some objects is null there. Cast in the query where a column needs another type: \
date($d), timestamp($t), uuid($u), blob($b), map($keys, $values), CAST($v, 'FLOAT[256]'). Set-based write: UNWIND $rows AS r MERGE (n:T {id: r.id}) SET n.name = r.name";

#[derive(Clone)]
pub struct Server {
    pub db: Arc<Database>,
    /// One writer at a time, so that concurrent callers wait instead of colliding in the engine.
    pub writer: Arc<tokio::sync::Mutex<()>>,
    pub max_rows: u64,
    pub max_chars: usize,
    pub timeout_ms: u64,
}

impl Server {
    fn tool(&self, name: &str, tool: Tool) -> Value {
        let (description, read_only, destructive, open_world) = match tool {
            Tool::Read => (
                "Read a LadybugDB graph database with one Cypher statement that changes nothing (anything else is refused). \
Start with CALL show_tables() RETURN *, then CALL table_info('T') RETURN * and CALL show_connection('R') RETURN *. \
A node comes back as {_id, _label, properties}, a relationship as {_src, _dst, _label, properties}. \
Full-text: CALL QUERY_FTS_INDEX('T','index',$text) RETURN node, score. Vectors: CALL QUERY_VECTOR_INDEX('T','index',$vector,10) RETURN node, distance.",
                true, false, false,
            ),
            Tool::Write => (
                "Change a LadybugDB graph database. Give `query` for one Cypher statement, or `statements` for several run in one transaction: all of them or none. \
An error says whether anything was changed. Data and schema: CREATE/ALTER/DROP TABLE, CREATE, MERGE, SET, DELETE, COPY ... FROM. \
The answer's rows are those of the last statement.",
                false, true, false,
            ),
            Tool::Maintain => (
                "Upkeep of a LadybugDB database, one Cypher statement per call; answers are kept short. CHECKPOINT; ANALYZE; \
INSTALL fts / LOAD EXTENSION fts (also vector, json); CALL CREATE_FTS_INDEX('T','name',['prop']) / CALL DROP_FTS_INDEX('T','name'); \
CALL CREATE_VECTOR_INDEX('T','name','prop', metric := 'cosine') / CALL DROP_VECTOR_INDEX('T','name'); CALL show_indexes() / show_tables() / table_info('T') / \
stats_info('T') / storage_info('T') / db_version() / show_loaded_extensions() RETURN *; EXPORT DATABASE '/dir' (parquet: the engine refuses column types parquet lacks, such as INT128); IMPORT DATABASE '/dir' into an empty database.",
                false, true, true,
            ),
        };
        let statement = json!({"query": {"type": "string", "description": "One Cypher statement"}, "params": {"type": "object", "description": PARAMS}});
        let mut properties = statement.clone();
        for (key, default, help) in [
            ("max_rows", self.defaults(tool).0, "Most rows to return"),
            ("max_chars", self.defaults(tool).1 as u64, "Most characters of rows to return (the first row is always returned)"),
            ("timeout_ms", self.timeout_ms, "Time limit of this call; 0 for none"),
        ] {
            properties[key] = json!({"type": "integer", "minimum": u64::from(key == "max_rows"), "default": default, "description": help});
        }
        let mut input = json!({"type": "object", "additionalProperties": false, "required": ["query"]});
        if tool == Tool::Write {
            properties["statements"] = json!({"type": "array", "minItems": 1, "description": "Several statements, one transaction. Instead of query.",
                "items": {"type": "object", "additionalProperties": false, "required": ["query"], "properties": statement}});
            input = json!({"type": "object", "additionalProperties": false});
        } else {
            properties["offset"] = json!({"type": "integer", "minimum": 0, "default": 0, "description": "Rows to skip: the next_offset of a truncated answer"});
        }
        input["properties"] = properties;
        let integer = json!({"type": "integer"});
        let output = json!({"type": "object",
            "required": ["columns", "rows", "row_count", "returned", "offset", "truncated", "statements_run", "compile_ms", "execution_ms"],
            "properties": {
                "columns": {"type": "array", "items": {"type": "object", "required": ["name", "type"], "properties": {"name": {"type": "string"}, "type": {"type": "string"}}}},
                "rows": {"type": "array", "items": {"type": "object"}}, "row_count": integer, "returned": integer, "offset": integer, "next_offset": integer,
                "truncated": {"type": "boolean"}, "note": {"type": "string"}, "statements_run": integer,
                "compile_ms": {"type": "number"}, "execution_ms": {"type": "number"}}});
        json!({"name": name, "description": description, "inputSchema": input, "outputSchema": output,
               "annotations": {"readOnlyHint": read_only, "destructiveHint": destructive, "idempotentHint": read_only, "openWorldHint": open_world}})
    }

    /// Default rows and characters: maintenance answers are kept short.
    fn defaults(&self, tool: Tool) -> (u64, usize) {
        match tool {
            Tool::Maintain => (self.max_rows.min(100), self.max_chars.min(10_000)),
            _ => (self.max_rows, self.max_chars),
        }
    }

    /// The arguments as statements and limits; an unknown or mistyped one is an error, not dropped.
    fn arguments(&self, tool: Tool, mut arguments: Map<String, Value>) -> Result<(Vec<Statement>, Limits), String> {
        let mut number = |key: &str, default: u64| match arguments.remove(key) {
            None => Ok(default),
            Some(v) => v.as_u64().ok_or(format!("{key} must be a whole number, 0 or more")),
        };
        let (rows, chars) = self.defaults(tool);
        let (max_rows, max_chars, timeout_ms) =
            (number("max_rows", rows)?, number("max_chars", chars as u64)? as usize, number("timeout_ms", self.timeout_ms)?);
        if max_rows == 0 {
            return Err("max_rows must be 1 or more".into());
        }
        let offset = if tool == Tool::Write { 0 } else { number("offset", 0)? };
        let timeout = (timeout_ms > 0).then(|| Duration::from_millis(timeout_ms));
        let limits = Limits { offset, max_rows, max_chars, timeout, deadline: timeout.and_then(|t| Instant::now().checked_add(t)) };
        let statements = match arguments.remove("statements").filter(|_| tool == Tool::Write) {
            Some(Value::Array(items)) if !items.is_empty() && arguments.is_empty() => items
                .into_iter()
                .map(|item| match item {
                    Value::Object(mut item) => {
                        let statement = statement(&mut item)?;
                        match item.keys().next() {
                            Some(key) => Err(format!("unknown field {key} in a statement")),
                            None => Ok(statement),
                        }
                    }
                    _ => Err("each of statements is {query, params}".into()),
                })
                .collect::<Result<_, String>>()?,
            Some(_) => return Err("statements is a non-empty array of {query, params}, given instead of query and params".into()),
            None => vec![statement(&mut arguments)?],
        };
        match arguments.keys().next() {
            Some(key) => Err(format!("unknown argument {key}")),
            None => Ok((statements, limits)),
        }
    }

    async fn call(&self, tool: Tool, arguments: Map<String, Value>, context: &RequestContext<RoleServer>) -> Result<Value, String> {
        let (statements, limits) = self.arguments(tool, arguments)?;
        // Cancelled by the client, or by this call being dropped: the running query is interrupted.
        let cancel = context.ct.child_token();
        let _guard = cancel.clone().drop_guard();
        let turn = if tool == Tool::Read {
            None
        } else {
            let wait = self.writer.clone().lock_owned();
            let left = limits.deadline.map_or(Duration::MAX, |d| d.saturating_duration_since(Instant::now()));
            tokio::select! {
                turn = wait => Some(turn),
                _ = cancel.cancelled() => return Err("cancelled; nothing was run".into()),
                _ = tokio::time::sleep(left) => return Err(format!("{}; nothing was run: another write was running", engine::over_time(&limits))),
            }
        };
        let db = self.db.clone();
        tokio::task::spawn_blocking(move || {
            let _turn = turn; // held until the engine has stopped, even if the caller has gone
            engine::run(&db, tool, statements, &limits, &cancel)
        })
        .await
        .map_err(|e| format!("the call failed inside the server: {e}"))?
    }
}

fn statement(from: &mut Map<String, Value>) -> Result<Statement, String> {
    let Some(Value::String(query)) = from.remove("query") else {
        return Err("query (a string) is required".into());
    };
    let params = match from.remove("params") {
        None | Some(Value::Null) => Vec::new(),
        Some(Value::Object(map)) => map.iter().map(|(name, v)| Ok((name.clone(), values::param(name, v)?))).collect::<Result<_, String>>()?,
        Some(_) => return Err("params is an object: {name: value}".into()),
    };
    Ok(Statement { query, params })
}

fn parsed<T: serde::de::DeserializeOwned>(value: Value) -> Result<T, ErrorData> {
    serde_json::from_value(value).map_err(|e| ErrorData::internal_error(e.to_string(), None))
}

impl ServerHandler for Server {
    fn get_info(&self) -> ServerConfig {
        let capabilities: ServerCapabilities = serde_json::from_value(json!({"tools": {"listChanged": false}})).expect("capabilities");
        ServerConfig::new(capabilities).with_server_info(Implementation::new("ladybug-mcp", env!("CARGO_PKG_VERSION")))
    }

    async fn list_tools(&self, _request: Option<PaginatedRequestParams>, _context: RequestContext<RoleServer>) -> Result<ListToolsResult, ErrorData> {
        parsed(json!({"tools": TOOLS.iter().map(|(name, tool)| self.tool(name, *tool)).collect::<Vec<_>>()}))
    }

    async fn call_tool(&self, request: CallToolRequestParams, context: RequestContext<RoleServer>) -> Result<CallToolResponse, ErrorData> {
        let Some(&(name, tool)) = TOOLS.iter().find(|(name, _)| *name == request.name) else {
            return Err(ErrorData::invalid_params(format!("unknown tool {}", request.name), None));
        };
        let arguments = request.arguments.unwrap_or_default();
        // What MCP and HTTP say about the caller. Other headers are never recorded: they carry tokens.
        let agent = context
            .extensions
            .get::<axum::http::request::Parts>()
            .and_then(|p| p.headers.get("user-agent"))
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_owned();
        // Only what this request says: in stateless HTTP the library's peer info is a placeholder.
        let client = context.meta.get("io.modelcontextprotocol/clientInfo").map(Value::to_string).unwrap_or_default();
        let sent = tracing::enabled!(tracing::Level::INFO).then(|| Value::Object(arguments.clone()).to_string()).unwrap_or_default();
        let started = Instant::now();
        let (result, failed) = match self.call(tool, arguments, &context).await {
            // The structured answer, and the same as text for clients that read only text.
            Ok(answer) => (json!({"content": [{"type": "text", "text": answer.to_string()}], "structuredContent": answer, "isError": false}), false),
            Err(error) => (json!({"content": [{"type": "text", "text": error}], "isError": true}), true),
        };
        tracing::info!(%client, %agent, tool = %name, arguments = %sent, elapsed_ms = started.elapsed().as_millis() as u64, failed, result = %result["content"][0]["text"].as_str().unwrap_or(""));
        Ok(parsed::<CallToolResult>(result)?.into())
    }
}
