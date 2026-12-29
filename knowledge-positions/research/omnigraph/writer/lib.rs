//! OmniGraph as a destination of the knowledge writer, through OmniGraph's own MCP server.
//!
//! Three native tools: `query` finds what is stored, `load` writes, `mutate` retires older versions.
//! Arrow batches in memory become NDJSON in the request; nothing is staged on disk.
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use anyhow::{anyhow, ensure, Context, Result};
use arrow_array::{cast::AsArray, Array};
use base64::{engine::general_purpose::STANDARD, Engine};
use jitk_knowledge_writer::{record::{record, Position}, Completeness, Held, PublishError, Source, Store};
use jitk_storages::Session;
use serde_json::{json, Map, Value};

/// OmniGraph's keyed load takes 8,192 rows and 32 MiB of Arrow per type and commit. Every KnowledgeItem
/// counts the full width of its three vector columns, 1,536 floats, also when they are null.
const LOAD_ROWS: usize = 8_000;
const LOAD_BYTES: usize = 30 << 20;
const VECTOR_BYTES: usize = 1_536 * 4;
/// What one piece of a long parser output may take, escaped as an MCP answer carries it. An answer is at
/// most 96 KiB and holds its data twice, so a larger value could be stored but never read back.
const PIECE_BYTES: usize = 40_000;
/// Raised when the record gains values: sources stored before it are written once more, which fills them in.
const RECORD: u64 = 2;
/// What a stored position keeps through a rewrite: its identity, lifecycle and enrichment.
const KEPT: [&str; 11] = ["id", "ukc_schema", "type", "generated_by", "generated_at", "sources_json", "status", "enrichment_touches", "enrichment_touch_limit", "enrichment_frozen", "x_ukc_record_json"];

const CURRENT: &str = r#"query current($authority: String, $keys: [String]) {
  match { $k: KnowledgeItem { owner_namespace: $authority, kind: "source", status: "stable" } $k.source_id in $keys }
  return { $k.source_id as key, $k.source_version_sha256 as version, $k.native_json as native } }"#;
const COUNT: &str = r#"query stored($authority: String, $key: String) {
  match { $k: KnowledgeItem { owner_namespace: $authority, source_id: $key } }
  return { $k.source_version_sha256 as version, count($k) as n } }"#;
const EXISTING: &str = r#"query existing($authority: String, $key: String, $version: String, $from: String, $to: String) {
  match { $k: KnowledgeItem { owner_namespace: $authority, source_id: $key, source_version_sha256: $version } $k.id >= $from $k.id < $to }
  return { $k.id as id } }"#;
/// Older versions retire; positions already stored for this version are current again. Neither touches
/// their enrichment.
const CURRENT_VERSION: &str = r#"query current_version($authority: String, $key: String, $version: String, $from: String, $to: String) {
  update KnowledgeItem set { status: "deprecated" }
  where owner_namespace = $authority and source_id = $key and source_version_sha256 != $version and status = "stable" and id >= $from and id < $to
  update KnowledgeItem set { status: "stable" }
  where owner_namespace = $authority and source_id = $key and source_version_sha256 = $version and status = "deprecated" and id >= $from and id < $to }"#;
const FINISH: &str = r#"query finish($id: String, $native: String, $values: String) {
  update KnowledgeItem set { status: "stable", native_json: $native, values_json: $values } where id = $id }"#;

/// Ids are hashes, so equal ranges of them split any number of positions evenly: at most about `most` each.
fn ranges(count: usize, most: usize) -> Vec<(String, String)> {
    let n = count.div_ceil(most).clamp(1, 4096);
    let at = |i: usize| if i == n { "ukc:v1:g".to_string() } else { format!("ukc:v1:{:03x}", i * 4096 / n) };
    (0..n).map(|i| (at(i), at(i + 1))).collect()
}

pub struct OmniGraph { session: Session,
    /// The list entry's `write.arguments` (graph, branch), added to every call.
    arguments: serde_json::Map<String, Value>, pub calls: usize,
    /// What one MCP request may hold: 64 KiB in a stock server.
    request_bytes: usize,
    /// The graph's current records of the sources in scope, read before the run.
    held: HashMap<String, Held> }

