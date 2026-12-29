//! JSON to the engine's values (parameters) and back (answers).
use lbug::{LogicalType as T, NodeVal, RelVal, Value as V};
use serde_json::{json, Map, Value};

/// One parameter. The engine wants one exact type for a whole list, so the type is worked out over
/// all of it first and every element is then built to that type: a field a row lacks becomes null.
/// Nothing is guessed from a string's shape: a date is a STRING the statement or the engine casts.
pub fn param(name: &str, value: &Value) -> Result<V, String> {
    let kind = infer(value).map_err(|e| format!("parameter ${name}: {e}"))?;
    Ok(build(value, &kind))
}

/// The narrowest type that holds this value; `Any` for what says nothing (null).
fn infer(value: &Value) -> Result<T, String> {
    Ok(match value {
        Value::Null => T::Any,
        Value::Bool(_) => T::Bool,
        Value::Number(n) if n.is_i64() => T::Int64,
        Value::Number(n) if n.is_u64() => T::UInt64,
        Value::Number(_) => T::Double,
        Value::String(_) => T::String,
        Value::Array(items) => {
            let mut child = T::Any;
            for item in items {
                child = merge(child, infer(item)?)?;
            }
            T::List { child_type: Box::new(child) }
        }
        Value::Object(map) => T::Struct { fields: map.iter().map(|(k, v)| Ok((k.clone(), infer(v)?))).collect::<Result<_, String>>()? },
    })
}

/// The type that holds both, or why there is none.
fn merge(a: T, b: T) -> Result<T, String> {
    Ok(match (a, b) {
        (a, b) if a == b => a,
        (T::Any, x) | (x, T::Any) => x,
        (T::Int64 | T::UInt64, T::Double) | (T::Double, T::Int64 | T::UInt64) => T::Double,
        // A list holding both negative numbers and numbers above the signed range.
        (T::Int64 | T::Int128, T::UInt64 | T::Int128) | (T::UInt64 | T::Int128, T::Int64 | T::Int128) => T::Int128,
        (T::List { child_type: a }, T::List { child_type: b }) => T::List { child_type: Box::new(merge(*a, *b)?) },
        // Every row's fields, in the order first seen.
        (T::Struct { mut fields }, T::Struct { fields: more }) => {
            for (name, kind) in more {
                match fields.iter_mut().find(|(n, _)| *n == name) {
                    Some((_, old)) => *old = merge(old.clone(), kind)?,
                    None => fields.push((name, kind)),
                }
            }
            T::Struct { fields }
        }
        (a, b) => return Err(format!("one list mixes {} and {}; give every element the same type", type_name(&a), type_name(&b))),
    })
}

/// `value` as `kind`, which `merge` made wide enough for it.
fn build(value: &Value, kind: &T) -> V {
    match (value, kind) {
        (Value::Null, _) => V::Null(kind.clone()),
        (Value::Bool(b), _) => V::Bool(*b),
        (Value::Number(n), T::Int64) => V::Int64(n.as_i64().unwrap_or_default()),
        (Value::Number(n), T::UInt64) => V::UInt64(n.as_u64().unwrap_or_default()),
        (Value::Number(n), T::Int128) => V::Int128(n.as_i64().map(i128::from).or(n.as_u64().map(i128::from)).unwrap_or_default()),
        (Value::Number(n), _) => V::Double(n.as_f64().unwrap_or_default()),
        (Value::String(s), _) => V::String(s.clone()),
        (Value::Array(items), T::List { child_type }) => V::List((**child_type).clone(), items.iter().map(|i| build(i, child_type)).collect()),
        (Value::Object(map), T::Struct { fields }) => {
            V::Struct(fields.iter().map(|(n, k)| (n.clone(), build(map.get(n).unwrap_or(&Value::Null), k))).collect())
        }
        _ => unreachable!("the type was worked out from this value"),
    }
}

/// The type as Cypher writes it.
pub fn type_name(kind: &T) -> String {
    let fields = |f: &[(String, T)]| f.iter().map(|(n, t)| format!("{n} {}", type_name(t))).collect::<Vec<_>>().join(", ");
    match kind {
        T::List { child_type } => format!("{}[]", type_name(child_type)),
        T::Array { child_type, num_elements } => format!("{}[{num_elements}]", type_name(child_type)),
        T::Struct { fields: f } => format!("STRUCT({})", fields(f)),
        T::Union { types } => format!("UNION({})", fields(types)),
        T::Map { key_type, value_type } => format!("MAP({}, {})", type_name(key_type), type_name(value_type)),
        T::Decimal { precision, scale } => format!("DECIMAL({precision}, {scale})"),
        T::InternalID => "INTERNAL_ID".into(),
        T::RecursiveRel => "RECURSIVE_REL".into(),
        T::TimestampTz => "TIMESTAMP_TZ".into(),
        T::TimestampNs => "TIMESTAMP_NS".into(),
        T::TimestampMs => "TIMESTAMP_MS".into(),
        T::TimestampSec => "TIMESTAMP_SEC".into(),
        other => format!("{other:?}").to_uppercase(),
    }
}

