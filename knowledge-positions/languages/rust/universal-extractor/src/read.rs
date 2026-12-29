//! Universal read boundary. JITK selects an MCP endpoint, discovers its tools and
//! forwards an exact tool call. It does not know any storage schema, query language,
//! index, vector profile, graph algorithm, or storage client, and links no engine.
//!
//! The native MCP remains responsible for its own arguments, authorization, results,
//! execution and algorithms.
use rmcp::model::{CallToolRequestParams, CallToolResponse, CallToolResult, Implementation, ListToolsResult, PaginatedRequestParams, ServerCapabilities, ServerConfig};
use rmcp::service::RequestContext;
use rmcp::{ErrorData, RoleServer, ServerHandler};
use serde_json::{json, Value as J};
use crate::storages::Session;
use std::collections::HashSet;

pub const NAMES: &[&str] = &["read_capabilities", "read", "resonance_search"];
const RESONANCE_METHODS: [&str; 4] = ["overlap", "tversky", "jaccard", "lucid_core"];

pub fn tools() -> Vec<J> {
    let storage = json!({"type":"string","minLength":1,"description":"Configured MCP provider name. Omit to use the same JITK_STORAGE setting as Write."});
    vec![
        json!({"name":"read_capabilities","description":"Discover the selected storage MCP's actual retrieval tools and their input schemas. No storage access by JITK.",
            "inputSchema":{"type":"object","properties":{"storage":storage.clone()},"additionalProperties":false},
            "annotations":{"readOnlyHint":true,"destructiveHint":false}}),
        json!({"name":"read","description":"Invoke one exact read tool on the selected storage MCP. Discover the tool and its input schema with read_capabilities, then pass its arguments unchanged. No algorithm or storage substitution. When the tool searches: always ask for at least the top five and expect the answer within the top five, not necessarily first; if it is not there, that is a miss: requery. Do not reorder results toward an answer you presume.",
            "inputSchema":{"type":"object","properties":{"storage":storage.clone(),"tool":{"type":"string","minLength":1},"arguments":{"type":"object"}},
                "required":["tool","arguments"],"additionalProperties":false},
            "annotations":{"readOnlyHint":true,"destructiveHint":false}}),
        json!({"name":"resonance_search","description":"Execute the selected provider's independently advertised Overlap, Tversky, Jaccard and Lucid Core capabilities concurrently. Pass the question, native scope and optionally vector-selected canonical KP ids; no caller-selected algorithm aliases. Return all results after completion.",
            "inputSchema":{"type":"object","properties":{"storage":storage,"question":{"type":"string","minLength":1},
                "scope":{"type":"object"},"ids":{"type":"array","items":{"type":"string","minLength":1},"uniqueItems":true},
                "limit":{"type":"integer","minimum":1,"maximum":200},"alpha":{"type":"number","minimum":0,"maximum":1},
                "beta":{"type":"number","minimum":0,"maximum":1},"bias":{"type":"number","minimum":0,"maximum":1}},
                "required":["question","scope"],"additionalProperties":false},
            "annotations":{"readOnlyHint":true,"destructiveHint":false}})
    ]
}

fn selected(a: &J) -> Result<String, String> {
    let name = match a.get("storage") {
        Some(s) => s.as_str().ok_or("storage must be a configured provider name")?.to_owned(),
        None => std::env::var("JITK_STORAGE").unwrap_or_else(|_| "ladybug".into()),
    };
    Ok(name)
}

/// Connection settings are owned by the host, in the storage list, never supplied as tool arguments.
struct Provider {
    session: Session,
    allowed: HashSet<String>,
}

impl Provider {
    fn connect(name: &str) -> Result<Self,String> {
        let session=Session::open(name).map_err(|e|e.to_string())?;
        let allowed=session.storage.read_tools.iter().cloned().collect();
        Ok(Self{session,allowed})
    }

    fn advertised(&self) -> Result<Vec<J>,String> { self.session.tools().map_err(|e|e.to_string()) }

