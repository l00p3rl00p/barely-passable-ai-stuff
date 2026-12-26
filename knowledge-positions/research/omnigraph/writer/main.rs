//! OmniGraph as a destination of the knowledge writer, through OmniGraph's own MCP server.
//!
//! Three native tools: `query` finds what is stored, `load` writes, `mutate` retires older versions.
//! Arrow batches in memory become NDJSON in the request; nothing is staged on disk.
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::time::{Duration, Instant};

use anyhow::{anyhow, bail, ensure, Context, Result};
use arrow_array::{cast::AsArray, types::Int64Type, Array};
use base64::{engine::general_purpose::STANDARD, Engine};
use jitk_knowledge_writer::{ingest, Completeness, Config, Held, Original, Outcome, PublishError, Source, Store};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

/// OmniGraph's keyed load takes 8,192 rows and 32 MiB of Arrow per type and commit. Every KnowledgeItem
/// counts the full width of its two vector columns, 1,280 floats, also when they are null.
const LOAD_ROWS: usize = 8_000;
const LOAD_BYTES: usize = 30 << 20;
const VECTOR_BYTES: usize = 1_280 * 4;
/// What one piece of a long parser output may take, escaped as an MCP answer carries it. An answer is at
/// most 96 KiB and holds its data twice, so a larger value could be stored but never read back.
const PIECE_BYTES: usize = 40_000;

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

struct OmniGraph { agent: ureq::Agent, url: String, token: String, graph: String, branch: String, calls: usize,
    /// What one MCP request may hold: 64 KiB in a stock server.
    request_bytes: usize,
    /// The graph's current records of the sources in scope, read before the run.
    held: HashMap<String, Held> }

