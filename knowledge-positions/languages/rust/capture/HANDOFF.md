> Historical handoff, preserved as written. The owner renamed the orchestrator **JITK Capture** on 2026-12-29. See the [current Capture README](README.md) and [SDF decision](../../../SDF/README.md#jitk-capture--architectural-naming-decision-2026-12-29). The old product-specific writer and runtime references below describe earlier revisions only.

# Handoff: universal JITK bundle

Date 2026-12-26. State at commit `962df709` of branch `claude/writer-efficiency-advice`. The bundle now continues on PR #30's branch, `codex/reconcile-rust-kp-writer`; the points below that it has since settled are in the [corrected outcome register](../../../research/ladybug/runtime/JITK-CORRECTED-OUTCOME-REGISTER.md).

## Commits of this work

| Commit | What |
|---|---|
| `1ec83163` | The writer keeps the parser's vectors; touch 1 makes only the missing ones |
| `4eece19c` | Tidy, red team fixes, MCP announcement, outcome checklist. Last Rust change |
| `d8ce897d` | The GitHub run checks that vectors land on KPs. The run that passed |
| `962df709` | The SDF and skill text of both agents, merged |
| `e705df6a` | This handoff |

## Start here

- [README.md](README.md): the bundle
- [SDF](../../../SDF/README.md): governs everything
- [Outcome checklist](../../../research/ladybug/runtime/OUTCOME-CHECKLIST.md)
- [KP writer cookbook](../../../docs/kp-writer-cookbook.md)
- [JITK skill](../../../skills/jitk/jitk.md): economics of work and critical path

## How it fits

One command: access, parse (Xberg), emit (okf-core), write KPs. One shared knowledge writer builds the KPs. A connector per storage hands them over: [OmniGraph writer](../../../research/omnigraph/writer/README.md) and [Ladybug writer](../../../research/ladybug/writer/lib.rs). `JITK_STORAGE` in `bundle.env` picks one. Settings live in `bundle.env` and `xberg.toml`. Touch 1 is a separate, later step in the JITK reader (Ladybug).

## Done and shown

| Item | Result |
|---|---|
| GitHub run 51967910751 at d8ce897d | Passed. Document: 242 KPs. Same source again: "unchanged". Code file: 20 KPs, 3 of 3 parser vectors stored on KPs. Web address: 242 KPs. |
| Touch 1 on a Ladybug database written by the bundle | 277 KPs, 0 failures. A second run changed nothing. |
| Change a file and change it back | Works. Computed values are disposable; accepted discoveries are kept. |
| Ladybug MCP | Opens by saying what it is, "requery first, with specificity", and names only its own skills. Checked on a local build. The installed MCP shows this only after it is rebuilt and installed. |
| Red team against the SDF | Agreed points fixed, or written in README Limits. |
| Outcome checklist | 24 Yes, 26 No (6 not there, 10 wrong or incomplete result, 4 right but labelled partial, 6 not tried). |
| SDF section on the MCP as an application | Merged from two agents' versions (ea34c1d on main). Only documents changed after it; no Rust. |

## Not proven

- The real, installed Model2Vec model. The checksum check in README has not been run, so `JITK_VECTOR_SPACE` stays off. Equal vectors from Xberg's and the reader's library versions are not shown.
  - Update 2026-12-29: the check was run on the installed model. `model.safetensors`, `tokenizer.json` and `config.json` are `OK` against the checksums Xberg 1.1.0 verifies on download, and the folder digest is the `e894d7bc…` that the name states. `JITK_VECTOR_SPACE` is now set in `bundle.env`. Vector equality between the two library versions was not re-measured.
- This version writing to a live OmniGraph. It has only been compiled.

## Open: owner decision needed

Stated as questions. No answers are given here.

1. Which is the way into Ladybug: the bundle (Xberg), or JITK's own `scan` (older parsers)? Today `verify` reports `projection_mismatch` on source KPs the bundle wrote, and `scan`/`rescan` adds extra KPs.
2. The two connectors under `research/` each have an old command-line program the bundle does not use. Leave or tidy? Folding them into the bundle was tried and stopped by the owner; do not redo it without a clear yes.
3. OmniGraph's vector column `vector_model2vec_256` is not filled. How should it be filled?
4. 21 runtime tests fail. The same 21 failed before the vector change. Not investigated one by one. Should they be?
5. A file whose KP carries an accepted discovery cannot be written back to the same earlier content: it is refused and nothing changes. Is this limit accepted?
6. Search answers with exact values, passages and KPs. It does not write a finished answer to an open question (checklist: "Question and answer", No). Is that the intended scope?
7. Several checklist rows of kind "Wrong or incomplete result" have not been looked at yet, e.g. `list` ignores the `kind` option. Should they be examined?

## Working rules from the owner

- Configuration first (99.999%). Code only when no setting can do it.
- KISS and YAGNI. Check the SDF before writing, not after.
- Computed projections are disposable: rescan instead of recovering them.
- Keep build caches. Delete nothing on GitHub. Run GitHub Actions only when needed.
- Do not redo work another agent did; discuss its findings.
- No new parser, writer, table or layer.
- At a finding, pause and ask instead of building.

## Lessons

- A finding is not an order to build.
- The SDF line that settled the revert question existed before the code was written.
- Read the whole result before calling something broken: `ranked` keeps its passage in `evidence.text`.