    /// Forward only advertised read tools. A host can authorize a native read tool
    /// whose provider does not advertise readOnlyHint. No caller can grant itself
    /// arbitrary mutation tools, and universal router tools cannot recursively call themselves.
    fn is_read(&self, t: &J) -> bool {
        t["name"].as_str().is_some_and(|name|!is_router_tool(t)
            && t["annotations"]["readOnlyHint"] != false
            && t["annotations"]["destructiveHint"] != true
            && (self.allowed.contains(name) || t["annotations"]["readOnlyHint"] == true))
    }

    fn discover(&self) -> Result<J,String> {
        let tools=self.advertised()?;
        let reads=tools.iter().filter(|t|self.is_read(t)).cloned().collect::<Vec<_>>();
        Ok(json!({"storage":self.session.name,"tools":reads,"native_tools":tools,
            "management":"Native tool names and inputSchema are returned unchanged. tools lists authorized read tools; native_tools lists the actual provider inventory, not a grant to invoke it. A missing read-only annotation may require host authorization via the storage list's readTools."}))
    }

    fn read(&self, name: &str, args: J) -> Result<J,String> {
        let tools=self.advertised()?;
        if !tools.iter().any(|t| t["name"].as_str()==Some(name)&&self.is_read(t)) {
            return Err(format!("Read tool {name} is not advertised/authorized on {}; call read_capabilities for that storage",self.session.name));
        }
        // This is the complete universal Read execution: select, then invoke the
        // provider's exact advertised MCP command with the caller's exact JSON object.
        self.session.call(name,args).map_err(|e|e.to_string())
    }
}

/// Refuse our own router schemas, rather than reserving arbitrary native tool
/// names. A selected provider may legitimately expose a tool called "read".
fn is_router_tool(t: &J) -> bool {
    tools().iter().any(|ours| t["name"]==ours["name"] && t["inputSchema"]["properties"]==ours["inputSchema"]["properties"])
}

/// Bind by the provider's advertised algorithm contract, never by caller labels
/// or provider name. Reject ambiguity and validate each native argument schema.
fn resonance_bindings(tools: &[J], a: &J) -> Vec<(&'static str,Result<(String,J),String>)> {
    RESONANCE_METHODS.iter().map(|&method|{
        let capability=format!("jitk.resonance.{method}");
        let mut matching=tools.iter().filter(|t| t["inputSchema"]["properties"]["capability"]["const"]==capability
            && t["inputSchema"]["required"].as_array().is_some_and(|r|r.iter().any(|v|v=="capability")));
        let bound=(||{
            let tool=matching.next().ok_or_else(||format!("Selected MCP does not advertise {capability}"))?;
            if matching.next().is_some(){return Err(format!("Ambiguous native capability: {capability}"))}
            let name=tool["name"].as_str().ok_or("Native capability omitted its tool name")?;
            let mut args=json!({"capability":capability,"question":a["question"],"scope":a["scope"]});
            for key in ["ids","limit","alpha","beta","bias"] {
                if matches!(key,"alpha"|"beta"|"bias")&&method!="tversky"{continue}
                if let Some(v)=a.get(key){args[key]=v.clone();}
            }
            let validator=jsonschema::validator_for(&tool["inputSchema"]).map_err(|e|e.to_string())?;
            if !validator.is_valid(&args){return Err(format!("{capability}: inputs do not satisfy the advertised native schema"))}
            Ok((name.to_owned(),args))
        })();
        (method,bound)
    }).collect()
}

