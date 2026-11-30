# Is the same sentence stored more than once, and does the SDF allow that?

## Answer

**Yes, it is stored twice, and no, the second copy is not in line with the SDF.** This holds for the sentence as a Markdown file (`.md`) and as a plain text file (`.txt`).

- Copy 1 is what the parser produced. The SDF requires it.
- Copy 2 is a search field (`lexical`) written by the "KP writer", the step that adds Knowledge Positions (KP) labels. This breaks gate OR-02.

**Can KP be attached without a second copy? Yes, in the demo below, with real limits.** A new query still finds "quick brown". The product's current search does **not** find it, so this is not a drop-in change.

Outcome of this task: **DONE** (question answered, example built and run). The product itself is unchanged and the violation is still there.

Tested: implementation `c6d0eaa` (exported to scratch), SDF `origin/main` `d976840`, `ladybug 0.23.1`, the existing universal extractor, scratch databases and scratch HOME. Extractor binary SHA-256 `b810bdc3e48c…`, built earlier by the round-2 run from upstream `619967b` (the `build.sh` pin for `extract.rs` is `7925639…`); not rebuilt here. After checkpoint, each database folder held only the database and its lock file, besides the source file.

## 1. Where the sentence is stored

Input: exactly `The quick brown fox jumped over the lazy dog` (44 bytes), saved as `fox.md`, then scanned by the real kit.

Measured **after the scan only**. No enrichment was run here. The earlier round-2 report says accepted enrichment also stores an evidence quote ("brown fox") in `JItem.record`; that was not re-checked.

The parser produced three items: "paragraph starts", "text: *the sentence*", "paragraph ends".

| Place | Record | Sentence inside? |
|---|---|---|
| `JNative.payload` | the one stored parser output (457 characters), at the "Text" item | **Yes (copy 1)** |
| `JItem.lexical` | the record for the whole file (`source`) | **Yes (copy 2)** |
| `JItem.name` | the "Text" item | No. Empty; a flag says "read it from the file record's text" |
| `JItem.lexical` | the three parser-item records | No. Empty; they hold start and end positions only |
| `JNativeChunk` (pieces of large outputs) | none (0 rows) | No |
| `JEdge`, `JReceipt`, `JConfig`, `JRetainedFinding`, `JUse` | all rows | No |
| Indexes | primary-key indexes on ID columns only | No text index exists |

- **Physical check:** after a checkpoint, the raw database file contains the sentence's bytes **2 times**. The original `fox.md` on disk is separate and is not part of this count.
- When you read a record, the kit shows the sentence on all four records. Three of those are looked up at read time, not stored.
- The scan saw all string columns. Fingerprints (hashes) are not copies. No vectors exist before enrichment; a vector is numbers derived from text, not the text.

### The same sentence in other file types

| File | Stored copies of the sentence | Note |
|---|---:|---|
| `fox.md` | 2 | parser text + `lexical` |
| `fox.txt` | 2 | same problem, so it is not only Markdown |
| `fox.py` (sentence in a comment) | 1 | the parser gives positions, not text; `lexical` is the only copy in the database |
| `latin1.py` (one non-UTF-8 byte, sentence in a string) | **6 values contain it** (5 byte matches in the file) | every code piece stores its own overlapping text |

The rule question is about the 6 stored values. Why the file shows 5 byte matches was not investigated (engine storage).

## 2. What the SDF says, copy by copy

The rules, word for word.

`conformance/scanner-emitter-checklist.md` section 5:

> **Architecture violation — acceptance NO-GO:** the KP Writer or Enricher creates another persisted knowledge representation of an already emitted native unit (e.g. raw record plus KP copy, per-span copied text, a parallel vector/graph/text store, or a second enriched node with the same knowledge identity).

> Native engine indexes/internal pages, versioned authoritative sources, durable accepted-discovery journals, and genuine new independently identified knowledge are not duplicate knowledge records.

> If a target needs a physical fragment/table to represent a native value losslessly, all fragments must belong to that identity; no second logical representation or retained staging copy.

