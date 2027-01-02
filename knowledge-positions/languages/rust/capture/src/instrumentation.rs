//! Native tracing controls and independent OpenTelemetry work events at the shared Capture boundary.
pub mod work_events {
    use opentelemetry::{trace::{SpanId, TracerProvider}, Value};
    use opentelemetry_sdk::{error::OTelSdkResult, trace::{SdkTracerProvider, Span, SpanData, SpanProcessor}};
    use serde_json::{json, Map, Value as J};
    use tracing_subscriber::{filter::filter_fn, Layer};
    /// Only spans with this target are work events; other tracing stays in the diagnostics tools.
    pub const TARGET: &str = "jitk::work";

    #[derive(Debug)]
    struct Log;
    fn line(phase: &str, d: &SpanData) {
        let time = |t: std::time::SystemTime| t.duration_since(std::time::UNIX_EPOCH).map(|x| x.as_nanos() as u64).unwrap_or(0);
        let mut fields = Map::new();
        for a in &d.attributes {
            if !a.key.as_str().starts_with("jitk.") { continue }
            fields.insert(a.key.to_string(), match &a.value { Value::Bool(b) => json!(b), Value::I64(n) => json!(n), v => json!(v.to_string()) });
        }
        let mut out = json!({"otel_span": phase, "name": d.name, "trace_id": d.span_context.trace_id().to_string(), "span_id": d.span_context.span_id().to_string(),
            "start_time_unix_nano": time(d.start_time), "attributes": fields});
        if d.parent_span_id != SpanId::INVALID { out["parent_span_id"] = json!(d.parent_span_id.to_string()) }
        if phase == "end" { out["end_time_unix_nano"] = json!(time(d.end_time)) }
        eprintln!("{out}");
    }
    impl SpanProcessor for Log {
        fn on_start(&self, span: &mut Span, _: &opentelemetry::Context) { if let Some(d) = span.exported_data() { line("start", &d) } }
        fn on_end(&self, d: SpanData) { line("end", &d) }
        fn force_flush(&self) -> OTelSdkResult { Ok(()) }
        fn shutdown_with_timeout(&self, _: std::time::Duration) -> OTelSdkResult { Ok(()) }
    }

    /// JITK_WORK_EVENTS=off stops writing them (for a consumer that cannot separate them from its own
    /// stderr). On by default, because the framework requires them from every implementation.
    pub fn layer<S>() -> Option<Box<dyn Layer<S> + Send + Sync>>
    where S: tracing::Subscriber + for<'a> tracing_subscriber::registry::LookupSpan<'a> + Send + Sync {
        if std::env::var("JITK_WORK_EVENTS").is_ok_and(|v| v == "off") { return None }
        let provider = SdkTracerProvider::builder().with_span_processor(Log).build();
        Some(tracing_opentelemetry::layer().with_tracer(provider.tracer("jitk-capture")).with_filter(filter_fn(|m| m.target() == TARGET)).boxed())
    }

    /// The span of one tool call. Until its result is recorded its outcome is unknown, so a call that
    /// was dropped or panicked never looks successful. Tokens are the client's to know.
    pub fn tool_call(tool: &str, work_item: Option<&str>) -> tracing::Span {
        let op = tool;
        let retrieval = matches!(op, "read" | "hybrid_3");
        let span = tracing::info_span!(target: TARGET, "tool_call", otel.name = tool, jitk.event_kind = if retrieval { "tool_call,retrieval" } else { "tool_call" },
            jitk.work_item = work_item.unwrap_or("unknown"), jitk.work_type = op, jitk.outcome = "unknown", jitk.tool_outcome = tracing::field::Empty,
            jitk.cost.tokens = "unknown", jitk.cost.calls = 1i64, jitk.human_intervention = op == "native_delete_database", jitk.retrieved = tracing::field::Empty);
        // The span is otherwise created only when it closes, and its start would not be seen until then.
        let _ = tracing_opentelemetry::OpenTelemetrySpanExt::context(&span);
        span
    }
    pub fn session_start() {
        tracing::info_span!(target: TARGET, "session_start", jitk.event_kind = "session_start", jitk.work_item = "unknown", jitk.work_type = "session",
            jitk.outcome = "accepted", jitk.cost.tokens = "unknown", jitk.cost.calls = 0i64, jitk.human_intervention = false).in_scope(|| ());
    }
    /// A completed local error is a failed operation, not an unfinished span.
    pub fn fail(span: &tracing::Span) {
        span.record("jitk.outcome","failed");
        span.record("jitk.tool_outcome","failed");
    }

