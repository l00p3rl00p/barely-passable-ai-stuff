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
use crate::storages::{Error as StorageError, Session};
use std::collections::HashSet;

pub const NAMES: &[&str] = &["read_capabilities", "read", "hybrid_3"];

// Hybrid option 3: parallel recall, neighborhood expansion, lexical and fuzzy last.
const HYBRID_3_RECALL: &[&str] = &["semantic_vector", "ngram_vector", "vector", "resonance_lucid_core", "resonance_overlap", "resonance_tversky", "resonance_jaccard"];
const HYBRID_3_NEIGHBORHOOD: &[&str] = &["structural", "graph_bfs", "graph_ancestors", "graph_descendants", "graph_connected_components", "graph_cycle", "graph_bipartite", "graph_minimum_spanning_forest"];
const HYBRID_3_LEXICAL: &[&str] = &["lexical", "fuzzy"];

pub fn tools() -> Vec<J> {
    let storage = json!({"type":"string","minLength":1,"description":"Configured MCP provider name. Omit to use the same JITK_STORAGE setting as Write."});
    let mut declared=vec![
        json!({"name":"read_capabilities","description":"Discover the selected storage MCP's actual retrieval tools and their input schemas. No storage access by JITK.",
            "inputSchema":{"type":"object","properties":{"storage":storage.clone()},"additionalProperties":false},
            "annotations":{"readOnlyHint":true,"destructiveHint":false}}),
        json!({"name":"read","description":"Invoke one exact read tool on the selected storage MCP. Discover the tool and its input schema with read_capabilities, then pass its arguments unchanged. No algorithm or storage substitution. When the tool searches: always ask for at least the top five and expect the answer within the top five, not necessarily first; if it is not there, that is a miss: requery. Do not reorder results toward an answer you presume.",
            "inputSchema":{"type":"object","properties":{"storage":storage.clone(),"tool":{"type":"string","minLength":1},"arguments":{"type":"object"}},
                "required":["tool","arguments"],"additionalProperties":false},
            "annotations":{"readOnlyHint":true,"destructiveHint":false}}),
        json!({"name":"hybrid_3","description":"Hybrid option 3: recall (vector + resonance concurrently), structural and graph on the union of recalled KPs, then lexical and fuzzy. Calls must name actual authorized native/library-backed provider tools, not handwritten scoring or synthetic aliases. Discover schemas first. Missing capability or native continuation remains visible; no algorithm substitution.",
            "inputSchema":{"type":"object","additionalProperties":false,"required":["calls"],"properties":{"storage":{"type":"string"},"calls":{"type":"object","description":"Map each hybrid method to its exact native invocation. Omit unavailable methods; they are reported, not silently treated as empty.",
                "additionalProperties":{"type":"object","required":["tool","arguments","rows_pointer","id_pointer"],"additionalProperties":false,"properties":{"tool":{"type":"string"},"arguments":{"type":"object"},"rows_pointer":{"type":"string","description":"JSON pointer into the complete native MCP response for its result rows"},"id_pointer":{"type":"string","description":"Pointer within each row to its canonical KP id; empty pointer for a string row"},"seed_argument_pointer":{"type":"string","description":"Pointer to a pre-existing null parameter in arguments, populated with all prior-stage KP IDs. Required for structural/graph calls; optional for lexical/fuzzy."},"library_input":{"type":"boolean","description":"For the four resonance methods only: the native call returns actual learned-use input rows (probe_tokens/tokens or probe_vector/vector/vector_space/probe_space/access_histories_ms). Invoke the textdistance or Lucid Core library on those rows."},"continuation_pointer":{"type":"string","description":"Optional native response pointer to an unfinished page marker or cursor; the native receipt remains intact."}}}}}},
            "annotations":{"readOnlyHint":true,"destructiveHint":false}})
    ];
    declared.extend(crate::instrumentation::diagnostics::tools());
    declared
}

fn selected(a: &J) -> Result<String, String> {
    let name = match a.get("storage") {
        Some(s) => s.as_str().ok_or("storage must be a configured provider name")?.to_owned(),
        None => crate::setting("JITK_STORAGE").map_err(|e| e.to_string())?,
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
        let session=Session::open(name).map_err(|e|safe_storage_error(e,"connect to the selected provider"))?;
        let allowed=session.storage.read_tools.iter().cloned().collect();
        Ok(Self{session,allowed})
    }

    fn advertised(&self) -> Result<Vec<J>,String> { self.session.tools().map_err(|e|safe_storage_error(e,"discover native capabilities")) }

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
        self.session.call(name,args).map_err(|e|safe_storage_error(e,"invoke the native read tool"))
    }
}

