# Ladybug as a storage-list entry: state at the halt (2026-12-29, agent:r3-lbstore)

PARTIAL. No `ladybug` entry has been written, the writer has not been run, and no KP was stored in either store.

## Done
- `research/ladybug/schema.cypher`: added every field of `schema.pg` it lacked, and `NativeOutput`. Additive.
  All its tables were created on the test database through ladybug-mcp; no property name of `schema.pg` is
  missing (name check by script; types were chosen by hand and only partly exercised).

## Shared test database
- `~/.local/share/jitk/test-stores/ladybug-test.lbdb`, schema above, 0 KPs. Also a throwaway table `Probe`
  (1 row) left by these probes.
- Server, stopped at the halt. Start again (engine 0.24.1; HOME holds the json/fts/vector extensions):
  `HOME=<folder with .lbdb/extension> ladybug-mcp --db-path ~/.local/share/jitk/test-stores/ladybug-test.lbdb --port 52731`
- Calls to 127.0.0.1 need the command sandbox off.
- OmniGraph: no branch `r3-test` created by this agent, no rows written, `r3scratch` rows not counted.

## What the probes showed (`probe1.py` to `probe5.py`; output below is transcribed, not a saved log)
Works:
- `$name` parameters; `UNWIND string_split($data, '\n') AS l` on a JSONL string.
- `json_extract(l,'$.data.x')` for numbers, booleans, number lists (`cast` to INT64, BOOL, FLOAT[n]).
- `fill` shape: `OPTIONAL MATCH ... WHERE ... SET ... WITH count(*) AS n0 OPTIONAL MATCH ...` in one statement;
  a row that matches nothing does not drop the later updates; string and list parameters arrive exact.
Does not work as it stands:
- A string from `json_extract` is stored as its JSON text (quotes and escapes kept). Every cast and string
  function tried kept them; `cast(line,'STRUCT(...)')` refuses JSON.
- A missing field is stored as `''`, not NULL (so `count()` would count it); casting it to a number or vector
  fails.
- A STRING parameter is not implicitly cast to a TIMESTAMP column.
- `string_split` drops empty parts, so splitting on two backslashes loses one (`probe5.py`). `probe5`'s final
  `False` also comes from its own comparison rewriting a literal `\u0001`.
- The MCP says "Nothing was changed" only inside error text, so `answer.unchanged` (exact equality) cannot
  match; until then every Ladybug write error reads as `Unknown`, which is safe but stops the run.

## Exact next step
1. Write the `load` step as `statements` (one each for position, edge, piece lines). Decode each string:
   `''` -> NULL; else strip the outer quotes, replace two backslashes by U+0001, decode `\"` `\n` `\t` `\r`
   `\b` `\f` (and `\u00xx` for `heading`), then U+0001 back to one backslash. Compare every field with what
   was emitted. Not tried yet.
2. If that is not exact or too slow on a few thousand KPs: the writer change instead, giving `load` the lines
   also as a list (`$rows`) for `UNWIND $rows`. A few lines, store-neutral.
3. `fill`: the shape above with `${id}` and `$param`; `settle`: two `statements`; `held`, `count`, `existing`,
   `stored`, `linked`, `places`: `read` with `max_rows`/`max_chars` in `write.arguments` (keep `max_chars`
   well under half of the client's 32 MB reply limit; the answer is sent twice).
4. Then in the writer (about 6 lines, not made): `answer.unchanged.contains`, and `answer.cut` to refuse a
   truncated answer. agent:r3-touch1 withdrew its own changes to `research/omnigraph/writer/lib.rs`.
5. The list already has a `ladybug` entry that drives the old server's `scan_ladybug`; decide its name before
   replacing it.
6. Note: the extractor built from 83d696ce (in the scratch folder `r3cmp/bin`) is current enough for runs that
   need no writer change; `git log 83d696ce..1a34f6cc` shows nothing for writer, storages or extractor.
