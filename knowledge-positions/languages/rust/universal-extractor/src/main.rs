//! Local historical fixture runner. Destination mapping is selected here, outside the library.
use jitk_knowledge_writer::from_extracted;
use std::time::Instant;
mod ladybug;
#[tokio::main]
async fn main()->anyhow::Result<()>{
    let path=std::env::args().nth(1).ok_or_else(||anyhow::anyhow!("source required"))?;
    jitk_universal_extractor::initialize()?;
    let t=Instant::now();
    let raw=std::fs::read(&path)?;
    let input=xberg::ExtractInput::from_bytes(raw.clone(),"text/markdown",Some(path.clone()));
    let docs=jitk_universal_extractor::extract_input(input).await?;
    anyhow::ensure!(docs.len()==1,"expected one document");
    let native=serde_json::to_value(&docs[0])?;
    let source=from_extracted(&std::env::var("JITK_AUTHORITY")?,&path,&raw,"xberg-1.1.0",&native)?;
    let args=ladybug::arguments(&source)?;
    let mut command=tokio::process::Command::new(std::env::var("JITK_MCP_COMMAND")?);
    command.args(serde_json::from_str::<Vec<String>>(&std::env::var("JITK_MCP_ARGS")?)?);
    jitk_universal_extractor::mcp::publish_many(command,&std::env::var("JITK_MCP_TOOL")?,args).await?;
    println!("positions={} elapsed_us={}",source.position.num_rows(),t.elapsed().as_micros());
    Ok(())
}
