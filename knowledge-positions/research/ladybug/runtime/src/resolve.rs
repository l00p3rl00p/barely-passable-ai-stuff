//! Resolve (spec §3.2): the one ordinary read that acquires and verifies an original.
//! Get never reads originals; Resolve fetches the exact registered locator, checks the whole
//! source digest against the recorded version and the span digest against the recorded
//! evidence, and only then returns bytes. It never writes.
//!
//! Remote access keeps the established safety rules (remote_sources.direct_https): https only,
//! no query/fragment/userinfo, no redirects, public addresses only unless the owner approved
//! the host (JITK_LADYBUG_REMOTE_HOSTS), a byte cap (JITK_LADYBUG_REMOTE_MAX_BYTES, default
//! 8 MiB), a 20 s bound, and exact framing. Any other source is read only when the host configured a
//! route for it (languages/rust/access; `routed` says which reads take it and so skip these rules).
//! A locator without a route, and any original that refuses access, gets the generic login hand-off
//! (`login`): no provider-specific code.
use base64::Engine;
use hmac::{Hmac, KeyInit, Mac};
use serde_json::{json, Value as J};
use sha2::{Digest, Sha256};
use std::io::Read;
use std::net::{IpAddr, ToSocketAddrs};
use std::time::Duration;
use ureq::unversioned::resolver::{ResolvedSocketAddrs, Resolver};

use crate::db::Db;
use crate::ops::{fault, Done, Fault};

const TIMEOUT: Duration = Duration::from_secs(20);

/// remote_sources.public_address
fn public(ip: IpAddr) -> bool {
    let ip = match ip { IpAddr::V6(v6) => v6.to_ipv4_mapped().map(IpAddr::V4).unwrap_or(IpAddr::V6(v6)), x => x };
    match ip {
        IpAddr::V4(a) => !(a.is_private() || a.is_loopback() || a.is_link_local() || a.is_broadcast() || a.is_documentation()
            || a.is_unspecified() || a.is_multicast() || a.octets()[0] == 0 || (a.octets()[0] == 100 && (a.octets()[1] & 0xc0) == 64)
            || a.octets()[0] >= 240 || (a.octets()[0] == 192 && a.octets()[1] == 0 && a.octets()[2] == 0) || (a.octets()[0] == 198 && (a.octets()[1] & 0xfe) == 18)),
        IpAddr::V6(a) => {
            let s = a.segments();
            !(a.is_loopback() || a.is_unspecified() || a.is_multicast() || (s[0] & 0xfe00) == 0xfc00 || (s[0] & 0xffc0) == 0xfe80
                || (s[0] & 0xffc0) == 0xfec0 || s[0] == 0x2002 || (s[0] == 0x2001 && s[1] == 0) || (s[0] == 0x2001 && s[1] == 0xdb8) || (s[0] & 0xe000) != 0x2000)
        }
    }
}

/// remote_sources.https_url: returns (host, port, path).
fn https_url(url: &str) -> Result<(String, u16, String), &'static str> {
    if url.trim() != url || url.chars().any(|c| (c as u32) < 33 || c as u32 == 127 || matches!(c, '\\' | '?' | '#')) { return Err("source_locator_invalid") }
    let rest = url.strip_prefix("https://").ok_or("source_locator_invalid")?;
    let (netloc, path) = rest.split_at(rest.find('/').unwrap_or(rest.len()));
    if netloc.is_empty() || netloc.contains('@') || netloc.contains('%') { return Err("source_locator_invalid") }
    let (host, port) = match netloc.rsplit_once(':') {
        Some((h, p)) if !h.ends_with(']') || netloc.starts_with('[') => (h.to_string(), p.parse::<u16>().map_err(|_| "source_locator_invalid")?),
        _ => (netloc.to_string(), 443),
    };
    if host.is_empty() || port == 0 { return Err("source_locator_invalid") }
    Ok((host.trim_matches(|c| c == '[' || c == ']').to_lowercase(), port, if path.is_empty() { "/".into() } else { path.into() }))
}

fn approved(host: &str, port: u16, netloc_lower: &str) -> bool {
    let hosts: Vec<String> = std::env::var("JITK_LADYBUG_REMOTE_HOSTS").unwrap_or_default().split(',').map(|h| h.trim().to_lowercase()).filter(|h| !h.is_empty()).collect();
    let endpoint = if port == 443 { host.to_string() } else { netloc_lower.to_string() };
    hosts.contains(&endpoint)
}

