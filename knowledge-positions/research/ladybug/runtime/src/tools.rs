//! The remaining MCP application tools, each a complete feature with typed errors:
//!
//! * `guide`                      numbered choices and consequences for an ambiguous intent; never acts
//! * `native_skill`               release-owned JITK skills (embedded), or the upstream engine-skill pointer
//! * `native_observation`         a KP's stored parser observation, digest-verified
//! * `native_tree_query`          Tree-sitter query over one verified original, captures mapped to KPs
//! * `observe` / `feedback`       owner-local retrieval receipts and caller-reported use (no knowledge write)
//! * `rescan`                     whole-source rescan of admitted sources via the existing admission writer
//! * `enrich`                     qualified intelligence enrichment: validate and record a caller-supplied,
//!   evidence-backed delta and exactly one intelligence touch, atomically
//! * `register_database`          register an existing managed database with an MCP client
//!
//! The definition of correct is the SDF (core/lifecycle.md, core/relations-and-enrichment.md,
//! contracts/mcp-operations.md, docs/resonance.md). The Python runtime informed only the storage
//! mapping (record crosswalk, finding fields, edge packing), which this store already uses.
//! All knowledge writes are Cypher inside one transaction per call; Rust computes only digests,
//! the record crosswalk and validation the engine cannot express.
use lbug::{LogicalType, Value};
use serde_json::{json, Map, Value as J};
use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

use crate::admit::{dump, encode, value_list};
use crate::db::Db;
use crate::ops::{fault, Done, Fault};
use crate::text::sha_hex;

fn native(e: String) -> Fault { fault("native_error", e) }
fn s(v: &str) -> Value { Value::String(v.into()) }
fn sha(v: &J) -> String { sha_hex(dump(v).as_bytes()) }

/// Machine hash of a record's findings, exactly as enrich writes it (shared with the touch-1
/// writer's integrity check, so both sides of the check use one definition).
pub fn machine_hash(findings: &J) -> String { sha(findings) }
fn valid_id(id: &str) -> bool { id.len() == 71 && id.starts_with("ukc:v1:") && id[7..].bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) }

/// Typed refusal for a write on a database not opened for writing. Ladybug accepts BEGIN on a
/// read-only open but refuses any write statement, so a write that matches no row is the probe.
fn writable(db: &Db, op: &str) -> Result<(), Fault> {
    let probe = db.begin().map_err(native)?;
    probe.q("MATCH (n:JItem) WHERE n.id = '' SET n.touch = n.touch", vec![])
        .map_err(|e| fault("read_only", format!("{op} requires a writable database: {e}")))?;
    Ok(())
}

/// UTC timestamp `YYYY-MM-DDTHH:MM:SSZ`.
fn utc_now() -> String {
    let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0);
    let d = t.div_euclid(86400); let r = t.rem_euclid(86400);
    format!("{}T{:02}:{:02}:{:02}Z", crate::resonance::iso_date(d), r / 3600, r % 3600 / 60, r % 60)
}

fn random_hex16() -> Result<String, Fault> {
    use std::io::Read;
    let mut b = [0u8; 16];
    std::fs::File::open("/dev/urandom").and_then(|mut f| f.read_exact(&mut b)).map_err(|e| native(e.to_string()))?;
    Ok(hex::encode(b))
}

// ======================================================================== guide

#[allow(clippy::too_many_arguments)]
/// One numbered choice: what it does, what it keeps, the exact call, and whether it is available.
fn choice(choices: &mut Vec<J>, available: &dyn Fn(&str) -> bool, label: &str, op: &str, effect: &str, preserves: &str, args: J, confirm: bool) {
    let avail = available(op);
    choices.push(json!({"number": choices.len() + 1, "label": label, "operation": format!("{op}_ladybug"), "effect": effect, "preserves": preserves,
        "arguments": args, "requires_explicit_confirmation": confirm,
        "availability": if avail { json!({"availability": "supported"}) } else { json!({"availability": "unsupported", "reason": "not offered by this server"}) }}));
}

/// Close matches the way difflib.get_close_matches does (ratio >= 0.6, best first).
fn close(target: &str, names: &[String]) -> Vec<String> {
    let mut m: Vec<(f64, &String)> = names.iter().map(|n| (crate::similarity::similarity(&target.to_lowercase(), &n.to_lowercase(), "fuzzy"), n)).filter(|x| x.0 >= 0.6).collect();
    m.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal).then_with(|| a.1.cmp(b.1)));
    m.into_iter().map(|x| x.1.clone()).collect()
}

/// native_guide_ladybug: explain live choices for an ambiguous intent and ask the human to pick one.
/// It never performs an operation (SDF mcp-operations: "never infer consent from an ambiguous
/// intent"; jitk skill "Help the human operate knowledge"). `available` is the live
/// implemented-tool table; `databases` the managed databases when workspace access is enabled.
pub fn guide(db: &Db, a: &J, available: &dyn Fn(&str) -> bool, databases: Option<Vec<String>>) -> Done {
    let intent = a["intent"].as_str().unwrap_or("");
    let target = a["target"].as_str().filter(|t| !t.trim().is_empty());
    let scope = json!({"project": db.authority});
    let mut choices: Vec<J> = vec![];
    let sources: Vec<String> = db.q("MATCH (r:JReceipt) RETURN r.sourceKey ORDER BY r.sourceKey", vec![]).map_err(native)?
        .into_iter().filter_map(|r| r[0].as_str().map(str::to_string)).collect();
    let data = match intent {
        "reset" | "replace" => {
            choice(&mut choices, available, "Check health first", "maintain", "Read-only audit of coverage, currency, integrity and derived access; reports findings and repair candidates.",
                "Everything; nothing is written.", json!({"scope": scope, "apply": false}), false);
            choice(&mut choices, available, "Repair derived access", "maintain", "Restore already-recorded derived access (profiles, bindings) found defective by the audit; never first-time enrichment.",
                "Source knowledge, accepted discoveries, touches and learned use.", json!({"scope": scope, "apply": true}), false);
            choice(&mut choices, available, "Reconstruct changed sources", "rescan", "Re-read admitted sources; changed sources get new identities, unchanged ones are no-ops; findings on superseded positions are kept as history and reported unresolved.",
                "Authoritative originals, accepted discoveries (as history) and learned use.", json!({"scope": scope}), false);
            if intent == "replace" {
                choice(&mut choices, available, "Start a separate database", "native_create_database", "Create a new, independent managed database (optionally bound to an existing originals folder); the current database and the default binding are unchanged.",
                    "The current database entirely.", json!({"name": "<new name>", "confirm": true}), true);
            }
            // Canonical destructive resets (SDF mcp-operations.md:29-33). Implemented ones state exactly
            // what they remove and keep (crate::reset); the rest are listed as unavailable.
            for (title, op, effect, keeps) in [
                ("Clear derived enrichment", "reset_enrichment", "Remove touch-1 enrichment and derived access (assessments, vectors, profile bindings, deterministic relations); touch-1 positions return to touch 0.",
                    "Originals, admitted knowledge, accepted discoveries (touch 2+), learned use and other databases."),
                ("Rebuild knowledge from originals", "reset_knowledge", "Remove the selected sources' projection and re-admit them from the originals at touch 0; accepted discoveries are reattached to identical IDs. Refused while a selected original is missing.",
                    "Originals, accepted discoveries (retained; unresolved ones reported), learned use and other databases."),
                ("Clear all projections", "reset_all", "Remove every local source's records, relations, observations and receipts; reset_knowledge rebuilds them. Refused while an original is missing.",
                    "Originals, the source root and registration, accepted discoveries (retained), learned use and other databases."),
                ("(rebuild)", "rebuild", "Reconstruct sources and reconcile supplied accepted discoveries.", "Originals and durable accepted discoveries."),
                ("(resonance_reset)", "resonance_reset", "Clear learned use only.", "Originals, knowledge and accepted discoveries.")] {
                choice(&mut choices, available, title, op, effect, keeps, json!({"scope": scope, "confirm": false}), true);
            }
            json!({"question": "Which numbered action do you want? Confirm the exact database and selection before execution; nothing has been done.",
                   "source_count": sources.len()})
        }
        "find" | "connect" => {
            if let Some(names) = databases {
                let matches: Vec<String> = match target {
                    Some(t) => { let m: Vec<String> = names.iter().filter(|n| n.to_lowercase().contains(&t.to_lowercase())).cloned().collect(); if m.is_empty() { close(t, &names) } else { m } }
                    None => vec![],
                };
                choice(&mut choices, available, "List managed databases", "native_list_databases", "Show every managed database, its authority and availability.", "Everything; read-only.", json!({}), false);
                json!({"question": "Which existing database did you mean? Choose an exact name and pass it as scope.project; nothing will be created.",
                       "databases": names, "matches": matches})
            } else {
                let matches: Vec<String> = match target {
                    Some(t) => { let m: Vec<String> = sources.iter().filter(|k| k.to_lowercase().contains(&t.to_lowercase())).cloned().collect(); if m.is_empty() { close(t, &sources) } else { m } }
                    None => vec![],
                };
                choice(&mut choices, available, "List sources in this database", "native_list_sources", "Discover the admitted sources and their versions.", "Everything; read-only.", json!({"scope": scope}), false);
                choice(&mut choices, available, "Search this database", "search", "Find knowledge positions for your words with any supported method.", "Everything; read-only.",
                    json!({"scope": scope, "query": target.unwrap_or("<your words>"), "method": "hybrid"}), false);
                json!({"question": "Is this a source in this database, or another database? Choose a matching source, or enable workspace access to choose among managed databases.",
                       "matches": matches, "available_sources": sources, "source_count": sources.len(),
                       "limitation": "Without workspace access this connection cannot enumerate other databases."})
            }
        }
        "help" => {
            choice(&mut choices, available, "Inspect actual capabilities", "capabilities", "Discover supported operations, methods and requirements.", "Everything; read-only.", json!({}), false);
            choice(&mut choices, available, "Inspect project health", "status", "Fresh read-only audit of this project's health and coverage.", "Everything; read-only.", json!({"scope": scope}), false);
            json!({"question": "What do you want to do: find, connect, reset or replace?"})
        }
        _ => return Err(fault("invalid_input", "intent must be one of help, find, connect, reset, replace")),
    };
    let mut d = data;
    d["intent"] = json!(intent);
    d["choices"] = json!(choices);
    d["performed"] = json!(false);
    Ok(("completed", json!({"guidance": d})))
}

