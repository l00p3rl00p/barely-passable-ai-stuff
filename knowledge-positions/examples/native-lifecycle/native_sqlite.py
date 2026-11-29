"""Runnable, limited SDF example. Real SQLite, no dependencies or LLM."""
import hashlib
import json
import re
import sqlite3
import tempfile
from pathlib import Path

PROFILE = "example-json-sha256-v1"
RULE = "sqlite-parent-cte-v1"
VECTOR = "example-signed-word-count-8-v1"


def canonical(value):
    # Fixture profile: JSON strings, arrays, objects and integers; no floats.
    return json.dumps(value, ensure_ascii=False, sort_keys=True, separators=(",", ":"))


def sha(data):
    return hashlib.sha256(data).hexdigest()


def digest(value):
    return sha(canonical(value).encode())


def hashes(author, accepted):
    a = {k: digest(v) for k, v in author.items()}
    m = {k: digest(v) for k, v in accepted.items()}
    return {"profile": PROFILE, "author": a, "machine": m,
            "knowledge": digest({"author": a, "machine": m})}


def vector(author, accepted):
    # SQLite has no built-in portable feature hash; implement only this gap.
    words = re.findall(r"[a-z0-9]+", canonical([author, accepted]).lower())
    result = [0] * 8
    for word in words:
        h = hashlib.sha256(word.encode()).digest()
        result[h[0] % 8] += 1 if h[1] & 1 else -1
    return {"method": VECTOR, "dimensions": 8, "normalization": "none",
            "input_sha256": digest([author, accepted]), "values": result}


SCHEMA = """
PRAGMA foreign_keys=ON;
CREATE TABLE item (
  id TEXT PRIMARY KEY, source_version TEXT NOT NULL, unit TEXT UNIQUE NOT NULL,
  parent TEXT REFERENCES item(id), author TEXT NOT NULL CHECK(json_valid(author)),
  accepted TEXT NOT NULL DEFAULT '{}' CHECK(json_valid(accepted)),
  touches INTEGER NOT NULL DEFAULT 0 CHECK(touches BETWEEN 0 AND 3),
  gate_baseline TEXT NOT NULL DEFAULT '{}' CHECK(json_valid(gate_baseline)),
  resonance TEXT NOT NULL DEFAULT '{}' CHECK(json_valid(resonance)),
  access TEXT CHECK(access IS NULL OR json_valid(access))
);
"""
# Native recursive CTE traverses stored relationships; no Python graph,
# no duplicate hierarchy, no new data store. A cycle/disconnected node has no
# root path and is reported as incomplete.
PATHS = """
WITH RECURSIVE tree(id, path) AS (
  SELECT id, json_array(unit) FROM item WHERE parent IS NULL
  UNION ALL
  SELECT i.id, json_insert(t.path, '$[#]', i.unit)
    FROM item i JOIN tree t ON i.parent=t.id
)
SELECT i.*, t.path FROM item i LEFT JOIN tree t ON t.id=i.id ORDER BY i.unit
"""


def fixture_source(source):
    raw = source.read_bytes()
    version = sha(raw)
    units = json.loads(raw)
    by_unit = {}
    for u in units:
        if u["unit"] in by_unit or ("parent" in u and u["parent"] not in by_unit):
            raise ValueError("fixture units must be unique and parent-before-child")
        by_unit[u["unit"]] = u
    ids = {u["unit"]: "ukc:v1:" + digest(
        ["ukc/1", "fixture:example", source.name, version, "structured_unit",
         "json-fixture:" + u["unit"]]) for u in units}
    return version, by_unit, ids


def admit(db, source):
    version, units, ids = fixture_source(source)
    with db:
        for u in units.values():
            db.execute("""INSERT INTO item(id,source_version,unit,parent,author)
                          VALUES(?,?,?,?,?) ON CONFLICT(id) DO NOTHING""",
                       (ids[u["unit"]], version, u["unit"],
                        ids[u["parent"]] if "parent" in u else None, canonical(u["author"])))


