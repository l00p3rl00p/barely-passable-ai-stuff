"""Independent expectation: run the historical Python writer's own functions on the observations
the Rust writer admitted, and compare with what was read back from the Ladybug store.

The functions are taken from the historical sources by AST and executed unchanged, so no Ladybug
or Arrow package is imported. Usage: oracle.py <python-writer-dir> <evidence-dir>
"""

from __future__ import annotations

import ast
import hashlib
import json
import math
import re
import struct
import sys
from collections import Counter
from pathlib import Path
from types import ModuleType, SimpleNamespace
from typing import Any

WANTED = {
    "jitk_ladybug.py": {"dump", "sha", "identity", "admission_units", "make_records", "words", "vector", "knowledge_input", "deterministic_proximity"},
    "native_observations.py": {"decode_payload", "writer_units", "stable_unit", "markdown_group"},
    "deterministic_enrichment.py": {"targets", "group_edge", "vector_candidate"},
    "proximity_candidates.py": {"lexical_ngram", "_normalize"},
}
CONSTANTS = {"TEXT_OUTPUT_KINDS", "SPACE", "MAX_VECTOR_BYTES", "_WORD", "_DRAWING", "_SHEET", "DIMENSIONS"}


def historical(root: Path) -> dict[str, Any]:
    scope: dict[str, Any] = {"hashlib": hashlib, "json": json, "math": math, "re": re, "blake2b": hashlib.blake2b, "Counter": Counter}
    for name, wanted in WANTED.items():
        tree = ast.parse((root / name).read_text())
        found = [n for n in ast.walk(tree) if isinstance(n, ast.FunctionDef) and n.name in wanted]
        missing = wanted - {n.name for n in found}
        assert not missing, f"{name}: {missing}"
        exec(compile(ast.Module(body=list(found), type_ignores=[]), name, "exec"), scope)  # noqa: S102
    for name in ("jitk_ladybug.py", "native_retrieval.py", "deterministic_enrichment.py", "native_observations.py", "proximity_candidates.py"):
        for node in ast.parse((root / name).read_text()).body:
            if isinstance(node, ast.Assign) and any(getattr(x, "id", "") in CONSTANTS for x in node.targets):
                exec(compile(ast.Module(body=[node], type_ignores=[]), name, "exec"), scope)  # noqa: S102
    assert set(scope) >= CONSTANTS, CONSTANTS - set(scope)
    # group_edge imports identity from jitk_ladybug at call time: hand it the historical functions.
    writer = ModuleType("jitk_ladybug")
    writer.__dict__.update({k: scope[k] for k in ("identity", "words")})
    sys.modules["jitk_ladybug"] = writer
    return scope


def compare(py: dict[str, Any], case: dict[str, Any]) -> dict[str, Any]:
    raw = Path(case["evidence_raw"]).read_bytes()
    supplied = case["obs"]
    # The adapter transport carries each payload as JSON text; the writer decodes it itself.
    obs = {**supplied, "payload": [{**r, "payload": json.dumps(r["payload"], ensure_ascii=False, separators=(",", ":"))} for r in supplied["payload"]]}
    kit = SimpleNamespace(authority=case["authority"], remote_meta=lambda _key: None)
    kit.admission_units = lambda key, raw, obs: py["admission_units"](kit, key, raw, obs)
    records = py["make_records"](kit, case["key"], raw, obs)
    rows = {r[0]: r for r in case["rows"]}
    assert set(rows) == {r["id"] for r in records}, (case["key"], "identity set", len(rows), len(records))
    text = case["source_text"]
    differences: Counter[str] = Counter()
    for r in records:
        _, kind, unit, start, end, c0, c1, name, lexical, name_ref, span_hash, author, machine, logical, version, _ = rows[r["id"]]
        span = r["location"]["span"] or [None, None]
        assert (kind, unit, [start, end], version) == (r["kind"], r["unit_key"], span, r["source"]["version"])
        assert span_hash == r["evidence"]["span_sha256"]
        stored = text[c0:c1] if c0 is not None else lexical
        stored_name = stored if name_ref else name
        expected_lexical = r["values"]["lexical"]
        if stored != expected_lexical:
            # Rust records absent text as null; the historical writer recorded "".
            assert stored is None and expected_lexical == "", (case["key"], unit, stored, expected_lexical)
            differences["lexical null instead of empty string"] += 1
        assert stored_name == r["values"]["name"], (case["key"], unit, "name", stored_name, r["values"]["name"])
        expected_author = py["sha"](py["dump"]({"kind": r["kind"], "values": r["values"], "native": py["stable_unit"](r["native"]["value"])}))
        expected_machine = py["sha"](py["dump"]([]))
        assert machine == expected_machine
        if stored == expected_lexical:
            assert author == expected_author, (case["key"], unit, "author")
            assert logical == py["sha"](py["dump"]([expected_author, expected_machine]))
        else:
            differences["author/logical hash follows the null value"] += 1
    expected_edges = {(e["subject"], e["target"], py["sha"](py["dump"](e))) for r in records for e in r["relations"]}
    actual_edges = [tuple(e) for e in case["edges"]]
    assert set(actual_edges) == expected_edges and len(actual_edges) == len(expected_edges), (case["key"], "relations")
    return {"source": case["key"], "positions": len(records), "relations": len(expected_edges),
            "by_kind": dict(Counter(r["kind"] for r in records)), "documented_differences": dict(differences)}


