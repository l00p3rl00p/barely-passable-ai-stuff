//! Resonance capability adapter: learned use recorded as
//! independent observations keyed by canonical ID, activity cue and UTC day.
//!
//! * `activate` (resonance_activate_ladybug) reads recorded observations and ranks shared IDs by
//!   the profile's activation. It never writes, consumes a touch or reinforces.
//! * `reinforce` (resonance_reinforce_ladybug) records one observation after a genuinely
//!   successful independent retrieval, proven by the signed `retrieval_id` that resolve returned.
//!   One receipt counts once: the observation row is keyed by (id, retrieval_id), so a retry
//!   returns the existing observation instead of double counting.
//!
//! Storage is the established JUse node table (id, item, cue, day): one row per observation, so
//! a (cue, day) count is the number of rows. Resonance never touches JItem: knowledge hashes,
//! touches and records are unchanged (docs/resonance.md "Record and ownership").
use hmac::{Hmac, KeyInit, Mac};
use lbug::Value;
use serde_json::{json, Value as J};
use sha2::Sha256;
use std::collections::HashMap;

use crate::db::Db;
use crate::ops::{fault, Done, Fault};

fn native(e: String) -> Fault { fault("native_error", e) }
fn s(v: &str) -> Value { Value::String(v.into()) }

// ---------------------------------------------------------------- UTC calendar dates

/// Days since 1970-01-01 for an ISO `YYYY-MM-DD` date (proleptic Gregorian); None if invalid.
pub fn civil_days(iso: &str) -> Option<i64> {
    let b = iso.as_bytes();
    if b.len() != 10 || b[4] != b'-' || b[7] != b'-' { return None }
    let (y, m, d): (i64, i64, i64) = (iso[0..4].parse().ok()?, iso[5..7].parse().ok()?, iso[8..10].parse().ok()?);
    let leap = (y % 4 == 0 && y % 100 != 0) || y % 400 == 0;
    let dim = [31, if leap { 29 } else { 28 }, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    if !(1..=12).contains(&m) || d < 1 || d > dim[(m - 1) as usize] { return None }
    let y2 = if m <= 2 { y - 1 } else { y };
    let era = y2.div_euclid(400);
    let yoe = y2 - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    Some(era * 146097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719468)
}

/// ISO date for days since 1970-01-01 (inverse of `civil_days`).
pub fn iso_date(z: i64) -> String {
    let z = z + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    format!("{:04}-{:02}-{:02}", yoe + era * 400 + i64::from(m <= 2), m, d)
}

/// Current UTC day number.
pub fn today() -> i64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64 / 86400).unwrap_or(0) }

// ---------------------------------------------------------------- established library capabilities
pub const CAPABILITIES: &[(&str,&str)] = &[
    ("overlap","resonance_overlap"), ("tversky","resonance_tversky"),
    ("jaccard","resonance_jaccard"), ("lucid_core","resonance_lucid_core")
];

