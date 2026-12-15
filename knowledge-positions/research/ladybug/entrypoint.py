"""Installed entry point. Existing runtime owns all knowledge operations."""
import json
import os
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
VERSION = json.loads((HERE / "implementation.json").read_text())["implementation_version"]

def main():
    # The settled runtime modules use flat absolute imports.
    sys.path.insert(0, str(HERE))
    if len(sys.argv) > 1 and sys.argv[1] == 'diagnostics':
        # Same standalone read-only module as diagnostics.sh: talks only to the
        # authenticated native owners over loopback; never opens a database,
        # repairs, rescans or restarts. Dispatched before any runtime import
        # so it still works when the runtime or workspace router is unhealthy.
        from diagnostics import main as diagnostics
        sys.argv = [sys.argv[0] + ' diagnostics', *sys.argv[2:]]
        return diagnostics()
    from jitk_ladybug import main as runtime
    from database_selection import selected_database
    if len(sys.argv) == 1:
        sys.argv.append('mcp')
    state = Path(os.environ.get('JITK_HOME', Path.home() / 'jitk/jit-ladybug')).expanduser().resolve()
    os.environ['JITK_HOME'] = str(state)
    from model_artifact import configure_runtime
    configure_runtime(state)
    lib = state / 'pdfium/8125/lib' / ('libpdfium.dylib' if sys.platform == 'darwin' else 'libpdfium.so')
    if lib.is_file():
        os.environ.setdefault('JITK_PDFIUM_LIB', str(lib))
    extractor = state / 'adapter/target/release/jitk-ladybug-native-adapter'
    if extractor.is_file() and os.access(extractor, os.X_OK):
        os.environ.setdefault('JITK_LADYBUG_EXTRACTOR', str(extractor))
    if sys.argv[1] in ('databases', 'create-database', 'register-database', 'register-shared', 'set-default'):
        from database_management import cli
        return cli(sys.argv[1:])
    if sys.argv[1] == 'rebuild-database':
        from rebuild_recovery import cli
        return cli(state, sys.argv[2:])
    if sys.argv[1] == 'dropbox-read':
        # Legacy per-database configuration remains for existing operators.
        # General provider login is an external standalone tool.
        from remote_sources import configure_dropbox
        if sys.argv[2:] in (['authorize'], ['authorize','--replace']):
            raise SystemExit('Dropbox login is external: run knowledge-positions/tools/dropbox-authorize.py')
        if sys.argv[2:] not in (['configure'], ['configure','--replace']):
            raise SystemExit('Usage: jitk-ladybug dropbox-read configure [--replace]')
        try: print(json.dumps(configure_dropbox(selected_database(state),'--replace' in sys.argv[2:])))
        except ValueError as error: raise SystemExit(str(error)) from None
        return
    if sys.argv[1] == 'source-admission-token':
        from shared_service import manage_admission_token
        if len(sys.argv) != 3 or sys.argv[2] not in ('create', 'revoke'):
            raise SystemExit('Usage: jitk-ladybug source-admission-token create|revoke')
        print(json.dumps(manage_admission_token(selected_database(state), sys.argv[2])))
        return
    if sys.argv[1] in ('service-start', 'service-stop', 'service-status'):
        from managed_service import Service
        service = Service(state, selected_database(state))
        if not service.available():
            raise SystemExit('Native user service manager is unavailable')
        if sys.argv[1] == 'service-stop':
            service.stop()
        elif sys.argv[1] == 'service-start':
            service.start(sys.argv[2] if len(sys.argv) == 3 else service.configured_port())
        else:
            result = service.status()
            print(json.dumps(result))
            if result['status'] != 'ready':
                raise SystemExit(1)
        return
    if sys.argv[1] in ('shared-service', 'shared-proxy'):
        from shared_service import port_number, serve_shared, proxy_shared
        if len(sys.argv) != 3:
            raise SystemExit('Usage: jitk-ladybug shared-service|shared-proxy PORT')
        db = selected_database(state)
        port = port_number(sys.argv[2])
        if sys.argv[1] == 'shared-service':
            return serve_shared(db, None, None, port)
        return proxy_shared(db, port)
    if '--db' not in sys.argv and '--root' not in sys.argv and '--authority' not in sys.argv:
        sys.argv[1:1] = ['--db', str(selected_database(state))]
    runtime()
