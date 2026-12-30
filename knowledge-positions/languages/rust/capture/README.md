# JITK Capture

Access it. Parse it (Xberg). Emit it (okf-core). Write KPs. Done.

Capture coordinates Access, Parse, Emit and Write. One command takes one file or web address and writes its Knowledge Positions (KPs): one for the source, one for each text group, and one for each heading, paragraph, list and table of a document, or each module, type and function of code. The parser's whole result is kept with the source.

A KP has a position in the original only when the original proves it: the parser's span holds the text, or the text occurs exactly once in the file.

Handoff for the next session: [HANDOFF.md](HANDOFF.md).

## Quick start

Build here, then run here (`capture.env` names `xberg.toml` relative to this folder):

```sh
cargo build --release --locked
set -a; . ./capture.env; set +a
target/release/jitk-capture PATH_OR_URL
```

The output starts with `admitted` or `unchanged`. `vectors=` counts the vectors the parser made, `on_kps=` those that go onto KPs. An `unchanged` run writes nothing, but still shows these counts.

Set the named storage entry in `storages.json` and `JITK_STORAGE` in `capture.env`. The storage MCP must already be running, with the configured schema. The OmniGraph example supplies Write statements; Ladybug's native MCP exists, but its Write entry still needs completion. There is no fallback to the RC2 scanner.

## Settings

| File | What is in it |
|---|---|
| `capture.env` | Who the knowledge belongs to, the parser's name, and the storage switch |
| `xberg.toml` | Every parser setting. Xberg reads it itself; a change needs no rebuild |

**A fix is a setting first.** Change code only when no setting can do it, and say next to each setting why it has its value.

