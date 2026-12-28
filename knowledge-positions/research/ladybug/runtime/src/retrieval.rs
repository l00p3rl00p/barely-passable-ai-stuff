//! Universal read boundary. JITK selects an MCP endpoint, discovers its tools and
//! forwards an exact tool call. It does not know any storage schema, query language,
//! index, vector profile, graph algorithm, or storage client.
//!
//! The native MCP remains responsible for its own arguments, authorization, results,
//! execution and algorithms. The existing Ladybug tools are native provider tools,
//! not the universal read implementation.
use rmcp::model::{CallToolRequestParams, CallToolResponse, CallToolResult, Implementation, ListToolsResult, PaginatedRequestParams, ServerCapabilities, ServerConfig};
use rmcp::service::RequestContext;
use rmcp::{ErrorData, RoleServer, ServerHandler};
use serde_json::{json, Value as J};
use std::{collections::HashSet, time::Duration};

pub const NAMES: &[&str] = &["read_capabilities", "read", "resonance_search"];
const RESONANCE_METHODS: [&str; 4] = ["overlap", "tversky", "jaccard", "lucid_core"];

pub fn tools() -> Vec<J> {
    let storage = json!({"type":"string","minLength":1,"description":"Configured MCP provider name. Omit to use the same JITK_STORAGE setting as Write."});
    let call = json!({"type":"object","properties":{"tool":{"type":"string","minLength":1},"arguments":{"type":"object"}},
        "required":["tool","arguments"],"additionalProperties":false});
    let calls: serde_json::Map<String,J> = RESONANCE_METHODS.iter().map(|method| (method.to_string(), call.clone())).collect();
    vec![
        json!({"name":"read_capabilities","description":"Discover the selected storage MCP's actual retrieval tools and their input schemas. No storage access by JITK.",
            "inputSchema":{"type":"object","properties":{"storage":storage.clone()},"additionalProperties":false},
            "annotations":{"readOnlyHint":true,"destructiveHint":false}}),
        json!({"name":"read","description":"Invoke one exact read tool on the selected storage MCP. Discover the tool and its input schema with read_capabilities, then pass its arguments unchanged. No algorithm or storage substitution.",
            "inputSchema":{"type":"object","properties":{"storage":storage.clone(),"tool":{"type":"string","minLength":1},"arguments":{"type":"object"}},
                "required":["tool","arguments"],"additionalProperties":false},
            "annotations":{"readOnlyHint":true,"destructiveHint":false}}),
        json!({"name":"resonance_search","description":"Resonance Combinatrix: invoke Overlap, Tversky, Jaccard and Lucid Core concurrently through the selected storage MCP and return their unchanged results together after all finish. Discover the provider's exact tool names and argument schemas with read_capabilities. Supply one native call for each independently available capability; no fallback, score fusion, or storage access by JITK.",
            "inputSchema":{"type":"object","properties":{"storage":storage,"calls":{"type":"object","properties":calls,"required":RESONANCE_METHODS,"additionalProperties":false}},
                "required":["calls"],"additionalProperties":false},
            "annotations":{"readOnlyHint":true,"destructiveHint":false}})
    ]
}

fn selected(a: &J) -> Result<String, String> {
    let name = match a.get("storage") {
        Some(s) => s.as_str().ok_or("storage must be a configured provider name")?.to_owned(),
        None => std::env::var("JITK_STORAGE").unwrap_or_else(|_| "ladybug".into()),
    };
    if name.is_empty() || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
        return Err("storage must contain only letters, digits or underscores".into());
    }
    Ok(name)
}

/// Connection settings are owned by the host, never supplied as tool arguments.
/// The prefix is data, not an enum or a storage-specific implementation.
/// The existing writer's <NAME>_MCP_URL and <NAME>_TOKEN settings are reused.
struct Provider {
    name: String,
    endpoint: String,
    token: Option<String>,
    headers: Vec<(String,String)>,
    allowed: HashSet<String>,
    agent: ureq::Agent,
    next_id: u64,
}