/// remote_sources.protected_address: an approval never grants a private address a public name resolves to.
fn protected_ok(host: &str, ip: IpAddr, approved: bool) -> bool {
    if !approved || ip.is_multicast() || ip.is_unspecified() { return false }
    if host == "localhost" { return ip.is_loopback() }
    host.parse::<IpAddr>().map(|h| h == ip).unwrap_or(false)
}

/// Destination-bound resolver: every address the connection may use passes the address policy.
/// ureq 3 resolver seam (`unversioned::resolver::Resolver`): the policy filters the resolved set.
#[derive(Debug)]
struct Bound { approved: bool }
impl Resolver for Bound {
    fn resolve(&self, uri: &ureq::http::Uri, _: &ureq::config::Config, _: ureq::unversioned::transport::NextTimeout) -> Result<ResolvedSocketAddrs, ureq::Error> {
        let auth = uri.authority().ok_or(ureq::Error::HostNotFound)?;
        let host = auth.host().trim_matches(|c| c == '[' || c == ']').to_lowercase();
        let netloc = format!("{}:{}", auth.host(), auth.port_u16().unwrap_or(443));
        let mut addrs = self.empty();
        for a in netloc.to_socket_addrs().map_err(ureq::Error::Io)? {
            if public(a.ip()) || protected_ok(&host, a.ip(), self.approved) { let _ = addrs.try_push(a); } // at most 16 addresses (ureq capacity)
        }
        if addrs.is_empty() { return Err(ureq::Error::Io(std::io::Error::other("source_host_not_allowed"))) }
        Ok(addrs)
    }
}

/// Fetch the exact original bytes of an https locator, or an access reason.
/// Byte cap for any original read (JITK_LADYBUG_REMOTE_MAX_BYTES, default 8 MiB).
fn max_bytes() -> usize { std::env::var("JITK_LADYBUG_REMOTE_MAX_BYTES").ok().and_then(|v| v.parse().ok()).unwrap_or(8 * 1024 * 1024) }

pub fn fetch(url: &str) -> Result<Vec<u8>, J> { fetch_typed(url).map(|r| r.0) }

/// Whether the host's configured access (JITK_ACCESS_CONFIG) reads this locator. Off without that file.
/// A public address on a plain HTTP route keeps the hardened read below: it serves the same bytes with
/// the address and redirect rules. Any other route reads through its service, without those rules.
pub(crate) fn routed(url: &str) -> Result<bool, J> {
    let route = jitk_access::route(url).map_err(|reason| json!({"reason": reason}))?;
    Ok(route.is_some_and(|r| r.credentials || r.service != "http" || https_url(url).is_err()))
}

/// The sources a remote selection names: every file under it on a configured route, else the selection.
pub(crate) fn discover(selection: &str) -> Result<Vec<String>, J> {
    if !routed(selection)? { return Ok(vec![selection.to_string()]) }
    jitk_access::discover_blocking(selection).map_err(|reason| json!({"reason": reason}))
}