    pub fn accepted(span: &tracing::Span) {
        span.record("jitk.outcome","accepted");
        span.record("jitk.tool_outcome","returned");
    }

    /// The outcome and the returned knowledge identities, never its contents.
    pub fn finish(span: &tracing::Span, env: &J) {
        let d = &env["structuredContent"];
        let data = &d["data"];
        let native = d["status"].as_str().or_else(||d["outcome"].as_str()).or_else(||data["outcome"].as_str()).unwrap_or(if env["isError"]==true {"failed"} else {"returned"});
        let outcome=if env["isError"]==true || matches!(native,"failed"|"error") {"failed"}
            else if matches!(native,"rejected"|"refused"|"blocked"|"unsupported"|"unavailable") {"rejected"}
            else if matches!(native,"partial"|"unknown"|"pending"|"in_progress") || d["coverage"]["complete"]==false || data["coverage"]["complete"]==false {"unknown"}
            else if matches!(native,"returned"|"completed"|"complete"|"success"|"accepted") {"accepted"} else {"unknown"};
        span.record("jitk.outcome",outcome);
        span.record("jitk.tool_outcome",native);
        // Generic provider: collect explicitly returned canonical KP ids across native
        // result envelopes, not arbitrary row data or input ids.
        let mut ids=std::collections::BTreeSet::new();
        if outcome!="failed" && outcome!="rejected" {
            for body in [d,data] {
                ids.extend(body["ids"].as_array().into_iter().flatten().filter_map(J::as_str).filter(|id|id.starts_with("ukc:")));
                for key in ["results","rows","nodes"] {
                    ids.extend(body[key].as_array().into_iter().flatten().filter_map(|row|row["id"].as_str()).filter(|id|id.starts_with("ukc:")));
                }
            }
        }
        if !ids.is_empty() { span.record("jitk.retrieved",ids.into_iter().collect::<Vec<_>>().join(",")); }
    }
}