impl OmniGraph {
    /// The storage list's entry `storage`, whose `write` names these records.
    pub fn open(storage: &str) -> Result<Self> {
        let session = Session::open(storage)?;
        let write = session.storage.write.as_ref().filter(|w| w.tool.is_none() && w.records.as_deref() == Some("KnowledgeItem"));
        ensure!(write.is_some(), "storage {storage}: this writer needs write.records \"KnowledgeItem\" and no write.tool");
        let (arguments, request_bytes) = write.map(|w| (w.arguments.clone(), w.request_bytes.unwrap_or(64 * 1024))).unwrap_or_default();
        Ok(OmniGraph { session, arguments, calls: 0, request_bytes, held: HashMap::new() })
    }

    /// Reads the current records of `keys`, many per call.
    pub fn read_held(&mut self, authority: &str, keys: &[String]) -> Result<()> {
        // OmniGraph refuses an answer over 96 KiB; a row is about 0.7 KiB.
        for keys in keys.chunks(50) {
            let found = self.call("query", json!({"query": CURRENT, "params": {"authority": authority, "keys": keys}})).map_err(|e| anyhow!("{e:?}"))?;
            for row in found["rows"].as_array().context("rows")? {
                let native: Value = serde_json::from_str(row["native"].as_str().unwrap_or("{}"))?;
                let text = |v: &Value| v.as_str().unwrap_or_default().to_string();
                let completion = if native["record"] == RECORD && native["completion"] == Completeness::Complete.as_str() { Completeness::Complete } else { Completeness::PartialOrFailed };
                let held = Held { version: text(&row["version"]), parser: text(&native["parser"]), extractor: text(&native["extractor"]), completion };
                // Two current versions: a run stopped between its `load` and its `mutate`. Publishing again settles it.
                self.held.entry(text(&row["key"])).and_modify(|h| h.completion = Completeness::PartialOrFailed).or_insert(held);
            }
        }
        Ok(())
    }

    /// Loads `lines` in as few calls as the request and the commit limits allow.
    fn load(&mut self, lines: &[String], width: usize) -> std::result::Result<(), PublishError> {
        let (mut data, mut rows, mut bytes, mut escaped) = (String::new(), 0, 0, 0);
        for line in lines {
            let size = json!(line).to_string().len(); // as it is escaped inside the request
            if rows == LOAD_ROWS || bytes + line.len() + width > LOAD_BYTES || escaped + size + 1024 > self.request_bytes {
                self.call("load", json!({"mode": "merge", "data": std::mem::take(&mut data)}))?;
                (rows, bytes, escaped) = (0, 0, 0);
            }
            data.push_str(line);
            data.push('\n');
            (rows, bytes, escaped) = (rows + 1, bytes + line.len() + width, escaped + size);
        }
        if !data.is_empty() { self.call("load", json!({"mode": "merge", "data": data}))?; }
        Ok(())
    }