def inspect(db, source):
    version, units, ids = fixture_source(source)
    rows = list(db.execute(PATHS))
    current = {row["unit"]: row for row in rows if row["source_version"] == version}
    invalid = set(current) != set(units)
    for unit, row in current.items():
        if unit not in units:
            invalid = True
            continue
        u = units[unit]
        parent = ids[u["parent"]] if "parent" in u else None
        if (row["id"], row["parent"], row["author"]) != (ids[unit], parent, canonical(u["author"])):
            invalid = True
    for row in rows:
        author, accepted = json.loads(row["author"]), json.loads(row["accepted"])
        if row["source_version"] != version:
            yield row, "stale", None
        elif invalid:
            yield row, "source coverage or evidence mismatch", None
        elif row["path"] is None:
            yield row, "unresolved hierarchy", None
        else:
            desired = canonical({"owner": RULE,
                                 "hashes": hashes(author, accepted),
                                 "proximity": vector(author, accepted)})
            if row["access"] is None:
                state = "missing"
            elif row["access"] == desired:
                state = "current"
            elif json.loads(row["access"]).get("owner") == RULE:
                state = "derived mismatch"
            else:
                state = "unattributed"
            yield row, state, desired


def enrich(db, source):
    # Native transaction serializes this small example; explicit precondition
    # guards the initial additive-only write. No accepted or source data changes.
    changed = 0
    with db:
        db.execute("BEGIN IMMEDIATE")
        for row, state, desired in list(inspect(db, source)):
            if state == "missing" and row["touches"] == 0:
                changed += db.execute(
                    "UPDATE item SET access=?, touches=1 WHERE id=? AND access IS NULL AND touches=0",
                    (desired, row["id"])).rowcount
    return changed


def audit(db, source):
    # Native integrity and foreign-key checks plus derived access inspection.
    version, units, _ = fixture_source(source)
    present = {r[0] for r in db.execute("SELECT unit FROM item WHERE source_version=?", (version,))}
    return {"integrity": db.execute("PRAGMA integrity_check").fetchone()[0],
            "foreign_key_errors": len(list(db.execute("PRAGMA foreign_key_check"))),
            "missing_current_units": sorted(set(units) - present),
            "items": {row["unit"]: state for row, state, _ in inspect(db, source)}}


def reconcile(db, source, *, apply=False):
    if not apply:
        return audit(db, source)
    changed = 0
    with db:
        db.execute("BEGIN IMMEDIATE")
        for row, state, desired in list(inspect(db, source)):
            if row["touches"] >= 1 and state in {"derived mismatch", "missing"}:
                changed += db.execute("UPDATE item SET access=? WHERE id=? AND access IS ?",
                                      (desired, row["id"], row["access"])).rowcount
            # This fixture declares the access column exclusively derived; a
            # missing value can be rebuilt. Touch 0 belongs to enrich.
    return changed


def protected(db):
    return [tuple(r) for r in db.execute(
        "SELECT id,source_version,parent,author,accepted,touches,gate_baseline,resonance FROM item ORDER BY id")]


