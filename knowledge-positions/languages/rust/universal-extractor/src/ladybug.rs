use jitk_knowledge_writer::Source;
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

/// Experimental Ladybug destination mapping, not part of generic extraction.
pub fn arguments(s:&Source)->anyhow::Result<Vec<serde_json::Map<String,Value>>>{
        let query=ladybug(s)?;
        let observation=ipc(&s.observation)?;
        let metadata=json!({"authority":s.authority,"key":s.key,"version":s.version,"source_id":s.source_id,"parser":s.parser,"extractor":s.extractor,"completion":s.completion.as_str(),"diagnostic":s.diagnostic,"observed_unix_ns":s.observed_unix_ns});
        let queries=vec!["CREATE NODE TABLE IF NOT EXISTS KP(id STRING, source_id STRING, parent_id STRING, ordinal INT64, kind STRING, unit STRING, start_byte INT64, end_byte INT64, name STRING, lexical STRING, PRIMARY KEY(id))".into(),"CREATE REL TABLE IF NOT EXISTS Contains(FROM KP TO KP)".into(),"CREATE NODE TABLE IF NOT EXISTS Observation(id STRING, payload STRING, metadata STRING, PRIMARY KEY(id))".into(),query,format!("MATCH (p:KP),(c:KP) WHERE c.parent_id=p.id AND c.source_id={} MERGE (p)-[:Contains]->(c)",json!(s.source_id)),format!("MERGE (o:Observation {{id:{}}}) SET o.payload={},o.metadata={}",json!(s.source_id),json!(observation),json!(metadata.to_string()))];

    Ok(queries.into_iter().map(|q|serde_json::Map::from_iter([("query".into(),Value::String(q))])).collect())
}
