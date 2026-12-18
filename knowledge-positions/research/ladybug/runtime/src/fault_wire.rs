//! Test-only wire evidence for uncertain write outcomes across process boundaries
//! (contracts/native-ingestion.md:48; conformance/scanner-emitter-checklist.md:31 item 15).
//!
//! Real processes, real native commits, real connection drops: the owner holding the target
//! database is the fault-injection build with JITK_LADYBUG_FAULT=abort_after_commit, so it dies
//! (SIGABRT) right after its native COMMIT was acknowledged and before any answer is written.
//! Two path classes are exercised:
//!   * owner-routed write: a workspace owner forwards scan_ladybug to the owner of kp-b
//!     (crate::service::forward);
//!   * remote write: a stdio client's call travels over the shared-proxy to the loopback owner
//!     (crate::service::proxy).
//!
//! Each case checks: outcome unknown / unknown_outcome with no automatic retry, exactly one
//! attempt; after the owner restarts, status shows the write landed; the same call repeated is a
//! no-op (no duplicate). Everything runs in a disposable directory: no ~/jitk database is opened.
//!
//! Run explicitly (evidence.sh does, and stamps the output):
//!   JITK_FAULT_BIN=<fault build> JITK_RELEASE_BIN=<release build> JITK_FAULT_OUT=<file.json> \
//!   cargo test --release fault_wire -- --ignored --nocapture
use serde_json::{json, Value as J};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

struct Run { home: PathBuf, originals: PathBuf, steps: Vec<J> }

impl Run {
    fn step(&mut self, name: &str, ok: bool, detail: J) {
        println!("{name}: {ok} {}", detail.to_string().chars().take(400).collect::<String>());
        self.steps.push(json!({"step": name, "ok": ok, "detail": detail}));
    }
    fn db(&self, name: &str) -> PathBuf { self.home.join("databases").join(name).join(format!("{name}.lbdb")) }
}

fn free_port() -> u16 { std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port() }

/// Start `bin shared-service PORT` on `db`; waits until it announced exactly this port.
fn owner(run: &Run, bin: &str, db: &Path, fault: Option<&str>) -> (Child, u16) {
    let port = free_port();
    let mut c = Command::new(bin);
    c.arg("shared-service").arg(port.to_string()).env("JITK_HOME", &run.home).env("JITK_DB", db).env("JITK_MCP_WORKSPACE", "1")
        .env_remove("JITK_LADYBUG_FAULT").stdout(Stdio::null()).stderr(Stdio::null());
    if let Some(f) = fault { c.env("JITK_LADYBUG_FAULT", f); }
    let mut child = c.spawn().expect("owner start");
    let deadline = Instant::now() + Duration::from_secs(60);
    while Instant::now() < deadline {
        if crate::service::endpoint(db) == Some(port) { return (child, port) }
        std::thread::sleep(Duration::from_millis(100));
    }
    let _ = child.kill(); let _ = child.wait();
    panic!("owner on {port} did not announce");
}

fn stop(mut c: Child) {
    unsafe { libc::kill(c.id() as i32, libc::SIGTERM); }
    let _ = c.wait();
}

/// One tools/call to the loopback owner of `db` (the client a gateway or another owner uses).
/// Ok(envelope) or Err(classified failure).
fn post(db: &Path, port: u16, name: &str, args: J) -> Result<J, String> {
    let agent: ureq::Agent = ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(300))).http_status_as_error(false).build().into();
    let msg = json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": name, "arguments": args}});
    let r = crate::service::owner_post(&agent, &format!("http://127.0.0.1:{port}/mcp"), db, &crate::db::database_binding(db), &msg, &msg.to_string(), Some("2025-06-18"))
        .map_err(|e| e.reason)?;
    let body = r.into_body().read_to_string().map_err(|e| e.to_string())?;
    let reply: J = serde_json::from_str(&body).map_err(|e| e.to_string())?;
    Ok(reply["result"]["structuredContent"].clone())
}

