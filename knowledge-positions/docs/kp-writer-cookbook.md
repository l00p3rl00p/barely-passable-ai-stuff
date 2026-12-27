---
type: MarkdownDocument
title: "Knowledge Position Writer Cookbook — canonical construction examples"
---
# Knowledge Position Writer Cookbook

**One discoverable implementation reference.** Read alongside the [authoritative schema](../contracts/common-record.md), [Paper I](../research/paper.md), [positions](../contracts/positions.md) and [lifecycle](../core/lifecycle.md). The schema is normative; this cookbook illustrates it, not a second schema. Applies to any destination, including Mermaid/visual studios, native graph databases, SQLite and other targets. No new service, parser, universal writer or storage layer is implied.

## 1. Boundary and first test

Parse → emit preserves native observations; Touch 0 maps acknowledged observations faithfully; Touch 1 adds supported deterministic grouping/access; touches 2/3 are opportunistic intelligence. Never filter native events because they seem unimportant. Preserve existing native hierarchy immediately; do not invent grouping at admission. One identity, many access methods. A file can have many KPs. Count native units according to the actual adapter crosswalk, not a universal fixed count.

**First implementation test: inspect actual source, actual parser output, emitted observations, written KPs, then read back.** Compare all supplied values, types, order, diagnostics, edges and spans, including unindexed native fields. Compare source to parser independently: a perfect copy of an incomplete parse is still incomplete source coverage. Report parser omissions separately from writer omissions. A parser may not expose YAML front matter, comments, links, table cells, metadata or original offsets. Use a suitable existing parser/extension or complementary native reader; inform the human if coverage remains unavailable. Never silently substitute a different source or claim completeness. Do not introduce a second ingestion pipeline.

Examples below are small illustrative fragments, not a runnable application. Python uses hashlib, json, copy and ordinary libraries; Rust uses serde_json, sha2 and standard types. Snippets assume imports and caller-supplied verified observations. New snippets have not been executed as a suite; existing implementation links are evidence of mechanisms, not blanket certification.

## 2. Shared fixture and identity

Use the schema's exact three-byte fixture `abc` (no newline), authority `repo:fixture`, key `abc.txt`, kind and unit key `source`. Source SHA-256 is `ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad`. Expected ID: `ukc:v1:b6a24e8f13474a46caae3c8dd7e7fddba50b5232c9cb4b12251255db423cb8f5`. For populated tests use actual Markdown/code/table fixtures too; abc does not test parser or graph coverage.

Python:
```python
import hashlib, json
from copy import deepcopy
def sha(raw): return hashlib.sha256(raw).hexdigest()
def compact(value):
    return json.dumps(value, ensure_ascii=False, separators=(",", ":"), allow_nan=False).encode("utf-8")
def identity(authority, key, version, kind, unit):
    parts = ["ukc/1", authority, key, version, kind, unit]
    assert all(isinstance(x, str) and x for x in parts)
    return "ukc:v1:" + sha(compact(parts))
raw = b"abc"
version = "sha256:" + sha(raw)
assert identity("repo:fixture", "abc.txt", version, "source", "source") == "ukc:v1:b6a24e8f13474a46caae3c8dd7e7fddba50b5232c9cb4b12251255db423cb8f5"
```
Rust:
```rust
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
fn sha(raw: &[u8]) -> String { format!("{:x}", Sha256::digest(raw)) }
fn identity(a: &str, k: &str, v: &str, kind: &str, unit: &str) -> String {
    let parts = ["ukc/1", a, k, v, kind, unit];
    assert!(parts.iter().all(|s| !s.is_empty()));
    format!("ukc:v1:{}", sha(&serde_json::to_vec(&parts).unwrap()))
}
let version = format!("sha256:{}", sha(b"abc"));
assert_eq!(identity("repo:fixture","abc.txt",&version,"source","source"),
 "ukc:v1:b6a24e8f13474a46caae3c8dd7e7fddba50b5232c9cb4b12251255db423cb8f5");
```
Retain native unit key, producer normalization version, source route/realm/access when supplied, legacy aliases and supersession when known. Never hash a temporary path or ingestion time as source identity. Test non-ASCII strings and escaping across languages.

