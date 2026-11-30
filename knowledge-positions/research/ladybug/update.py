#!/usr/bin/env python3
"""Replace a compatible installed Ladybug release; never open or copy its database."""
import argparse
import filecmp
import shutil
import subprocess
import tempfile
from pathlib import Path

# Explicit runtime surface, not research files, databases or a virtualenv.
FILES = (
    'jitk_ladybug.py', 'mcp_seam.py', 'retrieval.py', 'remote_sources.py',
    'clean_rebuild.py', 'compact_record.py', 'native_bulk.py',
    'native_observations.py', 'native_values.py', 'implementation.json',
    'requirements.txt', 'schema.cypher', 'vector-index.cypher', 'update.py',
    'install.py',
)
# Changes to the native storage/adapter/dependency boundary require the existing
# separate compatibility procedure, not a speculative in-place migration.
GUARDS = (
    'requirements.txt', 'schema.cypher', 'vector-index.cypher',
    'compact_record.py', 'native_bulk.py', 'native_values.py',
    'native_observations.py',
)


def run(command):
    subprocess.run(command, shell=True, check=True)


def update(source, target, stop, start, verify, skill_dirs=(), configure=None, undo_configure=None):
    if bool(configure) != bool(undo_configure):
        raise ValueError("Configuration changes require an explicit rollback command.")
    source, target = Path(source).resolve(), Path(target).resolve()
    if source == target:
        raise ValueError('Use a separate release checkout, not the running install.')
    for name in GUARDS:
        if not (target / name).is_file() or not filecmp.cmp(source / name, target / name, shallow=False):
            raise ValueError(f'{name} changed: use explicit compatibility/dependency upgrade procedure.')
    # The runtime binds its actual layout in Kit; check that boundary as well.
    def layout(path):
        import ast
        return {n.value for n in ast.walk(ast.parse(path.read_text()))
                if isinstance(n, ast.Constant) and isinstance(n.value, str)
                and n.value.startswith('universal-') and '-typed-' in n.value}
    old, new = layout(target / 'jitk_ladybug.py'), layout(source / 'jitk_ladybug.py')
    if not old or old != new:
        raise ValueError('Native layout changed or unknown; use explicit rebuild procedure.')
    copies = [(source / name, target / name) for name in FILES]
    for root in skill_dirs:
        for skill in (source / 'skills').iterdir():
            if not (skill / 'SKILL.md').is_file():
                continue
            destination = Path(root).expanduser().resolve() / skill.name
            copies.extend((p, destination / p.relative_to(skill)) for p in skill.rglob('*') if p.is_file())
    for src, dst in copies:
        if not src.is_file() or dst.is_symlink() or (dst.exists() and not dst.is_file()):
            raise ValueError(f'Cannot safely replace {dst}')
    # Stage both sides before stopping; rollback copies are temporary, not a second install.
    with tempfile.TemporaryDirectory(prefix='ladybug-update-') as tmp:
        tmp = Path(tmp)
        saved = []
        for i, (src, dst) in enumerate(copies):
            incoming, previous = tmp / f'new-{i}', tmp / f'old-{i}'
            shutil.copy2(src, incoming)
            if dst.exists():
                shutil.copy2(dst, previous)
            saved.append((incoming, previous, dst))
        run(stop)
        started = False
        configured = False
        try:
            for incoming, _, dst in saved:
                dst.parent.mkdir(parents=True, exist_ok=True)
                shutil.copy2(incoming, dst)
            if configure:
                configured = True
                configure()
            started = True
            run(start)
            run(verify)
        except BaseException:
            if started:
                run(stop)  # never overwrite files of an owner we failed to stop
            for _, previous, dst in saved:
                if previous.exists():
                    shutil.copy2(previous, dst)
                else:
                    dst.unlink(missing_ok=True)
            if configured:
                undo_configure()
            run(start)
            raise


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--install', required=True, type=Path)
    parser.add_argument('--stop', required=True, help='Existing service stop command; wait until owner exits')
    parser.add_argument('--start', required=True, help='Existing service restart command')
    parser.add_argument('--verify', required=True, help='Existing MCP client probe; exit nonzero if release/retrieval fail')
    parser.add_argument('--skills-dir', action='append', default=[], help='Existing client skills root; repeat as needed')
    args = parser.parse_args()
    update(Path(__file__).resolve().parent, args.install, args.stop, args.start, args.verify, args.skills_dir)
    print('Ladybug compatible update verified.')
