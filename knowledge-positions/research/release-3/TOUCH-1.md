# Touch 1: what the SDF asks, who does it, and what the older rows lack

Written 2026-12-29 by agent:r3-touch1, before the command. "Older rows" are the two live OmniGraph `knowledge`
groups: `repo:quatrus` (75,989 current rows) and `export:jitk-omnigraph-source` (20,526). Counts were read from
live `main`. `lc` = `core/lifecycle.md`, `cr` = `contracts/common-record.md`.

## Touch 1 duties

| Duty | Where | What it asks | Who does it | Older rows lack it? | Here |
|---|---|---|---|---|---|
| Location: source, span, order, path | lc:19, lc:64; cr:107 | Expose native positions; keep identifiers | Emit at touch 0 | No. 96,169 of 96,237 enriched rows have byte spans | Nothing to do |
| Span digest | lc:64; cr:125, cr:376-377 | Digest of the exact original span, at admission or enrichment | Emit for new rows (`record.rs`) | Yes, all 96,515 | Fill, from a verified original only |
| Block grouping | lc:98-102 | Matched Start/End pair is a block; inline events fold into the nearest block | Older enrichers; store traverses the edges | `export`: no (19,520 `part_of`). `quatrus`: yes, partly: blocks have edges (11,850), inline and End events only a `block_seq` value | Missing. Not built: needs code that derives and loads edges; the brief covers terms and vectors |
| Observed links, navigation across sources | lc:65, lc:72-82; cr:124 | Resolve obvious links between sources; unresolved stays unresolved | Ladybug: `research/ladybug/runtime/src/admit.rs` (`link_plan`), its own query language. None shared | Yes. `quatrus` 613 link events, 0 edges; `export` 301, 24 edges | Missing. Not built: needs new shared link resolution |
| Overview of a whole source | lc:78 | Reuse a native source node, parent key or query | Store: query by `source_id` | No | Setting (a query) |
| Search terms | lc:66; cr:308 | Deterministic lexical access | Emit (`record.rs`, `terms`) | Yes: 75,989 and 14,334 | Fill, same function |
| Fuzzy access | lc:66; cr:309 | Fuzzy descriptors where useful | Store: native fuzzy search over text columns | No values needed | Setting |
| Vector | lc:19, lc:66; cr:318-328 | Compute or reuse a declared vector where supported and useful | Emit (`Source::add_vectors`) | Yes, all 96,515 | Fill, same function |
| Profile and input digest | lc:36, lc:66; cr:109, cr:125 | Declare the space and the digest of what was embedded | Emit records space and field only | Yes | Fill: entry in the record's `proximity` |
| Lexical-hash or n-gram vector | proximity.md; cr:318 | Optional further profiles | - | - | Not applicable: optional, the store's word search covers it |
| Heading, title, description | cr:110; schema | Only when the source supplies one | Emit, from the parser's name | These parser events supply no name | Not applicable |
| Evolution digests and baselines | lc:39, lc:67; cr:126 | Only for kits claiming the evolution profile | - | 75,712 `quatrus` rows have none | Not applicable: Release 3 does not claim the profile (lc:96: native comparison is enough) |
| Change decision | lc:84-96 | Recompute or compare; rewrite only what differs | New command | - | Only blanks are computed; a changed original is refused by its digest |
| Ownership and rule/version | lc:36, lc:68 | Record the rule and version; rewrite nothing supplied | Older enrichers for their own part | Yes for this delta | Fill: `lifecycle.deterministic_assessment` in the record |
| No-op on identical input | lc:40, lc:68 | A second run changes nothing | New command | - | Built in |
| Touch accounting | lc:19, lc:23, lc:68 | 0 to 1 once, only on a useful change; 1 and above unchanged | New command | 278 rows are at touch 0 | Built in |
| Accepted discoveries | lc:36, lc:68 | Keep them | - | None exist (no row above touch 1) | Nothing is overwritten |
| Resonance | lc:40 | Excluded from enrichment | - | - | Not applicable |

## Maintenance duties seen on the way (not built)

| Duty | Where | What was seen |
|---|---|---|
| Source currency and superseding | lc:104-132; common.md rule 6 | 29 originals changed and 16 absent (`quatrus`); their rows are still `stable` |
| Refresh of an outdated vector or term | lc:96, lc:110 | None outdated yet. Refresh spends no touch and is not first-time Touch 1 |
| Index, compact, clean up | lc:104 | OmniGraph 0.18.1 has these as operator commands, not in its MCP |
| Retire what is gone | lc:160 | Exists: `retire` in the storage list |
