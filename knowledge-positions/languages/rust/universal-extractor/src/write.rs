//! Writing one location through the storage list, and what a storage's answer says about completeness.
//! The bundle program and a JITK server's scan both use this, so they cannot differ.
use anyhow::{Context, Result};
use serde_json::Value;

use crate::{access, local, storages};
use storages::Error;

/// Words of a receipt's `outcome` that say the work is not complete.
const UNFINISHED: [&str; 7] = ["accepted", "running", "partial", "failed", "blocked", "unsupported", "unknown"];

/// Why this answer of a storage does not show a complete write; None when it claims no such thing.
pub fn unfinished(result: &Value) -> Option<String> {
    if result["isError"] == true { return Some("the tool reported an error".into()) }
    result["structuredContent"]["outcome"].as_str().filter(|o| UNFINISHED.contains(o)).map(|o| format!("its receipt says {o}"))
}

/// The write of a storage whose list entry names a tool: the tool gets the location, once.
pub fn location(name: &str, write: storages::Write, address: &str) -> Result<Value, Error> {
    let refused = |why: String| Error::Refused(format!("storage {name}: {why}"));
    let tool = write.tool.ok_or_else(|| refused("write names no tool".into()))?;
    if write.records.is_some() { return Err(refused("write takes tool or records, not both".into())) }
    let arguments = storages::fill(&Value::Object(write.arguments), &mut |what| Ok(placeholder(what, address)?.map(Value::String)))
        .map_err(|e| refused(format!("{e:#}")))?;
    storages::Session::open(name)?.call(&tool, arguments)
}

/// Retires one position with the storage's own recipe. Ok only when the store's answer names the id: an
/// unknown id, or one that was not retired, is an error. Each call is sent once; repeating the whole
/// operation is safe when the recipe is (the README recipes are).
pub fn retire(name: &str, id: &str) -> Result<Value, Error> {
    let refused = |why: String| Error::Refused(format!("storage {name}: {why}"));
    let retire = storages::storage(name).map_err(|e| Error::Refused(format!("{e:#}")))?.retire
        .ok_or_else(|| refused("its list entry has no retire recipe".into()))?;
    let bind = |arguments| with_id(&Value::Object(arguments), id).map_err(|e| refused(format!("{e:#}")));
    // Both are bound before anything is sent.
    let call = bind(retire.arguments)?;
    let confirm = retire.confirm.map(|c| bind(c.arguments).map(|a| (c.tool, a))).transpose()?;
    let session = storages::Session::open(name)?;
    let mut answer = session.call(&retire.tool, call)?;
    if answer["isError"] != true {
        if let Some((tool, arguments)) = confirm {
            // The change was already sent: failing to read it back leaves its outcome unknown.
            answer = session.call(&tool, arguments).map_err(|e| Error::Unknown(format!("storage {name}: retire was sent; reading it back failed: {e}")))?;
        }
    }
    if answer["isError"] == true || !names(&answer, id) {
        // Sent: never `Refused` from here on.
        return Err(Error::Unknown(format!("storage {name}: {id} is not confirmed retired (unknown id, or the recipe did not apply); the store answered {answer}")));
    }
    Ok(answer)
}

/// The recipe's arguments for one id. `${id}` belongs inside a quoted literal of query text and takes only
/// the characters JITK ids are made of; `$id` as a whole string is a value, and any id is.
fn with_id(template: &Value, id: &str) -> Result<Value> {
    fn text(v: &mut Value, id: &str) -> Result<()> {
        match v {
            Value::String(s) if s.contains("${id}") => {
                anyhow::ensure!(id.chars().all(|c| c.is_ascii_alphanumeric() || "_-:".contains(c)),
                    "this recipe puts the id into query text, so it may hold only letters, digits and _-:");
                *s = s.replace("${id}", id);
            }
            Value::Array(a) => for v in a { text(v, id)? },
            Value::Object(o) => for v in o.values_mut() { text(v, id)? },
            _ => {}
        }
        Ok(())
    }
    anyhow::ensure!(!id.is_empty(), "the id is empty");
    // Text first: what goes into it holds no `$`, and `fill` then sees only the template's own `$id`.
    let mut filled = template.clone();
    text(&mut filled, id)?;
    storages::fill(&filled, &mut |what| Ok((what == "id").then(|| id.into())))
}

/// Whether an answer holds the id as a whole value: a string that is it, or a cell of a text table. A
/// sentence that only mentions it ("not found: X") does not count.
fn names(answer: &Value, id: &str) -> bool {
    match answer {
        Value::String(s) => s == id || s.lines().any(|l| l.contains('|') && l.split('|').any(|cell| cell.trim() == id)),
        Value::Array(a) => a.iter().any(|v| names(v, id)),
        Value::Object(o) => o.values().any(|v| names(v, id)),
        _ => false,
    }
}

/// `$location`: a web address as given, a file as its absolute path. `$name`: its last part.
/// `$text`: the original's content.
fn placeholder(what: &str, address: &str) -> Result<Option<String>> {
    let location = || -> Result<String> {
        if address.contains("://") && !address.starts_with("file://") { return Ok(address.to_owned()) }
        let path = std::path::Path::new(local(address)).canonicalize().with_context(|| address.to_owned())?;
        Ok(path.to_str().context("the path is not UTF-8")?.to_owned())
    };
    Ok(match what {
        "location" => Some(location()?),
        "name" => Some(location()?.rsplit('/').next().unwrap_or_default().to_owned()),
        "text" => Some(String::from_utf8(access(address)?.raw).with_context(|| format!("{address} is not UTF-8 text"))?),
        _ => None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn an_id_is_a_value_or_safe_text_never_code() {
        let by_value = json!({"params": {"id": "$id"}, "query": "query q($id: String) { x where id = $id }"});
        let hostile = "a' DELETE n //";
        assert_eq!(with_id(&by_value, hostile).unwrap(), json!({"params": {"id": hostile}, "query": "query q($id: String) { x where id = $id }"}));
        let by_text = json!({"query": "MATCH (n {id:'${id}'}) RETURN n.id"});
        assert_eq!(with_id(&by_text, "ukc:v1:ab12").unwrap()["query"], "MATCH (n {id:'ukc:v1:ab12'}) RETURN n.id");
        assert!(with_id(&by_text, hostile).is_err());
        assert!(with_id(&by_value, "").is_err());
        assert_eq!(with_id(&json!({"q": "${id}"}), "k1").unwrap(), json!({"q": "k1"}));
    }
    #[test]
    fn only_a_whole_value_confirms() {
        assert!(names(&json!({"structuredContent": {"rows": [{"k.id": "kp-1"}]}}), "kp-1"));
        assert!(names(&json!({"content": [{"type": "text", "text": "+------+\n| n.id |\n+------+\n| kp-1 |\n+------+"}]}), "kp-1"));
        for answer in [json!({"text": "not found: kp-1"}), json!({"text": "| kp-10 |"}), json!({"kp-1": "other"}), json!({"rows": []})] {
            assert!(!names(&answer, "kp-1"), "{answer}");
        }
    }
    #[test]
    fn only_a_stated_unfinished_outcome_or_an_error_is_unfinished() {
        for complete in [json!({}), json!({"structuredContent": {"outcome": "completed"}}), json!({"structuredContent": {"outcome": "no_op"}})] {
            assert_eq!(unfinished(&complete), None);
        }
        assert!(unfinished(&json!({"isError": false, "structuredContent": {"outcome": "partial"}})).is_some());
        assert!(unfinished(&json!({"isError": true})).is_some());
    }
}