// ======================================================================== native_skill

/// Release-owned skill files, embedded at build time so the binary serves exactly its release.
const JITK: &[(&str, &str)] = &[
    ("SKILL.md", include_str!("../../skills/jitk/SKILL.md")), ("README.md", include_str!("../../skills/jitk/README.md")),
    ("jitk.md", include_str!("../../skills/jitk/jitk.md")), ("append-to-skill.sh", include_str!("../../skills/jitk/append-to-skill.sh"))];
const JITK_LADYBUG: &[(&str, &str)] = &[
    ("SKILL.md", include_str!("../../skills/jitk-ladybug/SKILL.md")), ("references/capture.md", include_str!("../../skills/jitk-ladybug/references/capture.md")),
    ("references/operations.md", include_str!("../../skills/jitk-ladybug/references/operations.md"))];

/// Every embedded skill file as (jitk:// URI, path, content), served as MCP resources
/// (resources/list, resources/read) under the same URIs native_skill reports.
pub fn skill_files() -> Vec<(String, &'static str, &'static str)> {
    [("jitk", JITK), ("jitk-ladybug", JITK_LADYBUG)].iter()
        .flat_map(|(n, fs)| fs.iter().map(move |(p, c)| (format!("jitk://skills/{n}/{p}"), *p, *c))).collect()
}

/// Manifest entry with files; digest chains the prerequisite's digest (skill_resources.skill_manifest).
fn skill(name: &str, files: &[(&str, &str)], requires: &[&str], prior: &[String], content: bool) -> J {
    let fs: Vec<J> = files.iter().map(|(p, c)| {
        let mut f = json!({"path": p, "uri": format!("jitk://skills/{name}/{p}"), "sha256": sha_hex(c.as_bytes())});
        if content { f["content"] = json!(c) }
        f
    }).collect();
    let joined: String = prior.iter().cloned().chain(fs.iter().map(|f| f["sha256"].as_str().unwrap_or("").to_string())).collect();
    let digest = sha_hex(joined.as_bytes());
    json!({"name": name, "requires": requires, "files": fs, "digest": digest, "resonance_cue": format!("skill:{name}:{digest}"), "distribution": "native"})
}

/// Skill manifest (no content) for capabilities: jitk, then jitk-ladybug (requires jitk).
pub fn skill_manifest(content: bool) -> Vec<J> {
    let j = skill("jitk", JITK, &[], &[], content);
    let d = j["digest"].as_str().unwrap_or("").to_string();
    vec![j, skill("jitk-ladybug", JITK_LADYBUG, &["jitk"], &[d], content)]
}

/// native_skill_ladybug: the named skill with its prerequisites first, or the upstream engine pointer.
pub fn native_skill(a: &J) -> Done {
    let name = a["name"].as_str().unwrap_or("");
    let skills = match name {
        "jitk" => skill_manifest(true).into_iter().take(1).collect::<Vec<_>>(),
        "jitk-ladybug" => skill_manifest(true),
        "ladybug-skill" => vec![json!({"name": "ladybug-skill", "distribution": "upstream-reference", "requires": [],
            "source": "https://github.com/LadybugDB/ladybug-skill", "skill_url": "https://github.com/LadybugDB/ladybug-skill/blob/main/SKILL.md",
            "when": "Explicitly authorized native LadybugDB development, driver integration or isolated engine diagnostics.",
            "boundary": "Not for ordinary JITK retrieval, maintenance, or direct access to the live JITK database. Does not grant authorization."})],
        _ => return Err(fault("invalid_input", "name must be one of jitk, jitk-ladybug, ladybug-skill")),
    };
    Ok(("completed", json!({"skills": skills, "order": "prerequisites first", "use": "Reuse skill content already loaded; fetch only a relevant missing or changed skill."})))
}

// ======================================================================== native_observation

/// Bound on the observation returned in one result.
const OBSERVATION_MAX_BYTES: usize = 8 * 1024 * 1024;
/// Longest capture text returned with a tree query; a longer one is read through resolve.
const TREE_TEXT_BYTES: usize = 1400;

/// Tree-sitter native IDs are process memory addresses; the stable digest removes them
/// (native_observations.stable_observation_digest).
fn stable_digest(obs: &J) -> String {
    let mut o = obs.clone();
    for r in o["payload"].as_array_mut().into_iter().flatten() {
        if r["kind"] == "tree_sitter" { for n in r["payload"]["nodes"].as_array_mut().into_iter().flatten() { if let Some(m) = n.as_object_mut() { m.remove("native_id"); } } }
    }
    sha(&o)
}

/// Re-parse an original with the admission extractor (same crates as admission).
/// `recorded`: the parser identity the observation recorded (kept across an extractor upgrade
/// that found the observation unchanged); the digest compare below is made under it.
fn reparse(key: &str, raw: &[u8], recorded: Option<&str>) -> Result<J, Fault> {
    let mut rows: Vec<J> = vec![];
    let done = jitk_extractor::extract(Path::new(key), raw, |out| {
        let text = jitk_native_serialization::serialized(&out)?;
        let i = rows.len();
        rows.push(json!({"kind": jitk_native_serialization::kind(&out).to_string(), "ordinal": i, "payload": serde_json::from_str::<J>(&text)?}));
        Ok(())
    }).map_err(|e| fault("incomplete_native_payload", format!("re-parse failed: {e}")))?;
    if !matches!(done, jitk_extractor::Completion::Complete) { return Err(fault("incomplete_native_payload", "re-parse incomplete")) }
    Ok(json!({"parser": recorded.unwrap_or(crate::admit::PARSER), "payload": rows, "completion": "complete", "diagnostic": null}))
}

