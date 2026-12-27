# SQLite JITK

## Getting started

Installation command: pending implementation and verification.

## Domain and maintenance choices

Use a new independently named SQLite database file rather than modifying an existing application's database. Multiple inexpensive files can share a kit installation; review open connections and resources as their number grows, without a fixed domain cap. A full reset can recreate the selected JITK file; KP-only and enrichment-only resets have distinct scope. Use native SQL checks and the actual connection/owner lifecycle, preserving originals and durable accepted discoveries. These are implementation choices to verify, not claims of installed support.

## Runbook

[Operation, upgrade and recovery](RUNBOOK.md).
