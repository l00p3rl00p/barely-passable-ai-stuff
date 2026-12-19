---
type: MarkdownDocument
title: "3.5 Executed characterization — seven real inputs and one shared record per source"
---
### 3.5 Executed characterization — seven real inputs and one shared record per source

The seven literal fixtures above were run locally through real Python ast.parse, html.parser.HTMLParser, csv.DictReader, direct Markdown heading/link parsing, source-byte SHA-256 and a **set-based Jaccard token search over captured filename/text**. Each record retained its original source key, full-file byte position, observed hierarchy/links and available proximity text. This was **not** a mocked LLM, fabricated edge, transformer embedding, semantic explanation or claim of full SDK implementation.

~~~json
{
  "tests": "PASS",
  "fixture_count": 7,
  "methods": {
    "location": ["fixture:bin/renderer.wasm"],
    "relation": ["fixture:books/chapter2.md"],
    "proximity_top3": [
      [0.2222222222222222, "fixture:web/recipe.html"],
      [0.16666666666666666, "fixture:docs/flatbread.md"],
      [0.0, "fixture:sheets/shoes.csv"]
    ]
  }
}
~~~

**What this output means:** Exact location found the opaque binary. The observed graph edge found the chapter pointing to Chapter 3. An approximate query “flatbread flour” returned both the webpage and the recipe, using the stored source/name values without converting one retrieval representation into another. The third, zero-score candidate is merely the tail of a three-item diagnostic; production search must not present it as meaningfully similar. All seven source-byte digests and end-exclusive byte bounds were checked. **What is not yet demonstrated:** complete OKF v0.3 serialization, full UKC-ID-1 canonical hash parity, Rust/TypeScript implementation, a persistent vector index or model-driven enrichment. Keep that boundary explicit.

**Reproduction status:** The original [shared record example probe](probes/shared_record_examples.py), [OpenKC GPS probe](probes/original_openkc_gps_probe.py) and [GPS fixture](fixtures/woburn-gps.md) have been recovered byte-for-byte from historical SDK tip `66f22a3`. They are available as historical verification references; no replay or current UKC/1 acceptance is claimed by this restoration. The GPS probe requires the original Scratchpad implementation. Implementations in other languages must reproduce the contract using their native parsers, not Python as a production prerequisite.
