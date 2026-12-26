//! Single-file experiment: access, native OKF emission, existing KP writer, native MCP write.
use jitk_knowledge_writer::*;
use std::{time::Instant,io};
use arrow_array::{Array, StringArray, LargeStringArray, Int64Array};
use base64::Engine;
use serde_json::{json,Value};
#[derive(Default)]
struct Capture(Vec<Source>);
impl Store for Capture {
    fn held(&mut self,_:&str,_:&str)->anyhow::Result<Option<Held>> { Ok(None) }
    fn publish(&mut self,s:&[Source])->Result<(),PublishError> { self.0.extend_from_slice(s); Ok(()) }
}
fn ipc(batch:&arrow_array::RecordBatch)->anyhow::Result<String>{
    let mut bytes=Vec::new();
    { let mut w=arrow_ipc::writer::StreamWriter::try_new(&mut bytes,&batch.schema())?; w.write(batch)?; w.finish()?; }
    Ok(base64::engine::general_purpose::STANDARD.encode(bytes))
}
fn literal(v:Value)->String { if v.is_null() {"NULL".into()} else {v.to_string()} }
/// Ladybug mapping only: retain nullable column types and the complete observation Arrow stream.
fn ladybug(s:&Source)->anyhow::Result<String>{
    let b=&s.position;
    let mut rows=Vec::new();
    for i in 0..b.num_rows(){
        let mut fields=Vec::new();
        for (f,a) in b.schema().fields().iter().zip(b.columns()){
            let (v,ty)=if let Some(a)=a.as_any().downcast_ref::<Int64Array>() {(if a.is_null(i){Value::Null}else{json!(a.value(i))},"INT64")}
            else if let Some(a)=a.as_any().downcast_ref::<StringArray>() {(if a.is_null(i){Value::Null}else{json!(a.value(i))},"STRING")}
            else if let Some(a)=a.as_any().downcast_ref::<LargeStringArray>() {(if a.is_null(i){Value::Null}else{json!(a.value(i))},"STRING")}
            else {anyhow::bail!("unsupported position column {}",f.name())};
            fields.push(format!("{}:CAST({} AS {})",f.name(),literal(v),ty));
        }
        rows.push(format!("{{{}}}",fields.join(",")));
    }
    let props=b.schema().fields().iter().map(|f|format!("{}:row.{}",f.name(),f.name())).collect::<Vec<_>>().join(",");
    Ok(format!("UNWIND [{}] AS row CREATE (n:KP {{{}}})",rows.join(","),props))
}
#[tokio::main]
async fn main()->anyhow::Result<()>{
    let path=std::env::args().nth(1).ok_or_else(||anyhow::anyhow!("source required"))?;
    jitk_universal_extractor::initialize()?;
    let t=Instant::now();
    let docs=jitk_universal_extractor::emit(&path).await?;
    anyhow::ensure!(docs.len()==1,"expected one document");
    let okf=docs[0].content.as_bytes();
    let mut store=Capture::default();
    let cfg=Config{authority:"experiment16".into(),parser:"xberg-okf".into(),retain_text:true,structure:true,workers:1,flush_bytes:1<<20};
    let receipts=ingest(&mut store,&cfg,&[Original{key:path.clone(),parse_as:"input.md".into()}],&|_|Ok::<_,io::Error>(okf.to_vec()))?;
    anyhow::ensure!(receipts.iter().all(|r|r.outcome==Outcome::Admitted),"KP construction failed");
    for s in &store.0 {
        let query=ladybug(s)?;
        let observation=ipc(&s.observation)?;
        let metadata=json!({"authority":s.authority,"key":s.key,"version":s.version,"source_id":s.source_id,"parser":s.parser,"extractor":s.extractor,"completion":s.completion.as_str(),"diagnostic":s.diagnostic,"observed_unix_ns":s.observed_unix_ns});
        let queries=vec!["CREATE NODE TABLE IF NOT EXISTS KP(id STRING, source_id STRING, parent_id STRING, ordinal INT64, kind STRING, unit STRING, start_byte INT64, end_byte INT64, name STRING, lexical STRING, PRIMARY KEY(id))".into(),"CREATE REL TABLE IF NOT EXISTS Contains(FROM KP TO KP)".into(),"CREATE NODE TABLE IF NOT EXISTS Observation(id STRING, payload STRING, metadata STRING, PRIMARY KEY(id))".into(),query,format!("MATCH (p:KP),(c:KP) WHERE c.parent_id=p.id AND c.source_id={} CREATE (p)-[:Contains]->(c)",json!(s.source_id)),format!("CREATE (:Observation {{id:{},payload:{},metadata:{}}})",json!(s.source_id),json!(observation),json!(metadata.to_string()))];
        let mut command=tokio::process::Command::new("mcp-server-ladybug");
        command.args(["--db-path","/tmp/experiment16.lbdb"]);
        jitk_universal_extractor::mcp::publish_queries(command,"query",queries).await?;
        println!("positions={} elapsed_us={}",s.position.num_rows(),t.elapsed().as_micros());
    }
    Ok(())
}