// Host/transport errors are not source evidence. Do not forward arbitrary host paths,
// helper output or credential-bearing endpoint errors to the MCP client.
fn safe_storage_error(error: StorageError, operation: &str) -> String {
    match error {
        StorageError::Refused(_) => format!("Unable to {operation}: request refused. Check the configured storage, connection and advertised tool schema; use read_capabilities to rediscover authorized tools."),
        StorageError::Unknown(_) => format!("Unable to confirm whether the provider could {operation}. Check connectivity and the native server status before repeating the operation."),
    }
}

fn native_status(native: &J, has_rows: bool, continuation: bool) -> &'static str {
    let d=&native["structuredContent"];
    let outcome=d["outcome"].as_str().or_else(|| d["status"].as_str()).or_else(||d["data"]["outcome"].as_str());
    if native["isError"]==true || matches!(outcome,Some("failed"|"error"|"refused"|"rejected"|"blocked"|"unavailable"|"unsupported")) {
        return "failed";
    }
    if !has_rows || continuation || d["truncated"]==true || d["coverage"]["complete"]==false ||
        d["executed"]==false || d["data"]["executed"]==false || d["data"]["coverage"]["complete"]==false ||
        d["data"]["pagination"]["has_more"]==true || d["pagination"]["has_more"]==true ||
        matches!(outcome,Some("partial"|"incomplete"|"unknown"|"pending"|"in_progress")) {
        return "partial";
    }
    if outcome.is_some_and(|o|!matches!(o,"returned"|"completed"|"complete"|"success"|"accepted"|"no_evidence")) {
        return "partial";
    }
    "returned"
}

// Composition only: providers own algorithms, ranking, evidence, scope and continuation.
// Keep the complete native receipts, including graph results that are not KP identities.
fn hybrid_stage(provider: &Provider, calls: &J, methods: &[&str], seeds: &[String], require_seeds: bool) -> Vec<J> {
    std::thread::scope(|scope| {
        let tasks: Vec<_> = methods.iter().map(|&method| scope.spawn(move || {
            let started=std::time::Instant::now();
            let missing=|reason: &str| json!({"method":method,"status":"unavailable","reason":reason});
            let Some(call)=calls.get(method) else { return missing("native capability not configured; use read_capabilities to identify the provider capability") };
            if require_seeds && seeds.is_empty() { return missing("no verified recall identities; structural and graph expansion cannot run without seeds") }
            if call["library_input"]==true && !matches!(method,"resonance_lucid_core"|"resonance_overlap"|"resonance_tversky"|"resonance_jaccard") {
                return missing("library_input is valid only for the four resonance methods");
            }
            let mut arguments=call["arguments"].clone();
            if let Some(pointer)=call["seed_argument_pointer"].as_str() {
                if pointer.is_empty() { return missing("seed parameter must be a member of arguments") }
                let Some(slot)=arguments.pointer_mut(pointer) else { return missing("native seed parameter not found") };
                if !slot.is_null() { return missing("native seed parameter must be null before composition") }
                *slot=json!(seeds);
            } else if require_seeds { return missing("no native seed parameter configured") }
            let Some(tool)=call["tool"].as_str() else { return missing("native tool absent") };
            match provider.read(tool,arguments) {
                Err(error)=>{tracing::debug!(method, elapsed_ms=started.elapsed().as_millis() as u64, "native hybrid constituent failed"); json!({"method":method,"status":"failed","error":error})},
                Ok(native)=>{
                    let rows=native.pointer(call["rows_pointer"].as_str().unwrap_or("")).and_then(J::as_array);
                    let ids:Vec<String>=rows.into_iter().flatten().filter_map(|r| r.pointer(call["id_pointer"].as_str().unwrap_or("")).and_then(J::as_str).filter(|id|id.starts_with("ukc:")).map(str::to_owned)).collect();
                    let continuation=call["continuation_pointer"].as_str().and_then(|p|native.pointer(p)).is_some_and(|v| !v.is_null() && v != &J::Bool(false) && v.as_str()!=Some(""));
                    let mut status=native_status(&native,rows.is_some(),continuation);
                    // Keep failed native receipts as evidence of execution, not as verified KP seeds.
                    if status=="failed" {
                        tracing::debug!(method, elapsed_ms=started.elapsed().as_millis() as u64,status,"native hybrid constituent");
                        return json!({"method":method,"status":status,"native":compact_receipt(native)});
                    }
                    if call["library_input"]==true {
                        if let Some(rows)=rows {
                            match crate::resonance_capabilities::native_rows(method,rows,call["id_pointer"].as_str().unwrap_or("")) {
                                Ok(result)=>{
                                    tracing::debug!(method, elapsed_ms=started.elapsed().as_millis() as u64, "native resonance library constituent");
                                    if result["complete"]!=true {status="partial";}
                                    let ids=result["results"].as_array().into_iter().flatten().filter_map(|r|r["id"].as_str()).collect::<Vec<_>>();
                                    return json!({"method":method,"status":status,"ids":ids,"library_result":result,"native":compact_receipt(native)});
                                },
                                Err(reason)=>{
                                    tracing::debug!(method, elapsed_ms=started.elapsed().as_millis() as u64, "native resonance library constituent failed");
                                    return json!({"method":method,"status":"partial","reason":reason,"native":compact_receipt(native)})
                                }
                            }
                        }
                        tracing::debug!(method, elapsed_ms=started.elapsed().as_millis() as u64, "native resonance library input absent");
                        return json!({"method":method,"status":"partial","reason":"native learned-use input rows absent","native":compact_receipt(native)})
                    }
                    // Property-valued graph outputs are legitimate evidence without a KP id.
                    // For ordinary KP-returning methods, missing identities are a coverage gap.
                    let graph_property=matches!(method,"graph_connected_components"|"graph_cycle"|"graph_bipartite"|"graph_minimum_spanning_forest");
                    let missing_ids=!graph_property && rows.is_some_and(|rows| rows.len()!=ids.len());
                    if missing_ids { status="partial"; }
                    tracing::debug!(method, elapsed_ms=started.elapsed().as_millis() as u64, status, "native hybrid constituent");
                    json!({"method":method,"status":status,"ids":ids,"native":compact_receipt(native),"identity_coverage":if missing_ids {"partial"} else {"not_further_assessed"}})
                }
            }
        })).collect();
        tasks.into_iter().zip(methods).map(|(t,m)|t.join().unwrap_or_else(|_|json!({"method":m,"status":"failed","error":"native worker panicked"}))).collect()
    })
}