/// Compose four capability-bound MCP calls. Independent workers are launched
/// before any joins; result order is fixed, irrespective of completion order.
fn resonance_combinatrix<F>(storage: &str, requests: Vec<(&str,Result<(String,J),String>)>, invoke: F) -> J
where F: Fn(&str, &str, J) -> Result<J,String> + Sync {
    let outcomes = std::thread::scope(|scope| {
        let mut jobs = Vec::with_capacity(requests.len());
        for (method, request) in requests {
            let invoke = &invoke;
            jobs.push((method,request.map(|(tool,arguments)|{
                let worker_tool=tool.clone();
                let job=std::thread::Builder::new().spawn_scoped(scope,move ||{
                    let start=std::time::Instant::now();
                    let outcome=invoke(storage,&worker_tool,arguments);
                    (outcome,start.elapsed().as_millis() as u64)
                });
                (tool,job)
            })));
        }
        jobs.into_iter().map(|(method, request)| {
            let (tool,job)=match request {
                Ok(v)=>v,
                Err(error)=>return json!({"capability":method,"complete":false,"invocation_succeeded":false,"executed":false,"algorithm_calls":0,"result_count":0,"error":error}),
            };
            match job {
                Ok(job) => match job.join() {
                    Ok((Ok(native), elapsed_ms)) => {
                        let expected=format!("jitk.resonance.{method}");
                        let returned=native["structuredContent"]["capability"].as_str()
                            .or_else(||native["structuredContent"]["data"]["capability"].as_str());
                        let valid=serde_json::from_value::<CallToolResult>(native.clone()).is_ok() && native["isError"]!=true;
                        let identified=returned==Some(expected.as_str());
                        let structured=&native["structuredContent"];
                        let data=if structured["capability"].as_str().is_some(){structured}else{&structured["data"]};
                        let recognized=valid&&identified;
                        // Only the provider can attest that its algorithm ran. Missing execution
                        // metadata is unknown, not a fabricated execution or a zero.
                        let calls=if recognized {data["algorithm_calls"].as_u64()}else{None};
                        let executed=if recognized {
                            data["executed"].as_bool().filter(|v|calls.is_none_or(|n|*v==(n>0)))
                        }else{None};
                        let result_count=if recognized {data["results"].as_array().map(Vec::len)}else{None};
                        let complete=recognized&&executed.is_some()&&result_count.is_some()
                            &&structured["outcome"]!="partial"&&data["coverage"]["complete"]!=false;
                        json!({"capability":method,"tool":tool,"complete":complete,
                            "invocation_succeeded":valid,"binding_confirmed":identified,
                            "executed":executed,"algorithm_calls":calls,"result_count":result_count,
                            "elapsed_ms":elapsed_ms,"result":without_copy(native),
                            "binding_error":if identified{J::Null}else{json!("Provider did not return the bound capability identity")}})
                    }
                    Ok((Err(error), elapsed_ms)) => json!({"capability":method,"tool":tool,"complete":false,"invocation_succeeded":false,"executed":null,"algorithm_calls":null,"result_count":null,"elapsed_ms":elapsed_ms,"error":error}),
                    Err(_) => json!({"capability":method,"tool":tool,"complete":false,"invocation_succeeded":false,"executed":null,"algorithm_calls":null,"result_count":null,"error":"MCP worker panicked"}),
                },
                Err(error) => json!({"capability":method,"tool":tool,"complete":false,"invocation_succeeded":false,"executed":false,"algorithm_calls":0,"result_count":0,"error":format!("Could not start MCP worker: {error}")}),
            }
        }).collect::<Vec<_>>()
    });
    let completed=outcomes.iter().filter(|o|o["complete"]==true).count();
    let succeeded=outcomes.iter().filter(|o|o["invocation_succeeded"]==true&&o["binding_confirmed"]==true).count();
    let result=json!({"storage":storage,"composition":"resonance","complete":completed==RESONANCE_METHODS.len(),
        "status":if completed==RESONANCE_METHODS.len(){"completed"}else if succeeded==0{"failed"}else{"partial"},"results":outcomes});
    json!({"content":[{"type":"text","text":result.to_string()}],"structuredContent":result,"isError":succeeded==0})
}