## 3. Location and evidence — Touch 0

Python:
```python
def location(raw, start, end, native_coordinates):
    assert 0 <= start <= end <= len(raw)
    return {**deepcopy(native_coordinates), "status":"known",
            "basis":"original-bytes", "unit":"utf8-byte", "span":[start,end]}
def evidence(raw, span):
    return {"source_sha256":sha(raw),
            "span_sha256":sha(raw[span[0]:span[1]]) if span is not None else None}
assert evidence(b"abc",[0,3])["span_sha256"] == sha(b"abc")
```
Rust:
```rust
fn location(raw: &[u8], start: usize, end: usize, mut native: Value) -> Value {
    assert!(start <= end && end <= raw.len());
    assert!(native.is_object());
    native["status"] = json!("known");
    native["basis"] = json!("original-bytes");
    native["unit"] = json!("utf8-byte");
    native["span"] = json!([start,end]);
    native
}
fn evidence(raw: &[u8], span: Option<(usize,usize)>) -> Value {
    json!({"source_sha256":sha(raw),
           "span_sha256":span.map(|(a,b)| sha(&raw[a..b]))})
}
```
Preserve supplied path, parent path, depth, sibling order, anchors, line/column and character offsets with their own basis, units and version. Byte ranges are zero-based/end-exclusive; do not confuse UTF-16, Unicode scalar, line or byte positions. For UTF-8 text validate boundaries; for transcoded or unavailable original coordinates report unknown rather than guessing. Test multibyte text, empty spans, out-of-bounds rejection, changed source and access denial. Exact resolution requires authorization, original authority/version, bounds and digest; a locator is not authorization.

## 4. Relation — Touch 0

Python:
```python
def observed_edge(parent, child, version, ordinal, native):
    return {"subject":parent,"predicate":"contains","target":child,
            "origin":"native-parser","qualification":"observed",
            "order":ordinal,"evidence":{"source_version":version},
            "attributes":deepcopy(native)}
```
Rust:
```rust
fn observed_edge(parent: &str, child: &str, version: &str, ordinal: u64, native: Value) -> Value {
    json!({"subject":parent,"predicate":"contains","target":child,
           "origin":"native-parser","qualification":"observed","order":ordinal,
           "evidence":{"source_version":version},"attributes":native})
}
```
Use the actual native predicate/direction, not always contains. Preserve native labels, multiplicity, order, attributes and evidence. Explicit links with unknown targets retain the original unresolved locator under the schema's relation mapping; do not fabricate target IDs. Two repeated links are two observations, not one deduplicated edge. Known empty differs from unknown/truncated. Test parent-child, repeated hyperlinks, unresolved links, cycles and cross-source links. Similarity never asserts semantic relation.

## 5. Native values, parser fidelity and the YAML lesson

