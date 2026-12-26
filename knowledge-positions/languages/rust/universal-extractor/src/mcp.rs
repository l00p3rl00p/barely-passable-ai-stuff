//! Native MCP transport. The caller supplies only the advertised tool and mapped arguments.
use rmcp::{ServiceExt, model::CallToolRequestParams, transport::TokioChildProcess};
use serde_json::{Map, Value};
use tokio::process::Command;

/// One standard session for arbitrary destination argument maps.
pub async fn publish_many(command: Command, tool_name: &str, arguments: Vec<Map<String, Value>>) -> anyhow::Result<()> {
    let client = ().serve(TokioChildProcess::new(command)?).await?;
    let tools = client.list_all_tools().await?;
    anyhow::ensure!(tools.iter().any(|t| t.name == tool_name), "Destination does not advertise {tool_name}");
    for args in arguments {
        let result = client.call_tool(CallToolRequestParams::new(tool_name.to_owned()).with_arguments(args)).await?;
        anyhow::ensure!(result.is_error != Some(true), "MCP write failed: {:?}", result.content);
    }
    client.cancel().await?;
    Ok(())
}
pub async fn publish(command: Command, tool_name: &str, arguments: Map<String, Value>) -> anyhow::Result<()> {
    publish_many(command,tool_name,vec![arguments]).await
}