/// native_observation_ladybug: the stored parser observation behind a KP, verified against its
/// recorded digest. Stored observations (ingest and, since native-ingestion.md:32, reference mode)
/// are rebuilt from native chunks; legacy reference rows (external-reference-v1) have no stored
/// copy, so the original is read, version-checked and re-parsed against the stable digest. Read-only.
pub fn native_observation(db: &Db, a: &J) -> Done {
    let id = a["id"].as_str().unwrap_or("");
    if !valid_id(id) { return Err(fault("invalid_identity", "malformed canonical id")) }
    let row = db.q("MATCH (n:JItem {id:$id}) RETURN n.nativeId,n.sourceKey,n.version,n.active,n.startByte,n.endByte,n.locationUnit", vec![("id", s(id))]).map_err(native)?;
    let Some(r) = row.first() else { return Err(fault("invalid_identity", "unknown_id")) };
    let (oid, key, version) = (r[0].as_str().unwrap_or(""), r[1].as_str().unwrap_or(""), r[2].as_str().unwrap_or(""));
    let meta = db.q("MATCH (n:JNative {id:$id}) RETURN n.payload, n.sourceText", vec![("id", s(oid))]).map_err(native)?;
    let Some(m) = meta.first() else { return Err(fault("incomplete_native_payload", "no stored observation for this position")) };
    let md = crate::values::decode(&m[0], None).map_err(|e| fault("corrupt_record", e))?;
    let (obs, verification) = match md["storage"].as_str() {
        Some("native-typed-v1") => {
            let parts = db.q("MATCH (c:JNativeChunk) WHERE c.observationId=$id RETURN c.ordinal, c.payload, c.treeOrdinal, c.treeNodes ORDER BY c.ordinal", vec![("id", s(oid))]).map_err(native)?;
            let count = md["count"].as_i64().ok_or_else(|| fault("corrupt_record", "observation chunk count missing"))?;
            if parts.len() as i64 != count || parts.iter().enumerate().any(|(i, p)| p[0].as_i64() != Some(i as i64)) { return Err(fault("incomplete_native_payload", "observation chunks missing or out of order")) }
            let rows: Vec<J> = parts.iter().filter_map(|p| p[1].as_array()).flatten().cloned().collect();
            let mut obs = crate::values::decode(&J::Array(rows), m[1].as_str()).map_err(|e| fault("corrupt_record", e))?;
            for p in &parts {
                if let (Some(ord), Some(nodes)) = (p[2].as_u64(), p[3].as_array()) {
                    obs["payload"][ord as usize]["payload"]["nodes"].as_array_mut().ok_or_else(|| fault("corrupt_record", "tree chunk target"))?.extend(nodes.iter().cloned());
                }
            }
            let digest = sha(&obs);
            if Some(digest.as_str()) != md["sha256"].as_str() { return Err(fault("corrupt_record", "stored observation does not match its recorded digest")) }
            (obs, json!({"storage": "native-typed-v1", "method": "rebuilt from stored native chunks; sha256 of canonical JSON", "sha256": digest, "matches_recorded": true, "original_read": false}))
        }
        Some("external-reference-v1") => {
            let (raw, url) = crate::resolve::read_original(db, key).map_err(|d| fault("source_inaccessible", format!("original unavailable: {d}")))?;
            if format!("sha256:{}", sha_hex(&raw)) != version { return Err(fault("source_changed", "original no longer matches the admitted version")) }
            let obs = reparse(key, &raw, md["parser"].as_str())?;
            let digest = stable_digest(&obs);
            if Some(digest.as_str()) != md["stable_sha256"].as_str() { return Err(fault("corrupt_record", "re-parsed observation does not match the recorded stable digest")) }
            (obs, json!({"storage": "external-reference-v1", "method": "original read, version verified, re-parsed with the admission extractor; stable digest excludes process-local native_id",
                         "stable_sha256": digest, "matches_recorded": true, "original_read": true, "locator": url}))
        }
        _ => return Err(fault("corrupt_record", "unknown observation storage")),
    };
    let size = dump(&obs).len();
    let position = json!({"source": {"key": key, "version": version}, "unit": r[6], "span": if r[4].is_null() { J::Null } else { json!([r[4], r[5]]) }, "active": r[3]});
    if size > OBSERVATION_MAX_BYTES {
        return Ok(("partial", json!({"observation": null, "observation_id": oid, "verification": verification, "position": position, "observation_bytes": size,
            "coverage": {"complete": false, "limitations": [format!("observation is {size} bytes, above the {OBSERVATION_MAX_BYTES}-byte result bound; verified but not returned")]}})));
    }
    Ok(("completed", json!({"observation": obs, "observation_id": oid, "verification": verification, "position": position, "observation_bytes": size,
        "coverage": {"complete": true, "limitations": []},
        "use": "Compare the recorded position with the original through resolve_ladybug."})))
}

// ======================================================================== native_tree_query

/// native_tree_query_ladybug: a Tree-sitter query over the verified original of one admitted source.
/// A capture carries `id` only when that syntax node is itself an active position with the same span
/// (JITK's own scan records nodes). Otherwise, as for sources the bundle wrote, `positions` names the
/// smallest KP around it, labelled contains_evidence. Read-only.
pub fn native_tree_query(db: &Db, a: &J) -> Done {
    let id = a["id"].as_str().unwrap_or("");
    if !valid_id(id) { return Err(fault("invalid_identity", "malformed canonical id")) }
    let row = db.q("MATCH (n:JItem {id:$id}) WHERE n.active=true RETURN n.sourceKey,n.version", vec![("id", s(id))]).map_err(native)?;
    let Some(r) = row.first() else { return Err(fault("version_conflict", "select an active canonical KP in this scope")) };
    let (key, version) = (r[0].as_str().unwrap_or(""), r[1].as_str().unwrap_or(""));
    let (raw, _) = crate::resolve::read_original(db, key).map_err(|d| fault("source_inaccessible", format!("original unavailable: {d}")))?;
    if format!("sha256:{}", sha_hex(&raw)) != version { return Err(fault("source_changed", "original changed since admission; rescan it before the query")) }
    let limit = a["limit"].as_u64().unwrap_or(50) as usize;
    let mut found = jitk_extractor::tree_query(Path::new(key), &raw, a["query"].as_str().unwrap_or(""), limit)
        .map_err(|e| fault("native_tree_query_failed", e.to_string()))?;
    let unsupported = |code, message: &str| Err(Fault { code, message: message.into(), outcome: "unsupported" });
    match found["status"].as_str() {
        Some("ok") => {}
        Some("invalid_query") => return Err(fault("invalid_query", format!("the grammar of this source rejects the query: {}", found["detail"].as_str().unwrap_or("")))),
        Some("unsupported_predicate") => return unsupported("unsupported_predicate", "the query uses a predicate or property that only a host application defines"),
        _ => return unsupported("unsupported_source", "the selected source has no Tree-sitter tree"),
    }
    let source = json!({"authority": db.authority, "key": key, "version": version});
    let mut matches = found["matches"].take();
    let mut captures: Vec<&mut J> = matches.as_array_mut().into_iter().flatten().flat_map(|m| m["captures"].as_array_mut().into_iter().flatten()).collect();
    let mut ids = vec![];
    for c in &mut captures {
        let node = c.as_object_mut().and_then(|o| o.remove("node_index")).unwrap_or(J::Null);
        ids.push(crate::text::identity(&db.authority, key, version, c["kind"].as_str().unwrap_or(""), &format!("0/node/{node}")));
        let span = c.as_object_mut().and_then(|o| o.remove("byte_span")).unwrap_or(J::Null);
        let body = &raw[span[0].as_u64().unwrap_or(0) as usize..span[1].as_u64().unwrap_or(0) as usize];
        c["source"] = source.clone();
        c["currency"] = json!("exact");
        c["evidence"] = json!({"byte_span": span, "span_sha256": sha_hex(body)});
        match std::str::from_utf8(body) {
            Ok(t) if t.len() <= TREE_TEXT_BYTES => c["evidence"]["text"] = json!(t),
            Ok(_) => c["evidence"]["text_unavailable"] = json!("longer than the inline limit; resolve the position"),
            Err(_) => c["evidence"]["text_unavailable"] = json!("not UTF-8"),
        }
    }
    let known: HashMap<String, J> = db.q("MATCH (n:JItem) WHERE n.active=true AND n.id IN $ids RETURN n.id,n.startByte,n.endByte",
            vec![("ids", Value::List(LogicalType::String, ids.iter().map(|i| s(i)).collect()))]).map_err(native)?
        .into_iter().map(|r| (r[0].as_str().unwrap_or("").to_string(), json!([r[1], r[2]]))).collect();
    let (mut inside, mut hits) = (vec![], vec![]);
    for (n, c) in captures.iter_mut().enumerate() {
        if known.get(&ids[n]) == Some(&c["evidence"]["byte_span"]) { c["id"] = json!(ids[n]) } else { inside.push(n); hits.push((**c).clone()) }
    }
    if !hits.is_empty() {
        crate::ranked::map_positions(db, &mut hits)?;
        // Every span lies in the whole source, so its KP is the answer when nothing smaller holds it.
        let root = db.q("MATCH (n:JItem) WHERE n.active=true AND n.sourceKey=$k AND n.version=$v AND n.kind='source' RETURN n.id", vec![("k", s(key)), ("v", s(version))]).map_err(native)?;
        let whole = root.first().map(|r| json!({"id": r[0], "kind": "source", "byte_span": [0, raw.len()], "relation": "contains_evidence"}));
        for (n, h) in inside.into_iter().zip(hits) {
            let around = h["positions"].as_array().and_then(|p| p.iter().find(|p| p["relation"] == "contains_evidence")).cloned().or_else(|| whole.clone());
            captures[n]["positions"] = around.into_iter().collect();
        }
    }
    let returned = captures.len();
    let limitations: Vec<&str> = [("truncated", "match or capture limit reached"), ("match_limit_exceeded", "the query engine's own match limit was reached"),
        ("has_syntax_errors", "the source has syntax errors")].into_iter().filter(|(k, _)| found[*k] == json!(true)).map(|(_, m)| m).collect();
    Ok((if limitations.is_empty() { "completed" } else { "partial" }, json!({"results": matches, "source": source,
        "coverage": {"complete": limitations.is_empty(), "limitations": limitations, "returned_captures": returned, "basis": "one verified original, whole source"}})))
}

