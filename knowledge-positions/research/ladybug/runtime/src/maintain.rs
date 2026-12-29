//! What admission needs when a source changes: added columns, and positions of replaced versions
//! retired with their findings carried where the unit is verifiably the same (core/lifecycle.md).
use lbug::{LogicalType, Value};
use serde_json::{json, Value as J};

use crate::db::Db;
use crate::ops::{fault, Fault};

fn s(v: &str) -> Value { Value::String(v.to_string()) }

fn native(e: String) -> Fault { fault("native_failure", e) }

/// Derived proximity profile cleared together: enrichment re-derives it (candidateInput NULL = pending).
const CLEAR_PROFILE: (&str, &str) = ("SET n.ngramVec=NULL, n.semanticVec=NULL, n.candidateInput=NULL",
    "removed the invalid derived proximity profile; the position is pending for enrich_deterministic (no touch advanced)");

/// Derived-access columns later layouts added that this store does not have.
fn absent_columns(db: &Db) -> Result<Vec<&'static str>, Fault> {
    let have = db.q("CALL table_info('JItem') RETURN name", vec![]).map_err(native)?;
    Ok(["deterministicAssessment", "ngramVec", "semanticVec", "candidateInput", "semanticSpace"].into_iter().filter(|c| !have.iter().any(|r| r[0] == *c)).collect())
}

/// Adds them: an older store gets them when the next source is written, which needs them.
pub(crate) fn add_columns(db: &Db) -> Result<(), String> {
    for c in absent_columns(db).map_err(|f| f.message)? {
        for q in crate::schema::ddl().iter().filter(|q| q.starts_with(&format!("ALTER TABLE JItem ADD {c} "))) { db.q(q, vec![])?; }
    }
    Ok(())
}

fn source_list(keys: &[String]) -> Value { Value::List(LogicalType::String, keys.iter().map(|k| s(k)).collect()) }

fn sha(b: &[u8]) -> String { crate::text::sha_hex(b) }

use crate::db::Tx;
use crate::admit::{dump, encode, value_list, Reader};
use std::collections::{HashMap, HashSet};
fn lifecycle_sha(s: &str) -> String { sha(s.as_bytes()) }
struct LifecycleItem { id:String, kind:String, unit:String, span:Option<(usize,usize)>, span_hash:Option<String>, name:Option<String>, name_ref:bool }
/// What a position must share across two versions of its source to be the same logical unit: exact
/// bytes, kind, name form and the same chain of enclosing units (the whole-source root excluded).
/// Kind, span hash, name, name flag, and for a Markdown event its place among events of the same
/// span (which separates a block's Start from its End without depending on byte positions).
type Unit5 = (String, String, Option<String>, bool, usize);

/// (child id -> enclosing block id, id -> place among events of the same span).
type Blocks = (HashMap<String, String>, HashMap<String, usize>);

/// Markdown events carry no native parent: their enclosing blocks are the strictly larger event
/// spans around them (a Start event spans its whole block). Takes (start, end, sequence, id) and
/// returns child -> parent and id -> place among equal spans.
fn blocks(mut spans: Vec<(u64, u64, u64, String)>) -> Blocks {
    spans.sort_by(|a, b| a.0.cmp(&b.0).then(b.1.cmp(&a.1)).then(a.2.cmp(&b.2)));
    let mut open: Vec<(u64, u64, String)> = vec![];
    let (mut parents, mut ranks) = Blocks::default();
    let mut last = (u64::MAX, u64::MAX, 0usize);
    for (a, b, _, id) in spans {
        while open.last().is_some_and(|(x, y, _)| !(*x <= a && b <= *y)) { open.pop(); }
        last = if (last.0, last.1) == (a, b) { (a, b, last.2 + 1) } else { (a, b, 0) };
        ranks.insert(id.clone(), last.2);
        if let Some((_, _, parent)) = open.iter().rev().find(|(x, y, _)| (*x, *y) != (a, b)) { parents.insert(id.clone(), parent.clone()); }
        if last.2 == 0 { open.push((a, b, id)); }
    }
    (parents, ranks)
}

fn sequence(unit_key: &str) -> u64 { unit_key.split('/').next().and_then(|x| x.parse().ok()).unwrap_or(0) }

fn identities(units: &HashMap<String, Unit5>, parent: &HashMap<String, String>, root: &str) -> HashMap<String, Vec<String>> {
    let mut out: HashMap<String, Vec<String>> = HashMap::new();
    // The source position is the whole file: a changed version never has an exact counterpart of it.
    for id in units.keys().filter(|x| x.as_str() != root) {
        let (mut chain, mut at) = (vec![], Some(id));
        // Nor is a parser's document node directly under the root: any edit changes its bytes. A
        // Markdown event directly under the root is a real block (a top-level list) and stays.
        while let Some(x) = at.filter(|x| x.as_str() != root && (*x == id || units.get(*x).is_some_and(|u| u.0 == "markdown_event") || parent.get(*x).map(String::as_str) != Some(root))) {
            let Some(u) = units.get(x) else { break };
            // The unit itself keeps its name; an enclosing unit is identified by kind and bytes.
            chain.push(if x == id { serde_json::to_string(u).expect("json") } else { format!("{}:{}", u.0, u.1) });
            at = parent.get(x);
        }
        out.entry(chain.join("/")).or_default().push(id.clone());
    }
    out
}

