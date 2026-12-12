//! Automatic touch 1 on the hosted owner, and the one-writer rule.
//!
//! SDF core/lifecycle.md:70: "Prioritize faithful scan, emit and touch-0 admission; expose admitted
//! knowledge immediately without waiting for enrichment or maintenance. Run deterministic
//! enrichment independently in background when hosted ... Select affected items or verified
//! pending units, not a recurring full-corpus semantic job. Report incomplete, unsupported and
//! conflicting results". After an intake (scan, rescan, import_okf, reset_*) commits on the hosted
//! owner, one bounded `enrich_deterministic` job for the affected sources is queued to a single
//! background worker. The worker reuses `crate::enrich::enrich_deterministic` unchanged (same
//! selection, integrity checks, set-based writes and touch accounting).
//!
//! Ladybug runs one write transaction at a time, so every mutating MCP call and every worker
//! batch takes the same process-wide writer lock (`writer()`): intake and touch 1 never overlap.
//! State is owner-local and transient (like ranked snapshots): it reports queued/running/terminal
//! outcomes and failures, and is not a durable queue; pending positions stay selectable by an
//! explicit `enrich_deterministic_ladybug` after a restart.
use serde_json::{json, Value as J};
use std::collections::HashMap;
use std::sync::mpsc::{channel, Sender};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};

use crate::db::Db;

static WRITER: Mutex<()> = Mutex::new(());
/// Set by the owner's shutdown drain: the worker stops at the next batch boundary (each batch is
/// one native transaction) and starts nothing new.
static STOPPING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Whether a shutdown asked touch 1 to stop (checked between batches by enrich_deterministic).
pub fn stopping() -> bool { STOPPING.load(std::sync::atomic::Ordering::SeqCst) }

/// Shutdown (review F5): stop touch 1 at a transaction boundary within `deadline`. Sets the stop
/// flag, then takes the writer lock, which a batch holds until it commits; the lock is then kept
/// (the guard is leaked) until the process exits, so no later write transaction can start.
/// false = the deadline passed while a batch was still writing (that uncommitted transaction is
/// not applied: the process exits without committing it).
pub fn stop(deadline: std::time::Instant) -> bool {
    STOPPING.store(true, std::sync::atomic::Ordering::SeqCst);
    loop {
        match WRITER.try_lock() {
            Ok(g) => { std::mem::forget(g); return true }
            Err(std::sync::TryLockError::Poisoned(e)) => { std::mem::forget(e.into_inner()); return true }
            Err(std::sync::TryLockError::WouldBlock) if std::time::Instant::now() < deadline => std::thread::sleep(std::time::Duration::from_millis(20)),
            Err(_) => return false,
        }
    }
}
static QUEUE: OnceLock<Mutex<Sender<Job>>> = OnceLock::new();
static STATE: Mutex<Option<HashMap<String, J>>> = Mutex::new(None);
/// Bound on worker calls for one job (each call is itself bounded to 64 batches of 256 positions).
const MAX_CALLS: usize = 64;

struct Job { db: Arc<Db>, sources: Option<Vec<String>>, trigger: String }

/// The process-wide writer lock (one native write transaction at a time).
pub fn writer() -> MutexGuard<'static, ()> { WRITER.lock().unwrap_or_else(|e| e.into_inner()) }

fn now() -> f64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs_f64()).unwrap_or(0.0) }

fn set(name: &str, f: impl FnOnce(&mut J)) -> J {
    let mut g = STATE.lock().unwrap_or_else(|e| e.into_inner());
    let m = g.get_or_insert_with(HashMap::new);
    let e = m.entry(name.to_string()).or_insert_with(|| json!({}));
    f(e);
    e.clone()
}

/// Start the single background worker. Called once by the hosted owner (shared-service) only.
pub fn start() {
    let (tx, rx) = channel::<Job>();
    if QUEUE.set(Mutex::new(tx)).is_err() { return }
    std::thread::Builder::new().name("jitk-touch1".into()).spawn(move || {
        for job in rx { run(job) }
    }).expect("touch-1 worker thread");
}

