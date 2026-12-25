//! Optional resonance profile (SDF docs/resonance.md, daily-bucket-v1): learned use recorded as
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
use std::collections::{BTreeMap, HashMap};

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

// ---------------------------------------------------------------- daily-bucket-v1 scoring

/// One recorded observation aggregate: (item id, cue, day number, count).
pub type Obs = (String, String, i64, i64);

/// A ranked activation: (id, score, winning cue, winning cue's unweighted total count).
pub type Ranked = (String, f64, String, i64);

/// Unicode word-run counts after case folding (the profile's tokenizer; crate::text::words is the
/// Python `re.findall(r'\w+', s.casefold())` port, declared in the capability limitation text).
fn counts(s: &str) -> HashMap<String, i64> {
    let mut m = HashMap::new();
    for w in crate::text::words(s) { *m.entry(w).or_insert(0) += 1 }
    m
}

/// daily-bucket-v1 activation over recorded observations at scoring day `t`.
/// S = cosine of word counts; M = sum n(c,d) * (1 + (t-d))^-0.5 over d <= t; A = ln M + ln S.
/// An item's score is its maximum eligible cue activation (ties: lexicographically greatest cue,
/// then count); items rank by score descending, then canonical ID ascending; then the bound.
pub fn rank(query: &str, obs: &[Obs], t: i64, limit: usize) -> Vec<Ranked> {
    let q = counts(query);
    let qn: i64 = q.values().map(|n| n * n).sum();
    if qn == 0 { return vec![] }
    // item -> cue -> [(elapsed days, count)], only observations on or before the scoring day.
    #[allow(clippy::type_complexity)]
    let mut by: BTreeMap<&str, BTreeMap<&str, Vec<(i64, i64)>>> = BTreeMap::new();
    for (id, cue, day, n) in obs {
        if *day > t || *n <= 0 { continue }
        by.entry(id).or_default().entry(cue).or_default().push((t - day, *n));
    }
    let mut out: Vec<Ranked> = vec![];
    for (id, cues) in by {
        let mut best: Option<(f64, &str, i64)> = None;
        for (cue, mut ob) in cues {
            // Sum in one order whatever order the rows arrived in, so identical histories tie exactly.
            ob.sort_unstable();
            let cv = counts(cue);
            let dot: i64 = q.iter().map(|(w, n)| n * cv.get(w).copied().unwrap_or(0)).sum();
            let cn: i64 = cv.values().map(|n| n * n).sum();
            if dot == 0 || cn == 0 { continue }
            let sim = dot as f64 / ((qn as f64) * (cn as f64)).sqrt();
            let mass: f64 = ob.iter().map(|(e, n)| *n as f64 * (1.0 + *e as f64).powf(-0.5)).sum();
            let cand = (mass.ln() + sim.ln(), cue, ob.iter().map(|(_, n)| n).sum::<i64>());
            let better = match best { None => true, Some(b) => cand.0 > b.0 || (cand.0 == b.0 && (cand.1 > b.1 || (cand.1 == b.1 && cand.2 > b.2))) };
            if better { best = Some(cand) }
        }
        if let Some((score, cue, count)) = best { out.push((id.to_string(), score, cue.to_string(), count)) }
    }
    out.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal).then_with(|| a.0.cmp(&b.0)));
    out.truncate(limit);
    out
}

// ---------------------------------------------------------------- resonance_activate