/// lifecycle.md:130: accepted findings follow their position to the new version only where the unit
/// is independently verified (one exact counterpart on each side, and every cited position current or
/// rebound the same way). Everything else stays on the retained history and is reported unresolved.
fn rebind_findings(tx: &Tx, key: &str, items: &[LifecycleItem], edges: &[J], superseded: Vec<J>) -> Result<(Vec<J>, Vec<J>), String> {
    // Positions of other sources whose findings cite a position of this source that is now inactive.
    let citing = tx.q("MATCH (a:JItem)-[e:JEdge]->(b:JItem) WHERE e.origin='accepted-discovery' AND a.active=true AND b.active=false AND b.sourceKey=$k AND a.sourceKey<>$k RETURN DISTINCT a.id, b.version", vec![("k", s(key))])?;
    if superseded.is_empty() && citing.is_empty() { return Ok((superseded, vec![])) }
    let (new_blocks, new_ranks) = blocks(items.iter().filter(|i| i.kind == "markdown_event")
        .filter_map(|i| i.span.filter(|(a, b)| b > a).map(|(a, b)| (a as u64, b as u64, sequence(&i.unit), i.id.clone()))).collect());
    let new_units: HashMap<String, Unit5> = items.iter().filter(|i| i.span.is_some_and(|(a, b)| b > a))
        .filter_map(|i| Some((i.id.clone(), (i.kind.clone(), i.span_hash.clone()?, i.name.clone(), i.name_ref, new_ranks.get(&i.id).copied().unwrap_or(0))))).collect();
    let parent_of = |e: &J| (e["target"].as_str().unwrap_or("").to_string(), e["subject"].as_str().unwrap_or("").to_string());
    let mut new_parent: HashMap<String, String> = edges.iter().map(parent_of).collect();
    new_parent.extend(new_blocks);
    let root = |items: &[LifecycleItem]| items.iter().find(|i| i.kind == "source" && i.unit == "source").map(|i| i.id.clone()).unwrap_or_default();
    let new_ids = identities(&new_units, &new_parent, &root(items));

    // Where each position of every superseded version now lives, if exactly one counterpart exists.
    let mut moved: HashMap<String, String> = HashMap::new();
    let mut versions: Vec<&str> = superseded.iter().filter_map(|x| x["superseded_version"].as_str()).chain(citing.iter().filter_map(|r| r[1].as_str())).collect();
    versions.sort();
    versions.dedup();
    for old_version in versions {
        let p = || vec![("k", s(key)), ("v", s(old_version))];
        let rows = tx.q("MATCH (n:JItem) WHERE n.sourceKey=$k AND n.version=$v RETURN n.id,n.kind,n.spanHash,n.name,n.nameFromSpan,n.startByte,n.endByte,n.unitKey", p())?;
        let old_root = rows.iter().find(|r| r[1] == "source" && r[7] == "source").and_then(|r| r[0].as_str()).unwrap_or("").to_string();
        let (old_blocks, old_ranks) = blocks(rows.iter().filter(|r| r[1] == "markdown_event" && r[6].as_u64() > r[5].as_u64())
            .filter_map(|r| Some((r[5].as_u64()?, r[6].as_u64()?, sequence(r[7].as_str()?), r[0].as_str()?.to_string()))).collect());
        let old_units: HashMap<String, Unit5> = rows.iter().filter(|r| r[6].as_u64() > r[5].as_u64())
            .filter_map(|r| Some((r[0].as_str()?.to_string(), (r[1].as_str()?.to_string(), r[2].as_str()?.to_string(), r[3].as_str().map(str::to_string), r[4].as_bool() == Some(true), old_ranks.get(r[0].as_str()?).copied().unwrap_or(0))))).collect();
        let mut old_parent: HashMap<String, String> = tx.q("MATCH (a:JItem)-[e:JEdge]->(b:JItem) WHERE b.sourceKey=$k AND b.version=$v AND e.origin='native-parser' AND e.predicate='contains' RETURN b.id,a.id", p())?
            .into_iter().filter_map(|r| Some((r[0].as_str()?.to_string(), r[1].as_str()?.to_string()))).collect();
        old_parent.extend(old_blocks);
        for (identity_key, old) in identities(&old_units, &old_parent, &old_root) {
            if let (1, Some([new])) = (old.len(), new_ids.get(&identity_key).map(Vec::as_slice)) { moved.insert(old[0].clone(), new.clone()); }
        }
    }

    let (mut kept, mut rebound) = (vec![], vec![]);
    for note in superseded {
        let old_id = note["id"].as_str().unwrap_or("").to_string();
        let Some(new_id) = moved.get(&old_id) else { kept.push(note); continue };
        match rebind_one(tx, &old_id, new_id, &moved, None)? {
            Some(n) => rebound.push(n),
            None => kept.push(note),
        }
    }
    let holders: std::collections::BTreeSet<&str> = citing.iter().filter_map(|r| r[0].as_str()).collect();
    for holder in holders {
        rebound.extend(rebind_one(tx, holder, holder, &moved, None)?);
    }
    Ok((kept, rebound))
}