Python:
```python
def native_capture(parser, parser_version, observation):
    return {"parser":parser,"parser_version":parser_version,
            "storage":"inline","value_status":"recorded",
            "value":deepcopy(observation)}
```
Rust:
```rust
fn native_capture(parser: &str, version: &str, observation: &Value) -> Value {
    json!({"parser":parser,"parser_version":version,"storage":"inline",
           "value_status":"recorded","value":observation.clone()})
}
```
Preserve typed names, titles, flags, numeric precision, native IDs, order, diagnostics and unknown fields. JSON examples only cover JSON-representable values; use native typed encoding for binary, decimal, time and other values. A verified lossless reference may replace inline payload. Do not duplicate the original source body merely to create a KP. Calculate original-source positions and evidence hashes from accessible input independently of custody: reference and ingestion retain the same logical KP, source version and coordinates. Only the evidence retrieval location differs. The [native custody decision](../contracts/native-ingestion.md#architectural-decision-native-custody-and-retrieval) governs this boundary.

Manual experiment: Markdown-it-py exposed Markdown tokens but the chosen configuration did not expose YAML front matter as metadata. This is an adapter coverage issue, not a reason to drop metadata. Example fixture:
```markdown
---
type: MarkdownDocument
title: Example
---
# Example
```
Python example: use a configured front-matter reader (e.g. markdown-it-py plus mdit-py-plugins front_matter) and a safe YAML parser with duplicate-key rejection; retain original front-matter bytes/span and typed values. Rust example: use the existing pulldown-cmark extractor's supported metadata options if available in the pinned release, or a complementary YAML reader. Verify actual emitted metadata; do not assume a flag works. Preserve the original observation and add separately attributed complementary observations; do not replace the native stream. These extension configurations are suggestions, not tested configurations in this experiment.

Existing parser examples: [Rust universal extractor](../languages/rust/extractor/extract.rs), [native serialization tests](../languages/rust/serialization/payload.rs), [Python crosswalk](../research/ladybug/native_observations.py). These are preferred starting points; inspect actual format-specific coverage and tests rather than treating a parser name as proof.

## 6. Complete Touch-0 record — one identity

Python (fixture; actual adapter supplies native kind, values, location and relations):
```python
r = {"schema":"ukc/1",
     "id":identity("repo:fixture","abc.txt",version,"source","source"),
     "source":{"authority":"repo:fixture","key":"abc.txt","version":version},
     "kind":"source","unit_key":"source","normalization":"fixture-literal-v1",
     "location":location(raw,0,3,{}),"relations":[],"relations_truncated":False,
     "proximity":{"status":"unknown","profiles":[]},
     "values":{"name":"abc.txt","lexical":"abc"},
     "native":{"parser":None,"storage":"inline","value_status":"recorded","value":"abc"},
     "evidence":evidence(raw,[0,3]),"lifecycle":{"touch":0},"findings":[]}
```
Rust:
```rust
let raw = b"abc";
let version = format!("sha256:{}",sha(raw));
let r = json!({"schema":"ukc/1",
 "id":identity("repo:fixture","abc.txt",&version,"source","source"),
 "source":{"authority":"repo:fixture","key":"abc.txt","version":version},
 "kind":"source","unit_key":"source","normalization":"fixture-literal-v1",
 "location":location(raw,0,3,json!({})),"relations":[],"relations_truncated":false,
 "proximity":{"status":"unknown","profiles":[]},
 "values":{"name":"abc.txt","lexical":"abc"},
 "native":{"parser":null,"storage":"inline","value_status":"recorded","value":"abc"},
 "evidence":evidence(raw,Some((0,3))),"lifecycle":{"touch":0},"findings":[]});
```
This minimal fixture is intentionally not a fully populated example. For real parsed records copy all available native values, existing vectors and relationships. Unknown computed values are not fabricated. Lexical input is actual source text or supplied labels, never lossy decoding of binary data masquerading as text.

## 7. Proximity — supplied values at Touch 0, computed access at Touch 1

Exact/FTS, fuzzy/edit distance, token overlap, structural similarity, numeric, geographic and chronological access consume the same ID and applicable recorded inputs. Preserve typed units, coordinates, time basis and order. No need to materialize a score for every algorithm. Three Ladybug vector families exist: lexical hash 512, character n-gram 512, semantic 256. Their availability and eligibility differ. Reuse actual encoder implementations:
- [Scanner-compatible Python lexical encoder](../research/omnigraph/encoder.py) (SHA-256 token bucket, sign, stop words, float32 L2 normalization).
- [Rust deterministic enrichment](../research/ladybug/runtime/src/enrich.rs) and [Python candidate profiles](../research/ladybug/proximity_candidates.py).
- [Proximity contract](../methods/proximity.md): GPS legacy and scanner profiles are incompatible. Never silently compare them.

Python example using existing encoder (import path depends on checkout):
```python
from encoder import lexical_hash_512
v = lexical_hash_512("flatbread flour")
assert v.shape == (512,)
assert abs(float((v*v).sum()) - 1.0) < 1e-6
```
Rust illustrative token accumulation, **not a replacement tokenizer or complete compatible encoder**:
```rust
fn accumulate_token(v: &mut [f32;512], word: &str) {
    let h = Sha256::digest(word.as_bytes());
    let bucket = u32::from_be_bytes(h[..4].try_into().unwrap()) as usize % 512;
    v[bucket] += if h[4] % 2 == 0 {1.0} else {-1.0};
}
```
Use existing exact Unicode tokenization, stop words and normalization before claiming scanner compatibility. For n-gram and semantic use existing declared profile/model; do not invent a compatible implementation. Store exact descriptor: space, dimensions, encoder/version, tokenization, Unicode, preprocessing, stop words, sign, input policy, normalization, numeric representation, serialization, applicable model/input digest. Validate finite components, dimension, input binding and compatible query space. Unknown is not a zero vector. Test identical text across languages, empty input, non-ASCII and incompatible-space rejection. Do not force vectors at Touch 0 if not supplied; the manual experiment deliberately computed one profile early for comparison, not a change to lifecycle.

## 8. Deterministic grouping — Touch 1

Python existing mechanism: [markdown_group and writer_units](../research/ladybug/native_observations.py). Rust: [enrich.rs](../research/ladybug/runtime/src/enrich.rs). Preserve all native Start/Text/End events at Touch 0. Match actual Start/End tags and add supported grouping edges later. Unmatched events remain unresolved; do not erase original observations.

Illustrative grouping input: Start(Paragraph), Text("abc"), End(Paragraph). Expected initial source + three event KPs; source containment edges; deterministic grouping relates the text/end to the matching start according to the adapter's rule. No new semantic assertion. Test mismatched tags, nesting, duplicate assessment and no-op. Only accepted useful delta advances touch 0 to 1; no-op assessment records rule/result without advancing. Hosted Rust currently schedules affected sources after intake; do not confuse this implementation choice with mandatory whole-corpus enrichment or actual-use-only scheduling.

## 9. Optional profiles and lifecycle

Python:
```python
def initial_profiles(record, resonance_enabled):
    record["lifecycle"] = {"touch":0}
    if resonance_enabled:
        record["resonance"] = {"profile":"daily-bucket-v1","observations":{}}
    return record
```
Rust:
```rust
fn initial_profiles(r: &mut Value, resonance_enabled: bool) {
    r["lifecycle"] = json!({"touch":0});
    if resonance_enabled {
        r["resonance"] = json!({"profile":"daily-bucket-v1","observations":{}});
    }
}
```
Only use on new admission; repeat admission preserves accepted findings, touch and resonance. Temporal: copy actual event/observation/recording/validity times, native precision, timezone or uncertainty, sequence, revisions and parents; never infer event identity from timestamp. Extensions: preserve producer-qualified versioned unknown fields, never overwrite canonical semantics. Evolution profile: independently hash declared authoritative projection and accepted machine payload, then hash compact JSON array of the two digests in author/machine order. Use the schema's exact sorted-JSON canonicalization and declared numeric formatting; do not include derived access or resonance. Successful assessment baselines are distinct from current digests. Empty machine payload is the hash of its declared empty representation, not zeros.

Python illustrative hash composition for already canonicalized bytes:
```python
def evolution_hashes(author_bytes, machine_bytes):
    a,m = sha(author_bytes),sha(machine_bytes)
    return a,m,sha(compact([a,m]))
```
Rust:
```rust
fn evolution_hashes(author: &[u8], machine: &[u8]) -> (String,String,String) {
    let a = sha(author); let m = sha(machine);
    let logical = sha(&serde_json::to_vec(&[&a,&m]).unwrap());
    (a,m,logical)
}
```
Temporal and extension values are copied through the native typed mapping in §5. Test unchanged repeat, changed version/new epoch, preserved accepted findings, independent resonance, unknown extensions and no-op. Touches 2/3 require authorized qualified evidence-backed substantive deltas; no compulsory LLM work.

## 10. First-write read-back and acceptance

Use actual target write/read APIs; below is a comparison fragment, not a mock writer. Compare logical canonical projections, not physical column layouts. Obtain expected observations independently from the parser before invoking the writer. Include every native unit and edge, not just a sample or top-k response.

Python:
```python
def verify(expected, recovered):
    assert len(expected) == len(recovered)
    e = {r["id"]:r for r in expected}
    a = {r["id"]:r for r in recovered}
    assert len(e) == len(expected) and len(a) == len(recovered)
    assert e.keys() == a.keys()
    for key in e:
        assert compact(e[key]) == compact(a[key]) or e[key] == a[key]
```
Rust:
```rust
fn verify(expected: &[Value], recovered: &[Value]) {
    use std::collections::BTreeMap;
    fn index(rows: &[Value]) -> BTreeMap<String, Value> {
        let mut out = BTreeMap::new();
        for r in rows {
            assert!(out.insert(r["id"].as_str().unwrap().to_owned(),r.clone()).is_none());
        }
        out
    }
    assert_eq!(expected.len(),recovered.len());
    assert_eq!(index(expected),index(recovered));
}
```
These JSON comparisons illustrate record equality; production checks must also preserve exact native types/precision, distinguish boolean/integer, validate duplicate keys, compare ordered arrays and edge multiplicity, resolve original evidence and validate vector descriptors. Do not build expected output by calling the writer under test.

Three checks:
1. Source → parser: inspect actual original and actual native observations; count supplied units, metadata, spans, edges and omissions.
2. Parser → emitter → writer → read-back: compare all supplied values and expected crosswalk identities; count lost/altered/extra records and fields. Verify native payload reconstruction, hashes and idempotence. Where both custody modes are supported, compare paired emissions, canonical KP values and native readbacks for the same original; only custody-related storage/route values may differ. Verify evidence retrieval in both modes.
3. Independent access: resolve original evidence, check all applicable access routes return the same ID, compare actual graph adjacency and vector results, test OKF round-trip including unknown fields. Report unsupported operations separately.

Graph tests (not extra KPs): DFS, BFS, topological sort, union-find, cycle detection, components, bipartite, flood fill, minimum spanning forest/tree, shortest path, ancestors/descendants, neighborhood subgraph. Views: directed, undirected, weighted, multigraph, tree, forest, DAG, bipartite, similarity, neighborhood. Use actual edges and appropriate graph fixtures; unit weights must be declared; similarity is a candidate view. See [graph contract](../methods/graph-contract.md) and [algorithm crosswalk](../methods/algorithm-crosswalk.md). A two-file disconnected fixture cannot demonstrate every cross-source behavior. Do not require every operation to run at admission.

## 11. Definitive writer checklist and comparison receipt

For each row record expected, observed, missing, altered, extra, not applicable/unknown, evidence and stage. Required available values must not be silently omitted. Optional/conditional profiles are not compulsory physical fields.

| Category | Acceptance evidence |
|---|---|
| Schema | UKC/1 and valid nested types |
| Identity | Exact six-string digest, same ID across routes |
| Source | Authority/key/version, supplied routes/access |
| Kind | Honest native type |
| Native unit identity | Key, normalization, supplied aliases |
| Location | All supplied spans, paths, depth/order, units/basis |
| Relation | All observed edges/links, direction, multiplicity, provenance |
| Proximity | Supplied lexical/fuzzy/typed inputs; actual compatible vectors and descriptors when present |
| Values | All supplied typed attributes, names, titles, flags |
| Native | Full observation or verified lossless reference, diagnostics and order |
| Evidence | Original source/span hashes and actual verification |
| Lifecycle | Touch 0, repeat admission, no unauthorized advance |
| Evolution | Conditional ownership hashes and baselines |
| Temporal | Supplied time/sequence/revision values |
| Resonance | Optional empty initial state, preserved on repeat |
| Extensions | Lossless unknown/additive values |
| OKF interchange | Valid portable round-trip, no loss |
| Access invariance | Same identity through applicable methods |

Comparison receipt: source/version; parser/version/configuration; native unit count; expected KP count under declared crosswalk; actual KP count; per-kind counts; supplied and retained field counts; edge counts; vector counts by space and stage; omitted/altered/extra counts; read-back and exact resolution; unsupported/inapplicable; human-visible parser limitations. Count source-level KPs separately. No certification from a successful tool response alone.

## 12. Existing implementations and empirical lessons

- [Python Ladybug writer](../research/ladybug/jitk_ladybug.py): admission_units, make_records, store_observations, admit_pending; [crosswalk](../research/ladybug/native_observations.py): one source KP plus one per native Markdown event, native order and containment; grouping and vectors downstream.
- [Rust Ladybug writer](../research/ladybug/runtime/src/admit.rs), [schema](../research/ladybug/runtime/src/schema.rs), [Touch-1 worker](../research/ladybug/runtime/src/touch1.rs): same basic event grain, native coordinates and ownership hashes; inspect actual source before reusing.
- [Lessons learned and applied](../research/ladybug/LESSONS-LEARNED-AND-APPLIED.md).
- Manual SQLite experiment (2026-12-21, temporary database): identity.md 7 KPs, positions.md 8 KPs, 13 containment edges, 15 scanner-compatible 512-dimensional vectors; one parser observation, incomplete verified byte coordinates and metadata. This is an empirical comparison, not a certified golden fixture. Python/Rust exact counts on those same files were not executed. Do not turn 15 into a mandatory count. Preserve manual recognition of meaningful units as a useful grouping example, not permission to discard native events.

**Acceptance:** a writer is correct when it faithfully admits all applicable supplied values under the canonical identity, preserves native evidence, and passes independent read-back. A parser limitation must be visible. A missing computed access method is not permission to fabricate a value or delay otherwise valid admission. This cookbook is the singular example reference; update it when a verified lesson improves construction, without changing the normative schema by example.


## 13. Writer decision checks — before, during and after admission

The writer must distinguish new admission, unchanged replay, changed source, accepted machine delta and corruption. Identity is not a content hash. The core evidence has two SHA-256 digests (source and span); the optional ownership profile has three (author, machine, logical), plus up to three last-successful assessment baselines. Canonical ID independently hashes the six-string tuple. Native payload and vector input/value digests apply when those profiles require them. Do not invent a fixed total hash count for all records.

Illustrative Python decision fragment (existing record obtained from actual target; source version independently verified):
```python
def decide(existing, incoming, source_current, integrity_ok):
    if not source_current:
        return "source_changed"
    if not integrity_ok:
        return "integrity_failure"
    if existing is None:
        return "admit"
    if existing["id"] != incoming["id"]:
        return "identity_conflict"
    if existing["evidence"] == incoming["evidence"] and existing["native"] == incoming["native"]:
        return "reuse_preserve_accepted_state"
    return "reconcile_conflict"
```
Rust equivalent illustrative decision:
```rust
fn decide(old: Option<&Value>, new: &Value, current: bool, integrity: bool) -> &'static str {
    if !current { return "source_changed"; }
    if !integrity { return "integrity_failure"; }
    match old {
        None => "admit",
        Some(o) if o["id"] != new["id"] => "identity_conflict",
        Some(o) if o["evidence"] == new["evidence"] && o["native"] == new["native"] =>
            "reuse_preserve_accepted_state",
        Some(_) => "reconcile_conflict",
    }
}
```
These conservative comparisons illustrate decisions, not complete equality profiles: compare declared authoritative projections and digests, excluding volatile verification timestamps and machine-owned values; separately validate accepted machine state. Resolve stable source/unit aliases to identify changed versions even when canonical IDs differ. Never overwrite accepted findings, resonance or lifecycle on replay. A changed authoritative version starts a new epoch; do not silently present old evidence as current. Use native uniqueness and transactional admission or equivalent atomic compare-and-write; concurrent retries must not duplicate records or edges. Read back committed state. Interrupted writes are unknown until reconciled.

Acceptance examples: first admission adds expected records; identical replay adds zero; changed source produces the expected new identities and currency/supersession state; repeated accepted operation adds zero; corrupt digest or conflicting identity fails explicitly. Record counts before/after and actual digest comparisons. Use existing writer mechanisms rather than introducing another hash system.

## 14. Clean retrieval baseline and dirty retrieval detection

Motivation: the human reports retrieval degradation introduced during the Rust transition. The cause is not yet established. Preserve a small independently verified clean reference corpus and expected identities, source versions, native values, edges and query results. The authoritative sources remain durable; the database is a reconstructable projection. This is a diagnostic acceptance example, not a new mandatory service or automatic destructive action.

Run the same deterministic probes against the clean baseline and suspect target, with identical source versions, scope, query parameters, compatible vector spaces and lifecycle stage. Include exact ID, exact source/span, lexical, structural, graph and compatible fuzzy/vector retrieval; compare counts, identities, evidence and declared ranking semantics. For ranked results account for ties and legitimate approximation; do not label a different valid ranking as corruption. Verify native index consistency using supported engine facilities.

Illustrative Python exact-query probe:
```python
from collections import Counter
def exact_probe(expected_ids, returned_ids):
    expected, actual = Counter(expected_ids), Counter(returned_ids)
    return {"missing":dict(expected-actual), "unexpected":dict(actual-expected),
            "pass":expected == actual}
```
Rust equivalent:
```rust
fn counts(ids: &[String]) -> std::collections::BTreeMap<String,usize> {
    let mut m = std::collections::BTreeMap::new();
    for id in ids { *m.entry(id.clone()).or_insert(0) += 1; }
    m
}
fn exact_probe(expected: &[String], actual: &[String]) -> bool {
    counts(expected) == counts(actual)
}
```
Use expected multiplicity appropriate to the query contract; repeated native observations are not automatically duplicates. Inspect stale versions, missing/extra identities, dangling edges, wrong domain, incorrect spans/hashes, incompatible vectors, incomplete index updates and duplicate admission. Compare direct native record read with retrieval result: correct stored records plus incorrect search results indicate retrieval/index defects, not necessarily corrupt storage. A clean rebuild that reproduces the failure indicates an unresolved code/configuration/source issue; rebuilding alone is not proof of repair.

Diagnostic outcome: CLEAN (probes pass within tested scope), DIRTY (demonstrated invariant violation), or UNKNOWN (insufficient evidence). Report affected scope, failed probes, expected/actual counts and example IDs, source/version, writer/retrieval versions and evidence. Do not invent a numerical dirtiness threshold; an exact integrity violation is sufficient to flag a defect, while rebuild scope depends on observed extent and available repair. If corruption is widespread or reliable repair is unavailable, explicitly notify the human: "Dirty retrieval detected. I recommend rebuilding the affected database from its authoritative sources." Before destructive reset obtain authorization, verify source accessibility and preserve independently accepted findings or other non-reconstructable authorized state. Rebuild using the established installer/writer, then rerun the same probes and compare against the clean baseline. Never silently switch databases, substitute backup/reference data, or claim recovery without read-back.

This section specifies example checks and reporting; it does not implement a detector or establish that the reported Rust regression has been reproduced.
