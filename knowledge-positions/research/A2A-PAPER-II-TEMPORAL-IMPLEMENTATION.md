# A2A working note — Paper II temporal computation and future SDF implementation

**Date:** 2026-12-03  
**Status:** Agent-to-agent design and execution proposal; not settled SDF requirements, not a release change.  
**Intended readers:** Intelligences developing JITK Paper II and its experimental implementation.  
**Authority:** The author directs the investigation. [Paper II](paper-2.md) is the current research manuscript; the [SDF](../SDF/README.md) and its referenced contracts remain the normative implementation authority. This note is a proposal, not a replacement for either. Read the actual latest versions before executing.

## 1. The practical problem that emerged

Two independent conversations contributed to Paper II: one investigated mathematical composition over existing Knowledge Positions (KPs), and the other investigated temporal graphs, graph differencing and lineage/main-path analysis. The combined insight is not simply that it is possible to reconstruct the history of an idea. It is that knowing how the idea evolved may enable better present-day work.

Consider a mission-alignment review. An intelligence can compare an application's current code with its current mission and roadmap, but it may incorrectly classify an older implementation as a mistake without knowing what the operative requirement was when the code was written.

**Was the application always off mission, or did the mission evolve after the implementation was written?**

An LLM could investigate this by reading original versioned evidence. A graph can assist by locating relationships, changes, candidate paths and earlier decisions without asking the LLM to reconstruct every history from scratch. It should make evidence and alternatives available; it must not decide author intent, automatically enforce a mission, or manufacture causal explanations.

There is another transfer from the mathematical experiments: content that is redundant for factual retrieval may be material to temporal analysis. An identical proposition in two versions can represent persistence, independent reuse, rediscovery or a repeated quotation. Only observed intervening states and evidence justify classifying its history. Retain distinct occurrence, source version, span and relationship data even if a temporary factual-answer view groups the identical text. The earlier AST query echoes, which were noise when answering a source-code question, may be evidence in a subsequent investigation of retrieval failures.

## 2. Architectural decision to investigate first

Treat temporal computation as an optional **read-time capability over existing descriptions and source history**, not a new universal storage type, event capture service, ingestion stage, permanent historical graph, compulsory time index or new touch.

Use the current contracts:
- [Common record](../contracts/common-record.md): one canonical knowledge identity, actual observed coordinates, values, native metadata and qualified relations.
- [Lifecycle](../core/lifecycle.md): Touch 0 provides immediate access; Touch 1 may add useful deterministic derived access; reads and computations consume no touches. Touch 2/3 remain optional by-products of work.
- [Native ingestion](../contracts/native-ingestion.md): preserve observed source-native structure. Do not force parsers to infer temporal meaning.
- [MCP operations](../contracts/mcp-operations.md): application consumers may select and compose native capabilities. Keep one capability discovery/interface rather than a tool per formula.
- [Retrieval](../methods/retrieval.md) and [proximity](../methods/proximity.md): methods are independent and compatible profiles are declared; scores are leads rather than facts.

Use actual source/version identifiers, commit parent relationships, timestamps with known meaning, and already observed or accepted evidence-backed relations. A Git commit hash is a version identifier; a commit date is not automatically the time an idea became valid. A Git ancestry edge is not automatically proof of conceptual influence. Distinguish version/ancestry order, observed-at time, and stated effective time where available. Missing time or validity is unknown, not an invented interval.

Construct ephemeral comparable working sets from those inputs. A consumer may ask for a selected state, differences, a lineage path, recurrence, neighboring branches or an evidence-backed outline. It may also compute these locally by itself, without an MCP tool or an LLM. There is no mandatory operation order.

**Where the math runs:** native graph/SQL/vector functions when the store supports them, otherwise a small deterministic application-side computation over authorized structured inputs. No dependence on Ladybug-specific schemas or Python for the specification. The native reader/emitter/writer should only change if a verified requirement cannot be satisfied by existing source evidence and capabilities. Evaluate that gap instead of inventing fields in advance.

## 3. Proposed portable computation contract (research, not new API)

