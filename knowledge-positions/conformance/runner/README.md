# Shared conformance runner (requirements.md:11, :40)

A target-independent runner and portable fixtures. It drives any kit **only through its MCP entry
point**. The first target is the Ladybug Rust runtime.

```
conformance/
  runner/run.py          the runner (stdlib + the official Python MCP client, package `mcp`)
  runner/mcp_stdio.py    MCP stdio transport (SDK session + raw JSON-RPC), shared with runtime/conformance-runs
  targets/<name>.json    one adapter per kit: command, env, prepare steps, tool names, limits
  fixtures/<name>/       source/ (original blobs) + fixture.json (identity, hashes, frozen expectations)
  reports/<target>/      committed test reports
```

The runner and fixtures name SDF operations only. These are create, scan, get, search, resolve,
observation, capabilities, enrich_deterministic, export_okf, reset_all and import_okf. Tool names,
arguments, limits and bootstrap are in the adapter, so a new destination adds a `targets/*.json`
file without changing the runner.

## Run

```
python runner/run.py --target targets/ladybug-rust.json \
  --fixture fixtures/fox --fixture fixtures/woburn --fixture fixtures/unicode-link \
  --set binary=/path/to/jitk-ladybug --set anchor=/path/to/a/disposable/copy.lbdb --set commit=<sha> \
  --work /scratch/dir --out reports/ladybug-rust/<date>-<sha>.json
```

- Each fixture runs in a fresh disposable home, and the originals are copied out of `conformance/`
  first. The runner refuses a binary, anchor or work directory under `~/jitk`.
- Exit status is non-zero if any check fails.
- `--capture` freezes a fixture's expectations once, and only from a run with no failed check. It
  never overwrites existing expectations.
- **Ladybug prerequisite:** the binary will not start without an existing database. The operator
  supplies one as `anchor`, the way `runtime/tests/evidence.sh` takes DB_SOURCE. No database is
  committed here.

## What the runner checks, per fixture

1. The original blobs match the sha256 and byte counts in `fixture.json`. If not, the run stops.
2. create, scan and deterministic enrichment complete.
3. Each source record is fetched by an ID **the runner computes** with UKC-ID-1
   (`core/identity.md:12-14`). Every other record is enumerated and fetched.
4. For every record, the runner rebuilds the six-string ID input, encodes it, hashes it and
   compares the result with the returned ID. It also checks the authority and that the source
   version is the blob's sha256, and that the relation list is not truncated.
5. Each native observation is fetched. The target must verify it (`matches_recorded`), and the
   runner hashes the payload.
6. The source and every record with a known span are resolved. The bytes must equal the blob or
   the blob's byte span.