impl OmniGraph {
    /// Reads the current records of `keys`, many per call.
    fn read_held(&mut self, authority: &str, keys: &[String]) -> Result<()> {
        // OmniGraph refuses an answer over 96 KiB; a row is about 0.7 KiB.
        for keys in keys.chunks(50) {
            let found = self.call("query", json!({"query": CURRENT, "params": {"authority": authority, "keys": keys}})).map_err(|e| anyhow!("{e:?}"))?;
            for row in found["rows"].as_array().context("rows")? {
                let native: Value = serde_json::from_str(row["native"].as_str().unwrap_or("{}"))?;
                let text = |v: &Value| v.as_str().unwrap_or_default().to_string();
                let completion = if native["completion"] == Completeness::Complete.as_str() { Completeness::Complete } else { Completeness::PartialOrFailed };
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

    /// One tool call. Never retried: an unanswered write is `Unknown`.
    fn call(&mut self, tool: &str, mut arguments: Value) -> std::result::Result<Value, PublishError> {
        arguments["graph"] = json!(self.graph);
        arguments["branch"] = json!(self.branch);
        self.calls += 1;
        let unknown = |e: ureq::Error| PublishError::Unknown(format!("{tool}: {e}"));
        let mut response = self.agent.post(&self.url)
            .header("Authorization", &format!("Bearer {}", self.token))
            .header("Accept", "application/json, text/event-stream")
            .send_json(json!({"jsonrpc": "2.0", "id": self.calls, "method": "tools/call", "params": {"name": tool, "arguments": arguments}}))
            .map_err(unknown)?;
        let status = response.status();
        // Refused before any tool ran: size, credentials, media type, malformed request.
        if status.is_client_error() {
            return Err(PublishError::Failed(format!("{tool}: HTTP {status}: {}", response.body_mut().read_to_string().unwrap_or_default())));
        }
        let reply: Value = response.body_mut().read_json().map_err(unknown)?;
        let result = &reply["result"];
        if result["isError"] == json!(false) { return Ok(result["structuredContent"].clone()) }
        let error = format!("{tool}: {reply}");
        // OmniGraph states whether a refused call changed anything.
        let none = matches!(reply["error"]["code"].as_i64(), Some(-32700 | -32602..=-32600)) || result["structuredContent"]["error"]["disposition"]["effects"] == "none";
        Err(if none { PublishError::Failed(error) } else { PublishError::Unknown(error) })
    }
}

/// What `held` needs to know about a source's extraction; the same on all its positions.
fn native(s: &Source, pieces: usize) -> String {
    json!({"values_pieces": pieces, "parser": s.parser, "extractor": s.extractor, "completion": s.completion.as_str(), "diagnostic": s.diagnostic}).to_string()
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
        Ok(json!({"seq": i, "kind": kinds.value(i), "encoding": encodings.value(i), "payload": payload}))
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

/// The id of the position that stands for the whole source: always row 0.
fn source_position(s: &Source) -> &str { s.position.column(0).as_string::<i32>().value(0) }

/// One source in the KnowledgeItem / Relationship schema.
struct Records { source: Value, nodes: Vec<String>, edges: Vec<String> }
fn records(s: &Source, stored: &HashSet<String>) -> Result<Records> {
    let column = |name: &str| s.position.column_by_name(name).with_context(|| format!("column {name}"));
    let (ids, parents, kinds, units) = (column("id")?.as_string::<i32>(), column("parent_id")?.as_string::<i32>(), column("kind")?.as_string::<i32>(), column("unit")?.as_string::<i32>());
    let (starts, ends) = (column("start_byte")?.as_primitive::<Int64Type>(), column("end_byte")?.as_primitive::<Int64Type>());
    let (ordinals, names, lexical) = (column("ordinal")?.as_primitive::<Int64Type>(), column("name")?.as_string::<i64>(), column("lexical")?.as_string::<i64>());
    let observed = chrono::DateTime::from_timestamp_nanos(s.observed_unix_ns).to_rfc3339_opts(chrono::SecondsFormat::Millis, true);
    let digest = s.version.strip_prefix("sha256:").context("version")?;
    let (mut source, mut nodes, mut edges) = (Value::Null, vec![], vec![]);
    for i in 0..s.position.num_rows() {
        let (id, kind, unit) = (ids.value(i), kinds.value(i), units.value(i));
        if parents.is_valid(i) {
            let evidence = json!({"child_key": unit, "source_version": s.version}).to_string();
            let key = hex::encode(Sha256::digest(json!(["contains", evidence]).to_string()));
            edges.push(json!({"edge": "Relationship", "from": parents.value(i), "to": id, "data": {
                "relation": "contains", "evidence_key": key, "evidence": evidence, "qualification": "observed", "status": "observed", "origin": "native-parser"}}).to_string());
        }
        let whole = unit == "source";
        if !whole && stored.contains(id) { continue }
        let span = starts.is_valid(i) && ends.is_valid(i);
        let name = names.is_valid(i).then(|| names.value(i));
        let text = lexical.is_valid(i).then(|| lexical.value(i));
        // The common record (`contracts/common-record.md` 3.3), stating what is not recorded.
        let record = json!({
            "schema": "ukc/1", "id": id, "kind": kind, "unit_key": unit, "normalization": "literal",
            "source": {"authority": s.authority, "key": s.key, "version": s.version},
            "location": if span { json!({"status": "known", "basis": "original-bytes", "unit": "utf8-byte", "span": [starts.value(i), ends.value(i)]}) } else { json!({"status": "unknown"}) },
            "relations": [], "relations_truncated": true, "proximity": {"status": "not_recorded", "profiles": []},
            "values": if let Some(name) = name { json!({"name": name}) } else { json!({}) },
            // The whole parser output is in `values_json` of the source position.
            "native": {"parser": s.parser, "storage": "verified_reference", "value_status": "recorded", "reference": source_position(s)},
            "evidence": {"source_sha256": digest, "span_sha256": whole.then_some(digest)},
            "lifecycle": {"touch": 0}});
        let mut item = json!({
            "id": id, "ukc_schema": "ukc/1", "type": kind, "kind": kind,
            "generated_by": "jitk-omnigraph-writer/0.1.0", "generated_at": observed, "x_ukc_record_json": record.to_string(),
            "sources_json": json!([{"id": "source", "resource": s.key}]).to_string(),
            "native_seq": ordinals.value(i), "native_parser": s.parser,
            "owner_namespace": s.authority, "source_id": s.key, "source_address": s.key, "source_version_sha256": s.version, "source_precision": "verified",
            "status": "stable", "enrichment_touches": 0, "enrichment_touch_limit": 3, "enrichment_frozen": false});
        let heading = if matches!(kind, "title" | "section_header") { text } else { name };
        if let Some(heading) = heading { item["heading"] = json!(heading) }
        if whole { item["span_sha256"] = json!(digest) }
        if span {
            item["position_unit"] = json!("utf8_byte");
            item["start_byte"] = json!(starts.value(i));
            item["end_byte"] = json!(ends.value(i));
        }
        let node = json!({"type": "KnowledgeItem", "data": item});
        if whole { source = node } else { nodes.push(node.to_string()) }
    }
    Ok(Records { source, nodes, edges })
}

impl Store for OmniGraph {
    fn held(&mut self, _authority: &str, key: &str) -> Result<Option<Held>> { Ok(self.held.get(key).cloned()) }

    /// A source becomes current last: until then its own position is a `draft`, which `held` does not
    /// see, so an interrupted run is simply done again. `merge` makes a repeat harmless.
    fn publish(&mut self, sources: &[Source]) -> std::result::Result<(), PublishError> {
        let failed = |e: anyhow::Error| PublishError::Failed(format!("{e:#}"));
        let (mut nodes, mut edges, mut rest, mut current, mut finish, mut settle) = (vec![], vec![], vec![], vec![], vec![], vec![]);
        for s in sources {
            // A load replaces the whole row, so a position the graph already has is left as it is: its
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
            let mut r = records(s, &stored).map_err(failed)?;
            // The first piece is in the source position, the rest in `NativeOutput`. Fixed ids: a repeat replaces.
            let all = values(s).map_err(failed)?;
            let cut = pieces(&all);
            for (seq, piece) in cut.iter().enumerate().skip(1) {
                rest.push(json!({"type": "NativeOutput", "id": format!("{}:values:{seq}", source_position(s)), "data": {
                    "source": source_position(s), "authority": s.authority, "address": s.key, "version": s.version,
                    "seq": seq, "kind": "values_json", "payload": piece}}).to_string());
            }
            let (native, values) = (native(s, cut.len()), cut[0].to_string());
            if stored.contains(source_position(s)) { finish.push((s, native, values)) } else {
                r.source["data"]["status"] = json!("draft");
                nodes.push(r.source.to_string());
                r.source["data"]["status"] = json!("stable");
                r.source["data"]["native_json"] = json!(native);
                r.source["data"]["values_json"] = json!(values);
                current.push(r.source.to_string());
            }
            nodes.append(&mut r.nodes);
            edges.append(&mut r.edges);
        }
        // Refuse before the first write, so a source that cannot be finished leaves nothing behind.
        let largest = nodes.iter().chain(&edges).chain(&rest).chain(&current).map(|l| json!(l).to_string().len())
            .chain(finish.iter().map(|(_, native, values)| json!([native, values]).to_string().len())).max().unwrap_or(0);
        if largest + 1024 > self.request_bytes {
            return Err(PublishError::Failed(format!("nothing written: a record takes {largest} bytes, and one MCP request holds {}", self.request_bytes)))
        }
        self.load(&nodes, VECTOR_BYTES)?;
        self.load(&edges, 0)?;
        self.load(&rest, 0)?;
        self.load(&current, VECTOR_BYTES)?;
        for (s, native, values) in finish {
            self.call("mutate", json!({"query": FINISH, "params": {"id": source_position(s), "native": native, "values": values}}))?;
        }
        for (s, count) in settle {
            for (from, to) in ranges(count, 2_000) {
                self.call("mutate", json!({"query": CURRENT_VERSION, "params": {"authority": s.authority, "key": s.key, "version": s.version, "from": from, "to": to}}))?;
            }
        }
        Ok(())
    }
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [url, graph, branch, authority, files @ ..] = args.as_slice() else {
        bail!("usage: OMNIGRAPH_TOKEN=... jitk-omnigraph-writer MCP_URL GRAPH BRANCH AUTHORITY FILE...")
    };
    // One file, one key, however it was typed.
    let root = std::env::current_dir()?.canonicalize()?;
    let key = |f: &String| Path::new(f).canonicalize().ok().and_then(|p| Some(p.strip_prefix(&root).ok()?.to_str()?.to_string())).unwrap_or_else(|| f.clone());
    let mut files: Vec<String> = files.iter().map(key).collect();
    files.sort();
    files.dedup();
    let originals: Vec<Original> = files.iter().map(|k| Original { key: k.clone(), parse_as: k.into() }).collect();
    let mut store = OmniGraph {
        agent: ureq::Agent::config_builder().http_status_as_error(false).timeout_global(Some(Duration::from_secs(60))).build().into(),
        url: url.clone(), token: std::env::var("OMNIGRAPH_TOKEN").context("OMNIGRAPH_TOKEN")?.trim().into(),
        graph: graph.clone(), branch: branch.clone(), calls: 0, request_bytes: std::env::var("OMNIGRAPH_MCP_REQUEST_BYTES").map_or(Ok(64 * 1024), |v| v.parse())?, held: HashMap::new(),
    };
    let config = Config { authority: authority.clone(), parser: "jitk-extractor-0.1.0".into(), retain_text: false, structure: true,
        workers: std::thread::available_parallelism()?.get(), flush_bytes: 1 << 20 };
    let start = Instant::now();
    store.read_held(authority, &files)?;
    let receipts = ingest(&mut store, &config, &originals, &|o| std::fs::read(&o.key))?;
    let elapsed = start.elapsed();
    for r in &receipts { println!("{:?}\t{}\t{}\t{}", r.outcome, r.positions, r.key, r.error.as_deref().unwrap_or(if r.unsupported { "no parser for this format: identity and digest only" } else { "" })) }
    println!("{} sources, {} positions written, {} MCP calls, {:.3} s", receipts.len(), receipts.iter().filter(|r| r.outcome == Outcome::Admitted).map(|r| r.positions).sum::<i64>(), store.calls, elapsed.as_secs_f64());
    ensure!(receipts.iter().all(|r| matches!(r.outcome, Outcome::Admitted | Outcome::Unchanged)), "some sources were not written");
    Ok(())
}
