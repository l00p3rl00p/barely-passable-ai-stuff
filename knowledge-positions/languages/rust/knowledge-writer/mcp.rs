//! Records to a storage, through the storage's own MCP server. Every tool name, statement, row shape and limit
//! is in the storage list's entry (`write.statements`); nothing here names a store or speaks its language.
//! Arrow batches in memory become one line per record in the request; nothing is staged on disk.
use std::collections::{BTreeSet, HashMap};

use anyhow::{anyhow, Context, Result};
use arrow_array::{cast::AsArray, Array};
use base64::{engine::general_purpose::STANDARD, Engine};
use crate::{record::record, Completeness, Held, PublishError, Source, Store};
use jitk_storages::{self as storages, Session};
use serde_json::{json, Map, Value};

/// Raised when the record gains values: sources stored before it are written once more, which fills them in.
const RECORD: u64 = 4;
/// Ids are hashes, so equal ranges of them split any number of positions evenly: at most about `most` each.
fn ranges(count: usize, most: usize) -> Vec<(String, String)> {
    let n = count.div_ceil(most).clamp(1, 4096);
    let at = |i: usize| if i == n { "ukc:v1:g".to_string() } else { format!("ukc:v1:{:03x}", i * 4096 / n) };
    (0..n).map(|i| (at(i), at(i + 1))).collect()
}

pub struct Writer { session: Session,
    /// The list entry's `write.arguments` (which database, branch, ...), added to every call.
    arguments: Map<String, Value>,
    /// The list entry's `write.statements`: what to call, with what, and how to read the answer.
    statements: Value, pub calls: usize,
    /// What one MCP request may hold.
    request_bytes: usize,
    /// The store's current records of the sources in scope, read before the run.
    held: HashMap<String, Held> }

impl Writer {
    /// The storage list's entry `storage`, whose `write` names these records and says how to write them.
    pub fn open(storage: &str) -> Result<Self> {
        let session = Session::open(storage)?;
        let write = session.storage.write.as_ref().filter(|w| w.records.as_deref() == Some("KnowledgeItem"))
            .with_context(|| format!("storage {storage}: this writer needs write.records \"KnowledgeItem\""))?;
        let statements = write.statements.clone().with_context(|| format!("storage {storage}: write.statements is missing (storages.example.json)"))?;
        let (arguments, request_bytes) = (write.arguments.clone(), write.request_bytes.unwrap_or(64 * 1024));
        Ok(Writer { session, arguments, statements, calls: 0, request_bytes, held: HashMap::new() })
    }

