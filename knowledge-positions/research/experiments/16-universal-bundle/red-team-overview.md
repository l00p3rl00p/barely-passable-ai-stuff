# AgentFixes Red Team — candidate 2e10425b48d767919b5b0e40b2c13bcb9db3abd0

Disposition HOLD. Skill blob 7b5c31f21681429116f1f88fb44dfbe86df7b42c in AgentFixes/skills/red-team/SKILL.md. Five perspectives by same reviewer; independent agent and ATP graph tools unavailable. Scores are qualitative, not statistical.

Intent: single access, parse, OKF emission, existing KP construction, native MCP write. Reuse demonstrated mechanisms; KISS/YAGNI. No production schema redesign authorized.

## False wiring
All seven changed files inspected: main.rs calls extract_input, from_extracted, ladybug::arguments and publish_many; lib.rs invokes native extract; ladybug.rs and mcp.rs reached by main; workflow invokes intended binary after build; both READMEs describe fixture scope. Inherited writer.rs materializes source and groups only. URI emit and single publish helper not exercised by main. Embeddings enabled but not invoked. Destination selection hardcoded. No successful seam evidence; ATP scan unavailable.

## Five-team compliance matrix
| ID | Team | Item | Status | Confidence | Minimal correction or evidence |
|---|---|---|---|---:|---|
| 1 | Delivery | Access / parse / OKF | Unverified integration | 80% | Run actual packaged fixture. |
| 2 | Risk | KP construction | Incomplete | 35% | Reuse native fields and existing Positions primitives; missing chunks must not silently imply complete. |
| 3 | Framework | Destination independence | Incomplete | 50% | Connect actual mapping selection, no new protocol. |
| 4 | Delivery | Native MCP write | Unverified integration | 75% | Actual acknowledged Rust executable write. |
| 5 | Operations | Build and cache | Unverified | 60% | Observe successful release build and cache reuse timings. |
| 6 | Risk | Repeated admission / partial writes | Incomplete | 30% | Reuse established destination semantics; test separately from timed fixture. |
| 7 | Coherence | Documentation / evidence | Partial | 70% | Preserve exact run outcomes, artifacts, actual invocation. |
| 8 | Coherence | First-source journey | Incomplete | 35% | Demonstrate one install/configure/execute path with actionable failure and recognizable success. |
| 9 | Framework | Complete carriers | Incomplete | 25% | Reuse native structure and established grouping/vector capability; retained JSON is not computed knowledge. |

Runs 51908130374, 51908367955, 51908820692 inspected: all compiling; no integrated admission timing. Earlier run 51907538812 failed ZIP dependency resolution. Separate stage timings are not integrated proof. No equivalent historical baseline recovered.

Methodology fidelity: task 80%, review 80%, critical second check 75%; below 95. Independent agent, ATP scan, full governance scanning, runtime adversarial/recovery and seam execution unavailable or incomplete; no five-iteration claim. GUI tests inapplicable. No implementation changes during review. Future corrections must address evidenced defects, not create new subsystems. Append-only record.
