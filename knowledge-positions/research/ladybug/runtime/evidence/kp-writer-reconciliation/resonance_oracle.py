"""Rank the same stored rows with the historical Python writer's own functions and compare.

The functions are cut from the Python source by AST and run unchanged against a real Ladybug
database. The Python engine cannot open the Rust file (storage version 55 against 53), so the
rows the Rust run stored are loaded into a database the Python engine creates.

usage: python resonance_oracle.py <python-writer-dir> <rust-output-dir> <report.json>
"""

import ast
import json
import math
import re
import sys
import tempfile
from collections import Counter
from datetime import date, datetime, timezone
from hashlib import sha256
from pathlib import Path
from typing import Any

import ladybug

source = Path(sys.argv[1]) / "jitk_ladybug.py"
rust_dir, report = Path(sys.argv[2]), Path(sys.argv[3])
tree = ast.parse(source.read_text(encoding="utf-8"))

top = {"words", "identity", "sha", "dump"}
methods = {"activation", "source_position"}
picked: list[ast.stmt] = [n for n in tree.body if isinstance(n, ast.FunctionDef) and n.name in top]
picked += [
    f
    for c in tree.body
    if isinstance(c, ast.ClassDef)
    for f in c.body
    if isinstance(f, ast.FunctionDef) and f.name in methods
]
scope = {"re": re, "math": math, "json": json, "Counter": Counter, "date": date,
         "datetime": datetime, "timezone": timezone, "hashlib": __import__("hashlib"), "sha256": sha256}
exec(compile(ast.Module(body=picked, type_ignores=[]), str(source), "exec"), scope)  # noqa: S102
missing = (top | methods) - set(scope)

data = json.loads((rust_dir / "ranking.json").read_text(encoding="utf-8"))
scratch = tempfile.TemporaryDirectory()
db = ladybug.Database(str(Path(scratch.name) / "ranking.lbdb"))
connection = ladybug.Connection(db)
ITEM = ("id", "sourceKey", "version", "startByte", "endByte", "locationUnit", "spanHash", "kind", "unitKey",
        "active", "touch")
TYPES = ("STRING", "STRING", "STRING", "INT64", "INT64", "STRING", "STRING", "STRING", "STRING", "BOOL", "INT32")
columns = ", ".join(f"{n} {t}" for n, t in zip(ITEM, TYPES))
connection.execute(f"CREATE NODE TABLE JItem({columns}, PRIMARY KEY(id))")
connection.execute("CREATE NODE TABLE JUse(id STRING, item STRING, cue STRING, day STRING, PRIMARY KEY(id))")
for row in data["items"]:
    connection.execute("CREATE (:JItem {" + ", ".join(f"{n}:${n}" for n in ITEM) + "})", dict(zip(ITEM, row)))
for row in data["uses"]:
    connection.execute("CREATE (:JUse {id:$id, item:$item, cue:$cue, day:$day})",
                       dict(zip(("id", "item", "cue", "day"), row)))


class Writer:
    """What the extracted methods read, over the real database."""

    authority = data["authority"]

    def q(self, query, **params):
        result = connection.execute(query, params)
        assert not isinstance(result, list)  # one statement, one result
        rows = []
        while result.has_next():
            rows.append(result.get_next())
        return rows


for name in methods:
    setattr(Writer, name, scope[name])
# Any: the two methods are attached from the historical source, so no static type knows them.
writer: Any = Writer()
cases = data["cases"]
compared, raw_order_differences, mismatches = 0, 0, []
for case in cases:
    raw = writer.activation(case["cue"], case["date"], case["limit"], False)
    # Scores equal to 9 places are one tie (docs/resonance.md tolerance), ranked by id. Python sums
    # in row order, so its last bit can split a tie; that is counted separately, not hidden.
    full = writer.activation(case["cue"], case["date"], 100, False)
    python = sorted(full, key=lambda r: (-round(r["score"], 9), r["id"]))[: case["limit"]]
    raw_order_differences += [r["id"] for r in raw] != [r["id"] for r in python]
    ours = case["results"]
    same = len(python) == len(ours) and all(
        p["id"] == r[0] and abs(p["score"] - r[1]) < 1e-9 and p["cue"] == r[2] and p["count"] == r[3]
        for p, r in zip(python, ours)
    )
    compared += len(ours)
    if not same:
        rows = [[i, p["id"][-6:], p["score"], p["cue"], p["count"], r[0][-6:], r[1], r[2], r[3]]
                for i, (p, r) in enumerate(zip(python, ours))
                if p["id"] != r[0] or abs(p["score"] - r[1]) >= 1e-9 or p["cue"] != r[2] or p["count"] != r[3]]
        mismatches.append({"case": {k: case[k] for k in ("cue", "date", "limit")},
                           "python": len(python), "rust": len(ours), "differences": rows})

summary = {"cases": len(cases), "stored_observations": len(data["uses"]), "ranked_results_compared": compared, "mismatches": mismatches,
           "cases_where_python_split_a_tie_by_rounding": raw_order_differences,
           "engine": ladybug.__version__, "extracted": sorted((top | methods) - missing)}
report.write_text(json.dumps(summary, indent=1) + "\n", encoding="utf-8")
print(json.dumps(summary))
sys.exit(1 if mismatches or not compared else 0)
