"""Build source-referenced Python/Rust KP-writer AST inventories.

Python uses the standard AST. Rust uses ast-grep's Tree-sitter parser; no text-regex
substitute is accepted. Each Python entry carries a reconciliation disposition id.
"""
from __future__ import annotations

import argparse
import ast
import hashlib
import json
import subprocess
from pathlib import Path
from typing import Any

PY_FILES = (
    "jitk_ladybug.py",
    "native_observations.py",
    "compact_record.py",
    "native_bulk.py",
    "native_values.py",
)
RUST_FILES = ("admit.rs", "db.rs", "schema.rs", "obs_stream.rs", "values.rs", "maintain.rs", "touch1.rs")
NODE_TYPES = (ast.FunctionDef, ast.AsyncFunctionDef, ast.Call, ast.If, ast.Match, ast.For, ast.While, ast.With, ast.Try, ast.Raise, ast.Return, ast.Assert)
PY_OWNERS = {
    "jitk_ladybug.py": {
        "identity", "dump", "sha", "__init__", "__enter__", "__exit__", "tx", "q", "key", "path", "source_bytes", "remote_meta",
        "unpack_row", "reconstruct_relations", "records", "save", "edge_references", "edge", "admission_units", "make_records",
        "store_observation", "store_observations", "read_observation", "scan_one", "scan_batch", "admit_pending", "observed_edge_gaps",
        "repair_observed_edges", "reconcile_observed_edges", "finalize_scan", "checkpoint_if_needed", "observed_link", "link_sources", "scan",
        "rescan", "rescan_many", "reconcile_lifecycle",
    },
    "native_observations.py": {"stable_unit", "stable_observation", "stable_observation_digest", "writer_units", "parse", "decode_payload"},
    "compact_record.py": {"nullable", "pack_finding", "unpack_finding", "pack", "unpack", "pack_edge", "unpack_edge", "knowledge_input"},
    "native_bulk.py": {"execute", "copy_table"},
    "native_values.py": {"encode", "decode"},
}


def disposition(owner: str, source: str) -> str:
    groups = {
        "REC-IDENTITY": {"identity", "make_records", "records"},
        "REC-TRANSACTION": {"tx", "admit_pending", "scan_batch", "scan", "rescan", "rescan_many"},
        "REC-NATIVE": {"store_observation", "store_observations", "read_observation", "stable_observation", "stable_observation_digest", "parse"},
        "REC-VALUES": {"encode", "decode", "pack", "unpack", "pack_edge", "unpack_edge", "save"},
        "REC-RELATIONS": {"edge", "observed_edge_gaps", "repair_observed_edges", "reconcile_observed_edges", "observed_link", "link_sources", "reconstruct_relations"},
        "REC-UNITS": {"writer_units", "admission_units", "make_records", "knowledge_input"},
        "REC-PUBLICATION": {"enter", "exit", "finalize_scan", "checkpoint_if_needed"},
    }
    for key, names in groups.items():
        if owner in names:
            return key
    if source in {"native_bulk.py", "native_values.py", "compact_record.py"}:
        return "REC-NATIVE-STORAGE"
    return "REC-SUPPORTING"


class PyVisitor(ast.NodeVisitor):
    def __init__(self, path: Path, relative: str):
        self.path, self.relative = path, relative
        self.text = path.read_text()
        self.owner: list[str] = []
        self.rows: list[dict[str, Any]] = []

    def generic_visit(self, node: ast.AST) -> None:
        pushed = isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef))
        node_owner = node.name if pushed else (self.owner[-1] if self.owner else "<module>")
        if isinstance(node, NODE_TYPES) and hasattr(node, "lineno") and node_owner in PY_OWNERS[self.path.name]:
            segment = ast.get_source_segment(self.text, node) or type(node).__name__
            self.rows.append({
                "implementation": "python-history",
                "source": self.relative,
                "owner": node_owner,
                "ast_kind": type(node).__name__,
                "start_line": node.lineno,
                "end_line": getattr(node, "end_lineno", node.lineno),
                "source_sha256": hashlib.sha256(segment.encode()).hexdigest(),
                "source_excerpt": " ".join(segment.split())[:300],
                "disposition_id": disposition(node_owner, self.path.name),
            })
        if pushed:
            self.owner.append(node.name)
        super().generic_visit(node)
        if pushed:
            self.owner.pop()


def python_rows(root: Path) -> list[dict[str, Any]]:
    rows: list[dict[str, Any]] = []
    for name in PY_FILES:
        path = root / name
        tree = ast.parse(path.read_text(), filename=str(path))
        visitor = PyVisitor(path, name)
        visitor.visit(tree)
        rows.extend(visitor.rows)
    return rows


def ast_grep(pattern: str, path: Path) -> list[dict[str, Any]]:
    run = subprocess.run(
        ["ast-grep", "--lang", "rust", "--pattern", pattern, "--json=stream", str(path)],
        check=False,
        text=True,
        capture_output=True,
    )
    if run.returncode not in (0, 1):
        raise RuntimeError(run.stderr)
    return [json.loads(line) for line in run.stdout.splitlines() if line.startswith("{")]


def rust_rows(root: Path) -> list[dict[str, Any]]:
    rows: list[dict[str, Any]] = []
    for name in RUST_FILES:
        path = root / name
        functions = ast_grep("fn $F($$$ARGS) { $$$BODY }", path)
        ranges = [(x["range"]["start"]["line"], x["range"]["end"]["line"], x["metaVariables"]["single"]["F"]["text"]) for x in functions]
        matches: list[tuple[str, dict[str, Any]]] = []
        for kind, pattern in (("function", "fn $F($$$ARGS) { $$$BODY }"), ("call", "$F($$$ARGS)"), ("condition", "if $COND { $$$BODY }"), ("branch", "match $VALUE { $$$ARMS }")):
            matches.extend((kind, x) for x in ast_grep(pattern, path))
        for kind, item in matches:
            start = item["range"]["start"]["line"]
            owner = next((fn for a, b, fn in sorted(ranges, key=lambda r: r[1] - r[0]) if a <= start <= b), "<module>")
            excerpt = " ".join(item["text"].split())
            rows.append({
                "implementation": "rust-current",
                "source": name,
                "owner": owner,
                "ast_kind": kind,
                "start_line": start + 1,
                "end_line": item["range"]["end"]["line"] + 1,
                "source_sha256": hashlib.sha256(item["text"].encode()).hexdigest(),
                "source_excerpt": excerpt[:300],
                "governance_state": "implemented",
            })
    return sorted(rows, key=lambda r: (r["source"], r["start_line"], r["ast_kind"], r["source_sha256"]))


def write_jsonl(path: Path, rows: list[dict[str, Any]]) -> None:
    path.write_text("".join(json.dumps(row, sort_keys=True, separators=(",", ":")) + "\n" for row in rows))


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--python-root", type=Path, required=True)
    parser.add_argument("--rust-root", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    args.output.mkdir(parents=True, exist_ok=True)
    py = python_rows(args.python_root)
    rust = rust_rows(args.rust_root)
    write_jsonl(args.output / "python-writer-inventory.jsonl", py)
    write_jsonl(args.output / "rust-writer-inventory.jsonl", rust)
    print(json.dumps({"python_entries": len(py), "rust_entries": len(rust), "python_files": list(PY_FILES), "rust_files": list(RUST_FILES)}, sort_keys=True))


if __name__ == "__main__":
    main()