    fn entry(&self, path: &str) -> std::result::Result<&Value, PublishError> {
        self.statements.pointer(path).ok_or_else(|| PublishError::Failed(format!("write.statements has no {path}")))
    }
    fn number(&self, path: &str) -> std::result::Result<usize, PublishError> {
        self.entry(path)?.as_u64().map(|n| n as usize).ok_or_else(|| PublishError::Failed(format!("write.statements {path} is not a number")))
    }
    /// The entry's template at `path` with the given values put in.
    fn bound(&self, path: &str, values: Value) -> std::result::Result<Value, PublishError> {
        storages::fill(self.entry(path)?, &mut |name| Ok(values.get(name).cloned())).map_err(|e| PublishError::Failed(format!("write.statements {path}: {e:#}")))
    }
    fn text(&self, path: &str, values: Value) -> std::result::Result<String, PublishError> {
        Ok(match self.bound(path, values)? { Value::String(s) => s, other => other.to_string() })
    }
    /// The `item` template once per name, joined.
    fn each<'a>(&self, path: &str, names: impl Iterator<Item = &'a String>) -> std::result::Result<String, PublishError> {
        Ok(names.map(|n| self.text(path, json!({"name": n}))).collect::<std::result::Result<Vec<_>, _>>()?.join(", "))
    }
    /// Runs the step `name` of the entry; the answer is the tool result's `structuredContent`.
    fn step(&mut self, name: &str, values: Value) -> std::result::Result<Value, PublishError> {
        let tool = self.text(&format!("/{name}/tool"), json!({}))?;
        let arguments = self.bound(&format!("/{name}/arguments"), values)?;
        self.call(&tool, arguments)
    }
    /// Runs a step that reads. No rows is an answer; an answer without the list of rows where the entry says
    /// it is, or a row without one of `columns`, is not: taken as "nothing there" it would lose data.
    fn rows(&mut self, name: &str, values: Value, columns: &[&str]) -> std::result::Result<Vec<Value>, PublishError> {
        let at = self.entry("/answer/rows")?.as_str().ok_or_else(|| PublishError::Failed("write.statements /answer/rows is not a string".into()))?.to_string();
        let answer = self.step(name, values)?;
        checked_rows(&self.statements, name, &at, &answer, columns)
    }

    /// Reads the current records of `keys`, many per call.
    pub fn read_held(&mut self, authority: &str, keys: &[String]) -> Result<()> {
        // As many keys per call as one answer can carry.
        let chunk = self.number("/limits/keys").map_err(|e| anyhow!("{e:?}"))?;
        for keys in keys.chunks(chunk.max(1)) {
            let found = self.rows("held", json!({"authority": authority, "keys": keys}), &["key", "version", "native"]).map_err(|e| anyhow!("{e:?}"))?;
            for row in &found {
                let native: Value = serde_json::from_str(row["native"].as_str().unwrap_or("{}"))?;
                let text = |v: &Value| v.as_str().map(str::to_string).with_context(|| format!("step held: {v} is not text"));
                let completion = if native["record"] == RECORD && native["completion"] == Completeness::Complete.as_str() { Completeness::Complete } else { Completeness::PartialOrFailed };
                // What an older writer did not record reads as empty, and the source is written again.
                let recorded = |name: &str| native[name].as_str().map(str::to_string).unwrap_or_default();
                let held = Held { version: text(&row["version"])?, parser: recorded("parser"), extractor: recorded("extractor"), completion };
                // Two current versions: a run stopped between its `load` and its `mutate`. Publishing again settles it.
                self.held.entry(text(&row["key"])?).and_modify(|h| h.completion = Completeness::PartialOrFailed).or_insert(held);
            }
        }
        Ok(())
    }

    /// Load the existing record batches through the configured native representation.
    /// A provider can consume JSONL or typed rows. Typed rows are grouped by field set
    /// so native parameter binding never needs to guess the type of an absent field.
    fn load(&mut self, table: &str, lines: &[String], width: usize) -> std::result::Result<(), PublishError> {
        if lines.is_empty() { return Ok(()) }
        let recipe = format!("/load/{table}");
        if self.statements.pointer(&recipe).is_some() {
            let fields = self.entry(&format!("{recipe}/assign"))?.as_object()
                .ok_or_else(|| PublishError::Failed(format!("{recipe}/assign must be an object")))?;
            let mut groups = std::collections::BTreeMap::<Vec<String>, Vec<Value>>::new();
            for line in lines {
                let row: Value = serde_json::from_str(line).map_err(|e| PublishError::Failed(e.to_string()))?;
                let keys = row["data"].as_object().ok_or_else(|| PublishError::Failed("typed row has no data object".into()))?
                    .keys().cloned().collect::<Vec<_>>();
                groups.entry(keys).or_default().push(row);
            }
            // Prepare every group and every request before sending this batch.
            let mut calls = Vec::new();
            let most = self.number("/limits/loadRows")?.max(1);
            let budget = self.number("/limits/loadBytes")?.min(self.request_bytes);
            for (keys, rows) in groups {
                let mut assignments = Vec::new();
                for key in keys {
                    let value = fields.get(&key).ok_or_else(|| PublishError::Failed(format!("{recipe}: no native assignment for {key}")))?;
                    if let Some(v) = value.as_str() {
                        if !v.is_empty() { assignments.push(v); }
                    } else { return Err(PublishError::Failed(format!("{recipe}: assignment for {key} must be a string"))) }
                }
                let assign = assignments.join(", ");
                let tool = self.text(&format!("{recipe}/tool"), json!({}))?;
                let bind = |rows: &[Value]| self.bound(&format!("{recipe}/arguments"), json!({"rows":rows,"assign":assign}));
                let mut batch = Vec::new();
                let mut bytes = 0;
                for row in rows {
                    let size = row.to_string().len() + width + 1;
                    if !batch.is_empty() && (batch.len() >= most || bytes + size + 1024 > budget) {
                        calls.push((tool.clone(), bind(&batch)?)); batch.clear(); bytes = 0;
                    }
                    batch.push(row); bytes += size;
                }
                if !batch.is_empty() { calls.push((tool.clone(), bind(&batch)?)); }
            }
            for (_, args) in &calls {
                let mut args = args.clone();
                for (k,v) in &self.arguments { args[k] = v.clone(); }
                if args.to_string().len() + 512 > self.request_bytes {
                    return Err(PublishError::Failed("typed load request exceeds configured requestBytes".into()))
                }
            }
            for (tool, args) in calls { self.call(&tool, args)?; }
            return Ok(())
        }
        let (mut data, mut rows, mut bytes, mut escaped) = (String::new(), 0, 0, 0);
        let (most_rows, most_bytes) = (self.number("/limits/loadRows")?, self.number("/limits/loadBytes")?);
        for line in lines {
            let size = json!(line).to_string().len(); // as it is escaped inside the request
            if rows > 0 && (rows == most_rows || bytes + line.len() + width > most_bytes || escaped + size + 1024 > self.request_bytes) {
                self.step("load", json!({"data": std::mem::take(&mut data)}))?;
                (rows, bytes, escaped) = (0, 0, 0);
            }
            data.push_str(line);
            data.push('\n');
            (rows, bytes, escaped) = (rows + 1, bytes + line.len() + width, escaped + size);
        }
        if !data.is_empty() { self.step("load", json!({"data": data}))?; }
        Ok(())
    }

    /// Refuses, before anything is written, a value this storage has no place for: a store's loader may drop
    /// unknown names and still report success, so a query that names them all is asked first.
    fn places(&mut self, table: &str, names: &BTreeSet<String>) -> std::result::Result<(), PublishError> {
        if names.is_empty() { return Ok(()) }
        let (step, item) = (format!("places/{table}"), format!("/places/{table}/name"));
        let all = self.each(&item, names.iter())?;
        let Err(first) = self.step(&step, json!({"names": all})) else { return Ok(()) };
        let mut missing = vec![];
        for n in names {
            let one = self.each(&item, std::iter::once(n))?;
            if self.step(&step, json!({"names": one})).is_err() { missing.push(n.as_str()) }
        }
        let table = self.text(&format!("/{step}/table"), json!({}))?;
        Err(if missing.is_empty() { first } else { PublishError::Failed(format!("nothing written: {table} has no place for {}; apply the current schema", missing.join(", "))) })
    }

    /// One tool call. Never retried: an unanswered write is `Unknown`.
    fn call(&mut self, tool: &str, mut arguments: Value) -> std::result::Result<Value, PublishError> {
        for (name, value) in &self.arguments { arguments[name] = value.clone(); }
        self.calls += 1;
        let result = self.session.call(tool, arguments).map_err(|e| match e {
            storages::Error::Refused(e) => PublishError::Failed(e),
            storages::Error::Unknown(e) => PublishError::Unknown(e),
        })?;
        if result["isError"] != json!(true) { return Ok(result["structuredContent"].clone()) }
        let error = format!("{tool}: {result}");
        // Whether a refused call changed nothing is read where the entry says the store states it.
        let none = self.statements.pointer("/answer/unchanged").is_some_and(|u| u["pointer"].as_str().and_then(|p| result.pointer(p)) == Some(&u["value"]));
        Err(if none { PublishError::Failed(error) } else { PublishError::Unknown(error) })
    }
}

