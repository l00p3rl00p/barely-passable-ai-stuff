---
type: MarkdownDocument
title: "12. Implementer's cookbook"
---
## 12. Implementer's cookbook

Use the [SDF guide](../SDF/README.md) for navigation. The [First Law](../contracts/first-law.md), [complete capture reference](../contracts/common-record.md), [lifecycle](../core/lifecycle.md), [operations](../contracts/public-operations.md) and [conformance suite](../conformance/requirements.md) define correctness. This cookbook is assembly guidance, not a second specification.

## Choose your recipe
You do not have to implement every component from scratch.

| Component or task | Open the recipe |
|---|---|
| Reuse or extend universal extraction | [A — Scanner](#recipe-a--universal-scanner) |
| Write native observations to a target | [B — Emitter](#recipe-b--target-emitter) |
| Create KP records | [C — Writer](#recipe-c--target-kp-writer) |
| Deterministically enrich access | [D — Enricher](#recipe-d--target-kp-enricher) |
| Audit, reconcile or reset knowledge | [G — Maintainer](#recipe-g--target-kp-maintainer) |
| Expose retrieval or MCP | [E — Retrieval](#recipe-e--retrieval-and-optional-mcp) |
| Export, rebuild and verify | [F — Interchange and verification](#recipe-f--interchange-reconstruction-and-final-verification) |

### 12.1 Select the implementation path

The universal scanner is reusable across targets. For a new destination, assess its native capabilities before developing a target-specific emitter, KP writer, KP enricher, KP maintainer and, where applicable, MCP integration. Standalone KP implementations need not implement native ingestion. Do not rebuild native operations or introduce wrappers solely to satisfy an implementation naming convention.

Record a coverage matrix for the target: requirement ID, actual native capability (with evidence), gap/custom work if needed, verification command, expected and observed result. A native capability satisfies a requirement only when verified; unsupported capabilities are reported honestly. See existing [adapters](../adapters/README.md), [language implementations](../languages/) and [source examples](../examples/source-mappings.md) for useful native approaches, not mandated dependencies.

### 12.2 SIPOC component assembly

| Component | Supplier | Input | Process | Output | Customer |
|---|---|---|---|---|---|
| Universal scanner | Original source | Source bytes/metadata | Native parse | Complete supplied parser observations | Emitter |
| Target emitter | Scanner | Native observations | Lossless native serialization/write | Native stored information and native acknowledgement | Destination |
| Target KP writer | Destination | Stored native information | Deterministic UKC admission | Touch-0 logical records | Enricher and retrieval consumers |
| Target KP enricher | Destination and evidence | KP records, preserved observations | Native deterministic access enrichment; touch 1 only on initial accepted delta | Evidence-backed location, relation and proximity values | Knowledge consumers |
| Target KP maintainer | Destination, sources and retained discoveries | Native records, derived access and evidence | Native audit, reconcile, reset/rebuild | Health and explicit maintenance results | Operators and knowledge consumers |
| Optional target MCP | Consumer and native target | Request plus authorized capabilities | Invoke supported native operations | Honest native results/errors | Agents and applications |

Native ingestion ends upon native acknowledgement. The writer, deterministic enricher and maintainer operate independently after storage; MCP is an access mechanism, not another ingestion stage.

### Recipe A — Universal scanner
1. Choose an established native parser appropriate to the input and record its version and coordinate basis.
2. Preserve all actual outputs, including arbitrary fields, diagnostics, ordering and partial outputs. Avoid target-specific mappings or dependencies.
3. Expose native observations to emitters using the existing boundary.

**Check your work:** compare a real parser invocation with scanner output field-by-field; include malformed input, Unicode and large input. Assert no missing native values and no target dependency. See UKC-19 and the [native ingestion contract](../contracts/native-ingestion.md).

### Recipe B — Target emitter
1. Inspect actual native destination write/batch facilities, constraints and supported types.
2. Serialize every supplied property without filtering; retain unrepresentable native fields losslessly rather than substituting inferred values.
3. Use native writes and acknowledge only native success. Follow native retry semantics; report unresolved failure.

**Check your work:** outside the runtime path, compare actual scanner input with stored native output, including types, diagnostic fields, ordering and oversized payloads. Measure wall time, bytes and failed writes. No extra acknowledgement or read-back stage is introduced in production. See [native ingestion](../contracts/native-ingestion.md) and applicable UKC-19 fidelity checks.

### Recipe C — Target KP writer
1. Inspect native stored observations and declare the reader crosswalk.
2. Follow the [capture reference](../contracts/common-record.md) and [identity algorithm](../core/identity.md). Write a touch-0 representative record using native target operations; use native upsert/constraints if sufficient.
3. Preserve known observed relationships and honest missing values. For a kit implementing the optional resonance profile, initialize its state empty without overwriting existing counts. No reinforcement at admission. Inspect native service limits, use deterministic pagination/field retrieval or lossless native payload references and transactions/batches as applicable. Reconcile every input and output; a limit is not a filter. Do not claim a skipped or partial write is complete.

**Check your work:** compare canonical ID bytes against the same fixture, reconcile admitted native input with logical records, compare all fields, rerun with zero duplicate records, and exercise known and unknown positions. Test actual input with oversized records. Expected: no required LLM calls, no lost input, stable identity; applicable UKC-01, 04, 05, 06, 14, 19, 20.

### Recipe D — Target KP enricher
1. Inspect the target's native capabilities using the coverage matrix: can it already traverse, group, resolve, index, search or calculate the necessary values? Reuse the native result; add only missing deterministic access. Keep one common record identity.
2. Apply [native deterministic enrichment](../core/lifecycle.md#native-deterministic-enrichment) and [block grouping](../core/lifecycle.md#block-grouping): supported location and membership, observed relation qualification, compatible proximity, independent hash gates (evolution profile) and provenance. Do not equate similarity with a semantic predicate. Retain supplied edges and unmatched events.
3. Use the [deterministic change decision](../core/lifecycle.md#deterministic-change-decision) to distinguish source currency, logical knowledge and actual access inputs. Reuse native revision/field comparison or cheap deterministic recomputation rather than mandate two physical hash fields. For the evolution profile, use source/author and accepted-machine logical hashes at the declared unit granularity, separate from exact source-byte evidence. Preserve evaluation baselines, exclude generated access and resonance from the logical knowledge digest and no-op unchanged work. Do not overwrite accepted findings. An initial successful substantive deterministic delta consumes touch 1; repeated access computation is not another touch.
4. Prioritize admission and expose admitted records without waiting for enrichment. In hosted applications run independent background work, parallelizing native batches within consistency limits. No LLM, compulsory conversion, or full-corpus semantic sweep. Later qualified intelligence enrichment at touches 2/3 is a separate concern, not work performed by this deterministic worker.
5. If implementing resonance, use the separate [profile](resonance.md): activation is read-only; only successful independent retrieval reinforces observations; neither consumes a touch.

**Check your work:** run a real target with grouped and incomplete input; compare original records, hashes, access fields and edges; repeat without changing data or advancing touches. Test unchanged native structure, unsupported capabilities, failed native writes, and preservation of accepted discoveries. Applicable UKC-02, 07, 08, 10, 11 and 16. See the [language-neutral pseudocode and runnable native example](../examples/native-lifecycle/README.md).

#### Native seams for reusable findings

These are implementation mappings, not mandated storage layouts or claims of live certification. Use a single logical identity and preserve evidence and qualification in every mapping.

| Target | Whole-source overview and membership | Accepted finding and discovery |
|---|---|---|
| OmniGraph | Reuse a native source/file KnowledgeItem or source/version grouping query; if an addressable overview is missing and useful, one keyed KnowledgeItem with evidenced `part_of` links from constituents. | One keyed KnowledgeItem for a substantive finding, qualified native Relationship edges to originating evidence and resolved subjects; index its authorized knowledge terms and compatible vectors. Reuse native BM25/nearest/RRF search and incoming/outgoing traversal. |
| LadybugDB or another property graph | Existing node keys and group paths/edges; native match and aggregation. | Keyed finding node, existing qualified edge types, native graph queries and supported lexical/vector retrieval. |
| SQLite or other relational store | Source key/version and foreign keys; group by source with ordered member query; store one overview only if necessary. | One finding row, evidence and relationship joins, native full-text indexing where available; query by relevance and join evidence by ID. |
| Wiki/OKF | Existing document and resolvable links/backlinks. | One independently useful concept with explanatory content and source links; native backlink/search; do not duplicate it in other notes. |
| Vector-capable or document store | Source/version metadata and native filtered search/grouping. | One finding document with evidence IDs and compatible index entries; resolve the links by native lookup, report unsupported traversal rather than fabricate edges. |

Generic execution example (pseudocode; use native operations and controlled writes):

```text
admit(source)                          # immediately retrievable
group = native_group(source.identity, source.version)
expose_missing_supported_access(group) # zero LLM calls
finding = enrich(target, delta, evidence) # accepted qualified intelligence only
refresh_affected_access(finding)       # no further intelligence touch
results = native_search(question)
return relevant(results, native_neighbors(results), evidence)
```

For example, a finding derived during investigation of one recipe about cooking temperature, time and moisture can be retrieved alongside a second recipe through shared lexical/proximity access and supported links. The second recipe is not automatically enriched, and applicability of the finding remains evidence-dependent. For a codebase, a discovered compatibility constraint may be similarly reused alongside other source files without adding unsupported dependency edges. Check actual retrieval from a previously untouched source, no repeated finding or touch increment on refresh, and successful reconstruction from retained accepted knowledge.

OmniGraph's native capabilities are documented in the [pinned upstream README](https://github.com/ModernRelay/omnigraph/blob/v0.15.0/README.md). Implementers must map the actual configured schema and stored queries, and validate against the running target; a documented mapping is not a runtime pass.

### Recipe E — Retrieval and optional MCP
1. Map supported native exact, structural, graph, lexical and compatible vector capabilities to the [public operations](../contracts/public-operations.md).
2. Reuse existing native endpoints or MCP tools if sufficient. Expose actual capabilities and permissions, not speculative wrappers. For an operational MCP, use the [target-specific MCP template](operational-mcp-template.md), including Codebase Memory MCP's outcome-oriented interface pattern, destination naming, shared CLI dispatch and reset/recovery semantics.
3. Return shared canonical IDs, evidence pointers and typed failures; resolve original evidence under current authorization.
4. Use native graph algorithms where available; the [graph contract](../methods/graph-contract.md) lists all twelve required operations and appropriate views. Exercise those operations using the same IDs and real edges; no mandatory NetworkX dependency. Declare and test a compatible deterministic vector profile for core certification (UKC-08); vector generation is not an admission prerequisite.

**Check your work:** retrieve one item by each supported route and compare ID/values; traverse observed edges, reject incompatible vector spaces and changed or inaccessible source reads. Check unsupported methods report failure. Applicable UKC-01, 02, 06, 08, 09, 10, 13, 14 and 20.

### Recipe F — Interchange, reconstruction and final verification
1. Map records to the pinned OKF representation using the capture reference; retain optional unknown extensions and actual native evidence.
2. Import without inference; preserve identities and known values.
3. Reconstruct disposable projections from original sources and accepted discoveries without repeating prior reasoning.
4. Execute the [conformance requirements](../conformance/requirements.md) against shared actual fixtures; publish commands, versions, inputs, expected/observed outputs and failures.

**Check your work:** compare round-trip original bytes, record IDs, fields and relationships; run reconstruction twice from the same evidence; verify advertised capabilities and parity only where actually tested. Applicable UKC-03, 10, 11, 12, 15, 17, 18, 19 and 20 as specified in the existing certification rules. Smoke tests alone do not establish certification.

### Recipe G — Target KP maintainer
1. Keep the objective practical: fast use and development of relevant knowledge, not a fully enriched corpus. Graph health is one maintenance activity. Use native integrity/constraint checks, version or change detection, graph/link queries, grouping coverage and ownership checks. Independently verify native outcomes against actual sources and records using the [available methods](../methods/README.md), including the appropriate graph, proximity and optional resonance checks. Return an inspectable audit without writes; unsupported is not healthy.
2. Within an explicitly authorized scope or repair policy, use native auto-fix for deterministic unambiguous defects, then independently verify the result. On explicit apply, reconcile or rebuild only attributed disposable derived data against source evidence and retained discoveries. Validate source currency; uncertain/stale findings remain unresolved, not silently relinked. Preserve unrelated records, gate baselines and learned-use state.
3. Coordinate [source change detection and rescan](../core/lifecycle.md#source-change-detection-and-rescan) through native event/change capabilities or explicit rescan; independently verify source currency. The watchdog is an optional trigger, not another required worker. Whole-source rescan is the default for a known write scope; no per-write cost comparison or agent-position investigation. A target-native incremental optimization is an explicit implementation-time choice, not a runtime decision. Invoke existing native transaction, rebuild, index maintenance, snapshot or reset primitives. Complete graph reset is a normal chosen operation; preserve durable originals and retained discoveries outside the reset. No compulsory branch staging, generic recovery service or LLM.
4. Verify native outcomes and report scope, incomplete work and unresolved evidence. Do not increment touches for routine maintenance. See [native maintenance](../core/lifecycle.md#native-maintenance) and the [runtime examples](../examples/native-lifecycle/README.md).

**Check your work:** audit without writes; induce a real missing derived relation or access value, verify explicit reconciliation restores it without rewriting accepted knowledge, independently validate native repair results, and exercise reset/rebuild and native failure. Distinguish legitimate isolated records from broken links. Check selected work can proceed without enriching unrelated records; periodic health inspection is not a full-corpus enrichment job. Applicable UKC-07, 10, 11, 16 and 20.

**Completion:** Each recipe records pass, fail, blocked or justified not-applicable with inspectable evidence. No independent implementer should need to reverse engineer a reference kit or search historical research to discover missing mandatory requirements.
