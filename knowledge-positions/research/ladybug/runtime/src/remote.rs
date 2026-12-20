//! Remote source admission for scan_ladybug (explicit HTTPS sources, ingest or reference mode).
//!
//! The original is acquired once through `crate::resolve::fetch` (https only, public addresses
//! unless owner-approved, no redirects, exact framing, JITK_LADYBUG_REMOTE_MAX_BYTES cap), the
//! source is registered as JConfig `remote:<key>` = {url, mode} (the registration resolve,
//! ranked, verify, enrich and list_sources already read), and admitted by the same writer as
//! local sources (`admit::admit_one`): both modes store the complete native observation once
//! (native-ingestion.md:32); reference mode also records the external locator and stable
//! observation digest, and resolve reads the verified original.
//! An existing source never silently changes mode (capabilities remote_sources.mode_change).
use lbug::Value;
use serde_json::{json, Map, Value as J};

use crate::db::Db;
use crate::ops::{fault, unsupported, Done};


/** Repository discovery is separate from file admission. All resulting originals are
 * immutable commit-pinned raw URLs; the existing fetch and writer enforce the same
 * access, size, digest and reference-mode rules as individual remote files.
 */
pub fn scan(db: &Db, a: &J, selections: &[String]) -> Done {
    if selections.iter().any(|x| !crate::resolve::is_remote(x)) {
        return Err(if selections.iter().all(|x| x.contains("://") && !x.starts_with("file:")) { unsupported("remote locators need a host access route or a direct HTTPS locator") }
            else { fault("invalid_input", "mixed local and remote selections; scan remote sources in their own call") });
    }
    let mode = a["source_mode"].as_str().unwrap_or("ingest");
    let mut rows = vec![];
    let mut discovered = Vec::new();
    let mut repositories = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for selection in selections {
        match jitk_access::discover_blocking(selection) {
            Ok(files) => {
                repositories.push(json!({"url":selection,"files_discovered":files.len()}));
                for url in files { if seen.insert(url.clone()) { discovered.push(url); } }
            }
            // No host route for this locator: the locator itself is the single source to try.
            Err(reason) if jitk_access::unrouted(&reason) => { if seen.insert(selection.clone()) { discovered.push(selection.clone()); } }
            Err(error) => rows.push(match crate::resolve::needs_login(selection, &json!({"reason":error})) {
                Some(login) => json!({"key":null,"url":selection,"status":"login_required","login":login,"reason":error}),
                None => json!({"key":null,"url":selection,"status":"failed","error":error}),
            }),
        }
    }
    for url in &discovered {
        // A source that needs a login is handed to the human and the other sources continue.
        let Some(key) = crate::text::remote_key(url) else { rows.push(json!({"key":null,"url":url,"status":"failed","error":"source_locator_invalid"})); continue };
        let prior = db.config(&format!("remote:{key}")).map_err(|e| fault("native_error", e))?;
        if let Some(p) = &prior {
            if p["url"].as_str() != Some(url.as_str()) || p["mode"].as_str() != Some(mode) {
                rows.push(json!({"key": key, "url": url, "status": "failed", "error": format!("source already registered in {} mode; an existing source never silently changes mode (explicit reset and re-admission required)", p["mode"].as_str().unwrap_or("?"))}));
                continue;
            }
        }
        let raw = match crate::resolve::fetch(url) {
            Ok(raw) => raw,
            Err(d) => {
                rows.push(match crate::resolve::needs_login(url, &d) {
                    Some(login) => json!({"key": key, "url": url, "status": "login_required", "login": login}),
                    None => json!({"key": key, "url": url, "status": "failed", "error": format!("source_inaccessible: {}", d["reason"].as_str().unwrap_or("unknown"))}),
                });
                continue
            }
        };
        if prior.is_none() {
            let meta = json!({"url": url, "mode": mode});
            // Explicit transaction: its COMMIT is classified (db::Tx::commit); an unacknowledged
            // registration is unknown_outcome, not a plain failure. A repeat finds it registered.
            let reg = || -> Result<(), String> {
                let tx = db.begin()?;
                tx.q("MERGE (c:JConfig {id:$id}) SET c.value=$v", vec![("id", Value::String(format!("remote:{key}"))), ("v", crate::admit::value_list(crate::admit::encode(&meta, None)))])?;
                tx.commit()
            };
            reg().map_err(|e| crate::ops::write_fault("remote source registration", e))?;
        }
        let reference = if mode == "reference" { Some(url.as_str()) } else { None };
        let mut r = crate::admit::admit_one(db, &key, &raw, reference).unwrap_or_else(|e| crate::admit::error_row(&key, e));
        r["url"] = json!(url); r["mode"] = json!(mode);
        rows.push(r);
    }
    // A remote source whose admission commit was not acknowledged is "unknown" (the fetch is a
    // read and happens before any write, so a fetch failure is a known failure with no effect).
    let unknown = rows.iter().any(|r| r["status"] == "unknown");
    let failures: Vec<J> = rows.iter().filter(|r| r["status"] == "failed" || r["status"] == "unknown").cloned().collect();
    let logins: Vec<J> = rows.iter().filter(|r| r["status"] == "login_required").map(|r| r["login"].clone()).collect();
    let admitted: i64 = rows.iter().filter(|r| r["status"] == "admitted").map(|r| r["count"].as_i64().unwrap_or(0)).sum();
    let emitted = rows.iter().filter(|r| r["status"] == "admitted").count();
    let mut receipt = Map::new();
    for (k, v) in [("emitted", json!(emitted)), ("admitted", json!(admitted)), ("sources_completed", json!(rows.iter().filter(|r| matches!(r["status"].as_str(), Some("admitted" | "unchanged"))).count())),
        ("failures", json!(failures)), ("sources", json!(rows)), ("changed", json!(emitted)),
        ("unchanged", json!(rows.iter().filter(|r| r["status"] == "unchanged").count())), ("removed", json!(0)),
        ("completion", json!(failures.is_empty())), ("observed_links", json!(0)),
        ("limitations", json!(["remote cross-document URL links are not materialized"]))] { receipt.insert(k.into(), v); }
    receipt.insert("repositories".into(), json!(repositories));
    let omissions = repositories.iter().any(|r| r["omitted"].as_array().is_some_and(|v| !v.is_empty()));
    if omissions { receipt.insert("completion".into(), json!(false)); }
    // Same outcome rule as local scan (admit::scan): unresolved findings make the run partial.
    let retired = crate::admit::retired_notes(&rows);
    if !retired.is_empty() { receipt.insert("unresolved_findings".into(), json!(retired)); }
    if !logins.is_empty() { receipt.insert("login_required".into(), json!(logins)); receipt.insert("completion".into(), json!(false)); }
    let outcome = if unknown { "unknown" } else if !failures.is_empty() { if emitted > 0 { "partial" } else { "failed" } } else if !retired.is_empty() || omissions { "partial" } else if !logins.is_empty() { if rows.len() > logins.len() { "partial" } else { "blocked" } } else if admitted == 0 { "no_op" } else { "completed" };
    let code = if failures.iter().all(|f| f["error"].as_str().is_some_and(|e| e.contains("changes mode"))) { "duplicate_conflict" } else { "source_inaccessible" };
    if outcome == "failed" { return Err(fault(code, failures.iter().filter_map(|f| f["error"].as_str()).collect::<Vec<_>>().join("; "))) }
    Ok((outcome, json!({"receipt": receipt})))
}
