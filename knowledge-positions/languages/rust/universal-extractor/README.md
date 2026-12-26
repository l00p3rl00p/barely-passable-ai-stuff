# Universal JITK extractor

Xberg access and extraction → registered OKF renderer. No database dependency.
The library returns native Xberg results with OKF in content; preserve the remaining fields for the existing KP constructor. No second parser.

`cargo run --release -- SOURCE_URI`

Initialize once per process. The CLI emits OKF text; library callers retain the complete native result. Multiple CLI results are printed sequentially.

Based on successful [Experiment 13](https://github.com/l00p3rl00p/barely-passable-ai-stuff/actions/runs/51897912541). This packaging is not yet independently compiled. The existing KP/MCP connection is Experiment 15, not implemented here.

Build prerequisites: libheif >=1.19; use the tested workflow's dependency pins (zip 8.6.0 if 9.10.1 resolves; html-to-markdown-rs 3.12.0). Static embeddings are available but not invoked. Native structural fields are not serialized into the OKF body. The default chunker is Markdown; Experiment 13 selected Text for standalone code.
