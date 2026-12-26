//! OmniGraph as a destination of the knowledge writer, through OmniGraph's own MCP server.
//!
//! Three native tools: `query` finds the current record, `load` writes, `mutate` retires older
//! versions. Arrow batches in memory become NDJSON in the request; nothing is staged on disk. The
//! graph holds positions that point to the original, never its text.
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::time::{Duration, Instant};

use anyhow::{anyhow, bail, ensure, Context, Result};
use arrow_array::{cast::AsArray, types::Int64Type, Array};
use jitk_knowledge_writer::{ingest, Completeness, Config, Held, Original, Outcome, PublishError, Source, Store};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

/// OmniGraph refuses a larger MCP request. The margin is for everything around `data`.
const REQUEST_BYTES: usize = 64 * 1024 - 1024;

const CURRENT: &str = r#"query current($authority: String, $keys: [String]) {
  match { $k: KnowledgeItem { owner_namespace: $authority, kind: "source", status: "stable" } $k.source_id in $keys }
  return { $k.source_id as key, $k.source_version_sha256 as version, $k.native_json as native } }"#;
const EXISTING: &str = r#"query existing($ids: [String]) { match { $k: KnowledgeItem $k.id in $ids } return { $k.id as id } }"#;
/// One commit: older versions retire, and positions already stored for this version become current
/// again without touching their enrichment.
const CURRENT_VERSION: &str = r#"query current_version($authority: String, $key: String, $version: String, $ids: [String], $native: String) {
  update KnowledgeItem set { status: "deprecated" }
  where owner_namespace = $authority and source_id = $key and source_version_sha256 != $version and status = "stable"
  update KnowledgeItem set { status: "stable", native_json: $native } where id in $ids }"#;

struct OmniGraph { agent: ureq::Agent, url: String, token: String, graph: String, branch: String, calls: usize,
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
fn native(s: &Source) -> String {
    json!({"parser": s.parser, "extractor": s.extractor, "completion": s.completion.as_str(), "diagnostic": s.diagnostic}).to_string()
}

/// One source as NDJSON in the KnowledgeItem / Relationship schema, without the positions in `skip`.
fn records(s: &Source, skip: &HashSet<String>) -> Result<String> {
    let column = |name: &str| s.position.column_by_name(name).with_context(|| format!("column {name}"));
    let (ids, parents, kinds, units) = (column("id")?.as_string::<i32>(), column("parent_id")?.as_string::<i32>(), column("kind")?.as_string::<i32>(), column("unit")?.as_string::<i32>());
    let (starts, ends) = (column("start_byte")?.as_primitive::<Int64Type>(), column("end_byte")?.as_primitive::<Int64Type>());
    let ordinals = column("ordinal")?.as_primitive::<Int64Type>();
    let observed = chrono::DateTime::from_timestamp_nanos(s.observed_unix_ns).to_rfc3339_opts(chrono::SecondsFormat::Millis, true);
    let digest = s.version.strip_prefix("sha256:").context("version")?;
    let (native, mut nodes, mut edges) = (native(s), String::new(), String::new());
    for i in (0..s.position.num_rows()).filter(|i| !skip.contains(ids.value(*i))) {
        let whole = units.value(i) == "source";
        let span = starts.is_valid(i) && ends.is_valid(i);
        // The common record (`contracts/common-record.md` 3.3), stating what is not recorded.
        let record = json!({
            "schema": "ukc/1", "id": ids.value(i), "kind": kinds.value(i), "unit_key": units.value(i), "normalization": "literal",
            "source": {"authority": s.authority, "key": s.key, "version": s.version},
            "location": if span { json!({"status": "known", "basis": "original-bytes", "unit": "utf8-byte", "span": [starts.value(i), ends.value(i)]}) } else { json!({"status": "unknown"}) },
            "relations": [], "relations_truncated": true, "proximity": {"status": "not_recorded", "profiles": []}, "values": {},
            "native": {"parser": s.parser, "storage": "not_stored", "value_status": "not_recorded"},
            "evidence": {"source_sha256": digest, "span_sha256": whole.then_some(digest)},
            "lifecycle": {"touch": 0}});
        let mut item = json!({
            "id": ids.value(i), "ukc_schema": "ukc/1", "type": kinds.value(i), "kind": kinds.value(i),
            "generated_by": "jitk-omnigraph-writer/0.1.0", "generated_at": observed, "x_ukc_record_json": record.to_string(),
            "sources_json": json!([{"id": "source", "resource": s.key}]).to_string(),
            "native_seq": ordinals.value(i), "native_parser": s.parser, "native_json": native,
            "owner_namespace": s.authority, "source_id": s.key, "source_address": s.key, "source_version_sha256": s.version, "source_precision": "verified",
            "status": "stable", "enrichment_touches": 0, "enrichment_touch_limit": 3, "enrichment_frozen": false});
        if whole { item["span_sha256"] = json!(digest) }
        if span {
            item["position_unit"] = json!("utf8_byte");
            item["start_byte"] = json!(starts.value(i));
            item["end_byte"] = json!(ends.value(i));
        }
        nodes += &format!("{}\n", json!({"type": "KnowledgeItem", "data": item}));
        if parents.is_valid(i) {
            let evidence = json!({"child_key": units.value(i), "source_version": s.version}).to_string();
            let key = hex::encode(Sha256::digest(json!(["contains", evidence]).to_string()));
            edges += &format!("{}\n", json!({"edge": "Relationship", "from": parents.value(i), "to": ids.value(i), "data": {
                "relation": "contains", "evidence_key": key, "evidence": evidence, "qualification": "observed", "status": "observed", "origin": "native-parser"}}));
        }
    }
    Ok(nodes + &edges)
}
fn ids(s: &Source) -> Vec<&str> { s.position.column(0).as_string::<i32>().iter().flatten().collect() }

impl Store for OmniGraph {
    fn held(&mut self, _authority: &str, key: &str) -> Result<Option<Held>> { Ok(self.held.get(key).cloned()) }

