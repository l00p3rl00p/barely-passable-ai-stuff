use okf_core::{Document, Frontmatter, Mapping, Value};
use serde_json::Value as J;
fn map(v: &J) -> anyhow::Result<Value> {
    Ok(match v {
        J::Null => Value::Null,
        J::Bool(b) => Value::Bool(*b),
        J::Number(n) => if let Some(i)=n.as_i64(){Value::Int(i)}else if n.is_u64(){anyhow::bail!("integer outside OKF library range")}else{Value::Float(n.as_f64().unwrap())},
        J::String(s) => Value::String(s.clone()),
        J::Array(a) => Value::Sequence(a.iter().map(map).collect::<anyhow::Result<_>>()?),
        J::Object(o) => {let mut m=Mapping::new();for(k,v)in o{m.insert(k.clone(),map(v)?);}Value::Mapping(m)}
    })
}
fn main() -> anyhow::Result<()> {
    let args:Vec<_>=std::env::args().collect();
    let raw=std::fs::read_to_string(&args[1])?;
    let json:J=serde_json::from_str(&raw)?;
    let native=map(&json)?;
    let mut fm=Frontmatter::parse("type: Document\n")?;
    fm.set("x-docling",native.clone());
    let doc=Document::new(fm,"");
    doc.validate()?;
    let encoded=doc.serialize();
    std::fs::write(&args[2],&encoded)?;
    let back=Document::parse(&encoded)?;
    back.validate()?;
    anyhow::ensure!(back.frontmatter.get("x-docling")==Some(&native),"native values changed in OKF roundtrip");
    println!("{}: PASS; {} JSON bytes -> {} OKF bytes; all native values equal",args[1],raw.len(),encoded.len());
    Ok(())
}
