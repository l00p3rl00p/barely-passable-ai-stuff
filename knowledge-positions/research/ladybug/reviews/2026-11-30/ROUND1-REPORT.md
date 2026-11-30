# LadybugDB JITK: final report, 2026-11-30

**Outcome: PARTIAL for the rebuilt candidate. The first implementation FAILED.**
[M] = measured by the review agent. [C] = claimed by the implementation. The coordinator did not re-run these.

## History
- First install: FAILED. It used its own Python readers instead of the universal Rust extractor (a violation of a settled design).
- First install also: 5,122 of 35,737 active records unparsable while health said `ok` (cause not determined); six documents failed `native_observed_edge_incomplete`.
- Old engine `real-ladybug` 0.15.3 corrupts relationship endpoints in a script with no JITK code; official `ladybug` 0.22.3 was clean (`engine-repro-scripts/repro_rel_integrity.py`).
- The owner rebuilt it: branch `ladybug-sdf-1.2.0-conformance`, head `3db7648`.

## Rebuilt candidate (3db7648), fresh scans [M]
| Corpus | Source bytes | Files | Positions / edges | Scan | Peak mem | DB bytes | Ratio | Checker |
|---|---|---|---|---|---|---|---|---|
| SDF (origin/main) | 122,580 | 12 | 18,169 / 18,177 | 12.54 s | 392 MB | 19,779,584 | 161x | 0 issues |
| Six previously failed files | 78,535 | 6 | 4,189 / 4,194 | 2.75 s | 206 MB | 8,388,608 | 107x | 0 issues |
| 156 docs [C], not rerun | 1,221,341 | 156 | 38,246 / - | 11.38 s | - | 53,194,752 | 43.6x | 0 |

- Rescan reports files unchanged; lexical search works; their tests pass 10/10 including real MCP stdio.
- Engine pin is `ladybug` 0.23.1; the corruption repro is clean on it. No 0.15.3 control run with the same parameters. No engine change needed.

## Defects to fix first
1. **MCP config:** without `JITK_LADYBUG_EXTRACTOR` (or the binary on PATH) the two MCP tests return `partial`. An installed MCP must set it.
2. **build.sh:** refuses its pinned upstream `619967b`: expected `extract.rs` blob `14ad5ae` matches only with an added trailing newline (real blob `7925639`).
3. **Possible secret:** gitleaks reported "leaks found: 1" on the exported branch tree. NOT inspected. The owner should check before further pushes.
4. **Nondeterminism:** Tree-sitter `native_id` (process-local pointer) is written, so raw digests differ between identical scans.

## Where the bytes go (SDF db) [M]
JItem 10.09 MB (primary-key index 4.62, id 1.31, authorHash and logicalHash 1.16 each, lexical 0.62, spanHash 0.41); JEdge 4.63 MB (edgeKey hex stored in both directions); JNative+chunks 1.33 MB; free pages 3.48 MB (17.6%) right after a fresh scan.

## Fixes (patches against 3db7648, in this folder)
| Rank | Patch / action | Result [M] | Status |
|---|---|---|---|
| 1 | `fix3-jedge-forward-only-storage.on-top-of-fix2.patch` | with fix2: 19.78 -> 13.03 MB (-34.1%) | Tested; `neighbors()` speed unmeasured; layout change, needs owner review |
| 2 | `fix2-blob-sha256-digests.patch` (hashes as 32-byte BLOB) | SDF -20.3%; six files -11.5% | Tested; needs fresh db (layout `typed-v3`); needs owner review |
| 3 | Native EXPORT/IMPORT or rebuild to drop free pages | 19.78 -> 15.07 MB (export), 16.43 MB (rebuild) | Proposal, no code |
| - | `fix1-scan-batch-no-redundant-active-rewrite.patch` | size unchanged | Not recommended on size |

Logical preservation: records and edges digests identical across base, fix2, fix3 (`logical_digest.py`). Other tools: `storage_by_column.py`, `layout_variants.py`.

## Proposals needing authorization (not built)
- Recompute authorHash/machineHash/logicalHash on read (about 1.1 MB more); weakens stored-hash corruption detection.
- Do not persist native `contains` edges (rebuildable from JNative); conflicts with the rule that JEdge owns the checkable projection.

## Unknown
156-doc claims; the installed MCP; touch-1 vector storage; cause of the free pages; physical shrink after reset (they report none).

## Next steps for an agent
Rerun fix2+3 on the 156-doc corpus and a touch-1 database; time `neighbors()`; fix items 1 and 2 above; find what write creates the free pages.