/// Records the hashes a finding is bound to. The bundle leaves them to touch 1, which computes the same
/// (`enrich::derive`): a position's kind, name and text, and for the whole source its parser.
pub(crate) fn seal(tx: &Tx, id: &str) -> Result<(), String> {
    let rows = tx.q("MATCH (n:JItem {id:$id}),(o:JNative) WHERE o.id=n.nativeId RETURN n.kind,n.unitKey,n.name,n.lexical,n.startByte,n.endByte,n.startChar,n.record,o.sourceText,o.payload", vec![("id", s(id))])?;
    let r = rows.first().ok_or("corrupt_record: position without an observation")?;
    let cut = r[8].as_str().filter(|_| !r[6].is_null()).and_then(|t| t.get(r[4].as_u64()? as usize..r[5].as_u64()? as usize));
    let native = if r[1] == "source" { json!({"parser": crate::values::decode(&r[9], None)?["parser"]}) } else { J::Null };
    let author = lifecycle_sha(&dump(&json!({"kind": r[0], "values": {"name": r[2], "lexical": cut.map_or(r[3].clone(), |t| json!(t))}, "native": native})));
    let machine = crate::enrich::recorded_machine_hash(&r[7]);
    let logical = lifecycle_sha(&dump(&json!([author, machine])));
    tx.q("MATCH (n:JItem {id:$id}) SET n.authorHash=$a, n.machineHash=$m, n.logicalHash=$l", vec![("id", s(id)), ("a", s(&author)), ("m", s(&machine)), ("l", s(&logical))])?;
    Ok(())
}

