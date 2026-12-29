# JITK Release 3: handover

Written 2026-12-29, 07:05 UTC, by the coordinator, so anyone can continue without asking.
Add newer entries at the top of "Log"; leave older ones.

**Outcome wanted:** JITK reads and writes through each storage's own MCP, separate from the code,
with the least custom code, shown working on Ladybug and OmniGraph with live searches on the Mac.

**State: PARTIAL.** Writing and reading back work on the Mac. No Release 3 search is confirmed there yet.

## Start here

1. OmniGraph, graph `dev`, branch `main`: epic `epic-r3-any-storage`, tasks `iss-r3-01` to `iss-r3-11`.
   The board is newer than this file. The rules are in comments `cmt-r3-outcome-02` (the owner's words)
   and `cmt-r3-path-04` (order of work). Earlier background: issue `iss-handover-2026-12-29`.
2. Git, branch `release-3-any-storage`. Unfinished work: branches `wip-r3-ci`, `wip-r3-mvp`,
   `wip-r3-methods`. The workers were asked at 07:03 UTC to push there after every step;
   a branch that is missing means nothing was pushed to it yet.
3. Take the first open item in "Next".

## Done, and how it was checked

| What | Evidence |
|---|---|
| Agents may merge into OmniGraph `knowledge` main | Applied live; plan showed 1 change; `access` confirms it. Agents still cannot write to or delete from main directly |
| Vector setting named in `bundle.env` (93504a34) | CI run 52468084110: proof 11 passes and reads the vector back. Not shown on the Mac |
| Write and read back on the Mac, commit 0b30167c | Throwaway databases: Ladybug 236 KPs, 215 vectors, 234 edges; OmniGraph 236 KPs, 16 vectors. Original bytes came back |
| Linux CI jobs, separate and cached | `proofs` and `ladybug-mcp` pass in run 52468626300. The `tests` job fails; see below |
| `ladybug-mcp` branch | Its folder equals Release 3; nothing to merge |

## Not done, or not shown

- **Word search and vector index in Ladybug on the Mac.** The extensions could not load. Fix 1ec4e334
  exports the engine's symbols; the Mac job of run 52468626300 tests it (still running at 07:03 UTC).
  Plain cosine, literal word match and graph queries already work without them.
- **`status` with an operation id.** Restored in 3cb8064b; run 52468702678 was queued, so not shown yet.
- **Other failing server tests**, sorted in `iss-r3-04`: links (2) and findings-follow-a-changed-block are
  real faults of the old writer and belong to `iss-r3-06`; refusals has an old fixture; the
  spec_revision pin is out of date and was deliberately left alone.
- **`jitk-ladybug` itself:** 10 of its 39 tools, search among them, answer "not yet implemented", because
  the custom retrieval was deleted. Searches go through the storage's own MCP.
- **Links between documents:** `scan` and `rescan` record none; only `reset_knowledge` does.
- **A question as text to a vector:** the encoder exists in the extractor but no tool offers it.
  Start from a stored vector meanwhile.
- **The live `knowledge` graph** cannot take a Release 3 write: its schema lacks 4 properties.
  `kp-working` has 82,534 items and no vectors, and is not merged.

## Next

1. `iss-r3-10-mvp`: each method by itself on both storages: word, graph (one that fits and 3 others),
   vector, structure. Questions and expected KPs: `cmt-r3-10-02`, `-03`. Mostly KPs with the expected one
   in the first five means done, go on. Otherwise requery once, note it, go on.
2. `iss-r3-08-retrieval`: the two combinatrixes, as an order of the calls that worked. Search: vectors,
   then the others in parallel, then word search last. Resonance: in parallel. Duplicate KPs become one.
3. `iss-r3-06-one-writer`: continue branch `vectors-steps` at 73522408; first the 3 `values_json`
   differences. Leave out its `ci-tmp`, `wire.yml` and workflow deletions when landing.
4. `iss-r3-07-universal-schema`, then `iss-r3-09-acceptance` on the Mac: the relevant conformance items,
   run the wire and Guardian, by someone other than the builder, showing what was checked.

## Rules that are easy to miss

- Before fixing: is it a setting, and does RC2 (the installed `jitk-knowledge` MCP) already do it?
  New code needs the owner's yes, asked with a one-line reason.
- Workers message each other directly; nobody waits for a coordinator.
- Leave alone: RC2, its database, and the checkout with someone else's uncommitted work.
  Do not install Release 3 on the Mac, and do not compile there; CI builds.
- Avoid ranked search on RC2: it takes about 2 minutes and holds a lock.
- Test on throwaway databases. No tokens in Git or on the board. No pull requests.

## Waiting for the owner (none of it stops the work above)

- The live schema upgrade: yes or no (`cmt-handover-08`).
- Does "dirty" KPs mean everything the custom Rust code wrote?
- May `~/.lbdb/extension/0.24.0` be deleted? A worker created it by mistake.

## Live OmniGraph settings

`live-omnigraph-config/` is the source of what runs now, rebuilt from the deployed files, with the merge
rule. Apply from here, always `cluster plan` first. Do not apply from `~/.omnigraph/cluster`: its schema
is old. `research/omnigraph/graph.policy.yaml` is a different policy from the live one. The API key in
`cluster.yaml` is a variable name, not a value.

## Log

- 2026-12-29 07:05 UTC: first version.
