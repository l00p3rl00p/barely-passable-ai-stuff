# Two owner questions: database size and DSH memory (Ladybug 0.23.1, code c6d0eaa)

## Direct answers

**"Did you correctly use the Ladybug JITK?"** Partly. Earlier round: I queried it, but missed that the 1 GiB "default" was our own cap. This round: I used it before checking issues and source (after one web search, with the DSH run going alongside).

**"Database never shrinks. Known data issue, or are you not running compression?"**
Compression is on. It is not a data problem. It is how the engine behaves.

- In my runs the file never got smaller: not after CHECKPOINT, reopen, deleting every item, or dropping the two big tables. The space is marked free inside the file.
- Ladybug's compression does not compress string bytes. It only removes some duplicate strings and packs numbers. Most of our columns are strings.
- The one thing that made a smaller file was EXPORT DATABASE then IMPORT DATABASE into a new database: 42.86 MB to 35.86 MB (-16%).

**"Large DSH data fails at default memory. I thought Ladybug had a setting for this."**
The "default" that failed was **our kit's cap of 1 GiB**, not Ladybug's default. Earlier reports of mine called it the default. That was wrong.

- With Ladybug's own default (80% of RAM, 19.2 GiB on this 24 GiB Mac) the exact DSH manifest **passes**. This does **not** show it will pass on the 10 GB Linux box: there the failure was exit 137, which fits the operating system killing the process, and a bigger pool would not prevent that. Not tested there.
- The setting you remember is `spill_to_disk`. It is already on. The docs say it covers `COPY FROM` only, and it did not save us.
- A bigger finding: the Ladybug **Python driver** holds buffer-pool memory after each of our bulk loads. When I cleared that cache in a scratch run, DSH **passed at our 1 GiB cap**, twice.

## 1. Memory

### Runs (real DSH corpus, 194 of 194 files matched the manifest checksums)