// ======================================================================== retrieval receipts and feedback

/// Retrieval operations that issue an owner-local receipt (retrieval_metrics.OPERATIONS).
pub const RECEIPT_OPS: &[&str] = &["search", "answer", "resolve", "get", "neighbors", "native_observation", "resonance_activate", "native_working_set"];
const MAX_RECEIPTS: usize = 4096;
const FEEDBACK: &[&str] = &["jitk_sufficient", "independent_verification", "external_fallback"];

struct Event { project: String, classification: String, feedback: Option<String> }

/// Bounded owner-process counters: operational facts, never knowledge or resonance.
#[derive(Default)]
#[allow(dead_code)]
struct Metrics { events: HashMap<String, Event>, order: VecDeque<String>, observed: HashMap<String, i64>, operations: HashMap<String, i64>, feedback: HashMap<String, i64>, started_at: String }

fn metrics() -> &'static Mutex<Metrics> { static M: OnceLock<Mutex<Metrics>> = OnceLock::new(); M.get_or_init(|| Mutex::new(Metrics { started_at: utc_now(), ..Default::default() })) }

/// What a retrieval actually returned (retrieval_metrics.classify): verified evidence, leads, or nothing.
fn classify(op: &str, outcome: &str, d: &J) -> &'static str {
    if !matches!(outcome, "completed" | "partial" | "no_op") { return "failed" }
    let rows_class = |rows: &[J]| if rows.iter().any(|r| r["currency"] == "exact" && r["evidence"]["text"].as_str().is_some_and(|t| !t.trim().is_empty())) { "verified_passage" } else if rows.is_empty() { "no_evidence" } else { "lead_only" };
    match op {
        "search" => rows_class(d["results"].as_array().map(Vec::as_slice).unwrap_or(&[])),
        "resolve" => if d["source"]["bytes_base64"].is_string() { "verified_source" } else { "no_evidence" },
        "native_observation" => if d["observation"].is_object() { "native_observation" } else { "no_evidence" },
        "answer" => match d["answer"]["kind"].as_str() {
            Some("list") => rows_class(d["answer"]["value"].as_array().map(Vec::as_slice).unwrap_or(&[])),
            Some("count") => if outcome == "completed" && !d["answer"]["value"].is_null() { "verified_answer" } else { "no_evidence" },
            Some("resolve") => if d["answer"]["value"]["bytes_base64"].is_string() { "verified_source" } else { "no_evidence" },
            _ => if d["answer"]["value"].is_null() { "no_evidence" } else { "lead_only" },
        },
        _ => if ["record", "edges", "results"].iter().any(|k| match &d[*k] { J::Null => false, J::Array(a) => !a.is_empty(), J::Object(o) => !o.is_empty(), _ => true }) { "lead_only" } else { "no_evidence" },
    }
}

/// Issue a receipt for a retrieval result (called by the MCP envelope for RECEIPT_OPS).
/// Returns the `retrieval_receipt` object to attach to the result data.
pub fn observe(project: &str, op: &str, outcome: &str, data: &J) -> Option<J> {
    if !RECEIPT_OPS.contains(&op) { return None }
    let id = random_hex16().ok()?;
    let class = classify(op, outcome, data);
    let mut m = metrics().lock().ok()?;
    *m.observed.entry(class.into()).or_insert(0) += 1;
    *m.operations.entry(op.into()).or_insert(0) += 1;
    m.events.insert(id.clone(), Event { project: project.into(), classification: class.into(), feedback: None });
    m.order.push_back(id.clone());
    while m.order.len() > MAX_RECEIPTS { if let Some(old) = m.order.pop_front() { m.events.remove(&old); } }
    Some(json!({"event_id": id, "classification": class, "observed_at": utc_now(),
        "report": "After using this result, report once via native_retrieval_feedback_ladybug: jitk_sufficient, independent_verification or external_fallback."}))
}

/// Counters for status (owner-local; unreported use is unknown, never inferred).
pub fn metrics_snapshot() -> J {
    let m = metrics().lock().unwrap();
    let total: i64 = m.observed.values().sum();
    let reported: i64 = m.feedback.values().sum();
    json!({"started_at": m.started_at, "retrieval_operations": total, "by_operation": m.operations, "returned": m.observed,
        "caller_reported": m.feedback, "reported": reported, "unreported": total - reported, "feedback_window": m.events.len(), "feedback_window_limit": MAX_RECEIPTS,
        "basis": "operation counts since this owner process started; feedback is caller-reported, never inferred"})
}

/// native_retrieval_feedback_ladybug: record the caller's actual use of one retrieval receipt.
pub fn feedback(db: &Db, a: &J) -> Done {
    let (eid, outcome) = (a["event_id"].as_str().unwrap_or(""), a["outcome"].as_str().unwrap_or(""));
    if !FEEDBACK.contains(&outcome) { return Err(fault("invalid_input", "outcome must be jitk_sufficient, independent_verification or external_fallback")) }
    let mut m = metrics().lock().unwrap();
    let Some(ev) = m.events.get_mut(eid) else { return Err(fault("unknown_retrieval_receipt", "no receipt with this event_id in this owner's bounded window (expired, restarted or never issued)")) };
    if ev.project != db.authority { return Err(fault("invalid_scope", "this receipt was issued for another project")) }
    if let Some(prior) = &ev.feedback {
        if prior != outcome { return Err(fault("conflicting_retrieval_feedback", format!("this receipt was already reported as {prior}"))) }
        return Ok(("no_op", json!({"receipt": {"event_id": eid, "outcome": outcome, "classification": ev.classification, "recorded": false, "status": "already_reported"}})));
    }
    // A caller may report recovery after any retrieval, but cannot call failed/empty data sufficient.
    if outcome == "jitk_sufficient" && matches!(ev.classification.as_str(), "failed" | "no_evidence") {
        return Err(fault("no_returned_evidence", "this retrieval returned no evidence, so it cannot have been sufficient"))
    }
    ev.feedback = Some(outcome.into());
    let class = ev.classification.clone();
    *m.feedback.entry(outcome.into()).or_insert(0) += 1;
    Ok(("completed", json!({"receipt": {"event_id": eid, "outcome": outcome, "classification": class, "recorded": true, "status": "recorded"},
        "effect": "owner-local operational counter; no knowledge write"})))
}

// ======================================================================== rescan