pub mod diagnostics {
    use std::{collections::VecDeque, io::{self, Write}, sync::{Mutex, OnceLock}};
    use serde_json::{json, Value as J};
    use tracing_subscriber::{reload, Registry, layer::SubscriberExt, util::SubscriberInitExt};
    static EVENTS: Mutex<VecDeque<String>> = Mutex::new(VecDeque::new());
    static FILTER: OnceLock<reload::Handle<tracing_subscriber::EnvFilter, Registry>> = OnceLock::new();
    static ENABLED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    pub struct Sink(Vec<u8>);
    impl Write for Sink {
        fn write(&mut self, b: &[u8]) -> io::Result<usize> { self.0.extend_from_slice(b); Ok(b.len()) }
        fn flush(&mut self) -> io::Result<()> { Ok(()) }
    }
    impl Drop for Sink {
        fn drop(&mut self) {
            if self.0.is_empty() { return }
            let line = String::from_utf8_lossy(&self.0).into_owned();
            let mut events = EVENTS.lock().unwrap_or_else(|e| e.into_inner());
            if events.len() >= 500 { events.pop_front(); }
            events.push_back(line);
        }
    }
    pub fn init() {
        use tracing_subscriber::Layer;
        let trace = std::env::args().any(|arg| arg == "--trace") || std::env::var("JITK_TRACE").is_ok_and(|v| matches!(v.as_str(), "1" | "true" | "on"));
        let (filter, handle) = reload::Layer::new(tracing_subscriber::EnvFilter::new(if trace { "jitk_capture=trace,jitk_knowledge_writer=trace,xberg=debug,okf_core=trace" } else { "off" }));
        let log = tracing_subscriber::fmt::layer().json().with_ansi(false).with_writer(move || -> Box<dyn Write> { if trace { Box::new(io::stderr()) } else { Box::new(Sink(Vec::new())) } }).with_filter(filter);
        if tracing_subscriber::registry().with(log).with(super::work_events::layer()).try_init().is_ok() {
            let _ = FILTER.set(handle);
            ENABLED.store(trace, std::sync::atomic::Ordering::SeqCst);
        }
    }
    pub const NAMES: &[&str] = &["logging_enable","logging_disable","logging_clear","logging_read","logging_status","logging_deep_analysis"];
    pub fn available() -> bool { FILTER.get().is_some() }
    pub fn tools() -> Vec<J> {
        NAMES.iter().map(|n| if *n == "logging_deep_analysis" { json!({"name":n,"description":"Advanced native tracing diagnostics using tracing-subscriber EnvFilter directives. Discover library APIs and supported controls, or apply a target/span/field/level filter. No arbitrary code execution.","inputSchema":{"type":"object","properties":{"filter":{"type":"string","maxLength":2048,"description":"Native EnvFilter directive syntax; omit for library guidance"}},"additionalProperties":false},"annotations":{"readOnlyHint":false,"destructiveHint":false}}) } else { json!({"name":n,"description":format!("Owner-local tracing diagnostics: {}. No knowledge changes.",n),"inputSchema":{"type":"object","properties":{},"additionalProperties":false},"annotations":{"readOnlyHint":matches!(*n,"logging_read"|"logging_status"),"destructiveHint":false}}) }).collect()
    }
    pub fn control(name: &str, args: &J) -> Result<J,String> {
        use std::sync::atomic::Ordering::SeqCst;
        let filter = FILTER.get().ok_or("tracing subscriber unavailable")?;
        match name {
            "logging_deep_analysis" => {
                if let Some(value) = args.get("filter") {
                    let directive = value.as_str().ok_or("filter must be a string")?;
                    if directive.len() > 2048 { return Err("filter too long".into()) }
                    let parsed = tracing_subscriber::EnvFilter::builder().with_regex(false).parse(directive).map_err(|_|"Invalid native EnvFilter directive; use a level, target, span or field filter such as jitk_capture::read=debug")?;
                    filter.reload(parsed).map_err(|e|e.to_string())?;
                    ENABLED.store(directive.trim() != "off", SeqCst);
                }
                return Ok(json!({"libraries":["tracing","tracing-subscriber"],"documentation":"https://docs.rs/tracing-subscriber/latest/tracing_subscriber/filter/struct.EnvFilter.html","supported":["EnvFilter target, span, field and level directives","reload filter at runtime","read and clear via logging tools"],"examples":["warn,jitk_capture::read=trace","debug","off"],"enabled":ENABLED.load(SeqCst),"filter_applied":args.get("filter"),"limits":"Only exposed library controls; no arbitrary Rust execution. Regex matching disabled."}));
            }
            "logging_enable" | "logging_disable" => {
                let on = name == "logging_enable";
                filter.reload(tracing_subscriber::EnvFilter::new(if on { "jitk_capture=trace" } else { "off" })).map_err(|e| e.to_string())?;
                ENABLED.store(on,SeqCst);
            }
            "logging_clear" => EVENTS.lock().unwrap_or_else(|e| e.into_inner()).clear(),
            "logging_read" | "logging_status" => (),
            _ => return Err("unknown diagnostic operation".into())
        }
        let events = EVENTS.lock().unwrap_or_else(|e| e.into_inner());
        Ok(json!({"enabled":ENABLED.load(SeqCst),"count":events.len(),"capacity":500,"retention":"owner process only","events":if name=="logging_read" {events.iter().map(|s|serde_json::from_str::<J>(s).unwrap_or_else(|_|json!(s))).collect::<Vec<_>>()} else {vec![]}}))
    }
}