/// Only provider-side adaptation: read the selected canonical KPs and recorded use.
/// The universal router never opens a database or interprets a storage schema.
pub fn capability(db: &Db, operation: &str, a: &J) -> Done {
    use jitk_universal_extractor::{lucid_core, textdistance, resonance_capabilities as algorithms};
    use textdistance::Tversky;
    use std::collections::BTreeSet;
    let method=CAPABILITIES.iter().find(|(_,op)| *op==operation).map(|(m,_)| *m)
        .ok_or_else(||fault("unsupported_method","Unknown Resonance capability"))?;
    if a["capability"] != format!("jitk.resonance.{method}") { return Err(fault("invalid_input","Capability identity does not match the native operation")) }
    let question=a["question"].as_str().unwrap_or("");
    if question.trim().is_empty() { return Err(fault("invalid_input","question is required")) }
    let limit=a["limit"].as_u64().unwrap_or(50).clamp(1,200) as usize;
    // If no explicit vector-selected IDs were supplied, recall recorded-use KPs only.
    // A supplied empty set is empty, never a request to scan the corpus.
    let ids: Vec<String> = if let Some(ids)=a["ids"].as_array() {
        ids.iter().filter_map(J::as_str).map(str::to_owned).collect()
    } else {
        db.q("MATCH (u:JUse),(n:JItem) WHERE u.item=n.id AND n.active=true RETURN DISTINCT n.id ORDER BY n.id",vec![])
            .map_err(native)?.into_iter().filter_map(|r|r[0].as_str().map(str::to_owned)).collect()
    };
    let selected = || Value::List(lbug::LogicalType::String,ids.iter().map(|id|s(id)).collect());
    if ids.is_empty() {
        return Ok(("completed",json!({"capability":format!("jitk.resonance.{method}"),"executed":false,"algorithm_calls":0,"result_count":0,"results":[],"coverage":{"complete":true,"limitations":[]},"meaning":"No selected KP or recorded learned use; no substitute retrieval executed."})));
    }
    let rows=db.q("MATCH (n:JItem) WHERE n.active=true AND n.id IN $ids RETURN n.id,n.sourceKey,n.version,n.kind,n.name,n.lexical,n.nativeId,n.startChar,n.endChar,n.semanticVec,n.semanticSpace ORDER BY n.id",vec![("ids",selected())]).map_err(native)?;
    if rows.is_empty() {
        return Ok(("partial",json!({"capability":format!("jitk.resonance.{method}"),"executed":false,"algorithm_calls":0,"result_count":0,
            "results":[],"coverage":{"complete":false,"limitations":["Selected KP identities are inactive or unavailable"]}})));
    }
    let observations=db.q("MATCH (u:JUse) WHERE u.item IN $ids RETURN u.item,u.cue,u.day ORDER BY u.item,u.day,u.id",vec![("ids",selected())]).map_err(native)?;
    let mut histories: HashMap<String,Vec<f64>>=HashMap::new();
    let mut cues: HashMap<String,BTreeSet<String>>=HashMap::new();
    let now=if let Some(date)=a["date"].as_str(){
        let day=civil_days(date).ok_or_else(||fault("invalid_input","date must be YYYY-MM-DD"))?;
        (day+1) as f64 * 86_400_000.0 - 1.0
    } else {std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(|_|fault("invalid_time","System clock before Unix epoch"))?.as_millis() as f64};
    let mut limitations=Vec::new();
    for row in observations {
        let (Some(id),Some(cue),Some(day))=(row[0].as_str(),row[1].as_str(),row[2].as_str().and_then(civil_days)) else {
            limitations.push("Invalid recorded use observation excluded".to_string());continue
        };
        let timestamp=day as f64 * 86_400_000.0;
        if timestamp>now { limitations.push("Future recorded use observation excluded".to_string());continue }
        histories.entry(id.into()).or_default().push(timestamp);
        cues.entry(id.into()).or_default().insert(cue.into());
    }
    if rows.len()!=ids.len(){limitations.push("Some selected KP identities are inactive or unavailable".into())}
    let native_ids: Vec<String>=rows.iter().filter_map(|r|r[6].as_str().map(str::to_owned)).collect();
    let texts=crate::text::native_texts(db,&native_ids).map_err(native)?;
    let mut results=Vec::new();
    let mut algorithm_calls=0usize;
    let info=|row:&Vec<J>,text:&str| json!({"id":row[0],"source":{"key":row[1],"version":row[2]},"kind":row[3],"text":text,"experience":cues.get(row[0].as_str().unwrap_or("")).map(|x|x.iter().collect::<Vec<_>>()).unwrap_or_default()});
    let text=|row:&Vec<J>| -> String {
        if let Some(v)=row[5].as_str().filter(|s|!s.trim().is_empty()){return v.to_owned()}
        if let (Some(t),Some(a),Some(b))=(row[6].as_str().and_then(|i|texts.get(i)),row[7].as_i64(),row[8].as_i64()){return crate::text::cp_slice(t,a,b)}
        row[4].as_str().unwrap_or("").to_owned()
    };
    if method=="lucid_core" {
        use lucid_core::retrieval::{RetrievalConfig,RetrievalInput};
        let (space,probe)=crate::similarity::semantic_query(question)?.ok_or_else(||fault("missing_input","Lucid Core needs a nonempty compatible semantic probe embedding"))?;
        let probe:Vec<f64>=probe.into_iter().map(f64::from).collect();
        let mut memories=Vec::new();let mut accesses=Vec::new();let mut kps=Vec::new();
        for row in &rows {
            let id=row[0].as_str().unwrap_or("");
            let body=text(row);
            let recorded=row[9].as_array().filter(|_|row[10].as_str()==Some(space.as_str()))
                .and_then(|v|v.iter().map(J::as_f64).collect::<Option<Vec<_>>>());
            let embedding=match recorded {
                Some(v) => Some(v),
                None if !body.trim().is_empty() => crate::similarity::semantic_query(&body)?.filter(|(sp,_)|sp==&space).map(|(_,v)|v.into_iter().map(f64::from).collect()),
                _=>None
            };
            let Some(v)=embedding.filter(|v|v.len()==probe.len()&&v.iter().all(|x|x.is_finite())) else {
                limitations.push(format!("No compatible memory embedding: {id}"));continue
            };
            memories.push(v); accesses.push(histories.get(id).cloned().unwrap_or_default()); kps.push(info(row,&body));
        }
        if accesses.iter().all(Vec::is_empty) { limitations.push("No recorded learned-use histories for the selected KPs".into()) }
        // JEdge currently carries typed relations, not verified learned association strengths.
        // Do not manufacture weights or access timestamps.
        limitations.push("No recorded weighted association input; Lucid Core runs without spreading edges".into());
        let input=RetrievalInput{probe_embedding:&probe,memory_embeddings:&memories,access_histories_ms:&accesses,
            emotional_weights:&[],decay_rates:&[],working_memory_boosts:&[],associations:&[],current_time_ms:now};
        let config=RetrievalConfig{max_results:limit,..Default::default()};
        if memories.is_empty() {
            limitations.push("No compatible memory embeddings; Lucid Core retrieval was not executed".into());
        } else {
            let candidates=algorithms::learned_use(&input,&config);
            algorithm_calls+=1;
            for candidate in candidates {
                let mut kp=kps[candidate.index].clone();
                kp["score"]=json!(candidate.total_activation);kp["activation"]=json!(candidate);
                results.push(kp);
            }
        }
    } else {
        let query:BTreeSet<String>=crate::text::words(question).into_iter().collect();
        if query.is_empty(){return Err(fault("missing_input","Question contains no comparable tokens"))}
        let mut tversky=Tversky::default();
        if let Some(v)=a["alpha"].as_f64(){tversky.alpha=v}
        if let Some(v)=a["beta"].as_f64(){tversky.beta=v}
        if let Some(v)=a["bias"].as_f64(){tversky.bias=v}
        for row in &rows {
            let body=text(row);
            let mut candidate:BTreeSet<String>=crate::text::words(&body).into_iter().collect();
            if let Some(learned)=cues.get(row[0].as_str().unwrap_or("")) {
                for cue in learned {candidate.extend(crate::text::words(cue));}
            }
            if candidate.is_empty(){limitations.push(format!("No comparable tokens: {}",row[0]));continue}
            let score=match method {
                "overlap"=>algorithms::overlap(&query,&candidate),
                "tversky"=>algorithms::tversky(&query,&candidate,&tversky),
                "jaccard"=>algorithms::jaccard(&query,&candidate),
                _=>unreachable!()
            };
            algorithm_calls+=1;
            let mut kp=info(row,&body);kp["score"]=json!(score);results.push(kp);
        }
        // Order by the library's result; no additional scoring or rank fusion.
        results.sort_by(|a,b|b["score"].as_f64().unwrap_or(0.0).total_cmp(&a["score"].as_f64().unwrap_or(0.0)).then(a["id"].as_str().cmp(&b["id"].as_str())));
        results.truncate(limit);
    }
    let complete=limitations.is_empty();
    Ok((if complete {"completed"}else{"partial"},json!({"capability":format!("jitk.resonance.{method}"),
        "executed":algorithm_calls>0,"algorithm_calls":algorithm_calls,"result_count":results.len(),
        "results":results,"coverage":{"complete":complete,"limitations":limitations}})))
}

