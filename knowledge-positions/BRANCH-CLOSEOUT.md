# Branch closeout register

Snapshot: 2026-12-18. Compared every existing branch against main using GitHub ancestry. This register records integration separately from build and acceptance. A zero-ahead branch is fully contained in main; it is not evidence of a successful build. Historical branches with unique commits may be superseded, but require SDF-RECON-01 disposition before closure. Do not repeat reconciliation of a recorded closed branch unless its tip changes or new contradictory evidence appears.

## Integration closed — merged or otherwise fully contained

| Branch | Integration | Build acceptance |
|---|---|---|
| fix/jitk-public-source-policy | Contained in main (0 unique commits) | Not verified in this audit |
| ladybug-touch1-discovery | Contained in main (0 unique commits) | Not verified in this audit |
| maintenance/retire-30-reference-tests | Contained in main (0 unique commits) | Not verified in this audit |
| native-concurrency | Contained in main (0 unique commits) | Not verified in this audit |
| pi01/public-https-acquisition | Contained in main (0 unique commits) | Not verified in this audit |
| pi01/public-https-hardening | Contained in main (0 unique commits) | Not verified in this audit |
| pi01/source-access-diagnostics | Contained in main (0 unique commits) | Not verified in this audit |
| pi01/workspace-route-profile | Contained in main (0 unique commits) | Not verified in this audit |
| release-1 | Contained in main (0 unique commits) | Not verified in this audit |
| retire-scratchpad-extractor | Contained in main (0 unique commits) | Not verified in this audit |
| rust-source-access-checker | Contained in main (0 unique commits) | Not verified in this audit |

## Outstanding disposition

| Branch | Unique commits | Status |
|---|---:|---|
| archive/ladybug-2026-12-16 | 4 | Reconciliation and build applicability/evidence not closed |
| codex/remove-ladybug-access | 32 | Reconciliation and build applicability/evidence not closed |
| docs/scanner-emitter-conformance-checklist | 1 | Reconciliation and build applicability/evidence not closed |
| docs/sdf-otel-okf-work-evidence | 1 | Reconciliation and build applicability/evidence not closed |
| fix/beasts-document-parsers | 29 | Reconciliation and build applicability/evidence not closed |
| fix/dropbox-ingest-mode | 4 | Reconciliation and build applicability/evidence not closed |
| fix/paper-one-ripgrep-lexical | 31 | Reconciliation and build applicability/evidence not closed |
| fix/rust-kp-read-mcp | 29 | Reconciliation and build applicability/evidence not closed |
| fix/semble-reuse-prepared-index | 13 | Reconciliation and build applicability/evidence not closed |
| ladybug-0.6.31-candidate | 2 | Reconciliation and build applicability/evidence not closed |
| ladybug-sdf-1.2.0-conformance | 34 | Reconciliation and build applicability/evidence not closed |
| paper-2-native-temporal-candidate | 1 | Reconciliation and build applicability/evidence not closed |
| paper-2-research-prototype | 8 | Reconciliation and build applicability/evidence not closed |
| research/agentfixes-ast-selective-memory | 4 | Reconciliation and build applicability/evidence not closed |
| research/arrow-access-monte-carlo | 5 | Reconciliation and build applicability/evidence not closed |
| research/ladybug-0621-control | 1 | Reconciliation and build applicability/evidence not closed |
| spec/unified-knowledge-context-sdk-20261120 | 37 | Reconciliation and build applicability/evidence not closed |

## New Rust build branch gate

HOLD. Do not create the new branch until all outstanding branches have an evidence-backed disposition and applicable build evidence is established. Documentation-only and retired research branches must have explicit build applicability recorded rather than fabricated build success. No automatic builds; obtain joint approval before triggering builds. No branch deletion authorized by this register.