/// A stdio client on `bin shared-proxy PORT`: initialize, then one tools/call; returns its reply.
fn via_proxy(run: &Run, bin: &str, db: &Path, port: u16, name: &str, args: J) -> J {
    let mut p = Command::new(bin).arg("shared-proxy").arg(port.to_string()).env("JITK_HOME", &run.home).env("JITK_DB", db).env_remove("JITK_LADYBUG_FAULT")
        .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().expect("proxy start");
    let mut stdin = p.stdin.take().unwrap();
    let mut out = BufReader::new(p.stdout.take().unwrap());
    let mut send = |m: J| -> J {
        writeln!(stdin, "{m}").unwrap(); stdin.flush().unwrap();
        let mut line = String::new();
        loop { line.clear(); if out.read_line(&mut line).unwrap() == 0 { return J::Null } let r: J = serde_json::from_str(&line).unwrap_or(J::Null); if r["id"] == m["id"] { return r } }
    };
    send(json!({"jsonrpc": "2.0", "id": 0, "method": "initialize", "params": {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "fault-wire", "version": "0"}}}));
    let r = send(json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": name, "arguments": args}}));
    drop(stdin);
    let _ = p.wait();
    r
}

/// A fresh managed database with the in-repo originals as its root (schema only, no sources).
fn fresh_db(run: &Run, name: &str) -> PathBuf {
    let path = run.db(name);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let d = lbug::Database::new(&path, lbug::SystemConfig::default()).unwrap();
    crate::schema::create(&lbug::Connection::new(&d).unwrap(), name, run.originals.to_str().unwrap()).unwrap();
    path
}