// Native MCPs can send the same result in both encodings. Preserve every
// distinct content item and every structured value, but do not repeat an exact
// JSON mirror inside each hybrid receipt. Direct native read remains unchanged.
fn compact_receipt(mut native: J) -> J {
    if let Some(structured) = native.get("structuredContent").filter(|v| !v.is_null()).cloned() {
        if let Some(content) = native.get_mut("content").and_then(J::as_array_mut) {
            content.retain(|item| !(item["type"] == "text" &&
                item["text"].as_str().and_then(|s| serde_json::from_str::<J>(s).ok()).as_ref() == Some(&structured)));
        }
    }
    native
}

fn hybrid_ids(groups: &[J]) -> Vec<String> {
    let mut seen=HashSet::new();
    groups.iter().filter(|g|matches!(g["status"].as_str(),Some("returned"|"partial"))).flat_map(|g|g["ids"].as_array().into_iter().flatten())
        .filter_map(J::as_str).filter(|id|seen.insert((*id).to_owned())).map(str::to_owned).collect()
}

fn hybrid_3(provider: &Provider, calls: &J) -> J {
    let mut groups=hybrid_stage(provider,calls,HYBRID_3_RECALL,&[],false);
    let recalled=hybrid_ids(&groups);
    groups.extend(hybrid_stage(provider,calls,HYBRID_3_NEIGHBORHOOD,&recalled,true));
    let found=hybrid_ids(&groups);
    groups.extend(hybrid_stage(provider,calls,HYBRID_3_LEXICAL,&found,false));
    let ids=hybrid_ids(&groups);
    let incomplete=groups.iter().any(|g|g["status"]!="returned");
    let any_usable=groups.iter().any(|g|matches!(g["status"].as_str(),Some("returned"|"partial")));
    let status=if !any_usable {"failed"} else if incomplete {"partial"} else {"returned"};
    // An incomplete native page is not proof of absence: keep the native receipt and report partial coverage.
    json!({"storage":provider.session.name,"composition":"hybrid_3","status":status,
        "seed_ids":recalled,"ids":ids,"groups":groups,
        "note":"Some findings may not seem relevant now, but they could reveal something missing or prove useful or important later. Native continuations are retained; partial pages are not exhaustive."})
}

/// Refuse our own router schemas, rather than reserving arbitrary native tool
/// names. A selected provider may legitimately expose a tool called "read".
fn is_router_tool(t: &J) -> bool {
    tools().iter().any(|ours| t["name"]==ours["name"] && t["inputSchema"]["properties"]==ours["inputSchema"]["properties"])
}

