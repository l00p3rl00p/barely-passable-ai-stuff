"""Resolve a configured database name or path consistently."""
import fcntl
import os
import sys
from pathlib import Path


DEFAULT_DATABASE = "jitk-knowledge.lbdb"


def canonical_name(stem):
    return stem if stem.startswith('jitk-') else 'jitk-' + stem


def selected_database(state, migrate=False, name=None):
    state = Path(state).expanduser().resolve()
    db = Path(name or os.environ.get("JITK_DB") or DEFAULT_DATABASE).expanduser()
    explicit_absolute = db.is_absolute()
    if not db.suffix:
        db = db.with_suffix(".lbdb")
    db = state / db
    if db.parent.resolve() == state and db.is_symlink():
        raise ValueError('Database symlinks are not managed')
    db = db.resolve()
    # An explicit absolute path is a binding, not a managed-name alias.
    if explicit_absolute or db.parent != state:
        return db
    canonical = state / (canonical_name(db.stem) + db.suffix)
    legacy = state / (canonical.stem.removeprefix('jitk-') + canonical.suffix)
    if canonical.is_symlink() or legacy.is_symlink():
        raise ValueError('Database symlinks are not managed')
    if canonical.exists() and legacy.exists() and canonical != legacy:
        if migrate:
            print(f'Using {canonical.name}; existing {legacy.name} left unchanged', file=sys.stderr)
        return canonical
    if legacy.exists() and legacy != canonical:
        if not migrate:
            if db == canonical:
                raise ValueError(f"Legacy database {legacy.name} exists; run the installer in keep mode to rename it, or bind its explicit absolute path. No new database created.")
            return legacy
        # Existing native ownership guards; never move a live database or WAL.
        with legacy.with_suffix(legacy.suffix+'.lock').open('a') as old_lock, canonical.with_suffix(canonical.suffix+'.lock').open('a') as new_lock:
            try:
                fcntl.flock(old_lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
                fcntl.flock(new_lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
            except BlockingIOError:
                raise ValueError('Database busy: close its MCP and service before renaming')
            if canonical.exists():
                raise ValueError('Canonical database already exists; no files renamed')
            if legacy.with_suffix(legacy.suffix+'.wal').exists():
                raise ValueError('Database WAL exists; close/checkpoint the existing database before renaming')
            legacy.rename(canonical)
        print(f'Renamed existing database: {legacy.name} -> {canonical.name}', file=sys.stderr)
    return canonical


if __name__ == "__main__":
    print(selected_database(sys.argv[1], migrate='--migrate' in sys.argv[2:]))
