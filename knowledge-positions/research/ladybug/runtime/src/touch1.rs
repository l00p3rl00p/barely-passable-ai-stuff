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
use std::time::{Duration, Instant};

use crate::db::Db;

static WRITER: Mutex<()> = Mutex::new(());
/// Set by the owner's shutdown drain: the worker stops at the next batch boundary (each batch is
/// one native transaction) and starts nothing new.
static STOPPING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The MCP request a thread is working for, so its caller can stop it (public-operations.md,
/// Operation control). `reading` is the connection of the read in progress, if any.
#[derive(Default)]
pub struct Request { stop: std::sync::atomic::AtomicBool, reading: Mutex<Option<Reading>> }
struct Reading(*const lbug::Connection<'static>);
// The pointer is only used under `reading`'s lock while the reader that set it is still inside `read`,
// and lbug documents a connection as usable from several threads.
unsafe impl Send for Reading {}
thread_local! { static REQUEST: std::cell::RefCell<Option<Arc<Request>>> = const { std::cell::RefCell::new(None) }; }
/// The end of the time budget of the work this thread is doing (see `within`).
thread_local! { static DEADLINE: std::cell::Cell<Option<Instant>> = const { std::cell::Cell::new(None) }; }

/// Run `f` with one time budget over all its statements and loops, not one per statement.
pub fn within<T>(budget: Duration, f: impl FnOnce() -> T) -> T {
    let before = DEADLINE.replace(Some(Instant::now() + budget));
    let out = f();
    DEADLINE.set(before);
    out
}

/// Why this thread's work has to stop now. Long loops and every read statement ask.
pub fn check() -> Result<(), String> {
    if REQUEST.with(|r| r.borrow().as_ref().is_some_and(|r| r.cancelled())) { return Err("cancelled: the caller stopped this request".into()) }
    if DEADLINE.get().is_some_and(|end| Instant::now() >= end) {
        return Err("query_timeout: the search ran past the query timeout (JITK_LADYBUG_QUERY_TIMEOUT_MS)".into())
    }
    Ok(())
}

/// The native timeout for the next statement: what is left of the budget, never more than `each` and
/// never 0, which would switch the engine's timeout off.
pub fn remaining_ms(each: u64) -> u64 {
    DEADLINE.get().map_or(each, |end| (end.saturating_duration_since(Instant::now()).as_millis() as u64).clamp(1, each))
}

impl Request {
    /// Ask the work to stop: a running read is interrupted by the engine; a write finishes its
    /// transaction and nothing further starts (`stopping`).
    pub fn cancel(&self) {
        self.stop.store(true, std::sync::atomic::Ordering::SeqCst);
        // SAFETY: see `Reading`.
        if let Some(c) = &*self.reading.lock().unwrap_or_else(|e| e.into_inner()) { let _ = unsafe { &*c.0 }.interrupt(); }
    }
    pub fn cancelled(&self) -> bool { self.stop.load(std::sync::atomic::Ordering::SeqCst) }
    /// Run `f` on this thread as this request's work.
    pub fn run<T>(self: &Arc<Self>, f: impl FnOnce() -> T) -> T {
        let before = REQUEST.with(|r| r.replace(Some(self.clone())));
        let out = f();
        REQUEST.with(|r| *r.borrow_mut() = before);
        out
    }
}

/// Run `f` outside the current request: recording its outcome must not be stopped with it.
pub fn detached<T>(f: impl FnOnce() -> T) -> T {
    let before = REQUEST.with(|r| r.replace(None));
    let out = f();
    REQUEST.with(|r| *r.borrow_mut() = before);
    out
}

/// One statement on `conn` for the current request, interruptible while it runs. A single-statement
/// write is left alone: interrupting it could not say whether it applied.
pub fn read<T>(conn: &lbug::Connection, query: &str, f: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
    if ["SET ", "CREATE ", "MERGE ", "DELETE ", "ALTER ", "CHECKPOINT"].iter().any(|w| query.contains(w)) { return f() }
    check()?;
    let request = REQUEST.with(|r| r.borrow().clone());
    if let Some(req) = &request { *req.reading.lock().unwrap_or_else(|e| e.into_inner()) = Some(Reading(std::ptr::from_ref(conn).cast())); }
    let out = f();
    if let Some(req) = &request { *req.reading.lock().unwrap_or_else(|e| e.into_inner()) = None; }
    // Says why, rather than the engine's "Interrupted.".
    check()?;
    out
}

/// Whether this work should stop at the next boundary: the owner is shutting down, or the caller of
/// this thread's request cancelled it. Checked between batches, sources and Focus Scan stages.
pub fn stopping() -> bool {
    STOPPING.load(std::sync::atomic::Ordering::SeqCst) || REQUEST.with(|r| r.borrow().as_ref().is_some_and(|r| r.cancelled()))
}

/// Shutdown (review F5): stop touch 1 at a transaction boundary within `deadline`. Sets the stop
/// flag, then takes the writer lock, which a batch holds until it commits; the lock is then kept
/// (the guard is leaked) until the process exits, so no later write transaction can start.
/// false = the deadline passed while a batch was still writing (that uncommitted transaction is
/// not applied: the process exits without committing it).
pub fn stop(deadline: Instant) -> bool {
    STOPPING.store(true, std::sync::atomic::Ordering::SeqCst);
    loop {
        match WRITER.try_lock() {
            Ok(g) => { std::mem::forget(g); return true }
            Err(std::sync::TryLockError::Poisoned(e)) => { std::mem::forget(e.into_inner()); return true }
            Err(std::sync::TryLockError::WouldBlock) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(20)),
            Err(_) => return false,
        }
    }
}
static QUEUE: OnceLock<Mutex<Sender<Job>>> = OnceLock::new();
static STATE: Mutex<Option<HashMap<String, J>>> = Mutex::new(None);
/// Bound on calls for one job. Each call is itself bounded to 64 batches of up to 256 positions of one
/// source, so this covers 65,536 small sources; a call without progress ends the job sooner.
const MAX_CALLS: usize = 1024;

struct Job { path: std::path::PathBuf, name: String, sources: Option<Vec<String>>, trigger: String }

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

/// Touch 1 for `sources` (None = every pending position) until nothing is pending: the background
/// worker and Focus Scan share it. The writer is taken per call, never for the whole run.
/// `progress` receives (affected, no_op, calls) after each call.
pub fn complete(db: &Db, sources: Option<&[String]>, mut progress: impl FnMut(u64, u64, usize)) -> J {
    let mut args = json!({"scope": {"project": db.authority}});
    if let Some(k) = sources { args["sources"] = json!(k) }
    let (mut affected, mut no_op, mut calls) = (0u64, 0u64, 0usize);
    let (mut failures, mut limitations): (Vec<J>, Vec<J>) = (vec![], vec![]);
    let terminal = loop {
        if stopping() { break "stopped" }
        calls += 1;
        let r = { let _w = writer(); crate::enrich::enrich_deterministic(db, &args) };
        match r {
            // An unacknowledged batch commit is reported as unknown, not failed, and is not
            // replayed here; the next trigger (or an explicit enrich_deterministic) reselects
            // whatever is still pending, which is a no-op for a batch that did apply.
            Err(f) => { failures.push(json!({"code": f.code, "message": f.message})); break if f.outcome == "unknown" { "unknown" } else { "failed" } }
            Ok((outcome, d)) => {
                let rc = &d["receipt"];
                let step = rc["affected"].as_u64().unwrap_or(0) + rc["no_op"].as_u64().unwrap_or(0);
                affected += rc["affected"].as_u64().unwrap_or(0); no_op += rc["no_op"].as_u64().unwrap_or(0);
                failures = rc["failures"].as_array().cloned().unwrap_or_default();
                limitations = rc["limitations"].as_array().cloned().unwrap_or_default();
                progress(affected, no_op, calls);
                // More pending work only while a call made progress; a persistent failure stops here.
                if stopping() { break "stopped" }
                if outcome != "partial" || step == 0 || calls >= MAX_CALLS {
                    break if outcome == "partial" || !failures.is_empty() { "partial" } else if affected > 0 { "completed" } else { "no_op" }
                }
            }
        }
    };
    json!({"state": terminal, "affected": affected, "no_op": no_op, "calls": calls, "failures": failures, "limitations": limitations})
}

fn run(job: Job) {
    let name = job.name.clone();
    let db = loop {
        if stopping() { return }
        match Db::shared(&job.path) {
            Ok(db) => break db,
            Err(e) => { set(&name, |v| { v["state"] = json!("waiting"); v["message"] = json!(e); }); std::thread::sleep(Duration::from_millis(100)); }
        }
    };
    set(&name, |e| { e["state"] = json!("running"); e["started_at"] = json!(now()); });
    let done = complete(&db, job.sources.as_deref(), |affected, no_op, calls| {
        set(&name, |e| { e["affected"] = json!(affected); e["no_op"] = json!(no_op); e["calls"] = json!(calls); });
    });
    drop(db);
    set(&name, |e| {
        for (k, v) in done.as_object().into_iter().flatten() { e[k] = v.clone() }
        e["finished_at"] = json!(now()); e["trigger"] = json!(job.trigger);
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
    let sent = q.lock().unwrap_or_else(|e| e.into_inner()).send(Job { path: db.path.clone(), name: name.clone(), sources, trigger: trigger.to_string() });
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