/// `fetch`, with the media type the response declares (without parameters).
pub(crate) fn fetch_typed(url: &str) -> Result<(Vec<u8>, Option<String>), J> {
    let fail = |reason: &str, status: Option<u16>| { let mut d = json!({"reason": reason}); if let Some(s) = status { d["http_status"] = json!(s) } d };
    let cap = max_bytes();
    if !(1..=64 * 1024 * 1024).contains(&cap) { return Err(fail("invalid remote byte limit", None)) }
    if routed(url)? {
        let (raw, media) = jitk_access::read_typed_blocking(url, cap).map_err(|reason| fail(&reason, None))?;
        return Ok((raw, media.map(|v| v.split(';').next().unwrap_or("").trim().to_ascii_lowercase())))
    }
    if !url.starts_with("https://") { return Err(fail("login_required", None)) }
    let (host, port, _) = https_url(url).map_err(|r| fail(r, None))?;
    let netloc = url.strip_prefix("https://").and_then(|r| r.split('/').next()).unwrap_or("").to_lowercase();
    // ureq 3: no redirects followed (a 3xx is returned, then refused below); status codes are
    // returned, not raised, so every status maps to the same reasons as before.
    let config = ureq::Agent::config_builder().max_redirects(0).timeout_global(Some(TIMEOUT)).user_agent("JITK-Ladybug/0.5")
        .http_status_as_error(false).build();
    let agent = ureq::Agent::with_parts(config, ureq::unversioned::transport::DefaultConnector::default(), Bound { approved: approved(&host, port, &netloc) });
    let resp = match agent.get(url).header("Accept-Encoding", "identity").call() {
        Ok(r) => r,
        Err(e) => { let t = e.to_string(); return Err(fail(if t.contains("source_host_not_allowed") { "source_host_not_allowed" }
            else if matches!(e, ureq::Error::Timeout(_)) { "source_request_timeout" }
            else if matches!(e, ureq::Error::Protocol(_)) { "source_response_invalid" } else { "source_network_error" }, None)) }
    };
    let status = resp.status().as_u16();
    if status != 200 { return Err(fail(match status { 401 | 403 => "http_access_denied", 404 => "http_not_found_or_denied", 300..=399 => "http_redirect_refused", _ => "http_error" }, Some(status))) }
    let media = resp.headers().get("Content-Type").and_then(|v| v.to_str().ok()).map(|v| v.split(';').next().unwrap_or("").trim().to_ascii_lowercase());
    // Exact framing: a declared length must be consistent, within the cap, and fully delivered.
    let lengths: Vec<&str> = resp.headers().get_all("Content-Length").iter().map(|v| v.to_str().unwrap_or("")).collect();
    let expected = if lengths.is_empty() { None } else {
        if resp.headers().contains_key("Transfer-Encoding") || lengths.iter().any(|v| v.trim().is_empty() || !v.trim().bytes().all(|b| b.is_ascii_digit())) { return Err(fail("source_response_invalid", None)) }
        let n: usize = lengths[0].trim().parse().map_err(|_| fail("source_response_invalid", None))?;
        if lengths.iter().any(|v| v.trim().parse::<usize>().ok() != Some(n)) { return Err(fail("source_response_invalid", None)) }
        if n > cap { return Err(fail("source_too_large", None)) }
        Some(n)
    };
    let mut raw = Vec::new();
    resp.into_body().into_with_config().limit(u64::MAX).reader().take(cap as u64 + 1).read_to_end(&mut raw).map_err(|_| fail("source_response_incomplete", None))?;
    if raw.len() > cap { return Err(fail("source_too_large", None)) }
    if expected.is_some_and(|n| n != raw.len()) { return Err(fail("source_response_incomplete", None)) }
    Ok((raw, media))
}

/// Selective local resolution: verify the complete source incrementally while retaining
/// only the requested span. The source remains authoritative; no replica is written.
fn verified_local_span(p: &std::path::Path, start: usize, end: usize, version: &str) -> Result<Vec<u8>, J> {
    if start > end || end > max_bytes() { return Err(json!({"reason":"corrupt_record"})) }
    let mut file = std::fs::File::open(p).map_err(|e| json!({"reason":e.to_string()}))?;
    let mut hash = Sha256::new();
    let mut buf = [0u8; 65536];
    let mut pos = 0usize;
    let mut span = Vec::new();
    loop {
        let n = file.read(&mut buf).map_err(|e| json!({"reason":e.to_string()}))?;
        if n == 0 { break }
        let next = pos.checked_add(n).ok_or_else(|| json!({"reason":"source_too_large"}))?;
        if next > max_bytes() { return Err(json!({"reason":"source_too_large"})) }
        hash.update(&buf[..n]);
        let a = start.max(pos);
        let b = end.min(next);
        if a < b { span.extend_from_slice(&buf[a-pos..b-pos]); }
        pos = next;
    }
    if format!("sha256:{}", hex::encode(hash.finalize())) != version { return Err(json!({"reason":"source_changed"})) }
    if end > pos { return Err(json!({"reason":"corrupt_record"})) }
    Ok(span)
}

fn sha(b: &[u8]) -> String { hex::encode(Sha256::digest(b)) }