/// Moves the findings of `old_id` onto `new_id`, rewriting cited ids through `moved`. With
/// `old_id == new_id` the position itself did not move: only findings citing a moved position are
/// rewritten, and their superseded accepted edges are replaced (the old ids stay in binding_history).
///
/// `carry`: the source did not change, only its reading did. The findings join those the new position has
/// (without `carry.0`, held already), `carry.1` records where they were accepted, and cited positions are
/// looked up the same way; one of a source that did change stays cited as it was.
fn rebind_one(tx: &Tx, old_id: &str, new_id: &str, moved: &HashMap<String, String>, carry: Option<(&HashSet<String>, &J)>) -> Result<Option<J>, String> {
    let in_place = old_id == new_id;
    if tx.q("MATCH (n:JItem {id:$id}) RETURN n.authorHash IS NULL", vec![("id", s(new_id))])?.first().is_some_and(|r| r[0] == true) { seal(tx, new_id)? }
    let old = tx.q("MATCH (n:JItem {id:$id}) RETURN n.record,n.touch,n.version", vec![("id", s(old_id))])?;
    let new = tx.q("MATCH (n:JItem {id:$id}) WHERE n.active=true RETURN n.record,n.authorHash,n.version,n.touch", vec![("id", s(new_id))])?;
    let (Some(old), Some(new)) = (old.first(), new.first()) else { return Ok(None) };
    if old[0].is_null() { return Ok(None) }
    let record = crate::values::decode(&old[0], None).map_err(str::to_string)?;
    let target_record = if new[0].is_null() { None } else { Some(crate::values::decode(&new[0], None).map_err(str::to_string)?) };
    // A returning version already carries its findings: never record a contribution twice.
    let own = target_record.as_ref().filter(|_| !in_place).and_then(|r| r["findings"].as_array().cloned()).unwrap_or_default();
    if carry.is_none() && !own.is_empty() { return Ok(None) }
    let version = new[2].as_str().unwrap_or("");
    let mut findings = record["findings"].as_array().cloned().unwrap_or_default();
    if let Some((held, _)) = carry { findings.retain(|f| in_place || !is_held(held, f)) }
    if findings.is_empty() { return Ok(None) }

    let (mut accepted, mut replaced, mut rewritten) = (vec![], std::collections::BTreeSet::new(), 0usize);
    let mut held_back = HashSet::new();
    'each: for (at, f) in findings.iter_mut().enumerate() {
        let refs = f["evidence_refs"].as_array().cloned().unwrap_or_else(|| vec![json!({"id": f["evidence_id"], "qualification": f["qualification"], "quote": f["evidence_quote"]})]);
        let cited_moved: Vec<String> = refs.iter().filter_map(|r| r["id"].as_str()).filter(|id| moved.contains_key(*id)).map(str::to_string).collect();
        if in_place && cited_moved.is_empty() { continue }
        replaced.insert(f["operation_id"].to_string());
        rewritten += 1;
        // Every cited position must be current: moved with its source, or untouched in another. Carried within one
        // unchanged source it always is; when that source changed, evidence that cannot be placed holds back the
        // finding that rests on it, and no other.
        let mut bound = HashMap::new();
        for r in &refs {
            let cited = r["id"].as_str().unwrap_or("");
            let found = if carry.is_some() && !moved.contains_key(cited) { counterpart(tx, cited)?.map(|(to, _)| to) } else { None };
            let now = moved.get(cited).or(found.as_ref()).map(String::as_str).unwrap_or(cited);
            let row = tx.q("MATCH (n:JItem {id:$id}) RETURN n.version,n.active", vec![("id", s(now))])?;
            let stays = carry.is_some() && (in_place || old[2] == new[2] || row.first().is_some_and(|r| r[0] != old[2]));
            let Some(v) = row.first().filter(|r| r[1] == true || stays).and_then(|r| r[0].as_str()) else {
                if carry.is_none() { return Ok(None) }
                held_back.insert(at);
                rewritten -= 1;
                continue 'each;
            };
            bound.insert(cited.to_string(), (now.to_string(), v.to_string()));
        }
        let new_refs: Vec<J> = refs.iter().map(|r| { let mut r = r.clone(); r["id"] = json!(bound[r["id"].as_str().unwrap_or("")].0); r }).collect();
        let mut relations = f["structured_delta"]["relationships"].as_array().cloned().unwrap_or_default();
        for r in &mut relations {
            let Some((target, _)) = r["target"].as_str().and_then(|x| bound.get(x)) else { return Ok(None) };
            r["target"] = json!(target);
            r["subject"] = json!(new_id);
        }
        let mut history = json!({"id": old_id, "version": old[2], "evidence": refs.iter().map(|r| r["id"].clone()).collect::<Vec<_>>()});
        if let Some((_, place)) = carry.filter(|_| !in_place) { history["accepted_at"] = place.clone() }
        f["evidence_id"] = new_refs[0]["id"].clone();
        if f.get("evidence_refs").is_some() { f["evidence_refs"] = json!(new_refs) }
        if !relations.is_empty() { f["structured_delta"]["relationships"] = json!(relations) }
        let mut past = f["binding_history"].as_array().cloned().unwrap_or_default();
        past.push(history);
        f["binding_history"] = json!(past);
        let op = f["operation_id"].clone();
        let versions: HashMap<&str, &str> = bound.values().map(|(id, v)| (id.as_str(), v.as_str())).collect();
        accepted.extend(new_refs.iter().map(|r| json!({"subject": new_id, "target": r["id"], "predicate": "derived_from", "origin": "accepted-discovery",
            "qualification": r["qualification"], "evidence": {"source_version": version, "reference_version": versions[r["id"].as_str().unwrap_or("")], "operation_id": op}})));
        accepted.extend(relations.iter().map(|r| json!({"subject": new_id, "target": r["target"], "predicate": r["predicate"], "origin": "accepted-discovery",
            "qualification": r["qualification"], "evidence": {"source_version": version, "reference_version": versions[r["target"].as_str().unwrap_or("")], "operation_id": op, "references": new_refs}})));
    }
    if rewritten == 0 { return Ok(None) }
    let mut at = 0;
    findings.retain(|_| { at += 1; !held_back.contains(&(at - 1)) });
    let mut keys: Vec<J> = target_record.as_ref().and_then(|r| r["relation_keys"].as_array().cloned()).unwrap_or_default();
    if in_place {
        // Every edge of a rewritten finding is replaced, including those to evidence that did not
        // move; edges of the position's other findings are left alone.
        let mut gone = vec![];
        for row in tx.q("MATCH (a:JItem {id:$id})-[e:JEdge]->(:JItem) WHERE e.origin='accepted-discovery' RETURN e.edgeKey,e.data", vec![("id", s(new_id))])? {
            let data = crate::values::decode(&row[1], None).map_err(str::to_string)?;
            if replaced.contains(&data["evidence"]["operation_id"].to_string()) { gone.push(row[0].clone()); }
        }
        let old = Value::List(LogicalType::String, gone.iter().filter_map(J::as_str).map(s).collect());
        tx.q("MATCH (a:JItem {id:$id})-[e:JEdge]->(:JItem) WHERE e.edgeKey IN $k DELETE e", vec![("id", s(new_id)), ("k", old)])?;
        keys.retain(|k| !gone.contains(k));
    }
    for k in accepted.iter().map(|e| json!(lifecycle_sha(&dump(e)))) { if !keys.contains(&k) { keys.push(k) } }
    let proximity = target_record.as_ref().filter(|_| in_place).map_or_else(|| json!({"status": "unknown"}), |r| r["proximity"].clone());
    let record = json!({"proximity": proximity, "findings": own.into_iter().chain(findings).collect::<Vec<_>>(), "relation_keys": keys});
    let machine = crate::tools::machine_hash(&record["findings"]);
    let logical = lifecycle_sha(&dump(&json!([new[1], machine])));
    tx.q("MATCH (n:JItem {id:$id}) SET n.record=$r, n.machineHash=$m, n.logicalHash=$l, n.touch=$t",
        vec![("id", s(new_id)), ("r", value_list(encode(&record))), ("m", s(&machine)), ("l", s(&logical)), ("t", Value::Int32(old[1].as_i64().unwrap_or(2).max(new[3].as_i64().unwrap_or(0)) as i32))])?;
    // Only cited ids changed, not the content a proximity profile was derived from: keep it bound.
    // Stores created before the profile columns existed have nothing to keep bound.
    if tx.q("CALL table_info('JItem') RETURN name", vec![])?.iter().any(|r| r[0] == "candidateInput") {
        // Findings that joined an assessed position are new content: Touch 1 makes its profile again.
        let set = if carry.is_some() && !in_place { CLEAR_PROFILE.0 } else { "SET n.candidateInput=concat('pi2:', n.logicalHash)" };
        tx.q(&format!("MATCH (n:JItem {{id:$id}}) WHERE n.candidateInput STARTS WITH 'pi2:' {set}"), vec![("id", s(new_id))])?;
    }
    crate::tools::write_accepted(tx, &accepted)?;
    Ok(Some(json!({"from": old_id, "to": new_id, "findings": rewritten})))
}

