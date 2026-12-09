//! MCP JSON-RPC: one handler shared by stdio and the loopback HTTP owner.
//! Tool names, descriptions and schemas are the established public surface
//! (contract/surface.json, captured from the previous runtime). Availability is decided
//! by one table (`IMPLEMENTED`) that drives both tools/call and capabilities, so the
//! advertised capabilities and the callable behaviour cannot disagree (spec §3.6).
use serde_json::{json, Map, Value as J};
use std::sync::OnceLock;

use crate::db::Db;
use crate::ops::{self, Done, Fault, DEST};

pub const SERVER_NAME: &str = "just-in-time-knowledge-ladybug";
pub const VERSION: &str = env!("JITK_RELEASE");
const PROTOCOL: &str = "2025-06-18";

fn surface() -> &'static J {
    static S: OnceLock<J> = OnceLock::new();
    S.get_or_init(|| serde_json::from_str(include_str!("../contract/surface.json")).expect("surface contract"))
}

/// Operations implemented in this runtime. Anything else in the surface answers
/// `unsupported` and is advertised as unsupported — never as available.
pub const IMPLEMENTED: &[&str] = &["capabilities", "list_projects", "list_sources", "status", "get", "neighbors", "search", "answer", "native_working_set", "resolve"];
/// Search methods implemented over admitted values.
pub const METHODS: &[&str] = crate::search::METHODS;

const UNSCOPED: &[&str] = &["capabilities", "list_projects", "native_skill", "guide", "list_databases", "create_database", "register_database"];

pub struct Server { pub db: Db, pub workspace: bool }

/// Implementation identity, reported by capabilities and status.
pub fn identity() -> J {
    json!({"framework_id": "jitk-kp-sdf", "record_contract": "ukc/1",
        "implementation_id": "l00p3rl00p/barely-passable-ai-stuff/knowledge-positions/research/ladybug/runtime",
        "implementation_version": VERSION, "implementation_language": "Rust", "destination": DEST,
        "runtime_dependencies": {"native_destination": "lbug==0.23.1 (same storage engine as ladybug==0.23.1)", "python": false},
        "conformance": {"status": "in_progress", "evidence": "see runtime/README.md; Phase 1 not established"}})
}