/// One value of an answer: JSON's own types where it has them, a string where a number would lose
/// digits or JSON has no such number (INT128, DECIMAL, NaN, infinity).
pub fn to_json(value: &V) -> Value {
    let list = |items: &[V]| Value::Array(items.iter().map(to_json).collect());
    match value {
        V::Null(_) => Value::Null,
        V::Bool(x) => json!(x),
        V::Int8(x) => json!(x),
        V::Int16(x) => json!(x),
        V::Int32(x) => json!(x),
        V::Int64(x) => json!(x),
        V::UInt8(x) => json!(x),
        V::UInt16(x) => json!(x),
        V::UInt32(x) => json!(x),
        V::UInt64(x) => json!(x),
        V::Int128(x) => json!(x.to_string()),
        V::Decimal(x) => json!(x.to_string()),
        V::Float(x) if x.is_finite() => serde_json::from_str(&x.to_string()).unwrap_or(Value::Null),
        V::Float(x) => json!(x.to_string()),
        V::Double(x) if x.is_finite() => json!(x),
        V::Double(x) => json!(x.to_string()),
        V::String(x) => json!(x),
        V::Json(x) => x.clone(),
        V::Blob(bytes) => json!(bytes.iter().map(|b| format!("\\x{b:02X}")).collect::<String>()),
        V::UUID(x) => json!(x.to_string()),
        V::Date(x) => json!(x.to_string()),
        V::Timestamp(t) | V::TimestampTz(t) | V::TimestampNs(t) | V::TimestampMs(t) | V::TimestampSec(t) => {
            let fraction = if t.nanosecond() == 0 { String::new() } else { format!(".{:09}", t.nanosecond()).trim_end_matches('0').to_owned() };
            let zone = if matches!(value, V::TimestampTz(_)) { "Z" } else { "" };
            json!(format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}{fraction}{zone}", t.year(), u8::from(t.month()), t.day(), t.hour(), t.minute(), t.second()))
        }
        // As interval() reads it back.
        V::Interval(d) => json!(format!("{} days {} microseconds", d.whole_days(), d.whole_microseconds() - i128::from(d.whole_days()) * 86_400_000_000)),
        V::InternalID(id) => json!(id.to_string()),
        V::List(_, items) | V::Array(_, items) => list(items),
        V::Struct(fields) => Value::Object(fields.iter().map(|(n, v)| (n.clone(), to_json(v))).collect()),
        // An object when the keys are strings, else [key, value] pairs: nothing is renamed or merged.
        V::Map(_, pairs) if pairs.iter().all(|(k, _)| matches!(k, V::String(_))) => {
            Value::Object(pairs.iter().map(|(k, v)| (k.to_string(), to_json(v))).collect())
        }
        V::Map(_, pairs) => Value::Array(pairs.iter().map(|(k, v)| json!([to_json(k), to_json(v)])).collect()),
        V::Union { value, .. } => to_json(value),
        V::Node(node) => node_json(node),
        V::Rel(rel) => rel_json(rel),
        V::RecursiveRel { nodes, rels } => {
            json!({"_nodes": nodes.iter().map(node_json).collect::<Vec<_>>(), "_rels": rels.iter().map(rel_json).collect::<Vec<_>>()})
        }
    }
}

fn properties(mut head: Map<String, Value>, properties: &[(String, V)]) -> Value {
    head.extend(properties.iter().map(|(n, v)| (n.clone(), to_json(v))));
    Value::Object(head)
}

fn node_json(node: &NodeVal) -> Value {
    let head = [("_id".to_owned(), json!(node.get_node_id().to_string())), ("_label".to_owned(), json!(node.get_label_name()))];
    properties(head.into_iter().collect(), node.get_properties())
}

fn rel_json(rel: &RelVal) -> Value {
    let head = [
        ("_src".to_owned(), json!(rel.get_src_node().to_string())),
        ("_dst".to_owned(), json!(rel.get_dst_node().to_string())),
        ("_label".to_owned(), json!(rel.get_label_name())),
    ];
    properties(head.into_iter().collect(), rel.get_properties())
}
