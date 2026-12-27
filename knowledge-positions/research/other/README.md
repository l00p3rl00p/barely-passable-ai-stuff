# Other JITK destinations

Use the existing [SDF](../../SDF/README.md), [universal bundle](../../languages/rust/universal-extractor/README.md) and [contribution guide](../../../CONTRIBUTING.md). This is guidance for contributing a destination, not a new application or a claim of implemented support.

Configure the existing destination switch and native write interface as applicable. Try the target's existing schema and write operations against the shared OKF-compatible KP output; if necessary and supported, offer an isolated JITK schema or equivalent configuration without modifying the user's existing data. Do not reshape the universal KPs to fit arbitrary storage constraints.

Check what the destination can actually preserve, write, read and operate:
- Canonical identity, original source/version, structural coordinates, relations, proximity/vectors, resonance and all supplied native/Other values.
- Reference and ingestion, including the selected retrieval location and associated native identity.
- Actual answer/evidence retrieval, deterministic enrichment, maintenance and independent reset scope, and native start/stop where applicable.

Report what is supported, missing or incompatible and which benefits are consequently unavailable. A target that cannot hold vectors, positional values or retained native information may only support part of JITK. Do not silently drop information, report success for a failed capability or make missing support a requirement to alter the target. The objective of the project's own JITK implementation remains full realization of the method.

Examples (not implementations): for PostgreSQL or Supabase, consider an independent schema or database in the existing service. For an existing graph database, consider an independent native graph/domain. For Git, an independent repository offers cheap creation/recreation; decide on the record/file layout and how to clear only KPs or enrichment after examining the actual chosen representation. Git need not have a database schema. In every case, use the target's native operations, protect unrelated data, and document actual configuration, operating boundaries and limitations.