/// An MCP result repeats `structuredContent` as JSON text for older clients. Inside a combined answer
/// that copy is dropped; only an exact copy is, so nothing is lost.
fn without_copy(mut result: J) -> J {
    let copied = !result["structuredContent"].is_null() && result["content"].as_array().is_some_and(|c| c.len()==1
        && c[0]["text"].as_str().and_then(|t|serde_json::from_str::<J>(t).ok()).is_some_and(|v|v==result["structuredContent"]));
    if copied { result["content"]=json!([]); }
    result
}

fn run_resonance(storage:&str,a:&J)->Result<J,String>{
    let provider=Provider::connect(storage)?;
    let tools=provider.advertised()?.into_iter().filter(|t|provider.is_read(t)).collect::<Vec<_>>();
    let bindings=resonance_bindings(&tools,a);
    // One connection and one discovery; the workers call the already validated read-only
    // tools on it at the same time.
    Ok(resonance_combinatrix(storage,bindings,|_,tool,arguments|{
        provider.session.call(tool,arguments).map_err(|e|e.to_string())
    }))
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
            let result=run_resonance(&storage,&args);
            tracing::debug!(storage=%storage,operation=%name,elapsed_ms=started.elapsed().as_millis() as u64,answered=result.is_ok());
            return result;
        }
        let provider=Provider::connect(&storage)?;
        let result=if name=="read_capabilities" {
            provider.discover().map(|d|json!({"content":[{"type":"text","text": d.to_string()}],"structuredContent":d,"isError":false}))
        } else {
            provider.read(args["tool"].as_str().ok_or("tool is required")?,args["arguments"].clone())
        };
        tracing::debug!(storage=%storage,operation=%name,elapsed_ms=started.elapsed().as_millis() as u64,answered=result.is_ok());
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
        ServerConfig::new(caps).with_server_info(Implementation::new("just-in-time-knowledge-read",env!("CARGO_PKG_VERSION")))
    }
    async fn list_tools(&self,_r:Option<PaginatedRequestParams>,_c:RequestContext<RoleServer>)->Result<ListToolsResult,ErrorData>{
        serde_json::from_value(json!({"tools":tools()})).map_err(|e|ErrorData::internal_error(e.to_string(),None))
    }
    async fn call_tool(&self,r:CallToolRequestParams,_c:RequestContext<RoleServer>)->Result<CallToolResponse,ErrorData>{invoke(r).await}
}