/// Signed retrieval receipt with the database's existing MCP signing key (mcp_seam.receipt).
/// Resolve performs no write: without a key there is no receipt, stated in the result.
fn receipt(db: &Db, id: &str, version: &str) -> Result<Option<String>, Fault> {
    let Some(secret) = db.config("mcp_receipt_key").map_err(|e| fault("native_error", e))? else { return Ok(None) };
    let key = hex::decode(secret.as_str().unwrap_or("")).map_err(|_| fault("corrupt_record", "receipt key"))?;
    let mut nonce = [0u8; 16];
    std::fs::File::open("/dev/urandom").and_then(|mut f| f.read_exact(&mut nonce)).map_err(|e| fault("native_error", e.to_string()))?;
    let nonce = hex::encode(nonce);
    let msg = serde_json::to_string(&json!([db.authority, id, version, nonce])).unwrap();
    let mut mac = Hmac::<Sha256>::new_from_slice(&key).map_err(|_| fault("corrupt_record", "receipt key"))?;
    mac.update(msg.as_bytes());
    Ok(Some(format!("{nonce}.{}", hex::encode(mac.finalize().into_bytes()))))
}

/// Local original under the admitted root. The key is a relative POSIX path recorded at
/// admission; after resolving symlinks the file must still lie inside the root.
/// A source key is a relative path that cannot leave its root.
pub(crate) fn contained_key(key: &str) -> bool {
    let rel = std::path::Path::new(key);
    !key.is_empty() && !rel.is_absolute() && rel.components().all(|c| matches!(c, std::path::Component::Normal(_)))
}

fn local_path(root: &str, key: &str) -> Result<std::path::PathBuf, J> {
    let rel = std::path::Path::new(key);
    if !contained_key(key) {
        return Err(json!({"reason": "source key is not a relative path inside the root"}));
    }
    let root = std::fs::canonicalize(root).map_err(|e| json!({"reason": format!("originals root unavailable: {e}")}))?;
    let p = std::fs::canonicalize(root.join(rel)).map_err(|e| json!({"reason": format!("original unavailable: {e}")}))?;
    if !p.starts_with(&root) { return Err(json!({"reason": "original resolves outside the admitted root"})) }
    Ok(p)
}

/// Bounded read of a local original (same byte cap as remote fetches).
fn read_local(p: &std::path::Path) -> Result<Vec<u8>, J> {
    let cap = max_bytes();
    let f = std::fs::File::open(p).map_err(|e| json!({"reason": e.to_string()}))?;
    let mut raw = Vec::new();
    f.take(cap as u64 + 1).read_to_end(&mut raw).map_err(|e| json!({"reason": e.to_string()}))?;
    if raw.len() > cap { return Err(json!({"reason": "original exceeds the configured byte limit"})) }
    Ok(raw)
}

/// The scheme of a source locator (`https`, `s3`, ...): letters, digits, `+ - .`, at least two
/// characters (so a Windows drive letter is not a scheme). None = a local path.
pub fn scheme(locator: &str) -> Option<&str> {
    let (s, _) = locator.split_once(':')?;
    (s.len() >= 2 && s.chars().next().is_some_and(|c| c.is_ascii_alphabetic()) && s.chars().all(|c| c.is_ascii_alphanumeric() || "+-.".contains(c))).then_some(s)
}

/// A remote locator: any scheme except `file`.
pub fn is_remote(locator: &str) -> bool { scheme(locator).is_some_and(|s| !s.eq_ignore_ascii_case("file")) }

/// A source that needs a login: a locator other than public HTTPS that the host configured no route
/// for, or an original that refuses access. The typed hand-off for the human; no
/// provider adapter and no provider special case. The provider is the locator's HTTPS host, else
/// its scheme. No credentials anywhere (locators, arguments, results, git): the human signs in
/// with the provider and repeats the call. The runtime does not wait for it and never retries.
pub fn login(locator: &str) -> J {
    let https = locator.starts_with("https://");
    let provider = if https { locator["https://".len()..].split('/').next().unwrap_or("").to_string() } else { scheme(locator).unwrap_or("").to_string() };
    json!({"code": "login_required", "locator": locator, "provider": provider,
        "sign_in": if https { json!(format!("https://{provider}/")) } else { J::Null }, "who": "human",
        "automatic_retry": false, "blocking": false,
        "next": "sign in with the provider in your own browser or client, make the original readable to this runtime by that provider's normal means, then repeat the call; other sources were not held up",
        "credentials": "never accepted in locators, tool arguments, results or git"})
}

/// Whether a read failure means "needs a login" (then carries the hand-off), else None.
pub fn needs_login(locator: &str, d: &J) -> Option<J> {
    let reason = d["reason"].as_str().unwrap_or("");
    (reason == "http_access_denied" || jitk_access::login_required(reason)).then(|| login(locator))
}

