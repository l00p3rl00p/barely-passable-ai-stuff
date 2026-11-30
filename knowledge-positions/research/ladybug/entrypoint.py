"""Installed entry point. Existing runtime owns all knowledge operations."""
import os
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent

def main():
    # The settled runtime modules use flat absolute imports.
    sys.path.insert(0, str(HERE))
    from jitk_ladybug import main as runtime
    if len(sys.argv) == 1:
        sys.argv.append('mcp')
    if '--db' not in sys.argv and '--root' not in sys.argv and '--authority' not in sys.argv:
        state = Path(os.environ.get('JITK_HOME', Path.home() / '.local/share/jitk-ladybug')).expanduser().resolve()
        root = state / 'sources'
        root.mkdir(parents=True, exist_ok=True)
        sys.argv[1:1] = ['--db', str(state / 'knowledge.lbdb'), '--root', str(root), '--authority', 'jitk']
    runtime()
