# Ladybug JITK — Rust runtime (in progress)

Native Rust implementation of the Ladybug JITK MCP, per the
[SDF conformance specification](../JITK-Ladybug-SDF-Conformance-Review.md) (spec revision `6cc50d2`).
It is fully Rust: no Python, no subprocess, no wrapper around the old runtime. The engine is embedded
in-process through `lbug =0.23.1`, the same storage engine as `ladybug==0.23.1`, so it opens existing
databases unchanged.

**Status: PARTIAL. Phase 1 is 0/8 established.** The Python runtime is not a conformance reference:
it violates the SDF in the ways the spec lists. Tests that compare against Python output only prove
that old behaviour was preserved; they are never SDF evidence.

## Phase 1 (spec §2), evidence only

| Component | Phase 1 | What exists now | What is missing |
|---|---|---|---|
| Universal scanner | NO | `jitk-extractor` (Rust, reused) | linked admission in progress |
| Target emitter | NO | — | in progress (`admit.rs`) |
| Target KP writer | NO | — | in progress (`admit.rs`, §3.1) |
| Target KP enricher | NO | — | touch-1 writer in progress (`enrich.rs`, Cypher) |
| Retrieval | NO | get, neighbors, search (all methods but ranked), answer, resolve, working set | ranked; native text units; Dropbox/reader access |
| Target KP maintainer | NO | — | not started |
| Interchange | NO | — | export_okf not started |
| Operational interface / MCP | NO | 26-tool surface; one table drives callable tools and capabilities (§3.6); bounded drain | 16 of 26 tools answer `unsupported` |

## Spec violations addressed (code + real runs)

- **§3.2:** `get` returns the recorded record only. `resolve` alone fetches and verifies the
  original: whole-source digest against the version, then span digest against the evidence. Verified
  over MCP stdio on a disposable copy: inputs `tests/fixtures/resolve-calls.json`, output `tests/evidence/resolve-wire.json` (receipt redacted).
- **§3.3:** search answers every non-ranked method from admitted knowledge. Results are candidate
  leads (`originals_read: false`), and the hybrid default excludes ranked.
- **§3.4:** neighbors and the 14 traversal algorithms use recorded `JEdge` relations only.
- **§3.5:** answer counts the selector over recorded values. It reports recorded admission state
  (receipts, pending rebuild) separately from original freshness (`not_checked`) and runs no audit.
- **§3.6:** `tools/list` schemas, `capabilities` and `tools/call` come from one implementation table.

## Upgrade without stopping clients (gateway independence)

The owner (`shared-service PORT`) never depends on its clients. On SIGTERM it refuses new requests
at once (HTTP 503) and drains in-flight work for at most 10 s. It then exits even if a client
still holds a connection. The stdio proxy (`shared-proxy PORT`, which is how MCP clients attach)
holds no session and reads the owner token per request. It starts before the owner, reports
"temporarily unavailable" while the owner is down, and serves again after restart without being
restarted itself. Proof: `tests/lifecycle.py`, with evidence in
`tests/evidence/lifecycle-gateway-independence.json`.

## Build and test

```bash
CARGO_TARGET_DIR=/path/to/target cargo build --release
```

Semantic parity needs the pinned local model. It fails rather than skips when the model is absent:

```bash
JITK_LADYBUG_MODEL_PATH=... JITK_LADYBUG_MODEL_DIGEST=... cargo test --release
```

Wire-level calls through the real binary, on a copy of a database:

```bash
python tests/wire_calls.py CALLS.json DB_COPY OUT.json -- target/release/jitk-ladybug mcp
```

The persona suite (`../tests/test_mcp_personas.py` with `JITK_TEST_EXECUTABLE`) currently stops at
its first check, because `ranked` is not yet ported.
