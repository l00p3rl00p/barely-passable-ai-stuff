# Paper II executable research candidate — 2026-12-03

**STATUS: applied to isolated research code; independent assurance and production
integration pending. Not a Ladybug Release 1 update. No installation needed.**

This package combines the AST Insights chat's exact temporal module (verified
SHA-256 48627bd0bc2d3998919c3fbbff270815fcde86dd18795773fc078a08775b4cd0)
and JITK Purpose chat's four retrieval interventions. It uses plain Python 3
with no model or storage dependency. All computation occurs at read/use time,
not emission or Touch 1. The inputs are selected original evidence positions
and typed temporal observations. They are not a new KP schema.

## Run
From this directory in a full Git clone (fetch the pinned historical refs if
needed):
```sh
python -m unittest discover -s . -p 'test_*.py' -v
python prepare_snapshots.py
python temporal.py
```
The 7 original Git snapshot files are not duplicated in the repository; the
preparation script refuses nonmatching blobs. The 4 actual compare receipts
are included. The temporal module verifies content and receipts, not the
semantic accuracy of manual extraction or the provider's authenticity.

For the full HF replay, obtain every original report position in
`hf_manifest.json` from its original source URL, with its exact rendered
line text and SHA-256. The original corpus is deliberately not republished.
Build JSON with `corpus` entries `{id,url,published,text}` in manifest order
and the manifest's `queries`; run `python run_replay.py /path/to/hf_fixture.json`.
The renderer-specific line locator is provisional, not a native canonical KP
or HTML line; different extraction must fail the digest check, not silently
substitute another passage. Cold independent re-extraction is still pending.
`replay_results.json` contains the actual rankings and measured output, not
a replacement for the original corpus.

## Evidence and results
- 7 pinned Git originals, all blob hashes verified, 19 temporal controls passed.
- 9 retrieval controls passed, including duplicate membership preservation,
  cutoff isolation and deterministic repeatability. All 16 configurations
  matched original experiment rankings and scores.
- 123 selected passages, 3 queries, same investigator labels. Baseline .4357,
  A .4037, B .4271, C .4925, D .4357, ABCD .4707 mean nDCG@10. C alone did
  better than all four. D did not change rankings in this corpus because
  all 123 texts were unique. Its grouping control uses explicit synthetic
  duplicates, preserving all member identities.
- The native Paper I source was retrieved from its actual domain; see
  paper1_evidence.json. Its common identity and duplicate evidence principles
  are applied, not claimed novel. HF rendered positions remain provisional.
- The public board record is ascertainable on Aug 26, not July 16.
  Matched source-identity join: the 4 witness positions are not in the top
  ten of any of baseline, C, ABCD for the initial query. Graph and ranking
  provide complementary evidence; neither result is proof of causal events.
- 55,654-byte local input, ~12.5 MiB Linux peak RSS; timings from the scratch
  process are not native JITK latency, storage growth or production acceptance.

## Open acceptance work
Independent cold-consumer replay and relevance assessment; structured
node/edge/attribute differencing (current module measures original line
multisets); matched table/graph benchmark on a nontrivial verified DAG,
with main-path meaningful only when such a lineage is evidenced; actual
native method/operational lifecycle validation. Gate remains open. No
changes to main, SDF, model, runtime, parser, MCP or source admissions.