/// The original bytes of one admitted source and its locator: remote originals over hardened
/// HTTPS, local originals from the admitted root (shared by resolve and verify). Err = the reason
/// it could not be read; the caller decides whether that is a failure or unchecked coverage.
pub fn read_original(db: &Db, key: &str) -> Result<(Vec<u8>, String), J> {
    match db.config(&format!("remote:{key}")).map_err(|e| json!({"reason": e}))? {
        Some(meta) => {
            let url = meta["url"].as_str().unwrap_or("").to_string();
            // The key is derived from the locator at admission; a registration that no longer
            // derives it would serve another source's bytes under this key.
            if crate::text::remote_key(&url).as_deref() != Some(key) { return Err(json!({"reason": "corrupt_record: the registered locator does not derive this source key"})) }
            Ok((fetch(&url).map_err(|mut d| { if let Some(l) = needs_login(&url, &d) { d["login"] = l } d })?, url))
        }
        None => {
            let root = db.config("scope").map_err(|e| json!({"reason": e}))?.and_then(|s| s["root"].as_str().map(str::to_string));
            let Some(root) = root else { return Err(json!({"reason": "no originals root recorded for this database"})) };
            let p = local_path(&root, key)?;
            Ok((read_local(&p)?, format!("file://{}", p.display())))
        }
    }
}

/// Evidence for one page of search hits (retrieval.search with verification "original", the
/// default): each distinct original is read once, web originals in parallel, then every hit's
/// recorded byte span is cut from it only if the source digest and the span digest both match.
/// A hit that cannot be verified stays a candidate lead and says why. Returns the number verified.
pub fn attach_evidence(db: &Db, results: &mut [J]) -> Result<usize, Fault> {
    // Same original-resolution semantics as Python materialize_page. Use the existing
    // resolver, including parser-native positions and its integrity checks. Share originals
    // across the page; acquire remote originals concurrently through the hardened HTTPS client.
    let keys: std::collections::BTreeSet<String> = results.iter().filter(|r|r["currency"]!="exact")
        .filter_map(|r|r["source"]["key"].as_str().map(str::to_string)).collect();
    let mut originals=std::collections::HashMap::new();
    let mut failures=std::collections::HashMap::new();
    let mut web=Vec::new();
    for key in keys {
        let url=db.config(&format!("remote:{key}")).map_err(|e|fault("native_error",e))?
            .and_then(|m|m["url"].as_str().map(str::to_string));
        match url {
            Some(u) if u.starts_with("https://")=>web.push((key,u)),
            _=>match read_original(db,&key){
                Ok((raw,url))=>{let digest=format!("sha256:{}",sha(&raw)); originals.insert(key,(raw,url,digest));}
                Err(e)=>{failures.insert(key,e);}
            }
        }
    }
    for chunk in web.chunks(16){
        let got:Vec<_>=std::thread::scope(|sc|{
            let handles:Vec<_>=chunk.iter().map(|(_,u)|sc.spawn(move||fetch(u))).collect();
            handles.into_iter().map(|h|h.join().unwrap_or_else(|_|Err(json!({"reason":"source_network_error"})))).collect()
        });
        for ((key,url),result) in chunk.iter().zip(got){
            match result{
                Ok(raw)=>{let digest=format!("sha256:{}",sha(&raw));originals.insert(key.clone(),(raw,url.clone(),digest));}
                Err(e)=>{failures.insert(key.clone(),e);}
            }
        }
    }
    let mut verified=0;
    let mut page=Page::of(results.iter().filter(|r|r["currency"]!="exact").map(|r|&r["id"]));
    for hit in results.iter_mut().filter(|r|r["currency"]!="exact"){
        let key=hit["source"]["key"].as_str().unwrap_or("").to_string();
        if let Some(e)=failures.get(&key){hit["evidence_status"]=e.clone();continue;}
        let id=hit["id"].clone();
        match resolve_one(db,&json!({"id":id}),&mut originals,&mut page){
            Ok((_,data))=>{
                let source=&data["source"];
                hit["currency"]=json!("exact");hit["verification"]=json!("original");
                hit["locator"]=source["locator"]["url"].clone();
                if let Some(t)=source["text"].as_str(){
                    // Python's contextual evidence cap; larger originals remain resolvable by ID.
                    if t.len()<=1400{
                        let mut evidence=json!({"text":t,"native_span":source["span"]});
                        if let Some(integrity)=source["integrity"].as_object(){
                            for (k,v) in integrity{evidence[k]=v.clone();}
                        }
                        if let Some(span)=source["span"]["span"].as_array(){
                            if source["integrity"]["span_sha256"].as_str()==Some(sha(t.as_bytes()).as_str()){evidence["byte_span"]=json!(span);}
                        }
                        hit["evidence"]=evidence;
                    }else{hit["evidence_status"]=json!("verified_excerpt_exceeds_context_limit; resolve ID for full evidence");}
                }
                // A discovery that now sits on a wider passage says so, with the text it was accepted for.
                if let Some(at)=accepted_elsewhere(db,&id)?{hit["accepted_for"]=at;}
                verified+=1;
            }
            Err(e)=>{hit["evidence_status"]=json!({"code":e.code,"message":e.message});}
        }
    }
    Ok(verified)
}

