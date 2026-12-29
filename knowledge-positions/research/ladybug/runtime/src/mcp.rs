//! MCP surface on the official Rust MCP SDK (rmcp): one handler shared by stdio and the loopback HTTP owner.
//! Tool names, descriptions and schemas are the established public surface
//! (contract/surface.json, captured from the previous runtime). Availability is decided
//! by one table (`IMPLEMENTED`) that drives both tools/call and capabilities, so the
//! advertised capabilities and the callable behaviour cannot disagree (spec §3.6).
use serde_json::{json, Map, Value as J};
use std::sync::OnceLock;

use rmcp::model::{CallToolRequestParams, CallToolResponse, CallToolResult, Implementation, ListToolsResult, PaginatedRequestParams, ServerCapabilities, ServerConfig};
use rmcp::service::RequestContext;
use rmcp::{ErrorData, RoleServer, ServerHandler};

use crate::db::Db;
use crate::ops::{self, Done, Fault, DEST};

pub const SERVER_NAME: &str = "just-in-time-knowledge-ladybug";
pub const VERSION: &str = env!("JITK_RELEASE");

fn surface() -> &'static J {
    static S: OnceLock<J> = OnceLock::new();
    S.get_or_init(|| {
        let mut surface: J = serde_json::from_str(include_str!("../contract/surface.json")).expect("surface contract");
        let scope = surface["tools"]["resonance_activate_ladybug"]["input_schema"]["properties"]["scope"].clone();
        for (method, operation) in crate::resonance::CAPABILITIES {
            let name = format!("{operation}_ladybug");
            let mut properties = json!({"capability":{"const":format!("jitk.resonance.{method}")},
                "scope":scope.clone(),"question":{"type":"string","minLength":1},
                "ids":{"type":"array","items":{"type":"string","minLength":1},"uniqueItems":true},
                "limit":{"type":"integer","minimum":1,"maximum":200}});
            if *method == "tversky" {
                for key in ["alpha","beta","bias"] { properties[key]=json!({"type":"number","minimum":0,"maximum":1}); }
            }
            surface["tools"][&name]=json!({"description":format!("Execute the actual {method} library capability against scoped knowledge and recorded experience. Read only."),
                "input_schema":{"type":"object","properties":properties,"required":["scope","question","capability"],"additionalProperties":false},
                "annotations":{"read_only_hint":true,"destructive_hint":false,"idempotent_hint":true,"open_world_hint":false}});
            for list in ["plain_tools","workspace_tools"] { surface[list].as_array_mut().expect("tool list").push(json!(name)); }
        }
        surface
    })
}

/// Operations implemented in this runtime. Anything else in the surface answers
/// `unsupported` and is advertised as unsupported — never as available.
pub const IMPLEMENTED: &[&str] = &["capabilities", "list_projects", "native_list_sources", "status", "get", "neighbors", "search", "answer", "native_working_set", "resolve",
    "verify", "maintain", "scan", "enrich_deterministic", "native_list_databases", "native_create_database", "export_sources",
    "native_guide", "native_skill", "native_observation", "native_retrieval_feedback", "resonance_activate", "resonance_reinforce",
    "resonance_overlap", "resonance_tversky", "resonance_jaccard", "resonance_lucid_core",
    "rescan", "enrich", "native_register_database", "reset_knowledge", "reset_enrichment", "reset_all", "resonance_reset", "native_delete_database"];
/// Search methods implemented over admitted values.
pub const METHODS: &[&str] = crate::search::METHODS;

/// The 26 canonical operations and their class (contracts/mcp-operations.md "Canonical calls"):
/// R required, C conditional on an advertised capability, A privileged adapter/administrative.
/// capabilities accounts for every one (mcp-operations.md:7; requirements.md:122).
pub const CANONICAL: &[(&str, &str)] = &[("capabilities", "R"), ("list_projects", "R"), ("status", "R"), ("scan", "R"), ("rescan", "R"),
    ("enrich_deterministic", "R"), ("enrich", "R"), ("maintain", "R"), ("reset_knowledge", "R"), ("reset_enrichment", "R"), ("reset_all", "R"),
    ("reset_schema", "C/A"), ("answer", "R"), ("get", "R"), ("resolve", "R"), ("neighbors", "R"), ("search", "R"), ("export_sources", "R"),
    ("verify", "R"), ("rebuild", "R/A"), ("admit", "C/A"), ("put_vector", "C/A"), ("upsert_relation", "C/A"),
    ("resonance_activate", "C"), ("resonance_reinforce", "C"), ("resonance_reset", "C")];

/// Operations with effects; a `request_id` on these is a stable retry key (mcp-operations.md:13).
/// maintain is a mutation only with apply:true.
const MUTATIONS: &[&str] = &["scan", "rescan", "enrich_deterministic", "enrich", "maintain", "resonance_reinforce",
    "native_create_database", "native_delete_database",
    "reset_knowledge", "reset_enrichment", "reset_all", "resonance_reset"];

const UNSCOPED: &[&str] = &["capabilities", "list_projects", "native_skill", "native_guide", "native_list_databases", "native_create_database", "native_delete_database", "native_register_database"];

/// One request at a time through the request registry: a concurrent replay of the same request_id
/// waits for the first, then sees its recorded result (finding A9). Never held while a human is asked.
static REGISTRY: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// native_delete_database refuses, deleting nothing, when no human approval prompt can be shown.
pub const APPROVAL_UNAVAILABLE: &str = "Deleting a database needs explicit human approval through the client's own approval prompt (MCP elicitation). \
That needs a client that can show a human approval prompt over a direct stdio connection (jitk-ladybug mcp); ";

/// What the human answered in the client's approval prompt, as the server checked it.
pub enum Decision { Approved, ExportFirst, Refused(&'static str, String) }

/// Where a scan's explicit local selections pointed when the call arrived.
type Intended = Option<Vec<Option<std::path::PathBuf>>>;

/// One owner: its anchor database plus, in workspace mode, explicit routing to other managed databases.
pub struct Server { pub ws: crate::workspace::Workspace, pub workspace: bool }

/// Implementation identity, reported by capabilities and status.
/// The SDF release and immutable specification revision this runtime implements
/// (contracts/public-operations.md:13-23). Checked against the repository by
/// tests::spec_revision_matches_repository: a later SDF change fails the test until re-pinned,
/// so the runtime never silently claims a revision it was not built against.
pub const SDF_VERSION: &str = "1.9.0";
pub const SPEC_REVISION: &str = "4ff7d7442d0875f8842d53a45fc35a857d0823ca";

pub fn identity() -> J {
    json!({"framework_id": "jitk-kp-sdf", "sdf_version": SDF_VERSION, "spec_revision": SPEC_REVISION, "record_contract": "ukc/1",
        "implementation_id": "l00p3rl00p/barely-passable-ai-stuff/knowledge-positions/research/ladybug/runtime",
        "implementation_version": VERSION, "implementation_language": "Rust", "destination": DEST,
        "runtime_dependencies": {"native_destination": format!("lbug=={}", lbug::VERSION), "python": false},
        "conformance": {"status": "in_progress", "evidence": "see runtime/README.md; Phase 1 not established"}})
}

/// A web source is stored under a derived key, while callers know its address: `source_prefix` takes
/// either. An address that is not held is refused, because an empty result would look like an answer.
fn source_prefix(db: &Db, a: &J) -> Result<J, Fault> {
    let mut a = a.clone();
    for at in ["/options/source_prefix", "/question/options/source_prefix", "/filters/source_prefix"] {
        let Some(v) = a.pointer_mut(at) else { continue };
        let Some(url) = v.as_str().filter(|x| x.contains("://")).map(str::to_string) else { continue };
        let key = crate::text::remote_key(&url);
        let held = match &key { Some(k) => db.config(&format!("remote:{k}")).map_err(|e| ops::fault("native_error", e))?.is_some(), None => false };
        if !held { return Err(ops::fault("invalid_input", format!("source_prefix: no source is held under {url}. Give the complete address as native_list_sources_ladybug shows it, or a source key prefix"))) }
        *v = json!(key);
    }
    Ok(a)
}

impl Server {
    fn tool_names(&self) -> Vec<String> {
        let key = if self.workspace { "workspace_tools" } else { "plain_tools" };
        surface()[key].as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_string()).collect()
    }

    fn tools(&self) -> J { Self::tools_for(self.workspace) }

    fn tools_for(workspace: bool) -> J {
        let tools = &surface()["tools"];
        J::Array(surface()[if workspace { "workspace_tools" } else { "plain_tools" }].as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_string()).map(|n| {
            let t = &tools[n.as_str()];
            let mut o = Map::new();
            let op = n.trim_end_matches("_ladybug");
            let mut input = t["input_schema"].clone();
            let mut description = t["description"].as_str().unwrap_or("").to_string();
            if op == "search" {
                if workspace {
                    let single = input["properties"]["scope"].clone();
                    input["properties"]["scope"] = json!({"oneOf":[single,
                        {"type":"object","properties":{"projects":{"type":"array","items":{"type":"string","minLength":1},"minItems":1,"uniqueItems":true}},"required":["projects"],"additionalProperties":false},
                        {"type":"object","properties":{"all":{"const":true}},"required":["all"],"additionalProperties":false}
                    ]});
                }
                // Callable schema offers exactly the implemented methods (agrees with capabilities).
                input["properties"]["method"]["enum"] = json!(METHODS);
                input["properties"]["options"]["properties"]["methods"]["items"]["enum"] = json!(METHODS.iter().filter(|m| **m != "hybrid").collect::<Vec<_>>());
                description = format!("Discover canonical KPs from admitted knowledge. Methods: {}. Hybrid collects selected methods in first-seen order (default {}). ranked searches verified original passages. Ranked and fused retrieval page with pagination.next_cursor passed back as options.cursor (same query, scope and options). Default 50, max 200 KPs. Always ask for at least the top five and expect the answer within the top five, not necessarily first; if it is not there, that is a miss: requery. Do not reorder results toward an answer you presume. Results are leads with recorded identities; resolve an ID to verify its original.", METHODS.join(", "), crate::search::DEFAULT_HYBRID.join(", "));
                if workspace { description.push_str(" Workspace search also accepts scope.projects (selected domains) or scope.all:true (all managed domains). Returns native receipts per domain, with independent pagination and coverage."); }
            } else if !IMPLEMENTED.contains(&op) {
                description = format!("[Unsupported in this Rust runtime release; capabilities_ladybug reports availability] {description}");
            }
            o.insert("name".into(), json!(n));
            o.insert("description".into(), json!(description));
            o.insert("inputSchema".into(), input);
            let mut output = t["output_schema"].clone();
            if op == "search" {
                // A search over several domains echoes its selection and answers with one receipt per domain
                // (search_domains); a refusal of one echoes it too.
                output["properties"]["scope"]["anyOf"].as_array_mut().expect("search scope schema").extend([
                    json!({"type":"object","properties":{"projects":{"type":"array","items":{"type":"string"}}},"required":["projects"],"additionalProperties":false}),
                    json!({"type":"object","properties":{"all":{"const":true}},"required":["all"],"additionalProperties":false})]);
                for rule in output["allOf"].as_array_mut().expect("search result rule") {
                    rule["then"]["properties"]["data"] = json!({"anyOf":[
                        {"properties":{"results":{"type":"array"}},"required":["results"]},
                        {"properties":{"domains":{"type":"array"}},"required":["domains"]}]});
                }
            }
            if !output.is_null() { o.insert("outputSchema".into(), output); }
            if let Some(a) = t["annotations"].as_object() {
                // The captured surface records annotations with snake_case keys (read_only_hint ...).
                // MCP's ToolAnnotations are camelCase (readOnlyHint ...); rmcp's typed model keeps only
                // those, and clients only read those. Same values, spec key names.
                let camel = |k: &str| k.split('_').enumerate().map(|(i, w)| if i == 0 { w.to_string() } else { w[..1].to_uppercase() + &w[1..] }).collect::<String>();
                o.insert("annotations".into(), J::Object(a.iter().map(|(k, v)| (camel(k), v.clone())).collect()));
            }
            J::Object(o)
        }).collect())
    }

