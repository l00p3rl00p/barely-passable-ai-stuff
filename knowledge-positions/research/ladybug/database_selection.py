"""Exact database binding; the operator owns the default."""
import os
import sys
from pathlib import Path

DEFAULT_DATABASE = 'jitk-knowledge.lbdb'

def canonical_name(stem):
    return stem if stem.startswith('jitk-') else 'jitk-' + stem

def selected_database(state, migrate=False, name=None):
    state = Path(state).expanduser().resolve()
    value = name or os.environ.get('JITK_DB')
    default = state/'default-database'
    if not value:
        value = default.read_text().strip() if default.is_file() else DEFAULT_DATABASE
    path = Path(value).expanduser()
    if not path.suffix:
        path = path.with_suffix('.lbdb')
    if not path.is_absolute() and len(path.parts)==1:
        nested = state/'databases'/path.stem/path.name
        flat = state/path
        path = nested if nested.exists() or not flat.exists() else flat
    else:
        path = state/path
    if path.is_symlink():
        raise ValueError('Database symlinks are not managed')
    return path.resolve()

def set_default(state, db):
    state = Path(state).resolve()
    db = selected_database(state, name=str(db))
    if not db.is_file():
        raise ValueError('Default must reference an existing database')
    target = state/'default-database'
    tmp = target.with_suffix('.tmp')
    tmp.write_text(str(db)+'\n')
    tmp.replace(target)

if __name__ == '__main__':
    print(selected_database(sys.argv[1]))