A source already stored in the same version, by the same `JITK_PARSER` with the same settings, is not written again. A changed setting is applied the next time the source is given to Capture; read [Limits](#limits) first.

## Storage switch

`JITK_STORAGE` picks a configuration entry, not an implementation. Access, Parse, Emit, KP construction and Write are shared. The same emitted record is handed to the [knowledge writer](../knowledge-writer/README.md), which invokes the selected storage's MCP with the configured statements. Reference and ingestion follow the same path; only the location of the native parsed information differs.

## Vectors

Writing is touch 0: every KP with words gets a vector (its name and text, the same input as touch 1), the text groups the parser's own. Touch 1 is a separate, later step in the JITK reader (`enrich_deterministic_ladybug`) that fills in only what is missing: fingerprints and vectors. See the [KP Writer Cookbook](../../../docs/kp-writer-cookbook.md), sections 6 and 7.

| | Ladybug | OmniGraph |
|---|---|---|
| Touch 0 | Every KP with words, when the parser settings embed and `JITK_VECTOR_SPACE` is set | The same record as Ladybug: the vector in `vector_model2vec_256`, its space in `x_ukc_record_json`. Without `JITK_VECTOR_SPACE`, a source with vectors is refused |
| Touch 1 | Makes the missing word, n-gram and Model2Vec vectors | Not in this repository |
| Also search words (`terms`) | no | written at touch 0 |

An installed OmniGraph graph needs the `vector_model2vec_256` change from [schema.pg](../../../research/omnigraph/schema.pg) applied first: until then the write is refused and names what is missing. A source stored before this is filled when it is given to Capture again.

**`JITK_VECTOR_SPACE` is on in the Ladybug block**, by owner decision. Vectors from different models must never be compared ([proximity](../../../methods/proximity.md)), so:

1. Check that the model JITK has installed is the one Xberg uses. Three times `OK` means the same files (these are the checksums Xberg 1.1.0 requires):

```sh
cd ~/jitk/jit-ladybug/models/potion-base-8M/bf8b056651a2c21b8d2565580b8569da283cab23
shasum -a 256 -c <<'SUMS'
f65d0f325faadc1e121c319e2faa41170d3fa07d8c89abd48ca5358d9a223de2  model.safetensors
e67e803f624fb4d67dea1c730d06e1067e1b14d830e2c2202569e3ef0f70bb50  tokenizer.json
2a6ac0e9aaa356a68a5688070db78fc3a464fefe85d2f06a1905ce3718687553  config.json
SUMS
```

2. The label is only valid for the embedding preset and encoding settings now in `xberg.toml`; if those or the model files change, turn it off. The libraries differ (Xberg 1.1.0 uses model2vec-rs 0.2.1, the JITK reader 0.6.0), but gave the same vectors for the same three texts on 2026-12-27 (largest difference 3e-8).

The JITK reader needs these two settings to search and make Model2Vec vectors. Nothing is downloaded:

```sh
JITK_LADYBUG_MODEL_PATH="$HOME/jitk/jit-ladybug/models/potion-base-8M/bf8b056651a2c21b8d2565580b8569da283cab23"
# Checksum of that folder (research/ladybug/model_artifact.py). Another model is refused.
JITK_LADYBUG_MODEL_DIGEST=e894d7bca4ea79148bc7294370eae5b1fee1e0deff4dad689c3e9729b41802b4
```

Xberg looks for the same model in a Hugging Face cache folder. The [upgrade script](../../../research/ladybug/runtime/upgrade-q-jitk-workspace.sh) makes one with links to JITK's copy and sets `HF_HUB_CACHE` and `HF_HUB_OFFLINE=1`, so a first scan downloads nothing.

## Reading and searching

Capture only writes. Ladybug is read through the [JITK runtime](../../../research/ladybug/runtime/README.md), OmniGraph through its own [MCP server and queries](../../../research/omnigraph/README.md). Run touch 1 after writing to Ladybug. What each search method returned is in [What has been checked](#what-has-been-checked).

## Limits

- One file or address per call.
- JITK's `scan` and `rescan` report a source written here as unchanged and keep its KPs, as long as the file is the same. They cannot see changed settings in `xberg.toml`: give the source to Capture again for that. Once the file itself has changed, they read it with JITK's own parser.
- Ladybug: a source stored by an older bundle under an absolute path or a web address keeps that name. JITK cannot read its original. Write it again: it gets the right name; the old record stays until it is removed.
- Web addresses are read directly, without the server's address checks. Only give addresses you trust. A page that needs a login is not supported.
- OmniGraph: the source is recorded under the address exactly as given.
- Pictures are refused by the parser without OCR. Nothing is written for them.
- A text group over 8192 bytes gets no word or n-gram vector at touch 1. `max_characters` counts characters, so this affects text that is not English.
- Turning `JITK_VECTOR_SPACE` on reaches a source already stored when it is given to Capture again.
- A new `JITK_PARSER` name or setting does not rewrite KPs that OmniGraph already holds for the same file content.
- Ladybug: a source that is written again loses what touch 1 computed for it. Run touch 1 again.
- Ladybug: when a KP carries an accepted discovery, writing that same file content again (a file changed back, or a new `JITK_PARSER` name or setting) is refused and nothing changes.

## What has been checked

2026-12-26: the JITK reader on a Ladybug database written by Capture, 5 sources, 277 KPs. A small stand-in model was used; the real potion-base-8M has not been run here. The full list of outcomes, with what is accomplished and why not, is the [outcome checklist](../../../research/ladybug/runtime/OUTCOME-CHECKLIST.md). OmniGraph was not part of this check.

GitHub run 51967910751 (commit d8ce897d): the parser's own vectors landed on their KPs, 3 of 3 for a code file.

Touch 1: 277 of 277 without a failure (257 changed, 20 with nothing to add); a second run changed nothing.

| Search or operation | Result |
|---|---|
| `lexical`, `ranked`, `exact` | Find KPs; `ranked` returns the matching passage and the KPs around it |
| `resolve`, `neighbors` (bfs, dfs, ancestors, descendants, connected components, spanning forest, cycle) | Completes |
| `answer`: count | Partial, with the matches found; no complete count when a source is not text (Excel, PDF) |
| `vector`, `ngram_vector`, `hybrid` | Find KPs after touch 1 |
| `semantic_vector` | Finds supplied vectors right after touch 0; touch 1 keeps them |
| `structural` | Finds KPs when `kind` is given |
| `token_overlap`, `fuzzy` | Find the document, not always its paragraph |
| `resonance` | Empty until there is recorded use |
| `semble` | Not in the Rust reader |

## In the JITK server

Capture owns the shared source workflow; the storage-native MCP executes its configured storage operations. The old JITK Ladybug runtime is retired in RC3.

## Build

No system library is needed: HEIC photos, which need libheif, are left out. Build with `--locked`: Xberg 1.1.0 needs ZIP 8.6.0 although it also accepts 9.x, and `Cargo.lock` holds it. The manual Capture build workflow validates this package without linking a storage engine.

## Post-upgrade checks (required)

After upgrading a dependency, developers must verify the integration-specific decisions below still hold. Reapply an existing adjustment only if it remains necessary; record the result.

### Xberg

Architecture decision: Xberg extracts native information; JITK's shared pinned Model2Vec 0.6.0 computes embeddings for extraction and retrieval. Do not override Xberg's internal dependency. The embedding configuration enables JITK computation, not Xberg computation. Configure the pinned model path and digest before scanning. No Scratchpad dependency.

For every Xberg upgrade, verify native extraction and OKF completeness on representative Rust and document inputs, that extraction still runs with its embedding option removed, and that the shared encoder supplies the vectors. Compare dimensions (256), normalization, group-to-vector alignment, vector-space identity and retrieval against the pinned baseline, including empty/unknown-token input. Record elapsed extraction and encoding times separately. Fail acceptance on incompatible output or missing model; do not silently substitute an encoder. Historical Xberg 0.2.1 versus JITK 0.6.0 comparison on three texts (maximum difference 3e-8) is baseline evidence, not proof of a new upgrade.

## Release 3, Any Storage (2026-12-28): supersedes "With OmniGraph", "With Ladybug" and "Storage switch" above

`JITK_STORAGE` is a name in the storage list, `$JITK_STORAGES` or else `$JITK_HOME/storages.json`. The list is in the `mcpServers` shape: `url` (with `headers`, and `headersHelper` or `tokenFile` for the login) or `command`, `args`, `env`, `cwd`. It holds no secrets. [Example](../storages/storages.example.json). Read uses the same list through the same module ([storages](../storages/src/lib.rs)). Every write goes through the storage's own MCP server; this program opens no database.

```sh
JITK_STORAGE=<name> target/release/jitk-capture PATH_OR_URL
```

| `write` in the entry | What happens |
|---|---|
| `records: "KnowledgeItem"`, `arguments`, `requestBytes`, `statements` | Parsed and emitted here; the [shared Write implementation](../knowledge-writer/mcp.rs) uses the configured MCP tools, statements and limits. |

A location-only write tool is not supported. A missing Write entry stops the operation; it never selects another implementation. `JITK_LADYBUG_DATABASE` and `OMNIGRAPH_*` are not read by the universal path. An unanswered MCP call is reported as unknown and not sent again.

## Release 3 (2026-12-28): read server and retiring a position

This program links no storage engine. It now also serves Read (`jitk-capture read-mcp`), and retires one position: `jitk-capture retire ID`, against the storage named by `JITK_STORAGE`.

`retire` runs the entry's `retire` recipe, written in that store's own language ([example](../storages/storages.example.json)): a tool, its arguments and, where the tool's answer does not name the id, a `confirm` read. `$id` as a whole string is passed as a value (a query parameter). `${id}` inside query text is for a tool that takes text only; it takes letters, digits and `_-:`, and belongs inside a quoted literal. Success means the store's answer holds the id as a whole value; anything else exits non-zero. Retirement is logical ([lifecycle](../../../core/lifecycle.md)): nothing is deleted. The recipe does not append `status_history`.


### Hybrid and diagnostics checkpoint (2026-12-30) — not a released binary

The shared Capture Read entry point advertises the experimental `hybrid_3` composition alongside existing native read discovery and pass-through. Its current input requires explicit native calls, their result pointers, and seed bindings. The remaining integration work is to bind the native provider calls internally so the caller can select an option and submit a question. The complete provider-specific recipes are not established. Do not present this as a working end-user retrieval preset. Preserve the native receipts, partial coverage and continuation; report unsupported methods rather than replacing an algorithm. Options 1 and 2 remain historical scratch compositions, not executable Capture presets. All three are owned by RC3; the numerical labels are temporary until comparative results justify descriptive names. No runtime dependency on an earlier release.

The read MCP also advertises `logging_enable`, `logging_disable`, `logging_clear`, `logging_read`, `logging_status` and `logging_deep_analysis`. Diagnostics are process-local and start disabled; independent OpenTelemetry work events use the existing operational stream. Enable/disable/clear modifies diagnostic state, not knowledge records. Diagnostic trace may explicitly observe raw knowledge payloads; operational diagnostics must remain separate from returned knowledge. Use existing tracing configuration, not a separate logging mechanism. Native error presentation and shared-host exposure remain to be verified. The candidate is held pending the [five-team release review](../../../research/release-3/REVIEW-2026-12-29.md#five-team-release-review--2026-12-30-merge-checkpoint-not-rc3-acceptance).