impl Server {
    fn tool_names(&self) -> Vec<String> {
        let key = if self.workspace { "workspace_tools" } else { "plain_tools" };
        surface()[key].as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_string()).collect()
    }

    fn tools(&self) -> J {
        let tools = &surface()["tools"];
        J::Array(self.tool_names().iter().map(|n| {
            let t = &tools[n];
            let mut o = Map::new();
            let op = n.trim_end_matches("_ladybug");
            let mut input = t["input_schema"].clone();
            let mut description = t["description"].as_str().unwrap_or("").to_string();
            if op == "search" {
                // Callable schema offers exactly the implemented methods (agrees with capabilities).
                input["properties"]["method"]["enum"] = json!(METHODS);
                input["properties"]["options"]["properties"]["methods"]["items"]["enum"] = json!(METHODS.iter().filter(|m| **m != "hybrid").collect::<Vec<_>>());
                description = format!("Discover canonical KPs from admitted knowledge without reading originals. Methods: {}. Hybrid fuses selected methods (default {}). Default 50, max 200 KPs. Results are leads with recorded identities; resolve an ID to verify its original.", METHODS.join(", "), crate::search::DEFAULT_HYBRID.join(", "));
            } else if !IMPLEMENTED.contains(&op) {
                description = format!("[Unsupported in this Rust runtime release; capabilities_ladybug reports availability] {description}");
            }
            o.insert("name".into(), json!(n));
            o.insert("description".into(), json!(description));
            o.insert("inputSchema".into(), input);
            if !t["output_schema"].is_null() { o.insert("outputSchema".into(), t["output_schema"].clone()); }
            if !t["annotations"].is_null() { o.insert("annotations".into(), t["annotations"].clone()); }
            J::Object(o)
        }).collect())
    }

    fn envelope(&self, op: &str, scope: J, outcome: &str, mut data: J, errors: J, operation_id: J) -> J {
        if let Some(d) = data.as_object_mut() {
            d.insert("database".into(), json!(self.db.name()));
            d.insert("database_binding".into(), json!(self.db.binding));
        }
        json!({"operation": op, "destination": DEST, "scope": scope, "outcome": outcome, "data": data, "errors": errors, "operation_id": operation_id})
    }

    fn capabilities(&self) -> Done {
        let names = self.tool_names();
        let mut operations = Map::new();
        for n in &names {
            let op = n.trim_end_matches("_ladybug");
            let a = if IMPLEMENTED.contains(&op) { json!({"availability": "supported"}) }
                    else { json!({"availability": "unsupported", "reason": "not yet implemented in the Rust runtime"}) };
            operations.insert(op.into(), a);
        }
        Ok(("completed", json!({
            "identity": identity(),
            "operations": operations,
            "extensions": [],
            "methods": METHODS,
            "method_guidance": {
                "exact": "Identity, exact source key or recorded name; admitted values only.",
                "structural": "Recorded source/unit location structure; admitted values only.",
                "lexical": "Literal recorded values (names, lexical text, ingest-mode native text); reference-only text not indexed.",
                "vector": "Legacy lexical-hash proximity over recorded profiles; a lead, not evidence.",
                "ngram_vector": "Signed n-gram proximity over current-binding recorded profiles; a lead, not evidence.",
                "hybrid": "Reciprocal-rank fusion of selected admitted-value methods (default exact, structural, lexical, ngram_vector). Ranked original reads only when explicitly selected."},
            "retrieval_boundary": "search, get, neighbors and answer read admitted knowledge only; resolve is the explicit original-evidence operation",
            "profiles": [{"space": crate::text::LEXICAL_SPACE, "dimensions": 512, "method": "vector", "available": true},
                         {"space": crate::text::NGRAM_SPACE, "dimensions": 512, "method": "ngram_vector", "available": true}],
            "vector_metrics": ["cosine", "distance", "dot_product", "inner_product"],
        })))
    }

    fn check_scope(&self, op: &str, a: &J) -> Result<J, Fault> {
        if UNSCOPED.contains(&op) { return Ok(J::Null) }
        let sc = &a["scope"];
        if sc["project"].as_str() != Some(self.db.authority.as_str()) || sc.get("partition").is_some() {
            return Err(ops::fault("invalid_scope", "Project is absent, unavailable or ambiguous; select an exact managed database"));
        }
        Ok(sc.clone())
    }

    /// tools/call -> structured envelope.
    pub fn call(&self, name: &str, a: &J) -> J {
        let op = name.strip_suffix("_ladybug").unwrap_or(name);
        let known = self.tool_names().iter().any(|n| n == name);
        let scope = a.get("scope").cloned().unwrap_or(J::Null);
        let result: Done = (|| {
            if !known { return Err(ops::fault("unsupported_operation", format!("unknown tool {name}"))) }
            self.check_scope(op, a)?;
            match op {
                "capabilities" => self.capabilities(),
                "list_projects" => ops::list_projects(&self.db),
                "list_sources" => ops::list_sources(&self.db),
                "status" => ops::status(&self.db, a).map(|(o, mut d)| { d["identity"] = identity(); (o, d) }),
                "get" => ops::get(&self.db, a),
                "neighbors" => ops::neighbors(&self.db, a),
                "search" => crate::search::search(&self.db, a),
            "native_working_set" => crate::graph::working_set(&self.db, a),
            "resolve" => crate::resolve::resolve(&self.db, a),
                "answer" => ops::answer(&self.db, a),
                _ => Err(ops::unsupported(format!("{op} is not yet implemented in the Rust runtime"))),
            }
        })();
        let scope = if UNSCOPED.contains(&op) { J::Null } else { scope };
        match result {
            Ok((outcome, data)) => self.envelope(op, scope, outcome, data, json!([]), J::Null),
            Err(f) => self.envelope(op, scope, f.outcome, json!({}), json!([{"code": f.code, "message": f.message}]), J::Null),
        }
    }

    /// One JSON-RPC message -> optional response (notifications get none).
    pub fn handle(&self, msg: &J) -> Option<J> {
        let id = msg.get("id").cloned();
        let method = msg["method"].as_str().unwrap_or("");
        let result = match method {
            "initialize" => Ok(json!({"protocolVersion": msg["params"]["protocolVersion"].as_str().unwrap_or(PROTOCOL),
                "capabilities": {"tools": {"listChanged": false}},
                "serverInfo": {"name": SERVER_NAME, "version": VERSION},
                "instructions": surface()["instructions"]})),
            "ping" => Ok(json!({})),
            "tools/list" => Ok(json!({"tools": self.tools()})),
            "tools/call" => {
                let p = &msg["params"];
                let env = self.call(p["name"].as_str().unwrap_or(""), &p["arguments"]);
                let text = serde_json::to_string(&env).unwrap();
                let is_error = !matches!(env["outcome"].as_str(), Some("completed" | "no_op" | "partial" | "accepted" | "running"));
                Ok(json!({"content": [{"type": "text", "text": text}], "structuredContent": env, "isError": is_error}))
            }
            m if m.starts_with("notifications/") => return None,
            _ => Err(json!({"code": -32601, "message": format!("Method not found: {method}")})),
        };
        id.as_ref()?;
        Some(match result {
            Ok(r) => json!({"jsonrpc": "2.0", "id": id, "result": r}),
            Err(e) => json!({"jsonrpc": "2.0", "id": id, "error": e}),
        })
    }
}
