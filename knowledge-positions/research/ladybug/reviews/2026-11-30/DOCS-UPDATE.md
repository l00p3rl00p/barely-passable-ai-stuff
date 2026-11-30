# Ladybug documentation update and JITK reingest (2026-11-30)

## Outcome: DONE (docs updated and reingested). Product acceptance remains NO-GO.

The earlier, stopped run left no diff (worktree clean at c6d0eaa) and no kept database. Both were done from scratch.

## Documents updated (append/insert only; `git diff --numstat` showed 0 removed lines)
Worktree `<repo>/../worktrees/ladybug-docs`, branch `ladybug-sdf-1.2.0-conformance`. **Not committed, not pushed.** All under `knowledge-positions/research/ladybug/`:

| File | Added |
|---|---|
| LESSONS-LEARNED-AND-APPLIED.md | Main "Round 2 lessons": fixes, limits, superseded fix 1, corrected amplification, open failures |
| CONFORMANCE.md | Addendum: OR07 and OR02 |
| IMPLEMENTATION.md | Duplication qualification, MCP error-code correction, buffer setting, limits |
| REAL-CORPUS-TEST.md | Round 2 measurements; old size figure marked superseded |
| jitk-info/IMPLEMENTATION-EVIDENCE.md | Short update |
| README.md | Pointer |
| skills/knowledge-positions-ladybug/SKILL.md | Retrieval limits |

Numbers were taken from the round-2 reports and not re-measured. Checked here: `git diff c0361a2 c6d0eaa` equals `recommended-v2-f-1b-e.patch` apart from index lines, and `jitk_ladybug.py:43` sets the 1024 MB default.

## Kept JITK copy
- Database: `~/Developer/jitk-data/ladybug-review/knowledge.lbdb` (not inside a git repo)
- Beside it: `corpus/` (copied sources; needed for exact resolve), `venv/` (copy of the round-2 venv, ladybug 0.23.1; uses the uv Python 3.12 under `~/.local`), `bin/` (extractor), `home/`, `query.sh`, `scan-1.json`, `rescan-2.json`, `proof-*.json`
- Authority / project: `ladybug-review`
- `query.sh` and the commands below run the code in the worktree above. If that worktree is removed, point them at another checkout at c6d0eaa or later.
- The corpus is a copy: it does not update itself.
- Content: ladybug-docs db6b7c5 `src/content/docs`; `knowledge-positions/{SDF,contracts,core,conformance,research/ladybug}`; round2 `*.md` (without this file). Excluded from research/ladybug: `*.lock *.log *.jsonl *.cypher *.mjs`, caches.

## Query it
```sh
~/Developer/jitk-data/ladybug-review/query.sh "A byte-decoding test is not a binary detector"
~/Developer/jitk-data/ladybug-review/query.sh --resolve <id-from-a-hit>
```
Refresh after source edits (admin; first re-copy the edited files into `corpus/`):
```sh
K=~/Developer/jitk-data/ladybug-review
cd <repo>/../worktrees/ladybug-docs/knowledge-positions/research/ladybug
HOME=$K/home JITK_LADYBUG_EXTRACTOR=$K/bin/jitk-ladybug-native-adapter PYTHONDONTWRITEBYTECODE=1 \
  $K/venv/bin/python jitk_ladybug.py --db $K/knowledge.lbdb --root $K/corpus --authority ladybug-review --admin rescan_ladybug
```

## Executed
| Step | Result |
|---|---|
| First scan (CLI, 266 files) | `complete`, 85 s; status `ok`, 0 issues, 355,561 records, 279,252,992 bytes |
| Discovery (public MCP, consumer mode) | status 76 s; 8 lexical searches, about 13 s each |
| Reingest (`rescan_ladybug`) | `complete`; 7 admitted (exactly the 7 edited files), 259 unchanged; 29 s; file 298,958,848 bytes |
| Proof | Search for the new sentence returned LESSONS-LEARNED-AND-APPLIED.md; resolve of the first hit contains the sentence |

No health check (`status`) was run after the reingest.

## JITK use and misses (limit 10-20, lexical)
| Query | Returned | Miss |
|---|---|---|
| NO-GO | 3 files (CONFORMANCE, SDF lessons, checklist) | 13 corpus files contain it; README, LESSONS, IMPLEMENTATION, REAL-CORPUS-TEST not returned |
| one source-level lexical value | IMPLEMENTATION, FIXES | none seen |
| buffer pool | IMPLEMENTATION, REAL-CORPUS-TEST, docs cli.mdx | returned 3 of the 6 matching files |
| reclamation | REAL-CORPUS-TEST, SKILL, IMPLEMENTATION-EVIDENCE, 2 round2 | none by file count |
| U+FFFD | jitk_ladybug.py, FIXES | none seen |
| extract.rs | build.sh, FIXES | none seen |
| PDFium | CONFORMANCE, IMPLEMENTATION | returned 2 of the 5 matching files |
| amplif | checklist, docs indexes.md, FIXES, IMPLEMENTATION-EVIDENCE | none checked |

- Hits carried only `id` and `source`: no snippet or kind.
- LESSONS-LEARNED-AND-APPLIED.md, the main target, appeared in none of the 8 results. It was found by following links from README and by direct reading.
- Matching-file counts and the reading of known files used `grep`/`sed`, outside JITK.

## Left alone / not done
- No edits to `~/.local/share/jitk-*`, MCP configs, OmniGraph or shared Q databases. No embedding or LLM calls by the kit.
- The main checkout of barely-passable-ai-stuff (on another branch) was not touched.
- Tests not re-run (documentation only). PDF/Office untested.
- Historical sections elsewhere in these files were not individually re-audited.

## Confidence
About 90% that the updates match the reports and are retrievable. To go higher: an independent read of the diff against FIXES.md and REDTEAM.md.

A third `rescan_ladybug` after a one-line README wording fix: see `rescan-3.json`; the proof query was repeated with `query.sh` afterwards.

## Corrections after review (same day)
- Added dated in-place superseded pointers near the top of CONFORMANCE.md and under the MCP paragraph of IMPLEMENTATION.md; added [I] and source labels; buffer unit is MiB. Still 0 removed lines against c6d0eaa.
- **Flagged discrepancy:** the task lists search defects among the open mandatory failures, and the docs now list them there. The round-2 reports record them as not fixed but cite no requirement ID for them. Owner to confirm their gate status.
- Miss-log file counts are case-insensitive grep on the pre-edit corpus copy. Lexical search behaved case-insensitively too (it returned files holding only another casing).
- Proof of version: the first search hit's source version `sha256:cc9814bc...` equalled `shasum -a 256` of the edited LESSONS file at that time. The file changed once more afterwards and was re-ingested.
- This file is copied into `corpus/round2/` in the final reingest (`rescan-4.json`).