/// Where a position's discoveries were accepted, for those another reading put on a wider passage.
fn accepted_elsewhere(db: &Db, id: &J) -> Result<Option<J>, Fault> {
    let rows = db.q("MATCH (n:JItem {id:$id}) WHERE n.touch>=2 AND n.record IS NOT NULL RETURN n.record", vec![("id", lbug::Value::String(id.as_str().unwrap_or("").into()))]).map_err(|e| fault("native_error", e))?;
    let Some(r) = rows.first() else { return Ok(None) };
    let record = crate::values::decode(&r[0], None).map_err(|e| fault("corrupt_record", e))?;
    let at: Vec<J> = record["findings"].as_array().into_iter().flatten().filter_map(|f| {
        let was = &f["binding_history"].as_array()?.last()?["accepted_at"];
        was["now"].as_str().filter(|n| n.contains("wider"))?;
        Some(json!({"finding": f["explanation"], "quote": f["evidence_quote"], "text": was["text"], "kind": was["kind"], "now": was["now"]}))
    }).collect();
    Ok((!at.is_empty()).then(|| json!(at)))
}

/// resolve_ladybug: verified original span for a recorded byte-addressable position.
pub fn resolve(db: &Db, a: &J) -> Done {
    let mut originals = std::collections::HashMap::new();
    if let Some(ids) = a["ids"].as_array() {
        let mut sources = Vec::with_capacity(ids.len());
        let mut page = Page::of(ids.iter());
        for id in ids {
            let (_, data) = resolve_one(db, &json!({"id":id}), &mut originals, &mut page)?;
            sources.push(data["source"].clone());
        }
        return Ok(("completed", json!({"sources":sources})));
    }
    resolve_one(db, a, &mut originals, &mut Page::default())
}

/// The positions resolved together. Native text is verified against the whole recorded observation, so each
/// observation is read once and gives the text of every position the page asks of it, not once per position.
#[derive(Default)]
struct Page { ids: Vec<String>, read: std::collections::HashMap<String, Result<std::collections::HashMap<String, crate::native_text::Unit>, &'static str>> }
impl Page {
    fn of<'a>(ids: impl Iterator<Item = &'a J>) -> Page { Page { ids: ids.filter_map(|i| i.as_str().map(str::to_string)).collect(), ..Default::default() } }

    fn unit(&mut self, db: &Db, (key, version, unit_key): (&str, &str, &str)) -> Result<Option<&crate::native_text::Unit>, &'static str> {
        let native_id = crate::text::identity(&db.authority, key, version, "native", "source");
        if !self.read.contains_key(&native_id) {
            let mut wanted: std::collections::BTreeSet<String> = [unit_key.to_string()].into();
            if self.ids.len() > 1 {
                let ids = lbug::Value::List(lbug::LogicalType::String, self.ids.iter().cloned().map(lbug::Value::String).collect());
                let rows = db.q("UNWIND $ids AS i MATCH (n:JItem {id:i}) WHERE n.sourceKey=$k AND n.version=$v AND n.startByte IS NULL RETURN n.unitKey",
                    vec![("ids", ids), ("k", lbug::Value::String(key.into())), ("v", lbug::Value::String(version.into()))]).map_err(|_| "incomplete_native_payload")?;
                wanted.extend(rows.iter().filter_map(|r| r[0].as_str().map(str::to_string)));
            }
            // Streamed one native row at a time (crate::obs_stream); only the addressed units are kept.
            let mut found = std::collections::HashMap::new();
            let read = crate::obs_stream::rows(db, &native_id, &mut |p, row| {
                for k in &wanted {
                    if !found.contains_key(k) { if let Some(u) = crate::native_text::row_units(p, row, Some(k))?.into_iter().next() { found.insert(k.clone(), u); } }
                }
                Ok(())
            }).map(|_| found);
            self.read.insert(native_id.clone(), read);
        }
        self.read[&native_id].as_ref().map(|units| units.get(unit_key)).map_err(|code| *code)
    }
}

