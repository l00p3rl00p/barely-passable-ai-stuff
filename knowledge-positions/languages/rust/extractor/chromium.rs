//! Native Chromium DevTools protocol capture.
use anyhow::{bail, Context, Result};
use serde_json::{json, Value};
use std::net::TcpStream;
use std::{
    path::PathBuf,
    process::{Child, Command, Stdio},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use tungstenite::{
    client::connect_with_config, protocol::WebSocketConfig, stream::MaybeTlsStream, Message,
    WebSocket,
};
struct Browser {
    child: Child,
    dir: PathBuf,
}
impl Drop for Browser {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}
struct Cdp {
    socket: WebSocket<MaybeTlsStream<TcpStream>>,
    seq: u64,
    events: Vec<Value>,
}
impl Cdp {
    fn read(&mut self) -> Result<Value> {
        loop {
            match self.socket.read()? {
                Message::Text(s) => return Ok(serde_json::from_str(&s)?),
                Message::Close(_) => bail!("Chromium disconnected"),
                _ => {}
            }
        }
    }
    fn call(&mut self, method: &str, params: Value) -> Result<Value> {
        self.seq += 1;
        let id = self.seq;
        self.socket.send(Message::Text(
            json!({"id":id,"method":method,"params":params})
                .to_string()
                .into(),
        ))?;
        loop {
            let v = self.read()?;
            if v["id"] == id {
                if v.get("error").is_some() {
                    bail!("DevTools {method}: {}", v["error"])
                }
                return v.get("result").cloned().context("DevTools result missing");
            }
            if v.get("method").is_some() {
                self.events.push(v);
            }
        }
    }
}
fn missing_frames(
    frame: &Value,
    covered: &std::collections::HashSet<String>,
    out: &mut Vec<String>,
) {
    if let Some(id) = frame["frame"]["id"].as_str() {
        if !covered.contains(id) {
            out.push(id.into())
        }
    }
    if let Some(children) = frame["childFrames"].as_array() {
        for f in children {
            missing_frames(f, covered, out)
        }
    }
}
pub fn capture(url: &str) -> Result<(String, Vec<String>)> {
    let uri = reqwest::Url::parse(url)?;
    if !["http", "https"].contains(&uri.scheme())
        || !uri.username().is_empty()
        || uri.password().is_some()
    {
        bail!("Expected HTTP(S) URL without embedded credentials")
    }
    let chromium = std::env::var_os("JITK_CHROMIUM_PATH").unwrap_or_else(|| "chromium".into());
    let dir = std::env::temp_dir().join(format!(
        "jitk-chromium-{}-{}",
        std::process::id(),
        SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos()
    ));
    std::fs::create_dir(&dir)?;
    let child = match Command::new(chromium)
        .args([
            "--headless=new",
            "--remote-debugging-port=0",
            "--remote-debugging-address=127.0.0.1",
            "--no-first-run",
            "--no-default-browser-check",
        ])
        .arg(format!("--user-data-dir={}", dir.display()))
        .arg("about:blank")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    {
        Ok(c) => c,
        Err(e) => {
            let _ = std::fs::remove_dir_all(&dir);
            return Err(e).context("start native Chromium");
        }
    };
    let mut browser = Browser { child, dir };
    let start = Instant::now();
    let port = loop {
        if let Ok(s) = std::fs::read_to_string(browser.dir.join("DevToolsActivePort")) {
            if let Some(v) = s.lines().next().and_then(|l| l.parse::<u16>().ok()) {
                break v;
            }
        }
        if browser.child.try_wait()?.is_some() {
            bail!("Chromium exited before DevTools ready")
        }
        if start.elapsed() > Duration::from_secs(30) {
            bail!("Chromium startup deadline")
        }
        std::thread::sleep(Duration::from_millis(100));
    };
    let client = reqwest::blocking::Client::builder()
        .no_proxy()
        .timeout(Duration::from_secs(30))
        .build()?;
    let list: Value = client
        .get(format!("http://127.0.0.1:{port}/json/list"))
        .send()?
        .error_for_status()?
        .json()?;
    let target = list
        .as_array()
        .context("DevTools targets")?
        .iter()
        .find(|v| v["type"] == "page")
        .context("DevTools page missing")?;
    let cfg = WebSocketConfig::default()
        .max_message_size(None)
        .max_frame_size(None);
    let (mut socket, _) = connect_with_config(
        target["webSocketDebuggerUrl"]
            .as_str()
            .context("DevTools socket URL")?,
        Some(cfg),
        0,
    )?;
    if let MaybeTlsStream::Plain(s) = socket.get_mut() {
        s.set_read_timeout(Some(Duration::from_secs(60)))?;
        s.set_write_timeout(Some(Duration::from_secs(60)))?;
    }
    let mut c = Cdp {
        socket,
        seq: 0,
        events: vec![],
    };
    c.call("Page.enable", json!({}))?;
    c.call("Network.enable", json!({}))?;
    c.events.clear();
    let nav = c.call("Page.navigate", json!({"url":uri.as_str()}))?;
    if let Some(e) = nav["errorText"].as_str() {
        bail!("Navigation failed: {e}")
    }
    let loader = nav["loaderId"]
        .as_str()
        .context("Navigation loader missing")?;
    let frame = nav["frameId"]
        .as_str()
        .context("Navigation frame missing")?;
    let mut loaded = false;
    let mut code = None;
    let deadline = Instant::now() + Duration::from_secs(60);
    loop {
        for event in c.events.drain(..) {
            let p = &event["params"];
            match event["method"].as_str() {
                Some("Network.responseReceived")
                    if p["loaderId"] == loader
                        && p["frameId"] == frame
                        && p["type"] == "Document" =>
                {
                    code = p["response"]["status"].as_f64();
                }
                Some("Page.loadEventFired") => loaded = true,
                _ => {}
            }
        }
        if loaded && code.is_some() {
            break;
        }
        if Instant::now() > deadline {
            bail!("Navigation deadline")
        }
        let e = c.read()?;
        c.events.push(e);
    }
    let status = code.unwrap();
    if !(200.0..300.0).contains(&status) {
        bail!("Navigation failed: HTTP {status}")
    }
    // Capture ten seconds after the native load event; delayed content remains a timing heuristic.
    std::thread::sleep(Duration::from_secs(10));
    let version = c.call("Browser.getVersion", json!({}))?;
    let frame_tree = c.call("Page.getFrameTree", json!({}))?;
    let document = c.call("DOM.getDocument", json!({"depth":-1,"pierce":true}))?;
    let snapshot = c.call(
        "DOMSnapshot.captureSnapshot",
        json!({"computedStyles":[],"includePaintOrder":true,"includeDOMRects":true}),
    )?;
    let strings = snapshot["strings"].as_array().context("Snapshot strings")?;
    let mut covered = std::collections::HashSet::new();
    for doc in snapshot["documents"]
        .as_array()
        .context("Snapshot documents")?
    {
        if let Some(id) = doc["frameId"]
            .as_u64()
            .and_then(|i| strings.get(i as usize))
            .and_then(Value::as_str)
        {
            covered.insert(id.to_owned());
        }
    }
    let mut missing = vec![];
    missing_frames(&frame_tree["frameTree"], &covered, &mut missing);
    let final_url = frame_tree["frameTree"]["frame"]["url"]
        .as_str()
        .context("Final URL missing")?;
    Ok((json!({"requested_url":url,"final_url":final_url,"version":version,"frameTree":frame_tree,"document":document,"snapshot":snapshot,"missing_frames":missing}).to_string(),missing))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requires an installed native Chromium executable"]
    fn native_capture() {
        use std::io::{Read, Write};
        let server = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let addr = server.local_addr().unwrap();
        let _server = std::thread::spawn(move || {
            for stream in server.incoming() {
                let Ok(mut s) = stream else { break };
                let _ = s.set_read_timeout(Some(Duration::from_secs(2)));
                let mut request = [0; 4096];
                let _ = s.read(&mut request);
                let body="<html><head><title>JITK native fixture</title></head><body><h1>Native capture</h1></body></html>";
                let _=write!(s,"HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",body.len(),body);
            }
        });
        let start = Instant::now();
        let (raw, missing) = capture(&format!("http://{addr}/")).unwrap();
        assert!(start.elapsed() >= Duration::from_secs(10));
        let v: Value = serde_json::from_str(&raw).unwrap();
        assert!(missing.is_empty());
        assert!(v["document"]["root"].is_object());
        assert!(v["snapshot"]["strings"]
            .as_array()
            .unwrap()
            .iter()
            .any(|s| s == "Native capture"));
    }
}
