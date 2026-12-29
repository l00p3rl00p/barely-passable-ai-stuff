# Before OmniGraph is reinstalled or updated

What has to be put back, and why. Checked with OmniGraph 0.17.1 on Linux, 2026-12-26.

## Our changes

| # | What | Where | Why | Without it |
|---|---|---|---|---|
| 1 | MCP request size 64 KiB -> 32 MiB | `omnigraph-mcp-32mb.patch` | The size is a constant in OmniGraph's source, with no setting. An official release always has 64 KiB again | Everything still loads, in many more requests, each its own commit |
| 2 | Total room for MCP requests 64 MiB -> 1 GiB | `omnigraph-server.env` | The server reserves the largest allowed size for each request before reading it | Goes with 1: only two MCP requests fit at once, lookups included |
| 3 | Thread stack 8 MiB | `omnigraph-server.env` | 0.15.0 crashed on MCP calls on macOS | Not needed by 0.17.1 on Linux; not checked on macOS |
| 4 | Embedding key placeholder | `omnigraph-server.env` | `cluster.yaml` reads it | Server says ready, the graph answers 503 |
| 5 | Schema with `KnowledgeItem`, `Relationship`, `NativeOutput` | `schema.pg` in this folder | The writer uses these types | Loads are refused |
| 6 | Policies | the installation's policy files | Without a policy, reads and writes are denied. The writer's identity needs `read` and `change` on an unprotected branch | 401/403 |

1 to 4 are ours to put back after every reinstall. 5 and 6 live in the cluster folder and survive replacing the program.

## Order

1. Read the release notes. The command line tool and the server must be the same version.
2. Stop every writer, then the server, normally. A killed server can leave its lock behind.
3. Copy the whole cluster folder. A storage upgrade has no way back except that copy.
4. Build tools: Rust, a C compiler, and `protoc` (macOS `brew install protobuf`, Debian `apt-get install protobuf-compiler`). Without `protoc` the build fails only after several minutes.
5. Get the source of the new version, `git apply` the patch, build with `cargo build --release --locked -p omnigraph-server --bin omnigraph-server`. If the patch does not apply, look for `REQUEST_BYTES` in the new source: it may have moved or become a setting. Keep the `target` folder: a first build compiles about 800 packages.
6. Load `omnigraph-server.env` in the start script, start the server.
7. Check. `--version` prints the same for a patched and an official program, so test it: send an MCP request larger than 64 KiB; an official one refuses it. Then one read, one write on a working branch, and one read of the same record.

## Lessons: writing through OmniGraph's MCP

1. **The request limit is not the load limit.** 64 KiB is the size of one message. `load` itself takes 8,192 rows and 32 MiB per type and commit.
2. **Two kinds of cutting are needed.** Many records are packed into several requests. One record that is too long is cut into pieces (`NativeOutput`). OmniGraph does neither.
3. **Reading has its own limit: 96 KiB per answer**, data included twice. A larger value can be stored but never read back, whatever the request size.
4. **Each `load` is a commit.** Few large ones are much faster than many small ones, and parallel ones were slower.
5. **`load` with `merge` replaces the whole row.** Fields left out are emptied, enrichment included. Never reload a record that is already there; change it with `mutate`.
6. **`overwrite` replaces all records of that type on the branch**, not only the files being loaded. The writer does not use it.
7. **Types without a key duplicate when loaded twice.** Give every row a fixed `id`.
8. **Empty vector columns still count** toward the 32 MiB: 6,144 bytes for each `KnowledgeItem` with its
   three vector columns.
9. **Write the record that says "finished" last.** An interrupted file is then simply done again.
10. **An unanswered write may have landed.** Report it as unknown, look, do not resend blindly.
11. **"Ready" does not mean the graph works** (see 4 above). Check with a real query.
12. **Times hold milliseconds**, no finer.
13. **`load csv` in `mutate` lets the server fetch data itself**, but only from `s3://`, CSV only, and into allowed locations.
14. **Generated JSON swamps the graph.** Every JSON value becomes a record. In this repository three test
    reports alone gave 624,000 of the first 660,000 records. Leave test output out of what is loaded.

## Checked with both changes in place

This repository's `main` (`0e4890da`) through the MCP only, on a 4-core Linux machine, without eight
JSON files over 1 MB: 538 of 542 entries, 1,525,441 records, 1,157 MCP calls, 376 s. The four others: a
linked folder, a scanned PDF, and two broken Office test files. A second run wrote nothing, in 9 s with 11 calls.
Without change 2, some of 12 lookups sent at once were refused with `too_many_requests`; with it none.
