# Experiment 16 — actual bundle

Fixture: knowledge-positions/research/paper-2.md (historical fixture 76,152 bytes; current checkout size not independently verified).

Implementation: ff8a1c17749b72d984e1604330b123185b8a62f6. Workflow: .github/workflows/universal-bundle-experiment.yml.

Operation: access, parse, emit, construct KPs, write through MCP. No readback, enrichment or additional validation workload. The CLI currently includes MCP startup and schema creation in its internal elapsed time; external shell time also includes process startup. Build timing is separate. Compare with pre-experiment writer only when equivalent measured evidence is recovered.

Status: execution not yet verified. Run 51907538812 failed dependency resolution (ZIP override); runs 51908130374 and 51908367955 were still compiling at review. No elapsed time or success claimed. Known limitations: isolated Ladybug database, group-only KP construction, full native observation fidelity unverified. OKF reparsing removed in 2e61ea5; connection configuration and target cache corrected in 7ab09db. The subsequent correction isolates the Ladybug mapping and uses a single local source read. OmniGraph mapping not implemented.
