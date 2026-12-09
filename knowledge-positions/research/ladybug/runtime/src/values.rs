//! Native typed value crosswalk (native_values.py): preorder list of typed structs
//! decoded into JSON, and lbug values converted to JSON. Lossless; never invents fields.
use lbug::Value;
use serde_json::{json, Map, Value as J};

/// lbug result value -> JSON (lists, structs and scalars; vectors as numbers).
pub fn to_json(v: &Value) -> J {
    match v {
        Value::Null(_) => J::Null,
        Value::Bool(b) => J::Bool(*b),
        Value::Int64(i) => json!(i),
        Value::Int32(i) => json!(i),
        Value::Int16(i) => json!(i),
        Value::Int8(i) => json!(i),
        Value::UInt64(i) => json!(i),
        Value::UInt32(i) => json!(i),
        Value::UInt16(i) => json!(i),
        Value::UInt8(i) => json!(i),
        Value::Double(f) => json!(f),
        Value::Float(f) => json!(*f as f64),
        Value::String(s) => J::String(s.clone()),
        Value::Json(j) => j.clone(),
        Value::List(_, xs) | Value::Array(_, xs) => J::Array(xs.iter().map(to_json).collect()),
        Value::Struct(fs) => J::Object(fs.iter().map(|(k, x)| (k.clone(), to_json(x))).collect()),
        other => J::String(format!("{other}")),
    }
}

/// Decode a native typed value list (already JSON) into the original JSON value.
/// `source_text` resolves `source_span` rows (character offsets into recorded native text).
pub fn decode(rows: &J, source_text: Option<&str>) -> Result<J, &'static str> {
    let rows = rows.as_array().ok_or("missing native value")?;
    if rows.is_empty() { return Err("missing native value") }
    let chars: Option<Vec<char>> = source_text.map(|s| s.chars().collect());
    // Build values bottom-up: record children per parent in order, then assemble.
    let mut vals: Vec<J> = Vec::with_capacity(rows.len());
    let mut parents: Vec<i64> = Vec::with_capacity(rows.len());
    let mut fields: Vec<String> = Vec::with_capacity(rows.len());
    for (i, r) in rows.iter().enumerate() {
        let tag = r["tag"].as_str().unwrap_or("");
        let v = match tag {
            "object" => J::Object(Map::new()),
            "list" => J::Array(vec![]),
            "null" => J::Null,
            "bool" => J::Bool(r["flag"].as_bool().unwrap_or(false)),
            "int" => r["integer"].clone(),
            "bigint" => serde_json::from_str(r["text"].as_str().unwrap_or("")).map_err(|_| "invalid bigint")?,
            "real" => r["real"].clone(),
            "string" => r["text"].clone(),
            "source_span" => {
                let a = r["integer"].as_i64().ok_or("invalid source reference")? as usize;
                let n = r["real"].as_f64().ok_or("invalid source reference")? as usize;
                let c = chars.as_ref().ok_or("invalid source reference")?;
                if a + n > c.len() { return Err("invalid source reference") }
                J::String(c[a..a + n].iter().collect())
            }
            _ => return Err("invalid native value tag"),
        };
        let p = r["parent"].as_i64().unwrap_or(-2);
        if i == 0 { if p != -1 { return Err("invalid native root") } } else if !(0 <= p && (p as usize) < i) { return Err("invalid native parent") }
        vals.push(v);
        parents.push(p);
        fields.push(r["field"].as_str().unwrap_or("").to_string());
    }
    // Children always follow parents (preorder), so fold from the end into parents.
    let mut children: Vec<Vec<usize>> = vec![vec![]; vals.len()];
    for i in 1..vals.len() { children[parents[i] as usize].push(i) }
    fn build(i: usize, vals: &mut Vec<J>, children: &Vec<Vec<usize>>, fields: &Vec<String>) -> Result<J, &'static str> {
        let mut v = std::mem::take(&mut vals[i]);
        for &c in &children[i] {
            let x = build(c, vals, children, fields)?;
            match &mut v {
                J::Object(m) => { if m.contains_key(&fields[c]) { return Err("duplicate native field") } m.insert(fields[c].clone(), x); }
                J::Array(a) => a.push(x),
                _ => return Err("invalid native container"),
            }
        }
        Ok(v)
    }
    build(0, &mut vals, &children, &fields)
}
