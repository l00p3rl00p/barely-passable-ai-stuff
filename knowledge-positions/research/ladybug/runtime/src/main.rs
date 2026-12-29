//! jitk-ladybug: Rust Ladybug JITK MCP runtime.
//! Same command line as the previous installed entry point for the MCP paths:
//!   jitk-ladybug [mcp]                 MCP over stdio, owning JITK_DB
//!   jitk-ladybug shared-service PORT   loopback HTTP owner (bounded drain on SIGTERM)
//!   jitk-ladybug shared-proxy PORT     stateless stdio proxy to the owner
//!   jitk-ladybug create-database NAME  a new, empty managed database; refuses an existing one
//!   jitk-ladybug version | --help     version / usage; any other command prints usage and exits 2
mod admit;
mod bundle;
mod db;
mod enrich;
mod graph;
mod similarity;
mod mcp;
mod native_inventory;
mod native_text;
mod obs_stream;
mod ops;
mod pyuni;
mod ranked;
mod refresh;
mod resonance;
mod maintain;
mod okf;
mod remote;
mod reset;
mod resolve;
mod schema;
mod search;
mod service;
mod text;
mod tools;
mod touch1;
mod values;
mod workspace;
#[cfg(test)]
mod testdb;
#[cfg(test)]
mod fault_wire;

use std::path::PathBuf;

fn database() -> Result<PathBuf, String> {
    if let Ok(p) = std::env::var("JITK_DB") { return Ok(PathBuf::from(p)) }
    let d = workspace::home().join("default-database");
    std::fs::read_link(&d).or_else(|_| std::fs::read_to_string(&d).map(|s| PathBuf::from(s.trim()))).map_err(|_| "No database selected: set JITK_DB, or create one with: jitk-ladybug create-database NAME".to_string())
}

fn port(v: Option<&String>) -> Result<u16, String> {
    v.and_then(|x| x.parse::<u16>().ok()).filter(|p| *p > 0).ok_or_else(|| "Usage: jitk-ladybug shared-service|shared-proxy PORT".into())
}

const USAGE: &str = "usage: jitk-ladybug <command>

commands:
  mcp                     MCP over stdio, owning the database (default when no command is given)
  shared-service PORT     loopback HTTP MCP owner on 127.0.0.1:PORT (bounded drain on SIGTERM)
  prefetch-grammars       fetch the parser's grammars now (installer), so that no scan waits for them
  shared-proxy PORT       stateless stdio proxy to the owner on PORT
  create-database NAME    create one new, empty database under $JITK_HOME/databases; an existing
                          one is refused and unchanged
  version                 print the server name and version
  --help                  print this help

environment:
  JITK_DB                 database the owner opens (default: the path in $JITK_HOME/default-database)
  JITK_HOME               JITK home (default ~/jitk/jit-ladybug); managed databases live in databases/
  JITK_MCP_WORKSPACE=1    operator write grant: scan, rescan, resets, create and maintain apply
  JITK_REFRESH_SECONDS    shared-service: how often maintain runs by itself (default daily, 0 off)
  JITK_STORAGE            where scan writes and Read looks: ladybug (default, this server's database)
                          or a name in the storage list
  JITK_STORAGES           the storage list (default $JITK_HOME/storages.json)
  JITK_PARSER_CONFIG      parser settings (default $JITK_HOME/xberg.toml, made at first start)
  JITK_LADYBUG_MODEL_PATH, JITK_LADYBUG_MODEL_DIGEST
                          optional local semantic model and its expected digest
  HF_HUB_CACHE, HF_HUB_OFFLINE=1
                          where scan finds its embedding model on this machine, and not to download it
  JITK_OWNER_TIMEOUT_SECONDS  how long a proxy waits for one answer of the shared owner (3600)
  JITK_WORK_EVENTS=off    stop writing work events (OpenTelemetry spans as JSON lines) to stderr";

fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(String::as_str).unwrap_or("mcp");
    let workspace = std::env::var("JITK_MCP_WORKSPACE").map(|v| v == "1").unwrap_or(false);
    // Admission's settings are checked before anything is served: a wrong one stops the start, with its reason.
    if matches!(cmd, "mcp" | "shared-service") { bundle::check()?; }
    match cmd {
        "prefetch-grammars" => {
            bundle::check()?;
            let folder = jitk_universal_extractor::prefetch_grammars().map_err(|e| format!("{e:#}"))?;
            println!("Grammars are in {folder}");
            Ok(())
        }
        "mcp" => {
            service::serve_stdio(database()?, workspace)
        }
        "shared-service" => {
            let p = port(args.get(1))?;
            let path = database()?;
            let t = service::token(&path, true)?;
            // A second, separately installed key for a remote gateway, with the same actions.
            let gateway = match std::env::var_os("JITK_READ_MCP_TOKEN_BASE") {
                Some(base) => Some(service::token(std::path::Path::new(&base), false)?),
                None => None,
            };
            service::serve_http(path, workspace, p, t, gateway)
        }
        "shared-proxy" => {
            let p = port(args.get(1))?;
            let path = database()?;
            service::proxy(p, &path, db::database_binding(&path)).map_err(|e| e.to_string())
        }
        // The same creation the MCP tool runs; typing the command is the confirmation it asks for.
        "create-database" => {
            let name = args.get(1).filter(|_| args.len() == 2).ok_or("Usage: jitk-ladybug create-database NAME")?;
            let ws = workspace::Workspace::unopened();
            ws.create(&serde_json::json!({"confirm": true, "name": name})).map_err(|e| format!("{}: {}", e.code, e.message))?;
            let path = ws.managed_path(name).unwrap_or_default();
            println!("Created {}\nSelect it with: JITK_DB={}", path.display(), path.display());
            Ok(())
        }
        "--version" | "version" => { println!("{} {}", mcp::SERVER_NAME, mcp::VERSION); Ok(()) }
        "--help" | "-h" | "help" => { println!("{USAGE}"); Ok(()) }
        // GA2: an unknown command is a usage error, not a missing feature.
        other => Err(format!("unknown command '{other}'\n\n{USAGE}")),
    }
}

fn main() {
    mcp::diagnostics::init();
    if let Err(e) = run() { eprintln!("{e}"); std::process::exit(2) }
}