impl Provider {
    fn connect(name: String) -> Result<Self,String> {
        let prefix = name.to_ascii_uppercase();
        let get = |key: &str| std::env::var(format!("{prefix}_{key}")).ok().filter(|v| !v.trim().is_empty());
        let endpoint = get("MCP_URL").ok_or_else(|| format!("No MCP endpoint configured for {name}; set {prefix}_MCP_URL"))?;
        let uri = url::Url::parse(&endpoint).map_err(|_| format!("Invalid {prefix}_MCP_URL"))?;
        if !matches!(uri.scheme(),"http"|"https") || uri.host_str().is_none() || !uri.username().is_empty() || uri.password().is_some() || uri.fragment().is_some() {
            return Err(format!("{prefix}_MCP_URL must be an HTTP(S) MCP endpoint without embedded credentials or fragment"));
        }
        let token = match get("MCP_TOKEN").or_else(||get("TOKEN")) {
            Some(v) => Some(v.trim().to_owned()),
            None => get("MCP_TOKEN_FILE").map(|path| owner_token(&path)).transpose()?,
        };
        let mut headers = Vec::new();
        if let Some(raw)=get("MCP_HEADERS_JSON") {
            let map: std::collections::BTreeMap<String,String> = serde_json::from_str(&raw).map_err(|_|format!("{prefix}_MCP_HEADERS_JSON must be a JSON object of string headers"))?;
            for (k,v) in map {
                if matches!(k.to_ascii_lowercase().as_str(),"authorization"|"host"|"content-length"|"content-type"|"accept"|"mcp-protocol-version"|"mcp-session-id") {
                    return Err(format!("Reserved connection header {k} in {prefix}_MCP_HEADERS_JSON"));
                }
                if ureq::http::HeaderName::from_bytes(k.as_bytes()).is_err() || ureq::http::HeaderValue::from_str(&v).is_err() {
                    return Err(format!("Invalid connection header in {prefix}_MCP_HEADERS_JSON"));
                }
                headers.push((k,v));
            }
        }
        let allowed=get("MCP_READ_TOOLS").unwrap_or_default().split(',').map(str::trim).filter(|s|!s.is_empty()).map(str::to_string).collect();
        let agent=ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(60))).http_status_as_error(false).max_redirects(0).build().into();
        Ok(Self{name,endpoint,token,headers,allowed,agent,next_id:0})
    }

    /// Both existing storage MCP endpoints serve stateless Streamable HTTP.
    /// Send normal MCP JSON-RPC messages, not database/API commands. Never follow
    /// redirects, retry another provider, or manufacture a tool result.
    fn rpc(&mut self, method: &str, params: J) -> Result<J,String> {
        self.next_id += 1;
        let message = json!({"jsonrpc":"2.0","id":self.next_id,"method":method,"params":params});
        let mut request=self.agent.post(&self.endpoint)
            .header("Content-Type","application/json").header("Accept","application/json, text/event-stream")
            .header("MCP-Protocol-Version","2025-06-18");
        if let Some(token)=&self.token { request=request.header("Authorization",&format!("Bearer {token}")); }
        for (key,value) in &self.headers { request=request.header(key.as_str(),value.as_str()); }
        // Do not expose credentials or the endpoint in errors. The upstream response itself
        // is retained for tool calls; network failures are explicitly not successful reads.
        let response=request.send_json(message).map_err(|_|format!("{} MCP {method}: transport failed; verify its configured connection",self.name))?;
        if !response.status().is_success() {return Err(format!("{} MCP {method}: HTTP {}",self.name,response.status().as_u16()));}
        let sse=response.body().mime_type()==Some("text/event-stream");
        let raw=response.into_body().into_with_config().limit(32*1024*1024).read_to_string().map_err(|_|format!("{} MCP {method}: unreadable or oversized response",self.name))?;
        parse_reply(&raw,sse,self.next_id).map_err(|e|format!("{} MCP {method}: {e}",self.name))
    }

    fn advertised(&mut self) -> Result<Vec<J>,String> {
        let mut all=Vec::new();
        let mut params=json!({});
        let mut cursors=HashSet::new();
        loop {
            let result=self.rpc("tools/list",params)?;
            let page=result["tools"].as_array().ok_or("MCP tools/list returned no tools array")?;
            all.extend(page.iter().cloned());
            let Some(cursor)=result["nextCursor"].as_str() else {break};
            if !cursors.insert(cursor.to_string()) {return Err("MCP tools/list repeated a cursor".into());}
            params=json!({"cursor":cursor});
        }
        Ok(all)
    }

    /// Forward only advertised read tools. A host can authorize a native read tool
    /// whose provider does not advertise readOnlyHint. No caller can grant itself
    /// arbitrary mutation tools, and universal router tools cannot recursively call themselves.
    fn is_read(&self, t: &J) -> bool {
        t["name"].as_str().is_some_and(|name|!is_router_tool(t)
            && t["annotations"]["readOnlyHint"] != false
            && t["annotations"]["destructiveHint"] != true
            && (self.allowed.contains(name) || t["annotations"]["readOnlyHint"] == true))
    }

    fn discover(&mut self) -> Result<J,String> {
        let tools=self.advertised()?;
        let reads=tools.iter().filter(|t|self.is_read(t)).cloned().collect::<Vec<_>>();
        Ok(json!({"storage":self.name,"tools":reads,"native_tools":tools,
            "management":"Native tool names and inputSchema are returned unchanged. tools lists authorized read tools; native_tools lists the actual provider inventory, not a grant to invoke it. A missing read-only annotation may require host authorization via the provider MCP_READ_TOOLS setting."}))
    }

    fn read(&mut self, name: &str, args: J) -> Result<J,String> {
        let tools=self.advertised()?;
        if !tools.iter().any(|t| t["name"].as_str()==Some(name)&&self.is_read(t)) {
            return Err(format!("Read tool {name} is not advertised/authorized on {}; call read_capabilities for that storage",self.name));
        }
        // This is the complete universal Read execution: select, then invoke the
        // provider's exact advertised MCP command with the caller's exact JSON object.
        self.rpc("tools/call",call_params(name,args))
    }
}