Reuse the existing native/caller-side working-set seam. A research implementation can be a small pure component taking structured input and returning a structured result. No new public MCP tools are proposed. A future SDF capability may describe these operations if testing establishes value.

**Inputs:** explicitly selected authorized scope(s), canonical KP IDs and source/version/span/evidence receipts, available observed or accepted relations with provenance, optional state/branch selectors and timestamp constraints, method/parameters, maximum work/results, known coverage. For a cross-version comparison the source-to-source identity correspondence must be evidence-backed or explicitly unresolved; do not merge KPs from different versions or domains. Use distinct native-authority identities.

**Independent available operations:**

| Computation | Result |
|---|---|
| State selection | KPs and relations observed for an authorized selected version or bounded effective-time state. |
| State/graph difference | Added, removed, retained, changed and unknown coverage, with evidence on both sides. |
| Recurrence/candidate correspondence | Return of a prior representation, or provisional similarity/mapping with intervening-state coverage. |
| Lineage/traversal | Verified ancestral and descendant paths; branch points and unresolved links; native path semantics declared. |
| Main-path analysis | Candidate high-weight paths over an evidence-backed DAG, with alternate branches; only valid on suitable graph projections. |
| Cross-state mission comparison | Evidence-backed candidate associations between versions of requirements/decisions, implementation and acceptance evidence. |

**Outputs:** typed state and relationship references, original IDs and version/span routes, raw differences and computed path/score measures, operation configuration, evidence qualification, coverage/unknowns, missing/unsupported operations, and bounded continuation where applicable. No calculated association becomes an observed relationship or accepted enrichment by default. Preserve all original occurrences. No obligatory persistence; rederive from sources when useful.

The meaningful output for a mission investigation is a compact explanation scaffold: mission states, implementation states, relevant tests and decisions, mismatches and their evidence, chronology/lineage, and explicitly unresolved history. An intelligence can reason across it and choose its next inquiry. A deterministic graph output can establish recorded data and relationships, not the complete semantics of a mission statement, product intent or historical causality.

## 4. Execution plan

### Stage A — inventory and establish actual starting evidence

Read the latest Paper II section 7.1 and earlier experimental results. Reuse their existing six-date, 30-commit path comparison and relation-coverage observations without recharacterizing them as full temporal conformance. Inspect native capabilities and the current SDF; determine which graph/working-set operations operate on real supported relationships and which observations are merely source history. Use `jitk-knowledge` for relevant engineering source evidence and the dedicated agent-to-agent domain for this note, not as a duplicate code or fact store.

Choose one bounded, actual case using approved original source versions. A suitable first case is the JITK lifecycle/touch-policy evolution with the Git-authored mission/specification and actual implementation histories. Prefer a second repository mission-alignment case where the relevant versions are available and authorized, and a held-out non-code idea-evolution case if useful. Do not assume old chats or historical code are accessible; account for gaps. Freeze exact baseline revisions and source evidence.

### Stage B — implement the minimum deterministic research computation

1. Build version-addressed evidence working sets using actual native retrieval and original source resolution. Obtain Git ancestry and exact file versions from the authorized source provider as needed; distinguish them from pre-existing KP edges.
2. Assemble a temporary graph of verified occurrence identities and qualified relationships. Derive comparable selections through verified correspondences. Compute set differences on nodes, relations and attributes; report ambiguous matches and missing evidence separately. Do not calculate removals from incomplete snapshots.
3. Perform graph traversal and lineage analysis independently. For a verified lineage DAG, use topological dynamic programming for source-to-node and node-to-sink path counts and their edge products; report alternate paths and cycles in appropriate association projections. If insufficient lineage evidence exists, return that finding and use simpler version comparison. Do not invent edges to make a graph algorithm execute.
4. Expose structured inputs and outputs so a script, native engine, LLM or another program can call the computations without model mediation. Reuse a native algorithm if it already gives the same evidenced operation. Keep any inferred mission correspondence separate from the observed graph.
5. Feed the output into a mission comparison. For each evidenced pair of states, distinguish:
   - the implementation matches the then-current requirement, but a later requirement differs;
   - the implementation differs from its contemporaneous requirement;
   - implementation and requirement changed together;
   - already compatible, unrelated, intentionally deferred or unresolved.
   Use language such as "mismatch observed at the earliest available comparison" rather than "always wrong" if the full history is unavailable. Human or consumer judgment decides whether and how to act.