    /// Synchronous envelopes default to null; queued operations attach their operation ID.
    /// `db` is the database the call actually acted on; None when no database was resolved (an
    /// unknown tool, invalid arguments or an unresolved scope), so an error never names a database
    /// the caller did not select (mcp-operations.md:11: never infer another target).
    fn envelope(&self, db: Option<&Db>, op: &str, scope: J, outcome: &str, mut data: J, errors: J) -> J {
        if let (Some(d), Some(db)) = (data.as_object_mut(), db) {
            d.insert("database".into(), json!(db.name()));
            d.insert("database_binding".into(), json!(db.binding));
        }
        json!({"operation": op, "destination": DEST, "scope": scope, "outcome": outcome, "data": data, "errors": errors, "operation_id": J::Null})
    }

    /// Why a canonical operation is unavailable (the same reason capabilities lists).
    fn capabilities_reason(&self, op: &str) -> String {
        let names = self.tool_names();
        let exposed = names.iter().any(|n| n == &format!("{op}_ladybug"));
        let workspace_only = surface()["workspace_tools"].as_array().into_iter().flatten().any(|n| n == &json!(format!("{op}_ladybug")));
        let class = CANONICAL.iter().find(|(c, _)| *c == op).map(|(_, k)| *k).unwrap_or("");
        if exposed { "not yet implemented in the Rust runtime; the tool answers unsupported_operation".to_string() }
        else if workspace_only { "exposed only when the owner runs in workspace mode (JITK_MCP_WORKSPACE=1, the operator's write grant)".to_string() }
        else if class.contains('A') { "privileged adapter/administrative call; not exposed to consumers by this runtime (mcp-operations.md:17)".to_string() }
        else { "not implemented in the Rust runtime and not exposed as a tool".to_string() }
    }

    fn capabilities(&self, db: &Db) -> Done {
        let names = self.tool_names();
        let exposed = |op: &str| names.iter().any(|n| n == &format!("{op}_ladybug"));
        // Canonical operations: every one is listed with availability and, when unavailable, why.
        let mut operations = Map::new();
        for (op, class) in CANONICAL {
            let a = if exposed(op) && IMPLEMENTED.contains(op) { json!({"availability": "supported", "class": class, "tool": format!("{op}_ladybug")}) }
                else {
                    let reason = self.capabilities_reason(op);
                    json!({"availability": "unsupported", "class": class, "reason": reason})
                };
            operations.insert(op.to_string(), a);
        }
        // Native extensions: exposed tools outside the canonical set, listed with schema, purpose
        // and effects (mcp-operations.md:77). Their names are the established public tool names.
        let tools = &surface()["tools"];
        let mut extensions: Vec<J> = names.iter().filter_map(|n| {
            let op = n.trim_end_matches("_ladybug");
            if CANONICAL.iter().any(|(c, _)| *c == op) { return None }
            let t = &tools[n];
            let h = |k: &str| t["annotations"][k].as_bool();
            Some(json!({"name": op, "tool": n, "purpose": t["description"], "input_schema": t["input_schema"],
                "effects": {"read_only": h("read_only_hint"), "destructive": h("destructive_hint"), "idempotent": h("idempotent_hint"), "open_world": h("open_world_hint")},
                "availability": if IMPLEMENTED.contains(&op) { "supported" } else { "unsupported" }}))
        }).collect();
        if self.workspace {
            extensions.extend(diagnostics::tools().into_iter().map(|t| {
                let name = t["name"].as_str().unwrap_or("");
                json!({"name": name.trim_end_matches("_ladybug"), "tool": name,
                    "purpose": t["description"], "input_schema": t["inputSchema"],
                    "effects": {"read_only": matches!(name, "logging_read_ladybug" | "logging_status_ladybug"), "destructive": false, "open_world": false},
                    "availability": if diagnostics::available() { "supported" } else { "unsupported" }})
            }));
        }
        // SDF-NATIVE-01 / MCP-06: discovered from the running engine (native_inventory.rs).
        let algos = &surface()["tools"]["neighbors_ladybug"]["input_schema"]["properties"]["filters"]["properties"]["algorithm"]["enum"];
        let (native_inventory, algorithms) = crate::native_inventory::inventory(db, &json!(METHODS), algos);
        // serde_json 1.0.157 no longer accepts a statement block as an object value inside
        // json!; prepare the same capability identity before entering the macro.
        let mut capability_identity = identity();
        capability_identity["database"] = json!(db.name());
        capability_identity["database_binding"] = json!(db.binding);
        capability_identity["read_only"] = json!(!self.workspace);
        Ok(("completed", json!({
            "identity": capability_identity,
            "workspace": {"enabled": self.workspace},
            "native_inventory": native_inventory,
            "algorithms": algorithms,
            "operations": operations,
            "extensions": extensions,
            // mcp-operations.md, Cancellation control: what stops a running call, and where nothing does.
            "cancellation": {"method": "MCP notifications/cancelled for the running request, on a direct stdio connection",
                "effect": "a running read is interrupted; a write finishes its current transaction and nothing further starts; committed work stays",
                "outcome": "a mutation sent with a request_id records completed and unfinished scope; repeat it to read the record",
                "unavailable": "the shared HTTP owner and its proxies, and maintenance jobs after their operation_id is returned: disconnecting does not stop them"},
            "methods": METHODS,
            // answer: every supported question kind, named (mcp-operations.md:55-63; spec §3.6).
            "answer_kinds": {"supported": ops::ANSWER_KINDS,
                "count_methods": ["exact", "lexical", "structural"],
                "list_methods": "any advertised search method",
                "neighbors": "same filters as neighbors_ladybug; a bounded page is partial and names its cursor"},
            "method_guidance": {
                "exact": "Identity, exact source key or recorded name; admitted values only.",
                "structural": "Recorded source/unit location structure; admitted values only.",
                "lexical": "Literal recorded values (names, lexical text, ingest-mode native text); reference-only text not indexed.",
                "vector": "Legacy lexical-hash proximity over recorded profiles; a lead, not evidence.",
                "ngram_vector": "Signed n-gram proximity over current-binding recorded profiles; a lead, not evidence.",
                "hybrid": format!("Ordered native contributions from selected methods (default {}). Ranked original reads only when explicitly selected.", crate::search::DEFAULT_HYBRID.join(", ")),
                "ranked": "Reads and verifies originals at query time; pages with options.cursor."},
            "ranked_continuation": {"cursor": "pagination.next_cursor, passed back as options.cursor with the same query, scope and options",
                "default_rows": crate::ranked::DEFAULT_ROWS, "page_rows": crate::ranked::PAGE_ROWS, "ttl_seconds": crate::ranked::TTL_SECONDS},
            "retrieval_boundary": "get, neighbors, answer and every search method except ranked read admitted knowledge only; ranked search and resolve read and verify originals",
            "profiles": [{"space": crate::text::LEXICAL_SPACE, "dimensions": 512, "method": "vector", "available": true},
                         {"space": crate::text::NGRAM_SPACE, "dimensions": 512, "method": "ngram_vector", "available": true},
                         {"space": crate::similarity::semantic_space(), "dimensions": 256, "method": "semantic_vector", "available": crate::similarity::semantic_space().is_some()}],
            "vector_metrics": ["cosine", "distance", "dot_product", "inner_product"],
        })))
    }

    /// The database a call acts on: the anchor for unscoped operations, otherwise exactly the one
    /// named by scope.project (other managed databases only in workspace mode).
    fn route(&self, op: &str, a: &J) -> Result<std::sync::Arc<Db>, Fault> {
        if UNSCOPED.contains(&op) { return Ok(self.ws.anchor().clone()) }
        let sc = &a["scope"];
        // scope.partition is the optional native working-scope identifier (mcp-operations.md:11).
        // Ladybug has no native partition below the database, so it is refused as unsupported, by name.
        if sc.get("partition").is_some_and(|p| !p.is_null()) {
            return Err(ops::unsupported("scope.partition is not supported: Ladybug has no native working-scope partition below a database; omit partition and select the database with scope.project"));
        }
        let Some(project) = sc["project"].as_str() else {
            return Err(ops::fault("invalid_scope", "Project is absent, unavailable or ambiguous; select an exact managed database"));
        };
        self.ws.route(project, self.workspace)
    }

    /// Validate arguments against the tool's advertised inputSchema (the same schema tools/list
    /// returns), so the advertised constraints are the enforced ones (MCP-02 checklist:7) and
    /// malformed input is refused by name (MCP-05 checklist:10). Unknown keys are refused: every
    /// advertised schema declares additionalProperties:false, and an ignored key can silently widen
    /// a mutation (an unknown `path` on scan otherwise scans the whole root).
    fn validate(&self, name: &str, a: &J) -> Result<(), Fault> {
        use std::collections::HashMap;
        static V: OnceLock<HashMap<String, jsonschema::Validator>> = OnceLock::new();
        let validators = V.get_or_init(|| {
            // Both tool lists, so the plain and workspace owners validate with the identical schema.
            let all = Server { ws: crate::workspace::Workspace::new(self.ws.anchor().clone()), workspace: true };
            let mut m = HashMap::new();
            for t in all.tools().as_array().into_iter().flatten().chain(self.tools().as_array().into_iter().flatten()) {
                if let (Some(n), Ok(v)) = (t["name"].as_str(), jsonschema::validator_for(&t["inputSchema"])) { m.insert(n.to_string(), v); }
            }
            m
        });
        let Some(v) = validators.get(name) else { return Ok(()) };
        let a = if a.is_null() { json!({}) } else { a.clone() };
        let errors: Vec<_> = v.iter_errors(&a).collect();
        if errors.is_empty() { return Ok(()) }
        let at = |e: &jsonschema::ValidationError| { let p = e.instance_path().to_string(); if p.is_empty() { "arguments".to_string() } else { p } };
        // A missing or malformed scope is a scope problem (mcp-operations.md:75 invalid_scope).
        if errors.iter().all(|e| e.instance_path().to_string().starts_with("/scope") || e.to_string().contains("\"scope\" is a required property")) {
            return Err(self.scope_fault(errors.iter().map(|e| format!("{}: {e}", at(e))).collect::<Vec<_>>().join("; ")));
        }
        // An unadvertised search method keeps its typed code and names the advertised methods.
        // A malformed canonical ID keeps the UKC typed failure (invalid_identity).
        let is_id = |p: &str| p == "/id" || p.starts_with("/ids") || p == "/question/id" || p == "/target/id";
        let code = if name == "search_ladybug" && errors.iter().any(|e| e.instance_path().to_string() == "/method") { "unsupported_method" }
            else if errors.iter().all(|e| is_id(&e.instance_path().to_string())) { "invalid_identity" } else { "invalid_input" };
        // Name the whole valid set where a bare enum/oneOf message would hide it (M7, R2).
        let explain = |e: &jsonschema::ValidationError| -> String {
            let p = e.instance_path().to_string();
            if name == "search_ladybug" && p == "/method" { return format!("/method: {} is not an advertised method; use one of: {}", e.instance(), METHODS.join(", ")) }
            if name == "answer_ladybug" && p.starts_with("/question") {
                return format!("{}: {e}. question is an object: {{kind:\"count\"|\"list\", query, method}} or {{kind:\"get\"|\"resolve\", id}} or {{kind:\"neighbors\", id, filters?}}", at(e))
            }
            format!("{}: {e}", at(e))
        };
        let detail: Vec<String> = errors.iter().take(3).map(explain).collect();
        let more = if errors.len() > 3 { format!(" (+{} more)", errors.len() - 3) } else { String::new() };
        Err(ops::fault(code, format!("invalid arguments for {name}: {}{more}; see this tool's inputSchema", detail.join("; "))))
    }