7. Export/import: export every record (batched to the adapter's limit), reset_all, import, then:
   - every record must be identical to before;
   - a repeat import must be a no_op;
   - deterministic maintenance must still complete or no_op.
8. Vector space: the runner records the declared profiles and metrics. For each record with a known
   space, it recomputes the encoder input hash from the adapter's `vector_input` template.
9. The results are compared with the frozen expectations: authority, records with ID inputs,
   relations, observation hashes and resolved-byte hashes.

Negative controls were run on 2026-12-09 on scratch copies, not committed:
- a fixture with one changed byte stops at check 1 (exit 1);
- a fixture with one changed expected relation fails check 9 (exit 1).

## Req-11/40, clause by clause

| Clause | Where | State |
|---|---|---|
| Language-neutral fixture runner | `run.py` speaks MCP only; fixtures are JSON plus raw bytes; the adapter holds everything destination-specific | done. The runner is Python, but the kit under test can be any language |
| Real, inspectable outputs | `reports/<target>/*.json`: every call, reply, check and output | done |
| Input: raw source bytes | `fixtures/*/source/`, with hashes in `fixture.json` `files` | done |
| Input: source identity/version | `authority`, `source_key`, `sha256:` version | done |
| Input: parser observations, native attributes | `expected.observations` (payload hash); full payloads in the report | done for the shared extractor |
| Input: observed edges | `expected.relations` (parser `contains`, `links_to`; enrichment `part_of`) | done |
| Output: canonical ID input bytes/hash | `expected.records[*].id_input`, `id_input_utf8_hex`, `id_input_sha256`; recomputed every run | done |
| Output: logical records | report `logical_records` | done |
| Output: relation lists | report `relations` | done |
| Output: vector space | declared profiles and metrics, per-record space, dimensions, encoder and input hash | **partial**: the target does not expose vector values over MCP, so the values are not compared |
| Output: exact resolved source bytes | report `resolved`, compared with the blobs | done |
| Output: export/import verification | report `export_import` and its checks | done |
| Req-40: expected IDs, hash input bytes, blobs, relations | `fixture.json` `expected` | done |
| Req-40: encoder outputs | encoder input hashes and vector metadata in the report | **partial**: not frozen in fixtures; no vector values |
| Req-40: test reports under `conformance/` | `reports/ladybug-rust/2026-12-09-f694b47.json` | done |
| Req-40: a future language runs the same fixtures | adapter design | **not shown**: only one target has run |

**How the expectations were made.**
- The IDs are checked against their six input strings by the runner itself, so they do not depend
  on any one kit.
- `kind`, `unit_key`, spans, relations and observation hashes are the **shared extractor's
  output**, captured from the first Ladybug Rust run (`expected_provenance`) and then frozen. A
  second fresh run matched them exactly.
- They are a regression baseline for that extractor contract. They are not an independent truth
  about what any parser should emit.

## Findings from the first runs

- In an earlier ordering, import_okf was run on touch-0 records, followed by
  `enrich_deterministic`. That returned `partial` with `incomplete_admission` for every imported
  position. The final ordering enriches before export, so that case is not in the committed
  report.
- `export_okf` takes at most 50 IDs per call. The adapter's `export_max_ids` handles this.

## Update 2026-12-09: stored vector values and export paging

- A target may declare `vector_values` (`tool`, `args`, `path`). When it does, the runner reads each
  record's stored vector values (read-only) before export. It checks that each recorded profile's
  `dimensions` equals the number of values, and that the values are identical after the
  export / clear / import cycle. The report records both the runtime's `values_sha256` and the
  runner's own sha256 of the canonical values. The runner does not re-run encoders.
  `targets/ladybug-rust.json` reads them through `get_ladybug` `options.include_vectors`.
- `export_okf` on ladybug-rust now pages instead of refusing more than 50 IDs (`pagination.next_cursor`
  passed back as `options.cursor` with the same IDs). `export_max_ids: 50` stays as the batch size.
- Frozen fixture expectations for `observations` were captured at f694b47 with parser identity
  `jitk-extractor-0.1.0@619967b…`. After the extractor promotion (`@cf67020…`) that check fails on
  every fixture. Swapping only the parser string back reproduces every frozen digest (fox 1/1,
  woburn 1/1, unicode-link 2/2). The fixtures were not re-captured here; re-capturing is a human call.
## What "270 passed" means (check classes, added after watchdog #29)

Each check in a report carries a `class`, and `summary.checks_by_class` counts them. Only the
**independent** class recomputes a value without trusting the target. The 2026-12-09 report
breaks down as follows:

| Class | Passed | Meaning |
|---|---|---|
| independent | 153 | recomputed from the fixture bytes: UKC-ID-1 IDs (49), authority and version (49), resolved bytes (48), blob hashes (3), source records found by computed ID (4) |
| consistency | 22 | the target agrees with itself: encoder input hashes against the target's documented template (19); records identical after export/import (3) |
| drift | 15 | matches expectations captured earlier from this same kit; this catches change, not error |
| target_self_report | 53 | the target asserts it: observation verification flags (4), relation lists not truncated (49) |
| outcome | 27 | an operation returned the expected outcome |

These are not 270 independent proofs.

## Update 2026-12-09: fixture expectations re-captured at the new parser identity

The frozen expectations of `fox`, `woburn` and `unicode-link` were re-captured with `--capture`, at
runtime commit 4d5df01 (binary sha256 `84aa445c…d7f0d`). The parser identity there is
`jitk-extractor-0.1.0@cf670206e1a99cd830a27d649f2d9fcd03f92c47`.
- **Why:** the extractor was deliberately promoted to its newest release, under the user's
  newest-version rule. Each stored observation records its parser identity, so the frozen
  `observations` digests changed.
- **What changed:** before re-capturing, swapping only the parser string back reproduced every old
  digest. After the re-capture, only `expected.observations` and `expected_provenance` differ.
  Records, relations, authority and resolved bytes are unchanged.
- **Who decided:** the coordinator.
- **What the drift class now means:** it catches change from this new baseline.
