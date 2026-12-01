"""Resolve a configured database name or path consistently."""
import os
import sys
from pathlib import Path

def selected_database(state):
    db = Path(os.environ.get("JITK_DB") or "knowledge.lbdb").expanduser()
    if not db.suffix:
        db = db.with_suffix(".lbdb")
    return (Path(state) / db).resolve()

if __name__ == "__main__":
    print(selected_database(sys.argv[1]))