    /// invalid_scope that names the safe next step: the selectable projects (workspace mode lists
    /// the managed databases, which native_list_databases already shows; otherwise the bound project).
    fn scope_fault(&self, why: impl Into<String>) -> Fault {
        let why = why.into();
        let choices = if self.workspace {
            self.ws.list().ok().map(|(_, d)| d["receipt"]["databases"].as_array().into_iter().flatten()
                .filter(|r| r["availability"] == "available").filter_map(|r| r["authority"].as_str().map(str::to_string)).collect::<Vec<_>>())
                .unwrap_or_default()
        } else { vec![self.ws.anchor().authority.clone()] };
        ops::fault("invalid_scope", format!("{why}. Select one project with scope:{{\"project\": NAME}}; available: {}{}",
            choices.join(", "), if self.workspace { " (native_list_databases_ladybug lists them with availability)" } else { "" }))
    }

    /// tools/call -> structured envelope. A mutation carrying `request_id` goes through the request
    /// registry first (mcp-operations.md:13 "repeated acknowledged requests must not duplicate
    /// effects"; personas.md:51 "a conflicting operation ID is rejected").
    /// Explicit workspace-wide retrieval; each domain retains its native receipt and cursor.
    fn search_domains(&self, a: &J) -> J {
        let scope = a["scope"].clone();
        let fail = |message: &str| self.envelope(None, "search", scope.clone(), "failed", json!({}), json!([{"code":"invalid_scope","message":message}]));
        if !self.workspace { return fail("Multi-domain search requires an authorized workspace"); }
        if let Err(f) = self.validate("search_ladybug", a) { return self.envelope(None, "search", scope.clone(), f.outcome, json!({}), json!([{"code":f.code,"message":f.message}])); }
        if a["options"]["cursor"].is_string() { return fail("Continue each domain separately using its native cursor"); }
        let mut projects = std::collections::BTreeSet::new();
        if scope["all"].as_bool() == Some(true) {
            match self.ws.list() {
                Ok((_, d)) => {
                    for row in d["receipt"]["databases"].as_array().into_iter().flatten() {
                        if let Some(p) = row["authority"].as_str().or_else(|| row["name"].as_str()) { projects.insert(p.to_string()); }
                    }
                }
                Err(f) => return self.envelope(None, "search", scope.clone(), f.outcome, json!({}), json!([{"code":f.code,"message":f.message}])),
            }
        } else if let Some(ps) = scope["projects"].as_array() {
            for p in ps.iter().filter_map(J::as_str) { projects.insert(p.to_string()); }
        }
        if projects.is_empty() { return fail("No domains selected"); }
        let mut domains = Vec::new();
        for project in projects {
            let mut args = a.clone();
            args["scope"] = json!({"project":project});
            let receipt = self.call("search_ladybug", &args);
            domains.push(receipt);
        }
        let complete = domains.iter().all(|d| d["outcome"] == "completed" || d["outcome"] == "no_op");
        let any = domains.iter().any(|d| d["outcome"] == "completed" || d["outcome"] == "no_op" || d["outcome"] == "partial");
        self.envelope(None, "search", scope, if complete {"completed"} else if any {"partial"} else {"failed"},
            json!({"domains":domains,"coverage":{"complete":complete},"limit_basis":"per domain","ranking_basis":"native per-domain ranking"}), json!([]))
    }

    pub fn call(&self, name: &str, a: &J) -> J {
        if name == "search_ladybug" && (a["scope"].get("projects").is_some() || a["scope"].get("all").is_some()) { return self.search_domains(a); }
        let op = name.strip_suffix("_ladybug").unwrap_or(name);
        if let Some(env) = self.via_owner(name, op, a) { return env }
        // Explicit selections are resolved before any wait (request registry, writer) and compared after.
        let intended = if matches!(op, "scan" | "rescan") && a["sources"].is_array() { self.route(op, a).ok().map(|db| crate::admit::selected_targets(&db, a)) } else { None };
        let mutation = MUTATIONS.contains(&op) && (op != "maintain" || a["apply"] == json!(true));
        match (mutation, a.get("request_id").and_then(J::as_str)) {
            (true, Some(rq)) => {
                let _g = REGISTRY.lock().unwrap_or_else(|e| e.into_inner());
                self.call_once(name, op, a, rq, &intended)
            }
            _ => self.dispatch(name, a, &intended),
        }
    }

    /// Cross-database routing: a scoped call for another managed database that a running owner
    /// holds goes to that owner over its authenticated loopback endpoint; it is never opened here.
    /// None = handle locally (anchor, free database, no announced owner, or any other fault, which
    /// the normal path reports). Runs before the request registry: the target owner records the
    /// request_id in its own registry, so a replay through either owner is answered once.
    fn via_owner(&self, name: &str, op: &str, a: &J) -> Option<J> {
        if UNSCOPED.contains(&op) || !self.workspace { return None }
        let project = a["scope"]["project"].as_str()?;
        let path = match self.ws.route(project, true) { Err(f) if f.code == "database_busy" => self.ws.managed_path(project)?, _ => return None };
        let port = crate::service::endpoint(&path)?;
        Some(match crate::service::forward(&path, port, name, a) {
            Ok(mut env) => {
                if let Some(d) = env["data"].as_object_mut() {
                    d.insert("routed_via".into(), json!({"owner": format!("127.0.0.1:{port}"), "basis": "the database is held by its own running owner; this call was forwarded to it and its binding verified"}));
                }
                env
            }
            Err((code, message, dispatched)) => self.envelope(None, op, a.get("scope").cloned().unwrap_or(J::Null), if dispatched { "unknown" } else { "failed" },
                json!({"recovery": {"automatic_retry": false, "dispatched": dispatched}}), json!([{"code": code, "message": message}])),
        })
    }

    /// The registry lives in the database the request acts on (JConfig `mcp_request:<id>`); an
    /// unscoped create_database records it in the owner's anchor database, because the database it
    /// creates does not exist yet. The digest binds the operation and its full arguments (canonical
    /// JSON), so the same id with any other operation, name or payload is refused.
    fn call_once(&self, name: &str, op: &str, a: &J, rq: &str, intended: &Intended) -> J {
        // The registry is server-wide: one table in the owner's anchor database for every mutation,
        // whichever database it targets, so one request_id can never produce effects in two
        // databases (mcp-operations.md:13). The target database still has to resolve first; an
        // invalid call goes the normal path, which reports it and records nothing.
        let target = if UNSCOPED.contains(&op) { Ok(self.ws.anchor().clone()) } else { self.validate(name, a).and_then(|_| self.route(op, a)) };
        let Ok(target) = target else { return self.dispatch(name, a, intended) };
        if let Some(answer) = self.registry_check(op, &target, a, rq) { return answer }
        // Noted before the work so a lost reply can be seen by status. It never blocks a resubmit:
        // only registry_check's `mcp_request:` record answers a repeated request.
        self.note_pending(op, &target, rq);
        let env = self.dispatch(name, a, intended);
        if matches!(env["outcome"].as_str(), Some("failed" | "blocked" | "unsupported")) { self.clear_pending(rq) }
        // Dispatch releases its writer guard before returning; serialize the registry write
        // with native mutations and background enrichment. delete_finish already holds it.
        let _writer = crate::touch1::writer();
        // What happened is recorded even when the caller has stopped the request.
        crate::touch1::detached(|| self.registry_record(op, &target, a, rq, env))
    }

    fn note_pending(&self, op: &str, target: &Db, rq: &str) {
        let _writer = crate::touch1::writer();
        let rec = json!({"operation": op, "database": target.name()});
        // Best effort: an owner that cannot write it reports the request as unknown to status.
        let _ = self.ws.anchor().q("MERGE (n:JConfig {id:$id}) SET n.value=$v", vec![("id", lbug::Value::String(format!("mcp_pending:{rq}"))), ("v", crate::admit::value_list(crate::admit::encode(&rec)))]);
    }

    fn clear_pending(&self, rq: &str) {
        let _writer = crate::touch1::writer();
        let _ = self.ws.anchor().q("MATCH (n:JConfig {id:$id}) DELETE n", vec![("id", lbug::Value::String(format!("mcp_pending:{rq}")))]);
    }

    /// The recorded outcome of an acknowledged mutation, for the database it acted on. A request
    /// that was never acknowledged has no record: nothing is inferred about it.
    fn operation_status(&self, db: &Db, id: &str) -> Result<(&'static str, J), ops::Fault> {
        let unknown = || ops::fault("invalid_input", "Unknown operation ID: no acknowledged result is recorded for it in this project; inspect native state");
        let read = |prefix: &str| self.ws.anchor().config(&format!("{prefix}:{id}")).map_err(|e| ops::fault("unknown_outcome", format!("request registry unreadable ({e})")));
        let (rec, acknowledged) = match read("mcp_request")? { Some(r) => (r, true), None => (read("mcp_pending")?.ok_or_else(unknown)?, false) };
        // A consumer owner cannot see operator operations, and no project sees another's.
        let operator = rec["operation"].as_str().is_none_or(|o| !matches!(o, "rescan" | "enrich" | "resonance_reinforce"));
        if rec["database"].as_str() != Some(db.name().as_str()) || (operator && !self.workspace) { return Err(unknown()) }
        let mut status = json!({"operation_id": id, "operation": rec["operation"], "state": "completed", "outcome": rec["result"]["outcome"]});
        let mut data = json!({"identity": identity()});
        if !acknowledged {
            status["state"] = json!("unknown");
            status["outcome"] = json!("unknown");
            data["recovery"] = json!({"action": "reconcile_native_state", "automatic_retry": false});
        }
        data["status"] = status;
        Ok(("completed", data))
    }

    /// The digest names the target database explicitly (as well as the full arguments): the same
    /// request_id against another project is a different request.
    fn registry_digest(op: &str, target: &Db, a: &J) -> String {
        crate::text::sha_hex(crate::admit::dump(&json!([op, target.name(), a])).as_bytes())
    }

    /// The registry's answer for a request_id already seen (replay no_op, conflict, or unreadable);
    /// None for a new request. Callers hold REGISTRY.
    fn registry_check(&self, op: &str, target: &Db, a: &J, rq: &str) -> Option<J> {
        let digest = Self::registry_digest(op, target, a);
        match self.ws.anchor().config(&format!("mcp_request:{rq}")) {
            Ok(Some(prev)) if prev["digest"].as_str() != Some(digest.as_str()) => {
                let scope = if UNSCOPED.contains(&op) { J::Null } else { a.get("scope").cloned().unwrap_or(J::Null) };
                Some(self.envelope(Some(target), op, scope, "failed", json!({"recovery": {"action": "choose_distinct_request_id", "automatic_retry": false}}),
                    json!([{"code": "operation_conflict", "message": format!("request_id {rq:?} was already used for a different request ({} on {}); nothing changed. Use a new request_id for a new request.", prev["operation"].as_str().unwrap_or("?"), prev["database"].as_str().unwrap_or("this owner"))}])))
            }
            Ok(Some(prev)) if prev["state"] == "pending" => {
                Some(self.envelope(Some(target),op,a["scope"].clone(),"unknown",json!({"recovery":{"automatic_retry":false,"action":"inspect_status"}}),
                    json!([{"code":"unknown_outcome","message":"A durable request intent exists without a terminal receipt; reconcile before retrying."}])))
            }
            Ok(Some(prev)) => {
                if op == "maintain" && !matches!(prev["result"]["outcome"].as_str(),Some("completed"|"no_op"|"partial")) {return Some(prev["result"].clone())}
                // Same request again: report the recorded result; nothing is applied twice.
                let mut env = prev["result"].clone();
                env["outcome"] = json!("no_op");
                if let Some(d) = env["data"].as_object_mut() {
                    d.insert("replay".into(), json!({"request_id": rq, "original_outcome": prev["result"]["outcome"], "meaning": "this request_id was already applied; the recorded result is returned and nothing changed"}));
                }
                Some(env)
            }
            Ok(None) => None,
            Err(e) => Some(self.envelope(Some(target), op, a.get("scope").cloned().unwrap_or(J::Null), "unknown", json!({}),
                json!([{"code": "unknown_outcome", "message": format!("request registry unreadable ({e}); nothing was executed; inspect status before retry")}]))),
        }
    }

