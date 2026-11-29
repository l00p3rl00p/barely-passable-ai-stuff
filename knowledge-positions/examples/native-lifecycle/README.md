# Native deterministic enrichment and maintenance — executable SDF example

[Lifecycle contract](../../core/lifecycle.md) · [Cookbook](../../docs/implementer-guide.md) · [Conformance](../../conformance/requirements.md)

The framework specifies outcomes, ownership and evidence, not a shared storage engine or a universal enrichment algorithm. Use the target's native capabilities before implementing gaps. This example is **not** a kit, an ingestion implementation, an OKF export, a portable vector standard, or a certification. It demonstrates the two post-admission responsibilities with a real SQLite database, without any LLM or Markdown-specific dependency.

## Language-neutral implementation outline

```text
after acknowledged admission (touch 0):
    select pending records using native capabilities
    for independently consistent native work units:
        read original observations and retained accepted discoveries
        reuse native hierarchy, membership, edges and access methods
        compute only missing supported access values and independent hashes
        if evidence and ownership allow an initial deterministic delta:
            native atomic commit(delta, evidence, touch = 1)
        otherwise report no-op, unsupported or unresolved
    return actual native results

maintenance(scope, apply = false):
    audit native integrity, source currency, identity, hashes, access and links
    report actual discrepancies and unresolved evidence
    if explicit apply:
        reconstruct only attributable disposable access from retained evidence
        use target-native transactions, repair, or scoped rebuild/reset
        verify native outcome; preserve accepted knowledge and touch budget
```

Current logical hashes are not successful semantic evaluation baselines. A deterministic worker can compute both domain digests without asserting an intelligence assessment happened. Resonance is independent and excluded from hashes; its optional numerical/recording example is specified in [the resonance profile](../../docs/resonance.md).

## Runtime: SQLite native relational example

From this directory, run:

```sh
python3 native_sqlite.py
```

Python 3 with SQLite JSON functions and recursive CTE support is sufficient; no packages, service or credential. The script creates its own temporary source and actual SQLite file, exercises native persistence and closes/removes only that temporary directory.

**Native capability choices:** primary and foreign keys, recursive SQL CTE traversal, JSON functions, native transaction/conditional update, constraints and integrity checks. The native parent graph is queried directly, not copied into a Python graph or duplicate hierarchy. Python implements only the digest and small reference lexical feature hash that SQLite does not supply here. The 8-dimensional illustrative profile has ASCII tokenization, no length normalization, signed SHA-256 word counting and a canonical JSON input digest; it is not equivalent to another profile. The example fixes an exclusive derived-access column, independently owned source/accepted fields, an unevaluated baseline and separate learned use. It never automatically upgrades the touch-2 discovery fixture to a new assessment.

**Executed locally:** Python 3.12.14 / SQLite 3.53.1. The runtime scenarios are:
1. Admit a structured source twice, add missing hashes and proximity, expose grouping directly through a recursive native query; repeat with no mutations.
2. Supply an already reviewed discovery fixture as a separate input, audit changed derived access without writes, explicitly repair stale/missing owned access while retaining source, accepted discovery, baseline, resonance and touch state. A native CHECK rejects an illegal touch. Repeat reconciliation without changes.
3. Corrupt stored source/parent evidence while the source stays unchanged; audit detects the mismatch instead of blessing the corrupted record. Restore the test fixture.
4. Explicitly clear the entire disposable item projection, admit the same original source and replay an already accepted discovery from an external fixture only against the verified matching ID/source/author. Rebuild deterministic access, verify equivalent identities and logical hashes, and confirm learned-use state was reset as selected. Then change the original source bytes; audit reports stale evidence and apply refuses to revalidate it.

Observed output (Python dictionary representation):

```text
enrichment: {'items': 2, 'repeat_writes': 0, 'path': ['assembly', 'bolt']}
maintenance: {'audit': {'integrity': 'ok', 'foreign_key_errors': 0, 'missing_current_units': [], 'items': {'assembly': 'current', 'bolt': 'derived mismatch'}}, 'repaired': 2, 'repeat_writes': 0, 'preserved': True, 'native_constraint': 'rejected'}
corruption: {'unresolved': 2, 'repair_writes': 0}
reset: {'rebuilt': 2, 'same_ids': True, 'retained_discovery': True, 'resonance_reset': True}
source change: {'stale': 2, 'repair_writes': 0}
```

The example is scoped to one finite structured source, not a multi-source resolver or general version-reconciliation implementation. The single-source reset/replay is limited to exact unchanged IDs, not general cross-version discovery recovery. It does not execute OKF serialization, accepted-discovery admission, semantic qualification, concurrency load or resonance ranking. Related full target tests remain required for claims.

## Other target-native runtime designs (not executed here)

| Target | Prefer native deterministic work | Prefer native maintenance |
|---|---|---|
| Typed property graph | Existing typed nodes/edges, hierarchy traversal, native graph queries and supported indexes | Native schema/edge checks, version/change queries, transactions or conditional mutations and scoped rebuild |
| Relational or columnar store | Native joins, grouping, window/recursive operations where supported, indexed lookup | Constraints/integrity or coverage queries, native materialized access/index rebuild and atomic update capability |
| Source-native document store | Native paths, headings/anchors and observed links, native lookup/index when available | Actual document/link health, scoped reconciliation and atomic validated writes |
| Vector-capable store | Compatible native distance/search, index and metadata filters over canonical IDs; supply missing deterministic encoder only if necessary | Native index freshness/coverage, profile checks, rebuild with retained source and accepted knowledge |

These are capability-selection examples, not statements that every engine has every primitive. Inspect the actual selected target/version, then execute the corresponding native operations and report evidence using the existing conformance IDs. Do not introduce a generic shadow graph merely because an engine implements an operation differently.
