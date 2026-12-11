"""Native user service lifecycle for the existing shared MCP owner."""
import fcntl
import json
import os
import plistlib
import shutil
import shlex
import socket
import subprocess
import sys
import time
from pathlib import Path

from shared_service import database_binding, port_number, check_shared

OWNER_EXIT_TIMEOUT=120
OWNER_RELEASE_TIMEOUT=OWNER_EXIT_TIMEOUT+10

RUNTIME_ENV=('JITK_PDFIUM_LIB','JITK_LADYBUG_EXTRACTOR',
             'JITK_LADYBUG_MODEL_PATH','JITK_LADYBUG_MODEL_DIGEST')
POLICY_ENV=('JITK_MCP_WORKSPACE','JITK_LADYBUG_REMOTE_HOSTS','JITK_LADYBUG_SOURCE_READERS',
            'JITK_LADYBUG_QUERY_TIMEOUT_MS','JITK_LADYBUG_QUERY_PROFILE','JITK_LADYBUG_BUFFER_MB')


def configured_environment(path, mac):
    """Read only the existing managed unit's operator configuration."""
    if not path.is_file(): return {}
    if mac: return plistlib.loads(path.read_bytes()).get('EnvironmentVariables',{})
    env={}
    for line in path.read_text().splitlines():
        if line.startswith('Environment='):
            for item in shlex.split(line.split('=',1)[1]):
                if '=' in item:
                    key,value=item.split('=',1)
                    env[key]=value.replace('%%','%').replace('$$','$')
    return env


def run(args, check=True):
    return subprocess.run(args, check=check, capture_output=True, text=True)