/// Read an existing owner-managed credential; never copy it into a plist, logs
/// or tool arguments. No storage file is opened by universal Read.
fn owner_token(path: &str) -> Result<String,String> {
    use std::{io::Read, os::unix::fs::{OpenOptionsExt, MetadataExt, PermissionsExt}};
    let file=std::fs::OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW).open(path)
        .map_err(|_|"Cannot open configured owner MCP token file")?;
    let md=file.metadata().map_err(|_|"Cannot examine configured owner MCP token file")?;
    if !md.is_file() || md.uid()!=unsafe{libc::getuid()} || md.permissions().mode() & 0o077 != 0 || md.len()>4096 {
        return Err("Configured MCP token file must be an owner-only regular file".into());
    }
    let mut token=String::new();
    file.take(4096).read_to_string(&mut token).map_err(|_|"Cannot read configured owner MCP token file")?;
    let token=token.trim();
    if token.is_empty() || token.chars().any(|c| matches!(c,'\r'|'\n')) {return Err("Invalid configured MCP token file".into());}
    Ok(token.to_owned())
}

/// Refuse our own router schemas, rather than reserving arbitrary native tool
/// names. A selected provider may legitimately expose a tool called "read".
fn is_router_tool(t: &J) -> bool {
    tools().iter().any(|ours| t["name"]==ours["name"] && t["inputSchema"]["properties"]==ours["inputSchema"]["properties"])
}

fn call_params(name: &str, args: J) -> J { json!({"name":name,"arguments":args}) }