/// What `held` needs to know about a source's extraction; the same on all its positions.
fn native(s: &Source, pieces: usize) -> String {
    json!({"values_pieces": pieces, "values_first_seq": 0, "record": RECORD, "parser": s.parser, "extractor": s.extractor, "completion": s.completion.as_str(), "diagnostic": s.diagnostic}).to_string()
}

/// Every parser output of a source, whole: JSON and text as delivered, Arrow syntax trees as base64.
fn values(s: &Source) -> Result<String> {
    let column = |name: &str| s.observation.column_by_name(name).with_context(|| format!("column {name}"));
    let (kinds, encodings, payloads) = (column("kind")?.as_string::<i32>(), column("encoding")?.as_string::<i32>(), column("payload")?.as_binary::<i64>());
    let outputs = (0..s.observation.num_rows()).map(|i| {
        let payload = match (payloads.is_valid(i), encodings.value(i)) {
            (false, _) => Value::Null,
            (true, "arrow-ipc") => json!(STANDARD.encode(payloads.value(i))),
            (true, _) => json!(std::str::from_utf8(payloads.value(i))?),
        };
        let ordinal = column("ordinal")?.as_primitive::<arrow_array::types::Int64Type>().value(i);
        Ok(json!({"seq": i, "ordinal": ordinal, "kind": kinds.value(i), "encoding": encodings.value(i), "payload": payload}))
    }).collect::<Result<Vec<_>>>()?;
    Ok(Value::Array(outputs).to_string())
}

