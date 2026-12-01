"""Source-only recovery inventory. No source bytes or database backups."""
import json
import os
import subprocess
import sys
from datetime import datetime, timezone
from pathlib import Path
from database_selection import selected_database


def write_inventory(db, root, authority, sources):
    if not isinstance(sources, list) or any(
        not isinstance(s, dict) or not {'key', 'locator', 'mode', 'kind'} <= s.keys()
        for s in sources
    ):
        raise ValueError('Source inventory unavailable; database has not been reset.')
    snapshot_registry(db, root, authority, sources)
    target = Path(db).parent / ('sources-' + datetime.now(timezone.utc).strftime('%Y%m%dT%H%M%S%fZ') + '.bak')
    with os.fdopen(os.open(target, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600), 'w') as out:
        json.dump({'database': str(Path(db).resolve()), 'root': str(root), 'authority': authority, 'sources': sources}, out, indent=2)
        out.write('\n')
    return str(target)


def export_existing(executable, state):
    state = Path(state).resolve()
    from jitk_ladybug_runtime import entrypoint
    sys.path.insert(0, str(entrypoint.HERE))
    from jitk_ladybug import Kit
    db = selected_database(state)
    kit = Kit(db, None, None)
    try:
        return write_inventory(db, kit.root, kit.authority, kit.list_sources())
    finally:
        kit.close()


def reset_database(state, inventory, action):
    # Reuse the installed runtime and its existing database ownership guard.
    from jitk_ladybug_runtime import entrypoint
    sys.path.insert(0, str(entrypoint.HERE))
    from jitk_ladybug import Kit
    state = Path(state).resolve()
    db = selected_database(state)
    manifest = json.loads(Path(inventory).read_text())
    if manifest.get('database') != str(db):
        raise ValueError('Inventory scope does not match the selected database')
    root, authority = Path(manifest['root']), manifest['authority']
    sources = manifest['sources']
    if action == 'refresh' and sources and not os.environ.get('JITK_LADYBUG_EXTRACTOR'):
        raise ValueError('Refresh requires the existing universal extractor; database not reset.')
    kit = Kit(db, root, authority, True)
    try:
        if kit.list_sources() != sources:
            raise ValueError('Source inventory changed; rerun the installer.')
        # Retain the same exclusive ownership lock while closing and removing
        # the derived file. No database backup, migration or source deletion.
        lock = os.dup(kit.lock.fileno())
    finally:
        kit.close()
    try:
        db.unlink()
        db.with_suffix(db.suffix + '.wal').unlink(missing_ok=True)
    finally:
        os.close(lock)
    kit = Kit(db, root, authority, True)
    try:
        if action == 'refresh':
            failures = []
            for source in sources:
                try:
                    if source['kind'] == 'https':
                        result = kit.scan_remote(source['locator'], source['mode'])
                        if result['status'] == 'failed':
                            failures.append(source['key'])
                    else:
                        result = kit.scan(source['key'])
                        if result['status'] != 'complete':
                            failures.append(source['key'])
                except Exception as error:
                    print(f"{source['key']}: {error}", file=sys.stderr)
                    failures.append(source['key'])
            if failures:
                raise RuntimeError(f'Refresh incomplete: {len(failures)} failed sources. Inventory: {inventory}')
        print(f'{action}: {len(kit.list_sources())} source registrations')
    finally:
        kit.close()




def registry_path(db, state=None):
    import hashlib
    state = Path(state or os.environ.get('JITK_HOME', Path.home()/'jitk/jit-ladybug')).resolve()
    binding = hashlib.sha256(os.fsencode(Path(db).resolve())).hexdigest()
    return state/'inventory'/binding/'sources.jsonl'


def registered_sources(db, root, authority):
    path = registry_path(db)
    if not path.is_file():
        return []
    rows = [json.loads(line) for line in path.read_text().splitlines() if line]
    if not rows or rows[0] != {'database':str(Path(db).resolve()),'root':str(root),'authority':authority}:
        raise ValueError('Stored source inventory binding mismatch')
    return rows[1:]


def snapshot_registry(db, root, authority, sources, state=None, now=None):
    """Operational inventory only. Preserve attachments across projection resets."""
    import hashlib
    import tempfile
    from datetime import timedelta
    db = Path(db).resolve()
    state = Path(state or os.environ.get('JITK_HOME', Path.home()/'jitk/jit-ladybug')).resolve()
    binding = hashlib.sha256(os.fsencode(db)).hexdigest()
    today = (now or datetime.now(timezone.utc)).date()
    base = state/'inventory'/binding
    base.mkdir(mode=0o700, parents=True, exist_ok=True)
    current = base/'sources.jsonl'
    header = {'database':str(db), 'root':str(root), 'authority':authority}
    rows = {}
    if current.exists():
        stored = [json.loads(line) for line in current.read_text().splitlines() if line]
        if not stored or stored[0] != header:
            raise ValueError('Stored source inventory binding mismatch; no inventory overwritten')
        rows.update({row['key']:row for row in stored[1:]})
    rows.update({row['key']:row for row in sources})
    body = '\n'.join(json.dumps(row, ensure_ascii=False, sort_keys=True)
                      for row in [header, *[rows[key] for key in sorted(rows)]])+'\n'

    def atomic(path, content):
        if path.exists() and path.read_text() == content:
            return
        fd, temp = tempfile.mkstemp(dir=path.parent, prefix='.inventory-')
        try:
            with os.fdopen(fd, 'w') as out:
                out.write(content)
            os.replace(temp, path)
        finally:
            Path(temp).unlink(missing_ok=True)

    atomic(current, body)
    cutoff = today - timedelta(days=9)
    def daily(folder, suffix, content):
        folder.mkdir(mode=0o700, parents=True, exist_ok=True)
        target = folder/(today.isoformat()+suffix)
        if not target.exists():
            atomic(target, content)
        for old in folder.glob('*'+suffix):
            try:
                day = datetime.strptime(old.name.removesuffix(suffix), '%Y-%m-%d').date()
            except ValueError:
                continue
            if day < cutoff:
                old.unlink()
    daily(base/'backups', '.jsonl', body)
    # Only Ladybug-owned configuration, never client credentials or source bytes.
    from managed_service import Service
    service = Service(state, db)
    config = {}
    for key, path in (('default_database',state/'default-database'),('database_catalog',state/'database-catalog.json'),('service_definition',service.path)):
        if path.is_file():
            config[key] = path.read_text()
    config_base = state/'configuration'/binding
    config_base.mkdir(mode=0o700, parents=True, exist_ok=True)
    daily(config_base/'backups', '.json', json.dumps(config, indent=2)+'\n')
    return current


if __name__ == '__main__':
    if sys.argv[1] == 'export':
        try:
            print(export_existing(sys.argv[2], sys.argv[3]))
        except ValueError as error:
            raise SystemExit(str(error)) from None
    elif sys.argv[1] in ('overwrite', 'refresh'):
        reset_database(sys.argv[2], sys.argv[3], sys.argv[1])
    else:
        raise SystemExit('Unknown source inventory operation')