/// Legacy activation calls the actual Lucid Core adapter, not the removed scoring model.
pub fn activate(db: &Db, a: &J) -> Done {
    capability(db,"resonance_lucid_core",&json!({"capability":"jitk.resonance.lucid_core","question":a["cue"],"limit":a["limit"],"date":a["date"]}))
}

// ---------------------------------------------------------------- resonance_reset

/// resonance_reset_ladybug: clear learned use, for the whole project or the given current ids, and
/// replace the receipt signing key so earlier receipts cannot put it back. One transaction; no
/// knowledge table is touched.
pub fn reset(db: &Db, a: &J) -> Done {
    crate::reset::confirmed(a, "resonance_reset")?;
    let ids: Option<Vec<Value>> = a["ids"].as_array().map(|x| x.iter().filter_map(J::as_str).map(s).collect());
    let list = |i: &[Value]| vec![("ids", Value::List(lbug::LogicalType::String, i.to_vec()))];
    if let Some(ids) = &ids {
        let current = db.q("MATCH (n:JItem) WHERE n.id IN $ids AND n.active=true RETURN n.id", list(ids)).map_err(native)?;
        if current.len() != ids.len() { return Err(fault("invalid_input", "Reset selection must contain active IDs in the bound project; nothing changed")) }
    }
    let (sel, params) = match &ids { Some(i) => (" WHERE u.item IN $ids", list(i)), None => ("", vec![]) };
    let cleared = db.q(&format!("MATCH (u:JUse){sel} RETURN count(u)"), params.clone()).map_err(native)?.first().and_then(|r| r[0].as_i64()).unwrap_or(0);
    let mut key = [0u8; 32];
    std::io::Read::read_exact(&mut std::fs::File::open("/dev/urandom").map_err(|e| fault("native_error", e.to_string()))?, &mut key).map_err(|e| fault("native_error", e.to_string()))?;
    let tx = db.begin().map_err(native)?;
    tx.q(&format!("MATCH (u:JUse){sel} DELETE u"), params).map_err(|e| fault("read_only", format!("resonance_reset requires a writable database: {e}")))?;
    // A database that never signed a receipt has no key to replace.
    let key = crate::admit::value_list(crate::admit::encode(&json!(hex::encode(key))));
    tx.q("MATCH (c:JConfig {id:'mcp_receipt_key'}) SET c.value=$v", vec![("v", key)]).map_err(native)?;
    tx.commit().map_err(|e| crate::ops::write_fault("commit", e))?;
    Ok((if cleared == 0 { "no_op" } else { "completed" }, json!({"receipt": {"scope": a["scope"], "cleared_learned_use": cleared,
        "resonance_effect": "cleared", "receipts": "earlier retrieval receipts are no longer valid", "knowledge": "unchanged"}})))
}