    fn registry_write(&self,rq:&str,rec:&J)->Result<(),String>{
        let db=self.ws.anchor().clone();
        let tx=db.begin()?;
        tx.q("MERGE (n:JConfig {id:$id}) SET n.value=$v",vec![("id",lbug::Value::String(format!("mcp_request:{rq}"))),("v",crate::admit::value_list(crate::admit::encode(rec)))])?;
        tx.commit()
    }
    /// Record acknowledged effects; maintenance also records terminal failures.
    fn registry_record(&self, op: &str, target: &Db, a: &J, rq: &str, env: J) -> J {
        if op == "maintain" || matches!(env["outcome"].as_str(), Some("completed" | "no_op" | "partial")) {
            let rec=json!({"digest":Self::registry_digest(op,target,a),"operation":op,"database":target.name(),"scope":a["scope"],"state":"terminal","result":env});
            if let Err(e)=self.registry_write(rq,&rec){
                let mut env=env;
                env["outcome"]=json!("unknown");
                env["errors"]=json!([{"code":"unknown_outcome","message":format!("The terminal receipt could not be recorded ({e}); inspect status before retrying.")}]);
                return env;
            }
        }
        env
    }

    /// native_delete_database, before the human is asked (no effect, REGISTRY held only inside):
    /// the tool must exist on this owner (workspace mode), the arguments must validate, a replayed
    /// or conflicting request_id is answered by the registry without asking again, and every
    /// refusal (invalid or unknown name, anchor/default, in use) happens first.
    /// Err is the finished envelope to return; Ok is the plan to put to the human.
    pub fn delete_prepare(&self, name: &str, a: &J) -> Result<crate::workspace::DeletePlan, J> {
        let op = "native_delete_database";
        if !self.tool_names().iter().any(|n| n == name) || self.validate(name, a).is_err() { return Err(self.dispatch(name, a, &None)) }
        let anchor = self.ws.anchor().clone();
        if let Some(rq) = a.get("request_id").and_then(J::as_str) {
            let _g = REGISTRY.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(answer) = self.registry_check(op, &anchor, a, rq) { return Err(answer) }
        }
        self.ws.delete_plan(a).map_err(|f| self.envelope(Some(&anchor), op, J::Null, f.outcome, json!({}), json!([{"code": f.code, "message": f.message}])))
    }

    /// The human approval prompt's text (user decisions 2026-12-09), carried in the elicitation.
    pub fn delete_prompt(plan: &crate::workspace::DeletePlan) -> String {
        let w = &plan.warning;
        let n = &plan.name;
        format!("Delete the JITK Ladybug database {n:?}?\n\n1. {}\n2. {}\n3. {}\n4. {}\n\nChoose \"delete\" and type the database name {n} exactly to delete it. \
Choose \"export first\" to delete nothing now and save the source list first. Choose \"cancel\" to keep it.",
            w["no_backup"].as_str().unwrap_or(""), w["export_first"].as_str().unwrap_or(""), w["normal_mode"].as_str().unwrap_or(""), w["kept"].as_str().unwrap_or(""))
    }

    /// native_delete_database, after the human answered (or could not be asked). Only
    /// Decision::Approved deletes; every other answer returns `blocked` with nothing deleted, and a
    /// blocked result is never recorded under its request_id, so the same id may ask again.
    pub fn delete_finish(&self, a: &J, plan: &crate::workspace::DeletePlan, decision: Decision) -> J {
        let op = "native_delete_database";
        let anchor = self.ws.anchor().clone();
        let blocked = |code: &str, message: String, next: J| self.envelope(Some(&anchor), op, J::Null, "blocked",
            json!({"deleted": false, "database_name": plan.name, "warning": plan.warning, "export": plan.export, "next": next}),
            json!([{"code": code, "message": message}]));
        match decision {
            Decision::ExportFirst => blocked("export_requested", format!("The human chose to save the source list first; nothing was deleted. Run the export call in data.export.calls, then ask again to delete {}.", plan.name),
                json!("run data.export.calls; deleting later needs a new approval")),
            Decision::Refused(code, why) => blocked(code, format!("{why}; nothing was deleted"), json!("nothing to do; the database is unchanged")),
            Decision::Approved => {
                let rq = a.get("request_id").and_then(J::as_str);
                let _g = REGISTRY.lock().unwrap_or_else(|e| e.into_inner());
                // Another call may have used this request_id while the human was asked.
                if let Some(rq) = rq { if let Some(answer) = self.registry_check(op, &anchor, a, rq) { return answer } }
                // The deletion waits for any running native write (including the touch-1 worker)
                // and holds the same writer lock while the database is removed.
                let _w = crate::touch1::writer();
                let env = match self.ws.delete_execute(plan) {
                    Ok((outcome, data)) => self.envelope(Some(&anchor), op, J::Null, outcome, data, json!([])),
                    Err(f) if f.code == "approval_declined" => blocked(f.code, f.message, json!("ask again; the new file needs its own approval")),
                    Err(f) => self.envelope(Some(&anchor), op, J::Null, f.outcome, json!({}), json!([{"code": f.code, "message": f.message}])),
                };
                match rq { Some(rq) => self.registry_record(op, &anchor, a, rq, env), None => env }
            }
        }
    }

    /// One tools/call without the request registry.
    fn dispatch(&self, name: &str, a: &J, intended: &Intended) -> J {
        let op = name.strip_suffix("_ladybug").unwrap_or(name);
        let known = self.tool_names().iter().any(|n| n == name);
        let scope = a.get("scope").cloned().unwrap_or(J::Null);
        let mut used: Option<std::sync::Arc<Db>> = None;
        // One native write transaction at a time: mutations and the touch-1 worker share one lock.
        let writing = MUTATIONS.contains(&op) && (op != "maintain" || a["apply"] == json!(true));
        let writer = if writing { Some(crate::touch1::writer()) } else { None };
        let result: Done = (|| {
            if !known {
                // A canonical operation this runtime does not expose answers the contract's typed
                // `unsupported` outcome (mcp-operations.md:13) with the reason capabilities gives.
                if CANONICAL.iter().any(|(c, _)| *c == op) {
                    let reason = self.capabilities_reason(op);
                    return Err(ops::unsupported(format!("{op} is a canonical operation this runtime does not support: {reason}")))
                }
                return Err(ops::fault("unsupported_operation", format!("unknown tool {name}; tools/list and capabilities_ladybug name the available tools")))
            }
            self.validate(name, a)?;
            let db = self.route(op, a).map_err(|f| if f.code == "invalid_scope" { self.scope_fault(f.message.trim_end_matches('.').to_string()) } else { f })?;
            used = Some(db.clone());
            let db = &*db;
            let held;
            let a = if matches!(op, "search" | "answer" | "native_working_set") { held = source_prefix(db, a)?; &held } else { a };
            if intended.as_ref().is_some_and(|before| *before != crate::admit::selected_targets(db, a)) {
                return Err(ops::fault("source_changed", "Explicit source identity changed while queued; retry using the intended exact source; nothing changed"))
            }
            match op {
                "native_list_databases" => self.ws.list(),
                "native_create_database" => self.ws.create(a),
                // Reached only where no human approval prompt can be shown (the HTTP owner and its
                // proxies); stdio goes through delete_prepare/delete_finish. Every refusal still
                // comes first; then it fails closed. There is no bypass.
                "native_delete_database" => self.ws.delete_plan(a).and_then(|_| Err(Fault { code: "approval_unavailable", outcome: "blocked",
                    message: format!("{APPROVAL_UNAVAILABLE}this owner serves stateless HTTP, which cannot send the approval prompt to the client. Nothing was deleted.") })),
                "capabilities" => self.capabilities(db),
                "list_projects" => ops::list_projects(db),
                "native_list_sources" => ops::list_sources(db),
                // Contract default is the fresh audit (surface.json status_ladybug); mode:summary gives
                // native counts. Operations finish synchronously; an operation_id is the request_id of a
                // mutation whose result was recorded, looked up here without running anything.
                "status" if a.get("operation_id").is_some_and(|x| !x.is_null()) => self.operation_status(db, a["operation_id"].as_str().unwrap_or("")),
                "status" if a["mode"] != "summary" => crate::maintain::audit(db, &a["scope"]).map(|r| ("completed", json!({
                    "identity": identity(),
                    "status": {"mode": "audit", "service": "available", "health": r["health"], "findings": r["findings"], "coverage": r["coverage"]}}))),
                "status" => ops::status(db, a).map(|(o, mut d)| { d["identity"] = identity(); d["retrieval_metrics"] = crate::tools::metrics_snapshot(); (o, d) }),
                "verify" => crate::maintain::verify(db, a),
                // apply:true writes through the owner's writable Db (opened read-write by mcp/shared-service).
                // mcp-operations.md:49 "Maintenance apply requires explicit authorization." The grant is
                // the operator's, not the caller's: an owner started in workspace mode (JITK_MCP_WORKSPACE=1,
                // the same grant that exposes scan/rescan/enrich_deterministic) may apply repairs.
                // Audit (apply false/absent) is read-only and always available.
                "maintain" if a["apply"] == json!(true) && !self.workspace => Err(ops::fault("unauthorized",
                    "maintain apply:true requires operator authorization (owner started with JITK_MCP_WORKSPACE=1); audit with apply:false is available")),
                "maintain" => crate::maintain::maintain(db, a),
                "scan" => crate::admit::scan(db, a),
                "enrich_deterministic" => crate::enrich::enrich_deterministic(db, a),
                "get" => ops::get(db, a),
                "neighbors" => ops::neighbors(db, a),
                "search" => crate::search::search(db, a),
                "native_working_set" => crate::graph::working_set(db, a),
                "resolve" => crate::resolve::resolve(db, a),
                "answer" => ops::answer(db, a),
                // Source references only (contracts/public-operations.md export_sources).
                "export_sources" => ops::export_sources(db),
                "native_guide" => crate::tools::guide(db, a, &|o| IMPLEMENTED.contains(&o) && self.tool_names().iter().any(|n| n == &format!("{o}_ladybug")),
                    if self.workspace { self.ws.list().ok().map(|(_, d)| d["receipt"]["databases"].as_array().into_iter().flatten().filter_map(|r| r["name"].as_str().map(str::to_string)).collect()) } else { None }),
                "native_skill" => crate::tools::native_skill(a),
                "native_observation" => crate::tools::native_observation(db, a),
                "native_retrieval_feedback" => crate::tools::feedback(db, a),
                "resonance_activate" => crate::resonance::activate(db, a),
                "resonance_overlap" | "resonance_tversky" | "resonance_jaccard" | "resonance_lucid_core" => crate::resonance::capability(db, op, a),
                "resonance_reinforce" => crate::resonance::reinforce(db, a),
                "rescan" => crate::tools::rescan(db, a),
                // Destructive resets (mcp-operations.md:29-31, :49): confirm:true never replaces
                // authorization; the grant is the operator's workspace mode, as for maintain apply.
                "reset_knowledge" | "reset_enrichment" | "reset_all" | "resonance_reset" if !self.workspace => Err(ops::fault("unauthorized",
                    format!("{op} requires operator authorization (owner started with JITK_MCP_WORKSPACE=1); nothing changed"))),
                "reset_knowledge" => crate::reset::reset_knowledge(db, a),
                "reset_enrichment" => crate::reset::reset_enrichment(db, a),
                "reset_all" => crate::reset::reset_all(db, a),
                "resonance_reset" => crate::resonance::reset(db, a),
                "enrich" => crate::tools::enrich(db, a),
                "native_register_database" => { self.ws.refuse_copy(a["name"].as_str().unwrap_or(""))?; crate::tools::register_database(a) }
                _ => Err(ops::unsupported(format!("{op} is not yet implemented in the Rust runtime"))),
            }
        })();
        drop(writer);
        // Focus Scan awaits its remaining stages here; they take the writer themselves, per batch.
        let result = match (result, &used) { (Ok((o, d)), Some(db)) if op == "rescan" => Ok(crate::tools::focus_scan(db, o, d)), (r, _) => r };
        let scope = if UNSCOPED.contains(&op) { J::Null } else { scope };
        match result {
            Ok((outcome, mut data)) => {
                // Touch 1 after a committed intake (lifecycle.md:70), queued to the hosted owner's worker.
                if let (Some(db), true) = (used.as_ref(), matches!(outcome, "completed" | "partial")) {
                    let t1 = match op {
                        "scan" => Some(crate::touch1::schedule(db, op, crate::touch1::admitted_keys(&data))),
                        "reset_knowledge" | "reset_enrichment" | "reset_all" => Some(json!({"state": "not_scheduled",
                            "reason": "an explicit reset is not permission to re-enrich the same IDs (LESSONS-LEARNED-AND-APPLIED.md, Automatic Touch 1); call enrich_deterministic_ladybug explicitly"})),
                        _ => None,
                    };
                    if let Some(t1) = t1 {
                        if let Some(r) = data.get_mut("receipt").and_then(J::as_object_mut) { r.insert("deterministic_enrichment".into(), t1); }
                        else if let Some(d) = data.as_object_mut() { d.insert("deterministic_enrichment".into(), t1); }
                    }
                }
                if op == "status" { if let (Some(db), Some(d)) = (used.as_ref(), data.as_object_mut()) { d.insert("deterministic_enrichment".into(), crate::touch1::status(db)); d.insert("scheduled_refresh".into(), crate::refresh::status()); } }
                // Owner-local retrieval receipt for retrieval operations (crate::tools::observe).
                if let Some(r) = used.as_ref().and_then(|u| crate::tools::observe(&u.authority, op, outcome, &data)) {
                    if let Some(d) = data.as_object_mut() { d.insert("retrieval_receipt".into(), r); }
                }
                // An uncertain write (an unacknowledged native commit) carries the contract's
                // `unknown_outcome` error and no automatic retry (mcp-operations.md:13, :75).
                let errors = if outcome == "unknown" {
                    let why: Vec<String> = data["receipt"]["failures"].as_array().into_iter().flatten().filter(|f| f["status"] == "unknown")
                        .map(|f| format!("{}: {}", f["key"].as_str().or(f["step"].as_str()).unwrap_or("write"), f["error"].as_str().unwrap_or(""))).collect();
                    if let Some(d) = data.as_object_mut() { d.insert("recovery".into(), json!({"automatic_retry": false, "reconcile": "inspect status_ladybug or read the target, then repeat the same call; a repeat of an applied write is a no-op"})); }
                    json!([{"code": "unknown_outcome", "message": if why.is_empty() { "a native write was not acknowledged; its outcome is unknown".to_string() } else { why.join("; ") }}])
                } else { json!([]) };
                self.envelope(used.as_deref(), op, scope, outcome, data, errors)
            }
            // mcp-operations.md:75 names native failures `native_failure`; modules owned by other
            // workers still say native_error, so the wire code is normalized here, in one place.
            Err(f) => self.envelope(used.as_deref(), op, scope, f.outcome,
                if f.outcome == "unknown" { json!({"recovery": {"automatic_retry": false, "reconcile": "inspect status_ladybug or read the target, then repeat the same call; a repeat of an applied write is a no-op"}}) } else { json!({}) },
                json!([{"code": if f.code == "native_error" { "native_failure" } else { f.code }, "message": f.message}])),
        }
    }
}