    /// Gives stored positions the record's values, many positions per commit. No duplicate: each is found
    /// by its id. The common record is replaced only while nothing has enriched it, and a vector is written
    /// only together with it: that record is where its space is named. `verify` reports what was left out.
    fn fill(&mut self, fill: &[(&str, Map<String, Value>)]) -> std::result::Result<(), PublishError> {
        let (mut declared, mut updates, mut params, mut size) = (vec![], String::new(), Map::new(), 1024);
        for (id, fields) in fill {
            let spaced = |k: &str| k == "x_ukc_record_json" || k.starts_with("vector_");
            let groups = [
                (fields.iter().filter(|(k, _)| !KEPT.contains(&k.as_str()) && !spaced(k)).collect::<Vec<_>>(), ""),
                (fields.iter().filter(|(k, _)| spaced(k)).collect(), " and enrichment_touches = 0")];
            for (group, only) in groups.into_iter().filter(|g| !g.0.is_empty()) {
                let bytes = group.iter().map(|(k, v)| 2 * k.len() + json!(v.to_string()).to_string().len() + 64).sum::<usize>() + 128;
                if !declared.is_empty() && size + bytes > self.request_bytes {
                    let query = format!("query fill({}) {{\n{}}}", std::mem::take(&mut declared).join(", "), std::mem::take(&mut updates));
                    self.call("mutate", json!({"query": query, "params": std::mem::take(&mut params)}))?;
                    size = 1024;
                }
                size += bytes;
                let mut set = vec![];
                for (name, value) in group {
                    let p = format!("v{}", declared.len());
                    declared.push(format!("${p}: {}", match value {
                        Value::Bool(_) => "Bool".to_string(),
                        Value::Number(_) => "I64".to_string(),
                        Value::Array(a) => format!("Vector({})", a.len()),
                        _ => "String".to_string(),
                    }));
                    set.push(format!("{name}: ${p}"));
                    params.insert(p, value.clone());
                }
                updates += &format!("  update KnowledgeItem set {{ {} }} where id = {}{only}\n", set.join(", "), json!(id));
            }
        }
        if !declared.is_empty() {
            self.call("mutate", json!({"query": format!("query fill({}) {{\n{updates}}}", declared.join(", ")), "params": params}))?;
        }
        Ok(())
    }

    /// Refuses, before anything is written, a value this storage has no place for. OmniGraph's `load` drops
    /// unknown names and still reports success; a query that names one is refused.
    fn places(&mut self, table: &str, pattern: &str, variable: &str, names: &BTreeSet<String>) -> std::result::Result<(), PublishError> {
        if names.is_empty() { return Ok(()) }
        let query = |names: &[&String]| format!("query places() {{ match {{ {pattern} }} return {{ {} }} limit 1 }}",
            names.iter().map(|n| format!("{variable}.{n}")).collect::<Vec<_>>().join(", "));
        let Err(first) = self.call("query", json!({"query": query(&names.iter().collect::<Vec<_>>())})) else { return Ok(()) };
        let missing: Vec<&str> = names.iter().filter(|n| self.call("query", json!({"query": query(&[*n])})).is_err()).map(String::as_str).collect();
        Err(if missing.is_empty() { first } else { PublishError::Failed(format!("nothing written: {table} has no place for {}; apply the current schema", missing.join(", "))) })
    }

    /// Reads back what is stored for one source version and compares it, value by value, with what was
    /// emitted: the success of a `load` proves nothing.
    fn verify(&mut self, s: &Source, emitted: &BTreeMap<String, u64>, edges: usize) -> std::result::Result<(), PublishError> {
        let of = "match { $k: KnowledgeItem { owner_namespace: $authority, source_id: $key, source_version_sha256: $version }";
        let head = "($authority: String, $key: String, $version: String)";
        let params = json!({"authority": s.authority, "key": s.key, "version": s.version});
        let columns = emitted.keys().map(|n| format!("count($k.{n}) as {n}")).collect::<Vec<_>>().join(", ");
        let found = self.call("query", json!({"query": format!("query stored{head} {{ {of} }} return {{ {columns} }} }}"), "params": params}))?;
        let linked = self.call("query", json!({"query": format!("query linked{head} {{ {of} $k relationship $b }} return {{ count($b) as relationships }} }}"), "params": params}))?;
        let stored = |name: &str| found["rows"][0][name].as_u64().or_else(|| linked["rows"][0][name].as_u64()).unwrap_or(0);
        let short: Vec<String> = emitted.iter().map(|(n, want)| (n.as_str(), *want)).chain([("relationships", edges as u64)])
            .filter(|(name, want)| stored(name) < *want).map(|(name, want)| format!("{name}: {} of {want}", stored(name))).collect();
        if short.is_empty() { return Ok(()) }
        Err(PublishError::Unknown(format!("{}: written, but the store holds less than was emitted: {}", s.key, short.join(", "))))
    }

