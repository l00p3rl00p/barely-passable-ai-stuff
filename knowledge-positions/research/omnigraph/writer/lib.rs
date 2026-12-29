//! Records to a storage, through the storage's own MCP server. Every tool name, statement, row shape and limit
//! is in the storage list's entry (`write.statements`); nothing here names a store or speaks its language.
//! Arrow batches in memory become one line per record in the request; nothing is staged on disk.
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use anyhow::{anyhow, Context, Result};
use arrow_array::{cast::AsArray, Array};
use base64::{engine::general_purpose::STANDARD, Engine};
use jitk_knowledge_writer::{record::record, touch1, Completeness, Held, PublishError, Source, Store};
use jitk_storages::{self as storages, Session};
use serde_json::{json, Map, Value};

/// Raised when the record gains values: sources stored before it are written once more, which fills them in.
const RECORD: u64 = 2;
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
        let write = session.storage.write.as_ref().filter(|w| w.tool.is_none() && w.records.as_deref() == Some("KnowledgeItem"))
            .with_context(|| format!("storage {storage}: this writer needs write.records \"KnowledgeItem\" and no write.tool"))?;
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
    fn list(&self, path: &str) -> std::result::Result<Vec<String>, PublishError> {
        let wrong = || PublishError::Failed(format!("write.statements {path} is not a list of strings"));
        self.entry(path)?.as_array().ok_or_else(wrong)?.iter().map(|v| v.as_str().map(str::to_string).ok_or_else(wrong)).collect()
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
        let rows = answer.pointer(&at).and_then(Value::as_array)
            .ok_or_else(|| PublishError::Unknown(format!("step {name}: the answer has no list of rows at {at}")))?;
        for column in columns {
            if rows.iter().any(|r| r.get(column).is_none()) { return Err(PublishError::Unknown(format!("step {name}: a row of the answer has no column {column}"))) }
        }
        Ok(rows.clone())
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

    /// Loads `lines` in as few calls as the request and the commit limits allow.
    fn load(&mut self, lines: &[String], width: usize) -> std::result::Result<(), PublishError> {
        let (mut data, mut rows, mut bytes, mut escaped) = (String::new(), 0, 0, 0);
        let (most_rows, most_bytes) = (self.number("/limits/loadRows")?, self.number("/limits/loadBytes")?);
        for line in lines {
            let size = json!(line).to_string().len(); // as it is escaped inside the request
            if rows == most_rows || bytes + line.len() + width > most_bytes || escaped + size + 1024 > self.request_bytes {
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

    /// Gives stored positions the record's values, many positions per call. No duplicate: each is found by its
    /// id. Fields in `fill.keep` stay as stored; those in `fill.spaced` (the common record, which names a
    /// vector's space, and the vector) are written together, and only while nothing has enriched the position.
    fn fill(&mut self, fill: &[(&str, Map<String, Value>)]) -> std::result::Result<(), PublishError> {
        if fill.is_empty() { return Ok(()) }
        let (keep, spaced) = (self.list("/fill/keep")?, self.list("/fill/spaced")?);
        let mut rows = vec![];
        for (id, fields) in fill {
            rows.push((*id, fields.iter().filter(|(k, _)| !keep.contains(k) && !spaced.contains(k)).collect(), "/fill/always"));
            rows.push((*id, fields.iter().filter(|(k, _)| spaced.contains(k)).collect(), "/fill/untouched"));
        }
        self.update(rows)
    }

    /// Updates by id, many per call: each is a position, its new values and the entry's guard for them.
    fn update(&mut self, rows: Vec<(&str, Vec<(&String, &Value)>, &str)>) -> std::result::Result<(), PublishError> {
        let (mut declared, mut updates, mut params, mut size) = (vec![], String::new(), Map::new(), 1024);
        for (id, group, only) in rows.into_iter().filter(|r| !r.1.is_empty()) {
            let bytes = group.iter().map(|(k, v)| 2 * k.len() + json!(v.to_string()).to_string().len() + 64).sum::<usize>() + 128;
            if !declared.is_empty() && size + bytes > self.request_bytes {
                let values = json!({"declared": std::mem::take(&mut declared).join(", "), "updates": std::mem::take(&mut updates), "params": std::mem::take(&mut params)});
                self.step("fill", values)?;
                size = 1024;
            }
            size += bytes;
            let mut set = vec![];
            for (name, value) in group {
                let p = format!("v{}", declared.len());
                let kind = match value { Value::Bool(_) => "boolean", Value::Number(_) => "integer", Value::Array(_) => "vector", _ => "string" };
                // A column whose type differs from its JSON kind's is named in the entry's types.
                let typed = if self.statements.pointer(&format!("/fill/types/{name}")).is_some() { name.as_str() } else { kind };
                let kind = self.text(&format!("/fill/types/{typed}"), json!({"size": value.as_array().map(Vec::len)}))?;
                declared.push(self.text("/fill/declare", json!({"param": p, "type": kind}))?);
                set.push(self.text("/fill/set", json!({"name": name, "param": p}))?);
                params.insert(p, value.clone());
            }
            let only = self.entry(only)?.clone();
            updates += &self.text("/fill/update", json!({"set": set.join(", "), "id": json!(id).to_string(), "only": only}))?;
        }
        if !declared.is_empty() { self.step("fill", json!({"declared": declared.join(", "), "updates": updates, "params": params}))?; }
        Ok(())
    }

    /// Touch 1 (`touch1::delta`) on the current positions of `scope` that have blanks, page by page, written
    /// back where they are. With `originals` (source version to bytes), only on the positions of those versions.
    /// A repeat writes nothing; after a stop, run it again.
    pub fn enrich(&mut self, scope: &str, originals: &HashMap<String, Vec<u8>>, space: &str,
                  embed: &mut dyn FnMut(&str) -> Result<Option<Vec<f32>>>) -> Result<Value> {
        let failed = |e: PublishError| anyhow!("{e:?}");
        let (pointers, keys, most) = (self.list("/enrich/text").map_err(failed)?, self.number("/limits/keys").map_err(failed)?, self.number("/enrich/page").map_err(failed)?);
        let versions: Vec<&String> = originals.keys().collect();
        // A stored version is the digest, with or without its algorithm's name.
        let scopes: Vec<Value> = versions.chunks(keys.max(1)).map(|c| json!(c.iter().flat_map(|v| [v.to_string(), format!("sha256:{v}")]).collect::<Vec<_>>())).collect();
        let (step, scopes) = if scopes.is_empty() { ("enrich/rows", vec![Value::Null]) } else { ("enrich/rowsOf", scopes) };
        let (mut looked, mut written, mut filled, mut blank, mut seen) = (0, 0, BTreeMap::<String, u64>::new(), BTreeMap::<&str, u64>::new(), HashSet::new());
        for versions in scopes {
            let (mut after, mut page) = (String::new(), most);
            loop {
                let rows = match self.rows(step, json!({"scope": scope, "after": after, "limit": page, "versions": versions}), &["id"]) {
                    Ok(rows) => rows,
                    // More than one answer may hold: a smaller page. Reading again changes nothing.
                    Err(_) if page > 1 => { page /= 2; continue }
                    Err(e) => return Err(failed(e)),
                };
                let Some(last) = rows.last().and_then(|r| r["id"].as_str()) else { break };
                after = last.to_string();
                let mut deltas = vec![];
                for row in &rows {
                    let version = row["version"].as_str().unwrap_or("").trim_start_matches("sha256:");
                    seen.insert(version.to_string());
                    let d = touch1::delta(row, &pointers, originals.get(version).map(Vec::as_slice), space, embed)?;
                    looked += 1;
                    for why in d.blank { *blank.entry(why).or_insert(0) += 1 }
                    for name in d.fields.keys() { *filled.entry(name.clone()).or_insert(0) += 1 }
                    if !d.fields.is_empty() { deltas.push((row["id"].as_str().context("a row without an id")?.to_string(), d.fields)) }
                }
                self.update(deltas.iter().map(|(id, f)| (id.as_str(), f.iter().collect(), "/fill/always")).collect()).map_err(failed)?;
                written += deltas.len();
                eprintln!("looked_at={looked} written={written} calls={} after={after}", self.calls);
                page = (page * 2).min(most);
            }
        }
        let unmatched = originals.keys().filter(|v| !seen.contains(*v)).count();
        Ok(json!({"looked_at": looked, "written": written, "filled": filled, "still_blank": blank,
            "files_matching_no_row_with_blanks": unmatched, "calls": self.calls}))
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

    /// Reads back what is stored for one source version and compares it, value by value, with what was
    /// emitted: the success of a load proves nothing.
    fn verify(&mut self, s: &Source, emitted: &BTreeMap<String, u64>, edges: usize) -> std::result::Result<(), PublishError> {
        let names = self.each("/stored/name", emitted.keys())?;
        let of = json!({"authority": s.authority, "key": s.key, "version": s.version, "names": names});
        let relationships = self.text("/linked/column", json!({}))?;
        let columns: Vec<&str> = emitted.keys().map(String::as_str).collect();
        let found = self.rows("stored", of.clone(), &columns)?;
        let linked = self.rows("linked", of, &[relationships.as_str()])?;
        // No row is a count of nothing.
        let count = |rows: &[Value], name: &str| match rows.first() {
            None => Ok(0),
            Some(row) => row[name].as_u64().ok_or_else(|| PublishError::Unknown(format!("{}: the count of {name} is not a number: {}", s.key, row[name]))),
        };
        let mut short = vec![];
        for (name, want) in emitted {
            let stored = count(&found, name)?;
            if stored < *want { short.push(format!("{name}: {stored} of {want}")) }
        }
        let stored = count(&linked, &relationships)?;
        if stored < edges as u64 { short.push(format!("{relationships}: {stored} of {edges}")) }
        if short.is_empty() { return Ok(()) }
        Err(PublishError::Unknown(format!("{}: written, but the store holds less than was emitted: {}", s.key, short.join(", "))))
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
    /// see, so an interrupted run is simply done again. `merge` makes a repeat harmless.
    fn publish(&mut self, sources: &[Source]) -> std::result::Result<(), PublishError> {
        let failed = |e: anyhow::Error| PublishError::Failed(format!("{e:#}"));
        let (piece, vector_bytes) = (self.number("/limits/pieceBytes")?, self.number("/limits/vectorBytes")?);
        // One record per source, as emitted. Built before anything is sent.
        let mut records = sources.iter().map(record).collect::<Result<Vec<_>>>().map_err(failed)?;
        let (mut nodes, mut edges, mut rest, mut current, mut finish, mut settle, mut fill) = (vec![], vec![], vec![], vec![], vec![], vec![], vec![]);
        let (mut names, mut edge_names, mut rest_names, mut emitted) = (BTreeSet::from(["native_json".to_string(), "values_json".to_string()]), BTreeSet::new(), BTreeSet::new(), vec![]);
        for record in &mut records {
            // A passage too long for one answer is left out of its position; the source position still holds it.
            for p in &mut record.positions { if p.fields.get("values_json").and_then(Value::as_str).is_some_and(|v| pieces(v, piece).len() > 1) { p.fields.remove("values_json"); } }
        }
        for (s, record) in sources.iter().zip(&records) {
            // A load replaces the whole row, so a position the graph already has is updated instead: its
            // enrichment belongs to the enricher. A new source has none.
            let mut stored = HashSet::new();
            if self.held.contains_key(&s.key) {
                let found = self.rows("count", json!({"authority": s.authority, "key": s.key}), &["version", "n"])?;
                let (mut same, mut other) = (0, 0);
                for r in &found {
                    let n = r["n"].as_u64().ok_or_else(|| PublishError::Unknown(format!("step count: {} is not a number", r["n"])))? as usize;
                    if r["version"] == s.version { same += n } else { other += n }
                }
                if same > 0 {
                    for (from, to) in ranges(same, 250) {
                        let found = self.rows("existing", json!({"authority": s.authority, "key": s.key, "version": s.version, "from": from, "to": to}), &["id"])?;
                        for r in &found { stored.insert(r["id"].as_str().ok_or_else(|| PublishError::Unknown(format!("step existing: {} is not an id", r["id"])))?.to_string()); }
                    }
                }
                settle.push((s, same.max(other)));
            }
            // The first piece is in the source position, the rest in `NativeOutput`. Fixed ids: a repeat replaces.
            let all = values(s).map_err(failed)?;
            let cut = pieces(&all, piece);
            let (native, first) = (native(s, cut.len()), cut[0].to_string());
            let mut count = BTreeMap::new();
            for p in &record.positions {
                names.extend(p.fields.keys().cloned());
                // The source position gets its parser output and state last, after the read-back.
                let late = |k: &str| p.is_source && (k == "native_json" || k == "values_json");
                for k in p.fields.keys().filter(|k| !late(k)) { *count.entry(k.clone()).or_insert(0u64) += 1 }
                if p.is_source {
                    for (seq, text) in cut.iter().enumerate().skip(1) {
                        let data = json!({"source": p.id, "authority": s.authority, "address": s.key, "version": s.version, "seq": seq, "kind": "values_json", "payload": text});
                        rest_names.extend(data.as_object().into_iter().flatten().map(|(k, _)| k.clone()));
                        rest.push(self.bound("/rows/piece", json!({"id": format!("{}:values:{seq}", p.id), "data": data}))?.to_string());
                    }
                }
                if stored.contains(&p.id) {
                    if p.is_source { finish.push((p.id.clone(), native.clone(), first.clone())) }
                    fill.push((p.id.as_str(), p.fields.iter().filter(|(k, _)| !late(k)).map(|(k, v)| (k.clone(), v.clone())).collect::<Map<_, _>>()));
                    continue
                }
                let mut node = self.bound("/rows/position", json!({"data": p.fields}))?;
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
                edges.push(self.bound("/rows/edge", json!({"from": e.from, "to": e.to, "data": e.data}))?.to_string());
            }
            emitted.push((s, count, record.edges.len()));
        }
        // Refuse before the first write, so a source that cannot be finished leaves nothing behind.
        let largest = nodes.iter().chain(&edges).chain(&rest).chain(&current).map(|l| json!(l).to_string().len())
            .chain(finish.iter().map(|(_, native, values)| json!([native, values]).to_string().len())).max().unwrap_or(0);
        if largest + 1024 > self.request_bytes {
            return Err(PublishError::Failed(format!("nothing written: a record takes {largest} bytes, and one MCP request holds {}", self.request_bytes)))
        }
        self.places("positions", &names)?;
        self.places("edges", &edge_names)?;
        self.places("pieces", &rest_names)?;
        self.load(&nodes, vector_bytes)?;
        self.load(&edges, 0)?;
        self.fill(&fill)?;
        self.load(&rest, 0)?;
        for (s, count, edges) in &emitted { self.verify(s, count, *edges)?; }
        self.load(&current, vector_bytes)?;
        for (id, native, values) in finish {
            self.step("finish", json!({"id": id, "native": native, "values": values}))?;
        }
        for (s, count) in settle {
            for (from, to) in ranges(count, 2_000) {
                self.step("settle", json!({"authority": s.authority, "key": s.key, "version": s.version, "from": from, "to": to}))?;
            }
        }
        Ok(())
    }
}
