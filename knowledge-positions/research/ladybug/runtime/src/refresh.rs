//! Scheduled Refresh on the hosted owner.
//!
//! SDF core/lifecycle.md:110: "Refresh — automatic and on demand. The native target owns routine
//! maintenance ... If the native target has no suitable trigger, agree on an appropriate cadence
//! or event with the user and reuse the existing owner/service scheduler where possible." Ladybug
//! has no such trigger, so the owner runs the existing `maintain` repair at start and then daily.
//! `JITK_REFRESH_SECONDS` changes the cadence; 0 turns it off. Only derived access is repaired;
//! touch never advances, and a database with nothing to repair is not written.
//!
//! It runs only with the operator's write grant (JITK_MCP_WORKSPACE=1), which `maintain` apply
//! requires (mcp-operations.md:49). The anchor and every managed database no other process owns
//! are covered. Each repair takes the
//! process-wide writer lock (touch1::writer), so it never overlaps a call or a touch-1 batch.
use serde_json::{json, Value as J};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

const DAILY: u64 = 24 * 60 * 60;
static STATE: Mutex<J> = Mutex::new(J::Null);

/// What the last run did, for status.
pub fn status() -> J {
    let s = STATE.lock().unwrap_or_else(|e| e.into_inner()).clone();
    if s.is_null() { json!({"state": "not_run"}) } else { s }
}

fn unix(t: SystemTime) -> u64 { t.duration_since(SystemTime::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0) }

fn one(db: &crate::db::Db) -> J {
    let _w = crate::touch1::writer();
    match crate::maintain::maintain(db, &json!({"apply": true, "scope": {"project": db.authority}})) {
        Ok((outcome, d)) => json!({"project": db.authority, "outcome": outcome, "repairs": d["repairs"], "remaining_findings": d["findings"]}),
        Err(f) => json!({"project": db.authority, "outcome": f.outcome, "error": {"code": f.code, "message": f.message}}),
    }
}

fn run(ws: &crate::workspace::Workspace) {
    let mut rows = vec![one(ws.anchor())];
    for name in ws.names() {
        if crate::touch1::stopping() { break }
        if name == ws.anchor().authority || ws.managed_path(&name).is_some_and(|p| crate::workspace::same_file(&p, &ws.anchor().path)) { continue }
        let in_use = ws.holds(&name);
        match ws.route(&name, true) {
            Ok(db) => { rows.push(one(&db)); if !in_use { ws.release(&db) } }
            // Owned by another process (which schedules its own) or not routable: reported.
            Err(f) => rows.push(json!({"project": name, "outcome": "blocked", "error": {"code": f.code, "message": f.message}})),
        }
    }
    for r in &rows {
        if r["outcome"] != "no_op" { eprintln!("JITK scheduled refresh: {r}") }
    }
    *STATE.lock().unwrap_or_else(|e| e.into_inner()) = json!({"state": "ran", "at": unix(SystemTime::now()), "databases": rows});
}

/// Start the schedule. Wall-clock time is compared on a short poll, so a machine that slept
/// through the due time refreshes when it wakes.
pub fn start(path: std::path::PathBuf, workspace: bool) {
    let every = std::env::var("JITK_REFRESH_SECONDS").ok().and_then(|v| v.parse().ok()).unwrap_or(DAILY);
    if every == 0 || !workspace {
        let why = if every == 0 { "JITK_REFRESH_SECONDS=0" } else { "no write grant (JITK_MCP_WORKSPACE=1); maintain stays callable for audit" };
        *STATE.lock().unwrap_or_else(|e| e.into_inner()) = json!({"state": "off", "reason": why});
        return;
    }
    let poll = Duration::from_secs(every.min(60));
    std::thread::Builder::new().name("jitk-refresh".into()).spawn(move || {
        let mut due = SystemTime::now();
        while !crate::touch1::stopping() {
            if SystemTime::now() >= due {
                if let Ok(db) = crate::db::Db::open(&path, true, false) {
                    let ws = crate::workspace::Workspace::new(Arc::new(db));
                    run(&ws);
                }
                due = SystemTime::now() + Duration::from_secs(every);
            }
            std::thread::sleep(poll);
        }
    }).expect("refresh thread");
}
