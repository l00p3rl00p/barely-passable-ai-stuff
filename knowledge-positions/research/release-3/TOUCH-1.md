> This is the paused WIP branch report. On RC3 the owner renamed the orchestrator to `jitk-capture`; the old path below is the exact location in the paused branch and must be ported to `languages/rust/capture/` when work resumes.

# Touch 1: what the SDF asks, who does it, and what the older rows lack

Written 2026-12-29 by agent:r3-touch1, before the command. "Older rows" are the two live OmniGraph `knowledge`
groups: `repo:quatrus` (75,989 current rows) and `export:jitk-omnigraph-source` (20,526). Counts were read from
live `main`. `lc` = `core/lifecycle.md`, `cr` = `contracts/common-record.md`.

## Touch 1 duties

| Duty | Where | What it asks | Who does it | Older rows lack it? | Here |
|---|---|---|---|---|---|
| Location: source, span, order, path | lc:19, lc:64; cr:107 | Expose native positions; keep identifiers | Emit at touch 0 | No. 96,169 of 96,237 enriched rows have byte spans | Nothing to do |
| Span digest | lc:64; cr:125, cr:376-377 | Digest of the exact original span, at admission or enrichment | Emit for new rows (`record.rs`) | Yes, all 96,515 | Fill, from a verified original only |
| Block grouping | lc:98-102 | Matched Start/End pair is a block; inline events fold into the nearest block | Older enrichers; store traverses the edges | `export`: no (19,520 `part_of`). `quatrus`: yes, partly: blocks have edges (11,850), inline and End events only a `block_seq` value | Missing. Built here, after the blanks |
| Observed links, navigation across sources | lc:65, lc:72-82; cr:124 | Resolve obvious links between sources; unresolved stays unresolved | Ladybug: `research/ladybug/runtime/src/admit.rs` (`link_plan`), its own query language. None shared | Yes. `quatrus` 613 link events, 0 edges; `export` 301, 24 edges | Missing. Built here, after grouping |
| Overview of a whole source | lc:78 | The older rows lack the whole-source position that the shared emit writes for every source (`writer.rs`, kind `source`) | Missing | No | Built with links: from the emit's own record, only where the original is byte-identical, one per source, at touch 0. Counted separately, since the row total rises by exactly that number |
| Search terms | lc:66; cr:308 | Deterministic lexical access | Emit (`record.rs`, `terms`) | Yes: 75,989 and 14,334 | Fill, same function |
| Fuzzy access | lc:66; cr:309 | Fuzzy descriptors where useful | Store: native fuzzy search over text columns | No values needed | Setting |
| Vector | lc:19, lc:66; cr:318-328 | Compute or reuse a declared vector where supported and useful | Emit (`Source::add_vectors`) | Yes, all 96,515 | Fill, same function |
| Profile and input digest | lc:36, lc:66; cr:109, cr:125 | Declare the space and the digest of what was embedded | Emit records space and field only | Yes | Fill: entry in the record's `proximity` |
| Lexical-hash or n-gram vector | proximity.md; cr:318 | Optional further profiles | - | - | Optional profile, not built in this release |
| Heading, title, description | cr:110; schema | Only when the source supplies one | Emit, from the parser's name | These parser events supply no name | Not applicable |
| Evolution digests and baselines | lc:39, lc:67; cr:126 | Only for kits claiming the evolution profile | - | 75,712 `quatrus` rows have none | Not applicable: Release 3 does not claim the profile (lc:96: native comparison is enough) |
| Change decision | lc:84-96 | Recompute or compare; rewrite only what differs | `touch1` | - | By value and by rule, never by touch number (owner, 2026-12-29): blank, written by an old rule, or no recorded rule means compute again. The same value is kept and the current rule recorded. Only values Touch 1 derives are replaced; a derived edge of an old rule is replaced, not doubled, and only if it differs. A changed original is not used (its digest) |
| Ownership and rule/version | lc:36, lc:68 | Record the rule and version; rewrite nothing supplied | Older enrichers for their own part | Yes for this delta | Fill: `lifecycle.deterministic_assessment` in the record |
| No-op on identical input | lc:40, lc:68 | A second run changes nothing | `touch1` | - | A record that would not change is not reported: a second run writes 0 |
| Touch accounting | lc:19, lc:23, lc:68, lc:81, lc:96 | 0 to 1 once, only on a useful change; 1 and above unchanged; replacing a derived value spends no touch | `touch1` | 278 rows are at touch 0 | Built in. A touched record is not thereby done |
| Accepted discoveries | lc:36, lc:68 | Keep them | - | None exist (no row above touch 1) | Nothing is overwritten |
| Resonance | lc:40 | Excluded from enrichment | - | - | Not applicable |

## Maintenance duties seen on the way (not built)

| Duty | Where | What was seen |
|---|---|---|
| Source currency and superseding | lc:104-132; common.md rule 6 | 29 originals changed and 16 absent (`quatrus`); their rows are still `stable` |
| Refresh of an outdated vector or term | lc:96, lc:110 | None outdated yet. Refresh spends no touch and is not first-time Touch 1 |
| Index, compact, clean up | lc:104 | OmniGraph 0.18.1 has these as operator commands, not in its MCP |
| Retire what is gone | lc:160 | Exists: `retire` in the storage list |

## Where it stopped (2026-12-29, halted by the owner)

**Done:** this table; the two owner rules in `HANDOVER.md`. **No live knowledge row written. No OmniGraph branch or test row created.**

**Half done, UNPROVEN, on `wip-r3-touch1`** (never run):

- `languages/rust/knowledge-writer/touch1.rs`: Touch 1 as records in, changed values out, no store. Passes `cargo check --no-default-features`; no clippy result.
- `languages/rust/universal-extractor/src/main.rs`: command `touch1 RECORDS [SOURCE...]`. Does not compile: line 68 formats a `sha2` 0.11 digest with `{:x}`.
- `.github/workflows/touch1.yml`: Linux clippy and Mac build.
- `research/release-3/touch1-scratch/`: read-only live helpers and `slice.py` (real rows from two sources; the rows themselves are not committed, the repository is public).

**Next, in order:**

1. Fix line 68 (`.iter().map(|b| format!("{b:02x}")).collect::<String>()`), push, take the Mac binary from the `touch1` workflow.
2. Run it on records from `slice.py` with their originals; apply the changes to the file; run again (must report 0); then one blanked row, one old-rule row, one current row (only the first two written).
3. Part 2 (changes into a store) is on hold until `agent:r3-writerlib` reports on an existing library. Then block grouping, then links with the missing whole-source positions.

**Facts for the next worker (read from live, 2026-12-29):** `repo:quatrus` 75,989 rows and `export:jitk-omnigraph-source` 20,526, no vectors; 278 at touch 0. A read answer holds 96 KiB, a request 64 KiB. Originals: 464 of 509 byte-identical.