pub async fn serve_stdio() -> Result<(),String> {
    use rmcp::ServiceExt;
    let running=ReadMcp.serve(rmcp::transport::stdio()).await.map_err(|e|e.to_string())?;
    running.waiting().await.map(|_|()).map_err(|e|e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn advertised_resonance() -> Vec<J> {
        RESONANCE_METHODS.iter().map(|method|json!({"name":format!("actual_{method}"),"inputSchema":{
            "type":"object","properties":{"capability":{"const":format!("jitk.resonance.{method}")},
                "question":{"type":"string"},"scope":{"type":"object"}},"required":["capability","question","scope"],"additionalProperties":false}})).collect()
    }
    #[test]
    fn resonance_joins_four_independent_calls_and_preserves_native_results() {
        let a=json!({"question":"query","scope":{"project":"p"}});
        let bindings=resonance_bindings(&advertised_resonance(),&a);
        let barrier=std::sync::Barrier::new(4);
        let response=resonance_combinatrix("selected_provider",bindings,|storage,tool,arguments| {
            assert_eq!(storage,"selected_provider");barrier.wait();
            let mut data=arguments;
            data["executed"]=json!(true);data["algorithm_calls"]=json!(1);data["results"]=json!([]);
            Ok(json!({"content":[{"type":"text","text":tool}],"structuredContent":data,"isError":false}))
        });
        let combined=&response["structuredContent"];
        assert_eq!(combined["status"],"completed");
        let results=combined["results"].as_array().unwrap();
        for (method,row) in RESONANCE_METHODS.iter().zip(results) {
            assert_eq!(row["capability"],*method);
            assert_eq!(row["tool"],format!("actual_{method}"));
            assert_eq!(row["result"]["structuredContent"]["question"],"query");
        }
    }
    #[test]
    fn only_an_exact_text_copy_is_dropped() {
        let copy=json!({"content":[{"type":"text","text":"{\"a\":1}"}],"structuredContent":{"a":1},"isError":false});
        assert_eq!(without_copy(copy.clone())["content"],json!([]));
        for kept in [json!({"content":[{"type":"text","text":"{\"a\":2}"}],"structuredContent":{"a":1}}),
            json!({"content":[{"type":"text","text":"words"}],"structuredContent":{"a":1}}),
            json!({"content":[{"type":"text","text":"null"}]})] {
            assert_eq!(without_copy(kept.clone()),kept);
        }
    }
    #[test]
    fn resonance_rejects_unrelated_or_ambiguous_tools_and_preserves_failures() {
        let a=json!({"question":"query","scope":{}});
        let mut advertised=advertised_resonance();
        let mut duplicate=advertised[1].clone();duplicate["name"]=json!("duplicate");
        advertised.push(duplicate);
        advertised.remove(2); // missing Jaccard
        let response=resonance_combinatrix("selected_provider",resonance_bindings(&advertised,&a),|_,tool,arguments|{
            Ok(json!({"content":[{"type":"text","text":tool}],"structuredContent":arguments,"isError":tool=="actual_lucid_core"}))
        });
        let combined=&response["structuredContent"];
        assert_eq!(combined["status"],"partial");
        assert_eq!(combined["results"][1]["complete"],false);
        assert!(combined["results"][2]["error"].as_str().unwrap().contains("does not advertise"));
        assert_eq!(combined["results"][3]["result"]["isError"],true);
    }
    #[test]
    fn resonance_distinguishes_empty_selection_executed_empty_and_unknown() {
        let a=json!({"question":"query","scope":{"project":"p"}});
        let run=|executed:Option<bool>| resonance_combinatrix("selected_provider",resonance_bindings(&advertised_resonance(),&a),|_,tool,arguments|{
            let mut data=json!({"capability":arguments["capability"],"results":[],"coverage":{"complete":true}});
            if let Some(v)=executed{
                data["executed"]=json!(v);data["algorithm_calls"]=json!(if v{1}else{0});
            }
            Ok(json!({"content":[{"type":"text","text":tool}],"structuredContent":{"outcome":"completed","data":data},"isError":false}))
        });
        for executed in [Some(false),Some(true),None] {
            let response=run(executed);
            assert_eq!(response["isError"],false);
            let combined=&response["structuredContent"];
            assert_eq!(combined["status"],if executed.is_some(){"completed"}else{"partial"});
            for row in combined["results"].as_array().unwrap(){
                assert_eq!(row["invocation_succeeded"],true);
                assert_eq!(row["executed"],json!(executed));
                assert_eq!(row["result_count"],0);
                assert_eq!(row["algorithm_calls"],json!(executed.map(|v|if v{1}else{0})));
            }
        }
    }
    #[test]
    fn resonance_does_not_accept_caller_selected_tools() {
        let schema=tools().into_iter().find(|t|t["name"]=="resonance_search").unwrap();
        let validator=jsonschema::validator_for(&schema["inputSchema"]).unwrap();
        assert!(!validator.is_valid(&json!({"question":"q","scope":{},"calls":{}})));
        assert!(is_router_tool(&schema));
    }

    #[test]
    fn native_read_name_is_not_reserved() {
        assert!(is_router_tool(&tools()[1]));
        assert!(!is_router_tool(&json!({"name":"read","inputSchema":{"properties":{"id":{"type":"string"}}}})));
    }
    #[test]
    fn storage_names_are_not_a_provider_enum() {
        assert_eq!(selected(&json!({"storage":"future_provider"})).unwrap(),"future_provider");
        assert_eq!(selected(&json!({"storage":"my-files"})).unwrap(),"my-files");
        assert!(selected(&json!({"storage":1})).is_err());
    }
}