/// What makes a finding the same contribution: its operation, or its words about the same quotes.
fn contribution(f: &J) -> [String; 2] {
    let quotes: Vec<&J> = f["evidence_refs"].as_array().map_or_else(|| vec![&f["evidence_quote"]], |r| r.iter().map(|x| &x["quote"]).collect());
    [f["operation_id"].to_string(), json!([f["explanation"], quotes]).to_string()]
}
fn is_held(held: &HashSet<String>, f: &J) -> bool { contribution(f).iter().any(|k| held.contains(k)) }

/// What the current positions of a source hold, for `is_held`.
fn held_findings(tx: &impl Reader, key: &str) -> Result<HashSet<String>, String> {
    let mut held = HashSet::new();
    for r in tx.rq("MATCH (n:JItem) WHERE n.sourceKey=$k AND n.active=true AND n.touch>=2 AND n.record IS NOT NULL RETURN n.record", vec![("k", s(key))])? {
        let record = crate::values::decode(&r[0], None).map_err(str::to_string)?;
        held.extend(record["findings"].as_array().into_iter().flatten().flat_map(contribution));
    }
    Ok(held)
}

/// Where a position now is that another reading of the same bytes retired, and how the two compare.
/// One answer for one database: the position of the same span, else the smallest that contains it; without
/// a span, the only one with this text, else the only one containing it; else the source itself.
/// A source that has other bytes now as well: the same choice, from where `unchanged_text` finds the position's
/// own text. `None`: the position is current, or that text cannot be placed.
fn counterpart(tx: &Tx, id: &str) -> Result<Option<(String, J)>, String> {
    let rows = tx.q("MATCH (o:JItem {id:$id}),(r:JReceipt) WHERE r.sourceKey=o.sourceKey AND o.active=false
        RETURN o.sourceKey,r.version,o.kind,o.unitKey,o.startByte,o.endByte,o.lexical,o.name,o.locationUnit,o.version,o.spanHash", vec![("id", s(id))])?;
    let Some(o) = rows.first() else { return Ok(None) };
    let span = o[4].as_i64().zip(o[5].as_i64()).filter(|(a, b)| a < b);
    let changed = o[1] != o[9];
    if changed && o[2] == "source" { return Ok(None) } // the whole source is other text now
    let texts = if changed { let Some(x) = other_reading(tx, o)? else { return Ok(None) }; Some(x) } else { None };
    // `group` is a stretch of text for vectors; the position proper is the document's own node.
    let new = tx.q("MATCH (n:JItem) WHERE n.sourceKey=$k AND n.version=$v AND n.active=true AND n.kind<>'group' RETURN n.id,n.kind,n.unitKey,n.startByte,n.endByte,n.lexical",
        vec![("k", s(o[0].as_str().unwrap_or(""))), ("v", s(o[1].as_str().unwrap_or("")))])?;
    let Some(source) = new.iter().find(|n| n[1] == "source") else { return Ok(None) };
    let units = || new.iter().filter(|n| n[1] != "source");
    let own = texts.as_ref().and_then(|t| t.0.as_ref()).zip(span).and_then(|(t, (a, b))| t.get(a as usize..b as usize)).filter(|t| t.len() <= 400);
    let mut place = json!({"kind": o[2], "unit": o[3], "span": span.map(|(a, b)| json!([a, b])), "span_unit": o[8], "text": o[6].as_str().or(own), "name": o[7]});
    let mut to = |n: &Vec<J>, same: bool| {
        place["now"] = json!(if same { "the same text" } else if n[1] == "source" { "the whole source: wider than what the finding was accepted for" }
            else { "a wider passage that contains what the finding was accepted for" });
        Ok(Some((n[0].as_str().unwrap_or("").to_string(), place.clone())))
    };
    let found = match &texts {
        // Spans count in the text only where it is the source's own bytes.
        Some((Some(old), Some(new))) if source[4] == json!(new.len()) && span.is_none_or(|(a, b)| old.get(a as usize..b as usize).is_some_and(|t| o[10] == lifecycle_sha(t))) => {
            let x = unchanged_text(old, new, span, o[6].as_str());
            if x.is_none() && span.is_some() { return Ok(None) }
            x.map(|x| (x, new))
        }
        _ => None,
    };
    if let Some((a, b)) = if changed { found.as_ref().map(|f| (f.0.now.0 as i64, f.0.now.1 as i64)) } else { span } {
        // Of equal spans, the same kind, then the innermost: document nodes are numbered from the outside in.
        let order = |n: &&Vec<J>| (n[4].as_i64().unwrap_or(0) - n[3].as_i64().unwrap_or(0), n[1] != o[2],
            std::cmp::Reverse(n[2].as_str().unwrap_or("").split('/').map(|x| x.parse::<u64>().unwrap_or(0)).collect::<Vec<_>>()));
        let around = units().filter(|n| n[3].as_i64().is_some_and(|x| x <= a) && n[4].as_i64().is_some_and(|x| x >= b)).min_by_key(order);
        // The parser gives some positions no span, only their text: the one with exactly this text comes before a wider one.
        if !around.is_some_and(|n| n[3] == a && n[4] == b) {
            if let Some(text) = found.as_ref().and_then(|(_, new)| new.get(a as usize..b as usize)).or(o[6].as_str()).map(str::trim).filter(|t| !t.is_empty()) {
                let mut same = units().filter(|n| n[3].is_null() && n[5].as_str().is_some_and(|t| t.trim() == text));
                if let (Some(n), None) = (same.next(), same.next()) { return to(n, true) }
            }
        }
        let Some(n) = around else { return if found.is_some_and(|(x, new)| !x.stands(new, 0, new.len())) { Ok(None) } else { to(source, o[2] == "source") } };
        let (from, till) = (n[3].as_i64().unwrap_or(0), n[4].as_i64().unwrap_or(0));
        if found.is_some_and(|(x, new)| !x.stands(new, from as usize, till as usize)) { return Ok(None) }
        return to(n, (from, till) == (a, b));
    }
    if changed {
        // Not in such a text as recorded (a PDF, or words with formatting between them): the position's recorded text, one time before and one time now.
        let Some(text) = o[6].as_str().map(str::trim).filter(|t| !t.is_empty()) else { return Ok(None) };
        let before = tx.q("MATCH (n:JItem) WHERE n.sourceKey=$k AND n.version=$v RETURN n.lexical", vec![("k", s(o[0].as_str().unwrap_or(""))), ("v", s(o[9].as_str().unwrap_or("")))])?;
        if before.iter().filter(|n| n[0].as_str().is_some_and(|t| t.trim() == text)).count() != 1 { return Ok(None) }
        let mut same = units().filter(|n| n[5].as_str().is_some_and(|t| t.trim() == text));
        return match (same.next(), same.next()) { (Some(n), None) => to(n, true), _ => Ok(None) };
    }
    if let Some(text) = o[6].as_str().map(str::trim).filter(|t| !t.is_empty()) {
        let only = |ok: &dyn Fn(&str) -> bool| { let mut x = units().filter(|n| n[5].as_str().is_some_and(ok)); x.next().filter(|_| x.next().is_none()) };
        if let Some(n) = only(&|t| t.trim() == text) { return to(n, true) }
        if let Some(n) = only(&|t| t.contains(text)) { return to(n, false) }
    }
    to(source, false)
}

/// The source's text as the position's version had it and as it is now, where the parser recorded one. `None`:
/// the same parser read both under the same settings, so `rebind_findings` has already judged its positions.
fn other_reading(tx: &Tx, o: &[J]) -> Result<Option<(Option<String>, Option<String>)>, String> {
    let read = |v: &J| -> Result<Option<(J, Option<String>)>, String> {
        let rows = tx.q("MATCH (n:JNative) WHERE n.sourceKey=$k AND n.version=$v RETURN n.payload,n.sourceText", vec![("k", s(o[0].as_str().unwrap_or(""))), ("v", s(v.as_str().unwrap_or("")))])?;
        let Some(r) = rows.first() else { return Ok(None) };
        Ok(Some((crate::values::decode(&r[0], None)?["extractor"].clone(), r[1].as_str().map(str::to_string))))
    };
    Ok(match (read(&o[9])?, read(&o[1])?) { (Some(old), Some(new)) if old.0 != new.0 => Some((old.1, new.1)), _ => None })
}

/// Where an earlier version's text stands now, and what stood directly before and after it then.
struct Place { now: (usize, usize), sides: [(char, bool); 2] }

/// The character next to a text and, for a line end, whether an empty line follows: text that goes on is not
/// the same text, although its beginning is ("5" and "50", or a paragraph with a line added).
fn sides(text: &str, a: usize, b: usize) -> [(char, bool); 2] {
    fn side(mut c: impl Iterator<Item = char>) -> (char, bool) { let x = c.next().unwrap_or('\n'); (x, x == '\n' && c.next().unwrap_or('\n') == '\n') }
    [side(text[..a].chars().rev().filter(|c| *c != '\r')), side(text[b..].chars().filter(|c| *c != '\r'))]
}

impl Place {
    /// The passage `from..till` holds the text as it stood: where the passage goes on, so did it before.
    fn stands(&self, new: &str, from: usize, till: usize) -> bool {
        let now = sides(new, self.now.0, self.now.1);
        (from == self.now.0 || now[0] == self.sides[0]) && (till == self.now.1 || now[1] == self.sides[1])
    }
}

/// The place of an earlier version's text in the current one: known when it lies before or after everything that
/// changed, or when the text occurs once in both. Otherwise `None`: gone, or more than one place it could be.
fn unchanged_text(old: &str, new: &str, span: Option<(i64, i64)>, lexical: Option<&str>) -> Option<Place> {
    let once = |all: &str, text: &str| { let mut x = all.match_indices(text); x.next().filter(|_| x.next().is_none()).map(|x| x.0) };
    let (a, b) = match span {
        Some((a, b)) => (a as usize, b as usize),
        None => { let text = lexical?.trim(); let a = once(old, text).filter(|_| !text.is_empty())?; (a, a + text.len()) }
    };
    let text = old.get(a..b).filter(|t| !t.trim().is_empty())?;
    let least = old.len().min(new.len());
    let head = old.bytes().zip(new.bytes()).take_while(|(x, y)| x == y).count();
    let tail = old.bytes().rev().zip(new.bytes().rev()).take(least - head).take_while(|(x, y)| x == y).count();
    let at = if b <= head { a } else if old.len() - a <= tail { new.len() - (old.len() - a) } else { once(old, text)?; once(new, text)? };
    Some(Place { now: (at, at + text.len()), sides: sides(old, a, b) })
}

/// Accepted discoveries of unchanged sources that no current position holds: another parser or other
/// settings divided the source differently. With `changed`, those of sources that have other bytes now, whose
/// text no current position repeats exactly once. (id, source key)
pub(crate) fn uncarried(tx: &impl Reader, only: Option<&[String]>, changed: bool) -> Result<Vec<Vec<J>>, String> {
    let (sel, p) = match only { Some(k) => (" AND n.sourceKey IN $sources", vec![("sources", source_list(k))]), None => ("", vec![]) };
    let mut held: HashMap<String, HashSet<String>> = HashMap::new();
    let mut left = vec![];
    let version = if changed { "<>" } else { "=" };
    for r in tx.rq(&format!("MATCH (n:JItem),(r:JReceipt) WHERE n.sourceKey=r.sourceKey AND n.version{version}r.version AND n.active=false AND n.touch>=2
        AND n.record IS NOT NULL{sel} RETURN n.id,n.sourceKey,n.record ORDER BY n.id"), p)? {
        let key = r[1].as_str().unwrap_or("").to_string();
        if !held.contains_key(&key) { held.insert(key.clone(), held_findings(tx, &key)?); }
        let record = crate::values::decode(&r[2], None).map_err(str::to_string)?;
        if record["findings"].as_array().into_iter().flatten().any(|f| !is_held(&held[&key], f)) { left.push(r[..2].to_vec()) }
    }
    Ok(left)
}

/// Current findings that cite a retired position of an unchanged source; with `changed`, of one that has other bytes now. (holder, cited)
fn citing_retired(tx: &impl Reader, only: Option<&[String]>, changed: bool) -> Result<Vec<Vec<J>>, String> {
    let (sel, p) = match only { Some(k) => (" AND b.sourceKey IN $sources", vec![("sources", source_list(k))]), None => ("", vec![]) };
    let version = if changed { "<>" } else { "=" };
    tx.rq(&format!("MATCH (a:JItem)-[e:JEdge]->(b:JItem),(r:JReceipt) WHERE e.origin='accepted-discovery' AND a.active=true AND b.active=false
        AND r.sourceKey=b.sourceKey AND r.version{version}b.version{sel} RETURN DISTINCT a.id,b.id"), p)
}

/// Keeps accepted discoveries findable when a source did not change and its reading did (lifecycle.md: a
/// projection is disposable, an accepted discovery is not). Each joins its `counterpart`; findings that cite
/// a retired position cite its counterpart. Repeating it writes nothing. With `changed`, for a source whose bytes
/// and reading both changed: what cannot be placed stays where it was accepted, and maintenance names it.
pub(crate) fn carry(tx: &Tx, only: Option<&[String]>, changed: bool) -> Result<Vec<J>, String> {
    let mut done = vec![];
    for r in uncarried(tx, only, changed)? {
        let (id, key) = (r[0].as_str().unwrap_or(""), r[1].as_str().unwrap_or(""));
        let Some((to, place)) = counterpart(tx, id)? else { continue };
        let moved = HashMap::from([(id.to_string(), to.clone())]);
        let Some(mut row) = rebind_one(tx, id, &to, &moved, Some((&held_findings(tx, key)?, &place)))? else { continue };
        // The finding's relations go on from its new position; its first ones stay named in its history.
        tx.q("MATCH (a:JItem {id:$id})-[e:JEdge]->(b:JItem) WHERE e.origin='accepted-discovery' AND b.active=true DELETE e", vec![("id", s(id))])?;
        row["now"] = place["now"].clone();
        done.push(row);
    }
    let citing = citing_retired(tx, only, changed)?;
    let mut holders: std::collections::BTreeMap<&str, HashMap<String, String>> = Default::default();
    for r in &citing {
        let (Some(a), Some(b)) = (r[0].as_str(), r[1].as_str()) else { continue };
        if let Some((to, _)) = counterpart(tx, b)? { holders.entry(a).or_default().insert(b.into(), to); }
    }
    for (id, moved) in holders { done.extend(rebind_one(tx, id, id, &moved, Some((&HashSet::new(), &J::Null)))?) }
    Ok(done)
}

/// `carry` in its own transaction, opened only when there is something to do.
pub(crate) fn carry_all(db: &Db, only: Option<&[String]>) -> Result<Vec<J>, String> {
    if uncarried(db, only, false)?.is_empty() && citing_retired(db, only, false)?.is_empty() { return Ok(vec![]) }
    let tx = db.begin()?;
    let done = carry(&tx, only, false)?;
    if !done.is_empty() { tx.commit()? }
    Ok(done)
}

/// Retire positions of versions a source no longer has, and move their findings where the unit is
/// verifiably the same. Retain old endpoints for lifecycle triage. Runs in the caller's transaction:
/// admission calls it with its own source, so an acknowledged version is the only current one
/// (lifecycle.md, "New source version successfully admitted"); maintenance covers the rest.
pub(crate) fn reconcile_versions(tx:&Tx, only:Option<&[String]>) -> Result<Vec<J>,String> {
    let (sel,p)=match only { Some(k)=>(" AND r.sourceKey IN $sources",vec![("sources",source_list(k))]), None=>("",vec![]) };
    let sources=tx.q(&format!("MATCH (n:JItem),(r:JReceipt) WHERE n.sourceKey=r.sourceKey AND n.active=true AND n.version<>r.version{sel} RETURN DISTINCT r.sourceKey,r.version"),p)?;
    let mut results=vec![];
    for row in sources {
        let key=row[0].as_str().unwrap_or(""); let version=row[1].as_str().unwrap_or("");
        let p=|| vec![("k",s(key)),("v",s(version))];
        let prior=tx.q("MATCH (n:JItem) WHERE n.sourceKey=$k AND n.version<>$v AND n.active=true RETURN n.id,n.version,n.touch",p())?;
        let superseded=prior.iter().filter(|r|r[2].as_i64().is_some_and(|t|t>=2)).map(|r|json!({"id":r[0],"source_key":key,"superseded_version":r[1],"touch":r[2]})).collect();
        tx.q("MATCH (n:JItem) WHERE n.sourceKey=$k AND n.version<>$v SET n.active=false",p())?;
        let rows=tx.q("MATCH (n:JItem) WHERE n.sourceKey=$k AND n.version=$v RETURN n.id,n.kind,n.unitKey,n.startByte,n.endByte,n.spanHash,n.name,n.nameFromSpan",p())?;
        let items:Vec<LifecycleItem>=rows.iter().map(|r|LifecycleItem{id:r[0].as_str().unwrap_or("").into(),kind:r[1].as_str().unwrap_or("").into(),unit:r[2].as_str().unwrap_or("").into(),span:r[3].as_u64().zip(r[4].as_u64()).map(|(a,b)|(a as usize,b as usize)),span_hash:r[5].as_str().map(str::to_string),name:r[6].as_str().map(str::to_string),name_ref:r[7].as_bool()==Some(true)}).collect();
        let edges:Vec<J>=tx.q("MATCH (a:JItem)-[e:JEdge]->(b:JItem) WHERE b.sourceKey=$k AND b.version=$v AND e.origin='native-parser' AND e.predicate='contains' RETURN a.id,b.id",p())?.into_iter().map(|r|json!({"subject":r[0],"target":r[1]})).collect();
        let (unresolved,rebound)=rebind_findings(tx,key,&items,&edges,superseded)?;
        // GA1: derived and observed relations that now join a current position to a retired one are
        // retired with it (lifecycle.md:124-130). Accepted discoveries are history and stay. A link
        // from another source also stays: maintenance finds it by its retired target and renews it.
        tx.q("MATCH (a:JItem)-[e:JEdge]->(b:JItem) WHERE (a.sourceKey=$k OR b.sourceKey=$k) AND a.active<>b.active AND e.origin IN ['native-parser','deterministic-enrichment'] AND NOT (e.predicate='links_to' AND a.active=true) DELETE e",vec![("k",s(key))])?;
        results.push(json!({"source":key,"retired":prior.len(),"unresolved":unresolved,"rebound":rebound}));
    }
    Ok(results)
}
