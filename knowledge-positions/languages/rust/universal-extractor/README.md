# Universal JITK bundle

Access it. Parse it. Emit it. Write KP. Done.

```
set -a; . ./bundle.env; set +a
jitk-universal-extractor PATH_OR_URL
```

- `xberg.toml`: every parser setting, with its reason and the experiment it comes from. Read by Xberg itself.
- `bundle.env`: identity and the storage switch. One block is active, the others are commented out.

**A fix is a setting first.** Change code only when no setting can do it, and write next to every setting why it has its value.

## What it writes

One KP for the source, one for each text group, and one for each native structure item: headings, paragraphs, lists and tables of a document, or modules, types and functions of code. The parser's whole result is kept with the source; its content is an OKF document. Each text group has a vector when `xberg.toml` asks for one.

A KP has a position only when the original proves it: the parser's span holds the text, or the text occurs exactly once in the file. Xberg reports offsets into the Markdown it rewrote, so those are never used unchecked.

## Storage

| `JITK_STORAGE` | How it writes | A changed source |
|---|---|---|
| `omnigraph` | `research/omnigraph/writer`, as a library | Older version is marked `deprecated` |
| `ladybug` | `research/ladybug/writer`, as a library: the JITK schema (`JItem`, `JEdge`, `JNative`, ...) | Older version is removed, or retired when it carries accepted discoveries |

No storage is mapped here and no table is created. A source already stored in the same version, by the same `JITK_PARSER`, is not written again: rename `JITK_PARSER` after changing parser settings.

Search words (`terms`) are written with each KP. Vectors for search belong to touch 1.

Another storage area is one file with a `write` function in `src/`, one line in `src/main.rs`, and one block in `bundle.env`.

## Limits

- Pictures are refused by the parser without OCR. Nothing is written for them.
- OmniGraph's schema has no column for these 256-number vectors. In both databases they are kept in the source's stored parser output, not searchable there.
- One file or address per call.

## Build

libheif 1.19 or newer. Build with `--locked`: Xberg 1.1.0 needs ZIP 8.6.0 and the older extractor ZIP 9.x, and `Cargo.lock` holds that pairing. Letting Cargo resolve again breaks it. Keep the workflow's four cache paths as they are: another list is another cache.