Same file, gate OR-02:

> Same identity set; no additional node/row/document representing an existing unit; no repeated native payload/lexical text; nullable properties/derived values mapped in place or native views.

`contracts/common-record.md`:

> The active knowledge record stores the identity, source/version locator, existing positional values and native relationships—not a duplicate of the source body or an exhaustive set of inferred connections.

> If a value needed by a particular method is unavailable, that method reports the missing value rather than blocking admission, constructing an alternate representation or launching a conversion chain.

| Copy | Verdict | Why |
|---|---|---|
| Parser output in `JNative.payload` | **Allowed, and required** | Section 5: "The emitter stores complete supplied native information, including unknown fields." |
| `lexical` for `.md` and `.txt` | **Violation** | It is "repeated native payload/lexical text". It is an ordinary stored column, not an engine index or internal page. |
| Per-piece text in the non-UTF-8 code file | **Violation** | It is the named example "per-span copied text". |
| `lexical` for code files such as `.py` | **SDF unclear** | One side: the record is "not a duplicate of the source body". Other side, same file: "Any separately retained source copy is optional for normal JITK access and has its own retention policy." This field holds the whole file inside the active record. |
| The original file on disk | Allowed | "versioned authoritative sources" |
| ID indexes | Allowed | "Native engine indexes"; they hold no text |

**Owner decision needed:** is the `.py` file's `lexical` a "separately retained source copy" (allowed, needing its own retention policy), or a KP copy inside the active record (violation)? If a violation, search must read the original file or report "not available".

## 3. Worked example: KP attached to the native record, no second copy (PROPOSAL)

This ran on a separate scratch database. No product code or SDF was changed.