    /// Whole sources per call, so a source is never half written. `merge` makes a repeat harmless.
    fn publish(&mut self, sources: &[Source]) -> std::result::Result<(), PublishError> {
        // A load replaces the whole row, so a position the graph already has is left as it is: its
        // enrichment belongs to the enricher. A new source cannot have any.
        let known: Vec<&Source> = sources.iter().filter(|s| self.held.contains_key(&s.key)).collect();
        let mut stored = HashSet::new();
        for ids in known.iter().flat_map(|s| ids(s)).collect::<Vec<_>>().chunks(200) {
            // Nothing is written yet, so a lost answer here is a plain failure.
            let found = self.call("query", json!({"query": EXISTING, "params": {"ids": ids}})).map_err(|e| PublishError::Failed(format!("{e:?}")))?;
            stored.extend(found["rows"].as_array().into_iter().flatten().filter_map(|r| r["id"].as_str().map(str::to_string)));
        }
        let (mut calls, mut bytes) = (vec![String::new()], 0);
        for s in sources {
            let data = records(s, &stored).map_err(|e| PublishError::Failed(format!("{e:#}")))?;
            let size = json!(data).to_string().len(); // as it is escaped inside the request
            if size > REQUEST_BYTES { return Err(PublishError::Failed(format!("{}: {size} bytes do not fit in one MCP call", s.key))) }
            if bytes + size > REQUEST_BYTES { calls.push(String::new()); bytes = 0 }
            bytes += size;
            calls.last_mut().expect("never empty").push_str(&data);
        }
        for data in calls.into_iter().filter(|c| !c.is_empty()) { self.call("load", json!({"mode": "merge", "data": data}))?; }
        for s in known {
            self.call("mutate", json!({"query": CURRENT_VERSION, "params": {"authority": s.authority, "key": s.key, "version": s.version, "ids": ids(s), "native": native(s)}}))?;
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
        graph: graph.clone(), branch: branch.clone(), calls: 0, held: HashMap::new(),
    };
    let config = Config { authority: authority.clone(), parser: "jitk-extractor-0.1.0".into(), retain_text: false, structure: false,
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
