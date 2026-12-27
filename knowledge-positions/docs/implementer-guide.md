---
type: MarkdownDocument
title: "Implementer's cookbook"
---
<a id="12-implementers-cookbook"></a>

## Implementer's cookbook

Use the [SDF guide](../SDF/README.md) for navigation. The [First Law](../contracts/first-law.md), [complete capture reference](../contracts/common-record.md), [lifecycle](../core/lifecycle.md), [operations](../contracts/public-operations.md) and [conformance suite](../conformance/requirements.md) define correctness. This cookbook is assembly guidance, not a second specification.

UKC-xx identifies a [numbered conformance check](../conformance/requirements.md) for the common record contract. See the [shared glossary](../README.md#shared-glossary).

## Choose your recipe
You do not have to implement every component from scratch.

| Component or task | Open the recipe |
|---|---|
| Reuse or extend universal extraction | [A — Scanner](#recipe-a--universal-scanner) |
| Write native observations to a target | [B — Emitter](#recipe-b--target-emitter) |
| Create KP records | [C — Writer](#recipe-c--target-kp-writer) |
| Deterministically enrich access | [D — Enricher](#recipe-d--target-kp-enricher) |
| Expose retrieval or MCP | [E — Retrieval](#recipe-e--retrieval-and-optional-mcp) |
| Export, rebuild and verify | [F — Interchange and verification](#recipe-f--interchange-reconstruction-and-final-verification) |
| Audit, reconcile or reset knowledge | [G — Maintainer](#recipe-g--target-kp-maintainer) |

<a id="121-select-the-implementation-path"></a>

### Select the implementation path

The universal bundle shares Access, Parse, Emit and KP construction. For a new destination, assess its native capabilities and configure its persistence boundary, enrichment, maintenance and, where applicable, MCP integration; add implementation-specific code only for an established gap. See [Other destinations](../research/other/README.md). Standalone KP implementations need not implement native ingestion. Do not rebuild native operations or introduce wrappers solely to satisfy an implementation naming convention.

Record a coverage matrix for the target: requirement ID, actual native capability (with evidence), gap/custom work if needed, verification command, expected and observed result. A native capability satisfies a requirement only when verified; unsupported capabilities are reported honestly. Apply [SDF-NATIVE-01](../conformance/requirements.md#native-capability-preservation-sdf-native-01) at every applicable boundary: use native discovery/detection, identify any added restrictions and record their justification and boundary-test evidence. Do not turn format extensions, defaults or historical convenience limits into unsupported capability restrictions. See existing [adapters](../adapters/README.md), [language implementations](../languages/) and [source examples](../examples/source-mappings.md) for useful native approaches, not mandated dependencies.

<a id="122-sipoc-component-assembly"></a>

### SIPOC component assembly

SIPOC stands for suppliers, inputs, process, outputs and customers.

| Component | Supplier | Input | Process | Output | Customer |
|---|---|---|---|---|---|
| Universal scanner | Original source | Source bytes/metadata | Native parse | Complete supplied parser observations | Emitter |
| Shared emitter | Scanner | Native observations | Lossless emission | Complete emitted observations | KP Writer |
| Shared KP construction / selected native write | All applicable emitters | Complete emitted observations | Deterministic OKF-compatible construction and native admission | Acknowledged Touch-0 logical records | Enricher and retrieval consumers |
| Target KP enricher | Destination and evidence | KP records, preserved observations | Native deterministic access enrichment; touch 1 only on initial accepted delta | Evidence-backed location, relation and proximity values | Knowledge consumers |
| Target KP maintainer | Destination, sources and retained discoveries | Native records, derived access and evidence | Native audit, reconcile, reset/rebuild | Health and explicit maintenance results | Operators and knowledge consumers |
| Optional target MCP | Consumer and native target | Request plus authorized capabilities | Invoke supported native operations | Honest native results/errors | Agents and applications |

Emission is a logical information boundary; KP construction may occur in memory or lossless streams before native acknowledgement. Enrichment and maintenance operate independently after Touch 0; MCP is an application interface, not another ingestion stage. Independent sources can progress concurrently through the same path.

### Recipe A — Universal scanner
1. Choose an established native parser appropriate to the input and record its version and coordinate basis.
2. Preserve all actual outputs, including arbitrary fields, diagnostics, ordering and partial outputs. Avoid target-specific mappings or dependencies.
3. Expose native observations to emitters using the existing boundary.

**Check your work:** compare a real parser invocation with scanner output field-by-field; include malformed input, Unicode and large input. Assert no missing native values and no target dependency. See UKC-19 and the [native ingestion contract](../contracts/native-ingestion.md).

<a id="recipe-b--target-emitter"></a>

### Recipe B — Shared emitter
1. Reuse the bundle's lossless observation interface. Native destination write/batch facilities, constraints and supported types govern the persistence boundary, not what is emitted.
2. Serialize every supplied property without filtering; retain unrepresentable native fields losslessly rather than substituting inferred values.
3. Hand all emitted observations to the KP Writer without a compulsory intermediate write. The KP Writer acknowledges only native success; follow native retry semantics and report unresolved failure.

**Check your work:** outside the runtime path, compare actual scanner input with stored native output, including types, diagnostic fields, ordering and oversized payloads. Measure wall time, bytes and failed writes. No extra acknowledgement or read-back stage is introduced in production. See [native ingestion](../contracts/native-ingestion.md) and applicable UKC-19 fidelity checks.

**Operational handoff:** the emitter supplies complete observations. The KP Writer consumes all emitted results, constructs in memory or lossless streams, writes one logical representation and makes each acknowledged Touch-0 record available to retrieval consumers immediately. Recipe D (enrichment) is independent and is not required to complete Recipe C or begin retrieval.

<a id="recipe-c--target-kp-writer"></a>

### Recipe C — Shared KP construction and native write
1. Reuse the shared construction from all emitted native observations and the reader crosswalk; no intermediate storage required. Select the native write through the destination configuration.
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

The selection order is **enumerate applicable KP positions → identify useful missing access → select a supported native method → map to the existing OKF-compatible record**. The following examples show the representation seam explicitly. Each row can use multiple positions for the same identity; native links alone are not the scope of enrichment. The complete method crosswalk is authoritative, not the examples below.

| Target | Native linking/grouping seam | Native discovery seam | KP / OKF-compatible representation and selection examples |
|---|---|---|---|
| OmniGraph | Keyed KnowledgeItem, qualified Relationship edges, source/version grouping, native hierarchy if available | BM25, nearest, RRF, native incoming/outgoing graph traversal, typed filters | Location: source/version, spans, within-path and group membership; relation: qualified edges mapped to x-ukc.relations; proximity: compatible vectors, indexed terms and applicable typed properties. One finding KnowledgeItem with its evidence and applicable positions; no duplicate record for each method. |
| LadybugDB or another property graph | Existing node keys, group paths and relationship types | Native pattern matching, aggregation and supported lexical/vector retrieval | Same location, relation and proximity contract; map to native properties, edges and supported indexes. |
| SQLite or other relational store | Source/version keys, foreign keys and joins | Ordered/grouped queries, full-text index where available, typed comparisons | Location: coordinates and source group key; relation: qualified relationship rows keyed by canonical IDs; proximity: lexical or other supported access over the same records; one finding row. |
| Obsidian / Wiki | Native wikilinks, backlinks, source document and heading anchors | Native search, properties, graph and available deterministic extraction/matching | OKF concept and x-ukc extension where applicable; location: document/heading anchors and group membership; relation: native references with qualification where supported, not every link needs a typed predicate; proximity: lexical/fuzzy terms or compatible available vectors. One independently useful finding note. |
| Vector-capable or document store | Native document IDs, reference metadata and filtered grouping | Similarity, filtering, indexed text and supported lookups | Same ID, source coordinates, qualified reference IDs and compatible proximity spaces; resolve references natively; do not claim unsupported graph traversal. |

For all targets use native source grouping or one addressable overview only if missing and useful. Preserve one accepted finding and its evidence independently of the disposable projection. Optional resonance uses separately observed activity and the same canonical identity, never generated by this selection process.

Generic execution example (pseudocode; use native operations and controlled writes):

```text
admit(source)                          # immediately retrievable
group = native_group(source.identity, source.version)
for position in applicable_KP_positions(group):
    expose_missing_supported_access(position, native_capabilities) # zero LLM calls
finding = enrich(target, delta, evidence) # accepted qualified intelligence only
for position in applicable_KP_positions(finding):
    refresh_affected_access(position, native_capabilities) # no further touch
results = native_search(question)
return relevant(results, supported_native_expansion(results), evidence)
```

For example, a finding derived during investigation of one recipe about cooking temperature, time and moisture can be retrieved alongside a second recipe through shared lexical/proximity access and supported links. The second recipe is not automatically enriched, and applicability of the finding remains evidence-dependent. For a codebase, a discovered compatibility constraint may be similarly reused alongside other source files without adding unsupported dependency edges. Check actual retrieval from a previously untouched source, no repeated finding or touch increment on refresh, and successful reconstruction from retained accepted knowledge.

OmniGraph's native capabilities are documented in the [pinned upstream README](https://github.com/ModernRelay/omnigraph/blob/v0.15.0/README.md). Implementers must map the actual configured schema and stored queries, and validate against the running target; a documented mapping is not a runtime pass.

### Recipe E — Retrieval and optional MCP
1. Map supported native exact, structural, graph, lexical and compatible vector capabilities to the [public operations](../contracts/public-operations.md).
2. Reuse existing native endpoints if sufficient. An SDF MCP MUST implement the [normative public MCP contract](../contracts/mcp-operations.md), including framework identity, canonical operation names, common request/result shapes and availability. The [target-specific MCP template](operational-mcp-template.md) is assembly guidance, not a competing contract. Delegate native capabilities through the canonical boundary; no duplicate native retrieval engine.
3. Return shared canonical IDs, evidence pointers and typed failures; resolve original evidence under current authorization. Expose deterministic answers through the public answer operation: return real scoped computation and coverage, not an LLM answer, truncated count or guessed fact. Use target-native aggregation, lookup or traversal as applicable.
4. Use native graph algorithms where available; the [graph contract](../methods/graph-contract.md) lists all twelve required operations (distinct from the twelve core relationship types) and appropriate views. Exercise those operations using the same IDs and real edges; no mandatory NetworkX dependency. Declare and test a compatible deterministic vector profile for core certification (UKC-08); vector generation is not an admission prerequisite.

**Check your work:** retrieve one item by each supported route and compare ID/values; traverse observed edges, reject incompatible vector spaces and changed or inaccessible source reads. Check unsupported methods report failure. Test an answer at touch 0 before background enrichment completes, including a complete count larger than the retrieval limit, an empty result and an unsupported method. Applicable UKC-01, 02, 05, 06, 08, 09, 10, 13, 14 and 20; for MCP also SDF-ID-01 and SDF-MCP-01.

### Recipe F — Interchange, reconstruction and final verification
1. Map records to the pinned OKF representation using the capture reference; retain optional unknown extensions and actual native evidence.
2. Import without inference; preserve identities and known values.
3. Reconstruct disposable projections from original sources and accepted discoveries without repeating prior reasoning.
4. Execute the [conformance requirements](../conformance/requirements.md) against shared actual fixtures; publish commands, versions, inputs, expected/observed outputs and failures.

**Check your work:** compare round-trip original bytes, record IDs, fields and relationships; run reconstruction twice from the same evidence; verify advertised capabilities and parity only where actually tested. Applicable UKC-03, 10, 11, 12, 15, 17, 18, 19 and 20 as specified in the existing certification rules. Smoke tests alone do not establish certification.

### Recipe G — Target KP maintainer

For automatic Refresh, discover the actual target's native maintenance trigger/checkpoint/maintenance lifecycle first. Reuse a supported trigger and native operation; if there is no suitable hook, agree a cadence with the user and use the existing owner/scheduler. Make the same routine callable on demand. No new LLM dispatch or separate scheduler/owner merely to implement the contract.
1. Keep the objective practical: fast use and development of relevant knowledge, not a fully enriched corpus. Graph health is one maintenance activity. Use native integrity/constraint checks, version or change detection, graph/link queries, grouping coverage and ownership checks. Independently verify native outcomes against actual sources and records using the [available methods](../methods/README.md), including the appropriate graph, proximity and optional resonance checks. Return an inspectable audit without writes; unsupported is not healthy.
2. Within an explicitly authorized scope or repair policy, use native auto-fix for deterministic unambiguous defects, then independently verify the result. On explicit apply, reconcile or rebuild only attributed disposable derived data against source evidence and retained discoveries. Validate source currency; uncertain/stale findings remain unresolved, not silently relinked. Preserve unrelated records, gate baselines and learned-use state.
3. Coordinate [source change detection and rescan](../core/lifecycle.md#source-change-detection-and-rescan) through native event/change capabilities or explicit rescan; independently verify source currency. The watchdog is an optional trigger, not another required worker. Whole-source rescan is the default for a known write scope; no per-write cost comparison or agent-position investigation. A target-native incremental optimization is an explicit implementation-time choice, not a runtime decision. Invoke existing native transaction, rebuild, index maintenance, snapshot or reset primitives. Complete graph reset is a normal chosen operation; preserve durable originals and retained discoveries outside the reset. No compulsory branch staging, generic recovery service or LLM.
4. Verify native outcomes and report scope, incomplete work and unresolved evidence. Do not increment touches for routine maintenance. See [native maintenance](../core/lifecycle.md#native-maintenance) and the [runtime examples](../examples/native-lifecycle/README.md).

**Check your work:** audit without writes; induce a real missing derived relation or access value, verify explicit reconciliation restores it without rewriting accepted knowledge, independently validate native repair results, and exercise reset/rebuild and native failure. Distinguish legitimate isolated records from broken links. Check selected work can proceed without enriching unrelated records; periodic health inspection is not a full-corpus enrichment job. Applicable UKC-07, 10, 11, 16 and 20.

**Completion:** Each recipe records pass, fail, blocked or justified not-applicable with inspectable evidence. No independent implementer should need to reverse engineer a reference kit or search historical research to discover missing mandatory requirements.

## Package, install and update

Ship an installable release and one installer/updater following [SDF-INSTALL-01](../conformance/install-update-checklist.md). Reuse the native service and existing paths. For a compatible update: stop, copy, refresh required skills/configuration, restart and verify. Do not rebuild the database unless the actual compatibility boundary requires it.
