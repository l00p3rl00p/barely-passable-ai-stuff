//! Remote source admission for scan_ladybug (explicit remote sources, ingest or reference mode).
//!
//! The original is acquired once through `crate::resolve::fetch` (https with public addresses unless
//! owner-approved, no redirects, exact framing; or a route the host configured; both within the
//! JITK_LADYBUG_REMOTE_MAX_BYTES cap), the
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

pub fn scan(db: &Db, a: &J, selections: &[String]) -> Done {
    if selections.iter().any(|x| !crate::resolve::is_remote(x)) {
        return Err(if selections.iter().all(|x| x.contains("://") && !x.starts_with("file:")) { unsupported("remote locators need https, or a route in the host's access configuration") }
            else { fault("invalid_input", "mixed local and remote selections; scan remote sources in their own call") });
    }
    let mode = a["source_mode"].as_str().unwrap_or("ingest");
    let mut rows = vec![];
    // A folder or repository on a configured route names the files under it; anything else names itself.
    let (mut urls, mut discovered): (Vec<String>, Vec<J>) = (vec![], vec![]);
    for sel in selections {
        match crate::resolve::discover(sel) {
            Ok(found) => {
                if found.as_slice() != std::slice::from_ref(sel) { discovered.push(json!({"url": sel, "files": found.len()})) }
                urls.extend(found);
            }
            Err(d) => rows.push(unread(None, sel, &d)),
        }
    }
    let mut seen = std::collections::HashSet::new();
    urls.retain(|u| seen.insert(u.clone()));
    for url in &urls {
        // Stopped by the caller or by shutdown: sources already admitted stay, the rest is named.
        if crate::touch1::stopping() {
            rows.push(json!({"key": null, "url": url, "status": "failed", "error": "cancelled: a stop was requested before this source was admitted"}));
            continue
        }
        let Some(key) = crate::text::remote_key(url) else {
            // One locator that cannot be recorded fails alone; the other sources continue.
            rows.push(json!({"key": null, "url": url, "status": "failed", "error": "source_locator_invalid: no query, fragment or backslash"}));
            continue
        };
        let prior = db.config(&format!("remote:{key}")).map_err(|e| fault("native_error", e))?;
        if let Some(p) = &prior {
            if p["url"].as_str() != Some(url.as_str()) || p["mode"].as_str() != Some(mode) {
                rows.push(json!({"key": key, "url": url, "status": "failed", "error": format!("source already registered in {} mode; an existing source never silently changes mode (explicit reset and re-admission required)", p["mode"].as_str().unwrap_or("?"))}));
                continue;
            }
        }
        let (raw, media) = match crate::resolve::fetch_typed(url) {
            Ok(r) => r,
            // A source that needs a login is handed to the human; the other sources continue.
            Err(d) => { rows.push(unread(Some(&key), url, &d)); continue }
        };
        if let Err(e) = guard(db, &key, url, &raw) {
            rows.push(json!({"key": key, "url": url, "status": "failed", "error": e}));
            continue;
        }
        if prior.is_none() {
            let mut meta = json!({"url": url, "mode": mode});
            // Only HTML, only for a route with no suffix (remote_sources.format_hint).
            if std::path::Path::new(&key).extension().is_none() && matches!(media.as_deref(), Some("text/html" | "application/xhtml+xml")) {
                meta["parser_hint"] = json!("html");
            }
            // Explicit transaction: its COMMIT is classified (db::Tx::commit); an unacknowledged
            // registration is unknown_outcome, not a plain failure. A repeat finds it registered.
            let reg = || -> Result<(), String> {
                let tx = db.begin()?;
                tx.q("MERGE (c:JConfig {id:$id}) SET c.value=$v", vec![("id", Value::String(format!("remote:{key}"))), ("v", crate::admit::value_list(crate::admit::encode(&meta)))])?;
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
    let keys: Vec<String> = rows.iter().filter(|r| r["status"] == "unchanged" || r["status"] == "admitted").filter_map(|r| r["key"].as_str().map(str::to_string)).collect();
    let carried = crate::maintain::carry_all(db, Some(&keys)); // as in admit::scan
    let unknown = rows.iter().any(|r| r["status"] == "unknown") || carried.as_ref().is_err_and(|e| crate::db::is_uncertain(e));
    let mut failures: Vec<J> = rows.iter().filter(|r| r["status"] == "failed" || r["status"] == "unknown").cloned().collect();
    let failed_rows = failures.len();
    failures.extend(carried.as_ref().err().map(|e| crate::admit::error_row("accepted discoveries", e.clone())));
    let logins: Vec<J> = rows.iter().filter(|r| r["status"] == "login_required").map(|r| r["login"].clone()).collect();
    let admitted: i64 = rows.iter().filter(|r| r["status"] == "admitted").map(|r| r["count"].as_i64().unwrap_or(0)).sum();
    let emitted = rows.iter().filter(|r| r["status"] == "admitted").count();
    let handed = crate::admit::handed_over(&rows);
    let mut receipt = Map::new();
    for (k, v) in [("emitted", json!(emitted)), ("admitted", json!(admitted)), ("sources_completed", json!(rows.len() - failed_rows - logins.len())),
        ("failures", json!(failures)), ("sources", json!(rows)), ("changed", json!(emitted)),
        ("unchanged", json!(rows.iter().filter(|r| r["status"] == "unchanged").count())), ("removed", json!(0)),
        ("completion", json!(failures.is_empty())), ("observed_links", json!(0)),
        ("limitations", json!(["links between sources are written by rescan (Focus Scan) or maintain, not by scan"]))] { receipt.insert(k.into(), v); }
    if !discovered.is_empty() { receipt.insert("discovered".into(), json!(discovered)); }
    if let Some(c) = carried.ok().filter(|c| !c.is_empty()) { receipt.insert("carried_findings".into(), json!(c)); }
    // Same outcome rule as local scan (admit::scan): unresolved findings make the run partial.
    let retired = crate::admit::retired_notes(&rows);
    if !retired.is_empty() { receipt.insert("unresolved_findings".into(), json!(retired)); }
    if !logins.is_empty() { receipt.insert("login_required".into(), json!(logins)); receipt.insert("completion".into(), json!(false)); }
    let outcome = if unknown { "unknown" } else if !failures.is_empty() { if rows.len() > failures.len() { "partial" } else { "failed" } } else if !retired.is_empty() { "partial" } else if !logins.is_empty() { if rows.len() > logins.len() { "partial" } else { "blocked" } } else if admitted == 0 && !handed { "no_op" } else { "completed" };
    let code = if failures.iter().all(|f| f["error"].as_str().is_some_and(|e| e.contains("changes mode"))) { "duplicate_conflict" }
        else if failures.iter().all(|f| f["error"].as_str().is_some_and(|e| e.starts_with("source_locator_invalid"))) { "invalid_input" } else { "source_inaccessible" };
    if outcome == "failed" { return Err(fault(code, failures.iter().filter_map(|f| f["error"].as_str()).collect::<Vec<_>>().join("; "))) }
    Ok((outcome, json!({"receipt": receipt})))
}

/// The row of a source that could not be read: a login hand-off when that is what it needs, else a failure.
fn unread(key: Option<&str>, url: &str, d: &J) -> J {
    match crate::resolve::needs_login(url, d) {
        Some(login) => json!({"key": key, "url": url, "status": "login_required", "login": login}),
        None => json!({"key": key, "url": url, "status": "failed", "error": format!("source_inaccessible: {}", d["reason"].as_str().unwrap_or("unknown"))}),
    }
}

/// A commit-addressed raw GitHub URL names fixed bytes (remote_sources.immutable_locator).
fn immutable_locator(url: &str) -> bool {
    let Some(rest) = url.strip_prefix("https://raw.githubusercontent.com/") else { return false };
    let parts: Vec<&str> = rest.split(['?', '#']).next().unwrap_or("").split('/').collect();
    parts.len() >= 4 && matches!(parts[2].len(), 40 | 64) && parts[2].bytes().all(|b| b.is_ascii_hexdigit())
}

/// Refusals made before a remote original is admitted: it never takes over a local original's key,
/// and bytes that differ under an immutable locator are a changed source, not a new version.
pub(crate) fn guard(db: &Db, key: &str, url: &str, raw: &[u8]) -> Result<(), String> {
    let scope = db.config("scope")?.unwrap_or(J::Null);
    if scope["root"].as_str().is_some_and(|r| std::path::Path::new(r).join(key).is_file()) {
        return Err("version_conflict: a local original holds this source key".into());
    }
    if immutable_locator(url) {
        let receipt = db.q("MATCH (r:JReceipt {sourceKey:$k}) RETURN r.version", vec![("k", Value::String(key.into()))])?;
        if receipt.first().and_then(|r| r[0].as_str()).is_some_and(|v| v != format!("sha256:{}", crate::text::sha_hex(raw))) {
            return Err("source_changed: the bytes behind a commit-pinned locator differ from the admitted version; nothing was written".into());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// No network: neither locator is fetched. A bad one alone is an invalid call, as before; beside
    /// another source it is that source's own failure.
    #[test]
    fn a_bad_locator_fails_its_own_row() {
        let path = crate::testdb::fresh("bad-locator", false);
        let db = Db::open(&path, false, false).unwrap();
        let bad = "https://example.org/a.md?raw=1".to_string();
        let (outcome, data) = scan(&db, &json!({}), &[bad.clone(), "elsewhere://bucket/b.md".into()]).map_err(|f| f.message).unwrap();
        let receipt = &data["receipt"];
        assert_eq!(outcome, "partial", "{receipt}");
        assert_eq!(receipt["failures"].as_array().unwrap().len(), 1, "{receipt}");
        assert_eq!(receipt["failures"][0]["url"], bad.as_str());
        assert_eq!(receipt["login_required"].as_array().unwrap().len(), 1, "{receipt}");
        assert_eq!(receipt["sources_completed"], 0);
        assert_eq!(receipt["completion"], false);
        assert_eq!(scan(&db, &json!({}), &[bad]).unwrap_err().code, "invalid_input");
        drop(db);
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    /// A folder on a configured route: its files are admitted, read back and recognized again, each
    /// under its own locator. The test's route is a local folder; no provider is reached.
    #[test]
    fn a_configured_route_is_scanned_and_read_back() {
        let path = crate::testdb::fresh("routed", false);
        let db = Db::open(&path, false, false).unwrap();
        let docs = path.parent().unwrap().join("docs");
        std::fs::create_dir_all(docs.join("a")).unwrap();
        std::fs::write(docs.join("one.md"), "# One\n").unwrap();
        std::fs::write(docs.join("a/two #2.md"), "# Two\n").unwrap();
        let cfg = path.parent().unwrap().join("access.json");
        // Other tests may run beside this one: these prefixes match nothing they use.
        std::fs::write(&cfg, json!({"sources": [
            {"prefix": "teststore://docs", "service": "fs", "options": {"root": docs.to_str().unwrap()}},
            {"prefix": "https://plain.invalid/docs", "service": "http", "options": {"endpoint": "https://plain.invalid"}},
            {"prefix": "https://login.invalid/docs", "service": "http", "options": {"endpoint": "https://login.invalid"}, "credentials": {"token": "PATH"}}]}).to_string()).unwrap();
        std::env::set_var("JITK_ACCESS_CONFIG", &cfg);
        // Plain HTTPS stays with the hardened read; only a route with a login leaves it.
        assert!(!crate::resolve::routed("https://plain.invalid/docs/a.md").unwrap());
        assert!(crate::resolve::routed("https://login.invalid/docs/a.md").unwrap());
        assert!(!crate::resolve::routed("https://elsewhere.invalid/a.md").unwrap());

        let folder = ["teststore://docs".to_string()];
        let (outcome, data) = scan(&db, &json!({}), &folder).map_err(|f| f.message).unwrap();
        let receipt = &data["receipt"];
        assert_eq!((outcome, receipt["emitted"].as_i64()), ("completed", Some(2)), "{receipt}");
        assert_eq!(receipt["discovered"][0]["files"], 2);
        for row in receipt["sources"].as_array().unwrap() {
            let (raw, url) = crate::resolve::read_original(&db, row["key"].as_str().unwrap()).unwrap();
            assert_eq!(url, row["url"].as_str().unwrap());
            assert!(raw.starts_with(b"# "));
        }
        assert_eq!(scan(&db, &json!({}), &folder).map_err(|f| f.message).unwrap().0, "no_op");
        // One missing file beside a good one is its own failure.
        let (outcome, data) = scan(&db, &json!({}), &["teststore://docs/none.md".into(), "teststore://docs/one.md".into()]).map_err(|f| f.message).unwrap();
        assert_eq!(outcome, "partial", "{data}");
        // Without the route the scheme is refused again, for its own sources only: the login hand-off.
        std::env::remove_var("JITK_ACCESS_CONFIG");
        let key = crate::text::remote_key("teststore://docs/one.md").unwrap();
        assert_eq!(crate::resolve::read_original(&db, &key).unwrap_err()["login"]["code"], "login_required");
        assert!(crate::resolve::read_original(&db, "guide.md").is_ok());
        drop(db);
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }
}
