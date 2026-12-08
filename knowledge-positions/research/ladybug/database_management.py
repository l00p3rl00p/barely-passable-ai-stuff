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
    path = selected_database(home(), name=stem + '.lbdb')
    if path.is_symlink():
        raise ValueError('Database symlinks are not managed')
    return path.stem, path


def live_registrations():
    """Discover actual client configuration; never read inventory exports."""
    import tomllib
    roots = {'codex':Path.home()/'.codex/config.toml',
             'claude':Path.home()/'.claude.json',
             'antigravity':Path.home()/'.gemini/antigravity/mcp_config.json'}
    rows = {}
    for client, file in roots.items():
        if not file.is_file():
            continue
        try:
            config = tomllib.loads(file.read_text()) if client=='codex' else json.loads(file.read_text())
        except (OSError, ValueError):
            continue
        for name, entry in config.get('mcp_servers' if client=='codex' else 'mcpServers',{}).items():
            if not isinstance(entry,dict) or Path(entry.get('command') or '').name!='jitk-ladybug':
                continue
            env=entry.get('env') or {}
            args=entry.get('args') or []
            if not isinstance(env,dict) or not isinstance(args,list): continue
            db=env.get('JITK_DB')
            if '--db' in args and args.index('--db')+1<len(args):
                db=args[args.index('--db')+1]
            if not db:
                continue
            try: path=selected_database(home(),name=db)
            except (ValueError,OSError,TypeError): continue
            port=args[1] if len(args)>1 and args[0]=='shared-proxy' else None
            rows.setdefault(str(path),{})[client]={'name':name,'port':port}
    return rows


def remember_database(path, client=None, connection=None, port=None):
    # Human-readable export of the current client settings, not a registry.
    from source_inventory import export_configuration
    path=Path(path).resolve()
    registrations=live_registrations().get(str(path),{})
    if client:
        registrations[client]={'name':connection,'port':port}
    export_configuration(path, registrations)


def list_databases(active=None):
    from source_inventory import registry_path
    rows=[]
    saved=live_registrations()
    paths={str(p.resolve()) for p in [*home().glob('*.lbdb'),*home().glob('databases/*/*.lbdb')]
           if p.is_file() and not p.is_symlink()} | set(saved)
    for path in sorted(paths):
        p=Path(path)
        rows.append({'name':p.stem,'path':path,'mcp_name':p.stem,
                     'active':p.resolve()==active,'exists':p.is_file(),
                     'source_inventory':str(registry_path(p)),
                     'registrations':saved.get(path,{})})
    return rows


def validate_native_file(path):
    path=Path(path)
    if path.suffix!='.lbdb' or not path.is_file():
        raise ValueError('Expected an existing native Ladybug .lbdb file')
    with path.open('rb') as file:
        if file.read(4)!=b'LBUG':
            raise ValueError('File is not a native Ladybug database')
    from source_inventory import validate_configuration_destination
    validate_configuration_destination(path)


def create_database(name, root=None):
    from jitk_ladybug import Kit
    if not re.fullmatch(r'[A-Za-z0-9_-]+(?:\.lbdb)?', name):
        raise ValueError('Creation requires a database name, not a path')
    stem, path = named_database(name)
    if not path.is_relative_to(home()):
        raise ValueError('Database creation outside the installation is not permitted')
    if path.exists():
        validate_native_file(path)
        from jitk_ladybug import Kit
        kit=Kit(path,None,None); kit.close()
        remember_database(path)
        return {'name': stem, 'created': False}
    path.parent.mkdir(parents=True, exist_ok=True)
    if root is not None:
        source_root = Path(root).expanduser().resolve(strict=True)
        if not source_root.is_dir():
            raise ValueError('Root must be an existing directory')
        if path.resolve().is_relative_to(source_root):
            raise ValueError('database must be outside source scope')
    else:
        source_root = path.parent / 'sources'
        source_root.mkdir(parents=True, exist_ok=True)
    kit = Kit(path, source_root, stem)
    kit.close()
    remember_database(path)
    return {'name': stem, 'created': True}


def register_database(name, client, active=None):
    stem, path = named_database(name)
    return register_connection(path, client, active=active)


def registration_entry(client, name):
    """Read the actual named entry, including unrelated/non-Ladybug entries."""
    import tomllib
    paths={'codex':Path.home()/'.codex/config.toml',
           'claude':Path.home()/'.claude.json',
           'antigravity':Path.home()/'.gemini/antigravity/mcp_config.json'}
    p=paths[client]
    if not p.is_file():
        return None
    config=tomllib.loads(p.read_text()) if client=='codex' else json.loads(p.read_text())
    return config.get('mcp_servers' if client=='codex' else 'mcpServers',{}).get(name)


