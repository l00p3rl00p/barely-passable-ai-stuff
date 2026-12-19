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
fn github_repository(url: &str) -> Option<(&str, &str)> {
    let rest = url.strip_prefix("https://github.com/")?.trim_end_matches('/');
    let (owner, repo) = rest.split_once('/')?;
    let repo = repo.strip_suffix(".git").unwrap_or(repo);
    let valid = |s: &str| !s.is_empty() && s != "." && s != ".." &&
        s.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'));
    (valid(owner) && valid(repo)).then_some((owner, repo))
}

fn segment(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

fn github_json(url: &str) -> Result<J, String> {
    let raw = crate::resolve::fetch(url).map_err(|d| format!("repository discovery: {d}"))?;
    serde_json::from_slice(&raw).map_err(|e| format!("invalid GitHub discovery response: {e}"))
}

fn git_sha(v: &J) -> Result<&str, String> {
    v.as_str().filter(|s| s.len() == 40 && s.bytes().all(|b| b.is_ascii_hexdigit()))
        .ok_or_else(|| "repository discovery returned no valid Git object SHA".into())
}

fn expand_repository(owner: &str, repo: &str) -> Result<(Vec<String>, Vec<J>, String), String> {
    let api = format!("https://api.github.com/repos/{owner}/{repo}");
    let meta = github_json(&api)?;
    let branch = meta["default_branch"].as_str().filter(|s| !s.is_empty())
        .ok_or("repository discovery returned no default branch")?;
    let commit = github_json(&format!("{api}/commits/{}", segment(branch)))?;
    let revision = git_sha(&commit["sha"])?.to_string();
    let root = git_sha(&commit["commit"]["tree"]["sha"])?.to_string();
    let mut todo = vec![(String::new(), root)];
    let mut files = Vec::new();
    let mut omitted = Vec::new();
    while let Some((prefix, sha)) = todo.pop() {
        let tree = github_json(&format!("{api}/git/trees/{sha}"))?;
        if tree["truncated"].as_bool() != Some(false) {
            return Err("GitHub returned an incomplete tree; repository discovery refused".into());
        }
        let entries = tree["tree"].as_array().ok_or("missing GitHub tree entries")?;
        for entry in entries {
            let name = entry["path"].as_str().filter(|s| !s.is_empty() && *s != "." && *s != ".." && !s.contains('/'))
                .ok_or("invalid GitHub tree entry path")?;
            let path = if prefix.is_empty() { segment(name) } else { format!("{prefix}/{}", segment(name)) };
            match (entry["type"].as_str(), entry["mode"].as_str()) {
                (Some("tree"), Some("040000")) => todo.push((path, git_sha(&entry["sha"])?.to_string())),
                (Some("blob"), Some("100644" | "100755")) => files.push(format!("https://raw.githubusercontent.com/{owner}/{repo}/{revision}/{path}")),
                _ => omitted.push(json!({"path":path,"type":entry["type"],"mode":entry["mode"],"reason":"not a regular repository file (symlink, submodule or unsupported entry)"})),
            }
        }
    }
    files.sort();
    Ok((files, omitted, revision))
}

#[cfg(test)]
mod repository_tests {
    use super::*;
    #[test]
    fn repository_root_only() {
        assert_eq!(github_repository("https://github.com/owner/repo.git/"), Some(("owner", "repo")));
        assert_eq!(github_repository("https://github.com/owner/repo/blob/main/a.rs"), None);
        assert_eq!(github_repository("https://github.com.evil/owner/repo"), None);
        assert_eq!(github_repository("https://github.com/owner/.."), None);
    }
    #[test]
    fn encode_path_segments() {
        assert_eq!(segment("a b#?.rs"), "a%20b%23%3F.rs");
        assert_eq!(segment("main/feature"), "main%2Ffeature");
    }
}

pub fn scan(db: &Db, a: &J, selections: &[String]) -> Done {
    if selections.iter().any(|x| !crate::resolve::is_remote(x)) {
        return Err(if selections.iter().all(|x| x.contains("://") && !x.starts_with("file:")) { unsupported("only HTTPS remote locators are admitted") }
            else { fault("invalid_input", "mixed local and remote selections; scan remote sources in their own call") });
    }
    let mode = a["source_mode"].as_str().unwrap_or("ingest");
    let mut rows = vec![];
    let mut discovered = Vec::new();
    let mut repositories = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for selection in selections {
        if let Some((owner, repo)) = github_repository(selection) {
            match expand_repository(owner, repo) {
                Ok((files, omitted, revision)) => {
                    tracing::debug!(repository=%selection, files=files.len(), phase="repository_discovered");
                    repositories.push(json!({"url":selection,"revision":revision,"files_discovered":files.len(),"omitted":omitted}));
                    for url in files { if seen.insert(url.clone()) { discovered.push(url); } }
                }
                Err(error) => rows.push(json!({"key":null,"url":selection,"status":"failed","error":error})),
            }
        } else if seen.insert(selection.clone()) { discovered.push(selection.clone()); }
    }
    for url in &discovered {
        // A provider that needs a login: hand it to the human and continue with the other sources.
        if !url.starts_with("https://") { rows.push(json!({"key": null, "url": url, "status": "login_required", "login": crate::resolve::login(url)})); continue }
        let Some(key) = crate::text::remote_key(url) else { return Err(fault("invalid_input", format!("source_locator_invalid: {url}"))) };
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
