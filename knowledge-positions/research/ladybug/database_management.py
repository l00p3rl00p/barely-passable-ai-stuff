"""Local database management: no federation or separate installation."""
import json
import fcntl
import tempfile
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path
from database_selection import canonical_name, selected_database, set_default


def home():
    return Path(os.environ.get('JITK_HOME', Path.home() / 'jitk/jit-ladybug')).expanduser().resolve()


def named_database(name):
    candidate = Path(name).expanduser()
    if candidate.is_absolute():
        path = selected_database(home(), name=str(candidate))
        return path.stem, path
    if not re.fullmatch(r'[A-Za-z0-9_-]+(?:\.lbdb)?', name):
        raise ValueError('Use a database name containing letters, digits, hyphens or underscores')
    stem = name.removesuffix('.lbdb')
    exact = home() / (stem + '.lbdb')
    path = selected_database(home(), name=str(exact))
    if path.is_symlink():
        raise ValueError('Database symlinks are not managed')
    return path.stem, path


def catalog():
    path = home()/'database-catalog.json'
    return json.loads(path.read_text()) if path.is_file() else {}


def remember_database(path, client=None, connection=None, port=None):
    path = Path(path).resolve()
    state = home()
    state.mkdir(parents=True, exist_ok=True)
    with (state/'database-catalog.lock').open('a') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        rows = catalog()
        row = rows.setdefault(str(path), {'name':path.stem,'registrations':{}})
        if client:
            row['registrations'][client] = {'name':connection,'port':port}
        fd, temp = tempfile.mkstemp(dir=state, prefix='.catalog-')
        try:
            with os.fdopen(fd,'w') as out:
                json.dump(rows,out,indent=2)
                out.write('\n')
            os.replace(temp,state/'database-catalog.json')
        finally:
            Path(temp).unlink(missing_ok=True)


def list_databases(active=None):
    from source_inventory import registry_path
    rows = []
    saved = catalog()
    paths = {str(p.resolve()) for p in home().glob('*.lbdb') if p.is_file() and not p.is_symlink()} | set(saved)
    for path in sorted(paths):
        p=Path(path)
        entry=saved.get(path,{})
        rows.append({'name':p.stem,'path':path,'mcp_name':p.stem,
                     'active':p.resolve()==active,'exists':p.is_file(),
                     'source_inventory':str(registry_path(p)),
                     'registrations':entry.get('registrations',{})})
    return rows


def create_database(name):
    from jitk_ladybug import Kit
    stem, path = named_database(name)
    if path.exists():
        if not path.is_file():
            raise ValueError('Database path is not a file')
        remember_database(path)
        return {'name': stem, 'created': False}
    root = home() / 'sources'
    root.mkdir(parents=True, exist_ok=True)
    kit = Kit(path, root, 'jitk')
    kit.close()
    remember_database(path)
    return {'name': stem, 'created': True}


def register_database(name, client):
    stem, path = named_database(name)
    return register_connection(path, client)


def register_connection(path, client, replace=False, shared_port=None, connection_name=None):
    path = Path(path).resolve()
    stem = path.stem
    if not re.fullmatch(r'[A-Za-z0-9_-]+', stem):
        raise ValueError('Database name must be a valid MCP name')
    connection = connection_name or stem
    if not re.fullmatch(r'[A-Za-z0-9_-]+', connection):
        raise ValueError('Invalid MCP connection name')
    if not path.is_file():
        raise ValueError('Create the database first')
    binary = home() / 'bin/jitk-ladybug'
    if not binary.is_file():
        raise ValueError('Install Ladybug first')
    env = {'JITK_HOME': str(home()), 'JITK_DB': str(path)}
    for key in ('JITK_PDFIUM_LIB', 'JITK_LADYBUG_EXTRACTOR'):
        if os.environ.get(key):
            env[key] = os.environ[key]
    launch_args = [] if shared_port is None else ['shared-proxy', str(shared_port)]
    if client == 'codex':
        cmd = shutil.which('codex')
        if not cmd: raise ValueError('Codex not installed')
        if not replace and subprocess.run([cmd, 'mcp', 'get', connection], capture_output=True).returncode == 0:
            raise ValueError('Connection name already registered; inspect it before changing it')
        args = [cmd, 'mcp', 'add', connection]
        for key, value in env.items(): args += ['--env', key+'='+value]
        args += ['--', str(binary), *launch_args]
    elif client == 'claude':
        cmd = shutil.which('claude')
        if not cmd: raise ValueError('Claude Code not installed')
        if subprocess.run([cmd, 'mcp', 'get', connection], capture_output=True).returncode == 0:
            if not replace: raise ValueError('Connection name already registered; inspect it before changing it')
            subprocess.run([cmd, 'mcp', 'remove', connection, '--scope', 'user'], check=True)
        args = [cmd, 'mcp', 'add', '--scope', 'user', '--transport', 'stdio', connection]
        for key, value in env.items(): args += ['-e', key+'='+value]
        args += ['--', str(binary), *launch_args]
    elif client == 'antigravity':
        p = Path.home() / '.gemini/config/mcp_config.json'
        if replace: p.parent.mkdir(parents=True, exist_ok=True)
        if not p.parent.is_dir(): raise ValueError('Antigravity configuration not found')
        config = json.loads(p.read_text()) if p.exists() else {}
        servers = config.setdefault('mcpServers', {})
        if connection in servers and not replace: raise ValueError('Connection name already registered; inspect it before changing it')
        servers[connection] = {'command': str(binary), 'args': launch_args, 'env': env}
        p.write_text(json.dumps(config, indent=2)+'\n')
        remember_database(path,client,connection,shared_port)
        return {'name': connection, 'database': stem, 'client': client, 'registered': True}
    else:
        raise ValueError('Unknown client')
    result = subprocess.run(args, capture_output=True, text=True)
    if result.returncode:
        raise ValueError('Client registration failed: '+result.stderr.strip())
    remember_database(path,client,connection,shared_port)
    return {'name': connection, 'database': stem, 'client': client, 'registered': True}


def cli(args):
    op = args[0]
    if op == 'databases' and len(args) == 1:
        from database_selection import selected_database
        result = list_databases(selected_database(home()))
    elif op == 'set-default' and len(args) == 2:
        path = selected_database(home(), name=args[1])
        set_default(home(), path)
        result = {'default': str(path)}
    elif op == 'create-database' and len(args) == 2:
        result = create_database(args[1])
    elif op == 'register-database' and len(args) == 3:
        result = register_database(args[1], args[2])
    elif op == 'register-shared' and len(args) in (4, 5):
        from shared_service import port_number, check_shared
        _, path = named_database(args[1])
        port = port_number(args[3])
        check_shared(path, port)
        result = register_connection(path, args[2], replace=True, shared_port=port, connection_name=args[4] if len(args)==5 else None)
    else:
        raise SystemExit('Usage: jitk-ladybug databases | create-database NAME | register-database NAME codex|claude|antigravity | register-shared NAME CLIENT PORT')
    print(json.dumps(result))

if __name__ == '__main__':
    if len(sys.argv) in (4, 5) and sys.argv[1] == 'install-register':
        port = int(sys.argv[4]) if len(sys.argv) == 5 and sys.argv[4] != 'stdio' else None
        print(json.dumps(register_connection(sys.argv[2], sys.argv[3], replace=True, shared_port=port)))
    else:
        cli(sys.argv[1:])