def enrichment(py: dict[str, Any], case: dict[str, Any], enriched: dict[str, Any]) -> dict[str, Any]:
    """Deterministic touch 1: the historical rules on the same observation against the Rust store."""
    raw = Path(case["evidence_raw"]).read_bytes()
    supplied = case["obs"]
    obs = {**supplied, "payload": [{**r, "payload": json.dumps(r["payload"], ensure_ascii=False, separators=(",", ":"))} for r in supplied["payload"]]}
    kit = SimpleNamespace(authority=case["authority"], remote_meta=lambda _key: None)
    kit.admission_units = lambda key, raw, obs: py["admission_units"](kit, key, raw, obs)
    records = py["make_records"](kit, case["key"], raw, obs)
    groups = py["targets"](obs, py["writer_units"](obs))
    stored = {r[0]: (r[1], r[2], r[3]) for r in enriched["rows"]}
    edges, touched = set(), Counter()
    actual = {tuple(e) for e in enriched["part_of"]}
    kinds = {r["id"]: r["kind"] for r in records}
    subjects = {a for a, _, _ in actual}
    for r in records:
        edge = None
        if r["kind"] in ("markdown_event", "office_xml_node"):
            edge = py["group_edge"](case["authority"], r["source"], r["unit_key"], r["kind"], groups.get(r["unit_key"]))
        unit = {"kind": r["kind"], "span": r["location"]["span"], "native": r["native"]["value"]}
        text_output = bool(r["values"]["lexical"]) and r["native"]["parser"] != "opaque"
        proximity = py["deterministic_proximity"](r) if py["vector_candidate"](unit, r["values"], text_output) else None
        known = bool(proximity) and proximity["status"] == "known"
        if edge:
            edges.add((edge["subject"], edge["target"], edge["predicate"]))
        touch, vec, ngram = stored[r["id"]]
        if ngram is not None:
            text = py["knowledge_input"](r)[len(r["source"]["key"]) + 1 :]
            wanted = py["lexical_ngram"](text)
            assert wanted is not None and max(abs(a - b) for a, b in zip(ngram, [struct.unpack("f", struct.pack("f", x))[0] for x in wanted], strict=True)) < 1e-6, (case["key"], r["unit_key"], "ngram")
            touched["ngram_vectors"] += 1
        expected = int(bool(edge) or known)
        if touch != expected:
            # Only an Office block edge Python did not draw may advance a position further.
            assert (touch, expected) == (1, 0) and r["kind"] == "office_xml_node" and r["id"] in subjects, (case["key"], r["unit_key"], r["kind"], "touch", touch)
            touched["extra_office_block_touch"] += 1
        if known:
            # The store holds single precision.
            expected = [struct.unpack("f", struct.pack("f", x))[0] for x in proximity["vector"]]
            assert vec is not None and max(abs(a - b) for a, b in zip(vec, expected, strict=True)) < 1e-6, (case["key"], r["unit_key"], "vector")
            touched["vectors"] += 1
        touched["touch_1" if touch else "touch_0"] += 1
    assert edges <= actual, (case["key"], "missing part_of", len(edges - actual))
    assert all(kinds[a] == "office_xml_node" == kinds[b] for a, b, _ in actual - edges), (case["key"], "unexplained part_of", len(actual - edges))
    return {"source": case["key"], "part_of": len(edges), "extra_office_block_edges": len(actual - edges), **touched}


def main() -> None:
    root, evidence = Path(sys.argv[1]), Path(sys.argv[2])
    py = historical(root)
    results, enriched = [], []
    for path in sorted((evidence / "readback").glob("*.json")):
        case = json.loads(path.read_text())
        case["evidence_raw"] = evidence / "originals" / case["key"]
        results.append(compare(py, case))
        enriched.append(enrichment(py, case, json.loads((evidence / "enriched" / path.name).read_text())))
    out = {"oracle": "historical Python writer functions executed from source", "sources": results,
           "positions": sum(r["positions"] for r in results), "relations": sum(r["relations"] for r in results), "enrichment": enriched,
           "part_of": sum(r["part_of"] for r in enriched), "vectors": sum(r.get("vectors", 0) for r in enriched), "mismatches": 0}
    (evidence / "python-oracle.json").write_text(json.dumps(out, indent=2) + "\n")
    print(json.dumps({k: out[k] for k in ("positions", "relations", "part_of", "vectors", "mismatches")}), [(r["source"], r["documented_differences"]) for r in results if r["documented_differences"]])


if __name__ == "__main__":
    main()
