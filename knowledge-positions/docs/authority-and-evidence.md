---
type: MarkdownDocument
title: "1. Purpose, sources of authority and normative language"
---
## 1. Purpose, sources of authority and normative language

UKC is the language-independent record and operation contract within the Knowledge Positions SDF. The [whole-framework specification index](../unified-knowledge-context.md#contract-sections), [SDF release](../SDF/README.md) and [normative MCP contract](../contracts/mcp-operations.md) distinguish framework authority, implementation guidance and experimental evidence. Python, Rust, TypeScript, JavaScript, Java, Go, C/C++, C#, Swift, WASM or any other executable environment can implement it. A language, database, parser, framework, network service, model provider or UI is never an intrinsic requirement.

**MUST**, **MUST NOT**, **SHOULD** and **MAY** are normative. The first law and all Core requirements are mandatory. Advertised optional functions must pass their relevant conformance tests. Unsupported features must be reported, not faked.

The [SDF guide](../SDF/README.md) is the starting point. The linked UKC contracts own normative requirements; the following sources provide research evidence, optional profiles or the external interchange standard. Read them when needed, not as a prerequisite for building a kit:
- [Canonical JITK paper](../research/paper.md): origin, principle and the original cold-context GPS experiment.
- [Knowledge Asset Evolution v1.6.5](../Knowledge-Asset-Evolution-Spec-v1.6.5.md): portable OKF-compatible ownership, lifecycle, schema governance and durable events, when those profiles are selected.
- [Knowledge Graph Relationships and Enrichment](../Knowledge_Graph_Relationships_and_Enrichment.md): observed versus qualified discovered relations and provenance.
- [OpenKC architecture](https://github.com/l00p3rl00p/quatrus-scratchpad/blob/main/experiments/openkc-ast-okf-yanp/ARCHITECTURE.md), [deterministic mapping](https://github.com/l00p3rl00p/quatrus-scratchpad/blob/main/experiments/openkc-ast-okf-yanp/MAPPING.md), [working code](https://github.com/l00p3rl00p/quatrus-scratchpad/blob/main/experiments/openkc-ast-okf-yanp/openkc_etl.py), [proof](https://github.com/l00p3rl00p/quatrus-scratchpad/blob/main/experiments/openkc-ast-okf-yanp/EVIDENCE.md).
- [Original GPS experiment and replay](../research/EXPERIMENT.md).
- [Official upstream OKF specification](https://github.com/open-knowledge-format/open-knowledge-format/blob/527e81aff55992be21507e97004286789126f88c/SPEC.md). This is the current upstream **OKF v0.3** specification; the previous GoogleCloudPlatform repository contains deprecated v0.2. UKC keys are **producer-defined extensions**, not fields standardized by OKF itself.

The OpenKC experiment proved source-preserving AST–OKF round trips and observed syntax graph edges. The original GPS experiment documented a fresh investigator following imperfect lookup leads and graph relationships to four precise source passages from a source withheld from the model. They establish the mechanism in real, bounded tests—not universal parser/vector or large-corpus performance. New claims require executable evidence.

**Durability principle:** original sources and accepted evidence-backed intellectual discoveries survive. Indexes, graph databases, vectors and caches are projections and can be reconstructed. Losing a derived database must not require reproducing an earlier intelligence's reasoning when its accepted discoveries were already preserved.

### 1.0 Native Capability Preservation (SDF-NATIVE-01)

An SDF implementation **MUST NOT impose arbitrary restrictions on capabilities supported by its underlying native components.** This applies across the entire implementation, including extraction, emission, storage, writing, enrichment, maintenance, recovery, retrieval, interoperability, services and operational interfaces.

**Definition — capability:** an established means of achieving an outcome, including software, software libraries, frameworks, methodologies, applications, algorithm implementations, services, native storage engines and other existing means. Examples include AST parsing, graph traversal, fuzzy matching, vector similarity and positional lookup.

**Reuse obligation:** If an established means exists, seek to configure, reuse and compose that means rather than recode or reinvent it.  Do not design, write, execute or use custom substitutes for functionality already provided by established software, software libraries, frameworks, methodologies, applications, algorithm implementations, services, native storage engines or other existing means that satisfy the required behavior. Preserve accumulated engineering knowledge unless compelling evidence justifies replacement; preserve useful outcomes and lessons, not necessarily the original code. Apply this obligation across Phase 1 and all subsequent phases.

**Generic conformance is technology-independent, not implementation-independent of native technology.** The SDF specifies the required knowledge behavior independently of the storage engine, language or library that fulfills it. An implementation is not required to be portable internally, to use a lowest-common-denominator abstraction, or to defer ordinary native functionality until a later phase.

- **Phase 1 — use ordinary native capabilities to establish generic SDF conformance.** Where the selected storage engine already supplies applicable functionality that fulfills the required behavior, the implementation MUST use that functionality rather than execute, use or write a generic substitute for it. Native storage, identity constraints, relationship handling, indexing, filtering, grouping, retrieval, transaction management and other applicable native operations are entirely appropriate in Phase 1. The implementation MUST NOT hobble, disable or artificially constrain the target's relevant native capabilities in the name of genericity or portability. Such restriction is neither required nor approved by the SDF. Compose complementary native and external algorithms when they contribute distinct useful capabilities or outcomes; do not equate overlap of purpose with equivalence of behavior. Supply only the additional mapping, evidence, lifecycle, authorization or other behavior genuinely required by the SDF or by a demonstrated capability gap.
- **Phase 2 — deliberate target specialization and optimization.** Avoid premature or excessive optimization in Phase 1; first establish the required functional behavior using the selected target's ordinary capabilities. Defer deeper target-specific performance tuning and specialization to Phase 2. Ordinary native use, necessary correctness fixes and proportionate resource management are not premature optimization and MUST NOT be deferred merely because they are target-specific. Preserve existing useful native specializations rather than regress to a generic substitute. All three phases remain subject to the same applicable SDF requirements, including the safeguards below.
- **Phase 3 — applying intelligence and orchestration.** Apply knowledge and intelligence to real work through the intended consumer. Reuse the applicable Phase 1 and Phase 2 checks in the [mandatory register](../conformance/README.md#mandatory-checklist-register).

**Implementation phases are overlapping emphases.** The [SDF phase definitions](../SDF/README.md#implementation-phases) govern. Orchestration supports all three phases. Functional realization, optimization and actual use may inform one another; the phases do not establish rigid sequential gates or add conformance obligations. Avoid unnecessary optimization, but do not delay useful orchestration solely because a phase is incomplete. See [Orchestration using JITK](jitk-orchestration.md).

**Same framework requirement, different native execution.** Choosing the target's ordinary native mechanism to realize a required capability is Phase 1 implementation, not Phase 2 optimization. For independent knowledge domains, a Ladybug implementation may use separate database files, whereas an OmniGraph implementation may use independently scoped native graphs or another native boundary that demonstrably satisfies the same domain contract. The requirement is independent scope and lifecycle, not a prescribed number of databases or a shared physical layout. Do not emulate the Ladybug design in OmniGraph or impose the OmniGraph design on Ladybug. A graph branch, slice or schema grouping qualifies only if its actual scope, authorization and independent maintenance/recovery behavior satisfy the required boundary; a visual separation alone is not sufficient.

**Distinguish initial realization from replacement for optimization.** Using a native vector or graph facility to provide the required behavior in a new implementation is ordinary Phase 1 work. Replacing an established, conforming vector or graph method (for example, NetworkX) with a target-native alternative solely to improve speed, memory use or operational efficiency is deliberate Phase 2 optimization, not a requirement of Phase 1 installation. Do not force that replacement, remove independently useful methods or reopen settled component choices merely because the target offers overlapping functionality. Correct actual nonconformance or unnecessary generic emulation in Phase 1. Evaluate equivalence and complementary value rather than requiring all targets to execute the same algorithms in the same way.

- **Discover and preserve native capability.** Use the actual component's supported detection, negotiation, configuration and capability discovery where available. Do not reject an otherwise valid input, operation or result simply because it is absent from an implementation-maintained list or because a default is convenient.
- **Do not unnecessarily duplicate or narrow native behavior.** Avoid redundant allowlists, hard-coded limits, validation, serialization, transformations or substitute implementations that unnecessarily reduce native capability. Retain the required SDF contracts and canonical identity.
- **Justify every additional restriction.** Security, authorization, integrity, compatibility, resource protection and other genuine operational constraints remain mandatory where applicable. A restriction imposed by the implementation MUST have a documented purpose, scope and evidence-based justification proportionate to that need. Prefer native controls, bounded continuation, streaming, batching or explicit configuration where they preserve the required behavior. A justified limit is not an arbitrary limit.
- **Distinguish limitations honestly.** Identify the actual component/version/configuration limitation separately from an implementation-imposed restriction or integration gap. Required behavior remains required; relevant supported native capabilities MUST NOT be silently suppressed. This rule does not require every optional or unrelated native API to become a public operation, or bypass authorization, evidence, lifecycle or resource safeguards.
- **Verify through execution.** Demonstrate actual native capability and the corresponding implementation path on representative inputs and boundary conditions. A dependency's documentation, capability advertisement or an uncompiled change alone is insufficient. Report blocked or unverified behavior honestly.

The implementation exposes native capability in service of the SDF rather than artificially reducing it. Apply the [mandatory Native Capability Preservation check](../conformance/requirements.md#native-capability-preservation-sdf-native-01) to every implementation and applicable component boundary.

### 1.0a Development reconciliation and cumulative intellectual growth (SDF-RECON-01)

The Software Development Framework (SDF) defines minimum acceptable outcomes, not a single implementation. Multiple implementations may satisfy the same requirement through different native capabilities, algorithms or architectural choices. Conformance alone does not establish equivalence in capability, efficiency, reliability or accumulated knowledge.

When reconciling branches, pull requests, competing implementations or successive revisions, the SDF is the minimum and cumulative intellectual growth MUST be preserved. The reconciler MUST recover the problem each change addressed, its governing requirements, relevant research, engineering decisions, lessons learned, tests and observed outcomes before deciding what to retain. Compare the actual code and evidence against that knowledge, not merely against the competing implementation, its author's explanation, commit chronology or the reviewer's preferred design. Do not invent a third design to resolve a disagreement already answered by established knowledge.

The reconciler MUST retain the useful, compatible capabilities and established improvements across the alternatives, not necessarily the union of their code. An alternative may be adopted, combined, superseded or rejected on the strength of the requirements and evidence. The reconciler MUST preserve the reasoning, discoveries, evidence, limitations and applicable lessons, including those of alternatives whose code is not retained. Do not confuse preservation of intellectual growth with preserving obsolete implementations, duplicating mechanisms or retaining a demonstrated defect. Distinguish a demonstrated regression from an intentional trade-off, a new capability, an unverified hypothesis or an outstanding requirement. Apply existing knowledge where it resolves a disagreement; otherwise identify the actual unresolved question and obtain proportionate evidence.

Reconciliation is cumulative development: neither a merge without textual conflicts nor minimum SDF conformance alone establishes that useful intellectual growth has survived. Verify preservation of the applicable capabilities and engineering improvements through the existing evidence and conformance process, with targeted verification for affected behavior. Report remaining uncertainty explicitly.

This is a mandatory development-process requirement, not a new runtime operation, prescribed implementation or separate release gate. Verify it through the existing reconciliation evidence and affected conformance checks.

### 1.1 Verification against the actual experiments — executable evidence

**The SDK rule comes from real code, not an analogy. These are two complementary tests, with different proven boundaries.**

**Experiment A — Scratchpad OpenKC: copy existing values into OKF beside the original source.** In [openkc_etl.py](https://github.com/l00p3rl00p/quatrus-scratchpad/blob/main/experiments/openkc-ast-okf-yanp/openkc_etl.py), the CommonMark parser supplies a real AST containing source path, original byte digest, original source bytes, and complete token fields. The actual mapping is:

~~~python
def ast_to_okf(ast):
    meta=dict(type='MarkdownDocument',
              openkc_id='repo:barely-passable-ai-stuff/'+ast['path'],
              openkc_source_sha256=ast['source_sha256'],
              openkc_ast=ast)
    title=heading(ast)
    if title: meta['title']=title
    return note(meta,base64.b64decode(ast['source_base64']).decode('utf-8'))
~~~

**The decisive copy is the assignment openkc_ast=ast.** The entire *already existing* AST is preserved as one metadata value while the note body retains the original source. There is no LLM semantic interpretation. The source title is copied from an actual heading **only when present**.

The reverse path verifies both original bytes and exact re-parsed AST:

~~~python
ast=meta['openkc_ast']
assert base64.b64decode(ast['source_base64'])==body.encode()
assert sha(body.encode())==ast['source_sha256']
assert ast_from_bytes(body.encode(),ast['path'])==ast
~~~

See the [original exact field mapping](https://github.com/l00p3rl00p/quatrus-scratchpad/blob/main/experiments/openkc-ast-okf-yanp/MAPPING.md). The tested path was AST → OKF → YANP → OKF → AST; it recovered the same AST and original bytes. Projection-only YANP metadata was identified separately from source facts.

**The Scratchpad graph used the same identity and facts.** The actual [ladybug_load.py](https://github.com/l00p3rl00p/quatrus-scratchpad/blob/main/experiments/openkc-ast-okf-yanp/ladybug_load.py) writes one KnowledgeAsset, under a document ID, carrying adjacent AST, OKF and YANP:

~~~python
connection.execute(
    'CREATE (:KnowledgeAsset {id:$id,path:$path,sha256:$sha,ast_json:$ast,okf_markdown:$okf,yanp_markdown:$yanp})',
    {'id':document,'path':source_path,'sha':item['sha256'],
     'ast':json.dumps(ast,ensure_ascii=False),'okf':okf,'yanp':yanp})
~~~

The loader walks real AST tokens and emits HAS_ROOT or AST_CHILD based on *existing parent/child structure*. Populating graph edge tables is **deterministic indexing of recorded values**, not an inferred semantic transformation. The [actual evidence](https://github.com/l00p3rl00p/quatrus-scratchpad/blob/main/experiments/openkc-ast-okf-yanp/EVIDENCE.md) establishes **5 source assets, 1,597 AST nodes, 903 root edges, 694 child edges**, with a successful durable reopen. A later live read-only Cypher workflow executed 12 queries and returned 77 matches.

**Experiment B — original GPS: multiple retrieval methods use the same knowledge ID.** The published [gps.py](https://github.com/l00p3rl00p/barely-passable-ai-stuff/blob/main/knowledge-positions/examples/gps/gps.py) admits each source passage once, with its original source version and exact byte position, then uses the returned identity for sequence edges and the lexical-search reference table:

~~~python
n=k.add(source.name,text,version=version,
        position={'start_byte':offset,'end_byte':end},kind='passage')
if prev: k.link(prev,n,'next_passage')
db.execute('INSERT INTO refs VALUES (?, ?)',(row,n))
~~~

The two search paths both return knowledge IDs; neither converts one method into another:

~~~python
print(json.dumps({'exact':[x[0] for x in exact],
                  'vector':k.search(a.value)},indent=2))
~~~

Original source retrieval operates on the same node and recorded span:

~~~python
d=k.graph.nodes[n]
p=d['position']
b=raw[p['start_byte']:p['end_byte']]
~~~

The real read function additionally verifies the original source version and span content hash. The [preserved GPS replay](../research/EXPERIMENT.md) verified **28 nodes, 42 edges (27 sequence, 15 lexical-shared-term), four requested source passages and exact source-backed reads**. Its hash-based vector offered cheap imperfect leads rather than new facts.

**What the experiments prove together, and what they do not:** Scratchpad proved **literal source/AST/OKF preservation, deterministic structural graph projection and verified retrieval**; it did not prove a complete vector SDK over OKF. GPS proved **same-ID lexical/vector/graph/source navigation**; it did not use OKF. The Tree-sitter-only proof independently parsed the same source corpus but was not a tested bridge from Tree-sitter to all these methods. This SDK specifies their **combined language-neutral invariant**, which still requires unified conformance testing before claiming the entire UKC/1 SDK is implemented.

**Normative interpretation:** Preserve each already-known native value **once**, directly alongside the original information in the common OKF-compatible record; deterministically materialize indexes or graph edge rows from that same record if a chosen search engine requires them. Do **not** convert an AST into a different knowledge graph interpretation, then convert that into vector knowledge. **Physical indexing is allowed; separate interpretations and method-to-method conversion are forbidden.** Unknown facts remain unknown. Any separately computed new value retains its origin and same record identity.

### 1.2 Woburn GPS characterization — actual original code, not a hypothetical example

The following literal Woburn fixture is reproduced inline. The original [Woburn fixture](../conformance/fixtures/woburn-gps.md) has been recovered byte-for-byte from historical SDK tip `66f22a3`:

~~~markdown
# Woburn, Massachusetts
- Postal code: 01801
- Latitude (illustrative city point): 42.479261
- Longitude (illustrative city point): -71.152278
~~~

The coordinates identify **an illustrative point**, not an exact universal location of the entire city. An earlier characterization used the original Scratchpad `openkc_etl.py` functions (`ast_from_bytes`, `ast_to_okf`, `split_note`, `okf_to_ast`), not a substitute translation. Its original [GPS probe](../conformance/probes/original_openkc_gps_probe.py) has been recovered byte-for-byte. Reproduction requires the unchanged original Scratchpad code; restoration itself does not establish a new execution result.

**Characterization observed with the same original functions:**
- Original source bytes preserved: **PASS**.
- Parsed AST exact round trip: **PASS**.
- Literal city, postal code and latitude/longitude retained in the source body and AST content: **PASS**.
- Separate first-class OKF metadata fields for postal_code, latitude, longitude: **NOT PRESENT**. The original metadata keys are type, openkc_id, openkc_source_sha256, openkc_ast and title.

The original code did exactly what the early proof promised: **losslessly preserved the already parsed source inside an OKF-compatible note**. It did **not** provide the additional field-level deterministic crosswalk from Markdown list labels to named geographic values. That absent mapping is a **real implementation gap**, not evidence that the preserved source knowledge is missing and not a reason to introduce a semantic LLM extraction pass.

**Normative UKC implication:** For a recognized source format or explicitly supported field convention, a deterministic adapter MUST expose the source's **existing labeled values** as named fields in the same common record, while keeping the original unchanged. For this fixture, an adapter advertising the convention must expose:
- Woburn, Massachusetts as the exact observed place label.
- 01801 as the literal observed postal-code string (retain the leading-zero rule for postal values generally).
- 42.479261 and -71.152278 as the declared observed coordinate values, explicitly typed and labeled as an illustrative point.

Those are **not three different knowledge records**, and copying these fields is **not** an AST→graph→vector conversion. The already observed values sit beside the source, and geographic/structural/graph/lexical consumers may use them directly if applicable. An adapter that does not recognize the field convention MUST report it unsupported rather than pretend it produced a complete named-value crosswalk.

**Reproduction status:** The restored probe documents its invocation with `--openkc-script` pointing to the unchanged original Scratchpad `openkc_etl.py`; `--require-field-crosswalk` checks the stronger mapping and is expected to fail on the historical original. The results above remain historical characterization claims, not current executable proof.

Do **not** report this characterization as a completed UKC SDK conformance run. It identifies the missing SDK behavior with an actual original implementation and a new literal source fixture. A future implementation must pass a separate assertion that its declared field adapter writes and retrieves those labeled values from the same common record, not merely from a reparse of the raw source.

