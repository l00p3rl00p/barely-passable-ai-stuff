# Ladybug Rust read-only MCP — macOS operations

## Scope

This installation exposes already recorded Knowledge Positions from the existing Ladybug databases.
It is not an ingestion, enrichment, maintenance or migration workflow. Python is not a runtime
dependency. Shell installers may use Python for configuration and smoke tests; the MCP itself
executes the native Rust binary. Existing database files remain in place.

## Installation and access

From the existing Git checkout:

```bash
cd ~/Developer/GitHub/barely-passable-ai-stuff &&
git fetch origin fix/rust-kp-read-mcp &&
git show origin/fix/rust-kp-read-mcp:knowledge-positions/research/ladybug/runtime/connect-chatgpt.sh |
bash -s -- "$PWD"
```

The installer uses the Git worktree and existing Cargo target directory. The local installer builds
or reuses the binary, runs one existing-KP smoke test, and registers the read-only stdio executable
in Codex, Claude and Antigravity. The connection installer hands the HTTP process to the macOS
user LaunchAgent `org.jitk.rust-ladybug-read` (RunAtLoad, KeepAlive), and reuses the existing Tailscale
HTTPS ingress and its `/jitk-rust` mount. The server is loopback-bound on port 61210; the public
hostname is explicitly allowed by the Rust SDK. The authenticated existing Q JITK gateway is
the ChatGPT connection. The old Python launcher and managed owners were disabled without deleting
database files. No other existing ingress route is removed.

After launchd registration and route configuration, the installer returns. It does not wait for
remote capabilities, domain enumeration or retrieval. “INSTALLED” is not a claim that remote
calls have succeeded. The previous installer made two synchronous domain enumeration calls
after launchd handoff, which could hold the terminal; these calls were removed.

## Lifecycle

No foreground server, nohup, bg or disown is needed. At the message
`Rust LaunchAgent installed: org.jitk.rust-ladybug-read (not attached to terminal)`,
launchd already owns the service. Interrupting an old installer's subsequent verification with
Ctrl+C does not intentionally stop the agent. Inspect the service without reinstalling:

```bash
launchctl print "gui/$(id -u)/org.jitk.rust-ladybug-read"
tail -n 30 "$HOME/jitk/jit-rust-ladybug/mcp.log"
```

Restart only when intentionally needed:

```bash
launchctl kickstart -k "gui/$(id -u)/org.jitk.rust-ladybug-read"
```

The user must be logged in for this LaunchAgent. The launchd configuration is distinct from
service availability and remote MCP connectivity.

## Independent read tests

Using the existing Q JITK connection, rather than the duplicate experimental Rust plugin:

1. Call capabilities; inspect identity for Rust, read-only mode, database binding and version.
2. Call list_projects or native_list_databases for current discoverable domains; no registration.
3. Select a domain with scope.project and retrieve an existing KP by ID using get.
4. Search a second domain and get a returned ID using the same explicit scope.
5. Investigate the original buffer failure with read-only bounded tests separately; do not
   introduce ingestion, deterministic enrichment or maintenance.

The list implementation currently opens candidate databases to inspect recorded authority.
Enumeration can be slow; its performance is a separate retrieval issue, not a service startup
requirement. Never substitute a fixed domain registry for live discovery.

## Evidence — 2026-12-18

- Mac: runtime `0.7.0-alpha.1` built from `fba3bf7` incrementally in 10.42 seconds;
  local stdio returned an existing UKC record, listed 12 domains, registered the three clients,
  and installed the LaunchAgent. The earlier installer was still waiting on post-install checks.
- ChatGPT via Q JITK: capabilities returned Rust, read-only, `python:false`; get returned
  `ukc:v1:01350aff07f4822f10593fb1f2cbe888b422a886e89dd6f54063d802e138192e`
  from `jitk-knowledge`, then search and get returned
  `ukc:v1:2064133bdc4ddbdf745d6886963aa3cc10c35d5e05ccc91a9e6966c2b1c83e76`
  from `quadris-knowledge`. The previous HTTP 403 was resolved. The separate experimental
  Rust plugin returned HTTP 401; it is not needed to use the already working Q JITK route.
- Remote full domain enumeration was slow; completion was not established at the time of this
  observation. The read-path buffer-overflow issue remains untested under sustained workload.
- Installer shell syntax checked after removing blocking remote verification; revised installer
  not executed on the Mac. No additional rebuild or reinstall is needed for the already-running
  service just to apply this installer/documentation change.

This is operational evidence, not a Phase 1 SDF conformance certification.
