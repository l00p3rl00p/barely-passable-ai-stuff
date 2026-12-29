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

pub const NAMES: &[&str] = &["read_capabilities", "read"];

pub fn tools() -> Vec<J> {
    let storage = json!({"type":"string","minLength":1,"description":"Configured MCP provider name. Omit to use the same JITK_STORAGE setting as Write."});
    vec![
        json!({"name":"read_capabilities","description":"Discover the selected storage MCP's actual retrieval tools and their input schemas. No storage access by JITK.",
            "inputSchema":{"type":"object","properties":{"storage":storage.clone()},"additionalProperties":false},
            "annotations":{"readOnlyHint":true,"destructiveHint":false}}),
        json!({"name":"read","description":"Invoke one exact read tool on the selected storage MCP. Discover the tool and its input schema with read_capabilities, then pass its arguments unchanged. No algorithm or storage substitution. When the tool searches: always ask for at least the top five and expect the answer within the top five, not necessarily first; if it is not there, that is a miss: requery. Do not reorder results toward an answer you presume.",
            "inputSchema":{"type":"object","properties":{"storage":storage.clone(),"tool":{"type":"string","minLength":1},"arguments":{"type":"object"}},
                "required":["tool","arguments"],"additionalProperties":false},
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

pub async fn invoke(r: CallToolRequestParams) -> Result<CallToolResponse,ErrorData> {
    let name=r.name.to_string();
    let args=r.arguments.map(J::Object).unwrap_or_else(||json!({}));
    let result=tokio::task::spawn_blocking(move || -> Result<J,String>{
        let declared=tools().into_iter().find(|t|t["name"].as_str()==Some(name.as_str())).ok_or("Unknown universal read tool")?;
        let schema=jsonschema::validator_for(&declared["inputSchema"]).map_err(|e|e.to_string())?;
        if !schema.is_valid(&args){return Err("Invalid read arguments; inspect the MCP tool schema".into());}
        let storage=selected(&args)?;
        let started=std::time::Instant::now();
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
