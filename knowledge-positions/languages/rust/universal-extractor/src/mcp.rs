//! Native MCP transport. The caller supplies only the advertised tool and mapped arguments.
use rmcp::{ServiceExt, model::CallToolRequestParams, transport::TokioChildProcess};
use serde_json::{Map, Value};
use tokio::process::Command;

/// Use the official SDK for initialization, discovery and invocation, not a custom protocol.
/// Keep the destination process and arguments in ordinary MCP connection configuration.
pub async fn publish(command: Command, tool_name: &str, arguments: Map<String, Value>) -> anyhow::Result<()> {
    let client = ().serve(TokioChildProcess::new(command)?).await?;
    let tools = client.list_all_tools().await?;
    anyhow::ensure!(tools.iter().any(|t| t.name == tool_name), "Destination does not advertise {tool_name}");
    let result = client.call_tool(CallToolRequestParams::new(tool_name.to_owned()).with_arguments(arguments)).await?;
    anyhow::ensure!(result.is_error != Some(true), "MCP write failed: {:?}", result.content);
    client.cancel().await?;
    Ok(())
}

/// Multiple native operations on one standard MCP session.
pub async fn publish_queries(command: Command, tool_name: &str, queries: Vec<String>) -> anyhow::Result<()> {
    let client = ().serve(TokioChildProcess::new(command)?).await?;
    for query in queries {
        let arguments = serde_json::json!({"query":query}).as_object().unwrap().clone();
        let result = client.call_tool(CallToolRequestParams::new(tool_name.to_owned()).with_arguments(arguments)).await?;
        anyhow::ensure!(result.is_error != Some(true), "MCP write failed: {:?}", result.content);
    }
    client.cancel().await?;
    Ok(())
}
