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
    from jitk_ladybug import main as runtime
    from database_selection import selected_database
    if len(sys.argv) == 1:
        sys.argv.append('mcp')
    state = Path(os.environ.get('JITK_HOME', Path.home() / 'jitk/jit-ladybug')).expanduser().resolve()
    os.environ['JITK_HOME'] = str(state)
    lib = state / 'pdfium/8125/lib' / ('libpdfium.dylib' if sys.platform == 'darwin' else 'libpdfium.so')
    if lib.is_file():
        os.environ.setdefault('JITK_PDFIUM_LIB', str(lib))
    extractor = state / 'adapter/target/release/jitk-ladybug-native-adapter'
    if extractor.is_file() and os.access(extractor, os.X_OK):
        os.environ.setdefault('JITK_LADYBUG_EXTRACTOR', str(extractor))
    if sys.argv[1] in ('databases', 'create-database', 'register-database', 'register-shared'):
        from database_management import cli
        return cli(sys.argv[1:])
    if sys.argv[1] in ('shared-service', 'shared-proxy'):
        from shared_service import port_number, serve_shared, proxy_shared
        if len(sys.argv) != 3:
            raise SystemExit('Usage: jitk-ladybug shared-service|shared-proxy PORT')
        db = selected_database(state)
        port = port_number(sys.argv[2])
        if sys.argv[1] == 'shared-service':
            return serve_shared(db, state / 'sources', 'jitk', port)
        return proxy_shared(db, port)
    if '--db' not in sys.argv and '--root' not in sys.argv and '--authority' not in sys.argv:
        root = state / 'sources'
        root.mkdir(parents=True, exist_ok=True)
        sys.argv[1:1] = ['--db', str(selected_database(state)), '--root', str(root), '--authority', 'jitk']
    runtime()