fn aborted(c: &mut Child) -> (bool, String) {
    let deadline = Instant::now() + Duration::from_secs(30);
    while Instant::now() < deadline {
        if let Ok(Some(s)) = c.try_wait() {
            use std::os::unix::process::ExitStatusExt;
            return (s.signal() == Some(libc::SIGABRT), format!("{s:?}"));
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    (false, "still running".into())
}

#[test]
#[ignore]
fn fault_wire() {
    let (Ok(fault_bin), Ok(bin), Ok(out)) = (std::env::var("JITK_FAULT_BIN"), std::env::var("JITK_RELEASE_BIN"), std::env::var("JITK_FAULT_OUT")) else {
        panic!("set JITK_FAULT_BIN, JITK_RELEASE_BIN and JITK_FAULT_OUT")
    };
    let tmp = std::env::temp_dir().join(format!("jitk-fault-wire-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    let originals = tmp.join("originals");
    std::fs::create_dir_all(&originals).unwrap();
    for e in std::fs::read_dir(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/write-originals")).unwrap().flatten() {
        if e.file_type().unwrap().is_file() { std::fs::copy(e.path(), originals.join(e.file_name())).unwrap(); }
    }
    let mut run = Run { home: tmp.join("home"), originals: originals.canonicalize().unwrap(), steps: vec![] };
    let (a_db, b_db) = (fresh_db(&run, "kp-a"), fresh_db(&run, "kp-b"));
    let scope = json!({"project": "kp-b"});
    let status = |r: &J| json!({"outcome": r["outcome"], "records_total": r["data"]["status"]["records"]["total"], "records_active": r["data"]["status"]["records"]["active"], "sources": r["data"]["status"]["sources"]});

    // ---------------------------------------------------------------- owner-routed write
    let (mut b, pb) = owner(&run, &fault_bin, &b_db, Some("abort_after_commit"));
    let (a, pa) = owner(&run, &bin, &a_db, None);
    let scan = json!({"scope": scope, "sources": ["guide.md"], "request_id": "fault-routed-1"});
    let r = post(&a_db, pa, "scan_ladybug", scan.clone()).expect("owner A answers");
    let (died, how) = aborted(&mut b);
    run.step("routed: target owner died right after its native commit (real dropped connection)", died, json!({"exit": how}));
    run.step("routed: outcome unknown with unknown_outcome, dispatched, no automatic retry",
        r["outcome"] == "unknown" && r["errors"][0]["code"] == "unknown_outcome" && r["data"]["recovery"]["dispatched"] == true && r["data"]["recovery"]["automatic_retry"] == false,
        json!({"outcome": r["outcome"], "errors": r["errors"], "recovery": r["data"]["recovery"]}));
    let (b, pb2) = owner(&run, &bin, &b_db, None);
    let s = post(&a_db, pa, "status_ladybug", json!({"scope": scope, "mode": "summary"})).expect("status");
    run.step("routed: after restart, status (routed to the restarted owner) shows the write landed",
        s["outcome"] == "completed" && s["data"]["status"]["sources"] == 1 && s["data"]["status"]["records"]["active"].as_i64().unwrap_or(0) > 0 && s["data"]["routed_via"].is_object(),
        json!({"status": status(&s), "routed_via": s["data"]["routed_via"]}));
    let again = post(&a_db, pa, "scan_ladybug", scan).expect("retry");
    let s2 = post(&a_db, pa, "status_ladybug", json!({"scope": scope, "mode": "summary"})).expect("status");
    run.step("routed: the same call (same request_id) repeated is a no-op; nothing duplicated",
        again["outcome"] == "no_op" && again["data"]["receipt"]["sources"][0]["status"] == "unchanged" && same_counts(&s, &s2),
        json!({"outcome": again["outcome"], "source": again["data"]["receipt"]["sources"][0], "status_before": status(&s), "status_after": status(&s2)}));
    stop(a); stop(b);
    let _ = (pb, pb2);

    // ---------------------------------------------------------------- remote write (stdio proxy -> loopback owner)
    let (mut b, pb) = owner(&run, &fault_bin, &b_db, Some("abort_after_commit"));
    let call = json!({"scope": scope, "sources": ["tool.py"]});
    let r = via_proxy(&run, &bin, &b_db, pb, "scan_ladybug", call.clone());
    let (died, how) = aborted(&mut b);
    run.step("remote: owner died right after its native commit while the proxy waited (real dropped connection)", died, json!({"exit": how}));
    run.step("remote: the proxy answers unknown_outcome (dispatched, no automatic retry), not 'unavailable, retry'",
        r["error"]["data"]["code"] == "unknown_outcome" && r["error"]["data"]["dispatched"] == true && r["error"]["data"]["automatic_retry"] == false
            && r["error"]["message"].as_str().is_some_and(|m| m.contains("may have run") && !m.contains("retry shortly")),
        json!({"reply": r}));
    let (b, pb) = owner(&run, &bin, &b_db, None);
    let s = via_proxy(&run, &bin, &b_db, pb, "status_ladybug", json!({"scope": scope, "mode": "summary"}));
    let s = s["result"]["structuredContent"].clone();
    run.step("remote: after restart, status shows the write landed (two sources admitted)",
        s["outcome"] == "completed" && s["data"]["status"]["sources"] == 2, json!({"status": status(&s)}));
    let again = via_proxy(&run, &bin, &b_db, pb, "scan_ladybug", call);
    let again = again["result"]["structuredContent"].clone();
    let s2 = via_proxy(&run, &bin, &b_db, pb, "status_ladybug", json!({"scope": scope, "mode": "summary"}));
    let s2 = s2["result"]["structuredContent"].clone();
    run.step("remote: the same call repeated is a no-op; nothing duplicated",
        again["outcome"] == "no_op" && again["data"]["receipt"]["sources"][0]["status"] == "unchanged" && same_counts(&s, &s2),
        json!({"outcome": again["outcome"], "source": again["data"]["receipt"]["sources"][0], "status_before": status(&s), "status_after": status(&s2)}));
    stop(b);

    let ev = json!({"check": "uncertain write outcomes across process boundaries (native-ingestion.md:48; scanner-emitter-checklist.md:31)",
        "fault": "JITK_LADYBUG_FAULT=abort_after_commit on the target owner (fault-injection build): SIGABRT right after an acknowledged native COMMIT",
        "path_classes": {"owner_routed": "workspace owner -> crate::service::forward -> owner of kp-b", "remote": "stdio client -> shared-proxy -> loopback owner"},
        "steps": run.steps});
    std::fs::write(&out, serde_json::to_string_pretty(&ev).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(&tmp);
    assert!(run.steps.iter().all(|s| s["ok"] == true), "a fault-wire step failed; see {out}");
}

/// Same knowledge before and after a repeat: total and active positions and admitted sources.
/// (Touch distribution is excluded: the restarted owner's automatic touch 1 may advance it.)
fn same_counts(a: &J, b: &J) -> bool {
    let k = |s: &J| json!([s["data"]["status"]["records"]["total"], s["data"]["status"]["records"]["active"], s["data"]["status"]["sources"]]);
    k(a) == k(b) && !a["data"]["status"]["records"]["total"].is_null()
}