def verify_registration_replacement(client, name, path, replace):
    entry=registration_entry(client,name)
    if entry is None:
        return False
    if not replace or not isinstance(entry,dict) or Path(entry.get('command') or '').name!='jitk-ladybug':
        raise ValueError('Connection name already registered; existing configuration preserved')
    args=entry.get('args') or []
    db=(entry.get('env') or {}).get('JITK_DB')
    if '--db' in args and args.index('--db')+1<len(args):
        db=args[args.index('--db')+1]
    if not db or selected_database(home(),name=db)!=path:
        raise ValueError('Existing MCP registration has different or unknown database binding; configuration preserved')
    return True


def register_connection(path, client, replace=False, shared_port=None, connection_name=None, active=None):
    path = Path(path).resolve()
    stem = path.stem
    if not re.fullmatch(r'[A-Za-z0-9_-]+', stem):
        raise ValueError('Database name must be a valid MCP name')
    connection = connection_name or stem
    if not re.fullmatch(r'[A-Za-z0-9_-]+', connection):
        raise ValueError('Invalid MCP connection name')
    validate_native_file(path)
    if shared_port is not None:
        from shared_service import check_shared
        check_shared(path,shared_port)
    elif active is None or Path(active)!=path:
        from jitk_ladybug import Kit
        kit=Kit(path,None,None); authority=kit.authority; kit.close()
        # A manual copy keeps its original native authority. Registering it
        # would expose a second connection to one authority: block it while
        # the database named as that authority still exists.
        if authority!=stem:
            try: _, original = named_database(authority)
            except ValueError: original = None
            if original is not None and original!=path and original.exists():
                raise ValueError('Same authority blocked: '+path.name+' is a copy of native authority '+authority+' ('+original.name+'); not registered')
    binary = home() / 'bin/jitk-ladybug'
    if not binary.is_file():
        raise ValueError('Install Ladybug first')
    env = {'JITK_HOME': str(home()), 'JITK_DB': str(path)}
    for key in ('JITK_PDFIUM_LIB', 'JITK_LADYBUG_EXTRACTOR', 'JITK_MCP_WORKSPACE', 'JITK_LADYBUG_REMOTE_HOSTS'):
        if os.environ.get(key):
            env[key] = os.environ[key]
    if client not in ('codex','claude','antigravity'): raise ValueError('Unknown client')
    verified = verify_registration_replacement(client, connection, path, replace)
    launch_args = [] if shared_port is None else ['shared-proxy', str(shared_port)]
    if client == 'codex':
        cmd = shutil.which('codex')
        if not cmd: raise ValueError('Codex not installed')
        if not verified and subprocess.run([cmd, 'mcp', 'get', connection], capture_output=True).returncode == 0:
            raise ValueError('Connection name already registered; inspect it before changing it')
        args = [cmd, 'mcp', 'add', connection]
        for key, value in env.items(): args += ['--env', key+'='+value]
        args += ['--', str(binary), *launch_args]
    elif client == 'claude':
        cmd = shutil.which('claude')
        if not cmd: raise ValueError('Claude Code not installed')
        if subprocess.run([cmd, 'mcp', 'get', connection], capture_output=True).returncode == 0:
            if not verified: raise ValueError('Connection name already registered; inspect it before changing it')
            subprocess.run([cmd, 'mcp', 'remove', connection, '--scope', 'user'], check=True)
        args = [cmd, 'mcp', 'add', '--scope', 'user', '--transport', 'stdio', connection]
        for key, value in env.items(): args += ['-e', key+'='+value]
        args += ['--', str(binary), *launch_args]
    elif client == 'antigravity':
        p = Path.home() / '.gemini/antigravity/mcp_config.json'
        if replace: p.parent.mkdir(parents=True, exist_ok=True)
        if not p.parent.is_dir(): raise ValueError('Antigravity configuration not found')
        config = json.loads(p.read_text()) if p.exists() else {}
        servers = config.setdefault('mcpServers', {})
        if connection in servers and not verified: raise ValueError('Connection name already registered; inspect it before changing it')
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
        path=Path(sys.argv[2]).resolve()
        client=sys.argv[3]
        actual=live_registrations()
        current=actual.get(str(path),{}).get(client)
        name=current['name'] if current else path.stem
        if any(p!=str(path) and entries.get(client,{}).get('name')==name for p,entries in actual.items()):
            raise SystemExit(f'Existing MCP registration {name} has a different database path; no configuration overwritten')
        if current and current.get('port') is not None and str(current['port'])==str(port):
            remember_database(path,client,name,port)
            print(json.dumps({'name':name,'database':path.stem,'client':client,'registered':True,'unchanged':True}))
        else:
            print(json.dumps(register_connection(path,client,replace=True,shared_port=port,connection_name=name)))
    else:
        cli(sys.argv[1:])