/// resonance_activate_ladybug: ranked recorded learned use for a cue; read-only.
pub fn activate(db: &Db, a: &J) -> Done {
    let cue = a["cue"].as_str().unwrap_or("");
    if cue.trim().is_empty() { return Err(fault("invalid_input", "cue must be a nonblank activity description")) }
    let limit = a["limit"].as_i64().unwrap_or(20);
    if !(1..=100).contains(&limit) { return Err(fault("invalid_input", "limit must be 1..100")) }
    let t = match a["date"].as_str() {
        None => today(),
        Some(d) => civil_days(d).ok_or_else(|| fault("invalid_input", "date must be a UTC calendar date YYYY-MM-DD"))?,
    };
    // Aggregate recorded observations natively: one row per (item, cue, day) with its count.
    let rows = db.q("MATCH (u:JUse),(i:JItem) WHERE u.item=i.id AND i.active=true RETURN u.item,u.cue,u.day,count(u)", vec![]).map_err(native)?;
    let mut obs: Vec<Obs> = Vec::with_capacity(rows.len());
    let mut invalid = 0usize;
    for r in rows {
        match (r[0].as_str(), r[1].as_str(), r[2].as_str().and_then(civil_days), r[3].as_i64()) {
            (Some(i), Some(c), Some(d), Some(n)) if !c.trim().is_empty() => obs.push((i.into(), c.into(), d, n)),
            _ => invalid += 1,
        }
    }
    let ranked = rank(cue, &obs, t, limit as usize);
    // Location from the recorded position (read-only; identity unchanged), never from the original.
    let ids: Vec<Value> = ranked.iter().map(|r| s(&r.0)).collect();
    let pos: HashMap<String, J> = if ids.is_empty() { HashMap::new() } else {
        db.q("MATCH (n:JItem) WHERE n.id IN $ids RETURN n.id,n.sourceKey,n.version,n.kind,n.locationUnit,n.startByte,n.endByte",
            vec![("ids", Value::List(lbug::LogicalType::String, ids))]).map_err(native)?
            .into_iter().map(|r| (r[0].as_str().unwrap_or("").to_string(), json!({
                "source": {"key": r[1], "version": r[2]}, "kind": r[3],
                "status": if r[5].is_null() { "unknown" } else { "known" }, "unit": r[4],
                "span": if r[5].is_null() { J::Null } else { json!([r[5], r[6]]) }}))).collect()
    };
    let results: Vec<J> = ranked.iter().map(|(id, score, c, n)| json!({"id": id, "score": score, "cue": c, "count": n,
        "location": pos.get(id).cloned().unwrap_or(J::Null)})).collect();
    let mut limitations: Vec<String> = vec![];
    if invalid > 0 { limitations.push(format!("{invalid} recorded observation aggregates had an invalid cue, date or count and were excluded")) }
    Ok(("completed", json!({"results": results, "scoring_date": iso_date(t), "profile": "daily-bucket-v1",
        "coverage": {"complete": invalid == 0, "limitations": limitations},
        "meaning": "Recorded learned use, a lead toward possibly reusable prior experience; absence is not a knowledge gap. Activation changed nothing."})))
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
    let key = crate::admit::value_list(crate::admit::encode(&json!(hex::encode(key)), None));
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

    /// docs/resonance.md "Portable reference checks", scoring date 2026-11-28, tolerance 1e-9.
    #[test]
    fn portable_reference_checks() {
        let t = civil_days("2026-11-28").unwrap();
        let o = |i: &str, c: &str, d: &str, n: i64| (i.to_string(), c.to_string(), civil_days(d).unwrap(), n);
        let obs = vec![o("A", "rust graph", "2026-11-28", 2), o("B", "rust graph", "2026-11-27", 1), o("C", "unrelated", "2026-11-28", 100)];
        let r = rank("rust graph", &obs, t, 20);
        assert_eq!(r.len(), 2, "C excluded (zero similarity)");
        assert_eq!(r[0].0, "A"); assert!((r[0].1 - std::f64::consts::LN_2).abs() < 1e-9); assert_eq!(r[0].3, 2);
        assert_eq!(r[1].0, "B"); assert!((r[1].1 - (-0.34657359028)).abs() < 1e-9); assert_eq!(r[1].3, 1);
        let a = rank("rust", &obs, t, 20);
        assert_eq!(a[0].0, "A"); assert!((a[0].1 - 0.34657359028).abs() < 1e-9);
        // A second eligible cue with lower activation does not change A's winning score.
        let mut more = obs.clone(); more.push(o("A", "rust graph extra words", "2026-11-01", 1));
        let m = rank("rust graph", &more, t, 20);
        assert!((m[0].1 - std::f64::consts::LN_2).abs() < 1e-9); assert_eq!(m[0].2, "rust graph");
        // Empty state and observations after the scoring date.
        assert!(rank("rust graph", &[], t, 20).is_empty());
        assert!(rank("rust graph", &[o("A", "rust graph", "2026-11-29", 5)], t, 20).is_empty());
        // Identical histories tie exactly, whatever order their rows arrive in.
        let mut mixed: Vec<Obs> = vec![];
        for (item, days) in [("B", ["2025-01-15", "2026-11-01", "2026-11-27", "2026-11-28"]), ("A", ["2026-11-28", "2026-11-27", "2026-11-01", "2025-01-15"])] {
            mixed.extend(days.iter().map(|d| o(item, "rust", d, 1)));
        }
        let same = rank("rust", &mixed, t, 20);
        assert_eq!((same[0].0.as_str(), same[1].0.as_str()), ("A", "B"));
        assert_eq!(same[0].1.to_bits(), same[1].1.to_bits());
        // Deterministic tie order: equal scores rank by canonical ID ascending.
        let tie = rank("rust", &[o("Z", "rust", "2026-11-28", 1), o("Y", "rust", "2026-11-28", 1)], t, 20);
        assert_eq!((tie[0].0.as_str(), tie[1].0.as_str()), ("Y", "Z"));
    }

    #[test]
    fn dates_round_trip() {
        for d in ["1970-01-01", "2000-02-29", "2026-11-28", "2026-12-31"] { assert_eq!(iso_date(civil_days(d).unwrap()), d) }
        for d in ["2026-02-30", "2026-13-01", "26-11-28", "2026-1-1", "2025-02-29"] { assert!(civil_days(d).is_none(), "{d}") }
    }
}