Mac with 24 GiB RAM, `/usr/bin/time -l`, 2 query threads, 128 MB checkpoint threshold (the kit's values).

| Run | Pool | Result | Time (real) | Max RSS | Peak footprint | DB file |
|---|---|---|---:|---:|---:|---:|
| Native default (argument removed) | 19.2 GiB | **PASS** 194/194, 621,166 records | 114.6 s | 2.11 GB | 3.92 GB | 677 MB |
| Kit cap, unchanged code (observed only) | 1 GiB | **FAIL** after 64 sources: `Buffer manager exception: Unable to allocate memory! The buffer pool is full and no memory could be freed!`, in `COPY JEdge` | 58.0 s | 2.51 GB | 3.71 GB | n/a |
| Kit cap, driver cache cleared after each COPY | 1 GiB | **PASS** 194/194, 621,166 | 105.4 s | 2.90 GB | 3.89 GB | 618 MB |
| Same, repeat | 1 GiB | **PASS** 194/194, 621,166 | 137.7 s | 2.48 GB | 3.38 GB | 749 MB |

- Passing `buffer_pool_size=0` does **not** mean "default" in 0.23.1. It raises `The given buffer pool size should be at least 4096 bytes`. Omit the argument.
- `bm_info` samples do **not** show the mechanism. At COPY call 20 the pool in use was 424 MB with the cache kept (failing run) and 894 MB with it cleared (passing run). The figure includes memory the engine can evict. The case for the cache rests on pass/fail and on the upstream report only.
- Process memory (2 to 4 GB) is far above the pool because the kit builds all records in Python first. The pool setting does not limit that part.
- The DB file differed by up to 20% between runs of the same data. I do not know why.

### The driver cache

- `native_bulk.copy_table` sends a new Arrow table as a parameter on every `COPY`.
- The installed 0.23.1 `ladybug/connection.py` keeps a prepared statement per query and per Arrow object. Each one holds buffer-pool memory until the connection closes.
- This is reported in [ladybug#1676](https://github.com/LadybugDB/ladybug/issues/1676) and fixed in [ladybug-python PR 84](https://github.com/LadybugDB/ladybug-python/pull/84), merged 2026-11-28. The installed 0.23.1 package still has the old code. PyPI's latest is 0.23.1.
- My test cleared the **whole** statement cache (`connection._pybind_implicit_prepared_cache`, a private field). PR 84 only stops caching Arrow/DataFrame statements. So the released fix is expected to help the same way, but I have **not** run it.

### Documented settings

| Setting | What official material says |
|---|---|
| `buffer_pool_size` default | The docs pages I searched do not state it for the library. They give 80% for [Ladybug Explorer](https://docs.ladybugdb.com/visualization/lbug-explorer/). The Python docstring and [v0.23.1 source](https://github.com/LadybugDB/ladybug/blob/v0.23.1/src/main/database.cpp) say about 80% of system memory. Measured: 20,615,843,020 bytes. |
| `spill_to_disk` | [Configuration](https://docs.ladybugdb.com/cypher/configuration/): spills during `COPY FROM`, default true, not for in-memory or read-only. [Import](https://docs.ladybugdb.com/import/): about large relationship-table loads. Measured: `True` under kit and native settings. |
| Related issues | [#1678](https://github.com/LadybugDB/ladybug/issues/1678) (string checkpoint needs pool memory; closed), [#760](https://github.com/LadybugDB/ladybug/issues/760) (COPY needs pool by columns x threads; closed), [#1699](https://github.com/LadybugDB/ladybug/issues/1699) (query memory; open). |

## 2. Size and shrinking

### What reclaims space (copy of a fresh docs database, 38,246 items)

| Step | File bytes | Free bytes inside file |
|---|---:|---:|
| Fresh scan | 42,856,448 | 5,021,696 |
| CHECKPOINT; reopen | 42,856,448 | 5,021,696 |
| Delete all JItem (with edges) + CHECKPOINT; reopen; CHECKPOINT again | 42,856,448 | 26,865,664 |
| DROP TABLE JEdge, JItem + CHECKPOINT; reopen | 42,856,448 | 35,311,616 |
| EXPORT DATABASE then IMPORT into a new database | **35,856,384** | not measured |

- After import: 38,246 items and 38,090 edges, same counts. I did not compare content or run the kit against the imported database.
- The export folder was 18.5 MB (Parquet plus Cypher).
- Free space is reused. The earlier round saw growth stop on the third reset (FIXES.md, row b). Long-term bound is untested.

### Is compression on?

Yes. The kit does not pass `compression`, so the engine default applies. `storage_info` over all columns shows pages by method: INTEGER_BITPACKING 676, BOOLEAN_BITPACKING 83, UNCOMPRESSED 5,688, no label 2,775 (primary-key index entries).

### Largest columns (`storage_info`)

| Column | Bytes | Method |
|---|---:|---|
| JItem._PK | 8,450,048 | index (no label) |
| JNative.payload_data | 4,345,856 | UNCOMPRESSED |
| JItem.id_data | 3,076,096 | UNCOMPRESSED |
| JEdge.bwd_edgeKey_data | 2,752,512 | UNCOMPRESSED |
| JItem.authorHash_data | 2,744,320 | UNCOMPRESSED |
| JItem.logicalHash_data | 2,744,320 | UNCOMPRESSED |
| JEdge.fwd_edgeKey_data | 2,707,456 | UNCOMPRESSED |
| JItem.spanHash_data | 1,478,656 | UNCOMPRESSED |
| JReceipt._PK / JNative._PK | 1,433,600 / 1,376,256 | index |
| JItem.lexical_data | 1,069,056 | UNCOMPRESSED (783,499 characters of text) |

### Why long strings are uncompressed

- [v0.23.1 `dictionary_column.cpp`](https://github.com/LadybugDB/ladybug/blob/v0.23.1/src/storage/table/dictionary_column.cpp) creates the string **data** column with compression hard-coded to `false`. Only the offsets follow the setting.
- With compression on, `dictionary_chunk.cpp` stores identical strings once per chunk.
- The engine's compression types are: uncompressed, integer bit-packing, boolean bit-packing, constant, ALP (floats). There is no text compressor. This applies to all strings, short or long.
- The old Kuzu request for text compression, [kuzu#2861](https://github.com/kuzudb/kuzu/issues/2861), is still open.
- The [indexes page](https://docs.ladybugdb.com/cypher/indexes/) says column data is "Zstandard by default". I found no Zstandard in the native column compression code. I do not know what that sentence refers to.

### Is not-shrinking known?

- **Docs:** searching the docs at db6b7c5 found nothing on vacuum, shrink or reclaim. [CHECKPOINT](https://docs.ladybugdb.com/cypher/transaction/) only merges the log. [Export/import](https://docs.ladybugdb.com/migrate/) is described for migration, not for compaction.
- **Kuzu (Ladybug's predecessor):** [kuzu#4798](https://github.com/kuzudb/kuzu/issues/4798) asked for VACUUM. A maintainer replied that there was none and it was on the roadmap. That is old Kuzu evidence, not a Ladybug statement.
- **LadybugDB:** my searches found no issue that is exactly "delete does not shrink the file". [#1595](https://github.com/LadybugDB/ladybug/issues/1595) (open) is related: a **failed** checkpoint grows the file. Our failed runs could hit that.
- **Source:** a comment in `page_manager.cpp` says the file does shrink when the free range is at the end. The function it calls (`FileHandle::removePageIdxAndTruncateIfNecessary`) only lowers an in-memory page count; I saw no disk truncate in it. My runs showed no shrink. I did not trace every path or test a case built to leave only tail pages free.

**Conclusion: engine behaviour, observed and consistent with the source. Not caused by our settings. Not a documented promise either way.** Our schema decides how big the file is (many long text IDs and hashes, plus their indexes), not whether it shrinks.

## 3. Did I use the Ladybug JITK correctly?

This round: public MCP (`mcp_selfuse.py`), scratch database, `ladybug-docs@db6b7c5`: 156 sources, 38,246 records. I ran it with `--admin` so it could scan.

| Question (lexical search) | Verdict | What came back / confirmed by |
|---|---|---|
| `buffer_pool_size` | MISS | Only the testing-framework page. |
| `bufferPoolSize` | MISS for the default | A Go example that sets 1 GiB. |
| `buffer pool` | MISS (ranking) | 5 hits all from `cli.mdx`; never reached Import or Explorer (found by grep). |
| `spill_to_disk` | HIT | Configuration page. |
| `enable_compression` | zero hits | Not a documented name. |
| `compression` | PARTIAL | CLI `--no_compression`, indexes page. Nothing on string compression; source code answered it. |
| `storage_info` | zero hits | Not found in these docs. |
| `CHECKPOINT;` | HIT | Transaction page. |
| `vacuum`, `shrink`, `reclaim` | zero hits | Same finding as the earlier round. |
| `EXPORT DATABASE` | HIT | Migrate page; then proven by the run. |

Earlier round: the JITK was queried (its log shows `spill`), but I did not question that the 1 GiB "default" was our own line of code (`jitk_ladybug.py:43`). The JITK could not have told me that: it held the docs, not our kit or the driver.

## What I did not do, and next steps (nothing was changed in the product)

1. Memory fix choice, yours to make:
   - raise or remove the 1 GiB cap (proven to pass here; uses up to 80% of RAM if the engine needs it);
   - or stop the driver cache from holding memory: take the ladybug-python release with PR 84 when it exists, or reopen the connection between batches (suggested in the #1676 thread). Neither is tested here.
2. Size: EXPORT/IMPORT is the only reduction I saw. It writes extra files, so it still needs your approval under the SDF rule.
3. Worth reporting upstream: no shrink after delete/drop, and the Zstandard sentence. I did not post anything.
4. Not tested: Linux or the 10 GB box, the Barely corpus, SDF at native default, DSH with PR 84.

**Confidence:** about 95% on "no shrink" and "DSH passes at native default" (this Mac). About 85% that the driver cache is the main cause of the 1 GiB failure: one failing control run here (plus the earlier round's failures) against two passes with the cache cleared. This rests on pass/fail, not on a memory measurement of the cache.

## Reproduce

Scratch only, under the session scratchpad `<scratch>/q3/` (may be cleared on reboot): `code` (c6d0eaa), `code-native` (one line changed: `buffer_pool_size` removed), `scan.sh`, `leak.py`, `space.py`, `shrink.py`, `queries.json`, `out/`. The extractor binary is the earlier round's build (`../r2/build`).

The cache test wraps the kit's `copy_table` and, after each non-empty call, runs:

```python
with con._prepared_cache_lock:
    con._pybind_implicit_prepared_cache.clear()
```
