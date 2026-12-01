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
    from jitk_ladybug import Kit
    db = selected_database(state)
    kit = Kit(db, None, None)
    try:
        return write_inventory(db, kit.root, kit.authority, kit.list_sources())
    finally:
        kit.close()


def reset_database(state, inventory, action):
    # Reuse the installed runtime and its existing database ownership guard.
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
    # Build the replacement alongside the original. Publish only after a
    # successful native close/checkpoint; an interrupted refresh leaves the
    # original projection and the source manifest intact.
    import tempfile
    import shutil
    kit = Kit(db, root, authority, True, allow_create=False)
    lock = file_lock = None
    prefix = '.' + db.name + '.rebuild-'
    try:
        if kit.list_sources() != sources:
            raise ValueError('Source inventory changed; rerun the installer.')
        kit.verify_file_identity()
        identity = kit.file_identity
        lock = os.dup(kit.lock.fileno())
        file_lock = os.dup(kit.file_lock)
        for abandoned in db.parent.glob(prefix+'*'):
            if abandoned.is_dir() and not abandoned.is_symlink():
                shutil.rmtree(abandoned)
        with tempfile.TemporaryDirectory(dir=db.parent,prefix=prefix) as folder:
            stage = Path(folder)/db.name
            replacement = Kit(stage, root, authority, True, remote_credential_db=db)
            try:
                if action == 'refresh':
                    failures = []
                    for source in sources:
                        try:
                            if source['kind'] in ('https','dropbox'):
                                result = replacement.scan_remote(source['locator'], source['mode'], parser_hint=source.get('parser_hint'))
                            else:
                                result = replacement.scan(source['key'])
                            if result['status'] not in ('complete','admitted','unchanged'):
                                failures.append(source['key'])
                        except Exception as error:
                            print(f"{source['key']}: {error}",file=sys.stderr)
                            failures.append(source['key'])
                    if failures:
                        raise RuntimeError(f'Refresh incomplete: {len(failures)} failed sources; original database unchanged. Inventory: {inventory}')
                count = len(replacement.list_sources())
                replacement.q('CHECKPOINT')
            finally:
                replacement.close()
            kit.verify_file_identity()
            kit.q('CHECKPOINT')
            kit.close()
            kit = None
            if sys.platform == 'darwin':
                # Native owner has closed; hold the original inode through publication.
                import fcntl
                try: fcntl.flock(file_lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
                except BlockingIOError: raise ValueError('database_busy: native file already owned')
            info = db.stat()
            if (info.st_dev, info.st_ino) != identity:
                raise ValueError('Database moved or replaced; reset cancelled')
            for path in (db,stage):
                wal = path.with_suffix(path.suffix+'.wal')
                if wal.exists() and wal.stat().st_size:
                    raise RuntimeError('Nonempty WAL after checkpoint; replacement cancelled')
                wal.unlink(missing_ok=True)
            locked=os.fstat(lock); actual=db.with_suffix(db.suffix+'.lock').stat()
            if (locked.st_dev,locked.st_ino)!=(actual.st_dev,actual.st_ino):
                raise RuntimeError('Database lock moved during rebuild; replacement cancelled')
            os.replace(stage,db)
            print(f'{action}: {count} source registrations')
    finally:
        if kit is not None:
            kit.close()
        if lock is not None:
            os.close(lock)
        if file_lock is not None: os.close(file_lock)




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


def validate_configuration_destination(db):
    import tomllib
    db=Path(db).resolve(); path=db.parent/(db.stem+'.toml')
    if path.is_symlink():
        raise ValueError('Metadata destination is a symlink; unrelated file preserved')
    if path.exists():
        content=path.read_text()
        try: previous=tomllib.loads(content)
        except ValueError: previous={}
        if not content.startswith('# Export of actual registrations, not a runtime dependency.') or previous.get('path')!=str(db):
            raise ValueError('Unowned configuration file exists; it has not been overwritten')


def export_configuration(db, registrations):
    db=Path(db).resolve()
    validate_configuration_destination(db)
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
    validate_configuration_destination(db)
    if current.is_symlink(): raise ValueError('Source export destination is a symlink')
    if current.exists():
        try: previous=json.loads(current.read_text().splitlines()[0])
        except (ValueError,IndexError): previous={}
        if previous.get('database')!=str(db): raise ValueError('Unowned source export exists; preserved')
    atomic(current,body)
    config=export_configuration(db,live_registrations().get(str(db),{}))
    backups=db.parent/'backups'
    if backups.is_symlink(): raise ValueError('Backup directory is a symlink; not writing external files')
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
            if day<cutoff and not old.is_symlink():
                try:
                    if old.suffix=='.toml':
                        import tomllib
                        content=old.read_text(); owned=content.startswith('# Export of actual registrations, not a runtime dependency.') and tomllib.loads(content).get('path')==str(db)
                    else:
                        owned=json.loads(old.read_text().splitlines()[0]).get('database')==str(db)
                except (ValueError,OSError,IndexError,AttributeError): owned=False
                if owned: old.unlink()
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
