# Touch 1 discovery candidate — engineering evidence (2026-12-02)

Scope: JITK-Ladybug only. Frozen Release 1 remains unchanged. This is a candidate encoder/native-consumer experiment, not release or full Touch 1 conformance.

## Executed

Python 3.12, actual Ladybug 0.23.1, Model2Vec 0.11.0. Official minishlab/potion-base-8M artifact downloaded and loaded locally; candidate directory digest e894d7bca4ea79148bc7294370eae5b1fee1e0deff4dad689c3e9729b41802b4 (candidate digest algorithm excludes dot-prefixed metadata and includes paths and content hashes). Actual output dimension 256. No generative LLM or inference service.

Three unittest cases passed: deterministic lexical profile, mismatch rejection and empty input; native FLOAT[512] cosine query with actual candidate lexical vectors; real semantic proximity and native FLOAT[256] retrieval where the lexical field is NULL. Tests create temporary isolated native databases, not production records.

Test command: PYTHONPATH=<installed dependencies> JITK_TEST_MODEL_PATH=<local model dir> JITK_TEST_MODEL_DIGEST=<verified artifact digest> python -m unittest -v test_proximity_candidates

65 lines longer than 80 characters from pinned SDF lifecycle revision 130d03f67ddc59285b6e9f19b17d13367ba60c3b, 10 warm iterations: weighted BLAKE2b word/bigram/character trigram (512 dimensions) median 35.33 ms; real Model2Vec (256 dimensions) median 3.51 ms; both zero unknowns in this fixture. Model load ~0.39 seconds (including fingerprint and import). These are encoder-only timings including profile construction, not native publication, index or end-to-end query timings. Four informal queries yielded differing ranked results; no predeclared answer-sufficiency score, no performance/recall superiority claim. For example, a paraphrase about finding facts before background processing finishes returned the authoritative Touch 0 passage first under Model2Vec and a different passage under n-gram hashing.

## Remaining integration

Existing Ladybug uses a single lexical profile and fixed FLOAT[512] column. Do not overwrite or relabel that space. Native typed storage, retrieval profile selection, migration and derived refresh of existing Touch 1/2/3 records, source invalidation, accepted finding replay, reset/deferred semantics, audit, export and MCP capability/coverage need consistent integration in the existing runtime. The candidate module does not yet run in the hosted Touch 1 worker. Preserve Touch 0 and all incumbent methods. No mandatory model download at runtime; use pinned local artifact and explicit typed unavailability. Run full native corpus/chaos/red-team/ORT acceptance before promotion.

The branch is intentionally unpromoted. The existing roadmap is the authority for this bounded goal.

## Production-runtime integration — 0.6.33rc1

The two candidate encoders now run in the existing Touch 1 worker alongside the incumbent lexical profile. The same native JItem owns the derived arrays, bound to its logical hash. Touch 0 remains independent; no generative calls or runtime downloads. Model2Vec 0.11.0 uses the installer-pinned official model revision bf8b056651a2c21b8d2565580b8569da283cab23.

The MCP exposes ngram_vector and semantic_vector independently and in hybrid methods, with cosine, distance, dot_product and inner_product selection. Coverage reports assessed no-vector positions, pending work, deferred reset, stale profile binding and model unavailability. Exact source verification excludes stale hits. Native maintenance detects altered derived profile vectors and reconstructs them from verified canonical evidence; explicit reset removes the arrays and defers reassessment until authorized.

Executed: source-backed native test_touch1_profiles.py passed Touch 0, canonical identity, new source behind stale source, eight profile/metric combinations, deliberately corrupted semantic vector detection and repair, explicit reset and reconstruction. Independent installed 0.6.33rc1 Mini run reproduced the same result. The existing test_touch1_worker.py passed its native, hosted MCP and persistent CLI groups. Official artifact acquisition, digest check, offline reuse, actual encoder smoke and generated managed-service environment regression passed.

Release candidate identity is distinct from frozen 0.6.32. Operational acceptance and independent review findings are separate from engineering success; do not promote default release until each gate passes on the same final revision. No live customer database was touched.