/// JSON and the standard SSE response framing, matching the request id. Notifications
/// are never interpreted as a result. A JSON-RPC error cannot become an empty success.
fn parse_reply(raw: &str,sse: bool,id: u64) -> Result<J,String> {
    let reply=if sse {
        raw.replace("\r\n","\n").split("\n\n").filter_map(|event|{
            let data=event.lines().filter_map(|l|l.strip_prefix("data:")).map(|l|l.strip_prefix(' ').unwrap_or(l)).collect::<Vec<_>>().join("\n");
            serde_json::from_str::<J>(&data).ok()
        }).find(|v|v["id"]==json!(id)).ok_or("MCP SSE response did not contain the matching reply")?
    } else {
        serde_json::from_str::<J>(raw).map_err(|_|"Invalid MCP JSON response")?
    };
    if reply["id"]!=json!(id) || reply["jsonrpc"]!="2.0" {return Err("MCP response identity mismatch".into());}
    if let Some(error)=reply.get("error"){return Err(format!("Native MCP JSON-RPC error: {error}"));}
    reply.get("result").cloned().ok_or_else(||"MCP response omitted result".into())
}

/// Compose four exact MCP calls, not four algorithms. Independent workers start
/// together; the join preserves capability order regardless of completion order.
fn resonance_combinatrix<F>(storage: &str, calls: &J, invoke: F) -> Result<J,String>
where F: Fn(&str, &str, J) -> Result<J,String> + Sync {
    let requests: Vec<_> = RESONANCE_METHODS.iter().map(|&method| {
        let call = &calls[method];
        let tool = call["tool"].as_str().ok_or_else(|| format!("{method}: tool is required"))?;
        let arguments = call["arguments"].as_object().ok_or_else(|| format!("{method}: arguments must be an object"))?;
        Ok((method, tool, J::Object(arguments.clone())))
    }).collect::<Result<_,String>>()?;
    let outcomes = std::thread::scope(|scope| {
        let mut jobs = Vec::with_capacity(requests.len());
        for (method, tool, arguments) in requests {
            let invoke = &invoke;
            let job = std::thread::Builder::new().spawn_scoped(scope, move || {
                let start = std::time::Instant::now();
                let outcome = invoke(storage, tool, arguments);
                (outcome, start.elapsed().as_millis() as u64)
            });
            jobs.push((method, tool, job));
        }
        jobs.into_iter().map(|(method, tool, job)| {
            match job {
                Ok(job) => match job.join() {
                    Ok((Ok(native), elapsed_ms)) => {
                        // Preserve the complete native MCP result, not just its hits.
                        let complete = serde_json::from_value::<CallToolResult>(native.clone()).is_ok()
                            && native["isError"] != true;
                        json!({"capability":method,"tool":tool,"complete":complete,"elapsed_ms":elapsed_ms,"result":native})
                    }
                    Ok((Err(error), elapsed_ms)) => json!({"capability":method,"tool":tool,"complete":false,"elapsed_ms":elapsed_ms,"error":error}),
                    Err(_) => json!({"capability":method,"tool":tool,"complete":false,"error":"MCP worker panicked"}),
                },
                Err(error) => json!({"capability":method,"tool":tool,"complete":false,"error":format!("Could not start MCP worker: {error}")}),
            }
        }).collect::<Vec<_>>()
    });
    let completed = outcomes.iter().filter(|outcome| outcome["complete"] == true).count();
    let result = json!({"storage":storage,"composition":"resonance","complete":completed == RESONANCE_METHODS.len(),
        "status":if completed == RESONANCE_METHODS.len() {"completed"} else if completed == 0 {"failed"} else {"partial"},
        "results":outcomes});
    Ok(json!({"content":[{"type":"text","text":result.to_string()}],"structuredContent":result,"isError":completed == 0}))
}

