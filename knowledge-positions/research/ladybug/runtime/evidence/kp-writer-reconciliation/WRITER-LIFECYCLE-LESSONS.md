# Writer and lifecycle separation — lessons learned

## Human direction, 2026-12-24
The writer constructs current source-backed KPs, writes by established identity (native insert/update), and acknowledges completion. It does not decide historical significance, repair associations, compare entire prior projections, or perform lifecycle reconciliation. Repeated ingestion must not multiply identical KPs. A changed source may produce more or fewer positions. Maintenance independently matches moved positions, reconnects accepted discoveries, identifies deprecated/deleted/unresolved targets, and prunes obsolete projections under the applicable maintenance policy. Reading should expose evidenced deletion and former associations rather than silently resolving to zero. Source-native history (e.g. Git) remains authoritative; do not manufacture historical source versions or retain a database backup as knowledge. Accepted discoveries are independently durable.

## Reusable evidence
- [June AST lifecycle specification](https://github.com/l00p3rl00p/AgentFixes/commit/b7c8998a0ef228ac704bc00e326272604598741f)
- [June implementation and tests](https://github.com/l00p3rl00p/AgentFixes/commit/ba8aa7fcba586fc639cc5158d43f08e383885afa): scan deletion detection, explicit historical triage, pruning, Git recovery.
- [July native lifecycle changes](https://github.com/l00p3rl00p/AgentFixes/commit/6695b86e8e35b1391df2fc26fe7c1a5957cff95f): flush_tombstones, explicit maintenance entry point.
- [Edge taxonomy](https://github.com/l00p3rl00p/AgentFixes/blob/e76d74e42bf685f523b756ee4eda19fffa7e5211/agent/codebase-graph/archive/AST-SEMANTIC-EDGE-TAXONOMY-PLAN.md): further review required; do not claim all edge behavior verified.
- [Preserved Rust implementation](https://github.com/l00p3rl00p/barely-passable-ai-stuff/tree/archive/kp-writer-before-lifecycle-split). No historical retention period, fallback JSON store, or backup design is adopted by this reference.

## Split inventory (admit.rs)
Writer: records, item_value, native item and edge writes, vector storage, transaction acknowledgment.
Lifecycle candidates: live_accepted, rebind_findings, rebind_one, identities, blocks, sequence, prior-source comparison, deactivation, edge retirement, link_plan/link_state/link_write.
Integrity/repair candidates: verify_unchanged, replay, proof digests, damaged-record recovery. Preserve mechanisms and tests for separate review.
Receipt consumers currently depend on JReceipt; distinguish native commit acknowledgment from source inventory metadata. Do not remove a shared schema field without reviewing its consumers.
Existing identity includes source version; identical inputs can use native upsert, changed versions need maintenance disposition. Do not silently redefine identity or overwrite accepted findings.

## Verification checklist
- [ ] Preserve original code and evidence.
- [ ] Isolate lifecycle mechanisms from writer invocation, retaining them for review.
- [ ] Native identity-based write without prior projection reconciliation.
- [ ] Four repeated ingestions: no duplicate current KPs or edges.
- [ ] Changed source: native write succeeds without lifecycle work in writer.
- [ ] Independent maintenance: reconnect unique evidenced moves; preserve unresolved discoveries; distinguish confirmed deletion from access failure.
- [ ] Read exposes evidenced lifecycle state and former associations.
- [ ] Independent pruning does not destroy accepted discoveries.
- [ ] Trace construction, native write and commit separately; derive durations from start/end.
- [ ] Run production call-chain breadcrumb and negative boundary test; report actual outcomes.
