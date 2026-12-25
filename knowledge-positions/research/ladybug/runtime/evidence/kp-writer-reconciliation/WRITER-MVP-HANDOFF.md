# Writer MVP continuation
PR #30, branch codex/reconcile-rust-kp-writer. Preserve archive/kp-writer-before-lifecycle-split. Read WRITER-LIFECYCLE-LESSONS.md first.
Human directive: continue breadcrumb and ORT iterations until MVP; report measured operation durations, defects, fixes and remaining gaps. No database reset, no redesign, no maintenance on writer critical path.
## Executed
- 5e1d361f: transferred version reconciliation and rebinding to maintain.rs.
- f3c55044: ordinary admission uses native identity upsert and edge merge; no proof scan or replay.
- 2d9c6c7f: maintenance invokes existing link reconciler.
- Run https://github.com/l00p3rl00p/barely-passable-ai-stuff/actions/runs/51722218998 failed compilation E0433 missing T in maintain.rs:709. Cargo command elapsed 13.5s from logs; no runtime timing.
- a7fea246: corrected LogicalType reference.
- c1b2a20d: extended production breadcrumb to four identical admissions and exact item/edge counts; pending result.
## Next critical path
Read latest push workflow result and job logs; fix actual failures, rerun. Verify native payload fidelity, location/lexical, temporal, vector, graph, no invented resonance, four identical admissions, changed source, renamed source, negative boundary test, no maintenance invocation. Record individual spans for parse, emit, native admission, construction, hashing, native write, commit. Existing test is production admit_one call, not public MCP test. Do not declare MVP until evidence passes.
## Open defects/risks
Native MERGE syntax and behavior unverified. Existing identity includes version; preserve accepted findings. Native observation replacement still deletes/recreates same-version chunks; review unnecessary duplicate work. Existing legacy proof/replay code disconnected but still in file. Maintenance transfer unverified; deletion/pruning/historical retrieval and same-version parser changes not solved. No full suite or release approval. No database reset performed.
