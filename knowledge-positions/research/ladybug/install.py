#!/usr/bin/env python3
"""Install a prepared Ladybug release or update its existing installation."""
import argparse
import os
import shutil
import subprocess
import sys
from pathlib import Path
from update import FILES, run, update


def install(source, target, stop, start, verify, skill_dirs, extractor, configure=None, undo_configure=None):
    source, target = Path(source).resolve(), Path(target).expanduser().resolve()
    extractor = Path(extractor).expanduser().resolve()
    if not extractor.is_file() or not os.access(extractor, os.X_OK):
        raise ValueError('Existing verified native extractor executable required.')
    if source == target or source in target.parents or target in source.parents:
        raise ValueError('Use independent release and installation directories.')
    python = target / ".venv/bin/python"
    env = dict(os.environ, JITK_INSTALL=str(target), JITK_PYTHON=str(python), JITK_LADYBUG_EXTRACTOR=str(extractor))
    def host(command):
        return lambda: subprocess.run(command, shell=True, check=True, env=env)
    if (target / 'implementation.json').exists():
        if not stop:
            raise ValueError('Existing owner stop command required.')
        update(source, target, stop, start, verify, skill_dirs,
               host(configure) if configure else None, host(undo_configure) if undo_configure else None)
        return
    if target.exists() and any(target.iterdir()):
        raise ValueError('Unrecognized nonempty destination; not overwriting it.')
    if not configure:
        raise ValueError('Fresh install requires the intended MCP registration command.')
    target.mkdir(parents=True, exist_ok=True)
    for name in FILES:
        shutil.copy2(source / name, target / name)
    subprocess.run([sys.executable, '-m', 'venv', str(target / '.venv')], check=True)
    python = target / '.venv/bin/python'
    subprocess.run([str(python), '-m', 'pip', 'install', '-r', str(target / 'requirements.txt')], check=True)
    for root in skill_dirs:
        for skill in (source / 'skills').iterdir():
            if (skill / 'SKILL.md').is_file():
                shutil.copytree(skill, Path(root).expanduser().resolve() / skill.name, dirs_exist_ok=True)
    env = dict(os.environ, JITK_INSTALL=str(target), JITK_PYTHON=str(python), JITK_LADYBUG_EXTRACTOR=str(extractor))
    # Explicit host registration uses real absolute paths, not the checkout location.
    for command in (configure, start, verify):
        subprocess.run(command, shell=True, check=True, env=env)


def parser():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('--install', required=True, type=Path)
    p.add_argument('--extractor', required=True, type=Path)
    p.add_argument('--stop')
    p.add_argument('--start', required=True)
    p.add_argument('--verify', required=True)
    p.add_argument('--configure', help='Fresh installation: register the intended MCP using supplied environment paths')
    p.add_argument('--undo-configure', help='Required rollback command if an update changes configuration')
    p.add_argument('--skills-dir', action='append', default=[])
    return p


def execute(source, args):
    install(source, args.install, args.stop, args.start, args.verify, args.skills_dir, args.extractor, args.configure, args.undo_configure)


if __name__ == '__main__':
    execute(Path(__file__).resolve().parent, parser().parse_args())
