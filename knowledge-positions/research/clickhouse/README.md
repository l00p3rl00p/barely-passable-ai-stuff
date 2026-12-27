# ClickHouse JITK

## Getting started

Installation command: pending implementation and verification.

## Domain and maintenance choices

Use an independent JITK database/schema or appropriate table boundary inside the existing ClickHouse service, leaving existing databases and work intact; do not require a separate running ClickHouse instance for each domain. Existing data remains an eligible referenced source through authorized supported access. A full reset recreates only the selected JITK scope; KP-only and enrichment-only resets have distinct scope. Use native SQL checks and maintenance and the actual native service lifecycle. Preserve originals and durable accepted discoveries. These are implementation choices to verify, not claims of installed support.

## Runbook

[Operation, upgrade and recovery](RUNBOOK.md).