/// Focus Scan, stage 1: admit the selected fresh or changed sources through the scanner -> emitter ->
/// writer that scan uses. `focus_scan` completes the selection after the writer is released.
/// Findings on superseded positions stay as history and are reported unresolved, never rebound
/// by guess ("otherwise retain history and flag unresolved").
pub fn rescan(db: &Db, a: &J) -> Done {
    let receipts: Vec<(String, String)> = db.q("MATCH (r:JReceipt) RETURN r.sourceKey, r.version", vec![]).map_err(native)?
        .into_iter().filter_map(|r| Some((r[0].as_str()?.to_string(), r[1].as_str()?.to_string()))).collect();
    writable(db, "rescan")?;
    // mcp-operations.md "Scan and Rescan": an omitted selection must not silently become the whole domain.
    let Some(selections) = a["sources"].as_array().map(|x| x.iter().filter_map(|v| v.as_str().map(str::to_string)).collect::<Vec<_>>()) else {
        return Err(fault("invalid_input", "rescan (Focus Scan) needs an explicit selection in `sources`: the documents or code section to finish now. [\".\"] selects the whole domain and can take a substantial time; use scan for bulk admission"))
    };
    // Fresh locators and existing selections share the native admission path.
    let root = db.config("scope").map_err(native)?.and_then(|s| s["root"].as_str().map(PathBuf::from));
    let mut selected: Vec<&String> = vec![];
    let mut local_sel: Vec<String> = vec![];
    let mut absent: Vec<J> = vec![];
    let mut remote: Vec<String> = vec![];
    let mut by_mode: std::collections::BTreeMap<String, Vec<String>> = Default::default();
    for sel in &selections {
        // A remote selection can name a fresh locator or an existing registered key.
        let explicit_remote = crate::resolve::is_remote(sel);
        let sel_key = if explicit_remote { crate::text::remote_key(sel).unwrap_or_else(|| sel.clone()) } else { sel.clone() };
        if explicit_remote || sel_key.starts_with("remote/") {
            let hit: Vec<&String> = receipts.iter().map(|x| &x.0).filter(|k| **k == sel_key).collect();
            if explicit_remote && hit.is_empty() && db.config(&format!("remote:{sel_key}")).map_err(native)?.is_none() {
                // The existing remote scanner performs access, registration and mode checks.
                by_mode.entry(a["source_mode"].as_str().unwrap_or("ingest").to_string()).or_default().push(sel.clone());
            } else {
                remote.push(sel_key);
            }
            selected.extend(hit);
            continue;
        }
        let sel = sel.strip_prefix("file://").unwrap_or(sel);
        let rel = match (&root, Path::new(sel).is_absolute()) {
            (Some(r), true) => Path::new(sel).strip_prefix(r).map(|p| p.to_string_lossy().replace('\\', "/")).map_err(|_| fault("invalid_scope", format!("Source escapes bound project: {sel} is outside this database's source root {}; rescan selects admitted sources under that root", r.display())))?,
            _ => sel.trim_end_matches('/').to_string(),
        };
        let hit: Vec<&String> = receipts.iter().map(|x| &x.0).filter(|k| rel == "." || rel.is_empty() || **k == rel || k.starts_with(&format!("{rel}/"))).collect();
        // An empty receipt match is a fresh local selection, not a reason to refuse it.
        selected.extend(hit);
        // One absent target is its own failure; the others continue.
        if root.as_ref().is_some_and(|r| !r.join(&rel).exists()) { absent.push(json!({"key": rel, "status": "failed", "error": "source_inaccessible: selected source is absent"})) }
        else { local_sel.push(sel.to_string()) }
    }
    if absent.len() == selections.len() { return Err(fault("source_inaccessible", "Selected source is absent")) }
    let before: HashMap<String, String> = receipts.iter().cloned().collect();
    // Local selections: the local scanner. Remote: each admitted remote source re-acquired from its
    // registered locator in its registered mode (remote:<key> = {url, mode}) through the same
    // remote admission path as scan_ladybug; a source needing a login is handed to the human and
    // the others continue.
    remote.extend(selected.iter().filter(|k| k.starts_with("remote/")).map(|k| k.to_string()));
    remote.sort();
    remote.dedup();
    let (mut outcome, mut data) = if local_sel.is_empty() { ("no_op", json!({"receipt": {"emitted": 0, "admitted": 0, "sources_completed": 0, "failures": [], "sources": [], "changed": 0, "unchanged": 0, "removed": 0, "completion": true, "observed_links": 0}})) }
        else { let mut la = a.clone(); la["sources"] = json!(local_sel); crate::admit::scan(db, &la)? };
    if !absent.is_empty() {
        data["receipt"]["completion"] = json!(false);
        data["receipt"]["failures"].as_array_mut().unwrap().extend(absent);
        if matches!(outcome, "completed" | "no_op") { outcome = "partial" }
    }
    for k in &remote {
        match db.config(&format!("remote:{k}")).map_err(native)? {
            Some(m) => by_mode.entry(m["mode"].as_str().unwrap_or("ingest").to_string()).or_default().push(m["url"].as_str().unwrap_or("").to_string()),
            None => data["receipt"]["failures"].as_array_mut().unwrap().push(json!({"key": k, "status": "failed", "error": "remote source has no registered locator; re-admit it with scan_ladybug"})),
        }
    }
    // An unknown write outcome in any group makes the rescan unknown (reconcile before retry).
    let rank = |o: &str| match o { "unknown" => 5, "failed" => 4, "blocked" => 3, "partial" => 2, "completed" => 1, _ => 0 };
    for (mode, urls) in by_mode {
        let (o, d) = match crate::remote::scan(db, &json!({"source_mode": mode}), &urls) {
            Ok(x) => x,
            Err(f) => (f.outcome, json!({"receipt": {"failures": urls.iter().map(|u| json!({"url": u, "status": if f.outcome == "unknown" { "unknown" } else { "failed" }, "error": format!("{}: {}", f.code, f.message)})).collect::<Vec<_>>()}})),
        };
        let (rc, r) = (data["receipt"].as_object_mut().unwrap(), &d["receipt"]);
        for k in ["sources", "failures", "login_required"] {
            let mut v = rc.get(k).and_then(J::as_array).cloned().unwrap_or_default();
            v.extend(r[k].as_array().cloned().unwrap_or_default());
            rc.insert(k.into(), json!(v));
        }
        for k in ["emitted", "admitted", "sources_completed", "changed", "unchanged"] {
            let n = rc.get(k).and_then(J::as_i64).unwrap_or(0) + r[k].as_i64().unwrap_or(0);
            rc.insert(k.into(), json!(n));
        }
        if r["completion"] == false { rc.insert("completion".into(), json!(false)); }
        // Mixed results across groups: some work done and some not is partial, never a silent success.
        outcome = if rank(o) > rank(outcome) { if (o == "failed" || o == "blocked") && rank(outcome) >= 1 { "partial" } else { o } }
                  else if (outcome == "failed" || outcome == "blocked") && rank(o) >= 1 { "partial" } else { outcome };
    }
    if !data["receipt"]["failures"].as_array().is_none_or(|f| f.is_empty()) && outcome == "completed" { outcome = "partial" }
    // Sources whose version changed: positions with intelligence findings (touch >= 2) on the
    // superseded version are history; report them unresolved for explicit reconciliation.
    // Start from scan's own notes (accepted relations whose endpoint was retired), then add
    // superseded positions that carried intelligence findings. Those come from each admission's
    // own transaction (admit::Admitted.superseded, read before its writes), not from a read-back
    // after the native acknowledgement (native-ingestion.md:48).
    let mut unresolved: Vec<J> = data["receipt"]["unresolved_findings"].as_array().cloned().unwrap_or_default();
    let mut superseded: Vec<J> = data["receipt"]["sources"].as_array().into_iter().flatten()
        .filter(|r| r["status"] == "admitted" && before.contains_key(r["key"].as_str().unwrap_or("")))
        .flat_map(|r| r["superseded_findings"].as_array().cloned().unwrap_or_default())
        .filter(|x| before.get(x["source_key"].as_str().unwrap_or("")).map(String::as_str) == x["superseded_version"].as_str()).collect();
    superseded.sort_by(|a, b| a["id"].as_str().cmp(&b["id"].as_str()));
    for mut x in superseded {
        x["status"] = json!("unresolved");
        x["action"] = json!("Re-submit the finding against the new position through enrich_ladybug after verifying it still holds.");
        unresolved.push(x);
    }
    // A previously admitted local source that is no longer readable is reported, never silently
    // skipped or erased: its recorded knowledge is retained (spec §4: a missing source is not missing
    // knowledge; lifecycle.md:130: read failures remain visible) for maintenance or an explicit reset.
    let seen: std::collections::HashSet<&str> = data["receipt"]["sources"].as_array().into_iter().flatten().filter_map(|r| r["key"].as_str()).collect();
    let mut missing: Vec<String> = selected.iter().filter(|k| !k.starts_with("remote/") && !seen.contains(k.as_str()))
        .filter(|k| root.as_ref().is_none_or(|r| !r.join(k.as_str()).is_file())).map(|k| k.to_string()).collect();
    missing.sort(); missing.dedup();
    for k in &missing {
        unresolved.push(json!({"source_key": k, "status": "source_inaccessible", "records": "retained (not removed)",
            "action": "Restore the file to re-verify it. Resets refuse while this original is missing, so its knowledge stays; search hits for it stay marked unverified and resolve reports source_inaccessible."}));
    }
    let rc = data["receipt"].as_object_mut().ok_or_else(|| fault("native_error", "scan receipt missing"))?;
    rc.insert("missing_sources".into(), json!(missing));
    rc.insert("unresolved_findings".into(), json!(unresolved));
    rc.insert("previously_admitted".into(), json!(before.len()));
    // Same outcome rule as scan (see admit::scan): unreconciled accepted findings make it partial.
    let outcome = if !unresolved.is_empty() && matches!(outcome, "completed" | "no_op") { "partial" } else { outcome };
    rc.insert("admission_outcome".into(), json!(outcome));
    Ok((outcome, data))
}

