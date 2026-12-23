"""Independent expectation: run the historical Python writer's own functions on the observations
the Rust writer admitted, and compare with what was read back from the Ladybug store.

The functions are taken from the historical sources by AST and executed unchanged, so no Ladybug
or Arrow package is imported. Usage: oracle.py <python-writer-dir> <evidence-dir>
"""

from __future__ import annotations

import ast
import hashlib
import json
import sys
from collections import Counter
from pathlib import Path
from types import SimpleNamespace
from typing import Any

WANTED = {
    "jitk_ladybug.py": {"dump", "sha", "identity", "admission_units", "make_records"},
    "native_observations.py": {"decode_payload", "writer_units", "stable_unit"},
}


def historical(root: Path) -> dict[str, Any]:
    scope: dict[str, Any] = {"hashlib": hashlib, "json": json}
    for name, wanted in WANTED.items():
        tree = ast.parse((root / name).read_text())
        found = [n for n in ast.walk(tree) if isinstance(n, ast.FunctionDef) and n.name in wanted]
        missing = wanted - {n.name for n in found}
        assert not missing, f"{name}: {missing}"
        exec(compile(ast.Module(body=list(found), type_ignores=[]), name, "exec"), scope)  # noqa: S102
    source = (root / "native_observations.py").read_text()
    kinds = ast.parse((root / "jitk_ladybug.py").read_text())
    for node in ast.walk(kinds):
        if isinstance(node, ast.Assign) and any(getattr(t, "id", "") == "TEXT_OUTPUT_KINDS" for t in node.targets):
            scope["TEXT_OUTPUT_KINDS"] = ast.literal_eval(node.value)
    assert source and "TEXT_OUTPUT_KINDS" in scope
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


def main() -> None:
    root, evidence = Path(sys.argv[1]), Path(sys.argv[2])
    py = historical(root)
    results = []
    for path in sorted((evidence / "readback").glob("*.json")):
        case = json.loads(path.read_text())
        case["evidence_raw"] = evidence / "originals" / case["key"]
        results.append(compare(py, case))
    out = {"oracle": "historical Python writer functions executed from source", "sources": results,
           "positions": sum(r["positions"] for r in results), "relations": sum(r["relations"] for r in results), "mismatches": 0}
    (evidence / "python-oracle.json").write_text(json.dumps(out, indent=2) + "\n")
    print(json.dumps({k: out[k] for k in ("positions", "relations", "mismatches")}), [(r["source"], r["documented_differences"]) for r in results if r["documented_differences"]])


if __name__ == "__main__":
    main()