fn resolve_one(db: &Db, a: &J, originals: &mut std::collections::HashMap<String,(Vec<u8>,String,String)>, page: &mut Page) -> Done {
    let id = a["id"].as_str().unwrap_or("");
    let rows = db.q("MATCH (n:JItem {id:$id}) WHERE n.touch IS NOT NULL RETURN n.sourceKey,n.version,n.startByte,n.endByte,n.locationUnit,n.spanHash,n.kind,n.unitKey,n.active",
        vec![("id", lbug::Value::String(id.into()))]).map_err(|e| fault("native_error", e))?;
    let Some(r) = rows.first() else { return Err(fault("invalid_identity", "unknown_id")) };
    let (key, version, kind) = (r[0].as_str().unwrap_or(""), r[1].as_str().unwrap_or(""), r[6].as_str().unwrap_or(""));
    if crate::text::identity(&db.authority, key, version, kind, r[7].as_str().unwrap_or("")) != id { return Err(fault("corrupt_record", "identity does not match recorded position")) }
    let failed = |code: &'static str, access: Option<J>| { let mut f = fault(code, "Original span could not be resolved"); if let Some(x) = access { f.message = format!("Original span could not be resolved: {x}") } f };
    // Reference-only local byte positions need not materialize the original.
    if page.ids.is_empty() { if let (Some(s), Some(e)) = (r[2].as_u64(), r[3].as_u64()) {
        if db.config(&format!("remote:{key}")).map_err(|e| fault("native_error", e))?.is_none() {
            if let Some(root) = db.config("scope").map_err(|e| fault("native_error", e))?.and_then(|v| v["root"].as_str().map(str::to_string)) {
                let p = local_path(&root, key).map_err(|d| failed("source_inaccessible", Some(d)))?;
                let b = verified_local_span(&p, s as usize, e as usize, version).map_err(|d| failed(match d["reason"].as_str() { Some("source_changed") => "source_changed", Some("corrupt_record") => "corrupt_record", _ => "source_inaccessible" }, Some(d)))?;
                let span_sha = sha(&b);
                if Some(span_sha.as_str()) != r[5].as_str() { return Err(failed("corrupt_record", None)) }
                let retrieval_id = if r[8].as_bool() == Some(true) { receipt(db, id, version)? } else { None };
                return Ok(("completed", json!({"source":{"id":id,"kind":kind,
                    "locator":{"authority":db.authority,"key":key,"version":version,"url":format!("file://{}",p.display())},"version":version,
                    "integrity":{"source_sha256":version.trim_start_matches("sha256:"),"span_sha256":span_sha},
                    "span":{"status":"known","unit":r[4],"span":[s,e]},
                    "bytes_base64":base64::engine::general_purpose::STANDARD.encode(&b),"text":String::from_utf8_lossy(&b),"retrieval_id":retrieval_id}})));
            }
        }
    }
    }
    if !originals.contains_key(key) {
        let (raw, url) = read_original(db, key).map_err(|d| failed(if d.get("login").is_some() { "login_required" } else { "source_inaccessible" }, Some(d)))?;
        let digest = format!("sha256:{}", sha(&raw));
        originals.insert(key.to_string(), (raw,url,digest));
    }
    let (raw, url, digest) = originals.get(key).expect("acquired source");
    let url = url.as_str();
    if digest != version { return Err(failed("source_changed", None)) }
    let (Some(s), Some(e)) = (r[2].as_u64(), r[3].as_u64()) else {
        // Non-byte-addressable position (Office XML node, PDF page, transcoded text): resolve against
        // the verified original and its stable parser observation (LESSONS-LEARNED-AND-APPLIED.md:139),
        // in the parser's own coordinates. A position without native text stays unresolved.
        let unit = page.unit(db, (key, version, r[7].as_str().unwrap_or("")))
            .map_err(|code| failed(if code == "source_changed" { "source_changed" } else { "corrupt_record" }, Some(json!({"reason": code}))))?;
        let Some(u) = unit else { return Err(failed("unresolved_location", Some(json!({"reason": "this position carries no native text unit (no byte span and no parser text)"})))) };
        let ev = crate::native_text::evidence(u, version);
        let retrieval_id = if r[8].as_bool() == Some(true) { receipt(db, id, version)? } else { None };
        return Ok(("completed", json!({"source": {"id": id, "kind": kind,
            "locator": {"authority": db.authority, "key": key, "version": version, "url": url}, "version": version,
            "integrity": {"source_sha256": ev["source_sha256"], "span_sha256": ev["span_sha256"], "text_sha256": ev["text_sha256"]},
            "span": u.location, "bytes_base64": base64::engine::general_purpose::STANDARD.encode(&u.bytes), "text": u.text, "retrieval_id": retrieval_id}})));
    };
    let (s, e) = (s as usize, e as usize);
    if !(s <= e && e <= raw.len()) { return Err(failed("corrupt_record", None)) }
    let b = &raw[s..e];
    let span_sha = sha(b);
    // Reference mode keeps no copy, so no span hash either; the whole original was checked above.
    if r[5].as_str().is_some_and(|h| h != span_sha) { return Err(failed("corrupt_record", None)) }
    let retrieval_id = if r[8].as_bool() == Some(true) { receipt(db, id, version)? } else { None };
    Ok(("completed", json!({"source": {"id": id, "kind": kind,
        "locator": {"authority": db.authority, "key": key, "version": version, "url": url}, "version": version,
        "integrity": {"source_sha256": version.trim_start_matches("sha256:"), "span_sha256": span_sha},
        "span": {"status": "known", "unit": r[4], "span": [s, e]},
        "bytes_base64": base64::engine::general_purpose::STANDARD.encode(b), "text": String::from_utf8_lossy(b), "retrieval_id": retrieval_id}})))
}

