# Read-only Rust MCP — first live Mac acceptance (2026-12-18)

Evidence source: user-provided terminal transcript from the actual Mac, not an agent-executed local test or a fixture. Runtime source commit: `6af6d0b12b02d5d5e254dc8c2bccc0902c637cfc`. Install from Git via runtime/install-read.sh on branch fix/rust-kp-read-mcp. Prior invocation reached Rust compile and failed on a capabilities JSON macro syntax error (fixed in that commit).

| Gate | Observed result |
|---|---|
| Local incremental build | PASS — dev profile finished in 21.33 s; lbug 0.23.1 and runtime compiled |
| MCP initialize / capabilities | PASS — just-in-time-knowledge-ladybug 0.7.0-alpha.1; Rust; native lbug 0.23.1; read_only:true |
| Real database binding | PASS — jitk-knowledge.lbdb; project jitk-knowledge; binding 0dcf2cf52e738c93f93d74c30a13709ba8773855c23618d92ea790ffd2f83079 |
| Existing KP get | PASS — ukc:v1:01350aff07f4822f10593fb1f2cbe888b422a886e89dd6f54063d802e138192e, markdown_event, source retrieval.md, utf8-byte span 11531..12205, touch 1 already recorded, stored lexical/name values and existing part_of relation returned |
| Original-source access | PASS for this probe — script asserts source_access.read=false before reporting PASS |
| Codex registration | PASS — global stdio server jitk-rust-ladybug enabled; actual agent retrieval not yet observed |
| Claude registration | PASS — user stdio server jitk-rust-ladybug reports Connected; actual agent retrieval not yet observed |
| Antigravity registration | PASS — config registration reported; actual connection and agent retrieval not yet observed |
| ChatGPT Rust gateway | NOT DONE — existing gateway unchanged |
| Read buffer issue / sustained retrieval / arbitrary queries and method combinations | UNVERIFIED — first get succeeds; no broader method or stress claims |

Decision: first real existing-KP read through Rust MCP **PASS**. This is a bounded read-path milestone only, not a release-level SDF conformance verdict or proof that the prior read-buffer problem is solved. No ingestion, enrichment or maintenance was requested in this test. The runtime explicitly reported read-only; independent before/after database comparison was not performed. Next acceptance checks remain consumer retrieval and read-only HTTP gateway, then observed buffer behavior through the working interface.