class Service:
    def __init__(self, state, db):
        self.state = Path(state).resolve()
        self.db = Path(db).resolve()
        self.name = 'jitk-ladybug-' + database_binding(self.db)[:24]
        self.mac = sys.platform == 'darwin'
        self.domain = f'gui/{os.getuid()}'
        self.label = 'org.jitk.' + self.name
        self.unit = self.name + '.service'
        self.path = (Path.home() / 'Library/LaunchAgents' / (self.label + '.plist')
                     if self.mac else Path.home() / '.config/systemd/user' / self.unit)

        # A manually relocated database may retain its original launchd label.
        if self.mac:
            matches = []
            for candidate in self.path.parent.glob('org.jitk.jitk-ladybug-*.plist'):
                data = plistlib.loads(candidate.read_bytes())
                env = data.get('EnvironmentVariables', {})
                if env.get('JITK_DB') and Path(env['JITK_DB']).expanduser().resolve() == self.db:
                    matches.append((candidate, data['Label']))
            if len(matches) > 1:
                raise ValueError('Multiple managed services bind this database; resolve duplicates before proceeding')
            if matches:
                self.path, self.label = matches[0]
                self.name = self.label.removeprefix('org.jitk.')

    def available(self):
        if self.mac:
            return run(['launchctl', 'print', self.domain], False).returncode == 0
        return bool(shutil.which('systemctl') and
                    run(['systemctl', '--user', 'show-environment'], False).returncode == 0)

    def loaded(self):
        if self.mac:
            return run(['launchctl', 'print', self.domain + '/' + self.label], False).returncode == 0
        return run(['systemctl', '--user', 'is-active', '--quiet', self.unit], False).returncode == 0

    def stop(self):
        port = self.configured_port() if self.path.is_file() else None
        print(f'Stopping managed owner: {self.db.name} (draining work and closing database)', file=sys.stderr, flush=True)
        if self.mac:
            if self.loaded():
                run(['launchctl', 'bootout', self.domain + '/' + self.label])
        elif self.path.exists() or self.loaded():
            run(['systemctl', '--user', 'stop', self.unit])
        # launchd/systemd own their process IDs. Wait for the actual owner,
        # advisory lock and listener to disappear, not just for bootout to return.
        # Never unlink a lock inode or kill an unidentified PID.
        started = time.monotonic()
        deadline = started + OWNER_RELEASE_TIMEOUT
        next_report = started
        while True:
            unloaded = not self.loaded()
            released = True
            if self.db.is_file():
                lockpath = self.db.with_suffix(self.db.suffix + '.lock')
                with os.fdopen(os.open(lockpath, os.O_CREAT | os.O_WRONLY | os.O_NOFOLLOW, 0o600), 'a') as lock:
                    try:
                        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
                    except BlockingIOError:
                        released = False
            free = True
            if port is not None:
                with socket.socket() as sock:
                    sock.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
                    try:
                        sock.bind(('127.0.0.1', port))
                    except OSError:
                        free = False
            if unloaded and released and free:
                print(f'Owner stopped: {self.db.name}; database and listener released', file=sys.stderr, flush=True)
                return
            now = time.monotonic()
            if now >= next_report:
                print(f'Waiting for {self.db.name}: manager_unloaded={unloaded}, database_released={released}, port_released={free} ({int(now-started)}s)', file=sys.stderr, flush=True)
                next_report = now + 5
            if now >= deadline:
                raise RuntimeError(f'Owner did not stop cleanly: {self.db.name}; '
                                   f'manager_unloaded={unloaded}, database_released={released}, '
                                   f'port_released={free}. No unrelated process killed.')
            time.sleep(.2)

    def status(self):
        """Same authenticated readiness check used by the installed status CLI."""
        result = {'database': str(self.db), 'port': None, 'status': 'not_ready'}
        try:
            port = self.configured_port() if self.path.is_file() else None
            result['port'] = port
            if not self.db.is_file():
                raise ValueError('Configured database is missing')
            if port is None or not self.loaded():
                raise ValueError('Managed service is not running')
            check_shared(self.db, port)
            result['status'] = 'ready'
        except (ValueError, OSError, RuntimeError) as error:
            result['error'] = str(error)
        return result

    def configured_port(self):
        if not self.path.exists():
            with socket.socket() as sock:
                sock.bind(('127.0.0.1', 0))
                return sock.getsockname()[1]
        if self.mac:
            return port_number(plistlib.loads(self.path.read_bytes())['ProgramArguments'][-1])
        for line in self.path.read_text().splitlines():
            if line.startswith('ExecStart='):
                return port_number(line.rsplit(' ', 1)[-1].strip('"'))
        raise ValueError('Managed service has no configured port')

    def start(self, port, *, inherit_policy=True):
        if not self.db.is_file():
            raise ValueError('Database does not exist; create it explicitly')

        port = port_number(port)
        # Fail before installing a restart loop against an unrelated listener.
        with socket.socket() as sock:
            sock.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
            sock.bind(('127.0.0.1', port))
        binary = self.state / 'bin/jitk-ladybug'
        env = {'JITK_HOME': str(self.state), 'JITK_DB': str(self.db)}
        previous=configured_environment(self.path,self.mac)
        if previous and (Path(previous.get('JITK_HOME','')).resolve()!=self.state or Path(previous.get('JITK_DB','')).resolve()!=self.db):
            raise ValueError('Existing managed service configuration binds another installation or database')
        # Upgrade preserves existing operator configuration. Explicit selected
        # owner values (including 0 or an empty allowlist) override it. Other
        # owners restarted by the same installer keep their own policy.
        for key in (*RUNTIME_ENV,*POLICY_ENV):
            if (inherit_policy or key in RUNTIME_ENV) and key in os.environ:
                env[key]=os.environ[key]
            elif key in previous:
                env[key]=previous[key]
        log = self.state / (self.name + '.log')
        log.touch(mode=0o600, exist_ok=True)
        self.path.parent.mkdir(parents=True, exist_ok=True)
        if self.mac:
            data = plistlib.dumps({'Label': self.label, 'ProgramArguments': [str(binary), 'shared-service', str(port)],
                                   'EnvironmentVariables': env, 'RunAtLoad': True, 'KeepAlive': True,
                                   'ThrottleInterval': 10, 'ExitTimeOut': OWNER_EXIT_TIMEOUT,
                                   'StandardOutPath': str(log), 'StandardErrorPath': str(log)})
        else:
            def quote(s):
                if any(c in s for c in '\n\r\x00'):
                    raise ValueError('Invalid newline in service path')
                return '"' + s.replace('\\', '\\\\').replace('"', '\\"').replace('%', '%%').replace('$', '$$') + '"'
            data = ('[Unit]\nDescription=Ladybug JITK shared MCP\nStartLimitIntervalSec=60\nStartLimitBurst=5\n'
                    '[Service]\nType=simple\nRestart=always\nRestartSec=10\nKillMode=control-group\nTimeoutStopSec='+str(OWNER_EXIT_TIMEOUT)+'\n'
                    + ''.join('Environment=' + quote(k+'='+v)+'\n' for k,v in env.items())
                    + 'ExecStart=' + ' '.join(map(quote, [str(binary), 'shared-service', str(port)])) + '\n'
                    + 'StandardOutput=append:' + str(log).replace('%', '%%') + '\nStandardError=inherit\n'
                    '[Install]\nWantedBy=default.target\n').encode()
        if self.loaded():
            raise RuntimeError('Managed owner already running; stop it before replacing')
        tmp = self.path.with_suffix(self.path.suffix + '.tmp')
        tmp.write_bytes(data)
        tmp.chmod(0o600)
        tmp.replace(self.path)
        if self.mac:
            run(['launchctl', 'enable', self.domain + '/' + self.label])
            run(['launchctl', 'bootstrap', self.domain, str(self.path)])
        else:
            run(['systemctl', '--user', 'daemon-reload'])
            run(['systemctl', '--user', 'enable', '--now', self.unit])
        deadline = time.monotonic() + 30
        try:
            while True:
                try:
                    check_shared(self.db, port)
                    break
                except (ValueError, OSError):
                    if time.monotonic() >= deadline:
                        raise RuntimeError(f'Shared MCP failed readiness; inspect {log}')
                    time.sleep(.5)
        except BaseException:
            if self.mac:
                run(['launchctl', 'bootout', self.domain + '/' + self.label], False)
            else:
                run(['systemctl', '--user', 'disable', '--now', self.unit], False)
            raise