pub async fn invoke(r: CallToolRequestParams) -> Result<CallToolResponse,ErrorData> {
    let name=r.name.to_string();
    let args=r.arguments.map(J::Object).unwrap_or_else(||json!({}));
    let result=tokio::task::spawn_blocking(move || -> Result<J,String>{
        let declared=tools().into_iter().find(|t|t["name"].as_str()==Some(name.as_str())).ok_or("Unknown universal read tool")?;
        let schema=jsonschema::validator_for(&declared["inputSchema"]).map_err(|e|e.to_string())?;
        if !schema.is_valid(&args){return Err("Invalid read arguments; inspect the MCP tool schema".into());}
        let storage=selected(&args)?;
        let started=std::time::Instant::now();
        if name=="resonance_search" {
            let result=resonance_combinatrix(&storage,&args["calls"],|storage,tool,arguments| {
                Provider::connect(storage.to_owned())?.read(tool,arguments)
            });
            tracing::debug!(storage=%storage,operation=%name,elapsed_ms=started.elapsed().as_millis() as u64,answered=result.is_ok());
            return result;
        }
        let mut provider=Provider::connect(storage)?;
        let result=if name=="read_capabilities" {
            provider.discover().map(|d|json!({"content":[{"type":"text","text": d.to_string()}],"structuredContent":d,"isError":false}))
        } else {
            provider.read(args["tool"].as_str().ok_or("tool is required")?,args["arguments"].clone())
        };
        tracing::debug!(storage=%provider.name,operation=%name,elapsed_ms=started.elapsed().as_millis() as u64,answered=result.is_ok());
        result
    }).await.map_err(|e|ErrorData::internal_error(e.to_string(),None))?
      .map_err(|e|ErrorData::internal_error(e,None))?;
    // Preserve the native MCP result (including its result content, structuredContent
    // and isError); do not invent JITK records or attach a Ladybug receipt.
    let result: CallToolResult=serde_json::from_value(result).map_err(|e|ErrorData::internal_error(format!("Invalid native MCP tool result: {e}"),None))?;
    Ok(result.into())
}

/// An independent universal MCP can run with no database open or configured.
#[derive(Clone)]
pub struct ReadMcp;
impl ServerHandler for ReadMcp {
    fn get_info(&self) -> ServerConfig {
        let caps:ServerCapabilities=serde_json::from_value(json!({"tools":{"listChanged":false}})).expect("capabilities");
        ServerConfig::new(caps).with_server_info(Implementation::new("just-in-time-knowledge-read",crate::mcp::VERSION))
    }
    async fn list_tools(&self,_r:Option<PaginatedRequestParams>,_c:RequestContext<RoleServer>)->Result<ListToolsResult,ErrorData>{
        serde_json::from_value(json!({"tools":tools()})).map_err(|e|ErrorData::internal_error(e.to_string(),None))
    }
    async fn call_tool(&self,r:CallToolRequestParams,_c:RequestContext<RoleServer>)->Result<CallToolResponse,ErrorData>{invoke(r).await}
}