pub async fn invoke(r: CallToolRequestParams) -> Result<CallToolResponse,ErrorData> {
    let name=r.name.to_string();
    let args=r.arguments.map(J::Object).unwrap_or_else(||json!({}));
    let result=tokio::task::spawn_blocking(move || -> Result<J,String>{
        // One work span for every actual MCP tool call, including validation,
        // connection failure and diagnostic control. No success inferred from return alone.
        let work=crate::instrumentation::work_events::tool_call(&name,None);
        let _entered=work.enter();
        let started=std::time::Instant::now();
        let result=(|| -> Result<J,String> {
            let declared=tools().into_iter().find(|t|t["name"].as_str()==Some(name.as_str())).ok_or("Unknown universal read tool; list the MCP tools and select an advertised operation")?;
            let schema=jsonschema::validator_for(&declared["inputSchema"]).map_err(|_|"Invalid internal tool schema; report this to the JITK maintainer")?;
            if !schema.is_valid(&args){return Err("Invalid read arguments; inspect the tool's advertised input schema and correct its required fields and types".into());}
            if crate::instrumentation::diagnostics::NAMES.contains(&name.as_str()) {
                let d=crate::instrumentation::diagnostics::control(&name,&args)?;
                return Ok(json!({"content":[{"type":"text","text":d.to_string()}],"structuredContent":d,"isError":false}));
            }
            let storage=selected(&args)?;
            let provider=Provider::connect(&storage)?;
            if name=="read_capabilities" {
                provider.discover().map(|d|json!({"content":[{"type":"text","text": d.to_string()}],"structuredContent":d,"isError":false}))
            } else if name=="hybrid_3" {
                let d=hybrid_3(&provider,&args["calls"]);
                let failed=d["status"]=="failed";
                Ok(json!({"content":[{"type":"text","text":d.to_string()}],"structuredContent":d,"isError":failed}))
            } else {
                provider.read(args["tool"].as_str().ok_or("tool is required")?,args["arguments"].clone())
            }
        })();
        tracing::debug!(operation=%name,elapsed_ms=started.elapsed().as_millis() as u64,answered=result.is_ok());
        match &result {
            Ok(native)=>{
                crate::instrumentation::work_events::finish(&work,native);
                if !crate::instrumentation::diagnostics::NAMES.contains(&name.as_str()) {
                    tracing::trace!(payload=%native,"native read response");
                }
            },
            Err(_)=>crate::instrumentation::work_events::fail(&work),
        }
        result
    }).await.map_err(|_|ErrorData::internal_error("Read worker interrupted; check operational status before repeating the call",None))?
      .map_err(|e|ErrorData::internal_error(e,None))?;
    // Preserve the native MCP result (including its result content, structuredContent
    // and isError); do not invent JITK records or attach a storage-specific receipt.
    let result: CallToolResult=serde_json::from_value(result).map_err(|_|ErrorData::internal_error("Provider returned an invalid MCP tool result; inspect its native protocol support",None))?;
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
    #[test]
    fn hybrid_receipt_removes_only_identical_json_mirror() {
        let data=json!({"rows":[{"id":"ukc:a","text":"actual evidence"}],"truncated":true,"next_offset":1});
        let result=compact_receipt(json!({"structuredContent":data,"content":[
            {"type":"text","text":data.to_string()},
            {"type":"text","text":"distinct evidence"},
            {"type":"text","text":"{\"rows\":[]}"}]}));
        assert_eq!(result["structuredContent"],data);
        assert_eq!(result["content"].as_array().unwrap().len(),2);
        assert_eq!(result["content"][0]["text"],"distinct evidence");
    }
    #[test]
    fn native_read_name_is_not_reserved() {
        assert!(is_router_tool(&tools()[1]));
        assert!(!is_router_tool(&json!({"name":"read","inputSchema":{"properties":{"id":{"type":"string"}}}})));
    }
    #[test]
    fn explicit_native_outcomes_are_not_silently_successful() {
        for outcome in ["blocked","unsupported","failed","refused"] {
            assert_eq!(native_status(&json!({"structuredContent":{"outcome":outcome}}),true,false),"failed");
        }
        assert_eq!(native_status(&json!({"structuredContent":{"outcome":"partial"}}),true,false),"partial");
        assert_eq!(native_status(&json!({"structuredContent":{"data":{"executed":false}}}),true,false),"partial");
        assert_eq!(native_status(&json!({"structuredContent":{}}),true,true),"partial");
        assert_eq!(native_status(&json!({"structuredContent":{}}),true,false),"returned");
    }
    #[test]
    fn failed_native_receipts_cannot_seed_expansion() {
        let groups=vec![json!({"status":"failed","ids":["ukc:failed"]}),json!({"status":"partial","ids":["ukc:valid"]}),json!({"status":"returned","ids":["ukc:valid","ukc:next"]})];
        assert_eq!(hybrid_ids(&groups),vec!["ukc:valid".to_owned(),"ukc:next".to_owned()]);
    }
    #[test]
    fn storage_names_are_not_a_provider_enum() {
        assert_eq!(selected(&json!({"storage":"future_provider"})).unwrap(),"future_provider");
        assert_eq!(selected(&json!({"storage":"my-files"})).unwrap(),"my-files");
        assert!(selected(&json!({"storage":1})).is_err());
    }
}
