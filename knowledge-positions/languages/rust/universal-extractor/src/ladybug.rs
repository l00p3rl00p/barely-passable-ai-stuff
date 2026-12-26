//! Ladybug, through its official MCP server: the mapping of a source to that server's queries.
use jitk_knowledge_writer::Source;
use jitk_universal_extractor::{mcp::publish_many, setting};
use arrow_array::{Array, StringArray, LargeStringArray, Int64Array};
use base64::Engine;
use serde_json::{json,Value};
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
    let props=b.schema().fields().iter().filter(|f|f.name()!="id").map(|f|format!("n.{}=row.{}",f.name(),f.name())).collect::<Vec<_>>().join(",");
    Ok(format!("UNWIND [{}] AS row MERGE (n:KP {{id:row.id}}) SET {}",rows.join(","),props))
}

const TABLES: [&str; 4] = [
    "CREATE NODE TABLE IF NOT EXISTS KP(id STRING, source_id STRING, parent_id STRING, ordinal INT64, kind STRING, unit STRING, start_byte INT64, end_byte INT64, name STRING, lexical STRING, PRIMARY KEY(id))",
    "CREATE REL TABLE IF NOT EXISTS Contains(FROM KP TO KP)",
    "CREATE NODE TABLE IF NOT EXISTS Observation(id STRING, payload STRING, metadata STRING, PRIMARY KEY(id))",
    "CREATE NODE TABLE IF NOT EXISTS Vector(id STRING, vector FLOAT[], PRIMARY KEY(id))",
];

/// Writes the source's current record, then removes what it replaced, as the writer's ADBC store does.
pub async fn write(s:&Source,vectors:&[Vec<f32>])->anyhow::Result<()>{
    let (id,ids)=(json!(s.source_id),s.position.column(0).as_any().downcast_ref::<StringArray>().unwrap());
    let units=s.position.column_by_name("unit").and_then(|c|c.as_any().downcast_ref::<StringArray>()).unwrap();
    let metadata=json!({"authority":s.authority,"key":s.key,"version":s.version,"source_id":s.source_id,"parser":s.parser,"extractor":s.extractor,"completion":s.completion.as_str(),"diagnostic":s.diagnostic,"observed_unix_ns":s.observed_unix_ns}).to_string();
    let mut queries:Vec<String>=TABLES.map(String::from).into();
    queries.push(ladybug(s)?);
    queries.push(format!("MATCH (p:KP),(c:KP) WHERE c.parent_id=p.id AND c.source_id={id} MERGE (p)-[:Contains]->(c)"));
    let rows:Vec<String>=vectors.iter().enumerate().filter_map(|(i,v)|{
        let at=units.iter().position(|u|u==Some(format!("group/{i}").as_str()))?;
        Some(format!("{{id:{},vector:CAST({} AS FLOAT[])}}",json!(ids.value(at)),json!(v)))
    }).collect();
    if !rows.is_empty(){queries.push(format!("UNWIND [{}] AS row MERGE (v:Vector {{id:row.id}}) SET v.vector=row.vector",rows.join(",")))}
    queries.push(format!("MERGE (o:Observation {{id:{id}}}) SET o.payload={},o.metadata={}",json!(ipc(&s.observation)?),json!(metadata)));
    // What this record replaced: other versions of the same source, and positions this version no longer has.
    let field=|name:&str,value:&str|json!(format!("{}:{}",json!(name),json!(value)));
    let old=format!("MATCH (o:Observation) WHERE o.id<>{id} AND o.metadata CONTAINS {} AND o.metadata CONTAINS {}",field("authority",&s.authority),field("key",&s.key));
    let kept=json!(ids.iter().collect::<Vec<_>>());
    for gone in [format!("{old} MATCH (n:KP) WHERE n.source_id=o.id"),format!("MATCH (n:KP) WHERE n.source_id={id} AND NOT n.id IN {kept}")]{
        queries.push(format!("{gone} MATCH (v:Vector) WHERE v.id=n.id DELETE v"));
        queries.push(format!("{gone} DETACH DELETE n"));
    }
    queries.push(format!("{old} DELETE o"));
    let mut command=tokio::process::Command::new(setting("JITK_MCP_COMMAND")?);
    command.args(serde_json::from_str::<Vec<String>>(&setting("JITK_MCP_ARGS")?)?);
    let arguments=queries.into_iter().map(|q|serde_json::Map::from_iter([("query".into(),Value::String(q))])).collect();
    publish_many(command,&setting("JITK_MCP_TOOL")?,arguments).await
}
