# KP search investigation and lessons — 2026-12-27

## Scope and control
PR #30, observed head `a7f5be1d66a61904e5a43894534c08646019a74e`. Documentation only; no runtime changes. Preserve existing in-memory KP computation, persistence and readback behavior as the control for a later side-branch experiment. Do not redesign ingestion or search in this commit.

## Owner decisions
- Distinguish ingestion (acquisition, computation and storage of KPs), reference (source identity, provenance and access), and authoritative truth. A reference does not substitute for an answer.
- Retrieval must deliver usable knowledge, not merely the location where the answer was originally stored.
- Preserve established KP architecture and completed work. Reuse native database capabilities and established search libraries; integration is not a reason to invent a new fuzzy algorithm.
- Raw binary is not searchable text. A parser correction is not evidence that the owner removed a label or removed knowledge.
- Search must obtain the relevant searchable content; candidate selection must not silently exclude relevant knowledge. Exact, lexical, fuzzy, structural, graph and vector capabilities are complementary, not a prescribed pipeline.

## Findings from prior discussion (reported, not independently reproduced here)
- Nov 10: RapidFuzz was reportedly selected for fuzzy matching. Actual dependency and call path need source evidence before asserting implementation.
- Nov 30: reportedly 233 files, 117,150 KPs; eight retrieval tests passed; ranked excerpts approximately 0.5–0.9 s. These are historical reports, not measurements at the current head.
- Dec 1: fuzzy code reportedly identical to Nov 30 while reference-mode extracted-text availability differed. This does not establish that a label was removed, who removed it, or that stored text is an architectural requirement.
- Dec 2: reported source-key-order candidate selection before fuzzy scoring could exclude relevant content. Distinguish candidate access from matching itself.
- Dec 10: reported persistence of complete parser output to compensate. Whether this was necessary is not established.
- Current discussion: KP computation in memory, storage and readback were described by the owner as verified. Exact receipts, fixture, commit and timings from the closed experiment chat were not recovered in this session; do not invent them or claim current-head verification.

## Existing repository evidence
PR #30 description and `runtime/evidence/kp-writer-reconciliation/ENGINEERING-REPORT.md` are the existing evidence trail. PR description reports 12,383 positions compared with zero mismatches at an earlier stage; 330 conformance checks with zero failures; later 76 tests passed and 10 ignored. These are author-reported results, not a new run. Earlier 26-minute restore is superseded by the source-inventory-only SDF decision and is not a relevant ingestion performance control. PR remains NO-GO according to its description; this note does not change release disposition.

## Lessons
A failed search does not prove missing knowledge, a missing label, or a need to duplicate original content. Separate acquisition, representation, candidate access, matching and answer delivery. Use the existing algorithm/library and inspect its inputs and outputs before changing architecture. Keep ingestion and reference distinct. Preserve source authority while making admitted knowledge usable. Do not chase historical implementation variations without a decision-relevant purpose. KISS, YAGNI, speed first.

## Baseline evidence gaps
Before claiming a measured control, attach the original experiment receipts: exact commit, fixture/source identity, KP count, in-memory computation time, persistence time, readback time, query/results and search timings; distinguish startup/build overhead. Missing measurements are unmeasured, not zero. No new runtime test or benchmark was executed for this documentation commit. No side branch created yet; subsequent experimental changes belong on a separate branch from the preserved baseline.
