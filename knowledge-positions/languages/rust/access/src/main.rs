use jitk_access as access;
use serde_json::{json, Value};

/// The read limit is host policy: the route's max_bytes applies. This is only an upper bound for the probe.
const PROBE_CAP: usize = usize::MAX;

async fn execute(action: &str, locator: &str) -> access::Result<Value> {
    match action {
        "list" => access::list_source(locator).await,
        "read" => Ok(access::report_bytes(&access::read_source(locator, PROBE_CAP).await?)),
        _ => Err("expected list or read".into()),
    }
}

#[tokio::main]
async fn main() {
    let _ = tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "warn".into()))
        .with_writer(std::io::stderr)
        .try_init();
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.len() != 2 || !["list", "read"].contains(&args[0].as_str()) {
        eprintln!("usage: jitk-access list|read <source-locator>   (JITK_ACCESS_CONFIG names the host configuration)");
        std::process::exit(2);
    }
    match execute(&args[0], &args[1]).await {
        Ok(r) => println!("{}", r),
        Err(reason) => {
            eprintln!("{}", json!({"status":"failed","reason":reason}));
            std::process::exit(1);
        }
    }
}