**The idea in plain words.** The parser output is filed once and never touched. Each item already has an empty index card with a permanent ID. We write positions and links on the cards. We never write the sentence on a card. To search, we open the filed parser output and read it there (OR-02's "native views").

**Be aware:** the sentence lives in one database row (the parser output, `JNative`) and the cards are other rows (`JItem`) that point to it. The cards and IDs are the ones the existing storing step already creates. KP is not written onto the text's own row. If you require the very same row, that is a larger layout change and was **not** built.

### Steps run

1. The real extractor and the kit's own storing step (`Kit.store_observation`). The step that writes `lexical` (`admit_pending`) was never called.
2. For each card, this Cypher (the database's query language):

```cypher
MATCH (n:JItem {id:$id})
SET n.active=true, n.touch=0, n.startByte=$a, n.endByte=$b, n.locationUnit='utf8-byte', n.spanHash=$h
```

3. For each of the three items, a "file contains item" link:

```cypher
MATCH (p:JItem {id:$p}),(c:JItem {id:$c})
CREATE (p)-[:JEdge {edgeKey:$key, predicate:'contains', origin:'native-parser', qualification:'observed',
                    ordinal:$i, childKey:$ck, sourceVersion:$v}]->(c)
```

### Rows before

| item | ID (shortened) | active | touch | start | end | fingerprint | name | lexical |
|---|---|---|---|---|---|---|---|---|
| file | ukc:v1:983600f2521a | no | — | — | — | — | — | — |
| paragraph starts | ukc:v1:2097ee2eebbb | no | — | — | — | — | — | — |
| text | ukc:v1:abeb8f3157ec | no | — | — | — | — | — | — |
| paragraph ends | ukc:v1:5e3c2300d0cd | no | — | — | — | — | — | — |

Links: none.

### Rows after

| item | ID (same) | active | touch | start | end | fingerprint | name | lexical |
|---|---|---|---|---|---|---|---|---|
| file | ukc:v1:983600f2521a | yes | 0 | 0 | 44 | 7d38b5cd25a2 | — | — |
| paragraph starts | ukc:v1:2097ee2eebbb | yes | 0 | 0 | 44 | 7d38b5cd25a2 | — | — |
| text | ukc:v1:abeb8f3157ec | yes | 0 | 0 | 44 | 7d38b5cd25a2 | — | — |
| paragraph ends | ukc:v1:5e3c2300d0cd | yes | 0 | 0 | 44 | 7d38b5cd25a2 | — | — |

Links: file → paragraph starts (1), file → text (2), file → paragraph ends (3).

| Check | Before | After |
|---|---|---|
| Parser output fingerprint (SHA-256) | `3a85c85e1589…` | `3a85c85e1589…` (unchanged) |
| Sentence in parser output | 1 | 1 |
| Sentence bytes in the database file | | **1** (current product: 2) |
| Number of cards | 4 | 4 (none added) |

### Search

```cypher
MATCH (n:JItem),(o:JNative)
WHERE o.id=n.nativeId AND n.active=true AND n.kind='markdown_event'
WITH n, CAST(json_extract(json_extract(json_extract(o.payload,'payload'),
          CAST(split_part(n.unitKey,'/',1) AS INT64)),'payload') AS STRING) AS native
WHERE native STARTS WITH $textEvent AND lower(native) CONTAINS lower($qq)
RETURN n.unitKey, substring(n.id,1,19), n.startByte, n.endByte, native
```

`$textEvent` limits the match to "Text" items. `$qq` is the search words, encoded the same way the stored text is.

| Search | Result |
|---|---|
| `quick brown` | **Found:** the text card `ukc:v1:abeb8f3157ec`, bytes 0–44 |
| `QUICK Brown` | found (1) |
| `purple cow` | nothing (correct) |
| `range` | **1 false hit.** `range` is a label in the parser output, not a word in the sentence |

### Where the proposal fails today

| Case | Proposal query | Current product |
|---|---|---|
| Product's own search and read, on the proposal database | **search returns nothing; read shows empty name and text** | not applicable |
| `The quick **brown** fox`, search `quick brown` | not found | not found |
| Phrase wrapped over two lines | not found | not found |
| Sentence in a `.py` comment | **not found** (the database has no text) | found |
| Large Markdown file (171,046 bytes; parser output stored compressed) | **query fails with an error** | found |
| `.txt` file | not handled: the query reads Markdown items only (not tried) | found |

So removing copy 2 safely needs all of these first:

1. The product's search and read paths must read the parser output.
2. It must work for compressed large outputs. They cannot be searched inside the database as stored now.
3. Plain-text outputs need their own reading rule, and the false hit on label names needs fixing.
4. Your decision for code files (section 2).

Speed was not measured. This query unpacks stored output for every item it checks, so on large collections it is likely slow (inferred).

Not run on the proposal database: the kit's verify, rescan, enrichment or reset. Its cards also lack the kit's change-tracking fingerprints.

## 4. Earlier findings, re-checked at c6d0eaa

| Finding | Result |
|---|---|
| **F-A** (sentence copied into `lexical`) | **Confirmed**, and wider than reported: `.txt` too |
| Its suggested fix (read the text from the parser output) | **Partly confirmed.** Works for a small Markdown file; fails in the cases above |
| **F-R1** (per-piece copies in non-UTF-8 files) | **Confirmed** with a small constructed file (`latin1.py`) |

## Confidence

- About 95%: where the sentence is stored, for the four files tested.
- About 90%: the verdicts for `.md`, `.txt` and per-piece text. This is my reading of the SDF; your ruling settles it.
- The code-file verdict is open.
- The example shows that the idea can work. It does **not** show that it is ready to build.

Scripts and raw output (temporary folder, may be cleaned up):
`<scratch>/dup/part1.py`,
`<scratch>/dup/part1.out`,
`<scratch>/dup/part3.py`,
`<scratch>/dup/part3.out`

## Status board

| Item | State |
|---|---|
| Question answered, example built and run | DONE |
| Second copy in `lexical` | Still in the product (violation) |
| Proposal | Shows the idea; not ready to build |
| Commits, pushes, product or SDF changes | None |

**YOUR ACTION:** rule on (a) whether code files may keep one source-text copy, and (b) whether "same record" means KP must sit on the text's own `JNative` row, or may sit on the `JItem` cards that point to it.
