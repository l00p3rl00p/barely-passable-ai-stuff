# Current MCP verification — 2026-11-30

**0.6.0 candidate:** 11 targeted tests passed, including actual native stdio initialization, 15 consumer tools, implementation identity, ranked evidence and lexical retrieval, empty contract and native retry metadata. Full 32-test suite: 11 passed, 6 skipped, 5 failures, 10 errors; shared extractor executable unavailable after the locked dependency build was blocked by HTTP 403. The actual installed MCP and full SDF acceptance remain unverified/no-go. See [current conformance](CONFORMANCE.md#addendum--060-native-typed-correction-2026-11-30) and [upgrade](MCP-UPGRADE.md#060-clean-rebuild-upgrade).

## Historical 1.3.0 verification (not 0.6.0 results)

SDF 1.3.0 pin d976840c8b8ff406a2ba8a60cdec73fb702e25af. Actual native Ladybug and unchanged universal extractor, not a simulated target. Independent combined suite 24/24 in 44.636 seconds; MCP-specific suite 6/6 in 29.945 seconds. 27 operation declarations exercised through real stdio.

Verified source-backed OKF import/export across two native databases, Unicode Tree-sitter/Markdown exact observations and logical records, preserved touch and evidence, forged relationship rejection before any native writes, reset of corrupted projection, idempotent accepted findings, multi-evidence ref compaction, scoped authorization and typed failures. Actual SDF and Ladybug documentation ingested and investigated through public MCP, including resolve, graph, vector, resonance and verify. The user's own installed MCP remains unverified; full SDF-MCP-01 acceptance is not established.

---

# SDF 1.2.0 — historical Ladybug MCP seam verification

For the current SDF 1.3.0 implementation, 27 operations, deterministic answer, and actual corpus investigation see [REAL-CORPUS-TEST.md](REAL-CORPUS-TEST.md).

Pinned specification: 64f57918ddb6cf4fc0f3baf4f07608229a4f8bf8, contracts/mcp-operations.md. Implementation release 0.2.0-mcp.2. The machine-readable identity is implementation.json; runtime capabilities and status use it directly.

## Disposition

SDF-ID-01: passed the installed identity, canonical destination, discovery/status consistency and pinned revision tests. SDF-MCP-01: **not fully passed**. The wire seam tests and independent adversarial tests pass, but broader mandatory operation coverage and recovery cases are not certified. UKC/1 conformance remains separate and incomplete. No other target was exercised against these requests.

All 26 canonical operations are accounted for in capabilities. Admin stdio exposes 26 canonical names (five explicitly unavailable) and two separately declared native extensions; consumer stdio exposes 14 tools. Input schemas declare scope, required fields and optional values. Structured results declare the canonical envelope and successful data types. Unknown fields, wrong project, non-supported partition, path escape, empty selection, invalid confirmation and invalid limits are rejected. An unsupported operation is a typed outcome, never silent fallback.

## Canonical availability (admin context)

| Operation | Result |
|---|---|
| capabilities, list_projects, status | Native stdio pass, identity, scope inventory, fresh health and known operation-ID poll |
| scan, rescan | Native stdio pass on supported local sources; explicit deleted-source reconciliation; universal scanner integration separately incomplete |
| admit | Unsupported: external native observation admission not wired |
| enrich_deterministic | Native stdio pass; explicit ID/source intersection, no-op and touch preservation |
| enrich | Native stdio pass for multiple qualified exact evidence references, structured facts, outbound relationships and investigation data, atomic touch and immediate search. Inbound relationships remain unsupported; evidence matching verifies provenance, not semantic entailment. |
| put_vector, upsert_relation | Unsupported: external privileged validation/admission not implemented |
| maintain, verify | Native stdio pass for actual checks and selected IDs; native parser reparse, independent position/edge/vector checks and OKF round trip; arbitrary corruption repair remains incomplete |
| get, resolve, neighbors, search | Native stdio pass; canonical identity, requested limits/filters, source integrity and explicit historical state; lexical, exact, structural path, native vector |
| reset_knowledge, reset_enrichment, reset_all | Native stdio pass, whole and selected sources/IDs, actual edge relinking, native count receipts, confirmations and role guard |
| reset_schema | Unsupported: preserve schema |
| rebuild | Local and externally supplied durable discovery replay tested in a fresh database; conflict preflight, stale evidence reported unresolved |
| export_okf | OKF 0.3 concept and grouped index, root-relative source and native observation assets, actual original bytes and integrity; independent parsing and decoding tested. No general-purpose external OKF validator certification claimed. |
| import_okf | Unsupported: portable import not implemented |
| resonance_activate, resonance_reinforce, resonance_reset | Native stdio pass, canonical names, actual resolve-issued session receipt, dedup and selected reset. Independent session provenance across restarts remains unverified; activation alone does not grant a receipt. |

Consumer role is OS-owned stdio without --admin, not a caller-supplied identity. Privileged tools hidden; direct calls to hidden names still return unauthorized. Maintain apply is separately checked. One bound project only; no partition support. Sources are individual authorized relative paths or file URIs, not an implicit wildcard. An explicit deleted source must have an existing admitted locator. Relative scope cannot escape the bound root.

## Native extensions

native_observation_ladybug: read stored native parser output.

## Retry behavior

For every exposed mutation, the seam persists request ID, canonical payload fingerprint, execution role and result in the existing native JConfig table. No additional database. Identical acknowledged request returns the actual recorded envelope even after restart; different payload conflicts; pending receipt returns unknown_outcome, never reruns. Status polling is read-only and does not perform maintenance. A crash between native commit and receipt acknowledgement can leave unknown state. Administrator must reconcile actual native effects before issuing another request; full crash-window automated reconciliation is not claimed. Accepted findings and their native updates share one transaction. Request log retained across reset_all so reset retries cannot destroy later admissions.

## Independent adversarial review and correction

Actual native stdio harnesses, five rounds, verified:
- Scope and unknown-field validation; strict confirmations; consumer direct hidden-tool rejection; standard limits; restart-persistent replay after reset.
- Historical verify previously returned valid after deactivation: fixed by verifying actual selected ID, native observation, source integrity and active state.
- Explicit deleted-source rescan previously rejected: fixed and verified.
- Resonance reset previously allowed an old retrieval receipt to resurrect count: fixed, session receipts invalidated.
- Changed category/qualification/quote previously deduplicated and misreported evidence: conflicting provenance now rejected.
- Inactive historical ID could be reactivated if old source bytes returned: explicit mutation now rejects version_conflict until authoritative rescan.
- Multi-source reset previously removed a newly replayed discovery edge on clearing its second source: clear all selected sources first, admit all, then replay; actual native neighbor visibility checked for relinked counts.
- Selected enrichment/resonance resets preserve unrelated IDs. Actual reset_all counts include historical rows and native observation/receipt/use tables.
- Native extensions now separately expose both schemas, output const operation and typed required fields.

Independent final review reproduced and corrected invalid second-evidence acceptance, stale discovery visibility, structured fact search, native payload corruption leakage, reset lifecycle replay and empty OKF index. Ten adversarial runtime checks passed, including fresh database reconstruction and injected uncertain request fail-closed behavior. No new blocking defect observed in the exercised seam scenarios. Unsupported and unverified items above remain release gaps; passing this subset is not SDF-MCP-01 certification.

## Run

From the Ladybug directory with requirements installed:

    python test_mcp_seam.py
    python test_ladybug.py
    cd ../..
    python -m pytest -q tests

See MCP-RUNTIME.txt for observed output. The existing MCP JSON config in IMPLEMENTATION.md remains valid. Standard request example:

    scan_ladybug {"scope":{"project":"my-repository"},"sources":["notes.md"],"request_id":"scan-001"}
    search_ladybug {"scope":{"project":"my-repository"},"query":"graph","method":"lexical","options":{"limit":5}}
    status_ladybug {"scope":{"project":"my-repository"},"operation_id":"scan-001"}

No direct Cypher tool is exposed; the LLM is a consumer of public operations.

## Durable reconstruction and portable export

Supply each accepted discovery as an object containing id, version and finding (the exact finding returned in the enrich receipt). Source and evidence identities are version-bound. Rebuild preflights the event shape and conflicting operation IDs, retains durable events, reconstructs records from original sources, and immediately relinks valid evidence. Stale evidence is reported unresolved, not silently reinterpreted. After enrichment reset, reconstruct durable accepted findings before accepting another intelligence delta for that version; this protects the two-discovery lifecycle budget.

Export returns an OKF 0.3 bundle (upstream spec revision 527e81af; JSON frontmatter is YAML 1.2). Write index.md and concept/native JSON files as UTF-8; decode the indicated source asset from base64 and write its original bytes. The bundle includes the native observation and full logical UKC record, and validates their correspondence to the original source before export. Corrupted material produces partial outcome with no asset for that ID.

Independent verification recomputes source/parser observation, canonical identity, immutable record fields and deterministic vector profile, and compares expected graph edges to actual native relationships. Fresh status reports these defects; repair does not invent source or discovery data. A multi-evidence discovery is withdrawn from current retrieval if any required evidence becomes stale.
