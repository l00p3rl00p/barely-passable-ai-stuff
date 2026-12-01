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
    backup_dir = Path(db).parent/'backups'
    backup_dir.mkdir(mode=0o700,parents=True,exist_ok=True)
    target = backup_dir / (Path(db).stem+'-sources-' + datetime.now(timezone.utc).strftime('%Y%m%dT%H%M%S%fZ') + '.bak')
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
    db=Path(db).resolve()
    return db.parent/(db.stem+'-sources.jsonl')


def atomic(path, content):
    import tempfile
    path.parent.mkdir(mode=0o700,parents=True,exist_ok=True)
    if path.is_file() and path.read_text()==content:
        return
    fd,temp=tempfile.mkstemp(dir=path.parent,prefix='.metadata-')
    try:
        with os.fdopen(fd,'w') as out:
            out.write(content)
        os.replace(temp,path)
    finally:
        Path(temp).unlink(missing_ok=True)


def export_configuration(db, registrations):
    db=Path(db).resolve()
    path=db.parent/(db.stem+'.toml')
    lines=['# Export of actual registrations, not a runtime dependency.',
           'name = '+json.dumps(db.stem), 'path = '+json.dumps(str(db))]
    for client, entry in sorted(registrations.items()):
        lines.extend(['','[registrations.'+client+']','name = '+json.dumps(entry['name'])])
        if entry.get('port') is not None:
            lines.append('port = '+str(int(entry['port'])))
    atomic(path,'\n'.join(lines)+'\n')
    return path


def snapshot_registry(db, root, authority, sources, state=None, now=None):
    """Export native source inventory only; never read it into MCP discovery."""
    from datetime import timedelta
    from database_management import live_registrations
    db=Path(db).resolve()
    today=(now or datetime.now(timezone.utc)).date()
    current=registry_path(db,state)
    header={'database':str(db),'root':str(root),'authority':authority}
    body='\n'.join(json.dumps(row,ensure_ascii=False,sort_keys=True)
                   for row in [header,*sorted(sources,key=lambda row:row['key'])])+'\n'
    atomic(current,body)
    config=export_configuration(db,live_registrations().get(str(db),{}))
    backups=db.parent/'backups'
    backups.mkdir(mode=0o700,parents=True,exist_ok=True)
    cutoff=today-timedelta(days=9)
    for original in (current,config):
        prefix=original.stem+'-'
        daily=backups/(prefix+today.isoformat()+original.suffix)
        if not daily.exists():
            atomic(daily,original.read_text())
        for old in backups.glob(prefix+'*'+original.suffix):
            try:
                day=datetime.strptime(old.name[len(prefix):-len(original.suffix)],'%Y-%m-%d').date()
            except ValueError:
                continue
            if day<cutoff:
                old.unlink()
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