/// `text` (compact JSON) cut into pieces of at most `most` bytes as an answer escapes them; joined in order
/// they are `text` again. A store may answer with less than it can hold.
fn pieces(text: &str, most: usize) -> Vec<&str> {
    let (mut pieces, mut from, mut size) = (vec![], 0, 0);
    for (at, c) in text.char_indices() {
        let width = if matches!(c, '"' | '\\') { 4 } else { c.len_utf8() };
        if size + width > most && at > from { pieces.push(&text[from..at]); (from, size) = (at, 0); }
        size += width;
    }
    pieces.push(&text[from..]);
    pieces
}

impl Store for Writer {
    fn held(&mut self, _authority: &str, key: &str) -> Result<Option<Held>> { Ok(self.held.get(key).cloned()) }

    /// A source becomes current last: until then its own position is a `draft`, which `held` does not
    /// see, so an interrupted run is simply done again.
    fn publish(&mut self, sources: &[Source]) -> std::result::Result<(), PublishError> {
        let failed = |e: anyhow::Error| PublishError::Failed(format!("{e:#}"));
        let (piece, vector_bytes) = (self.number("/limits/pieceBytes")?, self.number("/limits/vectorBytes")?);
        // One record per source, as emitted. Built before anything is sent.
        let mut records = sources.iter().map(record).collect::<Result<Vec<_>>>().map_err(failed)?;
        let (mut nodes, mut edges, mut rest, mut current, mut settle) = (vec![], vec![], vec![], vec![], vec![]);
        let (mut names, mut edge_names, mut rest_names) = (BTreeSet::from(["native_json".to_string(), "values_json".to_string()]), BTreeSet::new(), BTreeSet::new());
        for record in &mut records {
            // A passage too long for one answer is left out of its position; the source position still holds it.
            for p in &mut record.positions { if p.fields.get("values_json").and_then(Value::as_str).is_some_and(|v| pieces(v, piece).len() > 1) { p.fields.remove("values_json"); } }
        }
        for (s, record) in sources.iter().zip(&records) {
            if self.held.contains_key(&s.key) {
                let found = self.rows("count", json!({"authority": s.authority, "key": s.key}), &["version", "n"])?;
                let (mut same, mut other) = (0, 0);
                for r in &found {
                    let n = r["n"].as_u64().ok_or_else(|| PublishError::Unknown(format!("step count: {} is not a number", r["n"])))? as usize;
                    if r["version"] == s.version { same += n } else { other += n }
                }
                settle.push((s, same.max(other)));
            }
            // All native observation pieces use the configured native-output rows. Fixed ids: a repeat replaces.
            let all = values(s).map_err(failed)?;
            let cut = pieces(&all, piece);
            let native = native(s, cut.len());
            for p in &record.positions {
                names.extend(p.fields.keys().cloned());
                if p.is_source {
                    for (seq, text) in cut.iter().enumerate() {
                        let data = json!({"source": p.id, "authority": s.authority, "address": s.key, "version": s.version, "seq": seq, "kind": "values_json", "payload": text});
                        rest_names.extend(data.as_object().into_iter().flatten().map(|(k, _)| k.clone()));
                        rest.push(self.bound("/rows/piece", json!({"id": format!("{}:values:{seq}", p.id), "data": data}))?.to_string());
                    }
                }
                let mut node = self.bound("/rows/position", json!({"data": p.fields}))?;
                if p.is_source {
                    node["data"]["status"] = json!("draft");
                    nodes.push(node.to_string());
                    node["data"]["status"] = json!("stable");
                    node["data"]["native_json"] = json!(native);
                    // Keep the source KP passage; native parser output is retrieved separately.
                    current.push(node.to_string());
                } else { nodes.push(node.to_string()) }
            }
            for e in &record.edges {
                edge_names.extend(e.data.as_object().into_iter().flatten().map(|(k, _)| k.clone()));
                edges.push(self.bound("/rows/edge", json!({"from": e.from, "to": e.to, "data": e.data}))?.to_string());
            }
        }
        // Refuse before the first write, so a source that cannot be finished leaves nothing behind.
        let largest = nodes.iter().chain(&edges).chain(&rest).chain(&current).map(|l| json!(l).to_string().len()).max().unwrap_or(0);
        if largest + 1024 > self.request_bytes {
            return Err(PublishError::Failed(format!("nothing written: a record takes {largest} bytes, and one MCP request holds {}", self.request_bytes)))
        }
        self.places("positions", &names)?;
        self.places("edges", &edge_names)?;
        self.places("pieces", &rest_names)?;
        self.load("positions", &nodes, vector_bytes)?;
        self.load("edges", &edges, 0)?;
        self.load("pieces", &rest, 0)?;
        self.load("positions", &current, vector_bytes)?;
        for (s, count) in settle {
            for (from, to) in ranges(count, 2_000) {
                self.step("settle", json!({"authority": s.authority, "key": s.key, "version": s.version, "from": from, "to": to}))?;
            }
        }
        Ok(())
    }
}