def other_services(state, selected):
    """Enumerate configured owners, including inactive/failed services."""
    state, selected = Path(state).resolve(), Path(selected).resolve()
    mac=sys.platform=='darwin'
    if mac:
        files=(Path.home()/'Library/LaunchAgents').glob('org.jitk.jitk-ladybug-*.plist')
    else:
        files=(Path.home()/'.config/systemd/user').glob('jitk-ladybug-*.service')
    configs=[configured_environment(p,mac) for p in sorted(files)]
    owners=[]
    for env in configs:
        if not env.get('JITK_DB') or not env.get('JITK_HOME') or Path(env['JITK_HOME']).resolve()!=state: continue
        db=Path(env['JITK_DB']).resolve()
        if db==selected: continue
        owner=Service(state,db)
        if any(existing.db == db for existing in owners):
            raise ValueError('Multiple managed services bind this database; resolve duplicates before proceeding')
        owners.append(owner)
    return owners


def verify_owners(state, selected):
    """Report every configured owner independently; an unhealthy one cannot hide others."""
    owners = other_services(state, selected)
    current = Service(state, selected)
    if current.path.is_file() or current.db.is_file():
        owners.insert(0, current)
    return [owner.status() for owner in owners]


def main():
    op, state, db, *args = sys.argv[1:]
    service = Service(state, db)
    if op == 'stop-others':
        others=other_services(state,db)
        entries=[{'db':str(o.db),'port':o.configured_port()} for o in others]
        Path(args[0]).write_text(json.dumps(entries))
        for owner in others: owner.stop()
        return
    if op == 'start-others':
        failures = []
        for item in json.loads(Path(args[0]).read_text()):
            owner=Service(state,item['db'])
            try:
                # A failed/interrupted previous upgrade may have left this
                # configured owner inactive. Restore it at the original port.
                if owner.loaded():
                    owner.stop()
                owner.start(item['port'],inherit_policy=False)
            except (ValueError,OSError,RuntimeError,subprocess.CalledProcessError) as error:
                failures.append(owner.db.name)
                print(f'Owner restart failed: {owner.db.name}: {error}',file=sys.stderr)
        if failures:
            raise SystemExit(1)
        return
    if op == 'verify-all':
        results=verify_owners(state,db)
        for result in results:
            print(json.dumps(result))
        if not all(result['status']=='ready' for result in results):
            raise SystemExit(1)
        return
    if op == 'available':
        sys.exit(0 if service.available() else 1)
    if op == 'port':
        print(service.configured_port())
    elif op == 'stop':
        service.stop()
    elif op == 'start':
        service.start(args[0])
    else:
        raise ValueError('Unknown service operation')


if __name__ == '__main__':
    main()