/// Focus Scan, stages 2 to 4, for the sources stage 1 admitted or found current: await Touch 1, then
/// backend maintenance, both over that selection only, then verify it (lifecycle.md, "Scan and Rescan").
/// Each stage reports its own outcome; the whole is completed only when every stage and target is.
/// The writer is taken per stage, so other intake can continue between them.
pub fn focus_scan(db: &Db, admission: &'static str, mut data: J) -> (&'static str, J) {
    let keys: Vec<String> = data["receipt"]["sources"].as_array().into_iter().flatten()
        .filter(|r| r["status"] == "admitted" || r["status"] == "unchanged").filter_map(|r| r["key"].as_str().map(str::to_string)).collect();
    let not_started = || json!({"state": "not_started", "reason": if keys.is_empty() { "no selected source is admitted" } else { "a stop was requested" }});
    let go = || !keys.is_empty() && !crate::touch1::stopping();
    let failed = |f: Fault| json!({"state": f.outcome, "code": f.code, "message": f.message});
    let touch_1 = if go() { crate::touch1::complete(db, Some(&keys), |_, _, _| ()) } else { not_started() };
    let maintenance = if go() {
        let _w = crate::touch1::writer();
        match crate::maintain::maintain_sources(db, &json!({"scope": {"project": db.authority}, "apply": true}), Some(&keys)) {
            Ok((o, d)) => json!({"state": if d["findings"].as_array().is_some_and(|f| !f.is_empty()) { "partial" } else { o }, "repairs": d["repairs"], "remaining_findings": d["findings"], "health": d["health"]}),
            Err(f) => failed(f),
        }
    } else { not_started() };
    let verification = if go() {
        let mut rows = vec![];
        for key in &keys {
            if crate::touch1::stopping() { rows.push(json!({"key": key, "valid": J::Null, "state": "not_started"})); continue }
            let checked = db.q("MATCH (n:JItem) WHERE n.sourceKey=$k AND n.active=true RETURN n.id ORDER BY n.id", vec![("k", s(key))]).map_err(native)
                .and_then(|r| { let ids: Vec<String> = r.into_iter().filter_map(|r| r[0].as_str().map(str::to_string)).collect(); crate::maintain::verify_ids(db, &ids).map(|(_, d)| (ids.len(), d)) });
            rows.push(match checked {
                Ok((n, d)) => json!({"key": key, "valid": d["valid"], "positions": n, "findings": d["findings"], "limitations": d["coverage"]["limitations"]}),
                Err(f) => { let mut r = failed(f); r["key"] = json!(key); r["valid"] = J::Null; r }
            });
        }
        json!({"state": if rows.iter().all(|r| r["valid"] == true) { "completed" } else { "partial" }, "sources": rows})
    } else { not_started() };
    let states = [touch_1["state"].as_str().unwrap_or(""), maintenance["state"].as_str().unwrap_or(""), verification["state"].as_str().unwrap_or("")];
    let outcome = if admission == "unknown" || states.contains(&"unknown") { "unknown" }
        else if keys.is_empty() { admission }
        else if !matches!(admission, "completed" | "no_op") || states.iter().any(|x| !matches!(*x, "completed" | "no_op")) { "partial" }
        else if admission == "no_op" && states[0] == "no_op" && states[1] == "no_op" { "no_op" } else { "completed" };
    let done = matches!(outcome, "completed" | "no_op");
    if let Some(rc) = data["receipt"].as_object_mut() {
        rc.insert("completion".into(), json!(done));
        rc.insert("focus_scan".into(), json!({"state": if done { "complete" } else if outcome == "unknown" { "unknown" } else { "incomplete" }, "cancelled": crate::touch1::stopping(), "selection": keys,
            "admission": {"state": admission}, "touch_1": touch_1, "maintenance": maintenance, "verification": verification}));
    }
    (outcome, data)
}

// ======================================================================== enrich (intelligence)

