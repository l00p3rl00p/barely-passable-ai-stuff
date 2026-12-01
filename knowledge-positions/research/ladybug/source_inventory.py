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
    target = Path(db).parent / ('sources-' + datetime.now(timezone.utc).strftime('%Y%m%dT%H%M%S%fZ') + '.bak')
    with os.fdopen(os.open(target, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600), 'w') as out:
        json.dump({'database': str(Path(db).resolve()), 'root': str(root), 'authority': authority, 'sources': sources}, out, indent=2)
        out.write('\n')
    for old in sorted(target.parent.glob('sources-*.bak'), reverse=True)[20:]:
        old.unlink()
    return str(target)


def export_existing(executable, state):
    state = Path(state).resolve()
    db, root = selected_database(state), state / 'sources'
    raw = subprocess.check_output([str(executable), '--db', str(db), '--root', str(root),
                                   '--authority', 'jitk', 'list_sources'], text=True)
    result = json.loads(raw)
    if isinstance(result, dict):
        code = result.get('code', 'unknown')
        message = result.get('message', result.get('detail', 'Unexpected inventory response'))
        if code == 'database_busy':
            raise ValueError(f'{db.name} is in use. Close the IDE or MCP client currently using this database to release its MCP connection, then rerun the installer. Other IDEs can remain open. No database was changed.')
        raise ValueError(f'Source inventory failed ({code}): {message}. No database was reset.')
    return write_inventory(db, root, 'jitk', result)


def reset_database(state, inventory, action):
    # Reuse the installed runtime and its existing database ownership guard.
    from jitk_ladybug_runtime import entrypoint
    sys.path.insert(0, str(entrypoint.HERE))
    from jitk_ladybug import Kit
    state = Path(state).resolve()
    db, root = selected_database(state), state / 'sources'
    manifest = json.loads(Path(inventory).read_text())
    if manifest.get('database') != str(db) or manifest['root'] != str(root) or manifest['authority'] != 'jitk':
        raise ValueError('Inventory scope does not match the selected database')
    sources = manifest['sources']
    if action == 'refresh' and sources and not os.environ.get('JITK_LADYBUG_EXTRACTOR'):
        raise ValueError('Refresh requires the existing universal extractor; database not reset.')
    kit = Kit(db, root, 'jitk', True)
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
    kit = Kit(db, root, 'jitk', True)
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