pub fn serve_stdio() -> Result<(),String> {
    use rmcp::ServiceExt;
    tokio::runtime::Builder::new_multi_thread().enable_all().build().map_err(|e|e.to_string())?.block_on(async{
        let running=ReadMcp.serve(rmcp::transport::stdio()).await.map_err(|e|e.to_string())?;
        running.waiting().await.map(|_|()).map_err(|e|e.to_string())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn resonance_joins_four_independent_calls_and_preserves_native_results() {
        let calls=json!({
            "overlap":{"tool":"native_a","arguments":{"query":"a"}},
            "tversky":{"tool":"native_b","arguments":{"alpha":0.3}},
            "jaccard":{"tool":"native_c","arguments":{"query":"c"}},
            "lucid_core":{"tool":"native_d","arguments":{"scope":{"project":"p"}}}
        });
        let barrier=std::sync::Barrier::new(4);
        let response=resonance_combinatrix("selected_provider",&calls,|storage,tool,arguments| {
            assert_eq!(storage,"selected_provider");
            barrier.wait(); // Both independent and simultaneous; no algorithm execution here.
            Ok(json!({"content":[{"type":"text","text":tool}],"structuredContent":arguments,"isError":false}))
        }).unwrap();
        let combined=&response["structuredContent"];
        assert_eq!(combined["status"],"completed");
        let result=combined["results"].as_array().unwrap();
        assert_eq!(result.len(),4);
        for (method, row) in RESONANCE_METHODS.iter().zip(result) {
            assert_eq!(row["capability"],*method);
            assert_eq!(row["tool"],calls[*method]["tool"]);
            assert_eq!(row["result"]["structuredContent"],calls[*method]["arguments"]);
        }
    }
    #[test]
    fn resonance_retains_failures_without_replacing_capabilities() {
        let calls=json!({
            "overlap":{"tool":"a","arguments":{}},
            "tversky":{"tool":"b","arguments":{}},
            "jaccard":{"tool":"c","arguments":{}},
            "lucid_core":{"tool":"d","arguments":{}}
        });
        let response=resonance_combinatrix("selected_provider",&calls,|_,tool,_| {
            if tool=="b" {return Err("not advertised".into())}
            Ok(json!({"content":[{"type":"text","text":tool}],"isError":tool=="d"}))
        }).unwrap();
        let combined=&response["structuredContent"];
        assert_eq!(combined["status"],"partial");
        assert_eq!(combined["complete"],false);
        assert_eq!(combined["results"][1]["error"],"not advertised");
        assert_eq!(combined["results"][3]["result"]["isError"],true);
    }
    #[test]
    fn resonance_requires_all_four_exact_calls() {
        let schema=tools().into_iter().find(|t|t["name"]=="resonance_search").unwrap();
        let validator=jsonschema::validator_for(&schema["inputSchema"]).unwrap();
        assert!(!validator.is_valid(&json!({"calls":{}})));
        assert!(is_router_tool(&schema));
    }

    #[test]
    fn exact_provider_payload_is_not_interpreted() {
        let args=json!({"query":"literal","options":{"threshold":0.7},"scope":{"project":"p"}});
        assert_eq!(call_params("any_provider_tool",args.clone()),json!({"name":"any_provider_tool","arguments":args}));
    }
    #[test]
    fn handoff_calls_are_forwarded_without_provider_specific_translation() {
        let fixture:J=serde_json::from_str(include_str!("../tests/fixtures/universal-read-handoff-calls.json")).unwrap();
        let calls=fixture["calls"].as_array().unwrap();
        assert_eq!(calls.len(),13);
        for call in calls {
            let args=&call["arguments"];
            let name=args["tool"].as_str().unwrap();
            let body=call_params(name,args["arguments"].clone());
            assert_eq!(body["name"],args["tool"]);
            assert_eq!(body["arguments"],args["arguments"]);
            assert!(body.get("storage").is_none());
        }
    }
    #[test]
    fn native_read_name_is_not_reserved() {
        assert!(is_router_tool(&tools()[1]));
        assert!(!is_router_tool(&json!({"name":"read","inputSchema":{"properties":{"id":{"type":"string"}}}})));
    }
    #[test]
    fn native_result_and_error_are_not_rewritten() {
        let native=json!({"content":[{"type":"text","text":"native output"}],"structuredContent":{"native":[1,2]},"isError":true});
        let wire=json!({"jsonrpc":"2.0","id":1,"result":native});
        assert_eq!(parse_reply(&wire.to_string(),false,1).unwrap(),wire["result"]);
        assert!(parse_reply(&wire.to_string(),false,2).is_err());
        assert!(parse_reply(&json!({"jsonrpc":"2.0","id":1,"error":{"code":-32602,"message":"invalid args"}}).to_string(),false,1).is_err());
    }
    #[test]
    fn storage_names_are_not_a_provider_enum() {
        assert_eq!(selected(&json!({"storage":"future_provider"})).unwrap(),"future_provider");
        assert!(selected(&json!({"storage":"http://caller-endpoint"})).is_err());
    }
}
