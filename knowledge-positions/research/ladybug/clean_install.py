"""Explicit installer-only removal of Ladybug-owned state, never source paths."""
import json
import os
import re
import shutil
import subprocess
import sys
import time
import tomllib
from pathlib import Path

PREFIX = 'org.jitk.jitk-ladybug-'
UNIT = re.compile(r'^jitk-ladybug-[a-f0-9]{24}\.service$')


def run(*args, check=True):
    return subprocess.run(args, check=check, capture_output=True, text=True)


def owned(entry):
    return isinstance(entry, dict) and Path(entry.get('command') or '').name == 'jitk-ladybug'


def clean(state):
    home = Path.home().resolve()
    state = Path(state).expanduser()
    if state.is_symlink() or state.resolve() != home/'jitk/jit-ladybug':
        raise ValueError('Complete Clean Build requires the standard, non-symlink installation path')
    state = state.resolve()
    state_identity = (state.stat().st_dev,state.stat().st_ino) if state.exists() else None
    # Read client configuration before touching anything. Malformed config aborts.
    codex = home/'.codex/config.toml'
    names = [name for name, entry in tomllib.loads(codex.read_text()).get('mcp_servers', {}).items()
             if owned(entry)] if codex.is_file() else []
    configs = {}
    for p in (home/'.claude.json', home/'.gemini/config/mcp_config.json',
              home/'.gemini/antigravity/mcp_config.json'):
        if p.is_file():
            path = p.resolve()
            if not path.is_relative_to(home):
                raise ValueError('Client configuration outside home; resolve it explicitly: '+str(p))
            raw = path.read_text()
            configs[path] = (raw,json.loads(raw))
    if names and not shutil.which('codex'):
        raise RuntimeError('Codex registrations exist but Codex CLI is unavailable')
    if state.exists() and not shutil.which('lsof'):
        raise RuntimeError('lsof is required to verify that no process owns the installation')

    # Unload service supervisors before stopping or deleting anything they own.
    if sys.platform == 'darwin':
        domain = f'gui/{os.getuid()}'
        agents = home/'Library/LaunchAgents'
        files = list(agents.glob(PREFIX+'*.plist'))
        def loaded():
            return {line.split()[-1] for line in run('launchctl','list').stdout.splitlines()
                    if line.split() and line.split()[-1].startswith(PREFIX)}
        labels = loaded() | {p.stem for p in files}
        for label in sorted(labels):
            for scope in (domain, f'user/{os.getuid()}'):
                if run('launchctl','print',scope+'/'+label,check=False).returncode == 0:
                    run('launchctl','bootout',scope+'/'+label)
            if label in loaded():
                raise RuntimeError('Launchd job still loaded: '+label)
        for p in files:
            p.unlink()
        if loaded():
            raise RuntimeError('Ladybug launchd jobs remain loaded')
    elif sys.platform.startswith('linux'):
        unitsdir = home/'.config/systemd/user'
        files = [p for p in unitsdir.glob('jitk-ladybug-*.service') if UNIT.fullmatch(p.name)]
        if shutil.which('systemctl'):
            listing = run('systemctl','--user','list-units','--all','--no-legend','--plain',check=False)
            if listing.returncode != 0 and files:
                raise RuntimeError('Cannot reach systemd user manager; cannot safely retire services')
            units = {line.split()[0] for line in listing.stdout.splitlines()
                     if line.split() and UNIT.fullmatch(line.split()[0])} | {p.name for p in files}
            for name in sorted(units):
                run('systemctl','--user','disable','--now',name)
                if run('systemctl','--user','is-active','--quiet',name,check=False).returncode == 0:
                    raise RuntimeError('Systemd service still active: '+name)
            for p in files:
                p.unlink()
            if units:
                run('systemctl','--user','daemon-reload')
        elif files:
            raise RuntimeError('Systemd service files exist but systemctl is unavailable')

    # Prevent client reconnection; remove only Ladybug entries, not whole config files.
    for name in names:
        run('codex','mcp','remove',name)
    if names and any(owned(e) for e in tomllib.loads(codex.read_text()).get('mcp_servers',{}).values()):
        raise RuntimeError('Codex Ladybug registrations remain')
    for path, (original,config) in configs.items():
        changed = False
        for scope in [config, *config.get('projects',{}).values()]:
            servers = scope.get('mcpServers',{})
            for name in list(servers):
                if owned(servers[name]):
                    del servers[name]
                    changed = True
        if changed:
            if path.read_text() != original:
                raise RuntimeError('MCP client configuration changed during cleanup; retry with clients closed')
            # Existing permissions and symlink targets remain intact.
            import tempfile
            fd, temp = tempfile.mkstemp(dir=path.parent, prefix='.jitk-clean-')
            try:
                with os.fdopen(fd,'w') as out:
                    out.write(json.dumps(config,indent=2)+'\n')
                os.chmod(temp, path.stat().st_mode & 0o777)
                os.replace(temp,path)
            finally:
                Path(temp).unlink(missing_ok=True)

    if state.exists():
        # A direct client may still be alive. Do not kill unrelated processes.
        # lsof exit 1 with no output means no open files.
        for _ in range(10):
            result = run('lsof','+D',str(state),check=False)
            if result.returncode == 1 and not result.stdout.strip() and not result.stderr.strip():
                break
            if result.returncode not in (0,1):
                raise RuntimeError('Cannot verify open files: '+result.stderr)
            time.sleep(1)
        else:
            raise RuntimeError('Installation still open or lsof could not verify it; close clients and retry')
        info=state.stat()
        if state_identity != (info.st_dev,info.st_ino) or state.is_symlink():
            raise RuntimeError('Installation path changed during cleanup; refusing deletion')
        if sys.platform == 'darwin' and loaded():
            raise RuntimeError('Ladybug service restarted during cleanup; retry')
        if sys.platform.startswith('linux') and shutil.which('systemctl'):
            listing=run('systemctl','--user','list-units','--all','--no-legend','--plain',check=False)
            if listing.returncode==0:
                for line in listing.stdout.splitlines():
                    parts=line.split()
                    if parts and UNIT.fullmatch(parts[0]) and run('systemctl','--user','is-active','--quiet',parts[0],check=False).returncode==0:
                        raise RuntimeError('Ladybug systemd service restarted during cleanup; retry')
        shutil.rmtree(state)
    for base in (home/'.agents/skills',home/'.claude/skills',home/'.gemini/config/skills'):
        for name in ('jitk-ladybug','knowledge-positions-ladybug'):
            p = base/name
            if p.is_symlink():
                p.unlink()
            elif p.is_dir():
                shutil.rmtree(p)
            elif p.exists():
                p.unlink()
    if state.exists():
        raise RuntimeError('Old installation remains')
    print('Complete removal verified; starting fresh installation.')


if __name__ == '__main__':
    clean(sys.argv[1])