/// Fault with a specific outcome (frozen records are blocked, not failed).
fn blocked(code: &'static str, msg: impl Into<String>) -> Fault { Fault { code, message: msg.into(), outcome: "blocked" } }

/// Physical JEdge row values for a relation (compact_record.pack_edge): edgeKey = sha256 of the
/// canonical relation; finding references live in the finding, flagged on the edge.
fn edge_row(e: &J) -> Value {
    let ev = &e["evidence"];
    let mut details = Map::new();
    let mut kept = Map::new();
    for (k, v) in ev.as_object().into_iter().flatten() { if !matches!(k.as_str(), "child_key" | "source_version" | "references") { kept.insert(k.clone(), v.clone()); } }
    details.insert("evidence".into(), J::Object(kept));
    if ev.get("references").is_some() { details.insert("references_from_finding".into(), json!(true)); }
    let opt = |v: &J| v.as_str().map(s).unwrap_or(Value::Null(LogicalType::String));
    Value::Struct(vec![("source".into(), opt(&e["subject"])), ("target".into(), opt(&e["target"])), ("edgeKey".into(), s(&sha(e))),
        ("predicate".into(), opt(&e["predicate"])), ("origin".into(), opt(&e["origin"])), ("qualification".into(), opt(&e["qualification"])),
        ("sourceVersion".into(), opt(&ev["source_version"])), ("data".into(), value_list(encode(&J::Object(details), None)))])
}

/// Writes accepted-discovery relations: the one encoder for both enrichment and rebinding.
pub(crate) fn write_accepted(tx: &crate::db::Tx, edges: &[J]) -> Result<(), String> {
    let edge_type = LogicalType::Struct { fields: vec![("source".into(), LogicalType::String), ("target".into(), LogicalType::String), ("edgeKey".into(), LogicalType::String),
        ("predicate".into(), LogicalType::String), ("origin".into(), LogicalType::String), ("qualification".into(), LogicalType::String), ("sourceVersion".into(), LogicalType::String),
        ("data".into(), match value_list(vec![]) { Value::List(c, _) => LogicalType::List { child_type: Box::new(c) }, _ => unreachable!() })] };
    let rows = Value::List(edge_type, edges.iter().map(edge_row).collect());
    tx.q("UNWIND $rows AS r MATCH (a:JItem {id:r.source}),(b:JItem {id:r.target}) MERGE (a)-[e:JEdge {edgeKey:r.edgeKey}]->(b) SET e.predicate=r.predicate, e.origin=r.origin, e.qualification=r.qualification, e.sourceVersion=r.sourceVersion, e.data=r.data",
        vec![("rows", rows)]).map(|_| ())
}

/// enrich_ladybug: accept one qualified intelligence delta for a current KP (core/lifecycle.md
/// "Intelligence enrichment call"). The server never calls an LLM; it checks identity/version,
/// evidence (each quote must occur in the verified original span), qualification, duplicates and
/// the touch budget, then commits the finding, its evidence-backed links and exactly one
/// intelligence touch atomically. Retries, no-ops and failures never increment.
pub fn enrich(db: &Db, a: &J) -> Done {
    let (target, delta, evidence) = (&a["target"], &a["delta"], a["evidence"].as_array().cloned().unwrap_or_default());
    let id = target["id"].as_str().unwrap_or("");
    let expected = target["expected_source_version"].as_str().unwrap_or("");
    let category = delta["category"].as_str().unwrap_or("");
    let explanation = delta["explanation"].as_str().unwrap_or("").trim();
    if !valid_id(id) { return Err(fault("invalid_identity", "target.id is not a canonical id")) }
    if !matches!(category, "discovery" | "critical_insight" | "investigation") { return Err(fault("unqualified_relation", "delta.category must be discovery, critical_insight or investigation")) }
    if explanation.is_empty() { return Err(fault("unqualified_relation", "delta.explanation must carry human-readable knowledge")) }
    let rels = delta["relationships"].as_array().cloned().unwrap_or_default();
    // A bare question/proposal is not accepted knowledge (lifecycle: "a bare proposal/question alone
    // is not a qualified accepted factual relationship or automatic touch increment").
    let substance = delta.get("facts").is_some_and(|f| f.as_array().is_some_and(|x| !x.is_empty())) || delta.get("investigation").is_some_and(|i| i.as_object().is_some_and(|x| !x.is_empty()));
    if explanation.ends_with('?') && !substance { return Err(fault("unqualified_relation", "a bare question is not accepted knowledge; add investigation evidence or facts")) }
    // Investigations distinguish open questions from findings: proposed relationships are not admitted as facts.
    if category == "investigation" && !rels.is_empty() { return Err(fault("unqualified_relation", "an investigation cannot admit relationships as facts; submit them as a discovery once established")) }
    if evidence.is_empty() { return Err(fault("unqualified_relation", "at least one evidence reference is required")) }

    // Current identity and version of the target.
    let row = db.q("MATCH (n:JItem {id:$id}) RETURN n.active,n.version,n.touch,n.deterministicAssessment,n.record,n.authorHash", vec![("id", s(id))]).map_err(native)?;
    let Some(t) = row.first().cloned() else { return Err(fault("invalid_identity", "unknown_id")) };
    if t[0].as_bool() != Some(true) || t[1].as_str() != Some(expected) { return Err(fault("version_conflict", "target is not current at expected_source_version; resolve the current position and resubmit")) }

    // Evidence: current ids, qualified, and every quote verbatim in the verified original span.
    let mut refs: Vec<J> = vec![];
    let mut versions: HashMap<String, String> = HashMap::new();
    for e in &evidence {
        let (eid, quote, qual) = (e["id"].as_str().unwrap_or(""), e["quote"].as_str().unwrap_or(""), e["qualification"].as_str().unwrap_or(""));
        if quote.trim().is_empty() || qual.trim().is_empty() { return Err(fault("unqualified_relation", "each evidence reference needs a quote and a qualification")) }
        let (_, src) = crate::resolve::resolve(db, &json!({"id": eid}))?;
        let current = db.q("MATCH (n:JItem {id:$id}) RETURN n.active, n.version", vec![("id", s(eid))]).map_err(native)?;
        if current.first().and_then(|r| r[0].as_bool()) != Some(true) { return Err(fault("version_conflict", format!("evidence {eid} is not current"))) }
        if !src["source"]["text"].as_str().unwrap_or("").contains(quote) { return Err(fault("unqualified_relation", format!("the quote does not occur in the verified original span of {eid}"))) }
        versions.insert(eid.into(), current[0][1].as_str().unwrap_or("").into());
        refs.push(json!({"id": eid, "qualification": qual, "quote": quote}));
    }
    let evidence_ids: Vec<&str> = refs.iter().filter_map(|r| r["id"].as_str()).collect();
    for r in &rels {
        if r["subject"].as_str() != Some(id) { return Err(fault("unqualified_relation", "relationship subject must be the target id")) }
        let tgt = r["target"].as_str().unwrap_or("");
        if !evidence_ids.contains(&tgt) { return Err(fault("unqualified_relation", "relationship target must be one of the evidence references (evidence-backed)")) }
    }

    // Operation identity is bound here: the explicit request_id, else the digest of the request.
    let op_id = a["request_id"].as_str().map(str::to_string)
        .unwrap_or_else(|| sha(&json!({"target": target, "delta": delta, "evidence": evidence})));
    let actor = std::env::var("JITK_ACTOR").unwrap_or_else(|_| "local-process".into());
    let mut f = json!({"evidence_quote": refs[0]["quote"], "category": category, "explanation": explanation, "evidence_id": refs[0]["id"],
        "operation_id": op_id, "qualification": refs[0]["qualification"], "actor": actor});
    if refs.len() > 1 { f["evidence_refs"] = json!(refs) }
    let structured: Map<String, J> = ["facts", "relationships", "investigation"].iter().filter_map(|k| delta.get(*k).map(|v| (k.to_string(), v.clone()))).collect();
    if !structured.is_empty() { f["structured_delta"] = J::Object(structured) }

    // Recorded record: findings and relation keys.
    let mut rec = if t[4].is_null() { json!({"proximity": {"status": "unknown"}, "findings": [], "relation_keys": []}) }
        else { crate::values::decode(&t[4], None).map_err(|e| fault("corrupt_record", e))? };
    let findings = rec["findings"].as_array().cloned().unwrap_or_default();
    let comparable = |x: &J| { let mut m = x.as_object().cloned().unwrap_or_default(); for k in ["operation_id", "status", "actor", "binding_history"] { m.remove(k); } J::Object(m) };
    for x in &findings {
        let same_op = x["operation_id"].as_str() == Some(op_id.as_str());
        let same_claim = x["explanation"] == f["explanation"] && x["evidence_id"] == f["evidence_id"];
        if same_op || same_claim {
            if comparable(x) != comparable(&f) { return Err(fault("duplicate_conflict", "a different finding already exists for this operation or claim")) }
            return Ok(("no_op", json!({"receipt": {"status": "no_op", "id": id, "touch": t[2], "operation_id": x["operation_id"], "evidence": evidence_ids,
                "visibility": {"record": "already readable via get_ladybug"}, "reason": "identical finding already accepted"}})));
        }
    }

    // Touch budget: deterministic stage first, intelligence touches 2 and 3, then freeze.
    let mut touch = t[2].as_i64().unwrap_or(0);
    let mut deterministic_first = J::Null;
    if touch == 0 && t[3].is_null() {
        writable(db, "enrich")?;
        let (o, d) = crate::enrich::enrich_deterministic(db, &json!({"ids": [id], "scope": a["scope"]}))?;
        deterministic_first = json!({"outcome": o, "receipt": d.get("receipt").cloned().unwrap_or(d.clone())});
        let again = db.q("MATCH (n:JItem {id:$id}) RETURN n.touch,n.deterministicAssessment,n.record,n.authorHash", vec![("id", s(id))]).map_err(native)?;
        let g = again.first().ok_or_else(|| fault("invalid_identity", "unknown_id"))?;
        if g[1].is_null() { return Err(fault("incomplete_native_payload", "deterministic enrichment could not assess this position; intelligence enrichment needs it first")) }
        touch = g[0].as_i64().unwrap_or(0);
        if !g[2].is_null() { rec = crate::values::decode(&g[2], None).map_err(|e| fault("corrupt_record", e))? }
    }
    if touch >= 3 { return Err(blocked("frozen", "touch 3 reached: the payload is frozen; grow outward through a new knowledge position and supported links")) }
    let new_touch = (touch + 1).max(2);

    // Accepted links: derived_from each evidence ref, plus the delta's evidence-backed relationships.
    let mut edges: Vec<J> = refs.iter().map(|r| json!({"subject": id, "target": r["id"], "predicate": "derived_from", "origin": "accepted-discovery",
        "qualification": r["qualification"], "evidence": {"source_version": expected, "reference_version": versions[r["id"].as_str().unwrap_or("")], "operation_id": op_id}})).collect();
    for r in &rels {
        let tg = r["target"].as_str().unwrap_or("");
        edges.push(json!({"subject": id, "target": tg, "predicate": r["predicate"], "origin": "accepted-discovery", "qualification": r["qualification"],
            "evidence": {"source_version": expected, "reference_version": versions[tg], "operation_id": op_id, "references": refs}}));
    }
    let mut new_findings = findings.clone();
    new_findings.push(f.clone());
    rec["findings"] = json!(new_findings);
    let mut keys: Vec<J> = rec["relation_keys"].as_array().cloned().unwrap_or_default();
    for e in &edges { let k = json!(sha(e)); if !keys.contains(&k) { keys.push(k) } }
    rec["relation_keys"] = json!(keys);
    let author = t[5].as_str().unwrap_or("").to_string();
    let machine = sha(&json!(new_findings));
    let logical = sha(&json!([author, machine]));

    // One transaction: record, hashes, touch and links commit together or not at all.
    let tx = db.begin().map_err(native)?;
    let ro = |e: String| if e.to_lowercase().contains("read") && e.to_lowercase().contains("only") { fault("read_only", format!("enrich requires a writable database: {e}")) } else { native(e) };
    let updated = tx.q("MATCH (n:JItem {id:$id}) WHERE n.active=true AND n.version=$v AND n.touch=$t SET n.record=$r, n.machineHash=$m, n.logicalHash=$l, n.touch=$nt RETURN n.id",
        vec![("id", s(id)), ("v", s(expected)), ("t", Value::Int32(t[2].as_i64().unwrap_or(0).max(touch) as i32)), ("r", value_list(encode(&rec, None))),
             ("m", s(&machine)), ("l", s(&logical)), ("nt", Value::Int32(new_touch as i32))]).map_err(ro)?;
    if updated.is_empty() { return Err(fault("version_conflict", "the target changed while the delta was being validated; nothing was written")) }
    write_accepted(&tx, &edges).map_err(ro)?;
    tx.commit().map_err(|e| crate::ops::write_fault("commit", e))?;

    // Affected deterministic access refreshes immediately, without a further touch.
    let refresh = crate::enrich::enrich_deterministic(db, &json!({"ids": [id], "scope": a["scope"]}))
        .map(|(o, d)| json!({"outcome": o, "receipt": d.get("receipt").cloned().unwrap_or(d)})).unwrap_or_else(|e| json!({"outcome": e.outcome, "error": {"code": e.code, "message": e.message}}));
    // The finding is committed either way; a refresh that did not complete leaves the profile
    // binding stale, so the call reports partial rather than claiming current derived access.
    let outcome = if refresh["outcome"] == "completed" || refresh["outcome"] == "no_op" { "completed" } else { "partial" };
    Ok((outcome, json!({"receipt": {"status": "accepted", "id": id, "touch": new_touch, "operation_id": op_id, "category": category, "evidence": evidence_ids,
        "links": edges.iter().map(|e| json!({"predicate": e["predicate"], "target": e["target"], "edge_key": sha(e)})).collect::<Vec<_>>(),
        "visibility": {"record": "readable now via get_ladybug (findings)", "links": "traversable now via neighbors_ladybug"},
        "deterministic_first": deterministic_first, "deterministic_refresh": refresh}})))
}

// ======================================================================== register_database

/// MCP client configuration files (live registrations are read from these).
fn client_file(client: &str) -> PathBuf {
    let home = PathBuf::from(std::env::var("HOME").unwrap_or_default());
    match client { "codex" => home.join(".codex/config.toml"), "claude" => home.join(".claude.json"), _ => home.join(".gemini/config/mcp_config.json") }
}

/// native_register_database_ladybug: register an existing managed database with an MCP client under its
/// exact filename stem. Never creates a database, never replaces an existing entry of that name,
/// and never changes the default binding. The client must be restarted to load it.
pub fn register_database(a: &J) -> Done {
    let (name, client) = (a["name"].as_str().unwrap_or(""), a["client"].as_str().unwrap_or(""));
    if a["confirm"] != json!(true) { return Err(fault("confirmation_required", "registration changes the client's configuration; set confirm:true to proceed")) }
    if !matches!(client, "codex" | "claude" | "antigravity") { return Err(fault("invalid_input", "client must be codex, claude or antigravity")) }
    if !crate::workspace::valid_name(name) { return Err(fault("invalid_input", "name must be a managed database name: letters, digits, '-' or '_'")) }
    let home = crate::workspace::home();
    let path = home.join("databases").join(name).join(format!("{name}.lbdb"));
    let path = if path.is_file() { path } else { home.join(format!("{name}.lbdb")) };
    if !path.is_file() || std::fs::symlink_metadata(&path).map(|m| m.file_type().is_symlink()).unwrap_or(true) {
        return Err(fault("invalid_input", "no managed database with this name; create it first with native_create_database_ladybug"))
    }
    let mut magic = [0u8; 4];
    use std::io::Read;
    if std::fs::File::open(&path).and_then(|mut f| f.read_exact(&mut magic)).is_err() || &magic != b"LBUG" { return Err(fault("corrupt_record", "file is not a native Ladybug database")) }
    let binary = home.join("bin/jitk-ladybug");
    if !binary.is_file() { return Err(blocked("binary_unavailable", "the jitk-ladybug binary is not installed under JITK_HOME/bin; install Ladybug first")) }
    let mut env: Vec<(String, String)> = vec![("JITK_HOME".into(), home.display().to_string()), ("JITK_DB".into(), path.display().to_string())];
    for k in ["JITK_MCP_WORKSPACE", "JITK_PDFIUM_LIB", "JITK_LADYBUG_REMOTE_HOSTS", "JITK_LADYBUG_MODEL_PATH", "JITK_LADYBUG_MODEL_DIGEST"] { if let Ok(v) = std::env::var(k) { env.push((k.into(), v)) } }
    let file = client_file(client);
    match client {
        "antigravity" => {
            let dir = file.parent().ok_or_else(|| native("config path".into()))?;
            if !dir.is_dir() { return Err(blocked("client_unavailable", "Antigravity configuration folder not found; start Antigravity once first")) }
            let mut config: J = if file.exists() { serde_json::from_str(&std::fs::read_to_string(&file).map_err(|e| native(e.to_string()))?).map_err(|_| fault("corrupt_record", "existing Antigravity configuration is not valid JSON; not changed"))? } else { json!({}) };
            let servers = config.as_object_mut().ok_or_else(|| fault("corrupt_record", "configuration is not a JSON object; not changed"))?
                .entry("mcpServers").or_insert_with(|| json!({}));
            if servers.get(name).is_some() { return Err(fault("duplicate_conflict", "a connection with this name is already registered; existing configuration preserved")) }
            servers[name] = json!({"command": binary.display().to_string(), "args": [], "env": env.iter().map(|(k, v)| (k.clone(), json!(v))).collect::<Map<String, J>>()});
            // Write atomically: a temp file in the same folder, then rename.
            let tmp = file.with_extension("json.jitk-tmp");
            std::fs::write(&tmp, serde_json::to_string_pretty(&config).unwrap_or_default() + "\n").map_err(|e| native(e.to_string()))?;
            std::fs::rename(&tmp, &file).map_err(|e| native(e.to_string()))?;
        }
        _ => {
            // Claude Code and Codex own their configuration format: use their own CLI.
            let cmd = if client == "claude" { "claude" } else { "codex" };
            let Some(exe) = std::env::var_os("PATH").and_then(|p| std::env::split_paths(&p).map(|d| d.join(cmd)).find(|c| c.is_file())) else {
                return Err(blocked("client_unavailable", format!("{cmd} is not installed or not on PATH")))
            };
            let exists = std::process::Command::new(&exe).args(["mcp", "get", name]).output().map(|o| o.status.success()).unwrap_or(false);
            if exists { return Err(fault("duplicate_conflict", "a connection with this name is already registered; existing configuration preserved")) }
            let mut args: Vec<String> = if client == "claude" { vec!["mcp".into(), "add".into(), "--scope".into(), "user".into(), "--transport".into(), "stdio".into(), name.into()] } else { vec!["mcp".into(), "add".into(), name.into()] };
            for (k, v) in &env { args.push(if client == "claude" { "-e".into() } else { "--env".into() }); args.push(format!("{k}={v}")); }
            args.push("--".into()); args.push(binary.display().to_string());
            let out = std::process::Command::new(&exe).args(&args).output().map_err(|e| native(e.to_string()))?;
            if !out.status.success() { return Err(fault("native_error", format!("client registration failed: {}", String::from_utf8_lossy(&out.stderr).trim()))) }
        }
    }
    Ok(("completed", json!({"receipt": {"name": name, "database": path.display().to_string(), "client": client, "registered": true, "configuration": file.display().to_string(),
        "next": format!("Restart {client} to load the new {name} connection.")}})))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Writes refuse a read-only open with a typed error, and nothing changes. Runs only against a
    /// disposable database copy named by TOOLS_RO_DB (never a live database).
    #[test]
    fn read_only_refusals() {
        let Ok(p) = std::env::var("TOOLS_RO_DB") else { return };
        let db = Db::open(Path::new(&p), false, true).expect("open read-only");
        let before = db.q("MATCH (n:JItem) RETURN sum(n.touch), count(n.deterministicAssessment), count(n)", vec![]).unwrap();
        let e = rescan(&db, &json!({"scope": {"project": db.authority}})).unwrap_err();
        assert_eq!(e.code, "read_only", "{}", e.message);
        let target = db.q("MATCH (n:JItem) WHERE n.active=true AND n.kind='source' AND n.sourceKey='guide.md' RETURN n.id, n.version", vec![]).unwrap();
        let evid = db.q("MATCH (n:JItem) WHERE n.active=true AND n.kind='source' AND n.sourceKey='tool.py' RETURN n.id", vec![]).unwrap();
        let a = json!({"target": {"id": target[0][0], "expected_source_version": target[0][1]}, "delta": {"category": "discovery", "explanation": "tool.py defines a function."},
                       "evidence": [{"id": evid[0][0], "quote": "def", "qualification": "function keyword"}]});
        let e = enrich(&db, &a).unwrap_err();
        assert_eq!(e.code, "read_only", "{}", e.message);
        assert_eq!(before, db.q("MATCH (n:JItem) RETURN sum(n.touch), count(n.deterministicAssessment), count(n)", vec![]).unwrap());
    }

    #[test]
    fn skill_digest_chains_prerequisite() {
        let m = skill_manifest(false);
        assert_eq!(m[0]["name"], "jitk");
        assert_eq!(m[1]["requires"], json!(["jitk"]));
        let joined: String = std::iter::once(m[0]["digest"].as_str().unwrap().to_string())
            .chain(m[1]["files"].as_array().unwrap().iter().map(|f| f["sha256"].as_str().unwrap().to_string())).collect();
        assert_eq!(m[1]["digest"].as_str().unwrap(), sha_hex(joined.as_bytes()));
    }
}
