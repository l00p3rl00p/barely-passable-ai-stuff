//! jitk-ladybug: Rust Ladybug JITK MCP runtime.
//! Same command line as the previous installed entry point for the MCP paths:
//!   jitk-ladybug [mcp]                 MCP over stdio, owning JITK_DB
//!   jitk-ladybug shared-service PORT   loopback HTTP owner (bounded drain on SIGTERM)
//!   jitk-ladybug shared-proxy PORT     stateless stdio proxy to the owner
//!   jitk-ladybug version | --help     version / usage; any other command prints usage and exits 2
mod admit;
mod db;
mod enrich;
mod export;
mod graph;
mod import;
mod similarity;
mod mcp;
mod native_inventory;
mod native_text;
mod obs_stream;
mod ops;
mod pyuni;
mod ranked;
mod resonance;
mod maintain;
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
    std::fs::read_link(&d).or_else(|_| std::fs::read_to_string(&d).map(|s| PathBuf::from(s.trim()))).map_err(|_| "No database selected: set JITK_DB".to_string())
}

fn port(v: Option<&String>) -> Result<u16, String> {
    v.and_then(|x| x.parse::<u16>().ok()).filter(|p| *p > 0).ok_or_else(|| "Usage: jitk-ladybug shared-service|shared-proxy PORT".into())
}

const USAGE: &str = "usage: jitk-ladybug <command>

commands:
  mcp                     MCP over stdio, owning the database (default when no command is given)
  mcp-read                MCP over stdio, native read-only database; no lifecycle workers
  shared-read-service PORT  loopback HTTP MCP with native read-only database; no lifecycle workers
  shared-service PORT     loopback HTTP MCP owner on 127.0.0.1:PORT (bounded drain on SIGTERM)
  shared-proxy PORT       stateless stdio proxy to the owner on PORT
  version                 print the server name and version
  --help                  print this help

environment:
  JITK_DB                 database the owner opens (default: the path in $JITK_HOME/default-database)
  JITK_HOME               JITK home (default ~/jitk/jit-ladybug); managed databases live in databases/
  JITK_MCP_WORKSPACE=1    operator write grant: scan, rescan, resets, create and maintain apply
  JITK_LADYBUG_MODEL_PATH, JITK_LADYBUG_MODEL_DIGEST
                          optional local semantic model and its expected digest";

fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(String::as_str).unwrap_or("mcp");
    let workspace = std::env::var("JITK_MCP_WORKSPACE").map(|v| v == "1").unwrap_or(false);
    match cmd {
        "mcp" => {
            let db = std::sync::Arc::new(db::Db::open(&database()?, true, false)?);
            service::serve_stdio(mcp::Server { ws: workspace::Workspace::new(db), workspace })
        }
        "mcp-read" => {
            let db = std::sync::Arc::new(db::Db::open(&database()?, false, true)?);
            service::serve_stdio(mcp::Server { ws: workspace::Workspace::new(db), workspace: false })
        }
        "shared-read-service" => {
            let p = port(args.get(1))?;
            let path = database()?;
            let db = std::sync::Arc::new(db::Db::open(&path, false, true)?);
            // A separately installed read MCP may use its own transport credential.
            // Keep the existing database owner's token and writable path unchanged.
            let t = match std::env::var_os("JITK_READ_MCP_TOKEN_BASE") {
                Some(base) => service::token(std::path::Path::new(&base), false)?,
                None => service::token(&path, true)?,
            };
            service::serve_http(mcp::Server { ws: workspace::Workspace::new(db), workspace: false }, p, t)
        }
        "shared-service" => {
            let p = port(args.get(1))?;
            let path = database()?;
            let db = std::sync::Arc::new(db::Db::open(&path, true, false)?);
            let t = match std::env::var_os("JITK_READ_MCP_TOKEN_BASE") {
                Some(base) if workspace => service::token(std::path::Path::new(&base), false)?,
                Some(_) => return Err("Dedicated remote owner credential requires explicit workspace grant".into()),
                None => service::token(&path, true)?,
            };
            service::serve_http(mcp::Server { ws: workspace::Workspace::new(db), workspace }, p, t)
        }
        "shared-proxy" => {
            let p = port(args.get(1))?;
            let path = database()?;
            service::proxy(p, &path, db::database_binding(&path)).map_err(|e| e.to_string())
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
