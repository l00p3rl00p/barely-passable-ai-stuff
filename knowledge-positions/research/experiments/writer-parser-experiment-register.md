# Writer, parser and OKF experiment register

Mission: determine the economically appropriate native extraction and OKF emission boundary for JITK. Preserve source fidelity, structural grouping, provenance and the ability to construct knowledge positions. Do not confuse serialized size with knowledge completeness.

## Controls
- knowledge-positions/research/paper-2.md
- knowledge-positions/SDF/examples/construct-okf.py
- knowledge-positions/languages/rust/extractor/extract.rs

## Immutable experiment history

| Commit | Experiment or correction | Evidence |
|---|---|---|
| b9b11027 | Docling JSON to Tree-sitter | Run 51860378884 |
| 04971c38 | Native versus combined OKF | Run 51860479505; unsigned integer failure |
| 6af32623 | Unsigned integer probe | Run 51864117032 |
| 498d1473 | Persistent build cache | Infrastructure |
| 5397b815 | Direct versus tree-only OKF | Run 51865402887 |
| 3fbf7a33 | Native library exports | Run 51866533796 |
| 9728c6e7 | Source text alongside syntax | Run 51868172868 |
| 00e08614 | Manual execution | Infrastructure |
| 6c7cbbaf | Native DocLang and embedded code trees | Workflow |
| 47ae80b9 | Custom XML nesting | Superseded |
| c15e7a2d | Revert custom XML | Workflow |
| 094a60c5 | Direct DocLang | Workflow |
| 4663f439 | Experiment 8 native comparison | Workflow |
| 064e7788 | Experiment 8 trigger | Run 51879448622 |
| ae327d65 | Raw-source control | Run 51881348832 |
| 4fcba66b | Experiment 9 direct DocLang grammar | Run 51883110118; syntax failure |
| 3a442f37 | Experiment 9 native code text | HOLD; outcome not verified |
| 22e0ffe2 | Experiment 10 Xberg | Run 51885008108; HEIF dependency failure |
| 7f3d7e4d | HEIF and cache | Run 51885577165; dependency API failure |
| a081b03b | Experiment 10 pinned dependencies | Run 51887125158; artifact 17888830120 |
| 3aa11e8d | Experiment 11 native grouping and vectors | Run 51893502676; artifact 17891390761 |
| 2c89605b13de852005250f9768f6a92b011174b0 | Experiment 12 five independent native fields | Pending |

## Measured outcomes
Original controls total 96989 bytes. Docling direct OKF 106458 bytes (experiment 8 raw control). Xberg full OKF experiment 10: 283354 bytes. Experiment 11: 431365 bytes full OKF, 101421 bytes grouped OKF, 44185 bytes separate vector JSON. Fourteen 256-dimensional vectors; warm vector computation 18.538 ms; build 392.502 s. Experiment 11 disabled structured comments and docstrings; experiment 12 restores them. Experiment 12 does not invoke embeddings, but retains compiled static-embeddings feature to reuse build cache. Extraction timing covers full native extraction, not independent field-only extraction.

## Acceptance boundary
Compare each field for unique content, structure, source spans, relations, provenance, duplication and grouping. Do not accept based on size alone. Native output serialization into OKF body is not proof of complete KP admission or lossless source reconstruction. No production change authorized by these probes. Evidence artifacts are hosted by Actions and subject to retention; this register preserves references and measured outcomes, not the artifact bytes themselves.

## Subsequent experiments

| Experiment | Run | Artifact | Result |
|---|---|---|---|
| 12 | 51895325736 | 17891194354 | Native fields independently serialized |
| 13 | 51897912541 | 17892627263 | Native OKF renderer |
| 14 | 51900392556 | 17893856212 | Existing KP constructor; OKF reparsed |
| 15 | 51905761628 | Logs | Native Ladybug MCP position writes |
| 16 | 51909807487 | 17897821862 | Integrated execution passed; 3517.823 ms, 11 positions, no vectors; fidelity/control unresolved |

See [lessons learned](lessons-learned.md) and [experiment 16](16-universal-bundle/README.md).
