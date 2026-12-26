# Experiment 16 — integrated execution evidence

Tested revision: bb835ada8409e8d432c993fa56472a6a0ce39afd.
[Successful run 51909807487](https://github.com/l00p3rl00p/barely-passable-ai-stuff/actions/runs/51909807487), [job 160492236877](https://github.com/l00p3rl00p/barely-passable-ai-stuff/actions/runs/51909807487/job/160492236877).
Fixture: knowledge-positions/research/paper-2.md; observed SHA256 ef5138801535edb122b9d8e944b449ab8005a7b92568c5679a3ce86a40b3d619. Historical fixture 76,152 bytes; exact byte identity across historical runs not independently established.

| Measurement | Result |
|---|---:|
| Internal access through MCP completion, including startup/schema/shutdown | 3517.823 ms |
| Shell wall time | 3524 ms |
| Shell user/system CPU | 808/357 ms |
| Release compilation | 713.745 s |
| Position rows submitted | 11 |
| Vectors computed/written | 0 |
| Readback | Not performed |

Cache hit: xberg-probe-v1-Linux-941c84d75f4e6211a424f4a9a4d48f7cef4c2d3a. Xberg resolved ZIP 8.6.0, legacy extractor ZIP 9.10.1; both compiled. Successful cache save. [Lockfile artifact 17897821862](https://github.com/l00p3rl00p/barely-passable-ai-stuff/actions/runs/51909807487/artifacts/17897821862), SHA256 4ea6cc344e0129c9edd1c22b20839905dff6b5c03849b3a77fb8720042c4b7b6; artifact bytes not embedded here.

Earlier failed runs 51908130374, 51908367955, 51908820692: 21 Xberg compilation errors involving ZIP 9.x API, build 781.449, 753.704, 663.586 s respectively. Prior failed run 51907538812 tried forcing ZIP 8 globally, incompatible with legacy requirement.

## Comparison, not an equivalent control

| Earlier run | Paper II observation |
|---|---|
| 51897912541 / exp13 | warm access 0.016 ms; extraction + OKF emission 2.971 ms |
| 51900392556 / exp14 | 160 positions; 8.913 ms construction including reparse |
| 51905761628 / exp15 | 3.543 ms mapping, 151.460 ms MCP write, 160 positions |
| 51893502676 / exp11 | 10 group vectors, 256 dimensions; warm vector computation 12.751 ms |

Sum of exp13–15 separate stage observations = 166.903 ms; not integrated elapsed time. Original pre-experiment equivalent access-to-write control remains unrecovered. Do not use unsupported control values from chat as verified measurements. Exp16 group-only constructor differs from exp14, and vectors are not invoked. No claim of equivalent coverage or speedup.

MCP log timestamps suggest startup ~2713 ms (server start to DB connected); approximate only. Large observation payload logging creates timestamp skew: final log timestamp 06:47:09.551Z versus process wall time 3.524 s and observation timestamp ~06:46:24.110Z. Do not subtract log timestamps to infer exact parsing or database-write time. Use monotonic stage timers in the next run.

## Corrections for bundle owner (not implemented by experiment reviewer)

- Preserve the exact proven parser dependency graph, lockfile and build/runtime settings, not merely source. Both ZIP versions must resolve to the respective consumers. Preserve native HEIF prerequisite and exact cache paths.
- Preserve source-specific chunker selection, native structural fields and direct OKF renderer. Restore proven group vector computation and carry its values into destination mapping; compiled capability is not executed capability.
- Preserve native observations; materialize actual structural positions and spans, not merely group nodes or serialized observations. Compare outputs against prior runs without forcing counts from a different constructor.
- Use destination-selectable mapping and native MCP transport settings; no hardcoded Ladybug selection in universal CLI. OmniGraph live connectivity has not been verified.
- Instrument access, extract+emit, KP construction, vector computation, mapping, MCP startup/discovery, schema setup, write acknowledgement, shutdown using monotonic durations. Keep original total and cold/warm distinction; do not add readback to timed path.
- Reuse the session for steady-state measurement and report cold startup separately. Avoid dumping full payloads to logs; retain digest and count as evidence.
- Recover original writer control on same source revision and equivalent output scope; report unavailable if not recoverable. Do not conflate prior partial timings with full control.

This is experiment evidence and handoff, not production approval. Bundle owner retains application-code ownership. No independent agent handoff beyond human-reported ZIP/configuration information was accessible at time of recording.