/// rmcp `ServerHandler` over the shared `Server`. JSON-RPC framing, initialize negotiation,
/// ping, notifications and method routing are the official SDK's; this layer only supplies
/// serverInfo/instructions, the tools/list surface and tools/call envelopes.
/// lbug calls are synchronous, so each tools/call runs on tokio's blocking pool.
/// `stdio` is true only for a direct stdio connection: the one transport on which this owner can
/// send a request to the client (the human approval prompt). The stateless HTTP owner cannot,
/// whatever its client declared, so it never tries.
#[derive(Clone)]
pub struct Mcp { pub server: std::sync::Arc<Server>, pub stdio: bool }

/// How long the owner waits for the human to answer the approval prompt.
const APPROVAL_SECONDS: u64 = 300;

/// Deserialize a JSON value into an rmcp model type (rmcp types are #[non_exhaustive]; the
/// wire JSON we already emit is the single source, so the SDK type is built from it).
fn model<T: serde::de::DeserializeOwned>(v: J) -> Result<T, ErrorData> {
    serde_json::from_value(v).map_err(|e| ErrorData::internal_error(format!("model: {e}"), None))
}

impl ServerHandler for Mcp {
    fn get_info(&self) -> ServerConfig {
        // resources: the release-owned skill files (jitk://skills/...), read-only and fixed per build.
        let caps: ServerCapabilities = serde_json::from_value(json!({"tools": {"listChanged": false}, "resources": {"listChanged": false, "subscribe": false}})).expect("capabilities");
        let mut info = ServerConfig::new(caps).with_server_info(Implementation::new(SERVER_NAME, VERSION));
        if let Some(i) = surface()["instructions"].as_str() { info = info.with_instructions(i) }
        info
    }

    /// The embedded skill files (the instructions name them as jitk://skills resources).
    async fn list_resources(&self, _r: Option<PaginatedRequestParams>, _c: RequestContext<RoleServer>) -> Result<rmcp::model::ListResourcesResult, ErrorData> {
        model(json!({"resources": crate::tools::skill_files().into_iter().map(|(uri, p, c)| json!({"uri": uri, "name": p,
            "mimeType": if p.ends_with(".md") { "text/markdown" } else { "text/x-shellscript" }, "size": c.len()})).collect::<Vec<_>>()}))
    }

    async fn read_resource(&self, r: rmcp::model::ReadResourceRequestParams, _c: RequestContext<RoleServer>) -> Result<rmcp::model::ReadResourceResponse, ErrorData> {
        let Some((uri, p, c)) = crate::tools::skill_files().into_iter().find(|(u, _, _)| *u == r.uri) else {
            return Err(ErrorData::resource_not_found(format!("no resource {}", r.uri), None))
        };
        let result: rmcp::model::ReadResourceResult = model(json!({"contents": [{"uri": uri, "mimeType": if p.ends_with(".md") { "text/markdown" } else { "text/x-shellscript" }, "text": c}]}))?;
        Ok(result.into())
    }

    async fn on_initialized(&self, _c: rmcp::service::NotificationContext<RoleServer>) { work_events::session_start() }

    async fn list_tools(&self, _r: Option<PaginatedRequestParams>, _c: RequestContext<RoleServer>) -> Result<ListToolsResult, ErrorData> {
        let mut tools = self.server.tools();
        tools.as_array_mut().unwrap().extend(jitk_universal_extractor::read::tools());
        if self.server.workspace && diagnostics::available() {
            tools.as_array_mut().unwrap().extend(diagnostics::tools());
        }
        model(json!({"tools": tools}))
    }

    async fn call_tool(&self, r: CallToolRequestParams, c: RequestContext<RoleServer>) -> Result<CallToolResponse, ErrorData> {
        // Universal Read uses only the selected provider MCP. Never enter native Ladybug dispatch.
        if jitk_universal_extractor::read::NAMES.contains(&r.name.as_ref()) { return jitk_universal_extractor::read::invoke(r).await; }
        let server = self.server.clone();
        let name = r.name.to_string();
        let args = r.arguments.map(J::Object).unwrap_or(J::Null);
        // A client names the unit of work a call serves in the request's `_meta` ("jitk/work_item").
        let event = work_events::tool_call(&name, c.meta.get("jitk/work_item").and_then(J::as_str));
        let answer = |env: J| { work_events::finish(&event, &env); Self::tool_result(env) };
        if diagnostics::NAMES.contains(&name.as_str()) {
            if !server.workspace {
                return Err(ErrorData::invalid_params("workspace authorization required", None));
            }
            if !args.is_null() && !args.as_object().is_some_and(|o| o.is_empty() || (name == "logging_deep_analysis_ladybug" && o.keys().all(|k| k == "filter"))) {
                return Err(ErrorData::invalid_params("diagnostic controls accept no arguments", None));
            }
            let data = diagnostics::control(&name, &args).map_err(|e| ErrorData::internal_error(e,None))?;
            return answer(server.envelope(None,name.trim_end_matches("_ladybug"),J::Null,"completed",data,json!([])));
        }
        // A fresh read-only maintenance audit must not hold the calling agent.
        // The job is owner-local, scoped, bounded and never substitutes cached health.
        if name == "status_ladybug" && args.get("operation_id").is_some_and(|v| !v.is_null()) {
            if server.validate(&name, &args).is_err() { return answer(server.call(&name, &args)); }
            let id = args["operation_id"].as_str().unwrap_or("");
            if id.starts_with("maintain-") { return answer(audit_jobs::poll_maintenance(&server,&args,id)); }
            if id.starts_with("status-audit-") {
                return answer(audit_jobs::poll(&server, &args, id));
            }
        }
        if name == "status_ladybug" && args["mode"] != "summary" && args.get("operation_id").is_none()
            && server.validate(&name, &args).is_ok() {
            return answer(audit_jobs::start(server, args));
        }
        if name == "maintain_ladybug" && args["apply"] == json!(true) && server.workspace && server.validate(&name,&args).is_ok() && server.route("maintain",&args).is_ok() {
            return answer(audit_jobs::start_maintenance(server,args));
        }
        // Protocol 2026-07-28 (SEP-2322 MRTR): the approval prompt travels as an input_required
        // result and comes back with the client's retry; earlier protocols use elicitation/create.
        let mrtr = c.protocol_version().is_some_and(|v| v.as_str() >= rmcp::model::ProtocolVersion::V_2026_07_28.as_str());
        if name == "native_delete_database_ladybug" && self.stdio && mrtr {
            return self.delete_with_mrtr(name, args, r.input_responses, r.request_state, c).await;
        }
        let env = if name == "native_delete_database_ladybug" && self.stdio { self.delete_with_approval(name, args, c).await? } else {
            let request = std::sync::Arc::new(crate::touch1::Request::default());
            // A read nobody waits for is stopped, also when the client only went away. A write goes on:
            // over HTTP a lost connection is not a cancellation of it.
            let reads = surface()["tools"][name.as_str()]["annotations"]["read_only_hint"] == true;
            let _abandoned = reads.then(|| Abandoned(request.clone()));
            let work = request.clone();
            let mut task = tokio::task::spawn_blocking(move || work.run(|| {
                let start = std::time::Instant::now();
                tracing::debug!(tool=%name, phase="dispatch");
                let result = server.call(&name, &args);
                tracing::debug!(tool=%name, phase="complete", outcome=%result["outcome"], elapsed_ms=start.elapsed().as_millis() as u64);
                result
            }));
            // The client's own notifications/cancelled reaches the work (public-operations.md, Operation
            // control). On the stateless HTTP owner this token also fires when a client merely disconnects,
            // which is not a cancellation of a write: there it stops reads only. Asked again until the work has stopped,
            // because a read that starts just after the first request would miss it.
            loop {
                tokio::select! {
                    done = &mut task => break done,
                    _ = c.ct.cancelled(), if (self.stdio || reads) && !request.cancelled() => request.cancel(),
                    _ = tokio::time::sleep(std::time::Duration::from_millis(50)), if request.cancelled() => request.cancel(),
                }
            }
                .map_err(|e| ErrorData::internal_error(format!("tool task failed: {e}"), None))?
        };
        answer(env)
    }
}