#[cfg(test)]
mod tests {
    use super::*;
    /// ureq 3 port: the address policy's refusal reaches the caller with its own reason through
    /// the Resolver seam (not rewritten to a generic network error). No listener is needed: the
    /// resolver refuses before any connection. Unapproved loopback by literal and by name, and a private range.
    #[test]
    fn unapproved_private_address_is_refused_by_the_resolver() {
        for url in ["https://127.0.0.1/x", "https://localhost:8443/x", "https://10.0.0.1/x"] {
            let e = fetch(url).expect_err(url);
            assert_eq!(e["reason"], "source_host_not_allowed", "{url}: {e}");
        }
    }
    #[test]
    fn address_policy() {
        for a in ["127.0.0.1", "10.1.2.3", "192.168.0.1", "169.254.1.1", "100.64.0.1", "::1", "fe80::1", "fc00::1", "::ffff:10.0.0.1", "0.0.0.0"] {
            assert!(!public(a.parse().unwrap()), "{a} must not be public");
        }
        for a in ["8.8.8.8", "140.82.112.3", "2606:4700::1111"] { assert!(public(a.parse().unwrap()), "{a} is public") }
    }
    #[test]
    fn local_paths_stay_inside_root() {
        let d = std::env::temp_dir().join(format!("jitk-resolve-{}", std::process::id()));
        std::fs::create_dir_all(d.join("a")).unwrap();
        std::fs::write(d.join("a/x.md"), b"hi").unwrap();
        let r = d.to_str().unwrap();
        assert!(local_path(r, "a/x.md").is_ok());
        for k in ["../etc/passwd", "/etc/passwd", "a/../../x", "", "./a/x.md"] { assert!(local_path(r, k).is_err(), "{k}") }
        #[cfg(unix)] { std::os::unix::fs::symlink("/etc", d.join("esc")).unwrap(); assert!(local_path(r, "esc/hosts").is_err()) }
        std::fs::remove_dir_all(&d).unwrap();
    }
    #[test]
    fn locator_rules() {
        for u in ["http://x.com/a", "https://u@x.com/a", "https://x.com/a?b", "https://x.com/a#b", "https://x.com:0/a", " https://x.com/a"] { assert!(https_url(u).is_err(), "{u}") }
        assert_eq!(https_url("https://raw.githubusercontent.com/a/b").unwrap(), ("raw.githubusercontent.com".into(), 443, "/a/b".into()));
    }
}