// ---------------------------------------------------------------- resonance_reinforce

/// Verify a signed retrieval receipt `nonce.hmac(key, json([authority,id,version,nonce]))` issued
/// by resolve for this exact id and its current version. Constant-time MAC comparison.
fn receipt_valid(db: &Db, id: &str, version: &str, receipt: &str) -> Result<bool, Fault> {
    let Some((nonce, tag)) = receipt.split_once('.') else { return Ok(false) };
    if nonce.len() != 32 || !nonce.bytes().all(|b| b.is_ascii_hexdigit()) { return Ok(false) }
    let Ok(tag) = hex::decode(tag) else { return Ok(false) };
    let Some(secret) = db.config("mcp_receipt_key").map_err(native)? else { return Ok(false) };
    let key = hex::decode(secret.as_str().unwrap_or("")).map_err(|_| fault("corrupt_record", "receipt key"))?;
    let msg = serde_json::to_string(&json!([db.authority, id, version, nonce])).unwrap_or_default();
    let mut mac = Hmac::<Sha256>::new_from_slice(&key).map_err(|_| fault("corrupt_record", "receipt key"))?;
    mac.update(msg.as_bytes());
    Ok(mac.verify_slice(&tag).is_ok())
}

/// resonance_reinforce_ladybug: record one independent successful retrieval for a cue.
pub fn reinforce(db: &Db, a: &J) -> Done {
    let (id, cue, rid) = (a["id"].as_str().unwrap_or(""), a["cue"].as_str().unwrap_or(""), a["retrieval_id"].as_str().unwrap_or(""));
    if cue.trim().is_empty() || rid.trim().is_empty() { return Err(fault("invalid_input", "cue and retrieval_id are required")) }
    let row = db.q("MATCH (n:JItem {id:$id}) RETURN n.active,n.version", vec![("id", s(id))]).map_err(native)?;
    let Some(r) = row.first() else { return Err(fault("invalid_identity", "unknown_id")) };
    if r[0].as_bool() != Some(true) { return Err(fault("version_conflict", "record is not current; resolve the current position first")) }
    let version = r[1].as_str().unwrap_or("").to_string();
    // One receipt counts once (docs/resonance.md: a retry must not double-count).
    let key = crate::text::sha_hex(crate::admit::dump(&json!([id, rid])).as_bytes());
    let existing = db.q("MATCH (u:JUse {id:$k}) RETURN u.item,u.cue,u.day", vec![("k", s(&key))]).map_err(native)?;
    if let Some(e) = existing.first() {
        if e[0].as_str() != Some(id) || e[1].as_str() != Some(cue) { return Err(fault("duplicate_conflict", "this retrieval_id already reinforced a different id or cue")) }
        let day = e[2].as_str().unwrap_or("").to_string();
        let n = count(db, id, cue, &day)?;
        return Ok(("no_op", json!({"receipt": {"id": id, "date": day, "cue": cue, "count": n, "status": "already_recorded"}})));
    }
    if !receipt_valid(db, id, &version, rid)? {
        return Err(fault("invalid_input", "retrieval_id is not a valid receipt from a successful resolve of this id's current version; a result obtained only through resonance is not eligible"));
    }
    let day = iso_date(today());
    // The day's count is read before the write; the acknowledged CREATE adds exactly one, so the
    // receipt needs no read-back after the native acknowledgement (native-ingestion.md:48).
    let prior = count(db, id, cue, &day)?;
    let tx = db.begin().map_err(native)?;
    tx.q("CREATE (u:JUse {id:$k,item:$i,cue:$c,day:$d})", vec![("k", s(&key)), ("i", s(id)), ("c", s(cue)), ("d", s(&day))])
        .map_err(|e| if e.to_lowercase().contains("read-only") || e.to_lowercase().contains("read only") { fault("read_only", format!("resonance_reinforce requires a writable database: {e}")) } else { native(e) })?;
    tx.commit().map_err(|e| crate::ops::write_fault("commit", e))?;
    let n = prior + 1;
    Ok(("completed", json!({"receipt": {"id": id, "date": day, "cue": cue, "count": n, "status": "recorded"}})))
}

fn count(db: &Db, id: &str, cue: &str, day: &str) -> Result<i64, Fault> {
    Ok(db.q("MATCH (u:JUse) WHERE u.item=$i AND u.cue=$c AND u.day=$d RETURN count(u)", vec![("i", s(id)), ("c", s(cue)), ("d", s(day))])
        .map_err(native)?.first().and_then(|r| r[0].as_i64()).unwrap_or(0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_round_trip() {
        for d in ["1970-01-01", "2000-02-29", "2026-11-28", "2026-12-31"] { assert_eq!(iso_date(civil_days(d).unwrap()), d) }
        for d in ["2026-02-30", "2026-13-01", "26-11-28", "2026-1-1", "2025-02-29"] { assert!(civil_days(d).is_none(), "{d}") }
    }
}