/// Stops the request it holds when dropped: the server drops a call whose client has gone.
struct Abandoned(std::sync::Arc<crate::touch1::Request>);
impl Drop for Abandoned { fn drop(&mut self) { self.0.cancel() } }

/// MRTR approval state (protocol 2026-07-28): a per-process signing key that never leaves memory,
/// and the nonces this process issued and not yet redeemed (single use; SEP-2322 leaves replay
/// prevention to the server). The sealed requestState is signed, not secret, and grants nothing
/// alone: a delete needs it AND the client's accepted elicitation answer in inputResponses, for
/// the same database and the same arguments, within APPROVAL_SECONDS, once.
/// Each issued nonce keeps the round-1 DeletePlan server side (the file's dev/ino and its signing
/// key digest, never sent to the client): an accepted answer deletes only THAT file, and
/// delete_execute refuses with nothing removed if the file on disk is no longer it.
struct Mrtr { codec: rmcp::model::RequestStateCodec, issued: std::sync::Mutex<std::collections::HashMap<String, (std::time::Instant, crate::workspace::DeletePlan)>> }
fn mrtr() -> &'static Mrtr {
    static M: std::sync::OnceLock<Mrtr> = std::sync::OnceLock::new();
    M.get_or_init(|| {
        let mut key = [0u8; 32];
        std::fs::File::open("/dev/urandom").and_then(|mut f| { use std::io::Read; f.read_exact(&mut key) }).expect("urandom");
        Mrtr { codec: rmcp::model::RequestStateCodec::try_new(key.to_vec()).expect("32-byte key"), issued: std::sync::Mutex::new(std::collections::HashMap::new()) }
    })
}

/// The human's answer (elicitation result content) mapped to a decision; shared by both protocols.
fn decide(accepted: Option<bool>, content: Option<&J>, n: &str) -> Decision {
    let choice = content.and_then(|v| v["choice"].as_str());
    let typed = content.and_then(|v| v["confirm_name"].as_str());
    match (accepted, choice) {
        (Some(true), Some("delete")) if typed == Some(n) => Decision::Approved,
        (Some(true), Some("delete")) => Decision::Refused("approval_declined", format!("the typed name {:?} does not match the database name {n:?}", typed.unwrap_or(""))),
        (Some(true), Some("export first")) => Decision::ExportFirst,
        (Some(true), Some("cancel")) => Decision::Refused("approval_declined", "the human chose cancel".into()),
        (Some(true), other) => Decision::Refused("approval_declined", format!("the approval answer had no recognised choice ({other:?})")),
        (Some(false), _) => Decision::Refused("approval_declined", "the human declined the approval prompt".into()),
        (None, _) => Decision::Refused("approval_declined", "the human cancelled the approval prompt".into()),
    }
}

/// The form the client shows the human (both protocols).
fn approval_form(plan: &crate::workspace::DeletePlan) -> J {
    let n = &plan.name;
    json!({"mode": "form", "message": Server::delete_prompt(plan), "requestedSchema": {
        "type": "object",
        "properties": {
            "choice": {"type": "string", "title": "Your decision", "enum": ["delete", "export first", "cancel"],
                "description": "delete: remove the database now (no backup, cannot be undone). export first: delete nothing; export the sources first. cancel: keep it."},
            "confirm_name": {"type": "string", "title": format!("Type the database name ({n}) to confirm a delete"),
                "description": "Required for delete; must match the database name exactly."}},
        "required": ["choice"]}})
}

impl Mcp {
    /// native_delete_database on protocol 2026-07-28 over a direct stdio connection (SEP-2322
    /// multi round-trip). Round 1 (no inputResponses): checks only, then input_required carrying
    /// the approval form as an elicitation request and a sealed requestState. Round 2 (the
    /// client's retry): the sealed state must open for this authority, database and argument
    /// digest, within APPROVAL_SECONDS, with a nonce this process issued and has not redeemed;
    /// then the client's elicitation answer decides exactly as on earlier protocols. Fails
    /// closed: no form elicitation capability in the request _meta, a missing, forged, expired,
    /// replayed or mismatched state, or a missing answer deletes nothing.
    async fn delete_with_mrtr(&self, name: String, args: J, responses: Option<rmcp::model::InputResponses>, state: Option<String>, c: RequestContext<RoleServer>)
        -> Result<CallToolResponse, ErrorData> {
        let join = |e: tokio::task::JoinError| ErrorData::internal_error(format!("tool task failed: {e}"), None);
        let (server, a) = (self.server.clone(), args.clone());
        let plan = match tokio::task::spawn_blocking(move || server.delete_prepare(&name, &a)).await.map_err(join)? {
            Ok(plan) => plan,
            Err(env) => return Self::tool_result(env),
        };
        // Bound to the owner's authority, the database and the exact arguments of this call.
        let bind = format!("{}\u{0}{}\u{0}{}", self.server.ws.anchor().authority, plan.name, crate::text::sha_hex(crate::admit::dump(&args).as_bytes()));
        let form_ok = c.client_capabilities().and_then(|caps| caps.elicitation).is_some_and(|e| e.form.is_some() || e.url.is_none());
        let decision = if !form_ok {
            Decision::Refused("approval_unavailable", format!("{APPROVAL_UNAVAILABLE}this request's client capabilities do not declare form elicitation, so no approval prompt can be shown"))
        } else if responses.is_none() {
            // Round 1: ask. Nothing is deleted and no approval exists yet.
            let mut nonce = [0u8; 16];
            std::fs::File::open("/dev/urandom").and_then(|mut f| { use std::io::Read; f.read_exact(&mut nonce) }).map_err(|e| ErrorData::internal_error(e.to_string(), None))?;
            let nonce = hex::encode(nonce);
            let m = mrtr();
            {
                let mut issued = m.issued.lock().unwrap_or_else(|e| e.into_inner());
                issued.retain(|_, (t, _)| t.elapsed().as_secs() < APPROVAL_SECONDS);
            }
            let sealed = m.codec.seal_with(nonce.as_bytes(), &rmcp::model::SealOptions::new().associated_data(bind.as_bytes()).ttl(std::time::Duration::from_secs(APPROVAL_SECONDS)));
            let ask: rmcp::model::InputRequest = model(json!({"method": "elicitation/create", "params": approval_form(&plan)}))?;
            // The plan the human is asked about is the one that may be executed (watchdog #32).
            m.issued.lock().unwrap_or_else(|e| e.into_inner()).insert(nonce, (std::time::Instant::now(), plan));
            let result = rmcp::model::InputRequiredResult::new(Some([("delete_approval".to_string(), ask)].into_iter().collect()), Some(sealed));
            return Ok(result.into());
        } else {
            // Round 2: the state must be ours, for this call, unexpired and unused.
            let opened = state.as_deref().ok_or("the retry carried no requestState").and_then(|s| mrtr().codec.open_with(s, bind.as_bytes()).map_err(|_| "the requestState is not valid for this database and these arguments, or it expired"));
            // Redeeming the nonce takes the round-1 plan (single use, unexpired).
            match opened.and_then(|n| String::from_utf8(n).map_err(|_| "the requestState is not valid"))
                .and_then(|n| mrtr().issued.lock().unwrap_or_else(|e| e.into_inner()).remove(&n)
                    .filter(|(t, _)| t.elapsed().as_secs() < APPROVAL_SECONDS).map(|(_, p)| p)
                    .ok_or("the approval prompt was already answered, expired, or was not issued by this owner")) {
                Err(why) => Decision::Refused("approval_unavailable", format!("{APPROVAL_UNAVAILABLE}{why}")),
                Ok(approved) => {
                    let answer = responses.as_ref().and_then(|r| r.get("delete_approval"));
                    let d = match answer.map(|v| v["action"].as_str()) {
                        None => Decision::Refused("approval_unavailable", format!("{APPROVAL_UNAVAILABLE}the retry carried no answer to the approval prompt")),
                        Some(action) => decide(match action { Some("accept") => Some(true), Some("decline") => Some(false), _ => None }, answer.and_then(|v| v.get("content")), &approved.name),
                    };
                    // Execute against the approved (round-1) plan, never the fresh one: a file
                    // replaced since the prompt fails delete_execute's identity check.
                    let server = self.server.clone();
                    return Self::tool_result(tokio::task::spawn_blocking(move || server.delete_finish(&args, &approved, d)).await.map_err(join)?);
                }
            }
        };
        let server = self.server.clone();
        Self::tool_result(tokio::task::spawn_blocking(move || server.delete_finish(&args, &plan, decision)).await.map_err(join)?)
    }

    /// A tools/call result from a JITK envelope (shared by both call paths).
    fn tool_result(env: J) -> Result<CallToolResponse, ErrorData> {
        let text = serde_json::to_string(&env).unwrap();
        let is_error = !matches!(env["outcome"].as_str(), Some("completed" | "no_op" | "partial" | "accepted" | "running"));
        let result: CallToolResult = model(json!({"content": [{"type": "text", "text": text}], "structuredContent": env, "isError": is_error}))?;
        Ok(result.into())
    }

    /// native_delete_database on a direct stdio connection. The approval reaches the server only as
    /// the answer to the client's own approval prompt (MCP elicitation/create; rmcp allows it on
    /// protocols before 2026-07-28); nothing the caller receives or sends as a tool argument can
    /// complete a delete. The server cannot tell whether a human or a program answered the prompt:
    /// that is the client's elicitation handler's responsibility.
    /// Fails closed: no declared elicitation capability, a protocol that forbids server-to-client
    /// requests, a transport error or no answer within APPROVAL_SECONDS all delete nothing.
    async fn delete_with_approval(&self, name: String, args: J, c: RequestContext<RoleServer>) -> Result<J, ErrorData> {
        use rmcp::model::{ElicitRequestParams, ElicitationAction};
        use rmcp::service::ElicitationMode;
        let join = |e: tokio::task::JoinError| ErrorData::internal_error(format!("tool task failed: {e}"), None);
        let (server, a) = (self.server.clone(), args.clone());
        // Phase 1 (blocking pool, no effect): checks, registry replay, refusals, approval text.
        let plan = match tokio::task::spawn_blocking(move || server.delete_prepare(&name, &a)).await.map_err(join)? {
            Ok(plan) => plan,
            Err(env) => return Ok(env),
        };
        let decision = if !c.peer.supported_elicitation_modes().contains(&ElicitationMode::Form) {
            Decision::Refused("approval_unavailable", format!("{APPROVAL_UNAVAILABLE}this client did not declare the elicitation capability when it connected, so no approval prompt can be shown"))
        } else {
            let n = plan.name.clone();
            let params: ElicitRequestParams = model(approval_form(&plan))?;
            // Phase 2 (async, no lock held): ask the human through the client.
            match c.peer.create_elicitation_with_timeout(params, Some(std::time::Duration::from_secs(APPROVAL_SECONDS))).await {
                Ok(r) => decide(match r.action { ElicitationAction::Accept => Some(true), ElicitationAction::Decline => Some(false), _ => None }, r.content.as_ref(), &n),
                Err(rmcp::ServiceError::Timeout { timeout }) => Decision::Refused("approval_unavailable", format!("no answer to the approval prompt within {}s", timeout.as_secs())),
                Err(e) => Decision::Refused("approval_unavailable", format!("{APPROVAL_UNAVAILABLE}the approval prompt could not be shown ({e})")),
            }
        };
        // Phase 3 (blocking pool): delete only on Decision::Approved, re-checking the file and registry.
        let server = self.server.clone();
        tokio::task::spawn_blocking(move || server.delete_finish(&args, &plan, decision)).await.map_err(join)
    }
}