def main():
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        source = root / "source.json"
        source.write_text(canonical([
            {"unit": "assembly", "author": {"text": "Assembly instructions"}},
            {"unit": "bolt", "parent": "assembly", "author": {"text": "Bolt size 10"}},
        ]), encoding="utf-8")
        db = sqlite3.connect(root / "knowledge.sqlite")
        db.row_factory = sqlite3.Row
        db.executescript(SCHEMA)
        admit(db, source)
        admit(db, source)
        assert db.execute("SELECT count(*) FROM item").fetchone()[0] == 2
        assert enrich(db, source) == 2
        before = db.total_changes
        assert enrich(db, source) == 0 and db.total_changes == before
        bolt = db.execute("SELECT * FROM item WHERE unit='bolt'").fetchone()
        assert json.loads(next(row["path"] for row in db.execute(PATHS) if row["unit"] == "bolt")) == ["assembly", "bolt"]
        initial = json.loads(bolt["access"])["hashes"]
        print("enrichment:", {"items": 2, "repeat_writes": 0, "path": ["assembly", "bolt"]})
        # A supplied, independently accepted discovery fixture (not generated by
        # this example). The actual accept operation, its evidence and review
        # belong to a separate intelligence contract; this is an input scenario.
        with db:
            db.execute("UPDATE item SET accepted=?, touches=2, resonance=? WHERE unit='bolt'",
                       (canonical({"reviewed_note": {"text": "Bolt is identified by size",
                                                     "evidence": "fixture:bolt"}}),
                        canonical({"activity": {"2026-01-01": 1}})))
        preserved = protected(db)
        before = db.total_changes
        result = reconcile(db, source)
        assert result["items"]["bolt"] == "derived mismatch"
        assert db.total_changes == before
        assert reconcile(db, source, apply=True) == 1
        assert protected(db) == preserved
        updated = json.loads(db.execute("SELECT access FROM item WHERE unit='bolt'").fetchone()[0])["hashes"]
        assert initial["author"] == updated["author"]
        assert initial["machine"] != updated["machine"]
        assert initial["knowledge"] != updated["knowledge"]
        # Actual native integrity failure: a transaction violates the touch CHECK.
        try:
            with db:
                db.execute("UPDATE item SET touches=4 WHERE unit='bolt'")
        except sqlite3.IntegrityError:
            pass
        else:
            raise AssertionError("native constraint failed to reject invalid touch")
        assert protected(db) == preserved
        assert reconcile(db, source, apply=True) == 0
        with db:
            db.execute("UPDATE item SET access=NULL WHERE unit='assembly'")
        assert audit(db, source)["items"]["assembly"] == "missing"
        assert reconcile(db, source, apply=True) == 1
        assert protected(db) == preserved
        assert reconcile(db, source, apply=True) == 0
        print("maintenance:", {"audit": result, "repaired": 2, "repeat_writes": 0,
                               "preserved": True, "native_constraint": "rejected"})
        # Real native corruption even if physical source bytes remain unchanged.
        original_author = db.execute("SELECT author FROM item WHERE unit='bolt'").fetchone()[0]
        original_parent = db.execute("SELECT parent FROM item WHERE unit='bolt'").fetchone()[0]
        with db:
            db.execute("UPDATE item SET author=?, parent=NULL WHERE unit='bolt'", (canonical({"text": "corrupted"}),))
        corrupted = protected(db)
        assert set(audit(db, source)["items"].values()) == {"source coverage or evidence mismatch"}
        assert reconcile(db, source, apply=True) == 0 and protected(db) == corrupted
        # Explicitly restore the fixture to exercise the separate stale-source test.
        with db:
            db.execute("UPDATE item SET author=?, parent=? WHERE unit='bolt'", (original_author, original_parent))
        assert protected(db) == preserved
        print("corruption:", {"unresolved": 2, "repair_writes": 0})
        # Explicit full projection reset: keep a supplied accepted discovery
        # outside the disposable database and replay only the same source/ID.
        saved = db.execute("SELECT * FROM item WHERE unit='bolt'").fetchone()
        durable = root / "accepted-finding.json"
        durable.write_text(canonical({k: saved[k] for k in
                           ("id", "source_version", "author", "accepted", "touches")}), encoding="utf-8")
        ids_before = {r[0] for r in db.execute("SELECT id FROM item")}
        with db:
            db.execute("DELETE FROM item")
        assert db.execute("SELECT count(*) FROM item").fetchone()[0] == 0
        admit(db, source)
        assert enrich(db, source) == 2
        retained = json.loads(durable.read_text())
        assert retained["source_version"] == sha(source.read_bytes())
        with db:
            assert db.execute("""UPDATE item SET accepted=?, touches=?
                                  WHERE id=? AND source_version=? AND author=? AND touches=1""",
                              (retained["accepted"], retained["touches"], retained["id"],
                               retained["source_version"], retained["author"])).rowcount == 1
        assert reconcile(db, source, apply=True) == 1
        assert {r[0] for r in db.execute("SELECT id FROM item")} == ids_before
        replayed = db.execute("SELECT accepted,access,resonance FROM item WHERE unit='bolt'").fetchone()
        assert replayed["accepted"] == retained["accepted"]
        assert json.loads(replayed["access"])["hashes"] == updated
        assert json.loads(replayed["resonance"]) == {}  # reset selected learned use too
        preserved = protected(db)
        print("reset:", {"rebuilt": 2, "same_ids": True, "retained_discovery": True, "resonance_reset": True})
        # Physical source change must be reported, not silently revalidated.
        source.write_text(source.read_text() + "\n", encoding="utf-8")
        assert set(audit(db, source)["items"].values()) == {"stale"}
        assert reconcile(db, source, apply=True) == 0
        assert protected(db) == preserved
        print("source change:", {"stale": 2, "repair_writes": 0})
        db.close()


if __name__ == "__main__":
    main()
