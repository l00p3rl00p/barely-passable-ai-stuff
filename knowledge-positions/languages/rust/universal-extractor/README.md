# Universal JITK extractor

Native Xberg extraction and registered OKF renderer (experiment 13), existing KP identity and Arrow schemas, official Rust rmcp transport. The library accepts URI or already accessed input. The experiment CLI is deliberately a local Markdown fixture runner, not a universal source-access CLI.

Destination mapping is isolated in src/ladybug.rs. The generic MCP interface accepts a tool name and arbitrary argument maps in one session. Configure JITK_AUTHORITY, JITK_MCP_COMMAND, JITK_MCP_ARGS (JSON array), JITK_MCP_TOOL. See the experiment workflow for the actual invocation. OmniGraph mapping is not implemented.

Build: libheif >=1.19, Xberg 1.1.0, rmcp 3.13.0. Do not downgrade ZIP to 8.6.0: run 51907538812 proved incompatible with the existing extractor. The workflow retains the resolved lockfile and compiled target cache. Official Ladybug server 0.1.3 is an external Python server; the client is Rust.

Status: integrated execution unverified. The constructor currently materializes group positions and retains the native result as an observation; full structural KP construction and vectors are not established. Experimental schema and CREATE semantics are for a fresh database, not production admission. Timing includes MCP startup, schema creation and shutdown.