#[cfg(test)]
mod identity_tests {
    use super::*;
    /// SPEC_REVISION is the last commit that changed the SDF documents, and SDF_VERSION is the
    /// release that revision's SDF/README declares (SDF-ID-01). Normative documents only: the
    /// conformance/*.md requirement texts, not the shared runner's code, fixtures and reports
    /// under conformance/ subfolders (those change with every recorded run).
    #[test]
    fn spec_revision_matches_repository() {
        let kp = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
        let out = std::process::Command::new("git").arg("-C").arg(&kp)
            .args(["log", "-1", "--format=%H", "--", "SDF", "contracts", "methods", "core", ":(glob)conformance/*.md"]).output().expect("git");
        assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), SPEC_REVISION, "SDF changed since the pinned revision: re-verify and re-pin");
        let readme = std::fs::read_to_string(kp.join("SDF/README.md")).unwrap();
        assert!(readme.contains(&format!("## Framework release: {SDF_VERSION}")), "SDF/README release differs from SDF_VERSION");
    }
}

 // Owner-local diagnostic controls; tracing owns event formatting and filtering.
/// Work events (conformance/requirements.md, SDF-MEASURE-01): each tool call, retrieval and session
/// start is an OpenTelemetry span, written as one JSON line to stderr, the service's existing log,
/// when it begins and one when it ends. A start without an end is unfinished work: no end is made up.
pub mod work_events {
    use opentelemetry::{trace::{SpanId, TracerProvider}, Value};
    use opentelemetry_sdk::{error::OTelSdkResult, trace::{SdkTracerProvider, Span, SpanData, SpanProcessor}};
    use serde_json::{json, Map, Value as J};
    use tracing_subscriber::{filter::filter_fn, Layer};
    /// Only spans with this target are work events; other tracing stays in the diagnostics tools.
    pub const TARGET: &str = "jitk::work";

    #[derive(Debug)]
    struct Log;
    fn line(phase: &str, d: &SpanData) {
        let time = |t: std::time::SystemTime| t.duration_since(std::time::UNIX_EPOCH).map(|x| x.as_nanos() as u64).unwrap_or(0);
        let mut fields = Map::new();
        for a in &d.attributes {
            if !a.key.as_str().starts_with("jitk.") { continue }
            fields.insert(a.key.to_string(), match &a.value { Value::Bool(b) => json!(b), Value::I64(n) => json!(n), v => json!(v.to_string()) });
        }
        let mut out = json!({"otel_span": phase, "name": d.name, "trace_id": d.span_context.trace_id().to_string(), "span_id": d.span_context.span_id().to_string(),
            "start_time_unix_nano": time(d.start_time), "attributes": fields});
        if d.parent_span_id != SpanId::INVALID { out["parent_span_id"] = json!(d.parent_span_id.to_string()) }
        if phase == "end" { out["end_time_unix_nano"] = json!(time(d.end_time)) }
        eprintln!("{out}");
    }
    impl SpanProcessor for Log {
        fn on_start(&self, span: &mut Span, _: &opentelemetry::Context) { if let Some(d) = span.exported_data() { line("start", &d) } }
        fn on_end(&self, d: SpanData) { line("end", &d) }
        fn force_flush(&self) -> OTelSdkResult { Ok(()) }
        fn shutdown_with_timeout(&self, _: std::time::Duration) -> OTelSdkResult { Ok(()) }
    }

    /// JITK_WORK_EVENTS=off stops writing them (for a consumer that cannot separate them from its own
    /// stderr). On by default, because the framework requires them from every implementation.
    pub fn layer<S>() -> Option<Box<dyn Layer<S> + Send + Sync>>
    where S: tracing::Subscriber + for<'a> tracing_subscriber::registry::LookupSpan<'a> + Send + Sync {
        if std::env::var("JITK_WORK_EVENTS").is_ok_and(|v| v == "off") { return None }
        let provider = SdkTracerProvider::builder().with_span_processor(Log).build();
        Some(tracing_opentelemetry::layer().with_tracer(provider.tracer("jitk-ladybug")).with_filter(filter_fn(|m| m.target() == TARGET)).boxed())
    }

    /// The span of one tool call. Until its result is recorded its outcome is unknown, so a call that
    /// was dropped or panicked never looks successful. Tokens are the client's to know.
    pub fn tool_call(tool: &str, work_item: Option<&str>) -> tracing::Span {
        let op = tool.trim_end_matches("_ladybug");
        let retrieval = matches!(op, "search" | "get" | "neighbors" | "resolve" | "answer" | "native_working_set" | "resonance_activate");
        let span = tracing::info_span!(target: TARGET, "tool_call", otel.name = tool, jitk.event_kind = if retrieval { "tool_call,retrieval" } else { "tool_call" },
            jitk.work_item = work_item.unwrap_or("unknown"), jitk.work_type = op, jitk.outcome = "unknown", jitk.tool_outcome = tracing::field::Empty,
            jitk.cost.tokens = "unknown", jitk.cost.calls = 1i64, jitk.human_intervention = op == "native_delete_database", jitk.retrieved = tracing::field::Empty);
        // The span is otherwise created only when it closes, and its start would not be seen until then.
        let _ = tracing_opentelemetry::OpenTelemetrySpanExt::context(&span);
        span
    }
    pub fn session_start() {
        tracing::info_span!(target: TARGET, "session_start", jitk.event_kind = "session_start", jitk.work_item = "unknown", jitk.work_type = "session",
            jitk.outcome = "accepted", jitk.cost.tokens = "unknown", jitk.cost.calls = 0i64, jitk.human_intervention = false).in_scope(|| ());
    }
    /// The outcome and the returned knowledge identities, never its contents.
    pub fn finish(span: &tracing::Span, env: &J) {
        let native = env["outcome"].as_str().unwrap_or("unknown");
        span.record("jitk.outcome", match native { "completed" | "no_op" | "partial" => "accepted", "failed" | "blocked" | "unsupported" => "failed", _ => "unknown" });
        span.record("jitk.tool_outcome", native);
        let d = &env["data"];
        let rows = ["results", "evidence", "nodes"].iter().filter_map(|k| d[*k].as_array()).flatten().chain([&d["record"], &d["source"]]);
        let ids: Vec<&str> = rows.filter_map(|r| r["id"].as_str()).take(200).collect();
        if !ids.is_empty() { span.record("jitk.retrieved", ids.join(",")); }
    }
}

pub mod diagnostics {
    use std::{collections::VecDeque, io::{self, Write}, sync::{Mutex, OnceLock}};
    use serde_json::{json, Value as J};
    use tracing_subscriber::{reload, Registry, layer::SubscriberExt, util::SubscriberInitExt};
    static EVENTS: Mutex<VecDeque<String>> = Mutex::new(VecDeque::new());
    static FILTER: OnceLock<reload::Handle<tracing_subscriber::EnvFilter, Registry>> = OnceLock::new();
    static ENABLED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    pub struct Sink(Vec<u8>);
    impl Write for Sink {
        fn write(&mut self, b: &[u8]) -> io::Result<usize> { self.0.extend_from_slice(b); Ok(b.len()) }
        fn flush(&mut self) -> io::Result<()> { Ok(()) }
    }
    impl Drop for Sink {
        fn drop(&mut self) {
            if self.0.is_empty() { return }
            let line = String::from_utf8_lossy(&self.0).into_owned();
            let mut events = EVENTS.lock().unwrap_or_else(|e| e.into_inner());
            if events.len() >= 500 { events.pop_front(); }
            events.push_back(line);
        }
    }
    pub fn init() {
        use tracing_subscriber::Layer;
        let (filter, handle) = reload::Layer::new(tracing_subscriber::EnvFilter::new("off"));
        let log = tracing_subscriber::fmt::layer().json().with_ansi(false).with_writer(|| Sink(Vec::new())).with_filter(filter);
        if tracing_subscriber::registry().with(log).with(super::work_events::layer()).try_init().is_ok() {
            let _ = FILTER.set(handle);
        }
    }
    pub const NAMES: &[&str] = &["logging_enable_ladybug","logging_disable_ladybug","logging_clear_ladybug","logging_read_ladybug","logging_status_ladybug","logging_deep_analysis_ladybug"];
    pub fn available() -> bool { FILTER.get().is_some() }
    pub fn tools() -> Vec<J> {
        NAMES.iter().map(|n| if *n == "logging_deep_analysis_ladybug" { json!({"name":n,"description":"Advanced native tracing diagnostics using tracing-subscriber EnvFilter directives. Discover library APIs and supported controls, or apply a target/span/field/level filter. No arbitrary code execution.","inputSchema":{"type":"object","properties":{"filter":{"type":"string","maxLength":2048,"description":"Native EnvFilter directive syntax; omit for library guidance"}},"additionalProperties":false}}) } else { json!({"name":n,"description":format!("Owner-local tracing diagnostics: {}. No knowledge changes.",n),"inputSchema":{"type":"object","properties":{},"additionalProperties":false}}) }).collect()
    }
    pub fn control(name: &str, args: &J) -> Result<J,String> {
        use std::sync::atomic::Ordering::SeqCst;
        let filter = FILTER.get().ok_or("tracing subscriber unavailable")?;
        match name {
            "logging_deep_analysis_ladybug" => {
                if let Some(value) = args.get("filter") {
                    let directive = value.as_str().ok_or("filter must be a string")?;
                    if directive.len() > 2048 { return Err("filter too long".into()) }
                    let parsed = tracing_subscriber::EnvFilter::builder().with_regex(false).parse(directive).map_err(|e|e.to_string())?;
                    filter.reload(parsed).map_err(|e|e.to_string())?;
                    ENABLED.store(directive.trim() != "off", SeqCst);
                }
                return Ok(json!({"libraries":["tracing","tracing-subscriber"],"documentation":"https://docs.rs/tracing-subscriber/latest/tracing_subscriber/filter/struct.EnvFilter.html","supported":["EnvFilter target, span, field and level directives","reload filter at runtime","read and clear via logging tools"],"examples":["warn,jitk_ladybug::mcp=trace","debug","off"],"enabled":ENABLED.load(SeqCst),"filter_applied":args.get("filter"),"limits":"Only exposed library controls; no arbitrary Rust execution. Regex matching disabled."}));
            }
            "logging_enable_ladybug" | "logging_disable_ladybug" => {
                let on = name == "logging_enable_ladybug";
                filter.reload(tracing_subscriber::EnvFilter::new(if on { "trace" } else { "off" })).map_err(|e| e.to_string())?;
                ENABLED.store(on,SeqCst);
            }
            "logging_clear_ladybug" => EVENTS.lock().unwrap_or_else(|e| e.into_inner()).clear(),
            "logging_read_ladybug" | "logging_status_ladybug" => (),
            _ => return Err("unknown diagnostic operation".into())
        }
        let events = EVENTS.lock().unwrap_or_else(|e| e.into_inner());
        Ok(json!({"enabled":ENABLED.load(SeqCst),"count":events.len(),"capacity":500,"retention":"owner process only","events":if name=="logging_read_ladybug" {events.iter().map(|s|serde_json::from_str::<J>(s).unwrap_or_else(|_|json!(s))).collect::<Vec<_>>()} else {vec![]}}))
    }
}