    /// One tool call. Never retried: an unanswered write is `Unknown`.
    fn call(&mut self, tool: &str, mut arguments: Value) -> std::result::Result<Value, PublishError> {
        for (name, value) in &self.arguments { arguments[name] = value.clone(); }
        self.calls += 1;
        let result = self.session.call(tool, arguments).map_err(|e| match e {
            jitk_storages::Error::Refused(e) => PublishError::Failed(e),
            jitk_storages::Error::Unknown(e) => PublishError::Unknown(e),
        })?;
        if result["isError"] != json!(true) { return Ok(result["structuredContent"].clone()) }
        let error = format!("{tool}: {result}");
        // OmniGraph states whether a refused call changed anything.
        let none = result["structuredContent"]["error"]["disposition"]["effects"] == "none";
        Err(if none { PublishError::Failed(error) } else { PublishError::Unknown(error) })
    }
}

/// What `held` needs to know about a source's extraction; the same on all its positions.
fn native(s: &Source, pieces: usize) -> String {
    json!({"values_pieces": pieces, "record": RECORD, "parser": s.parser, "extractor": s.extractor, "completion": s.completion.as_str(), "diagnostic": s.diagnostic}).to_string()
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

/// `text` (compact JSON) cut into pieces of at most `PIECE_BYTES`; joined in order they are `text` again.
fn pieces(text: &str) -> Vec<&str> {
    let (mut pieces, mut from, mut size) = (vec![], 0, 0);
    for (at, c) in text.char_indices() {
        let width = if matches!(c, '"' | '\\') { 4 } else { c.len_utf8() };
        if size + width > PIECE_BYTES { pieces.push(&text[from..at]); (from, size) = (at, 0); }
        size += width;
    }
    pieces.push(&text[from..]);
    pieces
}

impl Store for OmniGraph {
    fn held(&mut self, _authority: &str, key: &str) -> Result<Option<Held>> { Ok(self.held.get(key).cloned()) }

    /// A source becomes current last: until then its own position is a `draft`, which `held` does not
    /// see, so an interrupted run is simply done again. `merge` makes a repeat harmless.
    fn publish(&mut self, sources: &[Source]) -> std::result::Result<(), PublishError> {
        let failed = |e: anyhow::Error| PublishError::Failed(format!("{e:#}"));
        // One record per source, as emitted. Built before anything is sent.
        let mut records = sources.iter().map(record).collect::<Result<Vec<_>>>().map_err(failed)?;
        let (mut nodes, mut edges, mut rest, mut current, mut finish, mut settle, mut fill) = (vec![], vec![], vec![], vec![], vec![], vec![], vec![]);
        let (mut names, mut edge_names, mut rest_names, mut emitted) = (BTreeSet::from(["native_json".to_string(), "values_json".to_string()]), BTreeSet::new(), BTreeSet::new(), vec![]);
        for record in &mut records {
            // A passage too long for one answer is left out of its position; the source position still holds it.
            for p in &mut record.positions { if p.fields.get("values_json").and_then(Value::as_str).is_some_and(|v| pieces(v).len() > 1) { p.fields.remove("values_json"); } }
        }
        for (s, record) in sources.iter().zip(&records) {
            // A load replaces the whole row, so a position the graph already has is updated instead: its
            // enrichment belongs to the enricher. A new source has none.
            let mut stored = HashSet::new();
            if self.held.contains_key(&s.key) {
                let found = self.call("query", json!({"query": COUNT, "params": {"authority": s.authority, "key": s.key}}))?;
                let count = |same: bool| found["rows"].as_array().into_iter().flatten().filter(|r| (r["version"] == s.version) == same).filter_map(|r| r["n"].as_u64()).sum::<u64>() as usize;
                if count(true) > 0 {
                    for (from, to) in ranges(count(true), 250) {
                        let found = self.call("query", json!({"query": EXISTING, "params": {"authority": s.authority, "key": s.key, "version": s.version, "from": from, "to": to}}))?;
                        stored.extend(found["rows"].as_array().into_iter().flatten().filter_map(|r| r["id"].as_str().map(str::to_string)));
                    }
                }
                settle.push((s, count(true).max(count(false))));
            }
            // The first piece is in the source position, the rest in `NativeOutput`. Fixed ids: a repeat replaces.
            let all = values(s).map_err(failed)?;
            let cut = pieces(&all);
            let (native, first) = (native(s, cut.len()), cut[0].to_string());
            let mut count = BTreeMap::new();
            for p in &record.positions {
                names.extend(p.fields.keys().cloned());
                // The source position gets its parser output and state last, after the read-back.
                let late = |k: &str| p.is_source && (k == "native_json" || k == "values_json");
                for k in p.fields.keys().filter(|k| !late(k)) { *count.entry(k.clone()).or_insert(0u64) += 1 }
                if p.is_source { rest_of_source(s, p, &cut, &mut rest, &mut rest_names) }
                if stored.contains(&p.id) {
                    if p.is_source { finish.push((p.id.clone(), native.clone(), first.clone())) }
                    fill.push((p.id.as_str(), p.fields.iter().filter(|(k, _)| !late(k)).map(|(k, v)| (k.clone(), v.clone())).collect::<Map<_, _>>()));
                    continue
                }
                let mut node = json!({"type": "KnowledgeItem", "data": p.fields});
                if p.is_source {
                    node["data"]["status"] = json!("draft");
                    nodes.push(node.to_string());
                    node["data"]["status"] = json!("stable");
                    node["data"]["native_json"] = json!(native);
                    node["data"]["values_json"] = json!(first);
                    current.push(node.to_string());
                } else { nodes.push(node.to_string()) }
            }
            for e in &record.edges {
                edge_names.extend(e.data.as_object().into_iter().flatten().map(|(k, _)| k.clone()));
                edges.push(json!({"edge": "Relationship", "from": e.from, "to": e.to, "data": e.data}).to_string());
            }
            emitted.push((s, count, record.edges.len()));
        }
        // Refuse before the first write, so a source that cannot be finished leaves nothing behind.
        let largest = nodes.iter().chain(&edges).chain(&rest).chain(&current).map(|l| json!(l).to_string().len())
            .chain(finish.iter().map(|(_, native, values)| json!([native, values]).to_string().len())).max().unwrap_or(0);
        if largest + 1024 > self.request_bytes {
            return Err(PublishError::Failed(format!("nothing written: a record takes {largest} bytes, and one MCP request holds {}", self.request_bytes)))
        }
        self.places("KnowledgeItem", "$k: KnowledgeItem { id: \"\" }", "$k", &names)?;
        self.places("Relationship", "$a: KnowledgeItem { id: \"\" } $a $e:relationship $b", "$e", &edge_names)?;
        self.places("NativeOutput", "$n: NativeOutput { source: \"\" }", "$n", &rest_names)?;
        self.load(&nodes, VECTOR_BYTES)?;
        self.load(&edges, 0)?;
        self.fill(&fill)?;
        self.load(&rest, 0)?;
        for (s, count, edges) in &emitted { self.verify(s, count, *edges)?; }
        self.load(&current, VECTOR_BYTES)?;
        for (id, native, values) in finish {
            self.call("mutate", json!({"query": FINISH, "params": {"id": id, "native": native, "values": values}}))?;
        }
        for (s, count) in settle {
            for (from, to) in ranges(count, 2_000) {
                self.call("mutate", json!({"query": CURRENT_VERSION, "params": {"authority": s.authority, "key": s.key, "version": s.version, "from": from, "to": to}}))?;
            }
        }
        Ok(())
    }
}

/// The pieces of the source's parser output after the first one.
fn rest_of_source(s: &Source, p: &Position, cut: &[&str], rest: &mut Vec<String>, names: &mut BTreeSet<String>) {
    for (seq, piece) in cut.iter().enumerate().skip(1) {
        let data = json!({"source": p.id, "authority": s.authority, "address": s.key, "version": s.version, "seq": seq, "kind": "values_json", "payload": piece});
        names.extend(data.as_object().into_iter().flatten().map(|(k, _)| k.clone()));
        rest.push(json!({"type": "NativeOutput", "id": format!("{}:values:{seq}", p.id), "data": data}).to_string());
    }
}