/// Reject partial native results before interpreting missing records as absent. A storage that
/// declares its completeness marker must return it; native `truncated` is also recognized by default.
fn checked_rows(statements: &Value, name: &str, at: &str, answer: &Value, columns: &[&str]) -> std::result::Result<Vec<Value>, PublishError> {
    let incomplete = |path: &str| PublishError::Unknown(format!("step {name}: incomplete or invalid native answer at {path}"));
    let configured = statements.pointer("/answer/truncated");
    let path = match configured {
        Some(value) => value.as_str().ok_or_else(|| PublishError::Failed("write.statements /answer/truncated is not a string".into()))?,
        None => "/truncated",
    };
    match answer.pointer(path) {
        Some(Value::Bool(false)) => (),
        None if configured.is_none() => (),
        _ => return Err(incomplete(path)),
    }
    let rows = answer.pointer(at).and_then(Value::as_array)
        .ok_or_else(|| PublishError::Unknown(format!("step {name}: the answer has no list of rows at {at}")))?;
    for column in columns {
        if rows.iter().any(|r| r.get(column).is_none()) { return Err(PublishError::Unknown(format!("step {name}: a row of the answer has no column {column}"))) }
    }
    Ok(rows.clone())
}

#[cfg(test)]
mod response_tests {
    use super::*;

    #[test]
    fn rejects_truncated_native_rows() {
        let statements = json!({});
        let mut answer = json!({"rows": [{"id": "a"}], "returned": 1, "row_count": 2, "offset": 0, "truncated": true, "next_offset": 1});
        assert!(matches!(checked_rows(&statements, "count", "/rows", &answer, &["id"]), Err(PublishError::Unknown(_))));
        answer["truncated"] = json!(false);
        answer["row_count"] = json!(1);
        assert_eq!(checked_rows(&statements, "count", "/rows", &answer, &["id"]).unwrap(), vec![json!({"id": "a"})]);
        answer["truncated"] = json!("false");
        assert!(matches!(checked_rows(&statements, "count", "/rows", &answer, &["id"]), Err(PublishError::Unknown(_))));
    }

    #[test]
    fn configured_completeness_marker_is_required() {
        let statements = json!({"answer": {"truncated": "/coverage/partial"}});
        let mut answer = json!({"rows": []});
        assert!(matches!(checked_rows(&statements, "held", "/rows", &answer, &["key"]), Err(PublishError::Unknown(_))));
        answer["coverage"] = json!({"partial": false});
        assert!(checked_rows(&statements, "held", "/rows", &answer, &["key"]).unwrap().is_empty());
        assert!(checked_rows(&json!({}), "held", "/rows", &json!({"rows": []}), &["key"]).unwrap().is_empty());
    }
}