// Fresh read-only audits: bounded owner-local Tokio jobs. No mutation receipts are stored here.
mod audit_jobs {
    use super::{Server, J, json};
    use std::{collections::HashMap, sync::{Arc, Mutex, OnceLock}, time::{Instant, Duration}};
    struct Job { scope: J, request: J, operation: &'static str, created: Instant, started: Option<Instant>, result: Option<J>, finished: Option<Instant> }
    fn jobs() -> &'static Mutex<HashMap<String, Job>> {
        static JOBS: OnceLock<Mutex<HashMap<String, Job>>> = OnceLock::new();
        JOBS.get_or_init(|| Mutex::new(HashMap::new()))
    }
    fn response(server: &Server, scope: J, id: &str, job: &Job) -> J {
        if let Some(result) = &job.result { let mut result = result.clone(); result["operation_id"] = json!(id); return result }
        let mut env = server.envelope(None, job.operation, scope, "running", json!({
            "status": {"operation_id": id, "state": if job.started.is_some() {"running"} else {"queued"},
                "health":"unknown", "elapsed_ms":job.created.elapsed().as_millis() as u64,
                "queue_wait_ms":job.started.map(|t|t.duration_since(job.created).as_millis() as u64).unwrap_or_else(||job.created.elapsed().as_millis() as u64)},
            "recovery":{"action":"poll_status","automatic_retry":false,"retry_after_ms":250}
        }), json!([]));
        env["operation_id"] = json!(id); env
    }
    pub(super) fn poll(server: &Server, args: &J, id: &str) -> J {
        let mut all = jobs().lock().unwrap_or_else(|e|e.into_inner());
        all.retain(|_,j|j.finished.is_none_or(|t|t.elapsed()<Duration::from_secs(900)));
        if let Some(job) = all.get(id).filter(|j| j.scope == args["scope"]) {
            return response(server, args["scope"].clone(), id, job)
        }
        server.envelope(None,"status",args["scope"].clone(),"unknown",json!({"recovery":{"automatic_retry":false}}),
            json!([{"code":"unknown_operation","message":"Audit receipt unavailable or outside selected scope; start a new fresh read-only audit."}]))
    }
    fn audit_nonce() -> Result<String, std::io::Error> {
        use std::io::Read;
        let mut bytes=[0u8;16];
        std::fs::File::open("/dev/urandom")?.read_exact(&mut bytes)?;
        Ok(hex::encode(bytes))
    }
    pub(super) fn start(server: Arc<Server>, args: J) -> J {
        let scope = args["scope"].clone();
        let mut all = jobs().lock().unwrap_or_else(|e|e.into_inner());
        all.retain(|_,j|j.finished.is_none_or(|t|t.elapsed()<Duration::from_secs(900)));
        if all.len() >= 64 {
            return server.envelope(None,"status",scope,"blocked",json!({}),json!([{"code":"database_busy","message":"Audit receipt capacity reached; poll existing audits."}]))
        }
        let nonce = match audit_nonce() {
            Ok(n)=>n, Err(_)=>return server.envelope(None,"status",scope,"failed",json!({}),json!([{"code":"native_failure","message":"Could not allocate audit ID"}]))
        };
        let id = format!("status-audit-{nonce}");
        let job = Job {scope:scope.clone(),request:args.clone(),operation:"status",created:Instant::now(),started:None,result:None,finished:None};
        let accepted = response(&server,scope,&id,&job);
        all.insert(id.clone(),job); drop(all);
        tokio::spawn(async move {
            let worker_id=id.clone();
            let worker=server.clone();
            let result=tokio::task::spawn_blocking(move || {
                if let Some(j)=jobs().lock().unwrap_or_else(|e|e.into_inner()).get_mut(&worker_id) { j.started=Some(Instant::now()); }
                tracing::debug!(operation_id=%worker_id,phase="audit_start");
                worker.call("status_ladybug",&args)
            }).await.unwrap_or_else(|e|server.envelope(None,"status",J::Null,"failed",json!({}),json!([{"code":"native_failure","message":format!("audit worker failed: {e}")}])));
            if let Some(j)=jobs().lock().unwrap_or_else(|e|e.into_inner()).get_mut(&id) { j.result=Some(result); j.finished=Some(Instant::now()); }
        });
        accepted
    }
    // Request IDs are durable registry keys; operation IDs encode the request ID for polling
    // after restart. Scope and full arguments are checked before any replay.
    fn status_receipt(server:&Server,args:&J,id:&str,result:J)->J{
        let outcome=result["outcome"].as_str().unwrap_or("unknown");
        let state=if outcome=="running" {result["data"]["status"]["state"].as_str().unwrap_or("running")} else if outcome=="unknown" {"unknown"} else {"terminal"};
        let mut env=server.envelope(None,"status",args["scope"].clone(),outcome,
            json!({"identity":super::identity(),"status":{"operation_id":id,"state":state,"operation":"maintain","result_outcome":outcome,
                "elapsed_ms":result["data"]["status"]["elapsed_ms"],"queue_wait_ms":result["data"]["status"]["queue_wait_ms"]},
                "result":result,"recovery":{"automatic_retry":false,"action":if outcome=="running" {"poll_status"} else if outcome=="unknown" {"reconcile"} else {"inspect_receipt"}}}),
            json!([]));
        env["operation_id"]=json!(id);env
    }
    pub(super) fn poll_maintenance(server:&Server,args:&J,id:&str)->J{
        if server.route("maintain",args).is_err(){
            if let Some(env)=server.via_owner("status_ladybug","status",args){return env;}
        }
        let all=jobs().lock().unwrap_or_else(|e|e.into_inner());
        if let Some(job)=all.get(id).filter(|j|j.scope==args["scope"]&&j.operation=="maintain"){
            return status_receipt(server,args,id,response(server,args["scope"].clone(),id,job));
        }
        drop(all);
        if let Some(rq)=id.strip_prefix("maintain-").and_then(|s|hex::decode(s).ok()).and_then(|v|String::from_utf8(v).ok()){
            if let Ok(Some(rec))=server.ws.anchor().config(&format!("mcp_request:{rq}")){
                if rec["operation"]=="maintain" && rec["scope"]==args["scope"] && server.route("maintain",args).is_ok(){
                    if rec["state"]=="terminal" {
                        let mut result=rec["result"].clone();result["operation_id"]=json!(id);return status_receipt(server,args,id,result);
                    }
                    let mut env=server.envelope(None,"maintain",args["scope"].clone(),"unknown",json!({"recovery":{"automatic_retry":false,"action":"reconcile"}}),json!([{"code":"unknown_outcome","message":"Maintenance intent exists without a terminal receipt; reconcile before retrying."}]));
                    env["operation_id"]=json!(id);return status_receipt(server,args,id,env);
                }
            }
        }
        server.envelope(None,"status",args["scope"].clone(),"unknown",json!({"recovery":{"automatic_retry":false}}),json!([{"code":"unknown_operation","message":"Maintenance operation not found in the authorized scope."}]))
    }
    pub(super) fn start_maintenance(server:Arc<Server>,mut args:J)->J{
        let scope=args["scope"].clone();
        if args.get("request_id").is_none(){
            match audit_nonce(){Ok(n)=>args["request_id"]=json!(format!("maintenance-{n}")),Err(e)=>return server.envelope(None,"maintain",scope,"failed",json!({}),json!([{"code":"native_failure","message":e.to_string()}]))}
        }
        let rq=args["request_id"].as_str().unwrap_or("");
        let id=format!("maintain-{}",hex::encode(rq.as_bytes()));
        let mut all=jobs().lock().unwrap_or_else(|e|e.into_inner());
        all.retain(|_,j|j.finished.is_none_or(|t|t.elapsed()<Duration::from_secs(900)));
        if let Some(j)=all.get(&id){
            if j.request!=args{return server.envelope(None,"maintain",scope,"failed",json!({}),json!([{"code":"operation_conflict","message":"Request ID already used with different arguments"}]));}
            return response(&server,scope,&id,j);
        }
        if all.len()>=64{return server.envelope(None,"maintain",scope,"blocked",json!({}),json!([{"code":"database_busy","message":"Operation queue capacity reached"}]));}
        let job=Job{scope:scope.clone(),request:args.clone(),operation:"maintain",created:Instant::now(),started:None,result:None,finished:None};
        let accepted=response(&server,scope.clone(),&id,&job);
        all.insert(id.clone(),job);drop(all);
        tokio::spawn(async move{
            let worker_id=id.clone();let worker=server.clone();
            let result=tokio::task::spawn_blocking(move||{
                if let Some(j)=jobs().lock().unwrap_or_else(|e|e.into_inner()).get_mut(&worker_id){j.started=Some(Instant::now());}
                worker.call("maintain_ladybug",&args)
            }).await.unwrap_or_else(|e|server.envelope(None,"maintain",scope,"unknown",json!({"recovery":{"automatic_retry":false}}),json!([{"code":"unknown_outcome","message":format!("Maintenance worker failed: {e}")}])));
            if let Some(j)=jobs().lock().unwrap_or_else(|e|e.into_inner()).get_mut(&id){j.result=Some(result);j.finished=Some(Instant::now());}
        });
        accepted
    }

}

/** Transport identity without a persistent native database handle. */
#[derive(Clone)]
pub struct IdleMcp {
    pub path: std::path::PathBuf,
    pub workspace: bool,
    pub stdio: bool,
}
impl ServerHandler for IdleMcp {
    fn get_info(&self) -> ServerConfig {
        let caps: ServerCapabilities = serde_json::from_value(json!({"tools":{"listChanged":false},"resources":{"listChanged":false,"subscribe":false}})).expect("capabilities");
        let mut info = ServerConfig::new(caps).with_server_info(Implementation::new(SERVER_NAME, VERSION));
        if let Some(i) = surface()["instructions"].as_str() { info = info.with_instructions(i) }
        info
    }
    async fn list_tools(&self, _r: Option<PaginatedRequestParams>, _c: RequestContext<RoleServer>) -> Result<ListToolsResult, ErrorData> {
        let mut tools = Server::tools_for(self.workspace);
        tools.as_array_mut().unwrap().extend(jitk_universal_extractor::read::tools());
        if self.workspace && diagnostics::available() { tools.as_array_mut().unwrap().extend(diagnostics::tools()); }
        model(json!({"tools":tools}))
    }
    async fn call_tool(&self, r: CallToolRequestParams, c: RequestContext<RoleServer>) -> Result<CallToolResponse, ErrorData> {
        // Route universal read before opening any Ladybug database.
        if jitk_universal_extractor::read::NAMES.contains(&r.name.as_ref()) { return jitk_universal_extractor::read::invoke(r).await; }
        // Overlapping calls share one open database; the last to finish closes it, so nothing is owned while idle.
        static OPEN: std::sync::Mutex<std::sync::Weak<Server>> = std::sync::Mutex::new(std::sync::Weak::new());
        let (path, workspace) = (self.path.clone(), self.workspace);
        let server = tokio::task::spawn_blocking(move || {
            let mut open = OPEN.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(server) = open.upgrade() { return Ok(server) }
            let db = Db::shared(&path)?;
            let server = std::sync::Arc::new(Server { ws: crate::workspace::Workspace::new(db), workspace });
            *open = std::sync::Arc::downgrade(&server);
            Ok::<_, String>(server)
        }).await
            .map_err(|e| ErrorData::internal_error(e.to_string(), None))?
            .map_err(|e| ErrorData::internal_error(e, None))?;
        let scoped = Mcp { server, stdio: self.stdio };
        scoped.call_tool(r,c).await
    }
    async fn list_resources(&self, _r: Option<PaginatedRequestParams>, _c: RequestContext<RoleServer>) -> Result<rmcp::model::ListResourcesResult, ErrorData> {
        model(json!({"resources": crate::tools::skill_files().into_iter().map(|(uri,p,c)| json!({"uri":uri,"name":p,"description":c,"mimeType":if p.ends_with(".md") {"text/markdown"} else {"text/x-shellscript"}})).collect::<Vec<_>>()}))
    }
    async fn read_resource(&self, r: rmcp::model::ReadResourceRequestParams, _c: RequestContext<RoleServer>) -> Result<rmcp::model::ReadResourceResponse, ErrorData> {
        let Some((uri,p,c)) = crate::tools::skill_files().into_iter().find(|(u,_,_)| *u == r.uri) else { return Err(ErrorData::resource_not_found("unknown resource",None)); };
        let result: rmcp::model::ReadResourceResult = model(json!({"contents":[{"uri":uri,"mimeType":if p.ends_with(".md") {"text/markdown"} else {"text/x-shellscript"},"text":c}]}))?;
        Ok(result.into())
    }
}

