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
    // The parser names the type; the bytes read above are reused, so the file is read once.
    // "application/octet-stream" is the parser's own request to detect from content (LICENSE, Makefile).
    let mime=xberg::core::mime::detect_mime_type(&path,false).unwrap_or_else(|_|"application/octet-stream".into());
    let input=xberg::ExtractInput::from_bytes(raw.clone(),mime,Some(path.clone()));
    let docs=jitk_universal_extractor::extract_input(input).await?;
    anyhow::ensure!(docs.len()==1,"expected one document");
    // Experiment 11 rule: a source with content but no groups must not be recorded as complete.
    anyhow::ensure!(raw.trim_ascii().is_empty()||docs[0].chunks.as_ref().is_some_and(|c|!c.is_empty()),"native chunks absent");
    let native=serde_json::to_value(&docs[0])?;
    let source=from_extracted(&std::env::var("JITK_AUTHORITY")?,&path,&raw,"xberg-1.1.0",&native)?;
    let args=ladybug::arguments(&source)?;
    let mut command=tokio::process::Command::new(std::env::var("JITK_MCP_COMMAND")?);
    command.args(serde_json::from_str::<Vec<String>>(&std::env::var("JITK_MCP_ARGS")?)?);
    jitk_universal_extractor::mcp::publish_many(command,&std::env::var("JITK_MCP_TOOL")?,args).await?;
    println!("positions={} elapsed_us={}",source.position.num_rows(),t.elapsed().as_micros());
    Ok(())
}
