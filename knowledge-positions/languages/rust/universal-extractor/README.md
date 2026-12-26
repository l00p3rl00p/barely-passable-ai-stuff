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

Search words (`terms`) are written with each KP.

## Vectors

As in the KP Writer Cookbook, section 7: values the parser supplies are kept at touch 0, touch 1 makes only what is missing, and nothing valid is made twice.

| | Ladybug | OmniGraph |
|---|---|---|
| Touch 0 | One Model2Vec vector on the KP of each text group, when `JITK_VECTOR_SPACE` is set | None: its schema has no column for 256 numbers |
| Touch 1 | Word vectors for all KPs, Model2Vec vectors for the KPs without one | Not tested |

Vectors may be compared only when the same model made them. Check once that Xberg's model is the installed one, then switch on `JITK_VECTOR_SPACE` in `bundle.env`:

```sh
cd ~/jitk/jit-ladybug/models/potion-base-8M/bf8b056651a2c21b8d2565580b8569da283cab23
shasum -a 256 -c <<'EOF'
f65d0f325faadc1e121c319e2faa41170d3fa07d8c89abd48ca5358d9a223de2  model.safetensors
e67e803f624fb4d67dea1c730d06e1067e1b14d830e2c2202569e3ef0f70bb50  tokenizer.json
2a6ac0e9aaa356a68a5688070db78fc3a464fefe85d2f06a1905ce3718687553  config.json
EOF
```

These are the checksums Xberg 1.1.0 itself requires of its copy. Three times `OK` means the same model.

Another storage area is one file with a `write` function in `src/`, one line in `src/main.rs`, and one block in `bundle.env`.

## Limits

- Pictures are refused by the parser without OCR. Nothing is written for them.
- OmniGraph's schema has no column for these 256-number vectors. They are kept in the source's stored parser output, not searchable there.
- One file or address per call.

## Reader check, 2026-12-26

JITK's Rust reader (`research/ladybug/runtime`) on a Ladybug database written by this bundle, 5 sources, 277 KPs. Capabilities as named in `JITK-Python-Rust-Composable-Retrieval-Parity-Spec.md`; this is not its full acceptance test.

| Capability | Result |
|---|---|
| `lexical`, `fuzzy`, `ranked`, `exact` by ID | Finds KPs; `ranked` and `exact` verify them against the original |
| `resolve`, `neighbors` with bfs, dfs, ancestors, descendants, connected components, spanning forest, cycle | Completes |
| `answer`: count | Reports partial, with the matches found; no complete count when a source is not text (Excel, PDF) |
| `structural`, `token_overlap` | No hits for the queries tried; not investigated |
| `vector`, `ngram_vector`, `hybrid` | Find KPs after touch 1, see below |
| `semantic_vector` | Finds supplied vectors right after touch 0, and touch 1 keeps them. Tested with a small stand-in model: the installed Model2Vec files were not on the test machine. It needs the two settings below |
| `resonance` | Empty until there is recorded use |
| `semble` | Not in the Rust reader |

Touch 1 (`enrich_deterministic_ladybug`, run after writing) makes the vectors for these KPs. It checks them against the count the writer recorded for the source, and records the hashes the writer leaves to it. Result here: 277 of 277 without a failure (257 changed, 20 with nothing to add); a second run changes nothing.

Settings for `semantic_vector`, given to the JITK reader. They reuse the Model2Vec copy JITK already installs; nothing is downloaded:

```sh
# Folder of the installed model (potion-base-8M, 256 numbers per vector).
JITK_LADYBUG_MODEL_PATH="$HOME/jitk/jit-ladybug/models/potion-base-8M/bf8b056651a2c21b8d2565580b8569da283cab23"
# Its checksum, from research/ladybug/model_artifact.py. Another model or version is refused, because its vectors would not compare.
JITK_LADYBUG_MODEL_DIGEST=e894d7bca4ea79148bc7294370eae5b1fee1e0deff4dad689c3e9729b41802b4
```

## Build

libheif 1.19 or newer. Build with `--locked`: Xberg 1.1.0 needs ZIP 8.6.0 and the older extractor ZIP 9.x, and `Cargo.lock` holds that pairing. Letting Cargo resolve again breaks it. Keep the workflow's four cache paths as they are: another list is another cache.