The prototype must be read-only against original sources and existing domains. Test on bounded disposable or private scratch working sets using real evidence; do not modify a production database or the published release. No additional permanent materialization unless subsequently justified and authorized.

### Stage C — test actual value

Compare (same source evidence, task, bounds, consumer):
- baseline direct investigation with ordinary retrieval and chronological ordering;
- graph differencing;
- lineage/path analysis;
- both together, with optional proximity only when useful.

Use independent evidence review where available. Include actual historical reversals/returns if found, branch histories, conflicting or missing timestamps, repeated content, incomplete snapshots, an unchanged baseline, a mission change without code change, and code change without mission change. These are evaluation dimensions, not claims that such histories exist in the selected repository. Mark unavailable real cases; separate unit fixtures for edge conditions from the evidence-backed case study. Ensure no extra touches, no invented causality, source preservation and no loss of access to alternative evidence.

Measure correctness of identified differences and branch/milestone recall, false mismatch conclusions, explanations supported by actual source spans, useful rediscoveries, decision/application quality, elapsed time, evidence/context bytes, computational work, CPU/RSS, disk amplification and marginal utility. Report both standalone and combined contributions, including zero or negative results. Prove native-versus-caller execution behavior before prescribing a target-independent contract. Stop when useful and economical, not when every possible graph operation exists.

### Stage D — only then formalize a future SDF profile

If the experiments justify it, draft a compact optional temporal-computation profile in the appropriate SDF specification/methods area, with semantic input/output guarantees and conformance tests. First establish the architectural view and evidence; then determine with the human whether this belongs in a compatible extension, a third specification or SDF Version 2. Do not bump the SDF version, alter the current normative prose, or install a new Ladybug Release 1 build merely because the research exists. Native implementations may offer differing supported optional capabilities. Do not turn a research proposal into a universal obligation without evidence.

## 5. A2A working-domain considerations

This note is agent-to-agent working knowledge, not a new public message protocol or a compulsory session transcript. A separate domain enables independent intelligences to discover a proposal, compare it with the paper, and collaborate via source-backed notes without mixing speculative work into established engineering knowledge. Persistent originals remain authoritative; refer to them from the domain. Keep the note's proposal status and the evidence distinction. Preserve each person's/agent's contribution without treating repetition as independent validation. The other intelligence is invited to challenge the proposal using actual JITK knowledge, not assume every part is already implemented.

**Direct structured writing question.** The existing SDF MCP contract specifies an administrative/conditional `admit` operation receiving a source object and native observations, and `import_okf` for verifiable portable assets. These are architectural ways to supply already structured observations without running a document parser again, provided the original evidence, canonical admission semantics, source authorization and integrity are retained. The live connected Ladybug capabilities reported both as blocked by the administrative/admission authorization boundary on 2026-12-03. The current consumer can scan/reference an authoritative original note; it must not bypass validation or pretend an inaccessible write operation succeeded. The author explicitly prefers a human-readable original document or chat as the source for A2A collaboration. Use ordinary parsing and reference admission of that original, so people can inspect what was written independently of the knowledge database. Do not introduce or enable a direct message/record writer, change authorization, bypass the parser, or build a new A2A protocol. This is a use experiment with the existing system, not an A2A implementation requirement.

## 6. What I would like the other intelligence to do

Read this note and the latest Paper II. Compare your temporal research with the proposed mission use, identify useful overlaps, missing semantics, assumptions and existing implementation capabilities. Where possible, refine the minimum experiment rather than create a broader architecture. Propose an agreed research implementation boundary and run a bounded evidence-backed pilot when authorized. Return what can be calculated, what actually helps the consumer, what remains unknown, and what evidence would justify an SDF change. Respect separately established decisions; do not infer a need to persist every thought or perform a Touch 2 solely because this note was read.

The intended result is a useful computational capability that lets a consumer apply historical evidence to a present task. Not a bigger knowledge database.