fn run(job: Job) {
    let name = job.db.name();
    set(&name, |e| { e["state"] = json!("running"); e["started_at"] = json!(now()); });
    let mut args = json!({"scope": {"project": job.db.authority}});
    if let Some(k) = &job.sources { args["sources"] = json!(k) }
    let (mut affected, mut no_op, mut calls) = (0u64, 0u64, 0usize);
    let (mut failures, mut limitations, mut last): (Vec<J>, Vec<J>, String) = (vec![], vec![], String::new());
    let terminal = loop {
        if stopping() { break "stopped" }
        calls += 1;
        let r = { let _w = writer(); crate::enrich::enrich_deterministic(&job.db, &args) };
        match r {
            // An unacknowledged batch commit is reported as unknown, not failed, and the worker
            // does not replay it; the next trigger (or an explicit enrich_deterministic) reselects
            // whatever is still pending, which is a no-op for a batch that did apply.
            Err(f) => { failures.push(json!({"code": f.code, "message": f.message})); break if f.outcome == "unknown" { "unknown" } else { "failed" } }
            Ok((outcome, d)) => {
                let rc = &d["receipt"];
                let progress = rc["affected"].as_u64().unwrap_or(0) + rc["no_op"].as_u64().unwrap_or(0);
                affected += rc["affected"].as_u64().unwrap_or(0); no_op += rc["no_op"].as_u64().unwrap_or(0);
                failures = rc["failures"].as_array().cloned().unwrap_or_default();
                limitations = rc["limitations"].as_array().cloned().unwrap_or_default();
                last = outcome.to_string();
                set(&name, |e| { e["affected"] = json!(affected); e["no_op"] = json!(no_op); e["calls"] = json!(calls); });
                // More pending work only while a call made progress; a persistent failure stops here.
                if stopping() { break "stopped" }
                if outcome != "partial" || progress == 0 || calls >= MAX_CALLS { break if outcome == "partial" || !failures.is_empty() { "partial" } else { outcome } }
            }
        }
    };
    let _ = last;
    set(&name, |e| {
        e["state"] = json!(terminal); e["finished_at"] = json!(now()); e["affected"] = json!(affected); e["no_op"] = json!(no_op);
        e["calls"] = json!(calls); e["failures"] = json!(failures); e["limitations"] = json!(limitations); e["trigger"] = json!(job.trigger);
    });
}

/// Queue touch 1 after a committed intake. Returns what the receipt tells the caller.
/// `sources`: the affected source keys (None = every pending position of the database).
pub fn schedule(db: &Arc<Db>, trigger: &str, sources: Option<Vec<String>>) -> J {
    let Some(q) = QUEUE.get() else {
        return json!({"state": "not_scheduled", "reason": "automatic touch 1 runs on the hosted owner (shared-service); call enrich_deterministic_ladybug for this scope"});
    };
    if sources.as_ref().is_some_and(|s| s.is_empty()) { return json!({"state": "not_needed", "reason": "no source was admitted or changed"}) }
    let name = db.name();
    let st = set(&name, |e| {
        *e = json!({"state": "pending", "trigger": trigger, "queued_at": now(), "sources": sources.as_ref().map(|s| s.len()),
            "status": "status_ladybug mode:summary reports data.deterministic_enrichment"});
    });
    let sent = q.lock().unwrap_or_else(|e| e.into_inner()).send(Job { db: db.clone(), sources, trigger: trigger.to_string() });
    if sent.is_err() { return set(&name, |e| { e["state"] = json!("failed"); e["failures"] = json!([{"code": "native_failure", "message": "touch-1 worker unavailable"}]); }) }
    st
}

/// Current automatic touch-1 state for a database (status), or the not-hosted explanation.
pub fn status(db: &Db) -> J {
    if QUEUE.get().is_none() { return json!({"state": "not_hosted", "reason": "automatic touch 1 runs on the hosted owner (shared-service) only"}) }
    STATE.lock().unwrap_or_else(|e| e.into_inner()).as_ref().and_then(|m| m.get(&db.name()).cloned()).unwrap_or_else(|| json!({"state": "idle"}))
}

/// Affected source keys from an intake receipt (`receipt.sources[].status == "admitted"`).
pub fn admitted_keys(data: &J) -> Option<Vec<String>> {
    data["receipt"]["sources"].as_array().map(|a| a.iter().filter(|r| r["status"] == "admitted").filter_map(|r| r["key"].as_str().map(str::to_string)).collect())
}
